// src/ml/data.rs - Build a labeled grammaticality dataset (read-only).
//
// Ground truth comes entirely from the existing `Validator`: we synthesize
// candidate sentences (template fills, word-order corruptions, random bags),
// ask the Validator whether each is grammatical, and encode it with the POS
// features in `features.rs`. Nothing here mutates engine state.

use lexicon_grammaticae::Validator;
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

// Seed vocabulary — small, common words that are reliably in the lexicon. The
// combinatorics over the templates produce thousands of distinct sentences.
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

fn pick<R: Rng>(cat: Cat, rng: &mut R) -> &'static str {
    let pool: &[&str] = match cat {
        Cat::Det => DET,
        Cat::Adj => ADJ,
        Cat::NounSg => NOUN_SG,
        Cat::NounPl => NOUN_PL,
        Cat::VerbPast => VERB_PAST,
        Cat::VerbSg => VERB_SG,
        Cat::VerbPl => VERB_PL,
        Cat::BeSg => BE_SG,
        Cat::Adv => ADV,
        Cat::Prep => PREP,
        Cat::PronSubj => PRON_SUBJ,
    };
    pool.choose(rng).copied().unwrap()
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

fn fill<R: Rng>(template: &[Cat], rng: &mut R) -> String {
    template
        .iter()
        .map(|c| pick(*c, rng))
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
fn random_bag<R: Rng>(rng: &mut R) -> String {
    const ALL: &[&[&str]] = &[
        DET, ADJ, NOUN_SG, NOUN_PL, VERB_PAST, VERB_SG, VERB_PL, BE_SG, ADV, PREP,
        PRON_SUBJ,
    ];
    let len = rng.gen_range(3..=6);
    (0..len)
        .map(|_| {
            let pool = ALL.choose(rng).unwrap();
            *pool.choose(rng).unwrap()
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// Build a balanced, encoded dataset by querying the Validator. `rounds` scales
/// how many candidate sentences are synthesized.
pub fn build(validator: &Validator, rounds: usize, val_fraction: f64) -> Dataset {
    let mut rng = rand::thread_rng();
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
        let sentence = fill(template, &mut rng);
        consider(sentence.clone(), &mut seen, &mut valids, &mut invalids);
        // Order-corruption negative.
        consider(shuffle_words(&sentence, &mut rng), &mut seen, &mut valids, &mut invalids);
        // Random-bag negative.
        consider(random_bag(&mut rng), &mut seen, &mut valids, &mut invalids);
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
