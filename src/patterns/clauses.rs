// patterns/clauses.rs - Adverbial clauses and clause combinations

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::{r, o};

pub fn load(lexicon: &mut Lexicon) {
    let sentence = PatternPurpose::Sentence;
    
    // =====================================================
    // TIME CLAUSES (when, while, as soon as, before, after, until)
    // =====================================================
    
    // When I arrived, they left
    lexicon.add_pattern_with_purpose("clause_when_sentence", vec![
        r(WordType::Conjunction), r(WordType::PronounSubj), r(WordType::VerbPast),
        r(WordType::PronounSubj), r(WordType::VerbPast), o(WordType::Determiner), o(WordType::NounSg)
    ], sentence.clone());
    
    // While she was sleeping, I cooked
    lexicon.add_pattern_with_purpose("clause_while_sentence", vec![
        r(WordType::Conjunction), r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::VerbIng),
        r(WordType::PronounSubj), r(WordType::VerbPast), o(WordType::Determiner), o(WordType::NounSg)
    ], sentence.clone());
    
    // Before you leave, call me
    lexicon.add_pattern_with_purpose("clause_before_sentence", vec![
        r(WordType::Conjunction), r(WordType::PronounSubj), r(WordType::VerbPl),
        r(WordType::VerbPl), r(WordType::PronounObj)
    ], sentence.clone());
    
    // After they finished, we started
    lexicon.add_pattern_with_purpose("clause_after_sentence", vec![
        r(WordType::Conjunction), r(WordType::PronounSubj), r(WordType::VerbPast),
        r(WordType::PronounSubj), r(WordType::VerbPast), o(WordType::Determiner), o(WordType::NounSg)
    ], sentence.clone());
    
    // Wait until I come back
    lexicon.add_pattern_with_purpose("clause_until_sentence", vec![
        r(WordType::VerbPl), r(WordType::Conjunction), r(WordType::PronounSubj), r(WordType::VerbPl),
        r(WordType::Adverb)
    ], sentence.clone());
    
    // As soon as she arrives, we'll leave
    lexicon.add_pattern_with_purpose("clause_as_soon_as_sentence", vec![
        r(WordType::Conjunction), r(WordType::Adverb), r(WordType::Conjunction),
        r(WordType::PronounSg3), r(WordType::VerbSg), r(WordType::PronounSubj), 
        r(WordType::Auxiliary), r(WordType::VerbPl)
    ], sentence.clone());
    
    // By the time you get here, it will be over
    lexicon.add_pattern_with_purpose("clause_by_the_time", vec![
        r(WordType::Preposition), r(WordType::Determiner), r(WordType::NounSg),
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Adverb),
        r(WordType::PronounSg3), r(WordType::Auxiliary), r(WordType::VerbBe), r(WordType::Adverb)
    ], sentence.clone());
    
    // Whenever I see her, I smile
    lexicon.add_pattern_with_purpose("clause_whenever", vec![
        r(WordType::Conjunction), r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::PronounObj),
        r(WordType::PronounSubj), r(WordType::VerbPl)
    ], sentence.clone());
    
    // =====================================================
    // REASON CLAUSES (because, since, as)
    // =====================================================
    
    // Because it was raining, we stayed home
    lexicon.add_pattern_with_purpose("clause_because_sentence", vec![
        r(WordType::Conjunction), r(WordType::PronounSg3), r(WordType::VerbPast), r(WordType::VerbIng),
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::Adverb)
    ], sentence.clone());
    
    // Since you're here, let's start
    lexicon.add_pattern_with_purpose("clause_since_sentence", vec![
        r(WordType::Conjunction), r(WordType::PronounSubj), r(WordType::VerbBe), r(WordType::Adverb),
        r(WordType::VerbPl), r(WordType::PronounObj), r(WordType::VerbPl)
    ], sentence.clone());
    
    // As I was tired, I went to bed
    lexicon.add_pattern_with_purpose("clause_as_reason", vec![
        r(WordType::Conjunction), r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::Adjective),
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::Preposition), r(WordType::NounSg)
    ], sentence.clone());
    
    // Due to the rain, the game was canceled
    lexicon.add_pattern_with_purpose("clause_due_to", vec![
        r(WordType::Preposition), r(WordType::Preposition), r(WordType::Determiner), r(WordType::NounSg),
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbPast), r(WordType::VerbPast)
    ], sentence.clone());
    
    // =====================================================
    // PURPOSE CLAUSES (so that, in order that)
    // =====================================================
    
    // I studied so that I could pass
    lexicon.add_pattern_with_purpose("clause_so_that_sentence", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::Conjunction), r(WordType::Conjunction),
        r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::VerbPl)
    ], sentence.clone());
    
    // He left early in order to avoid traffic
    lexicon.add_pattern_with_purpose("clause_in_order_to", vec![
        r(WordType::PronounSg3), r(WordType::VerbPast), r(WordType::Adverb),
        r(WordType::Preposition), r(WordType::NounSg), r(WordType::Preposition), r(WordType::VerbPl), r(WordType::NounSg)
    ], sentence.clone());
    
    // She spoke loudly so that everyone could hear
    lexicon.add_pattern_with_purpose("clause_so_that_modal", vec![
        r(WordType::PronounSg3), r(WordType::VerbPast), r(WordType::Adverb),
        r(WordType::Conjunction), r(WordType::Conjunction), r(WordType::PronounSubj),
        r(WordType::Auxiliary), r(WordType::VerbPl)
    ], sentence.clone());
    
    // =====================================================
    // CONCESSION CLAUSES (although, even though, though)
    // =====================================================
    
    // Although it was cold, we went out
    lexicon.add_pattern_with_purpose("clause_although_sentence", vec![
        r(WordType::Conjunction), r(WordType::PronounSg3), r(WordType::VerbPast), r(WordType::Adjective),
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::Adverb)
    ], sentence.clone());
    
    // Even though she was tired, she continued working
    lexicon.add_pattern_with_purpose("clause_even_though_sentence", vec![
        r(WordType::Adverb), r(WordType::Conjunction),
        r(WordType::PronounSg3), r(WordType::VerbPast), r(WordType::Adjective),
        r(WordType::PronounSg3), r(WordType::VerbPast), r(WordType::VerbIng)
    ], sentence.clone());
    
    // Though he tried hard, he failed
    lexicon.add_pattern_with_purpose("clause_though_sentence", vec![
        r(WordType::Conjunction), r(WordType::PronounSg3), r(WordType::VerbPast), r(WordType::Adverb),
        r(WordType::PronounSg3), r(WordType::VerbPast)
    ], sentence.clone());
    
    // Despite the rain, we enjoyed the trip
    lexicon.add_pattern_with_purpose("clause_despite_noun", vec![
        r(WordType::Preposition), r(WordType::Determiner), r(WordType::NounSg),
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::Determiner), r(WordType::NounSg)
    ], sentence.clone());
    
    // In spite of the delay, we arrived on time
    lexicon.add_pattern_with_purpose("clause_in_spite_of", vec![
        r(WordType::Preposition), r(WordType::NounSg), r(WordType::Preposition), r(WordType::Determiner), r(WordType::NounSg),
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::Preposition), r(WordType::NounSg)
    ], sentence.clone());
    
    // =====================================================
    // CONTRAST CLAUSES (whereas, while)
    // =====================================================
    
    // Whereas I like coffee, she prefers tea
    lexicon.add_pattern_with_purpose("clause_whereas_sentence", vec![
        r(WordType::Conjunction), r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::NounSg),
        r(WordType::PronounSg3), r(WordType::VerbSg), r(WordType::NounSg)
    ], sentence.clone());
    
    // While I enjoy action movies, she likes romances
    lexicon.add_pattern_with_purpose("clause_while_contrast", vec![
        r(WordType::Conjunction), r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::NounPl),
        r(WordType::PronounSg3), r(WordType::VerbSg), r(WordType::NounPl)
    ], sentence.clone());
    
    // =====================================================
    // CONDITION CLAUSES (if, unless, provided that)
    // =====================================================
    
    // If you need help, call me
    lexicon.add_pattern_with_purpose("clause_if_imperative", vec![
        r(WordType::Conjunction), r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::NounSg),
        r(WordType::VerbPl), r(WordType::PronounObj)
    ], sentence.clone());
    
    // Unless it rains, we'll go
    lexicon.add_pattern_with_purpose("clause_unless_future", vec![
        r(WordType::Conjunction), r(WordType::PronounSg3), r(WordType::VerbSg),
        r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::VerbPl)
    ], sentence.clone());
    
    // Provided that you apologize, I'll forgive you
    lexicon.add_pattern_with_purpose("clause_provided_that", vec![
        r(WordType::VerbPast), r(WordType::Conjunction), r(WordType::PronounSubj), r(WordType::VerbPl),
        r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::VerbPl), r(WordType::PronounObj)
    ], sentence.clone());
    
    // =====================================================
    // RESULT CLAUSES (so...that, such...that)
    // =====================================================
    
    // It was so hot that we stayed inside
    lexicon.add_pattern_with_purpose("clause_so_adj_that", vec![
        r(WordType::PronounSg3), r(WordType::VerbPast), r(WordType::Adverb), r(WordType::Adjective),
        r(WordType::Conjunction), r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::Adverb)
    ], sentence.clone());
    
    // She ran so fast that no one could catch her
    lexicon.add_pattern_with_purpose("clause_so_adv_that", vec![
        r(WordType::PronounSg3), r(WordType::VerbPast), r(WordType::Adverb), r(WordType::Adverb),
        r(WordType::Conjunction), r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::VerbPl), r(WordType::PronounObj)
    ], sentence.clone());
    
    // It was such a good movie that I watched it twice
    lexicon.add_pattern_with_purpose("clause_such_that", vec![
        r(WordType::PronounSg3), r(WordType::VerbPast), r(WordType::Determiner), r(WordType::Adjective), r(WordType::NounSg),
        r(WordType::Conjunction), r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::PronounObj), r(WordType::Adverb)
    ], sentence);
}