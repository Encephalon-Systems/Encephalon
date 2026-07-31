// patterns/semi_modals.rs - Periphrastic / semi-modal verbs of obligation.
// "I have to leave", "She has to study", "We need to go", "You ought to rest",
// "He had to be careful".
// These pair a semi-modal (have to / need to / ought to) with a bare infinitive.
// All are COMPLETE SENTENCES.

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    let s = PatternPurpose::Sentence;
    use WordType::*;

    // The finite "have/need" form carries number; "to" is tagged Preposition.
    // (form_tag, finite verb form)
    let finite = [("vpl", VerbPl), ("vsg", VerbSg), ("vpast", VerbPast)];

    for (tag, vform) in &finite {
        // "I have to leave", "She has to leave", "He had to leave"
        lexicon.add_pattern_with_purpose(&format!("semi_{tag}_to_verb"), vec![
            r(PronounSubj), r(vform.clone()), r(Preposition), r(VerbPl),
        ], s.clone());

        // + direct object: "I have to read a book"
        lexicon.add_pattern_with_purpose(&format!("semi_{tag}_to_verb_det_noun"), vec![
            r(PronounSubj), r(vform.clone()), r(Preposition), r(VerbPl),
            r(Determiner), r(NounSg),
        ], s.clone());

        // + adverb: "I have to leave now"
        lexicon.add_pattern_with_purpose(&format!("semi_{tag}_to_verb_adv"), vec![
            r(PronounSubj), r(vform.clone()), r(Preposition), r(VerbPl), r(Adverb),
        ], s.clone());

        // + copular complement: "I have to be careful"
        lexicon.add_pattern_with_purpose(&format!("semi_{tag}_to_be_adj"), vec![
            r(PronounSubj), r(vform.clone()), r(Preposition), r(VerbBe), r(Adjective),
        ], s.clone());
    }

    // bare plural object: "We have to buy books"
    lexicon.add_pattern_with_purpose("semi_vpl_to_verb_noun_pl", vec![
        r(PronounSubj), r(VerbPl), r(Preposition), r(VerbPl), r(NounPl),
    ], s.clone());

    // =========================================================
    // NOUN-PHRASE SUBJECTS: "The student has to study"
    // =========================================================

    lexicon.add_pattern_with_purpose("semi_det_nounsg_vsg_to_verb", vec![
        r(Determiner), r(NounSg), r(VerbSg), r(Preposition), r(VerbPl),
    ], s.clone());

    lexicon.add_pattern_with_purpose("semi_det_nounpl_vpl_to_verb", vec![
        r(Determiner), r(NounPl), r(VerbPl), r(Preposition), r(VerbPl),
    ], s.clone());

    // =========================================================
    // OUGHT TO (modal auxiliary "ought" + "to" + bare infinitive)
    // "You ought to rest", "She ought to apologize", "He ought not to stay".
    // "ought" is the one modal whose infinitive is a TO-infinitive, so these
    // patterns route the Auxiliary through "to"; the validator's function-word
    // frame check rejects any bare-infinitive modal ("will/can") that reaches
    // these shapes ("he will to rest"), so a generic Auxiliary slot is safe.
    // Both subject persons are covered — PronounSubj (I/you/we/they) and
    // PronounSg3 (he/she/it) — because "she ought to apologize" is exactly the
    // case the earlier PronounSubj-only patterns missed.
    // =========================================================

    for (suffix, subj) in [("", PronounSubj), ("_sg3", PronounSg3)] {
        // "You ought to rest" / "She ought to apologize"
        lexicon.add_pattern_with_purpose(&format!("semi_ought{suffix}_to_verb"), vec![
            r(subj.clone()), r(Auxiliary), r(Preposition), r(VerbPl),
        ], s.clone());

        // + direct object: "You ought to read a book"
        lexicon.add_pattern_with_purpose(&format!("semi_ought{suffix}_to_verb_det_noun"), vec![
            r(subj.clone()), r(Auxiliary), r(Preposition), r(VerbPl), r(Determiner), r(NounSg),
        ], s.clone());

        // + adverb (incl. bare adverbial noun "home"): "You ought to leave now"
        lexicon.add_pattern_with_purpose(&format!("semi_ought{suffix}_to_verb_adv"), vec![
            r(subj.clone()), r(Auxiliary), r(Preposition), r(VerbPl), r(Adverb),
        ], s.clone());

        // + copular complement: "You ought to be careful"
        lexicon.add_pattern_with_purpose(&format!("semi_ought{suffix}_to_be_adj"), vec![
            r(subj.clone()), r(Auxiliary), r(Preposition), r(VerbBe), r(Adjective),
        ], s.clone());

        // Negation: "He ought not to stay" ("not" tags Adverb between the modal
        // and "to"). Bare-infinitive modals in this shape ("he should not to
        // stay") are still rejected by the frame check.
        lexicon.add_pattern_with_purpose(&format!("semi_ought{suffix}_not_to_verb"), vec![
            r(subj.clone()), r(Auxiliary), r(Adverb), r(Preposition), r(VerbPl),
        ], s.clone());
    }
}
