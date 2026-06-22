// src/ml/data.rs - Build a labeled grammaticality dataset (read-only).
//
// Ground truth comes entirely from the existing `Validator`: we synthesize
// candidate sentences (template fills, word-order corruptions, random bags),
// ask the Validator whether each is grammatical, and encode it with the POS
// features in `features.rs`. Nothing here mutates engine state.

use lexicon_grammaticae::{Lexicon, Validator, WordType};
use rand::seq::SliceRandom;
use rand::Rng;

use super::features::{encode, FEATURE_DIM};

/// One encoded example: feature vector `x` and label `y` (1 = grammatical).
#[derive(Clone)]
pub struct Sample {
    pub x: Vec<f32>,
    pub y: i64,
}

/// A train/validation split.
pub struct Dataset {
    pub train: Vec<Sample>,
    pub val: Vec<Sample>,
    pub feature_dim: usize,
}

// Fallback seed vocabulary — small, common words that are reliably in the
// lexicon. These are only used if the lexicon yields no words for a category
// (which never happens in practice); the live pools below are drawn from the
// whole lexicon so that every thesaurus/lexicon expansion automatically widens
// the training distribution and the model learns fresh weights each run.
const DET: &[&str] = &["the", "a"];
const ADJ: &[&str] = &["big", "small", "red", "happy", "old"];
const NOUN_SG: &[&str] = &["dog", "cat", "man", "house", "boy"];
const NOUN_PL: &[&str] = &["dogs", "cats", "men", "boys"];
const VERB_PAST: &[&str] = &["barked", "ran", "saw", "ate", "jumped"];
const VERB_SG: &[&str] = &["sees", "eats", "runs", "likes"];
const VERB_PL: &[&str] = &["see", "eat", "run", "like"];
const BE_SG: &[&str] = &["is", "was"];
const ADV: &[&str] = &["quickly", "slowly", "happily"];
const PREP: &[&str] = &["in", "on", "near"];
const PRON_SUBJ: &[&str] = &["he", "she", "they"];

/// Building blocks a template slot can draw from.
#[derive(Clone, Copy)]
enum Cat {
    Det,
    Adj,
    NounSg,
    NounPl,
    VerbPast,
    VerbSg,
    VerbPl,
    BeSg,
    Adv,
    Prep,
    PronSubj,
}

/// Live word pools, one per category, sampled from the whole lexicon at build
/// time. Because these are sourced from `Lexicon::list_words_by_type`, any words
/// added to the lexicon/thesaurus are automatically eligible — so the synthesized
/// sentences (and therefore the learned weights) change as the vocabulary grows.
pub struct Vocab {
    det: Vec<String>,
    adj: Vec<String>,
    noun_sg: Vec<String>,
    noun_pl: Vec<String>,
    verb_past: Vec<String>,
    verb_sg: Vec<String>,
    verb_pl: Vec<String>,
    be_sg: Vec<String>,
    adv: Vec<String>,
    prep: Vec<String>,
    pron_subj: Vec<String>,
}

impl Vocab {
    /// Cap per category so no single huge pool dominates and so the *subset* of
    /// words used differs from run to run (the sample is reshuffled each build).
    const POOL_CAP: usize = 400;

    pub fn from_lexicon<R: Rng>(lex: &Lexicon, rng: &mut R) -> Self {
        // Draw a clean, capped, randomized sample of single-token words for a
        // part of speech, falling back to the seed list if the lexicon is empty.
        let draw = |t: WordType, fallback: &[&str], rng: &mut R| -> Vec<String> {
            let mut v: Vec<String> = lex
                .list_words_by_type(&t)
                .into_iter()
                .filter(|w| {
                    let n = w.chars().count();
                    (2..=14).contains(&n) && w.chars().all(|c| c.is_ascii_lowercase())
                })
                .collect();
            if v.is_empty() {
                return fallback.iter().map(|s| s.to_string()).collect();
            }
            v.shuffle(rng);
            v.truncate(Self::POOL_CAP);
            v
        };

        Vocab {
            det: draw(WordType::Determiner, DET, rng),
            adj: draw(WordType::Adjective, ADJ, rng),
            noun_sg: draw(WordType::NounSg, NOUN_SG, rng),
            noun_pl: draw(WordType::NounPl, NOUN_PL, rng),
            verb_past: draw(WordType::VerbPast, VERB_PAST, rng),
            verb_sg: draw(WordType::VerbSg, VERB_SG, rng),
            verb_pl: draw(WordType::VerbPl, VERB_PL, rng),
            // Copular be-forms are a tiny closed class; the seed set keeps the
            // singular-agreement templates meaningful.
            be_sg: BE_SG.iter().map(|s| s.to_string()).collect(),
            adv: draw(WordType::Adverb, ADV, rng),
            prep: draw(WordType::Preposition, PREP, rng),
            pron_subj: draw(WordType::PronounSubj, PRON_SUBJ, rng),
        }
    }

