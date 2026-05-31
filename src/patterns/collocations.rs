// patterns/collocations.rs - Common collocations (adjective+noun, verb+noun, etc.)
// These are COMPLETE SENTENCES

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::{r, o};

pub fn load(lexicon: &mut Lexicon) {
    let sentence_purpose = PatternPurpose::Sentence;
    
    // =====================================================
    // ADJECTIVE + NOUN COLLOCATIONS (complete sentences)
    // =====================================================
    
    // I have a strong opinion
    lexicon.add_pattern_with_purpose("coll_strong_opinion", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Determiner), r(WordType::Adjective), r(WordType::NounSg)
    ], sentence_purpose.clone());
    
    // She made a difficult decision
    lexicon.add_pattern_with_purpose("coll_difficult_decision", vec![
        r(WordType::PronounSg3), r(WordType::VerbPast), r(WordType::Determiner), r(WordType::Adjective), r(WordType::NounSg)
    ], sentence_purpose.clone());
    
    // This is a common mistake
    lexicon.add_pattern_with_purpose("coll_common_mistake", vec![
        r(WordType::Determiner), r(WordType::VerbBe), r(WordType::Determiner), r(WordType::Adjective), r(WordType::NounSg)
    ], sentence_purpose.clone());
    
    // It's a big problem
    lexicon.add_pattern_with_purpose("coll_big_problem", vec![
        r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::Determiner), r(WordType::Adjective), r(WordType::NounSg)
    ], sentence_purpose.clone());
    
    // That's a great idea
    lexicon.add_pattern_with_purpose("coll_great_idea", vec![
        r(WordType::Determiner), r(WordType::VerbBe), r(WordType::Determiner), r(WordType::Adjective), r(WordType::NounSg)
    ], sentence_purpose.clone());
    
    // He has a bright future
    lexicon.add_pattern_with_purpose("coll_bright_future", vec![
        r(WordType::PronounSg3), r(WordType::VerbSg), r(WordType::Determiner), r(WordType::Adjective), r(WordType::NounSg)
    ], sentence_purpose.clone());
    
    // =====================================================
    // VERB + NOUN COLLOCATIONS
    // =====================================================
    
    // I take responsibility
    lexicon.add_pattern_with_purpose("coll_take_responsibility", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::NounSg)
    ], sentence_purpose.clone());
    
    // She gives a speech
    lexicon.add_pattern_with_purpose("coll_gives_speech", vec![
        r(WordType::PronounSg3), r(WordType::VerbSg), r(WordType::Determiner), r(WordType::NounSg)
    ], sentence_purpose.clone());
    
    // He made an effort
    lexicon.add_pattern_with_purpose("coll_made_effort", vec![
        r(WordType::PronounSg3), r(WordType::VerbPast), r(WordType::Determiner), r(WordType::NounSg)
    ], sentence_purpose.clone());
    
    // They reached an agreement
    lexicon.add_pattern_with_purpose("coll_reached_agreement", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::Determiner), r(WordType::NounSg)
    ], sentence_purpose.clone());
    
    // I do business with them
    lexicon.add_pattern_with_purpose("coll_do_business", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::NounSg), r(WordType::Preposition), r(WordType::PronounObj)
    ], sentence_purpose.clone());
    
    // She pays attention
    lexicon.add_pattern_with_purpose("coll_pays_attention", vec![
        r(WordType::PronounSg3), r(WordType::VerbSg), r(WordType::NounSg)
    ], sentence_purpose.clone());
    
    // =====================================================
    // VERB + PREPOSITION COLLOCATIONS
    // =====================================================
    
    // I belong to this group
    lexicon.add_pattern_with_purpose("coll_belong_to_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Preposition), r(WordType::Determiner), r(WordType::NounSg)
    ], sentence_purpose.clone());
    
    // She depends on her family
    lexicon.add_pattern_with_purpose("coll_depends_on_noun", vec![
        r(WordType::PronounSg3), r(WordType::VerbSg), r(WordType::Preposition), r(WordType::Determiner), r(WordType::NounSg)
    ], sentence_purpose.clone());
    
    // He apologized for the mistake
    lexicon.add_pattern_with_purpose("coll_apologized_for_noun", vec![
        r(WordType::PronounSg3), r(WordType::VerbPast), r(WordType::Preposition), r(WordType::Determiner), r(WordType::NounSg)
    ], sentence_purpose.clone());
    
    // They complained about the service
    lexicon.add_pattern_with_purpose("coll_complained_about_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::Preposition), r(WordType::Determiner), r(WordType::NounSg)
    ], sentence_purpose.clone());
    
    // I agree with you
    lexicon.add_pattern_with_purpose("coll_agree_with_pronoun", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Preposition), r(WordType::PronounObj)
    ], sentence_purpose.clone());
    
    // =====================================================
    // ADJECTIVE + PREPOSITION COLLOCATIONS
    // =====================================================
    
    // I am afraid of spiders
    lexicon.add_pattern_with_purpose("coll_afraid_of_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbBe), r(WordType::Adjective), r(WordType::Preposition), r(WordType::NounPl)
    ], sentence_purpose.clone());
    
    // She is interested in art
    lexicon.add_pattern_with_purpose("coll_interested_in_noun", vec![
        r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::Adjective), r(WordType::Preposition), r(WordType::NounSg)
    ], sentence_purpose.clone());
    
    // He is good at math
    lexicon.add_pattern_with_purpose("coll_good_at_noun", vec![
        r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::Adjective), r(WordType::Preposition), r(WordType::NounSg)
    ], sentence_purpose.clone());
    
    // They are responsible for this
    lexicon.add_pattern_with_purpose("coll_responsible_for_det", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Adjective), r(WordType::Preposition), r(WordType::Determiner)
    ], sentence_purpose.clone());
    
    // I am proud of you
    lexicon.add_pattern_with_purpose("coll_proud_of_pronoun", vec![
        r(WordType::PronounSubj), r(WordType::VerbBe), r(WordType::Adjective), r(WordType::Preposition), r(WordType::PronounObj)
    ], sentence_purpose.clone());
    
    // =====================================================
    // ADVERB + ADJECTIVE COLLOCATIONS
    // =====================================================
    
    // It is absolutely necessary
    lexicon.add_pattern_with_purpose("coll_absolutely_necessary", vec![
        r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::Adverb), r(WordType::Adjective)
    ], sentence_purpose.clone());
    
    // She is extremely intelligent
    lexicon.add_pattern_with_purpose("coll_extremely_intelligent", vec![
        r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::Adverb), r(WordType::Adjective)
    ], sentence_purpose.clone());
    
    // It's highly unlikely
    lexicon.add_pattern_with_purpose("coll_highly_unlikely", vec![
        r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::Adverb), r(WordType::Adjective)
    ], sentence_purpose.clone());
    
    // He is deeply concerned
    lexicon.add_pattern_with_purpose("coll_deeply_concerned", vec![
        r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::Adverb), r(WordType::Adjective)
    ], sentence_purpose.clone());
    
    // It's strongly recommended
    lexicon.add_pattern_with_purpose("coll_strongly_recommended", vec![
        r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::Adverb), r(WordType::VerbPast)
    ], sentence_purpose);
}