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
pub use irregular::{is_simple_past_only, base_equals_past, correct_invented_past};
pub use irregular::{is_participle_only, participle_of_past, past_of_participle};
pub use irregular::{base_of_irregular, is_irregular_participle, participle_of_base};

pub fn load_verbs(lexicon: &mut Lexicon) {
    println!("   Loading verbs...");

    load_sublexicons(lexicon);
    load_irregular_verbs(lexicon);
    load_bulk_verbs(lexicon);
    apply_regular_rules(lexicon);

    println!("✓ Verbs loaded (with dynamic suffix rules)");
}

pub fn tag_verb_dynamically(lexicon: &Lexicon, word: &str) -> Option<WordType> {
    rules::detect_verb_form(lexicon, word)
}

/// Register the verb-classified bulk vocabulary as base verbs. Runs before
/// `apply_regular_rules` so the -s/-ed/-ing forms are generated like any other
/// regular verb.
fn load_bulk_verbs(lexicon: &mut Lexicon) {
    use crate::lexicon::bulk_vocab::{self, BulkPos};
    let mut n = 0;
    for &w in bulk_vocab::WORDS {
        if bulk_vocab::classify(w) == BulkPos::Verb {
            lexicon.add_word(w, WordType::VerbBase);
            lexicon.add_word(w, WordType::VerbPl);
            n += 1;
        }
    }
    println!("   ✓ Bulk verbs loaded ({n} base verbs)");
}

/// A verb form to write.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VerbForm {
    Base,
    Sg3,
    Past,
    Ing,
    Participle,
}

/// `base` in the asked form, from the irregular table that registers verbs
/// and the same spelling rules that generate the regular forms, so what the
/// engine writes is what it reads. "be" is the caller's: its forms agree
/// with the subject (am/is/are, was/were), which no single form can say.
pub fn inflect(base: &str, form: VerbForm) -> String {
    let b = base.to_lowercase();
    let irregular = irregular::forms_of(&b);
    let past = || match irregular {
        Some((_, p)) => p.split('/').next().unwrap_or(p).to_owned(),
        None => rules::make_ed_form(&b),
    };
    match form {
        VerbForm::Base => b.clone(),
        VerbForm::Sg3 => irregular.map_or_else(|| rules::make_s_form(&b), |(t, _)| t.to_owned()),
        VerbForm::Past => past(),
        VerbForm::Ing => rules::make_ing_form(&b),
        VerbForm::Participle => irregular::participle_of_base(&b).map_or_else(past, str::to_owned),
    }
}

#[cfg(test)]
mod tests {
    use crate::lexicon::{Lexicon, WordType};

    /// Pure nouns scrubbed from the verb sublexicon. They must tag as nouns, not
    /// verbs — a regression lock so the pollution doesn't creep back.
    const SCRUBBED_NON_VERBS: &[&str] = &[
        "bush", "carpenter", "chord", "cuckoo", "fever", "food", "goal", "guitar", "hut",
        "janitor", "joy", "karate", "language", "law", "lawsuit", "lesson", "life",
        "locker", "lullaby", "medicine", "peace", "racket", "rose", "rug", "science",
        "shawl", "sofa", "story", "symptom", "therapy", "throne", "tissue", "truth",
        "tuition", "turban", "turkey", "tuxedo", "violin", "virus", "vise", "wealth",
        "wellness", "xylophone",
        // 2026-07-16 prose-scan pass.
        "skill", "weapon",
    ];

    /// Pure adjectives scrubbed from the verb sublexicon (they had no verb
    /// sense, so the list made them V.base and generated bogus inflections like
    /// "slied"). They must now tag as adjectives, not verbs.
    const SCRUBBED_NON_VERBS_ADJ: &[&str] = &[
        "sly", "slender", "sloppy", "dual", "dynamic", "eerie", "exquisite",
        "frantic", "frugal", "glum", "gorgeous", "grand", "jovial", "kooky",
        "lethal", "lewd", "luscious", "lush", "manifold", "meager", "oblique",
        "onerous", "opulent", "ornate", "petty", "prim", "quaint", "rampant",
        "rural", "sallow", "snug", "somber", "sore", "stark", "suave", "sultry",
        "sunny", "swift", "taut", "toxic", "vagrant", "vague", "vapid",
        "vernacular", "vertical", "volatile", "wary", "wild", "wry", "lenient",
        "oral", "royal",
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

    #[test]
    fn scrubbed_adjectives_are_adjectives_not_verbs() {
        let mut lex = Lexicon::new();
        lex.load_all();
        for &w in SCRUBBED_NON_VERBS_ADJ {
            assert!(
                !lex.has_type(w, &WordType::VerbBase) && !lex.has_type(w, &WordType::VerbPl),
                "'{}' is an adjective but is still in the verb list",
                w
            );
            assert!(
                lex.has_type(w, &WordType::Adjective),
                "'{}' should be taggable as an adjective after scrubbing",
                w
            );
        }
    }
}