    fn pool(&self, cat: Cat) -> &[String] {
        match cat {
            Cat::Det => &self.det,
            Cat::Adj => &self.adj,
            Cat::NounSg => &self.noun_sg,
            Cat::NounPl => &self.noun_pl,
            Cat::VerbPast => &self.verb_past,
            Cat::VerbSg => &self.verb_sg,
            Cat::VerbPl => &self.verb_pl,
            Cat::BeSg => &self.be_sg,
            Cat::Adv => &self.adv,
            Cat::Prep => &self.prep,
            Cat::PronSubj => &self.pron_subj,
        }
    }
}

fn pick<'a, R: Rng>(cat: Cat, vocab: &'a Vocab, rng: &mut R) -> &'a str {
    vocab.pool(cat).choose(rng).unwrap().as_str()
}

// Templates spanning common clause shapes. Many fills are grammatical; agreement
// slips (e.g. "the dogs runs") yield natural negatives, all labeled by the
// Validator rather than by us.
const TEMPLATES: &[&[Cat]] = &[
    &[Cat::Det, Cat::Adj, Cat::NounSg, Cat::VerbPast],
    &[Cat::Det, Cat::NounSg, Cat::VerbSg, Cat::Det, Cat::NounSg],
    &[Cat::PronSubj, Cat::VerbPast, Cat::Adv],
    &[Cat::Det, Cat::NounSg, Cat::BeSg, Cat::Adj],
    &[Cat::Det, Cat::NounSg, Cat::VerbPast, Cat::Prep, Cat::Det, Cat::NounSg],
    &[Cat::Det, Cat::NounPl, Cat::VerbPl],
    &[Cat::PronSubj, Cat::VerbSg, Cat::Det, Cat::NounSg],
    &[Cat::Det, Cat::Adj, Cat::NounSg, Cat::VerbSg, Cat::Adv],
];

fn fill<R: Rng>(template: &[Cat], vocab: &Vocab, rng: &mut R) -> String {
    template
        .iter()
        .map(|c| pick(*c, vocab, rng))
        .collect::<Vec<_>>()
        .join(" ")
}

/// Corrupt a sentence by shuffling its word order (usually breaks grammar).
fn shuffle_words<R: Rng>(sentence: &str, rng: &mut R) -> String {
    let mut words: Vec<&str> = sentence.split_whitespace().collect();
    words.shuffle(rng);
    words.join(" ")
}

/// A bag of random seed words (almost always ungrammatical).
fn random_bag<R: Rng>(vocab: &Vocab, rng: &mut R) -> String {
    const CATS: &[Cat] = &[
        Cat::Det, Cat::Adj, Cat::NounSg, Cat::NounPl, Cat::VerbPast, Cat::VerbSg,
        Cat::VerbPl, Cat::BeSg, Cat::Adv, Cat::Prep, Cat::PronSubj,
    ];
    let len = rng.gen_range(3..=6);
    (0..len)
        .map(|_| pick(*CATS.choose(rng).unwrap(), vocab, rng))
        .collect::<Vec<_>>()
        .join(" ")
}

