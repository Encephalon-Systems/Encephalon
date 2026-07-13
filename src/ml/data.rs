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
const PRON_SG3: &[&str] = &["he", "she", "it"];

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
    PronSg3,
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
    pron_sg3: Vec<String>,
}

impl Vocab {
    /// Cap per category so no single huge pool dominates and so the *subset* of
    /// words used differs from run to run (the sample is reshuffled each build).
    const POOL_CAP: usize = 400;

    pub fn from_lexicon<R: Rng>(lex: &Lexicon, rng: &mut R) -> Self {
        // Draw a clean, capped, randomized sample of single-token words for a
        // part of speech, falling back to the seed list if the lexicon is empty.
        //
        // `probe` guards against homographs: a word registered as, say, VerbPl
        // may RESOLVE as a noun in context ("they hand" → hand:NounSg) — a
        // spot-check showed only 8 of 400 raw VerbPl pool words actually
        // resolved as verbs after "they", so verb slots produced almost no
        // cleanly-tagged fills and the model never saw the shapes the
        // templates were written for. Probing each candidate in a minimal
        // context keeps only words that resolve as the intended type.
        let draw = |t: WordType,
                    fallback: &[&str],
                    probe: Option<&str>,
                    rng: &mut R|
         -> Vec<String> {
            let mut v: Vec<String> = lex
                .list_words_by_type(&t)
                .into_iter()
                .filter(|w| {
                    let n = w.chars().count();
                    (2..=14).contains(&n) && w.chars().all(|c| c.is_ascii_lowercase())
                })
                .collect();
            v.shuffle(rng);
            if let Some(ctx) = probe {
                v.retain(|w| {
                    let toks = vec![ctx.to_string(), w.clone()];
                    lex.resolve_sentence(&toks).get(1) == Some(&t)
                });
            }
            if v.is_empty() {
                return fallback.iter().map(|s| s.to_string()).collect();
            }
            v.truncate(Self::POOL_CAP);
            v
        };

        Vocab {
            det: draw(WordType::Determiner, DET, None, rng),
            adj: draw(WordType::Adjective, ADJ, Some("the"), rng),
            noun_sg: draw(WordType::NounSg, NOUN_SG, Some("the"), rng),
            noun_pl: draw(WordType::NounPl, NOUN_PL, Some("the"), rng),
            verb_past: draw(WordType::VerbPast, VERB_PAST, Some("they"), rng),
            verb_sg: draw(WordType::VerbSg, VERB_SG, Some("he"), rng),
            verb_pl: draw(WordType::VerbPl, VERB_PL, Some("they"), rng),
            // Copular be-forms are a tiny closed class; the seed set keeps the
            // singular-agreement templates meaningful.
            be_sg: BE_SG.iter().map(|s| s.to_string()).collect(),
            adv: draw(WordType::Adverb, ADV, None, rng),
            prep: draw(WordType::Preposition, PREP, None, rng),
            pron_subj: draw(WordType::PronounSubj, PRON_SUBJ, None, rng),
            pron_sg3: draw(WordType::PronounSg3, PRON_SG3, None, rng),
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
            Cat::PronSg3 => &self.pron_sg3,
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
    // Short clauses — without these, two-word sentences ("he runs") are
    // out-of-distribution and get misjudged on length alone.
    &[Cat::PronSg3, Cat::VerbSg],
    &[Cat::PronSubj, Cat::VerbPl],
    &[Cat::Det, Cat::NounSg, Cat::VerbSg],
    &[Cat::Det, Cat::NounSg, Cat::VerbPast],
    &[Cat::PronSg3, Cat::VerbSg, Cat::Adv],
    &[Cat::PronSg3, Cat::BeSg, Cat::Adj],
    &[Cat::PronSg3, Cat::VerbSg, Cat::Det, Cat::NounSg],
];

fn fill_words<'a, R: Rng>(template: &[Cat], vocab: &'a Vocab, rng: &mut R) -> Vec<&'a str> {
    template.iter().map(|c| pick(*c, vocab, rng)).collect()
}

/// Corrupt a sentence by shuffling its word order (usually breaks grammar).
fn shuffle_words<R: Rng>(sentence: &str, rng: &mut R) -> String {
    let mut words: Vec<&str> = sentence.split_whitespace().collect();
    words.shuffle(rng);
    words.join(" ")
}

