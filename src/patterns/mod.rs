// patterns/mod.rs - Patterns using optional slots with strict agreement

use crate::lexicon::{Lexicon, WordType, Slot, Pattern};
use colored::Colorize;
use std::collections::HashMap;

pub fn init_patterns(lexicon: &mut Lexicon) {
    lexicon.patterns.clear();

    let r = |t| Slot::req(t);
    let o = |t| Slot::opt(t);

    // =====================================================
    // FRAGMENTS (noun phrases, bare nouns, bare pronouns)
    // Accepted for chatbot input — full sentences not required.
    // =====================================================

    // Bare pronouns — topic drops, greetings ("I", "he", "they")
    lexicon.add_pattern_slots("frag_pronoun_subj", vec![
        r(WordType::PronounSubj),
    ]);
    lexicon.add_pattern_slots("frag_pronoun_sg3", vec![
        r(WordType::PronounSg3),
    ]);

    // Bare nouns — one-word topics ("dog", "dogs")
    lexicon.add_pattern_slots("frag_noun_sg", vec![
        r(WordType::NounSg),
    ]);
    lexicon.add_pattern_slots("frag_noun_pl", vec![
        r(WordType::NounPl),
    ]);

    // Det + Noun — "the dog", "a monkey"
    lexicon.add_pattern_slots("frag_det_noun_sg", vec![
        r(WordType::Determiner), r(WordType::NounSg),
    ]);
    lexicon.add_pattern_slots("frag_det_noun_pl", vec![
        r(WordType::Determiner), r(WordType::NounPl),
    ]);

    // Det + Adj + Noun — "the big dog", "some old friends"
    lexicon.add_pattern_slots("frag_det_adj_noun_sg", vec![
        r(WordType::Determiner), r(WordType::Adjective), r(WordType::NounSg),
    ]);
    lexicon.add_pattern_slots("frag_det_adj_noun_pl", vec![
        r(WordType::Determiner), r(WordType::Adjective), r(WordType::NounPl),
    ]);

    // Adj + Noun (no determiner) — "big dogs", "old friends"
    lexicon.add_pattern_slots("frag_adj_noun_sg", vec![
        r(WordType::Adjective), r(WordType::NounSg),
    ]);
    lexicon.add_pattern_slots("frag_adj_noun_pl", vec![
        r(WordType::Adjective), r(WordType::NounPl),
    ]);

    // Possessive + Noun — "my dog", "your car"
    lexicon.add_pattern_slots("frag_poss_noun_sg", vec![
        r(WordType::Determiner), r(WordType::NounSg),
    ]);
    lexicon.add_pattern_slots("frag_poss_noun_pl", vec![
        r(WordType::Determiner), r(WordType::NounPl),
    ]);

    // =====================================================
    // SHORT COPULAR (Subject + Be - no complement)
    // =====================================================
    
    lexicon.add_pattern_slots("copula_i_am", vec![
        r(WordType::PronounSubj), r(WordType::VerbBe),
    ]);
    
    lexicon.add_pattern_slots("copula_sg3_is", vec![
        r(WordType::PronounSg3), r(WordType::VerbBe),
    ]);
    
    lexicon.add_pattern_slots("copula_pronoun_are", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl),
    ]);
    
    lexicon.add_pattern_slots("copula_noun_sg_is", vec![
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg),
        r(WordType::VerbBe),
    ]);
    
    lexicon.add_pattern_slots("copula_noun_pl_are", vec![
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounPl),
        r(WordType::VerbPl),
    ]);

    // =====================================================
    // NEGATION COPULAR (Subject + Be + not + Complement)
    // =====================================================
    
    // I + am + not
    lexicon.add_pattern_slots("neg_copula_i_am_not", vec![
        r(WordType::PronounSubj), r(WordType::VerbBe), r(WordType::Adverb),
    ]);
    
    // I + am + not + adjective
    lexicon.add_pattern_slots("neg_copula_i_am_not_adj", vec![
        r(WordType::PronounSubj), r(WordType::VerbBe), r(WordType::Adverb), r(WordType::Adjective),
    ]);
    
    // I + am + not + noun
    lexicon.add_pattern_slots("neg_copula_i_am_not_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbBe), r(WordType::Adverb),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg),
    ]);
    
    // He/She/It + is + not
    lexicon.add_pattern_slots("neg_copula_sg3_is_not", vec![
        r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::Adverb),
    ]);
    
    // He/She/It + is + not + adjective
    lexicon.add_pattern_slots("neg_copula_sg3_is_not_adj", vec![
        r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::Adverb), r(WordType::Adjective),
    ]);
    
    // He/She/It + is + not + noun
    lexicon.add_pattern_slots("neg_copula_sg3_is_not_noun", vec![
        r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::Adverb),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg),
    ]);
    
    // You/We/They + are + not
    lexicon.add_pattern_slots("neg_copula_pronoun_are_not", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Adverb),
    ]);
    
    // You/We/They + are + not + adjective
    lexicon.add_pattern_slots("neg_copula_pronoun_are_not_adj", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Adverb), r(WordType::Adjective),
    ]);

    // =====================================================
    // NEGATION COPULAR WITH POSSESSIVES (Your name is not, etc.)
    // =====================================================
    
    // Your/My/His/Her + noun + is + not
    lexicon.add_pattern_slots("neg_copula_poss_noun_sg_is_not", vec![
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbBe), r(WordType::Adverb),
    ]);
    
    // Your/My/His/Her + noun + is + not + adjective
    lexicon.add_pattern_slots("neg_copula_poss_noun_sg_is_not_adj", vec![
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbBe), 
        r(WordType::Adverb), r(WordType::Adjective),
    ]);
    
    // Your/My/His/Her + noun + is + not + noun
    lexicon.add_pattern_slots("neg_copula_poss_noun_sg_is_not_noun", vec![
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbBe), r(WordType::Adverb),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg),
    ]);
    
    // Your/My/His/Her + plural noun + are + not
    lexicon.add_pattern_slots("neg_copula_poss_noun_pl_are_not", vec![
        r(WordType::Determiner), r(WordType::NounPl), r(WordType::VerbPl), r(WordType::Adverb),
    ]);
    
    // Your/My/His/Her + plural noun + are + not + adjective
    lexicon.add_pattern_slots("neg_copula_poss_noun_pl_are_not_adj", vec![
        r(WordType::Determiner), r(WordType::NounPl), r(WordType::VerbPl), 
        r(WordType::Adverb), r(WordType::Adjective),
    ]);

    // =====================================================
    // NEGATION COPULAR WITH PROPER NAMES (John is not, etc.)
    // =====================================================
    
    // Proper name + is + not
    lexicon.add_pattern_slots("neg_copula_name_sg_is_not", vec![
        r(WordType::NounSg), r(WordType::VerbBe), r(WordType::Adverb),
    ]);
    
    // Proper name + is + not + adjective
    lexicon.add_pattern_slots("neg_copula_name_sg_is_not_adj", vec![
        r(WordType::NounSg), r(WordType::VerbBe), r(WordType::Adverb), r(WordType::Adjective),
    ]);
    
    // Proper name + is + not + noun
    lexicon.add_pattern_slots("neg_copula_name_sg_is_not_noun", vec![
        r(WordType::NounSg), r(WordType::VerbBe), r(WordType::Adverb),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg),
    ]);
    
    // Proper names (plural) + are + not
    lexicon.add_pattern_slots("neg_copula_name_pl_are_not", vec![
        r(WordType::NounPl), r(WordType::VerbPl), r(WordType::Adverb),
    ]);

    // =====================================================
    // NEGATION COPULAR WITH DETERMINER + NOUN (The name is not, etc.)
    // =====================================================
    
    // The/This/That + noun + is + not
    lexicon.add_pattern_slots("neg_copula_det_noun_sg_is_not", vec![
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbBe), r(WordType::Adverb),
    ]);
    
    // The/This/That + noun + is + not + adjective
    lexicon.add_pattern_slots("neg_copula_det_noun_sg_is_not_adj", vec![
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbBe), 
        r(WordType::Adverb), r(WordType::Adjective),
    ]);
    
    // These/Those + plural noun + are + not
    lexicon.add_pattern_slots("neg_copula_det_noun_pl_are_not", vec![
        r(WordType::Determiner), r(WordType::NounPl), r(WordType::VerbPl), r(WordType::Adverb),
    ]);

    // =====================================================
    // NEGATION COPULAR WITH ADJECTIVE + NOUN (My favorite color is not)
    // =====================================================
    
    // Possessive + adjective + noun + is + not
    lexicon.add_pattern_slots("neg_copula_poss_adj_noun_sg_is_not", vec![
        r(WordType::Determiner), r(WordType::Adjective), r(WordType::NounSg), 
        r(WordType::VerbBe), r(WordType::Adverb),
    ]);
    
    // Possessive + adjective + noun + is + not + adjective
    lexicon.add_pattern_slots("neg_copula_poss_adj_noun_sg_is_not_adj", vec![
        r(WordType::Determiner), r(WordType::Adjective), r(WordType::NounSg), 
        r(WordType::VerbBe), r(WordType::Adverb), r(WordType::Adjective),
    ]);
    
    // Possessive + adjective + noun + is + not + noun
    lexicon.add_pattern_slots("neg_copula_poss_adj_noun_sg_is_not_noun", vec![
        r(WordType::Determiner), r(WordType::Adjective), r(WordType::NounSg), 
        r(WordType::VerbBe), r(WordType::Adverb),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg),
    ]);

    // =====================================================
    // NEGATION COPULAR CONTRACTIONS (isn't, aren't, wasn't, weren't)
    // =====================================================
    
    // Your name isn't
    lexicon.add_pattern_slots("neg_copula_cont_poss_noun_isnt", vec![
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbBe), r(WordType::Adverb),
    ]);
    
    // Your name isn't + adjective
    lexicon.add_pattern_slots("neg_copula_cont_poss_noun_isnt_adj", vec![
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbBe), 
        r(WordType::Adverb), r(WordType::Adjective),
    ]);
    
    // They aren't
    lexicon.add_pattern_slots("neg_copula_cont_pronoun_arent", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Adverb),
    ]);
    
    // He wasn't
    lexicon.add_pattern_slots("neg_copula_cont_past_sg3_wasnt", vec![
        r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::Adverb),
    ]);
    
    // They weren't
    lexicon.add_pattern_slots("neg_copula_cont_past_pronoun_werent", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Adverb),
    ]);

    // =====================================================
    // NEGATION QUESTIONS WITH POSSESSIVES (Isn't your name?)
    // =====================================================
    
    // Isn't your name?
    lexicon.add_pattern_slots("neg_q_isnt_poss_noun", vec![
        r(WordType::VerbBe), r(WordType::Adverb), r(WordType::Determiner), r(WordType::NounSg),
    ]);
    
    // Isn't your name + adjective?
    lexicon.add_pattern_slots("neg_q_isnt_poss_noun_adj", vec![
        r(WordType::VerbBe), r(WordType::Adverb), r(WordType::Determiner), 
        r(WordType::NounSg), r(WordType::Adjective),
    ]);
    
    // Aren't your names?
    lexicon.add_pattern_slots("neg_q_arent_poss_noun_pl", vec![
        r(WordType::VerbPl), r(WordType::Adverb), r(WordType::Determiner), r(WordType::NounPl),
    ]);
    
    // Isn't John?
    lexicon.add_pattern_slots("neg_q_isnt_name", vec![
        r(WordType::VerbBe), r(WordType::Adverb), r(WordType::NounSg),
    ]);

    // =====================================================
    // FULL NEGATION QUESTIONS (Is your name not?)
    // =====================================================
    
    // Is your name not?
    lexicon.add_pattern_slots("neg_q_is_poss_noun_not", vec![
        r(WordType::VerbBe), r(WordType::Determiner), r(WordType::NounSg), r(WordType::Adverb),
    ]);
    
    // Are your names not?
    lexicon.add_pattern_slots("neg_q_are_poss_noun_pl_not", vec![
        r(WordType::VerbPl), r(WordType::Determiner), r(WordType::NounPl), r(WordType::Adverb),
    ]);
    
    // Is John not?
    lexicon.add_pattern_slots("neg_q_is_name_not", vec![
        r(WordType::VerbBe), r(WordType::NounSg), r(WordType::Adverb),
    ]);

    // =====================================================
    // NEGATION MODAL (Subject + modal + not + Verb)
    // =====================================================

    lexicon.add_pattern_slots("neg_modal_sg3_aux_not_verb", vec![
        r(WordType::PronounSg3), r(WordType::Auxiliary), r(WordType::Adverb), r(WordType::VerbPl),
    ]);
    lexicon.add_pattern_slots("neg_modal_pronoun_aux_not_verb", vec![
        r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::Adverb), r(WordType::VerbPl),
    ]);
    lexicon.add_pattern_slots("neg_modal_noun_sg_aux_not_verb", vec![
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg),
        r(WordType::Auxiliary), r(WordType::Adverb), r(WordType::VerbPl),
    ]);
    lexicon.add_pattern_slots("neg_modal_noun_pl_aux_not_verb", vec![
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounPl),
        r(WordType::Auxiliary), r(WordType::Adverb), r(WordType::VerbPl),
    ]);

    // =====================================================
    // NEGATION PAST (Subject + did + not + Verb)
    // =====================================================

    // Subject + did + not + verb + object
    lexicon.add_pattern_slots("neg_past_pronoun_did_not_verb_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::Adverb), r(WordType::VerbPl),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg),
    ]);
    
    lexicon.add_pattern_slots("neg_past_sg3_did_not_verb_noun", vec![
        r(WordType::PronounSg3), r(WordType::VerbPast), r(WordType::Adverb), r(WordType::VerbPl),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg),
    ]);

    // =====================================================
    // NEGATION SIMPLE PRESENT (Subject + do/does + not + Verb)
    // =====================================================
    
    // I/you/we/they + do + not + verb
    lexicon.add_pattern_slots("neg_present_pronoun_do_not_verb", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Adverb), r(WordType::VerbPl),
    ]);
    
    // He/she/it + does + not + verb
    lexicon.add_pattern_slots("neg_present_sg3_does_not_verb", vec![
        r(WordType::PronounSg3), r(WordType::VerbSg), r(WordType::Adverb), r(WordType::VerbPl),
    ]);
    
    // Noun + does + not + verb (singular)
    lexicon.add_pattern_slots("neg_present_noun_sg_does_not_verb", vec![
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg),
        r(WordType::VerbSg), r(WordType::Adverb), r(WordType::VerbPl),
    ]);
    
    // Noun + do + not + verb (plural)
    lexicon.add_pattern_slots("neg_present_noun_pl_do_not_verb", vec![
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounPl),
        r(WordType::VerbPl), r(WordType::Adverb), r(WordType::VerbPl),
    ]);

    // =====================================================
    // NEGATION QUESTIONS
    // =====================================================
    
    // Aren't you?
    lexicon.add_pattern_slots("neg_q_are_pronoun", vec![
        r(WordType::VerbPl), r(WordType::Adverb), r(WordType::PronounSubj),
    ]);
    
    // Isn't he/she/it?
    lexicon.add_pattern_slots("neg_q_is_sg3", vec![
        r(WordType::VerbBe), r(WordType::Adverb), r(WordType::PronounSg3),
    ]);
    
    // Don't you/we/they?
    lexicon.add_pattern_slots("neg_q_do_pronoun", vec![
        r(WordType::VerbPl), r(WordType::Adverb), r(WordType::PronounSubj),
    ]);
    
    // Doesn't he/she/it?
    lexicon.add_pattern_slots("neg_q_does_sg3", vec![
        r(WordType::VerbSg), r(WordType::Adverb), r(WordType::PronounSg3),
    ]);

    // =====================================================
    // NEGATION DO/DOES QUESTIONS (Do/Does + Subject + not + Verb)
    // =====================================================
    
    // Don't you like?
    lexicon.add_pattern_slots("neg_q_do_pronoun_not_verb", vec![
        r(WordType::VerbPl), r(WordType::Adverb), r(WordType::PronounSubj), r(WordType::VerbPl),
    ]);
    
    // Doesn't he like?
    lexicon.add_pattern_slots("neg_q_does_sg3_not_verb", vec![
        r(WordType::VerbSg), r(WordType::Adverb), r(WordType::PronounSg3), r(WordType::VerbPl),
    ]);
    
    // Do you not like?
    lexicon.add_pattern_slots("neg_q_do_pronoun_not_verb_full", vec![
        r(WordType::VerbPl), r(WordType::PronounSubj), r(WordType::Adverb), r(WordType::VerbPl),
    ]);
    
    // Does he not like?
    lexicon.add_pattern_slots("neg_q_does_sg3_not_verb_full", vec![
        r(WordType::VerbSg), r(WordType::PronounSg3), r(WordType::Adverb), r(WordType::VerbPl),
    ]);

    // =====================================================
    // COPULAR WITH DEMONSTRATIVES (this/that/these/those)
    // =====================================================
    
    lexicon.add_pattern_slots("copula_demo_is_adv", vec![
        r(WordType::Determiner), r(WordType::VerbBe), r(WordType::Adverb),
    ]);
    
    lexicon.add_pattern_slots("copula_demo_is_adj", vec![
        r(WordType::Determiner), r(WordType::VerbBe), r(WordType::Adjective),
    ]);
    
    lexicon.add_pattern_slots("copula_demo_is_noun", vec![
        r(WordType::Determiner), r(WordType::VerbBe),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg),
    ]);
    
    lexicon.add_pattern_slots("copula_demo_are_adv", vec![
        r(WordType::Determiner), r(WordType::VerbPl), r(WordType::Adverb),
    ]);
    
    lexicon.add_pattern_slots("copula_demo_are_adj", vec![
        r(WordType::Determiner), r(WordType::VerbPl), r(WordType::Adjective),
    ]);

    // =====================================================
    // SHORT QUESTIONS (Be + Subject)
    // =====================================================
    
    lexicon.add_pattern_slots("q_am_i", vec![
        r(WordType::VerbBe), r(WordType::PronounSubj),
    ]);
    
    lexicon.add_pattern_slots("q_is_sg3", vec![
        r(WordType::VerbBe), r(WordType::PronounSg3),
    ]);
    
    lexicon.add_pattern_slots("q_are_pronoun", vec![
        r(WordType::VerbPl), r(WordType::PronounSubj),
    ]);
    
    lexicon.add_pattern_slots("q_is_noun_sg", vec![
        r(WordType::VerbBe), o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg),
    ]);
    
    lexicon.add_pattern_slots("q_are_noun_pl", vec![
        r(WordType::VerbPl), o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounPl),
    ]);

    // =====================================================
    // PAST TENSE QUESTIONS (Was/Were + Subject)
    // =====================================================
    
    lexicon.add_pattern_slots("q_was_i", vec![
        r(WordType::VerbBe), r(WordType::PronounSubj),
    ]);
    
    lexicon.add_pattern_slots("q_was_sg3", vec![
        r(WordType::VerbBe), r(WordType::PronounSg3),
    ]);
    
    lexicon.add_pattern_slots("q_were_pronoun", vec![
        r(WordType::VerbPl), r(WordType::PronounSubj),
    ]);
    
    lexicon.add_pattern_slots("q_was_noun_sg", vec![
        r(WordType::VerbBe), o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg),
    ]);
    
    lexicon.add_pattern_slots("q_were_noun_pl", vec![
        r(WordType::VerbPl), o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounPl),
    ]);

    // =====================================================
    // YES/NO QUESTIONS WITH COMPLEMENTS (Be + Subject + Complement)
    // =====================================================
    
    lexicon.add_pattern_slots("q_am_i_adj", vec![
        r(WordType::VerbBe), r(WordType::PronounSubj), r(WordType::Adjective),
    ]);
    
    lexicon.add_pattern_slots("q_am_i_noun", vec![
        r(WordType::VerbBe), r(WordType::PronounSubj),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg),
    ]);
    
    lexicon.add_pattern_slots("q_is_sg3_adj", vec![
        r(WordType::VerbBe), r(WordType::PronounSg3), r(WordType::Adjective),
    ]);
    
    lexicon.add_pattern_slots("q_is_sg3_noun", vec![
        r(WordType::VerbBe), r(WordType::PronounSg3),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg),
    ]);
    
    lexicon.add_pattern_slots("q_are_pronoun_adj", vec![
        r(WordType::VerbPl), r(WordType::PronounSubj), r(WordType::Adjective),
    ]);
    
    lexicon.add_pattern_slots("q_are_pronoun_noun", vec![
        r(WordType::VerbPl), r(WordType::PronounSubj),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg),
    ]);

    // =====================================================
    // PROGRESSIVE QUESTIONS (Be + Subject + VerbIng)
    // =====================================================
    
    lexicon.add_pattern_slots("q_am_i_ing", vec![
        r(WordType::VerbBe), r(WordType::PronounSubj), r(WordType::VerbIng),
    ]);
    
    lexicon.add_pattern_slots("q_is_sg3_ing", vec![
        r(WordType::VerbBe), r(WordType::PronounSg3), r(WordType::VerbIng),
    ]);
    
    lexicon.add_pattern_slots("q_are_pronoun_ing", vec![
        r(WordType::VerbPl), r(WordType::PronounSubj), r(WordType::VerbIng),
    ]);
    
    lexicon.add_pattern_slots("q_is_noun_sg_ing", vec![
        r(WordType::VerbBe), o(WordType::Determiner), o(WordType::Adjective),
        r(WordType::NounSg), r(WordType::VerbIng),
    ]);
    
    lexicon.add_pattern_slots("q_are_noun_pl_ing", vec![
        r(WordType::VerbPl), o(WordType::Determiner), o(WordType::Adjective),
        r(WordType::NounPl), r(WordType::VerbIng),
    ]);

    // =====================================================
    // PAST PROGRESSIVE QUESTIONS (Was/Were + Subject + VerbIng)
    // =====================================================
    
    lexicon.add_pattern_slots("q_was_i_ing", vec![
        r(WordType::VerbBe), r(WordType::PronounSubj), r(WordType::VerbIng),
    ]);
    
    lexicon.add_pattern_slots("q_was_sg3_ing", vec![
        r(WordType::VerbBe), r(WordType::PronounSg3), r(WordType::VerbIng),
    ]);
    
    lexicon.add_pattern_slots("q_were_pronoun_ing", vec![
        r(WordType::VerbPl), r(WordType::PronounSubj), r(WordType::VerbIng),
    ]);

    // =====================================================
    // QUESTIONS WITH DEMONSTRATIVES (Is/Are + this/that/these/those)
    // =====================================================
    
    lexicon.add_pattern_slots("q_is_demo_adv", vec![
        r(WordType::VerbBe), r(WordType::Determiner), r(WordType::Adverb),
    ]);
    
    lexicon.add_pattern_slots("q_is_demo_adj", vec![
        r(WordType::VerbBe), r(WordType::Determiner), r(WordType::Adjective),
    ]);
    
    lexicon.add_pattern_slots("q_is_demo_noun", vec![
        r(WordType::VerbBe), r(WordType::Determiner),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg),
    ]);
    
    lexicon.add_pattern_slots("q_are_demo_adv", vec![
        r(WordType::VerbPl), r(WordType::Determiner), r(WordType::Adverb),
    ]);
    
    lexicon.add_pattern_slots("q_are_demo_adj", vec![
        r(WordType::VerbPl), r(WordType::Determiner), r(WordType::Adjective),
    ]);
    
    lexicon.add_pattern_slots("q_are_demo_noun", vec![
        r(WordType::VerbPl), r(WordType::Determiner),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounPl),
    ]);

    // =====================================================
    // SHORT PAST QUESTIONS (Did + Subject)
    // =====================================================
    
    lexicon.add_pattern_slots("q_did_pronoun", vec![
        r(WordType::VerbPast), r(WordType::PronounSubj),
    ]);
    
    lexicon.add_pattern_slots("q_did_sg3", vec![
        r(WordType::VerbPast), r(WordType::PronounSg3),
    ]);
    
    lexicon.add_pattern_slots("q_did_noun_sg", vec![
        r(WordType::VerbPast), o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg),
    ]);
    
    lexicon.add_pattern_slots("q_did_noun_pl", vec![
        r(WordType::VerbPast), o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounPl),
    ]);

    // =====================================================
    // PAST QUESTIONS WITH VERB (Did + Subject + Verb)
    // =====================================================
    
    lexicon.add_pattern_slots("q_did_pronoun_verb", vec![
        r(WordType::VerbPast), r(WordType::PronounSubj), r(WordType::VerbPl),
    ]);
    
    lexicon.add_pattern_slots("q_did_sg3_verb", vec![
        r(WordType::VerbPast), r(WordType::PronounSg3), r(WordType::VerbPl),
    ]);
    
    lexicon.add_pattern_slots("q_did_noun_sg_verb", vec![
        r(WordType::VerbPast), o(WordType::Determiner), o(WordType::Adjective),
        r(WordType::NounSg), r(WordType::VerbPl),
    ]);
    
    lexicon.add_pattern_slots("q_did_noun_pl_verb", vec![
        r(WordType::VerbPast), o(WordType::Determiner), o(WordType::Adjective),
        r(WordType::NounPl), r(WordType::VerbPl),
    ]);

    // =====================================================
    // PAST QUESTIONS WITH OBJECT (Did + Subject + Verb + Object)
    // =====================================================
    
    lexicon.add_pattern_slots("q_did_pronoun_verb_noun", vec![
        r(WordType::VerbPast), r(WordType::PronounSubj), r(WordType::VerbPl),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg),
    ]);
    
    lexicon.add_pattern_slots("q_did_sg3_verb_noun", vec![
        r(WordType::VerbPast), r(WordType::PronounSg3), r(WordType::VerbPl),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg),
    ]);
    
    lexicon.add_pattern_slots("q_did_pronoun_verb_pronoun", vec![
        r(WordType::VerbPast), r(WordType::PronounSubj), r(WordType::VerbPl),
        r(WordType::PronounObj),
    ]);
    
    lexicon.add_pattern_slots("q_did_sg3_verb_pronoun", vec![
        r(WordType::VerbPast), r(WordType::PronounSg3), r(WordType::VerbPl),
        r(WordType::PronounObj),
    ]);

    // =====================================================
    // PAST QUESTIONS WITH ADVERB (Did + Subject + Adverb)
    // =====================================================
    
    lexicon.add_pattern_slots("q_did_pronoun_adv", vec![
        r(WordType::VerbPast), r(WordType::PronounSubj), r(WordType::Adverb),
    ]);
    
    lexicon.add_pattern_slots("q_did_sg3_adv", vec![
        r(WordType::VerbPast), r(WordType::PronounSg3), r(WordType::Adverb),
    ]);

    // =====================================================
    // WH- QUESTIONS (What/Where/When/Why/How + ...)
    // =====================================================
    
    // What/Where/When/Why/How + is/are + subject
    lexicon.add_pattern_slots("wh_q_subj_be", vec![
        r(WordType::Adverb), r(WordType::VerbBe), r(WordType::PronounSubj),
    ]);
    
    // What/Where/When/Why/How + do/does + subject + verb
    lexicon.add_pattern_slots("wh_q_aux_subj_verb", vec![
        r(WordType::Adverb), r(WordType::VerbPl), r(WordType::PronounSubj), r(WordType::VerbPl),
    ]);
    
    // What/Where/When/Why/How + did + subject + verb
    lexicon.add_pattern_slots("wh_q_past_subj_verb", vec![
        r(WordType::Adverb), r(WordType::VerbPast), r(WordType::PronounSubj), r(WordType::VerbPl),
    ]);
    
    // What/Where/When/Why/How + is/are + noun phrase
    lexicon.add_pattern_slots("wh_q_noun_be", vec![
        r(WordType::Adverb), r(WordType::VerbBe),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg),
    ]);

    // =====================================================
    // TAG QUESTIONS (..., isn't it? / ..., aren't you?)
    // =====================================================
    
    // Positive statement + negative tag
    lexicon.add_pattern_slots("tag_q_pos_neg", vec![
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg),
        r(WordType::VerbSg), r(WordType::Adverb), r(WordType::PronounSg3),
    ]);
    
    // Negative statement + positive tag
    lexicon.add_pattern_slots("tag_q_neg_pos", vec![
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg),
        r(WordType::VerbSg), r(WordType::Adverb), r(WordType::Adverb), r(WordType::PronounSg3),
    ]);

    // =====================================================
    // CHOICE QUESTIONS (Is it A or B?)
    // =====================================================
    
    lexicon.add_pattern_slots("choice_q_is_a_or_b", vec![
        r(WordType::VerbBe), r(WordType::PronounSg3),
        o(WordType::Determiner), r(WordType::NounSg), r(WordType::Conjunction),
        o(WordType::Determiner), r(WordType::NounSg),
    ]);
    
    lexicon.add_pattern_slots("choice_q_are_a_or_b", vec![
        r(WordType::VerbPl), r(WordType::PronounSubj),
        o(WordType::Determiner), r(WordType::NounPl), r(WordType::Conjunction),
        o(WordType::Determiner), r(WordType::NounPl),
    ]);

    // =====================================================
    // FAMILIAL RELATIONSHIP PATTERNS
    // =====================================================

    // My mother is
    lexicon.add_pattern_slots("fam_my_mother_is", vec![
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbBe),
    ]);

    // My mother is + adjective
    lexicon.add_pattern_slots("fam_my_mother_is_adj", vec![
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbBe), r(WordType::Adjective),
    ]);

    // My mother is + noun
    lexicon.add_pattern_slots("fam_my_mother_is_noun", vec![
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbBe),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg),
    ]);

    // My mother is not
    lexicon.add_pattern_slots("fam_my_mother_is_not", vec![
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbBe), r(WordType::Adverb),
    ]);

    // My mother is not + adjective
    lexicon.add_pattern_slots("fam_my_mother_is_not_adj", vec![
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbBe), 
        r(WordType::Adverb), r(WordType::Adjective),
    ]);

    // My mother works
    lexicon.add_pattern_slots("fam_my_mother_verb", vec![
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbSg),
    ]);

    // My parents are
    lexicon.add_pattern_slots("fam_my_parents_are", vec![
        r(WordType::Determiner), r(WordType::NounPl), r(WordType::VerbPl),
    ]);

    // My parents are + adjective
    lexicon.add_pattern_slots("fam_my_parents_are_adj", vec![
        r(WordType::Determiner), r(WordType::NounPl), r(WordType::VerbPl), r(WordType::Adjective),
    ]);

    // My brother has
    lexicon.add_pattern_slots("fam_my_brother_has", vec![
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbSg),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg),
    ]);

    // My sisters have
    lexicon.add_pattern_slots("fam_my_sisters_have", vec![
        r(WordType::Determiner), r(WordType::NounPl), r(WordType::VerbPl),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg),
    ]);

    // I have a brother
    lexicon.add_pattern_slots("fam_i_have_brother", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), 
        o(WordType::Determiner), r(WordType::NounSg),
    ]);

    // She has a sister
    lexicon.add_pattern_slots("fam_she_has_sister", vec![
        r(WordType::PronounSg3), r(WordType::VerbSg),
        o(WordType::Determiner), r(WordType::NounSg),
    ]);

    // My mother's name is (possessive with apostrophe)
    lexicon.add_pattern_slots("fam_poss_mothers_name_is", vec![
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::NounSg), 
        r(WordType::VerbBe),
    ]);

    // My brother's car is red (possessive with apostrophe + adjective)
    lexicon.add_pattern_slots("fam_poss_brothers_noun_is_adj", vec![
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::NounSg), 
        r(WordType::VerbBe), r(WordType::Adjective),
    ]);

    // Questions about family
    // Is your mother a doctor?
    lexicon.add_pattern_slots("fam_q_is_your_mother_noun", vec![
        r(WordType::VerbBe), r(WordType::Determiner), r(WordType::NounSg), 
        o(WordType::Determiner), r(WordType::NounSg),
    ]);

    // Do you have a brother?
    lexicon.add_pattern_slots("fam_q_do_you_have_noun", vec![
        r(WordType::VerbPl), r(WordType::PronounSubj), r(WordType::VerbPl), 
        o(WordType::Determiner), r(WordType::NounSg),
    ]);

    // Does she have a sister?
    lexicon.add_pattern_slots("fam_q_does_she_have_noun", vec![
        r(WordType::VerbSg), r(WordType::PronounSg3), r(WordType::VerbPl), 
        o(WordType::Determiner), r(WordType::NounSg),
    ]);

    // How many siblings do you have?
    lexicon.add_pattern_slots("fam_q_how_many_noun_do_you_have", vec![
        r(WordType::Adverb), r(WordType::Adjective), r(WordType::NounPl), 
        r(WordType::VerbPl), r(WordType::PronounSubj), r(WordType::VerbPl),
    ]);

    // =====================================================
    // SHORT PAST QUESTIONS (Did + Subject)
    // =====================================================
    
    lexicon.add_pattern_slots("q_did_pronoun", vec![
        r(WordType::VerbPast), r(WordType::PronounSubj),
    ]);
    
    lexicon.add_pattern_slots("q_did_sg3", vec![
        r(WordType::VerbPast), r(WordType::PronounSg3),
    ]);
    
    lexicon.add_pattern_slots("q_did_noun_sg", vec![
        r(WordType::VerbPast), o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg),
    ]);
    
    lexicon.add_pattern_slots("q_did_noun_pl", vec![
        r(WordType::VerbPast), o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounPl),
    ]);

    // =====================================================
    // PAST QUESTIONS WITH ADVERB (Did + Subject + Adverb)
    // =====================================================
    
    lexicon.add_pattern_slots("q_did_pronoun_adv", vec![
        r(WordType::VerbPast), r(WordType::PronounSubj), r(WordType::Adverb),
    ]);
    
    lexicon.add_pattern_slots("q_did_sg3_adv", vec![
        r(WordType::VerbPast), r(WordType::PronounSg3), r(WordType::Adverb),
    ]);
    
    lexicon.add_pattern_slots("q_did_noun_sg_adv", vec![
        r(WordType::VerbPast), o(WordType::Determiner), o(WordType::Adjective),
        r(WordType::NounSg), r(WordType::Adverb),
    ]);
    
    lexicon.add_pattern_slots("q_did_noun_pl_adv", vec![
        r(WordType::VerbPast), o(WordType::Determiner), o(WordType::Adjective),
        r(WordType::NounPl), r(WordType::Adverb),
    ]);

    // =====================================================
    // PAST TENSE QUESTIONS (Did + Subject + Verb)
    // =====================================================
    
    lexicon.add_pattern_slots("q_did_pronoun_verb", vec![
        r(WordType::VerbPast), r(WordType::PronounSubj), r(WordType::VerbPl),
    ]);
    
    lexicon.add_pattern_slots("q_did_sg3_verb", vec![
        r(WordType::VerbPast), r(WordType::PronounSg3), r(WordType::VerbPl),
    ]);
    
    lexicon.add_pattern_slots("q_did_noun_sg_verb", vec![
        r(WordType::VerbPast), o(WordType::Determiner), o(WordType::Adjective),
        r(WordType::NounSg), r(WordType::VerbPl),
    ]);
    
    lexicon.add_pattern_slots("q_did_noun_pl_verb", vec![
        r(WordType::VerbPast), o(WordType::Determiner), o(WordType::Adjective),
        r(WordType::NounPl), r(WordType::VerbPl),
    ]);

    lexicon.add_pattern_slots("q_did_pronoun_verb_adv", vec![
        r(WordType::VerbPast), r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Adverb),
    ]);
    
    lexicon.add_pattern_slots("q_did_sg3_verb_adv", vec![
        r(WordType::VerbPast), r(WordType::PronounSg3), r(WordType::VerbPl), r(WordType::Adverb),
    ]);
    
    lexicon.add_pattern_slots("q_did_pronoun_verb_noun", vec![
        r(WordType::VerbPast), r(WordType::PronounSubj), r(WordType::VerbPl),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg),
    ]);
    
    lexicon.add_pattern_slots("q_did_sg3_verb_noun", vec![
        r(WordType::VerbPast), r(WordType::PronounSg3), r(WordType::VerbPl),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg),
    ]);
    
    lexicon.add_pattern_slots("q_did_pronoun_verb_pronoun", vec![
        r(WordType::VerbPast), r(WordType::PronounSubj), r(WordType::VerbPl),
        r(WordType::PronounObj),
    ]);
    
    lexicon.add_pattern_slots("q_did_sg3_verb_pronoun", vec![
        r(WordType::VerbPast), r(WordType::PronounSg3), r(WordType::VerbPl),
        r(WordType::PronounObj),
    ]);

    // =====================================================
    // PAST TENSE WITH AUXILIARY "DID" (Subject + did + verb)
    // =====================================================
    
    lexicon.add_pattern_slots("past_aux_pronoun_did_verb", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::VerbPl),
    ]);
    
    lexicon.add_pattern_slots("past_aux_sg3_did_verb", vec![
        r(WordType::PronounSg3), r(WordType::VerbPast), r(WordType::VerbPl),
    ]);
    
    lexicon.add_pattern_slots("past_aux_noun_sg_did_verb", vec![
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg),
        r(WordType::VerbPast), r(WordType::VerbPl),
    ]);
    
    lexicon.add_pattern_slots("past_aux_noun_pl_did_verb", vec![
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounPl),
        r(WordType::VerbPast), r(WordType::VerbPl),
    ]);
    
    lexicon.add_pattern_slots("past_aux_pronoun_did_verb_adv", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::VerbPl), r(WordType::Adverb),
    ]);
    
    lexicon.add_pattern_slots("past_aux_sg3_did_verb_adv", vec![
        r(WordType::PronounSg3), r(WordType::VerbPast), r(WordType::VerbPl), r(WordType::Adverb),
    ]);
    
    lexicon.add_pattern_slots("past_aux_pronoun_did_verb_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::VerbPl),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg),
    ]);
    
    lexicon.add_pattern_slots("past_aux_sg3_did_verb_noun", vec![
        r(WordType::PronounSg3), r(WordType::VerbPast), r(WordType::VerbPl),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg),
    ]);
    
    lexicon.add_pattern_slots("past_aux_pronoun_did_verb_pronoun", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::VerbPl),
        r(WordType::PronounObj),
    ]);
    
    lexicon.add_pattern_slots("past_aux_sg3_did_verb_pronoun", vec![
        r(WordType::PronounSg3), r(WordType::VerbPast), r(WordType::VerbPl),
        r(WordType::PronounObj),
    ]);

    // =====================================================
    // CORE: Subject + Verb
    // =====================================================
    
    lexicon.add_pattern_slots("sv_noun_sg_verbsg", vec![
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg), r(WordType::VerbSg),
        o(WordType::Adverb),
    ]);
    
    lexicon.add_pattern_slots("sv_noun_pl_verbpl", vec![
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounPl), r(WordType::VerbPl),
        o(WordType::Adverb),
    ]);
    
    lexicon.add_pattern_slots("sv_sg3_verbsg", vec![
        r(WordType::PronounSg3), o(WordType::Adverb), r(WordType::VerbSg), o(WordType::Adverb),
    ]);
    
    lexicon.add_pattern_slots("sv_pronoun_verbpl", vec![
        r(WordType::PronounSubj), o(WordType::Adverb), r(WordType::VerbPl), o(WordType::Adverb),
    ]);

    // =====================================================
    // LONGER COPULAR: Subject + Be + Complement
    // =====================================================
    
    lexicon.add_pattern_slots("copula_i_am_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbBe),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg),
    ]);
    
    lexicon.add_pattern_slots("copula_i_am_adj", vec![
        r(WordType::PronounSubj), r(WordType::VerbBe), r(WordType::Adjective),
    ]);
    
    lexicon.add_pattern_slots("copula_sg3_is_noun", vec![
        r(WordType::PronounSg3), r(WordType::VerbBe),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg),
    ]);
    
    lexicon.add_pattern_slots("copula_sg3_is_adj", vec![
        r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::Adjective),
    ]);
    
    lexicon.add_pattern_slots("copula_pronoun_are_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg),
    ]);
    
    lexicon.add_pattern_slots("copula_pronoun_are_adj", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Adjective),
    ]);
    
    lexicon.add_pattern_slots("copula_noun_sg_is_noun", vec![
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg),
        r(WordType::VerbBe),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg),
    ]);
    
    lexicon.add_pattern_slots("copula_noun_sg_is_adj", vec![
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg),
        r(WordType::VerbBe), r(WordType::Adjective),
    ]);
    
    lexicon.add_pattern_slots("copula_noun_pl_are_noun", vec![
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounPl),
        r(WordType::VerbPl),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg),
    ]);
    
    lexicon.add_pattern_slots("copula_noun_pl_are_adj", vec![
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounPl),
        r(WordType::VerbPl), r(WordType::Adjective),
    ]);

    // =====================================================
    // PROGRESSIVE: Subject + Be + VerbIng
    // =====================================================
    
    lexicon.add_pattern_slots("prog_i_am_ing", vec![
        r(WordType::PronounSubj), r(WordType::VerbBe), r(WordType::VerbIng), o(WordType::Adverb),
    ]);
    
    lexicon.add_pattern_slots("prog_sg3_is_ing", vec![
        r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::VerbIng), o(WordType::Adverb),
    ]);
    
    lexicon.add_pattern_slots("prog_pronoun_are_ing", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::VerbIng), o(WordType::Adverb),
    ]);
    
    lexicon.add_pattern_slots("prog_noun_sg_is_ing", vec![
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg),
        r(WordType::VerbBe), r(WordType::VerbIng), o(WordType::Adverb),
    ]);
    
    lexicon.add_pattern_slots("prog_noun_pl_are_ing", vec![
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounPl),
        r(WordType::VerbPl), r(WordType::VerbIng), o(WordType::Adverb),
    ]);

    // =====================================================
    // MODAL: Subject + Aux + Verb
    // =====================================================
    lexicon.add_pattern_slots("modal_sg3_aux_verb", vec![
        r(WordType::PronounSg3), r(WordType::Auxiliary), o(WordType::Adverb), r(WordType::VerbPl),
    ]);
    lexicon.add_pattern_slots("modal_pronoun_aux_verb", vec![
        r(WordType::PronounSubj), r(WordType::Auxiliary), o(WordType::Adverb), r(WordType::VerbPl),
    ]);
    lexicon.add_pattern_slots("modal_noun_sg_aux_verb", vec![
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg),
        r(WordType::Auxiliary), o(WordType::Adverb), r(WordType::VerbPl),
    ]);
    lexicon.add_pattern_slots("modal_noun_pl_aux_verb", vec![
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounPl),
        r(WordType::Auxiliary), o(WordType::Adverb), r(WordType::VerbPl),
    ]);

    // =====================================================
    // MODAL QUESTIONS (Aux + Subject + Verb)
    // =====================================================
    lexicon.add_pattern_slots("q_modal_pronoun_aux_verb", vec![
        r(WordType::Auxiliary), r(WordType::PronounSubj), r(WordType::VerbPl),
    ]);
    lexicon.add_pattern_slots("q_modal_sg3_aux_verb", vec![
        r(WordType::Auxiliary), r(WordType::PronounSg3), r(WordType::VerbPl),
    ]);
    lexicon.add_pattern_slots("q_modal_noun_sg_aux_verb", vec![
        r(WordType::Auxiliary), o(WordType::Determiner), o(WordType::Adjective),
        r(WordType::NounSg), r(WordType::VerbPl),
    ]);
    lexicon.add_pattern_slots("q_modal_noun_pl_aux_verb", vec![
        r(WordType::Auxiliary), o(WordType::Determiner), o(WordType::Adjective),
        r(WordType::NounPl), r(WordType::VerbPl),
    ]);

    // =====================================================
    // MODAL NEGATION QUESTIONS (Aux + Subject + not + Verb)
    // =====================================================
    lexicon.add_pattern_slots("q_modal_neg_pronoun_aux_not_verb", vec![
        r(WordType::Auxiliary), r(WordType::PronounSubj), r(WordType::Adverb), r(WordType::VerbPl),
    ]);
    lexicon.add_pattern_slots("q_modal_neg_sg3_aux_not_verb", vec![
        r(WordType::Auxiliary), r(WordType::PronounSg3), r(WordType::Adverb), r(WordType::VerbPl),
    ]);

    // =====================================================
    // SIMPLE PAST TENSE (be forms)
    // =====================================================
    
    lexicon.add_pattern_slots("past_i_was", vec![
        r(WordType::PronounSubj), r(WordType::VerbBe),
    ]);
    
    lexicon.add_pattern_slots("past_sg3_was", vec![
        r(WordType::PronounSg3), r(WordType::VerbBe),
    ]);
    
    lexicon.add_pattern_slots("past_pronoun_were", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl),
    ]);
    
    lexicon.add_pattern_slots("past_i_was_adj", vec![
        r(WordType::PronounSubj), r(WordType::VerbBe), r(WordType::Adjective),
    ]);
    lexicon.add_pattern_slots("past_sg3_was_adj", vec![
        r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::Adjective),
    ]);
    
    lexicon.add_pattern_slots("past_i_was_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbBe),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg),
    ]);
    lexicon.add_pattern_slots("past_sg3_was_noun", vec![
        r(WordType::PronounSg3), r(WordType::VerbBe),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg),
    ]);
    
    lexicon.add_pattern_slots("past_pronoun_were_adj", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Adjective),
    ]);
    
    lexicon.add_pattern_slots("past_pronoun_were_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg),
    ]);
    
    lexicon.add_pattern_slots("past_noun_sg_was", vec![
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg),
        r(WordType::VerbBe),
    ]);
    
    lexicon.add_pattern_slots("past_noun_pl_were", vec![
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounPl),
        r(WordType::VerbPl),
    ]);
    
    lexicon.add_pattern_slots("past_pronoun_verbpast", vec![
        r(WordType::PronounSubj), o(WordType::Adverb), r(WordType::VerbPast), o(WordType::Adverb),
    ]);
    lexicon.add_pattern_slots("past_sg3_verbpast", vec![
        r(WordType::PronounSg3), o(WordType::Adverb), r(WordType::VerbPast), o(WordType::Adverb),
    ]);
    lexicon.add_pattern_slots("past_noun_sg_verbpast", vec![
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg),
        r(WordType::VerbPast), o(WordType::Adverb),
    ]);
    lexicon.add_pattern_slots("past_noun_pl_verbpast", vec![
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounPl),
        r(WordType::VerbPast), o(WordType::Adverb),
    ]);
    
    lexicon.add_pattern_slots("past_pronoun_verbpast_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg),
    ]);
    lexicon.add_pattern_slots("past_sg3_verbpast_noun", vec![
        r(WordType::PronounSg3), r(WordType::VerbPast),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg),
    ]);
    
    lexicon.add_pattern_slots("past_pronoun_verbpast_pronoun", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::PronounObj),
    ]);
    lexicon.add_pattern_slots("past_sg3_verbpast_pronoun", vec![
        r(WordType::PronounSg3), r(WordType::VerbPast), r(WordType::PronounObj),
    ]);

    // =====================================================
    // TRANSITIVE (present tense)
    // =====================================================
    
    lexicon.add_pattern_slots("trans_sg3_verbsg_pronoun", vec![
        r(WordType::PronounSg3), o(WordType::Adverb), r(WordType::VerbSg), r(WordType::PronounObj),
    ]);
    lexicon.add_pattern_slots("trans_pronoun_verbpl_pronoun", vec![
        r(WordType::PronounSubj), o(WordType::Adverb), r(WordType::VerbPl), r(WordType::PronounObj),
    ]);
    lexicon.add_pattern_slots("trans_sg3_verbsg_noun", vec![
        r(WordType::PronounSg3), o(WordType::Adverb), r(WordType::VerbSg),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg), o(WordType::Adverb),
    ]);
    lexicon.add_pattern_slots("trans_pronoun_verbpl_noun", vec![
        r(WordType::PronounSubj), o(WordType::Adverb), r(WordType::VerbPl),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg), o(WordType::Adverb),
    ]);
    lexicon.add_pattern_slots("trans_noun_sg_verbsg_noun", vec![
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg),
        r(WordType::VerbSg),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg), o(WordType::Adverb),
    ]);
    lexicon.add_pattern_slots("trans_noun_pl_verbpl_noun", vec![
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounPl),
        r(WordType::VerbPl),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg), o(WordType::Adverb),
    ]);

    // =====================================================
    // DITRANSITIVE (Subject + Verb + Object + Object)
    // =====================================================
    lexicon.add_pattern_slots("ditrans_pronoun_verbpl_pronoun_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::PronounObj),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg),
    ]);
    lexicon.add_pattern_slots("ditrans_sg3_verbsg_pronoun_noun", vec![
        r(WordType::PronounSg3), r(WordType::VerbSg), r(WordType::PronounObj),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg),
    ]);
    lexicon.add_pattern_slots("ditrans_pronoun_verbpl_noun_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg),
    ]);

    // =====================================================
    // PREPOSITIONAL PHRASES
    // =====================================================
    lexicon.add_pattern_slots("prep_sg3_verbsg_prep_noun", vec![
        r(WordType::PronounSg3), o(WordType::Adverb), r(WordType::VerbSg),
        r(WordType::Preposition),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg), o(WordType::Adverb),
    ]);
    lexicon.add_pattern_slots("prep_pronoun_verbpl_prep_noun", vec![
        r(WordType::PronounSubj), o(WordType::Adverb), r(WordType::VerbPl),
        r(WordType::Preposition),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg), o(WordType::Adverb),
    ]);
    lexicon.add_pattern_slots("prep_noun_sg_verbsg_prep_noun", vec![
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg),
        r(WordType::VerbSg), r(WordType::Preposition),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg),
    ]);

    // =====================================================
    // FRONTED ADVERB
    // =====================================================
    lexicon.add_pattern_slots("front_adv_sg3_verbsg", vec![
        r(WordType::Adverb), r(WordType::PronounSg3), r(WordType::VerbSg),
    ]);
    lexicon.add_pattern_slots("front_adv_pronoun_verbpl", vec![
        r(WordType::Adverb), r(WordType::PronounSubj), r(WordType::VerbPl),
    ]);
    lexicon.add_pattern_slots("front_adv_noun_sg_verbsg", vec![
        r(WordType::Adverb), o(WordType::Determiner), o(WordType::Adjective),
        r(WordType::NounSg), r(WordType::VerbSg),
    ]);
    lexicon.add_pattern_slots("front_adv_noun_pl_verbpl", vec![
        r(WordType::Adverb), o(WordType::Determiner), o(WordType::Adjective),
        r(WordType::NounPl), r(WordType::VerbPl),
    ]);

    // =====================================================
    // CONJUNCTION (compound sentences)
    // =====================================================
    lexicon.add_pattern_slots("conj_sg3_verbsg_conj_sg3_verbsg", vec![
        r(WordType::PronounSg3), r(WordType::VerbSg), r(WordType::Conjunction),
        r(WordType::PronounSg3), r(WordType::VerbSg),
    ]);
    lexicon.add_pattern_slots("conj_pronoun_verbpl_conj_pronoun_verbpl", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Conjunction),
        r(WordType::PronounSubj), r(WordType::VerbPl),
    ]);
    lexicon.add_pattern_slots("conj_noun_sg_verbsg_conj_noun_sg_verbsg", vec![
        o(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbSg),
        r(WordType::Conjunction),
        o(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbSg),
    ]);
    lexicon.add_pattern_slots("conj_noun_pl_verbpl_conj_noun_pl_verbpl", vec![
        o(WordType::Determiner), r(WordType::NounPl), r(WordType::VerbPl),
        r(WordType::Conjunction),
        o(WordType::Determiner), r(WordType::NounPl), r(WordType::VerbPl),
    ]);

    // =====================================================
    // IMPERATIVES (commands)
    // =====================================================
    lexicon.add_pattern_slots("imperative_verb", vec![
        r(WordType::VerbPl),
    ]);
    lexicon.add_pattern_slots("imperative_verb_noun", vec![
        r(WordType::VerbPl),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg),
    ]);
    lexicon.add_pattern_slots("imperative_verb_pronoun", vec![
        r(WordType::VerbPl), r(WordType::PronounObj),
    ]);
    lexicon.add_pattern_slots("imperative_verb_prep_noun", vec![
        r(WordType::VerbPl), r(WordType::Preposition),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg),
    ]);

    // =====================================================
    // EXISTENTIAL "there is/are"
    // =====================================================
    lexicon.add_pattern_slots("existential_there_is_noun", vec![
        r(WordType::Adverb), r(WordType::VerbBe),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg),
    ]);
    lexicon.add_pattern_slots("existential_there_are_noun", vec![
        r(WordType::Adverb), r(WordType::VerbPl),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounPl),
    ]);

    // =====================================================
    // EXISTENTIAL QUESTIONS (Is there/Are there)
    // =====================================================
    lexicon.add_pattern_slots("existential_q_is_there_noun", vec![
        r(WordType::VerbBe), r(WordType::Adverb),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg),
    ]);
    lexicon.add_pattern_slots("existential_q_are_there_noun", vec![
        r(WordType::VerbPl), r(WordType::Adverb),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounPl),
    ]);

    // =====================================================
    // MEDICAL DOMAIN
    // =====================================================
    lexicon.add_pattern_slots("med_noun_sg_verbsg_noun", vec![
        o(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbSg),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg),
    ]);
    lexicon.add_pattern_slots("med_noun_pl_verbpl_noun", vec![
        o(WordType::Determiner), r(WordType::NounPl), r(WordType::VerbPl),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg),
    ]);
    lexicon.add_pattern_slots("med_sg3_aux_verb_noun", vec![
        r(WordType::PronounSg3), r(WordType::Auxiliary), r(WordType::VerbPl),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg),
    ]);
    lexicon.add_pattern_slots("med_pronoun_aux_verb_noun", vec![
        r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::VerbPl),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg),
    ]);
    lexicon.add_pattern_slots("med_noun_sg_verbsg_prep_noun", vec![
        o(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbSg),
        r(WordType::Preposition),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg),
    ]);

    let _ = (r, o);
    println!("✓ Loaded {} patterns", lexicon.patterns.len());
}

