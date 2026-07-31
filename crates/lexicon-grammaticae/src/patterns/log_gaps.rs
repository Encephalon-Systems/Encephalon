// patterns/log_gaps.rs - Patterns recovered from validation logs (June 2026)
//
// Each pattern here closes a gap found in logs/: a real, well-formed English
// sentence the engine rejected. See logs/2026-15-06_June.md.

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    // =====================================================
    // DO-SUPPORT WH-QUESTIONS WITH A NOUN SUBJECT
    // "Why do dogs bark?"  "Where do the children play?"
    //
    // The existing q_what_do_pronoun_verb only covers PRONOUN subjects
    // ("Why do they bark?"); a full noun-phrase subject had no pattern.
    // =====================================================

    // "Why do dogs bark?"  (bare plural subject)
    lexicon.add_pattern_with_purpose("q_wh_do_nounpl_verb", vec![
        r(WordType::QuestionWord), r(WordType::VerbPl), r(WordType::NounPl), r(WordType::VerbPl)
    ], PatternPurpose::Question);

    // "Why do the dogs bark?"  (determiner + plural subject)
    lexicon.add_pattern_with_purpose("q_wh_do_det_nounpl_verb", vec![
        r(WordType::QuestionWord), r(WordType::VerbPl), r(WordType::Determiner),
        r(WordType::NounPl), r(WordType::VerbPl)
    ], PatternPurpose::Question);

    // "Why does the dog bark?"  (does + determiner + singular subject)
    lexicon.add_pattern_with_purpose("q_wh_does_det_nounsg_verb", vec![
        r(WordType::QuestionWord), r(WordType::VerbSg), r(WordType::Determiner),
        r(WordType::NounSg), r(WordType::VerbPl)
    ], PatternPurpose::Question);

    // =====================================================
    // SUBJECT WH-QUESTION WITH A PARTITIVE OBJECT
    // "Who caused all of this?"  "Who broke all of them?"
    //
    // The wh-word IS the subject (no inversion); the object is a partitive
    // "all of <pronoun>".  Mirrors part_sg3_verbpast_det_of_pron, which only
    // existed for declaratives.
    // =====================================================

    // "Who caused all of this?"
    lexicon.add_pattern_with_purpose("q_who_verbpast_det_of_pron", vec![
        r(WordType::QuestionWord), r(WordType::VerbPast), r(WordType::Determiner),
        r(WordType::Preposition), r(WordType::PronounObj)
    ], PatternPurpose::Question);

    // "Who caused all of the trouble?"
    lexicon.add_pattern_with_purpose("q_who_verbpast_det_of_det_noun", vec![
        r(WordType::QuestionWord), r(WordType::VerbPast), r(WordType::Determiner),
        r(WordType::Preposition), r(WordType::Determiner), r(WordType::NounSg)
    ], PatternPurpose::Question);

    // =====================================================
    // IMPERATIVE + INDIRECT OBJECT + BARE WH-WORD
    // "Tell me why."  "Show me how."  "Ask him when."
    //
    // A truncated wh-clause ("...why [it happened]") standing as the object.
    // =====================================================
    lexicon.add_pattern_with_purpose("imper_verb_pronoun_wh", vec![
        r(WordType::VerbPl), r(WordType::PronounObj), r(WordType::QuestionWord)
    ], PatternPurpose::Sentence);

    // =====================================================
    // EXISTENTIAL "THERE IS NO <NOUN>" (+ optional to-infinitive)
    // "There is no need."  "There is no need to do this."  "There is no point."
    //
    // "no" resolves as an Interjection/quantifier here; the existential
    // module had no "there is no <noun>" frame.
    // =====================================================

    // "There is no need."
    lexicon.add_pattern_with_purpose("existential_there_no_noun", vec![
        r(WordType::Adverb), r(WordType::VerbBe), r(WordType::Interjection), r(WordType::NounSg)
    ], PatternPurpose::Sentence);

    // "There is no need to do this."  (to-infinitive + pronoun object)
    lexicon.add_pattern_with_purpose("existential_there_no_noun_toinf_pron", vec![
        r(WordType::Adverb), r(WordType::VerbBe), r(WordType::Interjection), r(WordType::NounSg),
        r(WordType::Preposition), r(WordType::VerbPl), r(WordType::PronounObj)
    ], PatternPurpose::Sentence);

    // "There is no need to call the doctor."  (to-infinitive + det + noun object)
    lexicon.add_pattern_with_purpose("existential_there_no_noun_toinf_det_noun", vec![
        r(WordType::Adverb), r(WordType::VerbBe), r(WordType::Interjection), r(WordType::NounSg),
        r(WordType::Preposition), r(WordType::VerbPl), r(WordType::Determiner), r(WordType::NounSg)
    ], PatternPurpose::Sentence);

    // =====================================================
    // REPORTING VERB + JUSSIVE "LET" CLAUSE
    // "I say let it die."  "I say let them go."
    //
    // A bare reported jussive: "I say [let it die]" with no complementiser.
    // =====================================================
    lexicon.add_pattern_with_purpose("report_say_let_clause", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::VerbBase),
        r(WordType::PronounSubj), r(WordType::VerbPl)
    ], PatternPurpose::Sentence);

    // "I say let them go."  (object-form subject of the let-clause: them/him/her)
    lexicon.add_pattern_with_purpose("report_say_let_clause_obj", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::VerbBase),
        r(WordType::PronounObj), r(WordType::VerbPl)
    ], PatternPurpose::Sentence);
}