/// Minimal-pair corruption: refill exactly ONE slot from a related-but-wrong
/// category. Number-bearing slots swap number ("the dogs runs", "the dog run"),
/// other slots draw from a random different category. These one-word breaks are
/// the hard negatives — a full shuffle is recognizable from gross structure
/// alone, so without minimal pairs the model never needs fine distinctions.
/// (The Validator still assigns the label: a swap that stays grammatical, e.g.
/// NounSg→NounPl in "the dogs barked", becomes a near-boundary POSITIVE.)
fn minimal_pair<R: Rng>(
    template: &[Cat],
    words: &[&str],
    vocab: &Vocab,
    rng: &mut R,
) -> String {
    let i = rng.gen_range(0..template.len());
    let wrong = match template[i] {
        Cat::VerbSg => Cat::VerbPl,
        Cat::VerbPl => Cat::VerbSg,
        Cat::NounSg => Cat::NounPl,
        Cat::NounPl => Cat::NounSg,
        Cat::Det => Cat::VerbSg,
        Cat::Adj => Cat::VerbPast,
        Cat::VerbPast => Cat::NounSg,
        Cat::BeSg => Cat::VerbPl,
        Cat::Adv => Cat::Det,
        Cat::Prep => Cat::Adj,
        // Pronoun slots swap person/number: "they run" -> "he run",
        // "he runs" -> "they runs" — the purest agreement minimal pairs.
        Cat::PronSubj => Cat::PronSg3,
        Cat::PronSg3 => Cat::PronSubj,
    };
    words
        .iter()
        .enumerate()
        .map(|(j, w)| if j == i { pick(wrong, vocab, rng) } else { w })
        .collect::<Vec<_>>()
        .join(" ")
}

/// Swap one adjacent word pair — a harder order corruption than a full shuffle
/// ("the dog barked" → "dog the barked").
fn transpose_adjacent<R: Rng>(words: &[&str], rng: &mut R) -> String {
    let mut out: Vec<&str> = words.to_vec();
    if out.len() >= 2 {
        let i = rng.gen_range(0..out.len() - 1);
        out.swap(i, i + 1);
    }
    out.join(" ")
}

/// Duplicate one word in place ("the the dog barked").
fn duplicate_word<R: Rng>(words: &[&str], rng: &mut R) -> String {
    let mut out: Vec<&str> = words.to_vec();
    if !out.is_empty() {
        let i = rng.gen_range(0..out.len());
        out.insert(i, out[i]);
    }
    out.join(" ")
}

/// A bag of random seed words (almost always ungrammatical).
fn random_bag<R: Rng>(vocab: &Vocab, rng: &mut R) -> String {
    const CATS: &[Cat] = &[
        Cat::Det, Cat::Adj, Cat::NounSg, Cat::NounPl, Cat::VerbPast, Cat::VerbSg,
        Cat::VerbPl, Cat::BeSg, Cat::Adv, Cat::Prep, Cat::PronSubj, Cat::PronSg3,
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
        let words: Vec<&str> = s.split_whitespace().collect();
        out.push(Sample { x: encode(&tags, &words), y });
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
        let words: Vec<&str> = s.split_whitespace().collect();
        let sample = Sample {
            x: encode(&tags, &words),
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
        let words = fill_words(template, &vocab, &mut rng);
        let sentence = words.join(" ");
        consider(sentence.clone(), &mut seen, &mut valids, &mut invalids);
        // Minimal-pair candidate: one slot refilled (hard near-boundary example).
        consider(minimal_pair(template, &words, &vocab, &mut rng), &mut seen, &mut valids, &mut invalids);
        // Single adjacent transposition (hard order negative).
        consider(transpose_adjacent(&words, &mut rng), &mut seen, &mut valids, &mut invalids);
        // Word duplication ("the dog dog barked").
        consider(duplicate_word(&words, &mut rng), &mut seen, &mut valids, &mut invalids);
        // Leading-word duplication ("the the dog barked") — the random
        // duplicator rarely lands on the article, so hit it directly.
        let mut led = words.clone();
        led.insert(0, led[0]);
        consider(led.join(" "), &mut seen, &mut valids, &mut invalids);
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