pub fn show_patterns(lexicon: &Lexicon) {
    use colored::Colorize;
    
    println!("========================================");
    println!("PATTERNS ({} total)", lexicon.patterns.len());
    println!("========================================");
    
    // Group patterns by category for better display
    let mut categories: HashMap<String, Vec<&Pattern>> = HashMap::new();
    
    for pattern in &lexicon.patterns {
        let category = pattern.name.split('_').next().unwrap_or("other").to_string();
        categories.entry(category).or_insert_with(Vec::new).push(pattern);
    }
    
    let mut sorted_categories: Vec<&String> = categories.keys().collect();
    sorted_categories.sort();
    
    for category in sorted_categories {
        if let Some(patterns) = categories.get(category) {
            println!("\n{}:", category.to_uppercase().cyan().bold());
            for pattern in patterns {
                let slot_str: Vec<String> = pattern.slots.iter().map(|s| {
                    let t = format!("{:?}", s.word_type);
                    if s.optional { format!("[{}?]", t) } else { t }
                }).collect();
                println!("  • {}: {}", pattern.name, slot_str.join(" "));
            }
        }
    }
    
    println!("\n{}", "💡 AGREEMENT RULES".bold());
    println!("   • I + am");
    println!("   • He/She/It + is");
    println!("   • You/We/They + are");
    println!("   • This/That + is");
    println!("   • These/Those + are");
    println!("   • Singular noun + is/was");
    println!("   • Plural noun + are/were");
    println!("   • I/He/She/It + was");
    println!("   • You/We/They + were");
    println!("   • Did + subject (short question)");
    println!("   • Did + subject + base verb (past questions)");
    println!("   • Subject + did + base verb (past with auxiliary)");
    println!("   • NOT negation: Subject + be + not, Subject + do/does + not");
    println!("   • Modal verbs (can, will, etc.) + base form for all subjects");
    println!("   • Imperatives: verb first (no subject)");
    println!("   • Existential: there + is/are + noun phrase");
    println!("   • Fragments: bare nouns, noun phrases, bare pronouns accepted");
    println!();
}