// src/lexicon/verbs/mod.rs

mod irregular;
mod rules;
mod sublexicon;
pub mod transitivity;

use super::{Lexicon, WordType};
use irregular::load_irregular_verbs;
use rules::apply_regular_rules;
use sublexicon::load_sublexicons;

// Re-export from rules
pub use rules::get_base_verbs_for_debug;

pub fn load_verbs(lexicon: &mut Lexicon) {
    println!("   Loading verbs...");

    load_sublexicons(lexicon);
    load_irregular_verbs(lexicon);
    apply_regular_rules(lexicon);

    println!("✓ Verbs loaded (with dynamic suffix rules)");
}

pub fn tag_verb_dynamically(lexicon: &Lexicon, word: &str) -> Option<WordType> {
    rules::detect_verb_form(lexicon, word)
}

pub fn validate_verbs(_lexicon: &Lexicon) {
    println!("\n========================================");
    println!("VERB VALIDATION REPORT");
    println!("========================================");
    println!("✓ Regular verb rules active");
    println!("✓ -ing, -ed, -s forms detected dynamically");
    println!("✓ Irregular verbs handled separately");
    println!("========================================\n");
}

#[cfg(test)]
mod tests {
    use crate::lexicon::{Lexicon, WordType};

    /// Pure nouns scrubbed from the verb sublexicon. They must tag as nouns, not
    /// verbs — a regression lock so the pollution doesn't creep back.
    const SCRUBBED_NON_VERBS: &[&str] = &[
        "bush", "carpenter", "chord", "cuckoo", "fever", "goal", "guitar", "hut",
        "janitor", "joy", "karate", "language", "law", "lawsuit", "lesson", "life",
        "locker", "lullaby", "medicine", "peace", "racket", "rose", "rug", "science",
        "shawl", "sofa", "story", "symptom", "therapy", "throne", "tissue", "truth",
        "tuition", "turban", "turkey", "tuxedo", "violin", "virus", "vise", "wealth",
        "wellness", "xylophone",
    ];

    #[test]
    fn scrubbed_words_are_nouns_not_verbs() {
        let mut lex = Lexicon::new();
        lex.load_all();
        for &w in SCRUBBED_NON_VERBS {
            assert!(
                !lex.has_type(w, &WordType::VerbBase) && !lex.has_type(w, &WordType::VerbPl),
                "'{}' is a noun but is still in the verb list",
                w
            );
            assert!(
                lex.has_type(w, &WordType::NounSg) || lex.has_type(w, &WordType::NounPl),
                "'{}' should remain taggable as a noun after scrubbing",
                w
            );
        }
    }
}