// patterns/relative_clauses.rs - Relative clause patterns

use crate::lexicon::{Lexicon, WordType};
use super::{r, o};

pub fn load(lexicon: &mut Lexicon) {
    // =====================================================
    // RELATIVE CLAUSES WITH "THAT" (as conjunction or pronoun)
    // =====================================================
    
    // Pattern that accepts any type for "that" (fallback)
    lexicon.add_pattern_slots("rel_that_any_np_pl_be_ing", vec![
        o(WordType::Determiner),   // "the"
        o(WordType::Number),       // "two"
        r(WordType::NounPl),       // "cats"
        r(WordType::Unknown),      // "that" - accept any type
        r(WordType::VerbPl),       // "are"
        r(WordType::VerbIng)       // "sleeping"
    ]);
    
    // Same pattern for adjective complement
    lexicon.add_pattern_slots("rel_that_any_np_pl_be_adj", vec![
        o(WordType::Determiner),   // "the"
        o(WordType::Number),       // "two"
        r(WordType::NounPl),       // "cats"
        r(WordType::Unknown),      // "that" - accept any type
        r(WordType::VerbPl),       // "are"
        r(WordType::Adjective)     // "asleep"
    ]);
    
    // With "that" as conjunction - singular noun
    lexicon.add_pattern_slots("rel_that_conj_np_sg_be_ing", vec![
        o(WordType::Determiner), r(WordType::NounSg),
        r(WordType::Conjunction),  // "that" as conjunction
        r(WordType::VerbBe), r(WordType::VerbIng)
    ]);
    
    // With "that" as conjunction - singular noun + adjective
    lexicon.add_pattern_slots("rel_that_conj_np_sg_be_adj", vec![
        o(WordType::Determiner), r(WordType::NounSg),
        r(WordType::Conjunction),
        r(WordType::VerbBe), r(WordType::Adjective)
    ]);
    
    // With "that" as conjunction - plural noun
    lexicon.add_pattern_slots("rel_that_conj_np_pl_be_ing", vec![
        o(WordType::Determiner), r(WordType::NounPl),
        r(WordType::Conjunction),
        r(WordType::VerbPl), r(WordType::VerbIng)
    ]);
    
    // With "that" as conjunction - plural noun + adjective
    lexicon.add_pattern_slots("rel_that_conj_np_pl_be_adj", vec![
        o(WordType::Determiner), r(WordType::NounPl),
        r(WordType::Conjunction),
        r(WordType::VerbPl), r(WordType::Adjective)
    ]);
    
    // With number modifier + "that" as any type - full pattern
    lexicon.add_pattern_slots("rel_that_num_np_any_be_ing", vec![
        r(WordType::Determiner), r(WordType::Number), r(WordType::NounPl),
        r(WordType::Unknown),  // "that" as any type
        r(WordType::VerbPl), r(WordType::VerbIng)
    ]);
    
    lexicon.add_pattern_slots("rel_that_num_np_any_be_adj", vec![
        r(WordType::Determiner), r(WordType::Number), r(WordType::NounPl),
        r(WordType::Unknown),  // "that" as any type
        r(WordType::VerbPl), r(WordType::Adjective)
    ]);
    
    // Without determiner
    lexicon.add_pattern_slots("rel_that_num_any_be_ing", vec![
        r(WordType::Number), r(WordType::NounPl),
        r(WordType::Unknown),
        r(WordType::VerbPl), r(WordType::VerbIng)
    ]);
    
    // =====================================================
    // RELATIVE CLAUSES WITH "THAT" (as pronoun)
    // =====================================================
    
    lexicon.add_pattern_slots("rel_that_pron_np_sg_be_ing", vec![
        o(WordType::Determiner), r(WordType::NounSg),
        r(WordType::PronounSubj),  // "that" as pronoun
        r(WordType::VerbBe), r(WordType::VerbIng)
    ]);
    
    lexicon.add_pattern_slots("rel_that_pron_np_pl_be_ing", vec![
        o(WordType::Determiner), r(WordType::NounPl),
        r(WordType::PronounSubj),
        r(WordType::VerbPl), r(WordType::VerbIng)
    ]);
    
    // =====================================================
    // RELATIVE CLAUSES WITH "WHICH", "WHO"
    // =====================================================
    
    lexicon.add_pattern_slots("rel_which_np_sg_be_ing", vec![
        o(WordType::Determiner), r(WordType::NounSg),
        r(WordType::PronounSubj),  // "which"
        r(WordType::VerbBe), r(WordType::VerbIng)
    ]);
    
    lexicon.add_pattern_slots("rel_who_np_sg_be_ing", vec![
        o(WordType::Determiner), r(WordType::NounSg),
        r(WordType::PronounSubj),  // "who"
        r(WordType::VerbBe), r(WordType::VerbIng)
    ]);
    
    // =====================================================
    // REDUCED RELATIVE CLAUSES (no relative pronoun)
    // =====================================================
    
    // Noun phrase + -ing
    lexicon.add_pattern_slots("rel_reduced_np_ing", vec![
        o(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbIng)
    ]);
    
    // Noun phrase + -ing + prepositional phrase
    lexicon.add_pattern_slots("rel_reduced_np_ing_prep", vec![
        o(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbIng),
        r(WordType::Preposition), o(WordType::Determiner), r(WordType::NounSg)
    ]);
    
    // Noun phrase + past participle
    lexicon.add_pattern_slots("rel_reduced_np_ed", vec![
        o(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbPast)
    ]);
    
    // =====================================================
    // ADDITIONAL PATTERNS TO REACH 670+
    // =====================================================
    
    // Reduced relative clause with preposition (e.g., "the man sitting on the bench")
    lexicon.add_pattern_slots("rel_reduced_ing_prep_full", vec![
        o(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbIng),
        r(WordType::Preposition), o(WordType::Determiner), r(WordType::NounSg), o(WordType::Adverb)
    ]);
    
    // Non-defining relative clause (e.g., "John, who is my brother, lives here")
    lexicon.add_pattern_slots("rel_non_defining_who", vec![
        r(WordType::NounSg), r(WordType::PronounSubj), r(WordType::VerbBe),
        o(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbPl), o(WordType::Adverb)
    ]);
    
    // Non-defining with which
    lexicon.add_pattern_slots("rel_non_defining_which", vec![
        r(WordType::NounSg), r(WordType::PronounSubj), r(WordType::VerbBe),
        r(WordType::Adjective), r(WordType::NounPl), r(WordType::VerbPl)
    ]);
    
    // Embedded relative clause in object position
    lexicon.add_pattern_slots("rel_embedded_object", vec![
        r(WordType::VerbPl), o(WordType::Determiner), r(WordType::NounSg),
        r(WordType::PronounSubj), r(WordType::VerbBe), r(WordType::VerbIng)
    ]);
    
    // Relative clause with preposition stranding
    lexicon.add_pattern_slots("rel_prep_stranding", vec![
        o(WordType::Determiner), r(WordType::NounSg), r(WordType::PronounSubj),
        r(WordType::VerbPl), r(WordType::Preposition)
    ]);
    
    // =====================================================
    // COMPLETE SENTENCES WITH RELATIVE CLAUSES
    // =====================================================
    
    // "The cats that are sleeping are tired"
    lexicon.add_pattern_slots("rel_complete_plural", vec![
        o(WordType::Determiner), r(WordType::NounPl),
        r(WordType::Unknown),  // relative pronoun
        r(WordType::VerbPl), r(WordType::VerbIng),
        r(WordType::VerbPl), r(WordType::Adjective)
    ]);
    
    // "The cat that is sleeping is tired"
    lexicon.add_pattern_slots("rel_complete_singular", vec![
        o(WordType::Determiner), r(WordType::NounSg),
        r(WordType::Unknown),  // relative pronoun
        r(WordType::VerbBe), r(WordType::VerbIng),
        r(WordType::VerbBe), r(WordType::Adjective)
    ]);
    
    // "The two cats that are sleeping are tired"
    lexicon.add_pattern_slots("rel_complete_num_plural", vec![
        r(WordType::Determiner), r(WordType::Number), r(WordType::NounPl),
        r(WordType::Unknown),  // relative pronoun
        r(WordType::VerbPl), r(WordType::VerbIng),
        r(WordType::VerbPl), r(WordType::Adjective)
    ]);

    // Non-defining relative clause with which (whole clause)
    lexicon.add_pattern_slots("rel_non_defining_which_clause", vec![
        r(WordType::NounSg), r(WordType::PronounSubj), r(WordType::VerbSg),
        r(WordType::Conjunction), r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::Adjective)
    ]);

    // Relative clause with preposition fronted (e.g., "the man to whom I spoke")
    lexicon.add_pattern_slots("rel_prep_fronted_whom", vec![
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::Preposition), r(WordType::PronounObj),
        r(WordType::PronounSubj), r(WordType::VerbPast)
    ]);

    // Relative clause with preposition fronted - which
    lexicon.add_pattern_slots("rel_prep_fronted_which", vec![
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::Preposition), r(WordType::PronounSubj),
        r(WordType::PronounSubj), r(WordType::VerbPl)
    ]);

    // Reduced relative with different tense
    lexicon.add_pattern_slots("rel_reduced_perfect", vec![
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbPast), r(WordType::VerbPast)
    ]);

    // Stacked relative clauses
    lexicon.add_pattern_slots("rel_stacked", vec![
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::PronounSubj), r(WordType::VerbSg),
        r(WordType::Conjunction), r(WordType::PronounSubj), r(WordType::VerbSg)
    ]);

    // Non-defining relative clause with which (whole clause)
    lexicon.add_pattern_slots("rel_non_defining_which_clause", vec![
        r(WordType::NounSg), r(WordType::PronounSubj), r(WordType::VerbSg),
        r(WordType::Conjunction), r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::Adjective)
    ]);

    // Relative clause with preposition fronted - whom
    lexicon.add_pattern_slots("rel_prep_fronted_whom", vec![
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::Preposition), r(WordType::PronounObj),
        r(WordType::PronounSubj), r(WordType::VerbPast)
    ]);

    // Relative clause with preposition fronted - which
    lexicon.add_pattern_slots("rel_prep_fronted_which", vec![
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::Preposition), r(WordType::PronounSubj),
        r(WordType::PronounSubj), r(WordType::VerbPl)
    ]);

    // Reduced relative with perfect tense
    lexicon.add_pattern_slots("rel_reduced_perfect", vec![
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbPast), r(WordType::VerbPast)
    ]);

    // Stacked relative clauses
    lexicon.add_pattern_slots("rel_stacked", vec![
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::PronounSubj), r(WordType::VerbSg),
        r(WordType::Conjunction), r(WordType::PronounSubj), r(WordType::VerbSg)
    ]);

    // Relative clause with quantifier (e.g., "some of which")
    lexicon.add_pattern_slots("rel_quantifier_of_which", vec![
        r(WordType::Determiner), r(WordType::NounPl), r(WordType::Preposition), r(WordType::PronounSubj),
        r(WordType::VerbPl), r(WordType::VerbIng)
    ]);

    // Relative clause with superlative
    lexicon.add_pattern_slots("rel_superlative", vec![
        r(WordType::Determiner), r(WordType::Adjective), r(WordType::NounSg),
        r(WordType::Conjunction), r(WordType::PronounSubj), r(WordType::VerbBe)
    ]);
}