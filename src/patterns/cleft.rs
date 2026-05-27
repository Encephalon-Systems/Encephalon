// patterns/cleft.rs - Cleft sentence patterns

use crate::lexicon::{Lexicon, WordType};
use super::{r, o};

pub fn load(lexicon: &mut Lexicon) {
    // =====================================================
    // IT-CLEFTS (It was X that Y)
    // =====================================================
    
    // It is/was + noun + that + clause
    lexicon.add_pattern_slots("cleft_it_is_noun_that_clause", vec![
        r(WordType::PronounSg3), r(WordType::VerbBe), o(WordType::Determiner), r(WordType::NounSg),
        r(WordType::Conjunction), r(WordType::PronounSubj), r(WordType::VerbPast)
    ]);
    
    // It is/was + pronoun + that + clause
    lexicon.add_pattern_slots("cleft_it_is_pronoun_that_clause", vec![
        r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::PronounSubj),
        r(WordType::Conjunction), r(WordType::PronounSubj), r(WordType::VerbPast)
    ]);
    
    // It is/was + noun + who + clause (for people)
    lexicon.add_pattern_slots("cleft_it_is_noun_who_clause", vec![
        r(WordType::PronounSg3), r(WordType::VerbBe), o(WordType::Determiner), r(WordType::NounSg),
        r(WordType::PronounSubj), r(WordType::VerbPast)
    ]);
    
    // It is/was + noun + where + clause (for places)
    lexicon.add_pattern_slots("cleft_it_is_noun_where_clause", vec![
        r(WordType::PronounSg3), r(WordType::VerbBe), o(WordType::Determiner), r(WordType::NounSg),
        r(WordType::Adverb), r(WordType::PronounSubj), r(WordType::VerbPast)
    ]);
    
    // It is/was + noun + when + clause (for time)
    lexicon.add_pattern_slots("cleft_it_is_noun_when_clause", vec![
        r(WordType::PronounSg3), r(WordType::VerbBe), o(WordType::Determiner), r(WordType::NounSg),
        r(WordType::Adverb), r(WordType::PronounSubj), r(WordType::VerbPast)
    ]);
    
    // It was + adjective + that + clause
    lexicon.add_pattern_slots("cleft_it_is_adj_that_clause", vec![
        r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::Adjective),
        r(WordType::Conjunction), r(WordType::PronounSubj), r(WordType::VerbPl)
    ]);
    
    // =====================================================
    // WH-CLEFTS (What X is Y)
    // =====================================================
    
    // What + subject + verb + is + noun phrase
    lexicon.add_pattern_slots("cleft_what_subj_verb_is_np", vec![
        r(WordType::Determiner), r(WordType::PronounSubj), r(WordType::VerbPl),
        r(WordType::VerbBe), o(WordType::Determiner), r(WordType::NounSg)
    ]);
    
    // What + subject + need/want + is + noun phrase
    lexicon.add_pattern_slots("cleft_what_subj_need_is_np", vec![
        r(WordType::Determiner), r(WordType::PronounSubj), r(WordType::VerbPl),
        r(WordType::VerbBe), r(WordType::NounSg)
    ]);
    
    // What + subject + verb + is + to + verb (infinitive)
    lexicon.add_pattern_slots("cleft_what_subj_verb_is_to_verb", vec![
        r(WordType::Determiner), r(WordType::PronounSubj), r(WordType::VerbPl),
        r(WordType::VerbBe), r(WordType::Preposition), r(WordType::VerbPl)
    ]);
    
    // What + subject + verb + is + -ing (gerund)
    lexicon.add_pattern_slots("cleft_what_subj_verb_is_ing", vec![
        r(WordType::Determiner), r(WordType::PronounSubj), r(WordType::VerbPl),
        r(WordType::VerbBe), r(WordType::VerbIng)
    ]);
    
    // =====================================================
    // ALL-CLEFTS (All X need is Y)
    // =====================================================
    
    // All + subject + need + is + noun phrase
    lexicon.add_pattern_slots("cleft_all_subj_need_is_np", vec![
        r(WordType::Determiner), r(WordType::PronounSubj), r(WordType::VerbPl),
        r(WordType::VerbBe), o(WordType::Determiner), r(WordType::NounSg)
    ]);
    
    // All + subject + want + is + noun phrase
    lexicon.add_pattern_slots("cleft_all_subj_want_is_np", vec![
        r(WordType::Determiner), r(WordType::PronounSubj), r(WordType::VerbPl),
        r(WordType::VerbBe), r(WordType::NounSg)
    ]);
    
    // All + subject + need + is + to + verb
    lexicon.add_pattern_slots("cleft_all_subj_need_is_to_verb", vec![
        r(WordType::Determiner), r(WordType::PronounSubj), r(WordType::VerbPl),
        r(WordType::VerbBe), r(WordType::Preposition), r(WordType::VerbPl)
    ]);
    
    // =====================================================
    // THERE-CLEFTS
    // =====================================================
    
    // There is/was + noun + that + clause
    lexicon.add_pattern_slots("cleft_there_is_noun_that_clause", vec![
        r(WordType::Adverb), r(WordType::VerbBe), o(WordType::Determiner), r(WordType::NounSg),
        r(WordType::Conjunction), r(WordType::PronounSubj), r(WordType::VerbPast)
    ]);
    
    // There is/was + noun + who + clause
    lexicon.add_pattern_slots("cleft_there_is_noun_who_clause", vec![
        r(WordType::Adverb), r(WordType::VerbBe), o(WordType::Determiner), r(WordType::NounSg),
        r(WordType::PronounSubj), r(WordType::VerbPast)
    ]);
    
    // =====================================================
    // PSEUDO-CLEFTS
    // =====================================================
    
    // The reason + is + that + clause
    lexicon.add_pattern_slots("cleft_reason_is_that_clause", vec![
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbBe),
        r(WordType::Conjunction), r(WordType::PronounSubj), r(WordType::VerbPl)
    ]);
    
    // The thing + is + that + clause
    lexicon.add_pattern_slots("cleft_thing_is_that_clause", vec![
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbBe),
        r(WordType::Conjunction), r(WordType::PronounSubj), r(WordType::VerbPl)
    ]);
    
    // The problem + is + that + clause
    lexicon.add_pattern_slots("cleft_problem_is_that_clause", vec![
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbBe),
        r(WordType::Conjunction), r(WordType::PronounSubj), r(WordType::VerbPl)
    ]);
}