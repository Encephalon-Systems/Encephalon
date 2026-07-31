// patterns/existential_modal.rs - Existential "there" with modals, perfects, and seem
// "There might be a problem", "There has been a delay", "There seems to be an issue"
// All are COMPLETE SENTENCES. ("there" is treated as Adverb, as in existential.rs)

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    let s = PatternPurpose::Sentence;

    // =========================================================
    // THERE + MODAL + BE + (DET) + NOUN
    // "There might be a problem", "There could be trouble"
    // =========================================================

    lexicon.add_pattern_with_purpose("exmod_there_modal_be_det_noun", vec![
        r(WordType::Adverb), r(WordType::Auxiliary), r(WordType::VerbBe),
        r(WordType::Determiner), r(WordType::NounSg),
    ], s.clone());

    lexicon.add_pattern_with_purpose("exmod_there_modal_be_noun_pl", vec![
        r(WordType::Adverb), r(WordType::Auxiliary), r(WordType::VerbBe),
        r(WordType::NounPl),
    ], s.clone());

    lexicon.add_pattern_with_purpose("exmod_there_modal_be_det_adj_noun", vec![
        r(WordType::Adverb), r(WordType::Auxiliary), r(WordType::VerbBe),
        r(WordType::Determiner), r(WordType::Adjective), r(WordType::NounSg),
    ], s.clone());

    // =========================================================
    // THERE + HAVE/HAS + BEEN + (DET) + NOUN
    // "There has been a delay", "There have been problems"
    // (has/have = Auxiliary, been = VerbBe)
    // =========================================================

    lexicon.add_pattern_with_purpose("exmod_there_aux_been_det_noun", vec![
        r(WordType::Adverb), r(WordType::Auxiliary), r(WordType::VerbBe),
        r(WordType::Determiner), r(WordType::NounSg),
    ], s.clone());

    lexicon.add_pattern_with_purpose("exmod_there_aux_been_noun_pl", vec![
        r(WordType::Adverb), r(WordType::Auxiliary), r(WordType::VerbBe),
        r(WordType::NounPl),
    ], s.clone());

    // "has"/"have" tag as finite verbs (VerbSg/VerbPl) and "been" as VerbPast,
    // so the present-perfect existential also needs these literal tag sequences.
    lexicon.add_pattern_with_purpose("exmod_there_hasv_been_det_noun", vec![
        r(WordType::Adverb), r(WordType::VerbSg), r(WordType::VerbPast),
        r(WordType::Determiner), r(WordType::NounSg),
    ], s.clone());

    lexicon.add_pattern_with_purpose("exmod_there_havev_been_det_noun", vec![
        r(WordType::Adverb), r(WordType::VerbPl), r(WordType::VerbPast),
        r(WordType::Determiner), r(WordType::NounSg),
    ], s.clone());

    lexicon.add_pattern_with_purpose("exmod_there_hasv_been_noun_pl", vec![
        r(WordType::Adverb), r(WordType::VerbPl), r(WordType::VerbPast),
        r(WordType::NounPl),
    ], s.clone());

    // =========================================================
    // THERE + SEEM/APPEAR + TO BE + (DET) + NOUN
    // "There seems to be an issue", "There appear to be errors"
    // =========================================================

    lexicon.add_pattern_with_purpose("exmod_there_seem_to_be_det_noun", vec![
        r(WordType::Adverb), r(WordType::VerbSg), r(WordType::Preposition),
        r(WordType::VerbBe), r(WordType::Determiner), r(WordType::NounSg),
    ], s.clone());

    lexicon.add_pattern_with_purpose("exmod_there_seem_to_be_noun_pl", vec![
        r(WordType::Adverb), r(WordType::VerbPl), r(WordType::Preposition),
        r(WordType::VerbBe), r(WordType::NounPl),
    ], s.clone());

    // =========================================================
    // THERE + USED TO BE / GOING TO BE
    // "There used to be a shop here"
    // =========================================================

    lexicon.add_pattern_with_purpose("exmod_there_usedto_be_det_noun_adv", vec![
        r(WordType::Adverb), r(WordType::VerbPast), r(WordType::Preposition),
        r(WordType::VerbBe), r(WordType::Determiner), r(WordType::NounSg),
        r(WordType::Adverb),
    ], s.clone());

    // =========================================================
    // THERE + BE + NOUN + PREP PHRASE (location)
    // "There is a cat on the roof"
    // =========================================================

    lexicon.add_pattern_with_purpose("exmod_there_modal_be_det_noun_prep_det_noun", vec![
        r(WordType::Adverb), r(WordType::Auxiliary), r(WordType::VerbBe),
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::Preposition),
        r(WordType::Determiner), r(WordType::NounSg),
    ], s.clone());

    // =========================================================
    // THERE + BE + NUMBER + NOUN
    // "There were three people waiting", "There are two options"
    // =========================================================

    lexicon.add_pattern_with_purpose("exmod_there_be_num_noun_pl", vec![
        r(WordType::Adverb), r(WordType::VerbBe), r(WordType::Number),
        r(WordType::NounPl),
    ], s.clone());

    lexicon.add_pattern_with_purpose("exmod_there_modal_be_num_noun_pl", vec![
        r(WordType::Adverb), r(WordType::Auxiliary), r(WordType::VerbBe),
        r(WordType::Number), r(WordType::NounPl),
    ], s);
}
