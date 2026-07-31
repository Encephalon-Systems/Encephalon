// patterns/existential_indefinite.rs - existential "there" + indefinite pronoun + modifier.
// "There is something wrong", "There is nothing new", "There is someone here",
// "There is nobody home".
//
// Tagging notes: "there" → Adverb; "something"/"someone" → NounSg; "nothing" →
// Adverb (negative quantifier homograph); the post-modifier is Adjective/Adverb.
// COMPLETE SENTENCES.

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    let s = PatternPurpose::Sentence;
    use WordType::*;

    // "There is something ADJ"
    lexicon.add_pattern_with_purpose("exind_is_noun_adj", vec![
        r(Adverb), r(VerbBe), r(NounSg), r(Adjective),
    ], s.clone());
    lexicon.add_pattern_with_purpose("exind_is_noun_adv", vec![
        r(Adverb), r(VerbBe), r(NounSg), r(Adverb),
    ], s.clone());
    lexicon.add_pattern_with_purpose("exind_was_noun_adj", vec![
        r(Adverb), r(VerbBe), r(NounSg), r(Adjective),
    ], s.clone());

    // "There is nothing NEW" (nothing → Adverb)
    lexicon.add_pattern_with_purpose("exind_is_advneg_adj", vec![
        r(Adverb), r(VerbBe), r(Adverb), r(Adjective),
    ], s.clone());
    lexicon.add_pattern_with_purpose("exind_is_advneg_adv", vec![
        r(Adverb), r(VerbBe), r(Adverb), r(Adverb),
    ], s.clone());

    // "There is something to VERB"
    lexicon.add_pattern_with_purpose("exind_is_noun_to_vbase", vec![
        r(Adverb), r(VerbBe), r(NounSg), r(Preposition), r(VerbBase),
    ], s.clone());
    lexicon.add_pattern_with_purpose("exind_is_noun_to_vbase_obj", vec![
        r(Adverb), r(VerbBe), r(NounSg), r(Preposition), r(VerbBase), r(Determiner), r(NounSg),
    ], s.clone());

    // "There is something PREP NP"
    lexicon.add_pattern_with_purpose("exind_is_noun_prep_det_noun", vec![
        r(Adverb), r(VerbBe), r(NounSg), r(Preposition), r(Determiner), r(NounSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("exind_is_noun_adj_prep_det_noun", vec![
        r(Adverb), r(VerbBe), r(NounSg), r(Adjective), r(Preposition), r(Determiner), r(NounSg),
    ], s.clone());

    // "There is someone VERBing" (post-modifying participle)
    lexicon.add_pattern_with_purpose("exind_is_noun_ving", vec![
        r(Adverb), r(VerbBe), r(NounSg), r(VerbIng),
    ], s.clone());
    lexicon.add_pattern_with_purpose("exind_is_noun_ving_obj", vec![
        r(Adverb), r(VerbBe), r(NounSg), r(VerbIng), r(Determiner), r(NounSg),
    ], s.clone());

    // "There is little/much ADJ" style with adverb head
    lexicon.add_pattern_with_purpose("exind_is_advneg_to_vbase", vec![
        r(Adverb), r(VerbBe), r(Adverb), r(Preposition), r(VerbBase),
    ], s.clone());
    lexicon.add_pattern_with_purpose("exind_is_advneg_prep_det_noun", vec![
        r(Adverb), r(VerbBe), r(Adverb), r(Preposition), r(Determiner), r(NounSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("exind_is_noun_adj_adv", vec![
        r(Adverb), r(VerbBe), r(NounSg), r(Adjective), r(Adverb),
    ], s.clone());
    lexicon.add_pattern_with_purpose("exind_is_noun_wrong_prep", vec![
        r(Adverb), r(VerbBe), r(NounSg), r(Adjective), r(Preposition), r(PronounObj),
    ], s);
}
