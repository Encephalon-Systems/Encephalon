// patterns/reduced_relative.rs - Reduced (whiz-deletion) relative clauses, where
// the relative pronoun + "be" are dropped, leaving a participle postmodifier.
// "The man standing there is my father", "The book written by him sold well",
// "The people waiting outside were cold", "The car parked outside is mine".
//
// Tagging notes: the present-participle postmodifier → VerbIng, the past-participle
// → VerbPast (exempt from the agreement walk). The head noun's number governs the
// main verb. All are COMPLETE SENTENCES.

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    let s = PatternPurpose::Sentence;
    use WordType::*;

    // =========================================================
    // PRESENT-PARTICIPLE reduced relative ("...standing there...")
    // head noun is singular → main verb singular
    // =========================================================
    lexicon.add_pattern_with_purpose("redrel_ing_adv_be_np", vec![
        r(Determiner), r(NounSg), r(VerbIng), r(Adverb), r(VerbBe), r(PronounSubj), r(NounSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("redrel_ing_adv_be_adj", vec![
        r(Determiner), r(NounSg), r(VerbIng), r(Adverb), r(VerbBe), r(Adjective),
    ], s.clone());
    lexicon.add_pattern_with_purpose("redrel_ing_pp_be_adj", vec![
        r(Determiner), r(NounSg), r(VerbIng), r(Preposition), r(Determiner), r(NounSg), r(VerbBe), r(Adjective),
    ], s.clone());
    lexicon.add_pattern_with_purpose("redrel_ing_obj_be_adj", vec![
        r(Determiner), r(NounSg), r(VerbIng), r(Determiner), r(NounSg), r(VerbBe), r(Adjective),
    ], s.clone());
    // plural head: "The people waiting outside were cold"
    lexicon.add_pattern_with_purpose("redrel_ing_pl_adv_be_adj", vec![
        r(Determiner), r(NounPl), r(VerbIng), r(Adverb), r(VerbBe), r(Adjective),
    ], s.clone());

    // =========================================================
    // PAST-PARTICIPLE reduced relative ("...written by him...")
    // (past participle is exempt; the main verb may be past or present)
    // =========================================================
    lexicon.add_pattern_with_purpose("redrel_pp_by_obj_vpast_adv", vec![
        r(Determiner), r(NounSg), r(VerbPast), r(Preposition), r(PronounObj), r(VerbPast), r(Adverb),
    ], s.clone());
    lexicon.add_pattern_with_purpose("redrel_pp_adv_be_np", vec![
        r(Determiner), r(NounSg), r(VerbPast), r(Adverb), r(VerbBe), r(PronounSubj), r(NounSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("redrel_pp_adv_be_adj", vec![
        r(Determiner), r(NounSg), r(VerbPast), r(Adverb), r(VerbBe), r(Adjective),
    ], s.clone());
    lexicon.add_pattern_with_purpose("redrel_pp_pp_be_adj", vec![
        r(Determiner), r(NounSg), r(VerbPast), r(Preposition), r(Determiner), r(NounSg), r(VerbBe), r(Adjective),
    ], s.clone());
    lexicon.add_pattern_with_purpose("redrel_pp_by_obj_be_adj", vec![
        r(Determiner), r(NounSg), r(VerbPast), r(Preposition), r(PronounObj), r(VerbBe), r(Adjective),
    ], s.clone());
    // plural head
    lexicon.add_pattern_with_purpose("redrel_pp_pl_pp_be_adj", vec![
        r(Determiner), r(NounPl), r(VerbPast), r(Preposition), r(Determiner), r(NounSg), r(VerbBe), r(Adjective),
    ], s.clone());

    // =========================================================
    // ADJECTIVE-headed reduced relative as object position
    // "I read the book written by her"
    // =========================================================
    lexicon.add_pattern_with_purpose("redrel_obj_pp_by_obj", vec![
        r(PronounSubj), r(VerbPast), r(Determiner), r(NounSg), r(VerbPast), r(Preposition), r(PronounObj),
    ], s.clone());
    lexicon.add_pattern_with_purpose("redrel_obj_ing_adv", vec![
        r(PronounSubj), r(VerbPast), r(Determiner), r(NounSg), r(VerbIng), r(Adverb),
    ], s);
}
