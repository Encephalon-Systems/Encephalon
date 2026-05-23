// patterns/mod.rs - Patterns using optional slots with strict agreement

use crate::lexicon::{Lexicon, WordType, Slot, Pattern};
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
    // NEGATION COPULAR WITH POSSESSIVES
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
    // NEGATION COPULAR WITH PROPER NAMES
    // =====================================================
    
    lexicon.add_pattern_slots("neg_copula_name_sg_is_not", vec![
        r(WordType::NounSg), r(WordType::VerbBe), r(WordType::Adverb),
    ]);
    
    lexicon.add_pattern_slots("neg_copula_name_sg_is_not_adj", vec![
        r(WordType::NounSg), r(WordType::VerbBe), r(WordType::Adverb), r(WordType::Adjective),
    ]);
    
    lexicon.add_pattern_slots("neg_copula_name_sg_is_not_noun", vec![
        r(WordType::NounSg), r(WordType::VerbBe), r(WordType::Adverb),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg),
    ]);
    
    lexicon.add_pattern_slots("neg_copula_name_pl_are_not", vec![
        r(WordType::NounPl), r(WordType::VerbPl), r(WordType::Adverb),
    ]);

    // =====================================================
    // NEGATION COPULAR WITH DETERMINER + NOUN
    // =====================================================
    
    lexicon.add_pattern_slots("neg_copula_det_noun_sg_is_not", vec![
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbBe), r(WordType::Adverb),
    ]);
    
    lexicon.add_pattern_slots("neg_copula_det_noun_sg_is_not_adj", vec![
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbBe), 
        r(WordType::Adverb), r(WordType::Adjective),
    ]);
    
    lexicon.add_pattern_slots("neg_copula_det_noun_pl_are_not", vec![
        r(WordType::Determiner), r(WordType::NounPl), r(WordType::VerbPl), r(WordType::Adverb),
    ]);

    // =====================================================
    // NEGATION COPULAR WITH ADJECTIVE + NOUN
    // =====================================================
    
    lexicon.add_pattern_slots("neg_copula_poss_adj_noun_sg_is_not", vec![
        r(WordType::Determiner), r(WordType::Adjective), r(WordType::NounSg), 
        r(WordType::VerbBe), r(WordType::Adverb),
    ]);
    
    lexicon.add_pattern_slots("neg_copula_poss_adj_noun_sg_is_not_adj", vec![
        r(WordType::Determiner), r(WordType::Adjective), r(WordType::NounSg), 
        r(WordType::VerbBe), r(WordType::Adverb), r(WordType::Adjective),
    ]);
    
    lexicon.add_pattern_slots("neg_copula_poss_adj_noun_sg_is_not_noun", vec![
        r(WordType::Determiner), r(WordType::Adjective), r(WordType::NounSg), 
        r(WordType::VerbBe), r(WordType::Adverb),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg),
    ]);

    // =====================================================
    // NEGATION COPULAR CONTRACTIONS
    // =====================================================
    
    lexicon.add_pattern_slots("neg_copula_cont_poss_noun_isnt", vec![
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbBe), r(WordType::Adverb),
    ]);
    
    lexicon.add_pattern_slots("neg_copula_cont_poss_noun_isnt_adj", vec![
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbBe), 
        r(WordType::Adverb), r(WordType::Adjective),
    ]);
    
    lexicon.add_pattern_slots("neg_copula_cont_pronoun_arent", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Adverb),
    ]);
    
    lexicon.add_pattern_slots("neg_copula_cont_past_sg3_wasnt", vec![
        r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::Adverb),
    ]);
    
    lexicon.add_pattern_slots("neg_copula_cont_past_pronoun_werent", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Adverb),
    ]);

    // =====================================================
    // NEGATION QUESTIONS WITH POSSESSIVES
    // =====================================================
    
    lexicon.add_pattern_slots("neg_q_isnt_poss_noun", vec![
        r(WordType::VerbBe), r(WordType::Adverb), r(WordType::Determiner), r(WordType::NounSg),
    ]);
    
    lexicon.add_pattern_slots("neg_q_isnt_poss_noun_adj", vec![
        r(WordType::VerbBe), r(WordType::Adverb), r(WordType::Determiner), 
        r(WordType::NounSg), r(WordType::Adjective),
    ]);
    
    lexicon.add_pattern_slots("neg_q_arent_poss_noun_pl", vec![
        r(WordType::VerbPl), r(WordType::Adverb), r(WordType::Determiner), r(WordType::NounPl),
    ]);
    
    lexicon.add_pattern_slots("neg_q_isnt_name", vec![
        r(WordType::VerbBe), r(WordType::Adverb), r(WordType::NounSg),
    ]);

    // =====================================================
    // FULL NEGATION QUESTIONS
    // =====================================================
    
    lexicon.add_pattern_slots("neg_q_is_poss_noun_not", vec![
        r(WordType::VerbBe), r(WordType::Determiner), r(WordType::NounSg), r(WordType::Adverb),
    ]);
    
    lexicon.add_pattern_slots("neg_q_are_poss_noun_pl_not", vec![
        r(WordType::VerbPl), r(WordType::Determiner), r(WordType::NounPl), r(WordType::Adverb),
    ]);
    
    lexicon.add_pattern_slots("neg_q_is_name_not", vec![
        r(WordType::VerbBe), r(WordType::NounSg), r(WordType::Adverb),
    ]);

    // =====================================================
    // NEGATION MODAL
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
    // NEGATION PAST
    // =====================================================

    lexicon.add_pattern_slots("neg_past_pronoun_did_not_verb_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::Adverb), r(WordType::VerbPl),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg),
    ]);
    
    lexicon.add_pattern_slots("neg_past_sg3_did_not_verb_noun", vec![
        r(WordType::PronounSg3), r(WordType::VerbPast), r(WordType::Adverb), r(WordType::VerbPl),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg),
    ]);

    // =====================================================
    // NEGATION SIMPLE PRESENT
    // =====================================================
    
    lexicon.add_pattern_slots("neg_present_pronoun_do_not_verb", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Adverb), r(WordType::VerbPl),
    ]);
    
    lexicon.add_pattern_slots("neg_present_sg3_does_not_verb", vec![
        r(WordType::PronounSg3), r(WordType::VerbSg), r(WordType::Adverb), r(WordType::VerbPl),
    ]);
    
    lexicon.add_pattern_slots("neg_present_noun_sg_does_not_verb", vec![
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg),
        r(WordType::VerbSg), r(WordType::Adverb), r(WordType::VerbPl),
    ]);
    
    lexicon.add_pattern_slots("neg_present_noun_pl_do_not_verb", vec![
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounPl),
        r(WordType::VerbPl), r(WordType::Adverb), r(WordType::VerbPl),
    ]);

    // =====================================================
    // NEGATION QUESTIONS
    // =====================================================
    
    lexicon.add_pattern_slots("neg_q_are_pronoun", vec![
        r(WordType::VerbPl), r(WordType::Adverb), r(WordType::PronounSubj),
    ]);
    
    lexicon.add_pattern_slots("neg_q_is_sg3", vec![
        r(WordType::VerbBe), r(WordType::Adverb), r(WordType::PronounSg3),
    ]);
    
    lexicon.add_pattern_slots("neg_q_do_pronoun", vec![
        r(WordType::VerbPl), r(WordType::Adverb), r(WordType::PronounSubj),
    ]);
    
    lexicon.add_pattern_slots("neg_q_does_sg3", vec![
        r(WordType::VerbSg), r(WordType::Adverb), r(WordType::PronounSg3),
    ]);

    // =====================================================
    // NEGATION DO/DOES QUESTIONS
    // =====================================================
    
    lexicon.add_pattern_slots("neg_q_do_pronoun_not_verb", vec![
        r(WordType::VerbPl), r(WordType::Adverb), r(WordType::PronounSubj), r(WordType::VerbPl),
    ]);
    
    lexicon.add_pattern_slots("neg_q_does_sg3_not_verb", vec![
        r(WordType::VerbSg), r(WordType::Adverb), r(WordType::PronounSg3), r(WordType::VerbPl),
    ]);
    
    lexicon.add_pattern_slots("neg_q_do_pronoun_not_verb_full", vec![
        r(WordType::VerbPl), r(WordType::PronounSubj), r(WordType::Adverb), r(WordType::VerbPl),
    ]);
    
    lexicon.add_pattern_slots("neg_q_does_sg3_not_verb_full", vec![
        r(WordType::VerbSg), r(WordType::PronounSg3), r(WordType::Adverb), r(WordType::VerbPl),
    ]);

    // =====================================================
    // COPULAR WITH DEMONSTRATIVES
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
    // YES/NO QUESTIONS WITH COMPLEMENTS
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
    // PROGRESSIVE QUESTIONS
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
    // PAST PROGRESSIVE QUESTIONS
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
    // QUESTIONS WITH DEMONSTRATIVES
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
    
    lexicon.add_pattern_slots("q_did_noun_sg_adv", vec![
        r(WordType::VerbPast), o(WordType::Determiner), o(WordType::Adjective),
        r(WordType::NounSg), r(WordType::Adverb),
    ]);
    
    lexicon.add_pattern_slots("q_did_noun_pl_adv", vec![
        r(WordType::VerbPast), o(WordType::Determiner), o(WordType::Adjective),
        r(WordType::NounPl), r(WordType::Adverb),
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
    // PROGRESSIVE WITH OBJECT (Subject + Be + VerbIng + Object)
    // Examples: "the dog is chasing the cat", "I am eating an apple"
    // =====================================================
    
    lexicon.add_pattern_slots("prog_i_am_ing_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbBe), r(WordType::VerbIng),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg), o(WordType::Adverb),
    ]);
    
    lexicon.add_pattern_slots("prog_sg3_is_ing_noun", vec![
        r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::VerbIng),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg), o(WordType::Adverb),
    ]);
    
    lexicon.add_pattern_slots("prog_pronoun_are_ing_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::VerbIng),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg), o(WordType::Adverb),
    ]);
    
    lexicon.add_pattern_slots("prog_noun_sg_is_ing_noun", vec![
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg),
        r(WordType::VerbBe), r(WordType::VerbIng),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg), o(WordType::Adverb),
    ]);
    
    lexicon.add_pattern_slots("prog_noun_pl_are_ing_noun", vec![
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounPl),
        r(WordType::VerbPl), r(WordType::VerbIng),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg), o(WordType::Adverb),
    ]);

    // =====================================================
    // PROGRESSIVE WITH POSSESSIVE OBJECT (Subject + Be + VerbIng + Possessive + Noun)
    // Examples: "the dog is chasing my cat", "she is eating my apple"
    // =====================================================
    
    lexicon.add_pattern_slots("prog_sg3_is_ing_poss_noun", vec![
        r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::VerbIng),
        r(WordType::Determiner), r(WordType::NounSg), o(WordType::Adverb),
    ]);
    
    lexicon.add_pattern_slots("prog_pronoun_are_ing_poss_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::VerbIng),
        r(WordType::Determiner), r(WordType::NounSg), o(WordType::Adverb),
    ]);
    
    lexicon.add_pattern_slots("prog_noun_sg_is_ing_poss_noun", vec![
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg),
        r(WordType::VerbBe), r(WordType::VerbIng),
        r(WordType::Determiner), r(WordType::NounSg), o(WordType::Adverb),
    ]);
    
    lexicon.add_pattern_slots("prog_noun_pl_are_ing_poss_noun", vec![
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounPl),
        r(WordType::VerbPl), r(WordType::VerbIng),
        r(WordType::Determiner), r(WordType::NounSg), o(WordType::Adverb),
    ]);
    
    // Progressive with possessive + adjective + noun
    lexicon.add_pattern_slots("prog_sg3_is_ing_poss_adj_noun", vec![
        r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::VerbIng),
        r(WordType::Determiner), r(WordType::Adjective), r(WordType::NounSg), o(WordType::Adverb),
    ]);
    
    lexicon.add_pattern_slots("prog_noun_sg_is_ing_poss_adj_noun", vec![
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg),
        r(WordType::VerbBe), r(WordType::VerbIng),
        r(WordType::Determiner), r(WordType::Adjective), r(WordType::NounSg), o(WordType::Adverb),
    ]);

    // =====================================================
    // PROGRESSIVE WITH PRONOUN OBJECT (Subject + Be + VerbIng + Pronoun)
    // Examples: "the dog is chasing me", "she is helping him"
    // =====================================================
    
    lexicon.add_pattern_slots("prog_sg3_is_ing_pronoun_obj", vec![
        r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::VerbIng),
        r(WordType::PronounObj), o(WordType::Adverb),
    ]);
    
    lexicon.add_pattern_slots("prog_pronoun_are_ing_pronoun_obj", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::VerbIng),
        r(WordType::PronounObj), o(WordType::Adverb),
    ]);
    
    lexicon.add_pattern_slots("prog_noun_sg_is_ing_pronoun_obj", vec![
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg),
        r(WordType::VerbBe), r(WordType::VerbIng),
        r(WordType::PronounObj), o(WordType::Adverb),
    ]);
    
    lexicon.add_pattern_slots("prog_noun_pl_are_ing_pronoun_obj", vec![
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounPl),
        r(WordType::VerbPl), r(WordType::VerbIng),
        r(WordType::PronounObj), o(WordType::Adverb),
    ]);

    // =====================================================
    // PROGRESSIVE WITH POSSESSIVE PRONOUN OBJECT (Subject + Be + VerbIng + Possessive Pronoun)
    // Examples: "the dog is chasing mine", "she is eating yours"
    // Note: Possessive pronouns (mine, yours, his, hers, ours, theirs)
    // =====================================================
    
    lexicon.add_pattern_slots("prog_sg3_is_ing_poss_pronoun", vec![
        r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::VerbIng),
        r(WordType::PronounSubj), o(WordType::Adverb),  // Using PronounSubj for possessive pronouns
    ]);
    
    lexicon.add_pattern_slots("prog_noun_sg_is_ing_poss_pronoun", vec![
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg),
        r(WordType::VerbBe), r(WordType::VerbIng),
        r(WordType::PronounSubj), o(WordType::Adverb),
    ]);

    // =====================================================
    // PROGRESSIVE WITH MULTIPLE OBJECTS (Subject + Be + VerbIng + Object + Prepositional Phrase)
    // Examples: "the dog is chasing the cat in the garden", "she is eating an apple at home"
    // =====================================================
    
    lexicon.add_pattern_slots("prog_sg3_is_ing_noun_prep_noun", vec![
        r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::VerbIng),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg),
        r(WordType::Preposition),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg), o(WordType::Adverb),
    ]);
    
    lexicon.add_pattern_slots("prog_noun_sg_is_ing_noun_prep_noun", vec![
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg),
        r(WordType::VerbBe), r(WordType::VerbIng),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg),
        r(WordType::Preposition),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg), o(WordType::Adverb),
    ]);
    
    lexicon.add_pattern_slots("prog_sg3_is_ing_pronoun_obj_prep_noun", vec![
        r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::VerbIng),
        r(WordType::PronounObj), r(WordType::Preposition),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg), o(WordType::Adverb),
    ]);
    
    lexicon.add_pattern_slots("prog_noun_sg_is_ing_poss_noun_prep_noun", vec![
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg),
        r(WordType::VerbBe), r(WordType::VerbIng),
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::Preposition),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg), o(WordType::Adverb),
    ]);

    // =====================================================
    // PAST PROGRESSIVE WITH PRONOUN OBJECT (Subject + was/were + VerbIng + Pronoun)
    // Examples: "the dog was chasing me", "they were helping her"
    // =====================================================
    
    lexicon.add_pattern_slots("past_prog_sg3_was_ing_pronoun_obj", vec![
        r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::VerbIng),
        r(WordType::PronounObj), o(WordType::Adverb),
    ]);
    
    lexicon.add_pattern_slots("past_prog_pronoun_were_ing_pronoun_obj", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::VerbIng),
        r(WordType::PronounObj), o(WordType::Adverb),
    ]);
    
    lexicon.add_pattern_slots("past_prog_noun_sg_was_ing_pronoun_obj", vec![
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg),
        r(WordType::VerbBe), r(WordType::VerbIng),
        r(WordType::PronounObj), o(WordType::Adverb),
    ]);

    // =====================================================
    // PAST PROGRESSIVE WITH POSSESSIVE OBJECT (Subject + was/were + VerbIng + Possessive + Noun)
    // Examples: "the dog was chasing my cat", "she was eating his lunch"
    // =====================================================
    
    lexicon.add_pattern_slots("past_prog_sg3_was_ing_poss_noun", vec![
        r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::VerbIng),
        r(WordType::Determiner), r(WordType::NounSg), o(WordType::Adverb),
    ]);
    
    lexicon.add_pattern_slots("past_prog_noun_sg_was_ing_poss_noun", vec![
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg),
        r(WordType::VerbBe), r(WordType::VerbIng),
        r(WordType::Determiner), r(WordType::NounSg), o(WordType::Adverb),
    ]);

    // =====================================================
    // NEGATION PROGRESSIVE WITH PRONOUN OBJECT (Subject + Be + not + VerbIng + Pronoun)
    // Examples: "the dog is not chasing me", "she is not helping him"
    // =====================================================
    
    lexicon.add_pattern_slots("neg_prog_sg3_is_not_ing_pronoun_obj", vec![
        r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::Adverb), r(WordType::VerbIng),
        r(WordType::PronounObj), o(WordType::Adverb),
    ]);
    
    lexicon.add_pattern_slots("neg_prog_noun_sg_is_not_ing_pronoun_obj", vec![
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg),
        r(WordType::VerbBe), r(WordType::Adverb), r(WordType::VerbIng),
        r(WordType::PronounObj), o(WordType::Adverb),
    ]);

    // =====================================================
    // NEGATION PROGRESSIVE WITH POSSESSIVE OBJECT (Subject + Be + not + VerbIng + Possessive + Noun)
    // Examples: "the dog is not chasing my cat", "she is not eating his food"
    // =====================================================
    
    lexicon.add_pattern_slots("neg_prog_sg3_is_not_ing_poss_noun", vec![
        r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::Adverb), r(WordType::VerbIng),
        r(WordType::Determiner), r(WordType::NounSg), o(WordType::Adverb),
    ]);
    
    lexicon.add_pattern_slots("neg_prog_noun_sg_is_not_ing_poss_noun", vec![
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg),
        r(WordType::VerbBe), r(WordType::Adverb), r(WordType::VerbIng),
        r(WordType::Determiner), r(WordType::NounSg), o(WordType::Adverb),
    ]);

    // =====================================================
    // PROGRESSIVE QUESTIONS WITH PRONOUN OBJECT (Be + Subject + VerbIng + Pronoun?)
    // Examples: "Is the dog chasing me?", "Are they helping her?"
    // =====================================================
    
    lexicon.add_pattern_slots("q_prog_is_sg3_ing_pronoun_obj", vec![
        r(WordType::VerbBe), r(WordType::PronounSg3), r(WordType::VerbIng),
        r(WordType::PronounObj),
    ]);
    
    lexicon.add_pattern_slots("q_prog_are_pronoun_ing_pronoun_obj", vec![
        r(WordType::VerbPl), r(WordType::PronounSubj), r(WordType::VerbIng),
        r(WordType::PronounObj),
    ]);
    
    lexicon.add_pattern_slots("q_prog_is_noun_sg_ing_pronoun_obj", vec![
        r(WordType::VerbBe), o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg),
        r(WordType::VerbIng), r(WordType::PronounObj),
    ]);

    // =====================================================
    // PROGRESSIVE QUESTIONS WITH POSSESSIVE OBJECT (Be + Subject + VerbIng + Possessive + Noun?)
    // Examples: "Is the dog chasing my cat?", "Are you eating his food?"
    // =====================================================
    
    lexicon.add_pattern_slots("q_prog_is_sg3_ing_poss_noun", vec![
        r(WordType::VerbBe), r(WordType::PronounSg3), r(WordType::VerbIng),
        r(WordType::Determiner), r(WordType::NounSg),
    ]);
    
    lexicon.add_pattern_slots("q_prog_are_pronoun_ing_poss_noun", vec![
        r(WordType::VerbPl), r(WordType::PronounSubj), r(WordType::VerbIng),
        r(WordType::Determiner), r(WordType::NounSg),
    ]);
    
    lexicon.add_pattern_slots("q_prog_is_noun_sg_ing_poss_noun", vec![
        r(WordType::VerbBe), o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg),
        r(WordType::VerbIng), r(WordType::Determiner), r(WordType::NounSg),
    ]);

    // =====================================================
    // VERB + OBJECT + INFINITIVE (Subject + Verb + Object + to + Verb)
    // Examples: "I want you to go", "she told me to leave"
    // =====================================================
    
    lexicon.add_pattern_slots("verb_obj_inf_pronoun_verbpl_pronoun_to_verb", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::PronounObj),
        r(WordType::Preposition), r(WordType::VerbPl), o(WordType::Adverb),
    ]);
    
    lexicon.add_pattern_slots("verb_obj_inf_sg3_verbsg_pronoun_to_verb", vec![
        r(WordType::PronounSg3), r(WordType::VerbSg), r(WordType::PronounObj),
        r(WordType::Preposition), r(WordType::VerbPl), o(WordType::Adverb),
    ]);
    
    lexicon.add_pattern_slots("verb_obj_inf_noun_sg_verbsg_noun_to_verb", vec![
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg),
        r(WordType::VerbSg), o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg),
        r(WordType::Preposition), r(WordType::VerbPl),
    ]);

    // =====================================================
    // DOUBLE OBJECT CONSTRUCTIONS (Subject + Verb + Object + Object)
    // Examples: "I gave her the book", "she sent me a letter"
    // =====================================================
    
    lexicon.add_pattern_slots("double_obj_pronoun_verbpl_pronoun_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::PronounObj),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg), o(WordType::Adverb),
    ]);
    
    lexicon.add_pattern_slots("double_obj_sg3_verbsg_pronoun_noun", vec![
        r(WordType::PronounSg3), r(WordType::VerbSg), r(WordType::PronounObj),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg), o(WordType::Adverb),
    ]);
    
    lexicon.add_pattern_slots("double_obj_noun_sg_verbsg_noun_noun", vec![
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg),
        r(WordType::VerbSg), o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg), o(WordType::Adverb),
    ]);
    
    // Progressive with pronoun object
    lexicon.add_pattern_slots("prog_sg3_is_ing_pronoun", vec![
        r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::VerbIng),
        r(WordType::PronounObj), o(WordType::Adverb),
    ]);
    
    lexicon.add_pattern_slots("prog_pronoun_are_ing_pronoun", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::VerbIng),
        r(WordType::PronounObj), o(WordType::Adverb),
    ]);

    // =====================================================
    // PROGRESSIVE WITH PREPOSITIONAL PHRASE
    // Examples: "the dog is running in the park", "she is sitting on the chair"
    // =====================================================
    
    lexicon.add_pattern_slots("prog_sg3_is_ing_prep_noun", vec![
        r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::VerbIng),
        r(WordType::Preposition),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg), o(WordType::Adverb),
    ]);
    
    lexicon.add_pattern_slots("prog_pronoun_are_ing_prep_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::VerbIng),
        r(WordType::Preposition),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg), o(WordType::Adverb),
    ]);
    
    lexicon.add_pattern_slots("prog_noun_sg_is_ing_prep_noun", vec![
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg),
        r(WordType::VerbBe), r(WordType::VerbIng), r(WordType::Preposition),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg), o(WordType::Adverb),
    ]);
    
    lexicon.add_pattern_slots("prog_noun_pl_are_ing_prep_noun", vec![
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounPl),
        r(WordType::VerbPl), r(WordType::VerbIng), r(WordType::Preposition),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg), o(WordType::Adverb),
    ]);

    // =====================================================
    // PROGRESSIVE WITH ADVERB
    // Examples: "the dog is happily chasing the cat", "she is running quickly"
    // =====================================================
    
    lexicon.add_pattern_slots("prog_sg3_is_adv_ing_noun", vec![
        r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::Adverb), r(WordType::VerbIng),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg),
    ]);
    
    lexicon.add_pattern_slots("prog_noun_sg_is_adv_ing_prep_noun", vec![
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg),
        r(WordType::VerbBe), r(WordType::Adverb), r(WordType::VerbIng), r(WordType::Preposition),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg),
    ]);

    // =====================================================
    // NEGATION PROGRESSIVE (Subject + Be + not + VerbIng + Object)
    // Examples: "the dog is not chasing the cat", "I am not eating"
    // =====================================================
    
    lexicon.add_pattern_slots("neg_prog_i_am_not_ing", vec![
        r(WordType::PronounSubj), r(WordType::VerbBe), r(WordType::Adverb), r(WordType::VerbIng),
        o(WordType::Adverb),
    ]);
    
    lexicon.add_pattern_slots("neg_prog_i_am_not_ing_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbBe), r(WordType::Adverb), r(WordType::VerbIng),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg), o(WordType::Adverb),
    ]);
    
    lexicon.add_pattern_slots("neg_prog_sg3_is_not_ing_noun", vec![
        r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::Adverb), r(WordType::VerbIng),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg), o(WordType::Adverb),
    ]);
    
    lexicon.add_pattern_slots("neg_prog_noun_sg_is_not_ing_noun", vec![
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg),
        r(WordType::VerbBe), r(WordType::Adverb), r(WordType::VerbIng),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg), o(WordType::Adverb),
    ]);

    // =====================================================
    // PROGRESSIVE QUESTIONS (Be + Subject + VerbIng + Object)
    // Examples: "Is the dog chasing the cat?", "Are you eating?"
    // =====================================================
    
    lexicon.add_pattern_slots("q_prog_is_sg3_ing_noun", vec![
        r(WordType::VerbBe), r(WordType::PronounSg3), r(WordType::VerbIng),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg),
    ]);
    
    lexicon.add_pattern_slots("q_prog_are_pronoun_ing_noun", vec![
        r(WordType::VerbPl), r(WordType::PronounSubj), r(WordType::VerbIng),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg),
    ]);
    
    lexicon.add_pattern_slots("q_prog_is_noun_sg_ing_noun", vec![
        r(WordType::VerbBe), o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg),
        r(WordType::VerbIng),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg),
    ]);
    
    lexicon.add_pattern_slots("q_prog_are_noun_pl_ing_noun", vec![
        r(WordType::VerbPl), o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounPl),
        r(WordType::VerbIng),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg),
    ]);

    // =====================================================
    // PAST PROGRESSIVE WITH OBJECT (Was/Were + Subject + VerbIng + Object)
    // Examples: "the dog was chasing the cat", "they were eating dinner"
    // =====================================================
    
    lexicon.add_pattern_slots("past_prog_sg3_was_ing_noun", vec![
        r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::VerbIng),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg), o(WordType::Adverb),
    ]);
    
    lexicon.add_pattern_slots("past_prog_pronoun_were_ing_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::VerbIng),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg), o(WordType::Adverb),
    ]);
    
    lexicon.add_pattern_slots("past_prog_noun_sg_was_ing_noun", vec![
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg),
        r(WordType::VerbBe), r(WordType::VerbIng),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg), o(WordType::Adverb),
    ]);
    
    lexicon.add_pattern_slots("past_prog_noun_pl_were_ing_prep_noun", vec![
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounPl),
        r(WordType::VerbPl), r(WordType::VerbIng), r(WordType::Preposition),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg),
    ]);

    // =====================================================
    // NEGATION PAST PROGRESSIVE (Subject + was/were + not + VerbIng + Object)
    // Examples: "the dog was not chasing the cat"
    // =====================================================
    
    lexicon.add_pattern_slots("neg_past_prog_sg3_was_not_ing_noun", vec![
        r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::Adverb), r(WordType::VerbIng),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg),
    ]);
    
    lexicon.add_pattern_slots("neg_past_prog_noun_sg_was_not_ing_noun", vec![
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg),
        r(WordType::VerbBe), r(WordType::Adverb), r(WordType::VerbIng),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg),
    ]);

    // =====================================================
    // PASSIVE VOICE (Subject + be + past participle)
    // Examples: "the cat is chased by the dog", "the cake was eaten"
    // =====================================================
    
    lexicon.add_pattern_slots("passive_sg3_is_pastpart", vec![
        r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::VerbPast),
        o(WordType::Adverb),
    ]);
    
    lexicon.add_pattern_slots("passive_noun_sg_is_pastpart", vec![
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg),
        r(WordType::VerbBe), r(WordType::VerbPast), o(WordType::Adverb),
    ]);
    
    lexicon.add_pattern_slots("passive_noun_pl_are_pastpart", vec![
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounPl),
        r(WordType::VerbPl), r(WordType::VerbPast), o(WordType::Adverb),
    ]);
    
    // Passive with "by" phrase
    lexicon.add_pattern_slots("passive_noun_sg_is_pastpart_by_noun", vec![
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg),
        r(WordType::VerbBe), r(WordType::VerbPast), r(WordType::Preposition),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg),
    ]);
    
    lexicon.add_pattern_slots("passive_noun_pl_are_pastpart_by_noun", vec![
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounPl),
        r(WordType::VerbPl), r(WordType::VerbPast), r(WordType::Preposition),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg),
    ]);

    // =====================================================
    // COMPLEX SENTENCES WITH THAT-CLAUSES
    // Examples: "I think that the dog is chasing the cat"
    // =====================================================
    
    lexicon.add_pattern_slots("complex_pronoun_verb_that_clause", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Conjunction),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg),
        r(WordType::VerbSg),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg),
    ]);
    
    lexicon.add_pattern_slots("complex_sg3_verbsg_that_clause", vec![
        r(WordType::PronounSg3), r(WordType::VerbSg), r(WordType::Conjunction),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg),
        r(WordType::VerbSg),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg),
    ]);

    // =====================================================
    // ADJECTIVE PHRASES (be + adjective + preposition)
    // Examples: "the dog is afraid of the cat", "she is good at singing"
    // =====================================================
    
    lexicon.add_pattern_slots("adjphrase_sg3_is_adj_prep_noun", vec![
        r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::Adjective),
        r(WordType::Preposition),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg),
    ]);
    
    lexicon.add_pattern_slots("adjphrase_noun_sg_is_adj_prep_noun", vec![
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg),
        r(WordType::VerbBe), r(WordType::Adjective), r(WordType::Preposition),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg),
    ]);
    
    lexicon.add_pattern_slots("adjphrase_pronoun_are_adj_prep_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Adjective),
        r(WordType::Preposition),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg),
    ]);

    // =====================================================
    // VERB + INFINITIVE (Subject + verb + to + verb)
    // Examples: "I want to eat", "she needs to go home"
    // =====================================================
    
    lexicon.add_pattern_slots("inf_pronoun_verbpl_to_verb", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Preposition),
        r(WordType::VerbPl), o(WordType::Adverb),
    ]);
    
    lexicon.add_pattern_slots("inf_sg3_verbsg_to_verb", vec![
        r(WordType::PronounSg3), r(WordType::VerbSg), r(WordType::Preposition),
        r(WordType::VerbPl), o(WordType::Adverb),
    ]);
    
    lexicon.add_pattern_slots("inf_noun_sg_verbsg_to_verb_noun", vec![
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg),
        r(WordType::VerbSg), r(WordType::Preposition), r(WordType::VerbPl),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg),
    ]);

    // =====================================================
    // VERB + GERUND (Subject + verb + VerbIng)
    // Examples: "I enjoy reading", "she likes swimming"
    // =====================================================
    
    lexicon.add_pattern_slots("gerund_pronoun_verbpl_ing", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::VerbIng),
        o(WordType::Adverb),
    ]);
    
    lexicon.add_pattern_slots("gerund_sg3_verbsg_ing_noun", vec![
        r(WordType::PronounSg3), r(WordType::VerbSg), r(WordType::VerbIng),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg),
    ]);

    // =====================================================
    // COMPARATIVE STRUCTURES (Subject + be + adjective + than + noun)
    // Examples: "the dog is bigger than the cat", "she is faster than him"
    // =====================================================
    
    lexicon.add_pattern_slots("comparative_noun_sg_is_adj_than_noun", vec![
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg),
        r(WordType::VerbBe), r(WordType::Adjective), r(WordType::Conjunction),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg),
    ]);
    
    lexicon.add_pattern_slots("comparative_pronoun_are_adj_than_pronoun", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Adjective),
        r(WordType::Conjunction), r(WordType::PronounObj),
    ]);

    // =====================================================
    // SUPERLATIVE STRUCTURES (Subject + be + the + adjective + of/in)
    // Examples: "the dog is the biggest in the park"
    // =====================================================
    
    lexicon.add_pattern_slots("superlative_noun_sg_is_det_adj_prep_noun", vec![
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg),
        r(WordType::VerbBe), r(WordType::Determiner), r(WordType::Adjective),
        r(WordType::Preposition),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg),
    ]);

    // =====================================================
    // POSSESSIVE WITH GERUND (Possessive + VerbIng + Object)
    // Examples: "the dog's chasing the cat", "my singing annoys him"
    // =====================================================
    
    lexicon.add_pattern_slots("poss_gerund_noun_sg_poss_ing_noun", vec![
        o(WordType::Determiner), r(WordType::NounSg), r(WordType::NounSg),
        r(WordType::VerbIng),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg),
    ]);
    
    lexicon.add_pattern_slots("poss_gerund_det_ing_noun", vec![
        r(WordType::Determiner), r(WordType::VerbIng),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg),
    ]);

    // =====================================================
    // CONDITIONAL SENTENCES (If + subject + verb, subject + will + verb)
    // Examples: "if the dog chases the cat, the cat will run"
    // =====================================================
    
    lexicon.add_pattern_slots("conditional_if_present_future", vec![
        r(WordType::Conjunction), o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg),
        r(WordType::VerbSg), o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg),
        r(WordType::Conjunction), o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg),
        r(WordType::Auxiliary), r(WordType::VerbPl),
    ]);
    
    lexicon.add_pattern_slots("conditional_if_pronoun_present_pronoun_will_verb", vec![
        r(WordType::Conjunction), r(WordType::PronounSubj), r(WordType::VerbPl),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg),
        r(WordType::Conjunction), r(WordType::PronounSubj), r(WordType::Auxiliary),
        r(WordType::VerbPl),
    ]);

    // =====================================================
    // ADVERBIAL CLAUSES (When/While/Because + clause, main clause)
    // Examples: "when the dog barks, the cat runs away"
    // =====================================================
    
    lexicon.add_pattern_slots("advclause_when_subj_verb_main", vec![
        r(WordType::Conjunction), o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg),
        r(WordType::VerbSg), r(WordType::Conjunction),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg),
        r(WordType::VerbSg), r(WordType::Adverb),
    ]);

    // =====================================================
    // REPORTED SPEECH (Subject + said/told + that + clause)
    // Examples: "she said that the dog is chasing the cat"
    // =====================================================
    
    lexicon.add_pattern_slots("reported_speech_pronoun_said_that_clause", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::Conjunction),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg),
        r(WordType::VerbSg),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg),
    ]);
    
    lexicon.add_pattern_slots("reported_speech_sg3_told_obj_that_clause", vec![
        r(WordType::PronounSg3), r(WordType::VerbPast), r(WordType::PronounObj),
        r(WordType::Conjunction),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg),
        r(WordType::VerbPast),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg),
    ]);

    // =====================================================
    // THERE + BE + NOUN + VERBING (existential with progressive)
    // Examples: "there is a dog chasing the cat"
    // =====================================================
    
    lexicon.add_pattern_slots("existential_there_is_noun_ing_noun", vec![
        r(WordType::Adverb), r(WordType::VerbBe),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg),
        r(WordType::VerbIng),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg),
    ]);
    
    lexicon.add_pattern_slots("existential_there_are_noun_ing_noun", vec![
        r(WordType::Adverb), r(WordType::VerbPl),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounPl),
        r(WordType::VerbIng),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg),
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

    // =====================================================
    // POSSESSIVE PATTERNS WITH APOSTROPHE TOKEN
    // Examples: "John's car", "the cat's toy", "dogs' toys"
    // Note: Apostrophe is tokenized separately by utils/mod.rs
    // =====================================================
    
    // Proper noun + apostrophe + s + noun
    // "John's car", "Mary's house"
    lexicon.add_pattern_slots("poss_name_apos_s_noun", vec![
        r(WordType::NounSg),               // "John"
        r(WordType::Apostrophe),           // "'"
        r(WordType::NounSg),               // "s"
        r(WordType::NounSg),               // "car"
    ]);
    
    // Proper noun + apostrophe + s + adjective + noun
    // "John's red car"
    lexicon.add_pattern_slots("poss_name_apos_s_adj_noun", vec![
        r(WordType::NounSg),               // "John"
        r(WordType::Apostrophe),           // "'"
        r(WordType::NounSg),               // "s"
        r(WordType::Adjective),            // "red"
        r(WordType::NounSg),               // "car"
    ]);
    
    // Determiner + noun + apostrophe + s + noun
    // "the cat's toy", "a dog's bone"
    lexicon.add_pattern_slots("poss_det_noun_apos_s_noun", vec![
        r(WordType::Determiner),           // "the"
        r(WordType::NounSg),               // "cat"
        r(WordType::Apostrophe),           // "'"
        r(WordType::NounSg),               // "s"
        r(WordType::NounSg),               // "toy"
    ]);
    
    // Determiner + adjective + noun + apostrophe + s + noun
    // "the big cat's toy"
    lexicon.add_pattern_slots("poss_det_adj_noun_apos_s_noun", vec![
        r(WordType::Determiner),           // "the"
        r(WordType::Adjective),            // "big"
        r(WordType::NounSg),               // "cat"
        r(WordType::Apostrophe),           // "'"
        r(WordType::NounSg),               // "s"
        r(WordType::NounSg),               // "toy"
    ]);
    
    // Plural noun + apostrophe (no s) + noun
    // "dogs' toys", "teachers' lounge"
    lexicon.add_pattern_slots("poss_pl_noun_apos_noun", vec![
        r(WordType::NounPl),               // "dogs"
        r(WordType::Apostrophe),           // "'"
        r(WordType::NounPl),               // "toys"
    ]);
    
    // Determiner + plural noun + apostrophe + noun
    // "the dogs' toys"
    lexicon.add_pattern_slots("poss_det_pl_noun_apos_noun", vec![
        r(WordType::Determiner),           // "the"
        r(WordType::NounPl),               // "dogs"
        r(WordType::Apostrophe),           // "'"
        r(WordType::NounPl),               // "toys"
    ]);
    
    // Name ending with s + apostrophe only (no additional s)
    // "James' car", "Jesus' teachings"
    lexicon.add_pattern_slots("poss_name_s_apos_noun", vec![
        r(WordType::NounSg),               // "James"
        r(WordType::Apostrophe),           // "'"
        r(WordType::NounSg),               // "car"
    ]);
    
    // =====================================================
    // PROGRESSIVE WITH POSSESSIVE OBJECT (apostrophe form)
    // Examples: "the dog is chasing John's cat"
    // =====================================================
    
    // Singular subject + possessive object (name + apostrophe + s)
    lexicon.add_pattern_slots("prog_sg_subj_poss_apos_obj", vec![
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg),
        r(WordType::VerbBe), r(WordType::VerbIng),
        r(WordType::NounSg),               // "John"
        r(WordType::Apostrophe),           // "'"
        r(WordType::NounSg),               // "s"
        r(WordType::NounSg),               // "cat"
    ]);
    
    // Singular subject + possessive object (determiner + noun + apostrophe + s)
    // "the dog is chasing the cat's toy"
    lexicon.add_pattern_slots("prog_sg_subj_det_poss_apos_obj", vec![
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg),
        r(WordType::VerbBe), r(WordType::VerbIng),
        r(WordType::Determiner),           // "the"
        r(WordType::NounSg),               // "cat"
        r(WordType::Apostrophe),           // "'"
        r(WordType::NounSg),               // "s"
        r(WordType::NounSg),               // "toy"
    ]);
    
    // Plural subject + possessive object
    // "the dogs are chasing John's cat"
    lexicon.add_pattern_slots("prog_pl_subj_poss_apos_obj", vec![
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounPl),
        r(WordType::VerbPl), r(WordType::VerbIng),
        r(WordType::NounSg),               // "John"
        r(WordType::Apostrophe),           // "'"
        r(WordType::NounSg),               // "s"
        r(WordType::NounSg),               // "cat"
    ]);
    
    // =====================================================
    // POSSESSIVE AS SUBJECT
    // Examples: "John's car is red", "The cat's toy is missing"
    // =====================================================
    
    // Possessive as subject of copular sentence
    lexicon.add_pattern_slots("poss_subj_apos_s_noun_copula_adj", vec![
        r(WordType::NounSg),               // "John"
        r(WordType::Apostrophe),           // "'"
        r(WordType::NounSg),               // "s"
        r(WordType::NounSg),               // "car"
        r(WordType::VerbBe),               // "is"
        r(WordType::Adjective),            // "red"
    ]);
    
    // Possessive as subject in progressive sentence
    // "John's dog is chasing the cat"
    lexicon.add_pattern_slots("poss_subj_apos_s_noun_prog_obj", vec![
        r(WordType::NounSg),               // "John"
        r(WordType::Apostrophe),           // "'"
        r(WordType::NounSg),               // "s"
        r(WordType::NounSg),               // "dog"
        r(WordType::VerbBe),               // "is"
        r(WordType::VerbIng),              // "chasing"
        r(WordType::Determiner),           // "the"
        r(WordType::NounSg),               // "cat"
    ]);
    
    // =====================================================
    // DOUBLE POSSESSIVE (of + possessive)
    // Examples: "a friend of John's", "a car of my mother's"
    // =====================================================
    
    lexicon.add_pattern_slots("double_poss_of_name_apos_s", vec![
        r(WordType::Determiner),           // "a"
        r(WordType::NounSg),               // "friend"
        r(WordType::Preposition),          // "of"
        r(WordType::NounSg),               // "John"
        r(WordType::Apostrophe),           // "'"
        r(WordType::NounSg),               // "s"
    ]);
    
    lexicon.add_pattern_slots("double_poss_of_det_noun_apos_s", vec![
        r(WordType::Determiner),           // "a"
        r(WordType::NounSg),               // "car"
        r(WordType::Preposition),          // "of"
        r(WordType::Determiner),           // "my"
        r(WordType::NounSg),               // "mother"
        r(WordType::Apostrophe),           // "'"
        r(WordType::NounSg),               // "s"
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
    println!("   • Progressive: be + VerbIng for ongoing actions");
    println!("   • Passive: be + past participle");
    println!("   • Infinitives: to + base verb");
    println!("   • Gerunds: VerbIng as noun");
    println!("   • Conditionals: if... then...");
    println!();
}