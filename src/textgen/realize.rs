// src/textgen/realize.rs - Turn a POS skeleton into a concrete sentence.
//
// Content slots (nouns, verbs, adjectives, adverbs) are filled with random words
// drawn from the lexicon, so generated sentences are lexically novel. Function
// slots (determiners, be-forms, prepositions, numbers, ...) are filled from small
// closed sets, chosen number- and context-aware where agreement matters, to keep
// the candidate plausible before the Validator makes the final call.

use rand::seq::SliceRandom;
use rand::Rng;

use lexicon_grammaticae::lexicon::animacy::{lookup as animacy_lookup, Animacy};
use lexicon_grammaticae::lexicon::semantics::{get_semantic_field, SemanticField};
use lexicon_grammaticae::{Lexicon, WordType};

/// Probability that a clause subject is drawn from the animate pool rather than
/// the general one. An animate subject can plausibly perform almost any verb, so
/// biasing here makes the *majority* of candidates coherent by construction
/// (instead of leaning entirely on the post-hoc sense filter). Kept below 1.0 so
/// the natural "the river flows" / "the engine runs" inanimate clauses still
/// appear; the sense filter rejects the rare inanimate+sentience-verb misfire.
const ANIMATE_SUBJECT_PROB: f64 = 0.8;

/// Precomputed content-word pools, drawn once from the lexicon.
pub struct Realizer {
    noun_sg: Vec<String>,
    noun_pl: Vec<String>,
    /// Subsets of the noun pools restricted to animate (sentient) nouns, used to
    /// fill subject slots so the subject can plausibly act. Empty-safe: when a
    /// pool is empty the realizer falls back to the general noun pool.
    animate_sg: Vec<String>,
    animate_pl: Vec<String>,
    adj: Vec<String>,
    adv: Vec<String>,
    verb_sg: Vec<String>,
    verb_pl: Vec<String>,
    verb_base: Vec<String>,
    verb_past: Vec<String>,
    verb_ing: Vec<String>,
}

/// Whether a noun denotes a sentient/animate entity, per the per-noun animacy
/// registry first and the semantic-field map as a fallback — the same two
/// signals the coherence checker trusts.
fn is_animate_noun(word: &str) -> bool {
    match animacy_lookup(word) {
        Some(Animacy::Animate) => true,
        Some(Animacy::Inanimate) => false,
        None => matches!(
            get_semantic_field(word),
            SemanticField::Human | SemanticField::Animal | SemanticField::Family
        ),
    }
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
        let noun_sg = pool(WordType::NounSg);
        let noun_pl = pool(WordType::NounPl);
        let animate_of = |ns: &[String]| -> Vec<String> {
            ns.iter().filter(|w| is_animate_noun(w)).cloned().collect()
        };
        Realizer {
            animate_sg: animate_of(&noun_sg),
            animate_pl: animate_of(&noun_pl),
            noun_sg,
            noun_pl,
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

        // Decide once whether this clause gets an animate subject, and which noun
        // slot is the subject head — so only that slot draws from the animate pool
        // (objects stay general; an animate object would invent its own nonsense,
        // e.g. "drinks a man").
        let subject_idx = subject_noun_index(skeleton);
        let animate_subject = rng.gen_bool(ANIMATE_SUBJECT_PROB);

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
                    if Some(i) == subject_idx && animate_subject {
                        from_pref(&self.animate_sg, &self.noun_sg, "boy", rng)
                    } else {
                        from(&self.noun_sg, "boy", rng)
                    }
                }
                ProperNoun => {
                    // A name is a complete singular NP that heads/agrees as 3sg.
                    if plural.is_none() { plural = Some(false); }
                    pick(&["Mary", "John", "Sarah", "David", "Anna", "Peter"], rng)
                }
                NounPl => {
                    if plural.is_none() { plural = Some(true); }
                    if Some(i) == subject_idx && animate_subject {
                        from_pref(&self.animate_pl, &self.noun_pl, "boys", rng)
                    } else {
                        from(&self.noun_pl, "boys", rng)
                    }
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

/// Index of the clause's subject head noun: the first NounSg/NounPl that appears
/// before the first verb. Returns None when no noun precedes a verb (e.g. a
/// pronoun subject, or a fragment), in which case no slot is animacy-biased.
fn subject_noun_index(skeleton: &[WordType]) -> Option<usize> {
    use WordType::*;
    for (i, t) in skeleton.iter().enumerate() {
        match t {
            NounSg | NounPl => return Some(i),
            VerbSg | VerbPl | VerbBase | VerbPast | VerbBe => return None,
            _ => {}
        }
    }
    None
}

fn pick<R: Rng>(opts: &[&str], rng: &mut R) -> String {
    opts.choose(rng).unwrap().to_string()
}

fn from<R: Rng>(pool: &[String], fallback: &str, rng: &mut R) -> String {
    pool.choose(rng).cloned().unwrap_or_else(|| fallback.to_string())
}

/// Like `from`, but prefer `primary`; fall back to `secondary` (then a literal)
/// when `primary` is empty — so an empty animate pool degrades to the general one.
fn from_pref<R: Rng>(primary: &[String], secondary: &[String], fallback: &str, rng: &mut R) -> String {
    if !primary.is_empty() {
        from(primary, fallback, rng)
    } else {
        from(secondary, fallback, rng)
    }
}
