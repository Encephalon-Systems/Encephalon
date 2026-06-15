// src/textgen/realize.rs - Turn a POS skeleton into a concrete sentence.
//
// Content slots (nouns, verbs, adjectives, adverbs) are filled with random words
// drawn from the lexicon, so generated sentences are lexically novel. Function
// slots (determiners, be-forms, prepositions, numbers, ...) are filled from small
// closed sets, chosen number- and context-aware where agreement matters, to keep
// the candidate plausible before the Validator makes the final call.

use rand::seq::SliceRandom;
use rand::Rng;

use lexicon_grammaticae::{Lexicon, WordType};

/// Precomputed content-word pools, drawn once from the lexicon.
pub struct Realizer {
    noun_sg: Vec<String>,
    noun_pl: Vec<String>,
    adj: Vec<String>,
    adv: Vec<String>,
    verb_sg: Vec<String>,
    verb_pl: Vec<String>,
    verb_base: Vec<String>,
    verb_past: Vec<String>,
    verb_ing: Vec<String>,
}

/// Keep only clean single-token lowercase words, capped for variety/perf.
fn clean(mut words: Vec<String>, cap: usize) -> Vec<String> {
    words.retain(|w| {
        let n = w.chars().count();
        (2..=13).contains(&n) && w.chars().all(|c| c.is_ascii_lowercase())
    });
    words.truncate(cap);
    words
}

impl Realizer {
    pub fn from_lexicon(lex: &Lexicon) -> Self {
        let pool = |t: WordType| clean(lex.list_words_by_type(&t), 3000);
        Realizer {
            noun_sg: pool(WordType::NounSg),
            noun_pl: pool(WordType::NounPl),
            adj: pool(WordType::Adjective),
            adv: pool(WordType::Adverb),
            verb_sg: pool(WordType::VerbSg),
            verb_pl: pool(WordType::VerbPl),
            verb_base: pool(WordType::VerbBase),
            verb_past: pool(WordType::VerbPast),
            verb_ing: pool(WordType::VerbIng),
        }
    }

    /// Realize `skeleton` into a candidate word sequence (the caller validates).
    pub fn realize<R: Rng>(&self, skeleton: &[WordType], rng: &mut R) -> Vec<String> {
        use WordType::*;
        // Subject number, fixed when the first subject tag is realized, so a later
        // be-form agrees ("the dogs ARE", "the dog IS").
        let mut plural: Option<bool> = None;
        let mut out: Vec<String> = Vec::with_capacity(skeleton.len());

        for (i, t) in skeleton.iter().enumerate() {
            let next = skeleton.get(i + 1);
            let word: String = match t {
                Determiner => {
                    // Agree with the head noun's number so "a dogs" never appears.
                    if head_noun_plural(skeleton, i) {
                        pick(&["the", "these", "those", "my", "our", "their"], rng)
                    } else {
                        pick(&["the", "a", "this", "that", "my", "her"], rng)
                    }
                }
                NounSg => {
                    if plural.is_none() { plural = Some(false); }
                    from(&self.noun_sg, "boy", rng)
                }
                NounPl => {
                    if plural.is_none() { plural = Some(true); }
                    from(&self.noun_pl, "boys", rng)
                }
                PronounSubj => {
                    if plural.is_none() { plural = Some(true); }
                    "they".to_string()
                }
                PronounSg3 => {
                    if plural.is_none() { plural = Some(false); }
                    pick(&["he", "she", "it"], rng)
                }
                PronounObj => pick(&["them", "him", "her", "us", "me", "it"], rng),
                Adjective => from(&self.adj, "big", rng),
                Adverb => from(&self.adv, "quickly", rng),
                VerbSg => from(&self.verb_sg, "eats", rng),
                VerbPl => from(&self.verb_pl, "eat", rng),
                VerbBase => from(&self.verb_base, "eat", rng),
                VerbPast => from(&self.verb_past, "walked", rng),
                VerbIng => from(&self.verb_ing, "eating", rng),
                VerbBe => match plural {
                    Some(true) => pick(&["are", "were"], rng),
                    _ => pick(&["is", "was"], rng),
                },
                Auxiliary => pick(
                    &["will", "can", "would", "should", "may", "must", "could", "might"],
                    rng,
                ),
                Preposition => match next {
                    // "to run" (infinitive); "in running" (gerund); else a plain PP.
                    Some(VerbBase) | Some(VerbPl) => "to".to_string(),
                    Some(VerbIng) => "in".to_string(),
                    _ => pick(&["in", "on", "near", "with", "at", "under", "by"], rng),
                },
                Conjunction => pick(&["and", "or", "but"], rng),
                Number => match next {
                    Some(NounSg) => "one".to_string(),
                    _ => pick(&["three", "five", "seven", "ten"], rng),
                },
                Ordinal => pick(&["first", "second", "third", "fourth"], rng),
                QuestionWord => "what".to_string(),
                Interjection => pick(&["no", "yes", "oh", "well"], rng),
                Apostrophe => "'s".to_string(),
                Unknown => "thing".to_string(),
            };
            out.push(word);
        }
        out
    }
}

/// Whether the noun heading the NP that starts at `i` is plural — look past
/// determiners/adjectives/ordinals/numbers to the first noun.
fn head_noun_plural(skeleton: &[WordType], i: usize) -> bool {
    use WordType::*;
    for t in &skeleton[i..] {
        match t {
            NounPl => return true,
            NounSg | PronounSg3 => return false,
            Determiner | Adjective | Ordinal | Number | Apostrophe => continue,
            _ => return false,
        }
    }
    false
}

fn pick<R: Rng>(opts: &[&str], rng: &mut R) -> String {
    opts.choose(rng).unwrap().to_string()
}

fn from<R: Rng>(pool: &[String], fallback: &str, rng: &mut R) -> String {
    pool.choose(rng).cloned().unwrap_or_else(|| fallback.to_string())
}
