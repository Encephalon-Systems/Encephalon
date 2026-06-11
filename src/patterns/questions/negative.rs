// patterns/questions/negative.rs - Negative questions (isn't, aren't, doesn't, etc.)

use crate::lexicon::{Lexicon, WordType};
use super::super::r;

pub fn load(lexicon: &mut Lexicon) {
    // =====================================================
    // NEGATIVE QUESTIONS - BE VERBS
    // =====================================================
    
    // Isn't he/she/it...?
    lexicon.add_pattern_slots("neg_q_isnt_sg3", vec![r(WordType::VerbBe), r(WordType::Adverb), r(WordType::PronounSg3)]);
    lexicon.add_pattern_slots("neg_q_isnt_sg3_adj", vec![r(WordType::VerbBe), r(WordType::Adverb), r(WordType::PronounSg3), r(WordType::Adjective)]);
    lexicon.add_pattern_slots("neg_q_isnt_sg3_ing", vec![r(WordType::VerbBe), r(WordType::Adverb), r(WordType::PronounSg3), r(WordType::VerbIng)]);
    lexicon.add_pattern_slots("neg_q_isnt_noun_sg", vec![r(WordType::VerbBe), r(WordType::Adverb), r(WordType::NounSg)]);
    
    // Aren't you/we/they...?
    lexicon.add_pattern_slots("neg_q_arent_pronoun", vec![r(WordType::VerbPl), r(WordType::Adverb), r(WordType::PronounSubj)]);
    lexicon.add_pattern_slots("neg_q_arent_pronoun_adj", vec![r(WordType::VerbPl), r(WordType::Adverb), r(WordType::PronounSubj), r(WordType::Adjective)]);
    lexicon.add_pattern_slots("neg_q_arent_pronoun_ing", vec![r(WordType::VerbPl), r(WordType::Adverb), r(WordType::PronounSubj), r(WordType::VerbIng)]);
    lexicon.add_pattern_slots("neg_q_arent_noun_pl", vec![r(WordType::VerbPl), r(WordType::Adverb), r(WordType::NounPl)]);
    
    // Wasn't he/she/it...?
    lexicon.add_pattern_slots("neg_q_wasnt_sg3", vec![r(WordType::VerbBe), r(WordType::Adverb), r(WordType::PronounSg3)]);
    lexicon.add_pattern_slots("neg_q_wasnt_noun_sg", vec![r(WordType::VerbBe), r(WordType::Adverb), r(WordType::NounSg)]);
    
    // Weren't you/we/they...?
    lexicon.add_pattern_slots("neg_q_werent_pronoun", vec![r(WordType::VerbPl), r(WordType::Adverb), r(WordType::PronounSubj)]);
    lexicon.add_pattern_slots("neg_q_werent_noun_pl", vec![r(WordType::VerbPl), r(WordType::Adverb), r(WordType::NounPl)]);
    
    // =====================================================
    // NEGATIVE QUESTIONS - DO/DOES/DID
    // =====================================================
    
    // Doesn't he/she/it...?
    lexicon.add_pattern_slots("neg_q_doesnt_sg3_verb", vec![r(WordType::VerbSg), r(WordType::Adverb), r(WordType::PronounSg3), r(WordType::VerbPl)]);
    lexicon.add_pattern_slots("neg_q_doesnt_sg3_verb_noun", vec![r(WordType::VerbSg), r(WordType::Adverb), r(WordType::PronounSg3), r(WordType::VerbPl), r(WordType::NounSg)]);
    lexicon.add_pattern_slots("neg_q_doesnt_noun_sg_verb", vec![r(WordType::VerbSg), r(WordType::Adverb), r(WordType::NounSg), r(WordType::VerbPl)]);
    
    // Don't I/you/we/they...?
    lexicon.add_pattern_slots("neg_q_dont_pronoun_verb", vec![r(WordType::VerbPl), r(WordType::Adverb), r(WordType::PronounSubj), r(WordType::VerbPl)]);
    lexicon.add_pattern_slots("neg_q_dont_pronoun_verb_noun", vec![r(WordType::VerbPl), r(WordType::Adverb), r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::NounSg)]);
    lexicon.add_pattern_slots("neg_q_dont_noun_pl_verb", vec![r(WordType::VerbPl), r(WordType::Adverb), r(WordType::NounPl), r(WordType::VerbPl)]);
    
    // Didn't...?
    lexicon.add_pattern_slots("neg_q_didnt_pronoun_verb", vec![r(WordType::VerbPast), r(WordType::Adverb), r(WordType::PronounSubj), r(WordType::VerbPl)]);
    lexicon.add_pattern_slots("neg_q_didnt_pronoun_verb_noun", vec![r(WordType::VerbPast), r(WordType::Adverb), r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::NounSg)]);
    lexicon.add_pattern_slots("neg_q_didnt_sg3_verb", vec![r(WordType::VerbPast), r(WordType::Adverb), r(WordType::PronounSg3), r(WordType::VerbPl)]);
    lexicon.add_pattern_slots("neg_q_didnt_noun_sg_verb", vec![r(WordType::VerbPast), r(WordType::Adverb), r(WordType::NounSg), r(WordType::VerbPl)]);
    
    // =====================================================
    // NEGATIVE QUESTIONS - MODAL VERBS
    // =====================================================
    
    // Can't...?
    lexicon.add_pattern_slots("neg_q_cant_pronoun_verb", vec![r(WordType::Auxiliary), r(WordType::Adverb), r(WordType::PronounSubj), r(WordType::VerbPl)]);
    lexicon.add_pattern_slots("neg_q_cant_pronoun_verb_noun", vec![r(WordType::Auxiliary), r(WordType::Adverb), r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::NounSg)]);
    lexicon.add_pattern_slots("neg_q_cant_sg3_verb", vec![r(WordType::Auxiliary), r(WordType::Adverb), r(WordType::PronounSg3), r(WordType::VerbPl)]);
    
    // Won't...?
    lexicon.add_pattern_slots("neg_q_wont_pronoun_verb", vec![r(WordType::Auxiliary), r(WordType::Adverb), r(WordType::PronounSubj), r(WordType::VerbPl)]);
    lexicon.add_pattern_slots("neg_q_wont_pronoun_verb_noun", vec![r(WordType::Auxiliary), r(WordType::Adverb), r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::NounSg)]);
    
    // Shouldn't...?
    lexicon.add_pattern_slots("neg_q_shouldnt_pronoun_verb", vec![r(WordType::Auxiliary), r(WordType::Adverb), r(WordType::PronounSubj), r(WordType::VerbPl)]);
    lexicon.add_pattern_slots("neg_q_shouldnt_sg3_verb", vec![r(WordType::Auxiliary), r(WordType::Adverb), r(WordType::PronounSg3), r(WordType::VerbPl)]);
    
    // Couldn't...?
    lexicon.add_pattern_slots("neg_q_couldnt_pronoun_verb", vec![r(WordType::Auxiliary), r(WordType::Adverb), r(WordType::PronounSubj), r(WordType::VerbPl)]);
    
    // Wouldn't...?
    lexicon.add_pattern_slots("neg_q_wouldnt_pronoun_verb", vec![r(WordType::Auxiliary), r(WordType::Adverb), r(WordType::PronounSubj), r(WordType::VerbPl)]);
    
    // =====================================================
    // PERFECT-TENSE NEGATIVE QUESTIONS (have/has/had + not + ...)
    // After contraction expansion "haven't" -> have/not, so these match
    // VerbPl/VerbSg/VerbPast + Adverb + subject + past participle.
    // =====================================================

    // Haven't you finished? / Haven't they left?
    lexicon.add_pattern_slots("neg_q_havent_pronoun_pastpart", vec![r(WordType::VerbPl), r(WordType::Adverb), r(WordType::PronounSubj), r(WordType::VerbPast)]);
    lexicon.add_pattern_slots("neg_q_havent_pronoun_pastpart_noun", vec![r(WordType::VerbPl), r(WordType::Adverb), r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::NounSg)]);
    lexicon.add_pattern_slots("neg_q_havent_noun_pl_pastpart", vec![r(WordType::VerbPl), r(WordType::Adverb), r(WordType::NounPl), r(WordType::VerbPast)]);

    // Hasn't she arrived? / Hasn't it started?
    lexicon.add_pattern_slots("neg_q_hasnt_sg3_pastpart", vec![r(WordType::VerbSg), r(WordType::Adverb), r(WordType::PronounSg3), r(WordType::VerbPast)]);
    lexicon.add_pattern_slots("neg_q_hasnt_sg3_pastpart_noun", vec![r(WordType::VerbSg), r(WordType::Adverb), r(WordType::PronounSg3), r(WordType::VerbPast), r(WordType::NounSg)]);
    lexicon.add_pattern_slots("neg_q_hasnt_noun_sg_pastpart", vec![r(WordType::VerbSg), r(WordType::Adverb), r(WordType::NounSg), r(WordType::VerbPast)]);

    // Hadn't you left? / Hadn't he gone?
    lexicon.add_pattern_slots("neg_q_hadnt_pronoun_pastpart", vec![r(WordType::VerbPast), r(WordType::Adverb), r(WordType::PronounSubj), r(WordType::VerbPast)]);
    lexicon.add_pattern_slots("neg_q_hadnt_sg3_pastpart", vec![r(WordType::VerbPast), r(WordType::Adverb), r(WordType::PronounSg3), r(WordType::VerbPast)]);

    // =====================================================
    // MODAL + BE NEGATIVE QUESTIONS
    // Can't he be reasonable? / Won't she be ready?
    // =====================================================

    lexicon.add_pattern_slots("neg_q_modal_be_pronoun_adj", vec![r(WordType::Auxiliary), r(WordType::Adverb), r(WordType::PronounSubj), r(WordType::VerbBe), r(WordType::Adjective)]);
    lexicon.add_pattern_slots("neg_q_modal_be_sg3_adj", vec![r(WordType::Auxiliary), r(WordType::Adverb), r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::Adjective)]);

    // =====================================================
    // DEMONSTRATIVE-SUBJECT NEGATIVE QUESTIONS
    // Isn't that great? / Wasn't that nice?
    // The demonstrative subject tags as a Determiner standing alone, and the
    // following predicative adjective stays an adjective. (The verbal variant
    // "Wouldn't that help?" is not handled: after a demonstrative Det the
    // resolver tags the verb as a noun — "that help[N.sg]" — so it can't match
    // reliably without a tagger change.)
    // =====================================================

    lexicon.add_pattern_slots("neg_q_isnt_demo_adj", vec![r(WordType::VerbBe), r(WordType::Adverb), r(WordType::Determiner), r(WordType::Adjective)]);

    // =====================================================
    // ADVERBIAL-COMPLEMENT BE NEGATIVES
    // Isn't he here? / Aren't they there? / Why isn't she here?
    // (locative/temporal adverb predicate rather than an adjective)
    // =====================================================

    lexicon.add_pattern_slots("neg_q_isnt_sg3_adv", vec![r(WordType::VerbBe), r(WordType::Adverb), r(WordType::PronounSg3), r(WordType::Adverb)]);
    lexicon.add_pattern_slots("neg_q_arent_pronoun_adv", vec![r(WordType::VerbPl), r(WordType::Adverb), r(WordType::PronounSubj), r(WordType::Adverb)]);
    lexicon.add_pattern_slots("neg_q_wasnt_sg3_adv", vec![r(WordType::VerbBe), r(WordType::Adverb), r(WordType::PronounSg3), r(WordType::Adverb)]);

    // =====================================================
    // NEGATIVE WH- QUESTIONS (corrected for QuestionWord + expansion)
    // "why" tags as QuestionWord, and "don't" expands to do/not, so the
    // shape is: QWord + (do/does/did/modal/be) + not + subject + verb.
    // =====================================================

    // Why don't we leave? / Why don't you call?
    lexicon.add_pattern_slots("neg_q_why_dont_subj_verb", vec![r(WordType::QuestionWord), r(WordType::VerbPl), r(WordType::Adverb), r(WordType::PronounSubj), r(WordType::VerbPl)]);
    lexicon.add_pattern_slots("neg_q_why_dont_subj_verb_noun", vec![r(WordType::QuestionWord), r(WordType::VerbPl), r(WordType::Adverb), r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::NounSg)]);

    // Why doesn't he call?
    lexicon.add_pattern_slots("neg_q_why_doesnt_sg3_verb", vec![r(WordType::QuestionWord), r(WordType::VerbSg), r(WordType::Adverb), r(WordType::PronounSg3), r(WordType::VerbPl)]);
    lexicon.add_pattern_slots("neg_q_why_doesnt_sg3_verb_noun", vec![r(WordType::QuestionWord), r(WordType::VerbSg), r(WordType::Adverb), r(WordType::PronounSg3), r(WordType::VerbPl), r(WordType::NounSg)]);

    // Why didn't you call? / Why didn't he go?
    lexicon.add_pattern_slots("neg_q_why_didnt_subj_verb", vec![r(WordType::QuestionWord), r(WordType::VerbPast), r(WordType::Adverb), r(WordType::PronounSubj), r(WordType::VerbPl)]);
    lexicon.add_pattern_slots("neg_q_why_didnt_sg3_verb", vec![r(WordType::QuestionWord), r(WordType::VerbPast), r(WordType::Adverb), r(WordType::PronounSg3), r(WordType::VerbPl)]);

    // Why isn't he ready? / Why aren't they here?
    lexicon.add_pattern_slots("neg_q_why_isnt_sg3", vec![r(WordType::QuestionWord), r(WordType::VerbBe), r(WordType::Adverb), r(WordType::PronounSg3)]);
    lexicon.add_pattern_slots("neg_q_why_isnt_sg3_adj", vec![r(WordType::QuestionWord), r(WordType::VerbBe), r(WordType::Adverb), r(WordType::PronounSg3), r(WordType::Adjective)]);
    lexicon.add_pattern_slots("neg_q_why_arent_subj", vec![r(WordType::QuestionWord), r(WordType::VerbPl), r(WordType::Adverb), r(WordType::PronounSubj)]);
    lexicon.add_pattern_slots("neg_q_why_arent_subj_adj", vec![r(WordType::QuestionWord), r(WordType::VerbPl), r(WordType::Adverb), r(WordType::PronounSubj), r(WordType::Adjective)]);
    // Why isn't he here? / Why aren't they there? (adverbial predicate)
    lexicon.add_pattern_slots("neg_q_why_isnt_sg3_adv", vec![r(WordType::QuestionWord), r(WordType::VerbBe), r(WordType::Adverb), r(WordType::PronounSg3), r(WordType::Adverb)]);
    lexicon.add_pattern_slots("neg_q_why_arent_subj_adv", vec![r(WordType::QuestionWord), r(WordType::VerbPl), r(WordType::Adverb), r(WordType::PronounSubj), r(WordType::Adverb)]);

    // Why can't you wait? / Why won't he stay?
    lexicon.add_pattern_slots("neg_q_why_modal_subj_verb", vec![r(WordType::QuestionWord), r(WordType::Auxiliary), r(WordType::Adverb), r(WordType::PronounSubj), r(WordType::VerbPl)]);
    lexicon.add_pattern_slots("neg_q_why_modal_sg3_verb", vec![r(WordType::QuestionWord), r(WordType::Auxiliary), r(WordType::Adverb), r(WordType::PronounSg3), r(WordType::VerbPl)]);

    // Why haven't you called? / Why hasn't she arrived?
    lexicon.add_pattern_slots("neg_q_why_havent_subj_pastpart", vec![r(WordType::QuestionWord), r(WordType::VerbPl), r(WordType::Adverb), r(WordType::PronounSubj), r(WordType::VerbPast)]);
    lexicon.add_pattern_slots("neg_q_why_hasnt_sg3_pastpart", vec![r(WordType::QuestionWord), r(WordType::VerbSg), r(WordType::Adverb), r(WordType::PronounSg3), r(WordType::VerbPast)]);
}