/// Encode an explicit list of sentences into labeled [`Sample`]s, using the
/// `Validator` as ground truth exactly as [`build`] does. This is the bridge that
/// lets the classifier train on a **real corpus** — e.g. sentences pulled out of
/// Markdown files by `src/markdown/` — alongside the synthesized data.
///
/// Sentences shorter than two tokens, duplicates, and those that yield no tags
/// are skipped. Returns `(samples, n_valid, n_invalid)` so callers can report how
/// the corpus split across the Validator's verdict.
pub fn samples_from_sentences<I, S>(validator: &Validator, sentences: I) -> (Vec<Sample>, usize, usize)
where
    I: IntoIterator<Item = S>,
    S: AsRef<str>,
{
    let mut out = Vec::new();
    let mut seen = std::collections::HashSet::new();
    let (mut n_valid, mut n_invalid) = (0usize, 0usize);
    for s in sentences {
        let s = s.as_ref();
        if s.split_whitespace().count() < 2 || !seen.insert(s.to_string()) {
            continue;
        }
        let tags = validator.get_tags(s);
        if tags.is_empty() {
            continue;
        }
        let y = validator.is_valid(s) as i64;
        if y == 1 {
            n_valid += 1;
        } else {
            n_invalid += 1;
        }
        out.push(Sample { x: encode(&tags), y });
    }
    (out, n_valid, n_invalid)
}

/// Balance a sample set by randomly downsampling the majority class, so neither
/// label dominates. Real prose is overwhelmingly judged ungrammatical by the
/// engine (long, name-heavy, multi-clause sentences), so corpus samples must be
/// balanced before they are folded in or they would skew the model toward
/// "invalid". Returns the post-balance per-class count.
pub fn balance_classes(samples: &mut Vec<Sample>) -> usize {
    let mut rng = rand::thread_rng();
    samples.shuffle(&mut rng);
    let mut valids: Vec<Sample> = Vec::new();
    let mut invalids: Vec<Sample> = Vec::new();
    for s in samples.drain(..) {
        if s.y == 1 {
            valids.push(s);
        } else {
            invalids.push(s);
        }
    }
    let per_class = valids.len().min(invalids.len());
    valids.truncate(per_class);
    invalids.truncate(per_class);
    let mut out: Vec<Sample> = valids.into_iter().chain(invalids).collect();
    out.shuffle(&mut rng);
    *samples = out;
    per_class
}

/// Build a balanced, encoded dataset by querying the Validator. `rounds` scales
/// how many candidate sentences are synthesized.
pub fn build(
    validator: &Validator,
    lexicon: &Lexicon,
    rounds: usize,
    val_fraction: f64,
) -> Dataset {
    let mut rng = rand::thread_rng();
    let vocab = Vocab::from_lexicon(lexicon, &mut rng);
    let mut seen = std::collections::HashSet::new();
    let mut valids: Vec<Sample> = Vec::new();
    let mut invalids: Vec<Sample> = Vec::new();

    let consider = |s: String,
                        seen: &mut std::collections::HashSet<String>,
                        valids: &mut Vec<Sample>,
                        invalids: &mut Vec<Sample>| {
        if s.split_whitespace().count() < 2 || !seen.insert(s.clone()) {
            return;
        }
        let tags = validator.get_tags(&s);
        if tags.is_empty() {
            return;
        }
        let sample = Sample {
            x: encode(&tags),
            y: validator.is_valid(&s) as i64,
        };
        if sample.y == 1 {
            valids.push(sample);
        } else {
            invalids.push(sample);
        }
    };

    for _ in 0..rounds {
        let template = TEMPLATES.choose(&mut rng).unwrap();
        let sentence = fill(template, &vocab, &mut rng);
        consider(sentence.clone(), &mut seen, &mut valids, &mut invalids);
        // Order-corruption negative.
        consider(shuffle_words(&sentence, &mut rng), &mut seen, &mut valids, &mut invalids);
        // Random-bag negative.
        consider(random_bag(&vocab, &mut rng), &mut seen, &mut valids, &mut invalids);
    }

    // Balance the two classes by downsampling the larger.
    valids.shuffle(&mut rng);
    invalids.shuffle(&mut rng);
    let per_class = valids.len().min(invalids.len());
    valids.truncate(per_class);
    invalids.truncate(per_class);

    let mut all: Vec<Sample> = valids.into_iter().chain(invalids).collect();
    all.shuffle(&mut rng);

    let val_n = ((all.len() as f64) * val_fraction) as usize;
    let val = all.split_off(all.len() - val_n.min(all.len()));

    Dataset {
        train: all,
        val,
        feature_dim: FEATURE_DIM,
    }
}
