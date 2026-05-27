// patterns/comparative.rs - Comparative and superlative patterns (expanded)

use crate::lexicon::{Lexicon, WordType};
use super::{r, o};

pub fn load(lexicon: &mut Lexicon) {
    // =====================================================
    // COMPARATIVE: Subject + be + adjective + than + noun
    // =====================================================
    
    lexicon.add_pattern_slots("comparative_noun_sg_is_adj_than_noun", vec![
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg),
        r(WordType::VerbBe), r(WordType::Adjective), r(WordType::Conjunction),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg)
    ]);
    
    lexicon.add_pattern_slots("comparative_pronoun_are_adj_than_pronoun", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Adjective),
        r(WordType::Conjunction), r(WordType::PronounObj)
    ]);
    
    lexicon.add_pattern_slots("comparative_pronoun_is_adj_than_noun", vec![
        r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::Adjective),
        r(WordType::Conjunction), o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg)
    ]);
    
    // =====================================================
    // COMPARATIVE WITH VERB (runs faster than)
    // =====================================================
    
    lexicon.add_pattern_slots("comparative_noun_verb_adv_than_noun", vec![
        o(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbSg),
        r(WordType::Adverb), r(WordType::Conjunction),
        o(WordType::Determiner), r(WordType::NounSg)
    ]);
    
    // =====================================================
    // SUPERLATIVE: Subject + be + the + adjective + of/in
    // =====================================================
    
    lexicon.add_pattern_slots("superlative_noun_sg_is_det_adj_prep_noun", vec![
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg),
        r(WordType::VerbBe), r(WordType::Determiner), r(WordType::Adjective),
        r(WordType::Preposition),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg)
    ]);
    
    lexicon.add_pattern_slots("superlative_pronoun_is_det_adj", vec![
        r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::Determiner), r(WordType::Adjective)
    ]);
    
    // =====================================================
    // EQUATIVE (as...as)
    // =====================================================
    
    lexicon.add_pattern_slots("equative_noun_sg_is_as_adj_as_noun", vec![
        o(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbBe),
        r(WordType::Adverb), r(WordType::Adjective), r(WordType::Conjunction),
        o(WordType::Determiner), r(WordType::NounSg)
    ]);
    
    lexicon.add_pattern_slots("equative_pronoun_are_as_adj_as_pronoun", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl),
        r(WordType::Adverb), r(WordType::Adjective), r(WordType::Conjunction),
        r(WordType::PronounObj)
    ]);
    
    // =====================================================
    // COMPARATIVE IDIOMS (expanded)
    // =====================================================
    
    // more and more (e.g., "more and more difficult")
    lexicon.add_pattern_slots("comparative_more_and_more", vec![
        r(WordType::Adjective), r(WordType::Conjunction), r(WordType::Adjective), r(WordType::Adjective)
    ]);
    
    // less and less (e.g., "less and less interesting")
    lexicon.add_pattern_slots("comparative_less_and_less", vec![
        r(WordType::Adjective), r(WordType::Conjunction), r(WordType::Adjective), r(WordType::Adjective)
    ]);
    
    // the more...the more (e.g., "the more you practice, the better you get")
    lexicon.add_pattern_slots("comparative_the_more_the_more", vec![
        r(WordType::Determiner), r(WordType::Adjective), r(WordType::PronounSubj), r(WordType::VerbPl),
        r(WordType::Determiner), r(WordType::Adjective), r(WordType::PronounSubj), r(WordType::VerbPl)
    ]);
    
    // the more...the less
    lexicon.add_pattern_slots("comparative_the_more_the_less", vec![
        r(WordType::Determiner), r(WordType::Adjective), r(WordType::PronounSubj), r(WordType::VerbPl),
        r(WordType::Determiner), r(WordType::Adjective), r(WordType::PronounSubj), r(WordType::VerbPl)
    ]);
    
    // =====================================================
    // COMPARATIVE WITH NUMBERS
    // =====================================================
    
    // more than (e.g., "more than ten")
    lexicon.add_pattern_slots("comparative_more_than_number", vec![
        r(WordType::Adjective), r(WordType::Conjunction), r(WordType::Number)
    ]);
    
    // less than (e.g., "less than five")
    lexicon.add_pattern_slots("comparative_less_than_number", vec![
        r(WordType::Adjective), r(WordType::Conjunction), r(WordType::Number)
    ]);
    
    // at least (e.g., "at least twenty")
    lexicon.add_pattern_slots("comparative_at_least", vec![
        r(WordType::Preposition), r(WordType::Adjective), r(WordType::Number)
    ]);
    
    // at most (e.g., "at most thirty")
    lexicon.add_pattern_slots("comparative_at_most", vec![
        r(WordType::Preposition), r(WordType::Adjective), r(WordType::Number)
    ]);
    
    // =====================================================
    // COMPARATIVE WITH NOUNS
    // =====================================================
    
    // more + noun + than (e.g., "more money than time")
    lexicon.add_pattern_slots("comparative_more_noun_than_noun", vec![
        r(WordType::Adjective), r(WordType::NounSg), r(WordType::Conjunction), r(WordType::NounSg)
    ]);
    
    // less + noun + than
    lexicon.add_pattern_slots("comparative_less_noun_than_noun", vec![
        r(WordType::Adjective), r(WordType::NounSg), r(WordType::Conjunction), r(WordType::NounSg)
    ]);
    
    // =====================================================
    // SUPERLATIVE WITH PREPOSITIONS
    // =====================================================
    
    // the best in (e.g., "the best in the world")
    lexicon.add_pattern_slots("superlative_det_adj_prep_det_noun", vec![
        r(WordType::Determiner), r(WordType::Adjective), r(WordType::Preposition),
        r(WordType::Determiner), r(WordType::NounSg)
    ]);
    
    // the best of (e.g., "the best of all")
    lexicon.add_pattern_slots("superlative_det_adj_prep_det", vec![
        r(WordType::Determiner), r(WordType::Adjective), r(WordType::Preposition), r(WordType::Determiner)
    ]);
    
    // =====================================================
    // IRREGULAR COMPARATIVES
    // =====================================================
    
    // better than
    lexicon.add_pattern_slots("comparative_better_than", vec![
        r(WordType::Adjective), r(WordType::Conjunction), r(WordType::NounSg)
    ]);
    
    // worse than
    lexicon.add_pattern_slots("comparative_worse_than", vec![
        r(WordType::Adjective), r(WordType::Conjunction), r(WordType::NounSg)
    ]);
    
    // farther than
    lexicon.add_pattern_slots("comparative_farther_than", vec![
        r(WordType::Adjective), r(WordType::Conjunction), r(WordType::NounSg)
    ]);
    
    // further than
    lexicon.add_pattern_slots("comparative_further_than", vec![
        r(WordType::Adjective), r(WordType::Conjunction), r(WordType::NounSg)
    ]);
}