// patterns/emphasis.rs - Emphasis patterns (clefts, inversion, fronting)
// All emphasis patterns are COMPLETE SENTENCES

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::{r, o};

pub fn load(lexicon: &mut Lexicon) {
    let sentence_purpose = PatternPurpose::Sentence;
    let _fragment_purpose = PatternPurpose::Fragment;
    
    // =====================================================
    // IT-CLEFTS (expanded)
    // =====================================================
    
    // It was John who called
    lexicon.add_pattern_with_purpose("emphasis_it_was_noun_who", vec![
        r(WordType::PronounSg3), r(WordType::VerbPast), r(WordType::NounSg), r(WordType::PronounSubj), r(WordType::VerbPast)
    ], sentence_purpose.clone());
    
    // It is money that I need
    lexicon.add_pattern_with_purpose("emphasis_it_is_noun_that", vec![
        r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::NounSg), r(WordType::Conjunction), r(WordType::PronounSubj), r(WordType::VerbPl)
    ], sentence_purpose.clone());
    
    // It was yesterday that I saw her
    lexicon.add_pattern_with_purpose("emphasis_it_was_time_that", vec![
        r(WordType::PronounSg3), r(WordType::VerbPast), r(WordType::NounSg), r(WordType::Conjunction), r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::PronounObj)
    ], sentence_purpose.clone());
    
    // It was because I was tired that I left
    lexicon.add_pattern_with_purpose("emphasis_it_was_because_that", vec![
        r(WordType::PronounSg3), r(WordType::VerbPast), r(WordType::Conjunction), r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::Adjective),
        r(WordType::Conjunction), r(WordType::PronounSubj), r(WordType::VerbPast)
    ], sentence_purpose.clone());
    
    // =====================================================
    // WH-CLEFTS (pseudoclefts - expanded)
    // =====================================================
    
    // What I need is a break
    lexicon.add_pattern_with_purpose("emphasis_what_subj_need_is_noun", vec![
        r(WordType::Determiner), r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::VerbBe), r(WordType::Determiner), r(WordType::NounSg)
    ], sentence_purpose.clone());
    
    // What she did was apologize
    lexicon.add_pattern_with_purpose("emphasis_what_subj_did_was_verb", vec![
        r(WordType::Determiner), r(WordType::PronounSg3), r(WordType::VerbPast), r(WordType::VerbPast), r(WordType::VerbBe), r(WordType::VerbPl)
    ], sentence_purpose.clone());
    
    // Where he lives is a mystery
    lexicon.add_pattern_with_purpose("emphasis_where_subj_verb_is_noun", vec![
        r(WordType::Determiner), r(WordType::PronounSg3), r(WordType::VerbSg), r(WordType::VerbBe), r(WordType::Determiner), r(WordType::NounSg)
    ], sentence_purpose.clone());
    
    // Why she left remains unknown
    lexicon.add_pattern_with_purpose("emphasis_why_subj_verb_verb_adj", vec![
        r(WordType::Determiner), r(WordType::PronounSg3), r(WordType::VerbPast), r(WordType::VerbSg), r(WordType::Adjective)
    ], sentence_purpose.clone());
    
    // =====================================================
    // INVERSION FOR EMPHASIS (negative adverbials)
    // =====================================================
    
    // Never have I seen such beauty
    lexicon.add_pattern_with_purpose("emphasis_never_have_i_pastpart", vec![
        r(WordType::Adverb), r(WordType::VerbPl), r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::Determiner), r(WordType::NounSg)
    ], sentence_purpose.clone());
    
    // Rarely does he arrive on time
    lexicon.add_pattern_with_purpose("emphasis_rarely_does_sg3_verb", vec![
        r(WordType::Adverb), r(WordType::VerbSg), r(WordType::PronounSg3), r(WordType::VerbPl), r(WordType::Preposition), r(WordType::NounSg)
    ], sentence_purpose.clone());
    
    // Not only did she win, but she also broke records
    lexicon.add_pattern_with_purpose("emphasis_not_only_did_inversion", vec![
        r(WordType::Adverb), r(WordType::Adverb), r(WordType::VerbPast), r(WordType::PronounSg3), r(WordType::VerbPl),
        r(WordType::Conjunction), r(WordType::PronounSg3), r(WordType::Adverb), r(WordType::VerbPast), r(WordType::NounPl)
    ], sentence_purpose.clone());
    
    // Under no circumstances will I surrender
    lexicon.add_pattern_with_purpose("emphasis_under_no_circumstances_will", vec![
        r(WordType::Preposition), r(WordType::Adverb), r(WordType::NounPl), r(WordType::Auxiliary), r(WordType::PronounSubj), r(WordType::VerbPl)
    ], sentence_purpose.clone());
    
    // In no way is this acceptable
    lexicon.add_pattern_with_purpose("emphasis_in_no_way_is", vec![
        r(WordType::Preposition), r(WordType::Adverb), r(WordType::NounSg), r(WordType::VerbBe), r(WordType::Determiner), r(WordType::Adjective)
    ], sentence_purpose.clone());
    
    // =====================================================
    // INVERSION WITH SO/SUCH
    // =====================================================
    
    // So beautiful was she that everyone stared
    lexicon.add_pattern_with_purpose("emphasis_so_adj_was_subj_that", vec![
        r(WordType::Adverb), r(WordType::Adjective), r(WordType::VerbPast), r(WordType::PronounSg3),
        r(WordType::Conjunction), r(WordType::PronounSubj), r(WordType::VerbPast)
    ], sentence_purpose.clone());
    
    // Such was his anger that he broke the door
    lexicon.add_pattern_with_purpose("emphasis_such_was_noun_that", vec![
        r(WordType::Determiner), r(WordType::VerbPast), r(WordType::Determiner), r(WordType::NounSg),
        r(WordType::Conjunction), r(WordType::PronounSg3), r(WordType::VerbPast), r(WordType::Determiner), r(WordType::NounSg)
    ], sentence_purpose.clone());
    
    // =====================================================
    // FRONTING FOR EMPHASIS
    // =====================================================
    
    // This I believe
    lexicon.add_pattern_with_purpose("emphasis_fronting_det_pronoun_verb", vec![
        r(WordType::Determiner), r(WordType::PronounSubj), r(WordType::VerbPl)
    ], sentence_purpose.clone());
    
    // That problem, I cannot solve
    lexicon.add_pattern_with_purpose("emphasis_fronting_noun_comma", vec![
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::Adverb), r(WordType::VerbPl)
    ], sentence_purpose.clone());
    
    // To John, I gave the prize
    lexicon.add_pattern_with_purpose("emphasis_fronting_prep_noun", vec![
        r(WordType::Preposition), r(WordType::NounSg), r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::Determiner), r(WordType::NounSg)
    ], sentence_purpose.clone());
    
    // =====================================================
    // DOUBLE NEGATION FOR EMPHASIS
    // =====================================================
    
    // I cannot not help you
    lexicon.add_pattern_with_purpose("emphasis_cannot_not_verb", vec![
        r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::Adverb), r(WordType::Adverb), r(WordType::VerbPl), r(WordType::PronounObj)
    ], sentence_purpose.clone());
    
    // It is not unimportant
    lexicon.add_pattern_with_purpose("emphasis_not_un_adj", vec![
        r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::Adverb), r(WordType::Adjective)
    ], sentence_purpose.clone());
    
    // =====================================================
    // REPETITION FOR EMPHASIS
    // =====================================================
    
    // It was very, very good
    lexicon.add_pattern_with_purpose("emphasis_very_very_adj", vec![
        r(WordType::PronounSg3), r(WordType::VerbPast), r(WordType::Adverb), r(WordType::Adverb), r(WordType::Adjective)
    ], sentence_purpose.clone());
    
    // I am so, so sorry
    lexicon.add_pattern_with_purpose("emphasis_so_so_adj", vec![
        r(WordType::PronounSubj), r(WordType::VerbBe), r(WordType::Adverb), r(WordType::Adverb), r(WordType::Adjective)
    ], sentence_purpose.clone());
    
    // =====================================================
    // AUXILIARY EMPHASIS (do/did for emphasis)
    // =====================================================
    
    // I do believe you
    lexicon.add_pattern_with_purpose("emphasis_do_verb", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::VerbPl), r(WordType::PronounObj)
    ], sentence_purpose.clone());
    
    // She does work hard
    lexicon.add_pattern_with_purpose("emphasis_does_verb", vec![
        r(WordType::PronounSg3), r(WordType::VerbSg), r(WordType::VerbPl), r(WordType::Adverb)
    ], sentence_purpose.clone());
    
    // He did call me
    lexicon.add_pattern_with_purpose("emphasis_did_verb", vec![
        r(WordType::PronounSg3), r(WordType::VerbPast), r(WordType::VerbPl), r(WordType::PronounObj)
    ], sentence_purpose);
}