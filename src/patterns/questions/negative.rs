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
    // NEGATIVE WH- QUESTIONS
    // =====================================================
    
    lexicon.add_pattern_slots("neg_q_why_dont_pronoun_verb", vec![r(WordType::Determiner), r(WordType::Adverb), r(WordType::VerbPl), r(WordType::PronounSubj), r(WordType::VerbPl)]);
    lexicon.add_pattern_slots("neg_q_why_doesnt_sg3_verb", vec![r(WordType::Determiner), r(WordType::Adverb), r(WordType::VerbSg), r(WordType::PronounSg3), r(WordType::VerbPl)]);
    lexicon.add_pattern_slots("neg_q_why_didnt_pronoun_verb", vec![r(WordType::Determiner), r(WordType::Adverb), r(WordType::VerbPast), r(WordType::PronounSubj), r(WordType::VerbPl)]);
    lexicon.add_pattern_slots("neg_q_why_isnt_sg3", vec![r(WordType::Determiner), r(WordType::Adverb), r(WordType::VerbBe), r(WordType::PronounSg3)]);
    lexicon.add_pattern_slots("neg_q_what_dont_pronoun_like", vec![r(WordType::Determiner), r(WordType::Adverb), r(WordType::VerbPl), r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Preposition)]);
    
    // =====================================================
    // WHY DON'T SUGGESTIONS (expanded with object)
    // =====================================================
    
    lexicon.add_pattern_slots("neg_q_why_dont_pronoun_verb_noun", vec![
        r(WordType::Determiner), r(WordType::Adverb), r(WordType::VerbPl), 
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::NounSg)
    ]);
    
    lexicon.add_pattern_slots("neg_q_why_dont_we_verb", vec![
        r(WordType::Determiner), r(WordType::Adverb), r(WordType::VerbPl), 
        r(WordType::PronounSubj), r(WordType::VerbPl)
    ]);
}