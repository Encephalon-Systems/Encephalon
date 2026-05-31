// patterns/contractions.rs - Contracted forms
// These are COMPLETE SENTENCES with contractions

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::{r, o};

pub fn load(lexicon: &mut Lexicon) {
    let sentence_purpose = PatternPurpose::Sentence;
    
    // =====================================================
    // 'M (I am)
    // =====================================================
    
    // I'm ready
    lexicon.add_pattern_with_purpose("cont_im_adj", vec![
        r(WordType::PronounSubj), r(WordType::VerbBe), r(WordType::Adjective)
    ], sentence_purpose.clone());
    
    // I'm leaving
    lexicon.add_pattern_with_purpose("cont_im_ing", vec![
        r(WordType::PronounSubj), r(WordType::VerbBe), r(WordType::VerbIng)
    ], sentence_purpose.clone());
    
    // I'm a teacher
    lexicon.add_pattern_with_purpose("cont_im_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbBe), r(WordType::Determiner), r(WordType::NounSg)
    ], sentence_purpose.clone());
    
    // =====================================================
    // 'RE (you/we/they are)
    // =====================================================
    
    // You're right
    lexicon.add_pattern_with_purpose("cont_youre_adj", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Adjective)
    ], sentence_purpose.clone());
    
    // We're coming
    lexicon.add_pattern_with_purpose("cont_were_ing", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::VerbIng)
    ], sentence_purpose.clone());
    
    // They're happy
    lexicon.add_pattern_with_purpose("cont_theyre_adj", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Adjective)
    ], sentence_purpose.clone());
    
    // =====================================================
    // 'S (he/she/it is OR has)
    // =====================================================
    
    // He's coming (is)
    lexicon.add_pattern_with_purpose("cont_hes_ing", vec![
        r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::VerbIng)
    ], sentence_purpose.clone());
    
    // She's ready (is)
    lexicon.add_pattern_with_purpose("cont_shes_adj", vec![
        r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::Adjective)
    ], sentence_purpose.clone());
    
    // It's cold (is)
    lexicon.add_pattern_with_purpose("cont_its_adj", vec![
        r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::Adjective)
    ], sentence_purpose.clone());
    
    // He's gone (has)
    lexicon.add_pattern_with_purpose("cont_hes_pastpart", vec![
        r(WordType::PronounSg3), r(WordType::VerbSg), r(WordType::VerbPast)
    ], sentence_purpose.clone());
    
    // She's finished (has)
    lexicon.add_pattern_with_purpose("cont_shes_pastpart", vec![
        r(WordType::PronounSg3), r(WordType::VerbSg), r(WordType::VerbPast)
    ], sentence_purpose.clone());
    
    // =====================================================
    // 'VE (I/you/we/they have)
    // =====================================================
    
    // I've seen it
    lexicon.add_pattern_with_purpose("cont_ive_pastpart_pronoun", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::VerbPast), r(WordType::PronounObj)
    ], sentence_purpose.clone());
    
    // You've arrived
    lexicon.add_pattern_with_purpose("cont_youve_pastpart", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::VerbPast)
    ], sentence_purpose.clone());
    
    // We've finished
    lexicon.add_pattern_with_purpose("cont_weve_pastpart", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::VerbPast)
    ], sentence_purpose.clone());
    
    // They've left
    lexicon.add_pattern_with_purpose("cont_theyve_pastpart", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::VerbPast)
    ], sentence_purpose.clone());
    
    // =====================================================
    // 'LL (will)
    // =====================================================
    
    // I'll help
    lexicon.add_pattern_with_purpose("cont_ill_verb", vec![
        r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::VerbPl)
    ], sentence_purpose.clone());
    
    // You'll see
    lexicon.add_pattern_with_purpose("cont_youll_verb", vec![
        r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::VerbPl)
    ], sentence_purpose.clone());
    
    // He'll arrive
    lexicon.add_pattern_with_purpose("cont_hell_verb", vec![
        r(WordType::PronounSg3), r(WordType::Auxiliary), r(WordType::VerbPl)
    ], sentence_purpose.clone());
    
    // She'll come
    lexicon.add_pattern_with_purpose("cont_shell_verb", vec![
        r(WordType::PronounSg3), r(WordType::Auxiliary), r(WordType::VerbPl)
    ], sentence_purpose.clone());
    
    // It'll work
    lexicon.add_pattern_with_purpose("cont_itll_verb", vec![
        r(WordType::PronounSg3), r(WordType::Auxiliary), r(WordType::VerbPl)
    ], sentence_purpose.clone());
    
    // We'll go
    lexicon.add_pattern_with_purpose("cont_well_verb", vec![
        r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::VerbPl)
    ], sentence_purpose.clone());
    
    // They'll come
    lexicon.add_pattern_with_purpose("cont_theyll_verb", vec![
        r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::VerbPl)
    ], sentence_purpose.clone());
    
    // =====================================================
    // 'D (would/had)
    // =====================================================
    
    // I'd like (would)
    lexicon.add_pattern_with_purpose("cont_id_like_verb", vec![
        r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::VerbPl), r(WordType::Preposition), r(WordType::VerbPl)
    ], sentence_purpose.clone());
    
    // I'd go (would)
    lexicon.add_pattern_with_purpose("cont_id_verb", vec![
        r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::VerbPl)
    ], sentence_purpose.clone());
    
    // I'd already left (had)
    lexicon.add_pattern_with_purpose("cont_id_pastpart", vec![
        r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::Adverb), r(WordType::VerbPast)
    ], sentence_purpose.clone());
    
    // He'd better (had)
    lexicon.add_pattern_with_purpose("cont_hed_better_verb", vec![
        r(WordType::PronounSg3), r(WordType::Auxiliary), r(WordType::Adverb), r(WordType::VerbPl)
    ], sentence_purpose.clone());
    
    // =====================================================
    // N'T (negation contractions)
    // =====================================================
    
    // I don't know
    lexicon.add_pattern_with_purpose("cont_dont_verb", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Adverb), r(WordType::VerbPl)
    ], sentence_purpose.clone());
    
    // She doesn't care
    lexicon.add_pattern_with_purpose("cont_doesnt_verb", vec![
        r(WordType::PronounSg3), r(WordType::VerbSg), r(WordType::Adverb), r(WordType::VerbPl)
    ], sentence_purpose.clone());
    
    // I can't sleep
    lexicon.add_pattern_with_purpose("cont_cant_verb", vec![
        r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::Adverb), r(WordType::VerbPl)
    ], sentence_purpose.clone());
    
    // He won't come
    lexicon.add_pattern_with_purpose("cont_wont_verb", vec![
        r(WordType::PronounSg3), r(WordType::Auxiliary), r(WordType::Adverb), r(WordType::VerbPl)
    ], sentence_purpose.clone());
    
    // I haven't seen
    lexicon.add_pattern_with_purpose("cont_havent_pastpart", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Adverb), r(WordType::VerbPast)
    ], sentence_purpose.clone());
    
    // She hasn't arrived
    lexicon.add_pattern_with_purpose("cont_hasnt_pastpart", vec![
        r(WordType::PronounSg3), r(WordType::VerbSg), r(WordType::Adverb), r(WordType::VerbPast)
    ], sentence_purpose.clone());
    
    // I hadn't known
    lexicon.add_pattern_with_purpose("cont_hadnt_pastpart", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::Adverb), r(WordType::VerbPast)
    ], sentence_purpose.clone());
    
    // I wouldn't go
    lexicon.add_pattern_with_purpose("cont_wouldnt_verb", vec![
        r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::Adverb), r(WordType::VerbPl)
    ], sentence_purpose.clone());
    
    // I shouldn't speak
    lexicon.add_pattern_with_purpose("cont_shouldnt_verb", vec![
        r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::Adverb), r(WordType::VerbPl)
    ], sentence_purpose.clone());
    
    // I couldn't do it
    lexicon.add_pattern_with_purpose("cont_couldnt_verb_pronoun", vec![
        r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::Adverb), r(WordType::VerbPl), r(WordType::PronounObj)
    ], sentence_purpose.clone());
    
    // I wasn't there
    lexicon.add_pattern_with_purpose("cont_wasnt_adv", vec![
        r(WordType::PronounSubj), r(WordType::VerbBe), r(WordType::Adverb), r(WordType::Adverb)
    ], sentence_purpose.clone());
    
    // They weren't ready
    lexicon.add_pattern_with_purpose("cont_werent_adj", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Adverb), r(WordType::Adjective)
    ], sentence_purpose);
}