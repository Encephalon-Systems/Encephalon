// patterns/be_about_to.rs - "be about to + infinitive" (imminent future).
// "He is about to leave", "We are about to start", "She was about to cry",
// "They are about to win the game".
//
// Tagging notes: "about" → Adverb, "to" → Preposition, the lexical verb resolves to
// VerbPl (bare). The copula carries agreement and tense. All COMPLETE SENTENCES.

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    let s = PatternPurpose::Sentence;
    use WordType::*;

    // "SUBJ is about to VERB"
    lexicon.add_pattern_with_purpose("about_be_about_to_vpl", vec![
        r(PronounSubj), r(VerbBe), r(Adverb), r(Preposition), r(VerbPl),
    ], s.clone());
    lexicon.add_pattern_with_purpose("about_be_about_to_vbase", vec![
        r(PronounSubj), r(VerbBe), r(Adverb), r(Preposition), r(VerbBase),
    ], s.clone());
    lexicon.add_pattern_with_purpose("about_be_about_to_vpl_det_noun", vec![
        r(PronounSubj), r(VerbBe), r(Adverb), r(Preposition), r(VerbPl), r(Determiner), r(NounSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("about_be_about_to_vpl_pronobj", vec![
        r(PronounSubj), r(VerbBe), r(Adverb), r(Preposition), r(VerbPl), r(PronounObj),
    ], s.clone());
    lexicon.add_pattern_with_purpose("about_be_about_to_vpl_adv", vec![
        r(PronounSubj), r(VerbBe), r(Adverb), r(Preposition), r(VerbPl), r(Adverb),
    ], s.clone());
    lexicon.add_pattern_with_purpose("about_be_about_to_vpl_prep_det_noun", vec![
        r(PronounSubj), r(VerbBe), r(Adverb), r(Preposition), r(VerbPl), r(Preposition), r(Determiner), r(NounSg),
    ], s.clone());

    // det+noun subject
    lexicon.add_pattern_with_purpose("about_detnoun_be_about_to_vpl", vec![
        r(Determiner), r(NounSg), r(VerbBe), r(Adverb), r(Preposition), r(VerbPl),
    ], s.clone());
    lexicon.add_pattern_with_purpose("about_detnoun_be_about_to_vpl_obj", vec![
        r(Determiner), r(NounSg), r(VerbBe), r(Adverb), r(Preposition), r(VerbPl), r(Determiner), r(NounSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("about_detnoun_pl_be_about_to_vpl", vec![
        r(Determiner), r(NounPl), r(VerbBe), r(Adverb), r(Preposition), r(VerbPl),
    ], s.clone());

    // "be on the point/verge of + gerund" (related imminence)
    lexicon.add_pattern_with_purpose("about_be_on_the_noun_of_ving", vec![
        r(PronounSubj), r(VerbBe), r(Preposition), r(Determiner), r(NounSg), r(Preposition), r(VerbIng),
    ], s.clone());
    lexicon.add_pattern_with_purpose("about_detnoun_be_on_the_noun_of_ving", vec![
        r(Determiner), r(NounSg), r(VerbBe), r(Preposition), r(Determiner), r(NounSg), r(Preposition), r(VerbIng),
    ], s.clone());

    // "be set to / be due to + VERB"
    lexicon.add_pattern_with_purpose("about_be_set_to_vpl", vec![
        r(PronounSubj), r(VerbBe), r(VerbPast), r(Preposition), r(VerbPl),
    ], s.clone());
    lexicon.add_pattern_with_purpose("about_be_about_to_vpl_det_adj_noun", vec![
        r(PronounSubj), r(VerbBe), r(Adverb), r(Preposition), r(VerbPl), r(Determiner), r(Adjective), r(NounSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("about_be_about_to_vbase_obj", vec![
        r(PronounSubj), r(VerbBe), r(Adverb), r(Preposition), r(VerbBase), r(Determiner), r(NounSg),
    ], s);
}
