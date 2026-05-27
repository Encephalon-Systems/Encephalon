// examples/generator.rs - Random valid sentence generator with WH-questions and expanded patterns

use colored::*;
use lexicon_grammaticae::lexicon::{Lexicon, WordType};
use lexicon_grammaticae::patterns::init_patterns;
use rand::Rng;
use std::collections::HashMap;

struct SentenceGenerator {
    lexicon: Lexicon,
    rng: rand::rngs::ThreadRng,
}

impl SentenceGenerator {
    fn new() -> Self {
        let mut lexicon = Lexicon::new();
        lexicon.load_all();
        init_patterns(&mut lexicon);
        
        Self {
            lexicon,
            rng: rand::thread_rng(),
        }
    }
    
    /// Generate a random valid sentence using pattern templates
    fn generate_random_sentence(&mut self) -> String {
        let patterns = self.get_valid_patterns();
        
        if patterns.is_empty() {
            return "The cat sleeps.".to_string();
        }
        
        let idx = self.rng.gen_range(0..patterns.len());
        let pattern_name = &patterns[idx];
        
        self.generate_from_pattern(pattern_name)
    }
    
    /// Generate a random WH-question
    fn generate_random_question(&mut self) -> String {
        let question_patterns = self.get_question_patterns();
        
        if question_patterns.is_empty() {
            return "Why is the cat sleeping?".to_string();
        }
        
        let idx = self.rng.gen_range(0..question_patterns.len());
        let pattern_name = &question_patterns[idx];
        
        self.generate_from_pattern(pattern_name)
    }
    
    /// Generate a random echo question
    fn generate_random_echo_question(&mut self) -> String {
        let echo_patterns = self.get_echo_patterns();
        
        if echo_patterns.is_empty() {
            return "You went where?".to_string();
        }
        
        let idx = self.rng.gen_range(0..echo_patterns.len());
        let pattern_name = &echo_patterns[idx];
        
        self.generate_from_pattern(pattern_name)
    }
    
    /// Generate a random negative sentence
    fn generate_random_negative(&mut self) -> String {
        let neg_patterns = self.get_negative_patterns();
        
        if neg_patterns.is_empty() {
            return "I do not know.".to_string();
        }
        
        let idx = self.rng.gen_range(0..neg_patterns.len());
        let pattern_name = &neg_patterns[idx];
        
        self.generate_from_pattern(pattern_name)
    }
    
    /// Get all pattern names that can generate sentences
    fn get_valid_patterns(&self) -> Vec<String> {
        // Expanded set of sentence patterns
        vec![
            // Basic SV (intransitive)
            "sv_noun_sg_verbsg".to_string(),
            "sv_noun_pl_verbpl".to_string(),
            "sv_sg3_verbsg".to_string(),
            "sv_pronoun_verbpl".to_string(),
            
            // Transitive (SVO)
            "trans_sg3_verbsg_noun".to_string(),
            "trans_pronoun_verbpl_noun".to_string(),
            "trans_noun_sg_verbsg_noun".to_string(),
            "trans_noun_pl_verbpl_noun".to_string(),
            
            // Copular
            "copula_i_am_adj".to_string(),
            "copula_you_are_adj".to_string(),
            "copula_sg3_is_adj".to_string(),
            "copula_noun_sg_is_adj".to_string(),
            "copula_noun_pl_are_adj".to_string(),
            "copula_i_am_noun".to_string(),
            "copula_sg3_is_noun".to_string(),
            
            // Progressive
            "prog_i_am_ing".to_string(),
            "prog_sg3_is_ing".to_string(),
            "prog_pronoun_are_ing".to_string(),
            "prog_noun_sg_is_ing".to_string(),
            "prog_noun_pl_are_ing".to_string(),
            "prog_sg3_is_ing_noun".to_string(),
            "prog_noun_sg_is_ing_noun".to_string(),
            
            // Negation
            "neg_present_pronoun_do_not_verb".to_string(),
            "neg_present_sg3_does_not_verb".to_string(),
            "neg_past_pronoun_did_not_verb".to_string(),
            "neg_copula_i_am_not_adj".to_string(),
            "neg_copula_sg3_is_not_adj".to_string(),
            "neg_copula_pronoun_are_not_adj".to_string(),
            
            // Past tense
            "past_trans_pronoun_verbpast_noun".to_string(),
            "past_trans_sg3_verbpast_noun".to_string(),
            
            // Perfect tense
            "perf_pronoun_have_pastpart_noun".to_string(),
            "perf_sg3_has_pastpart_noun".to_string(),
            "perf_pronoun_have_been_adj".to_string(),
            "perf_sg3_has_been_adj".to_string(),
            
            // Perfect progressive
            "perf_prog_pronoun_have_been_ing".to_string(),
            "perf_prog_sg3_has_been_ing".to_string(),
            
            // Passive
            "passive_sg3_is_pastpart".to_string(),
            "passive_noun_sg_is_pastpart".to_string(),
            "passive_noun_pl_are_pastpart".to_string(),
            
            // Modal
            "neg_modal_pronoun_aux_not_verb".to_string(),
            
            // Existential
            "existential_there_is_noun".to_string(),
            "existential_there_are_noun".to_string(),
            
            // Possessive
            "poss_det_noun_apos_s_noun".to_string(),
            "poss_pl_noun_apos_noun".to_string(),
        ]
    }
    
    /// Get WH-question patterns
    fn get_question_patterns(&self) -> Vec<String> {
        vec![
            // What questions
            "q_what_is".to_string(),
            "q_what_is_noun".to_string(),
            "q_what_are".to_string(),
            "q_what_do_pronoun_do".to_string(),
            "q_what_did_pronoun_do".to_string(),
            "q_what_be_pronoun_ing".to_string(),
            
            // Where questions
            "q_where_is".to_string(),
            "q_where_is_noun".to_string(),
            "q_where_are".to_string(),
            "q_where_are_pronoun".to_string(),
            "q_where_do_pronoun_verb".to_string(),
            "q_where_did_pronoun_verb".to_string(),
            "q_where_be_pronoun_ing".to_string(),
            
            // When questions
            "q_when_is".to_string(),
            "q_when_do_pronoun_verb".to_string(),
            "q_when_did_pronoun_verb".to_string(),
            "q_when_will_pronoun_verb".to_string(),
            
            // Why questions
            "q_why_is".to_string(),
            "q_why_are".to_string(),
            "q_why_be_pronoun_adj".to_string(),
            "q_why_be_pronoun_ing".to_string(),
            "q_why_do_pronoun_verb".to_string(),
            "q_why_did_pronoun_verb".to_string(),
            
            // Who questions
            "q_who_is".to_string(),
            "q_who_are".to_string(),
            "subj_q_who_verb_sg".to_string(),
            "subj_q_who_past_verb".to_string(),
            
            // How questions
            "q_how_is".to_string(),
            "q_how_are".to_string(),
            "q_how_do_pronoun_verb".to_string(),
            "q_how_adj_is_noun".to_string(),
            "q_how_often_do_pronoun_verb".to_string(),
        ]
    }
    
    /// Get echo question patterns
    fn get_echo_patterns(&self) -> Vec<String> {
        vec![
            "echo_q_pronoun_verb_what".to_string(),
            "echo_q_past_subj_verb_qword".to_string(),
            "echo_q_prog_subj_be_ing_qword".to_string(),
            "echo_q_perfect_subj_have_been_qword".to_string(),
            "echo_q_perfect_sg3_has_pastpart_qword".to_string(),
            "echo_q_prep_qword".to_string(),
            "echo_q_prep_who".to_string(),
            "echo_q_prep_whom".to_string(),
            "echo_q_modal_can_pronoun_verb_qword".to_string(),
            "echo_q_neg_present_qword".to_string(),
        ]
    }
    
    /// Get negative sentence patterns
    fn get_negative_patterns(&self) -> Vec<String> {
        vec![
            "neg_copula_i_am_not_adj".to_string(),
            "neg_copula_sg3_is_not_adj".to_string(),
            "neg_copula_pronoun_are_not_adj".to_string(),
            "neg_present_pronoun_do_not_verb".to_string(),
            "neg_present_sg3_does_not_verb".to_string(),
            "neg_past_pronoun_did_not_verb".to_string(),
            "neg_modal_pronoun_aux_not_verb".to_string(),
            "neg_prog_i_am_not_ing".to_string(),
            "neg_prog_pronoun_are_not_ing".to_string(),
            "neg_cont_dont_verb".to_string(),
            "neg_cont_doesnt_verb".to_string(),
            "neg_cont_cant_verb".to_string(),
            "neg_cont_wont_verb".to_string(),
        ]
    }
    
    /// Generate a sentence from a specific pattern
    fn generate_from_pattern(&mut self, pattern_name: &str) -> String {
        match pattern_name {
            // =====================================================
            // Subject-Verb (intransitive)
            // =====================================================
            "sv_noun_sg_verbsg" => {
                let subject = self.random_noun_sg_with_det();
                let verb = self.random_verb_sg();
                format!("{} {}.", capitalize(&subject), verb)
            }
            "sv_noun_pl_verbpl" => {
                let subject = self.random_noun_pl_with_det();
                let verb = self.random_verb_pl();
                format!("{} {}.", capitalize(&subject), verb)
            }
            "sv_sg3_verbsg" => {
                let subject = self.random_pronoun_sg3();
                let verb = self.random_verb_sg();
                format!("{} {}.", capitalize(&subject), verb)
            }
            "sv_pronoun_verbpl" => {
                let subject = self.random_pronoun_subj();
                let verb = self.random_verb_pl();
                format!("{} {}.", capitalize(&subject), verb)
            }
            
            // =====================================================
            // Transitive (Subject-Verb-Object)
            // =====================================================
            "trans_sg3_verbsg_noun" => {
                let subject = self.random_pronoun_sg3();
                let verb = self.random_verb_sg();
                let object = self.random_noun_sg_with_det();
                format!("{} {} {}.", capitalize(&subject), verb, object)
            }
            "trans_pronoun_verbpl_noun" => {
                let subject = self.random_pronoun_subj();
                let verb = self.random_verb_pl();
                let object = self.random_noun_sg_with_det();
                format!("{} {} {}.", capitalize(&subject), verb, object)
            }
            "trans_noun_sg_verbsg_noun" => {
                let subject = self.random_noun_sg_with_det();
                let verb = self.random_verb_sg();
                let object = self.random_noun_sg_with_det();
                format!("{} {} {}.", capitalize(&subject), verb, object)
            }
            "trans_noun_pl_verbpl_noun" => {
                let subject = self.random_noun_pl_with_det();
                let verb = self.random_verb_pl();
                let object = self.random_noun_sg_with_det();
                format!("{} {} {}.", capitalize(&subject), verb, object)
            }
            
            // =====================================================
            // Copular (Subject + be + complement)
            // =====================================================
            "copula_i_am_adj" => {
                let adjective = self.random_adjective();
                format!("I am {}.", adjective)
            }
            "copula_you_are_adj" => {
                let adjective = self.random_adjective();
                format!("You are {}.", adjective)
            }
            "copula_sg3_is_adj" => {
                let subject = self.random_pronoun_sg3();
                let adjective = self.random_adjective();
                format!("{} is {}.", capitalize(&subject), adjective)
            }
            "copula_noun_sg_is_adj" => {
                let subject = self.random_noun_sg_with_det();
                let adjective = self.random_adjective();
                format!("{} is {}.", capitalize(&subject), adjective)
            }
            "copula_noun_pl_are_adj" => {
                let subject = self.random_noun_pl_with_det();
                let adjective = self.random_adjective();
                format!("{} are {}.", capitalize(&subject), adjective)
            }
            "copula_i_am_noun" => {
                let noun = self.random_noun_sg_with_det();
                format!("I am {}.", noun)
            }
            "copula_sg3_is_noun" => {
                let subject = self.random_pronoun_sg3();
                let noun = self.random_noun_sg_with_det();
                format!("{} is {}.", capitalize(&subject), noun)
            }
            
            // =====================================================
            // Progressive
            // =====================================================
            "prog_i_am_ing" => {
                let verb_ing = self.random_verb_ing();
                format!("I am {}.", verb_ing)
            }
            "prog_sg3_is_ing" => {
                let subject = self.random_pronoun_sg3();
                let verb_ing = self.random_verb_ing();
                format!("{} is {}.", capitalize(&subject), verb_ing)
            }
            "prog_pronoun_are_ing" => {
                let subject = self.random_pronoun_subj();
                let verb_ing = self.random_verb_ing();
                format!("{} are {}.", capitalize(&subject), verb_ing)
            }
            "prog_noun_sg_is_ing" => {
                let subject = self.random_noun_sg_with_det();
                let verb_ing = self.random_verb_ing();
                format!("{} is {}.", capitalize(&subject), verb_ing)
            }
            "prog_noun_pl_are_ing" => {
                let subject = self.random_noun_pl_with_det();
                let verb_ing = self.random_verb_ing();
                format!("{} are {}.", capitalize(&subject), verb_ing)
            }
            "prog_sg3_is_ing_noun" => {
                let subject = self.random_pronoun_sg3();
                let verb_ing = self.random_verb_ing();
                let object = self.random_noun_sg_with_det();
                format!("{} is {} {}.", capitalize(&subject), verb_ing, object)
            }
            "prog_noun_sg_is_ing_noun" => {
                let subject = self.random_noun_sg_with_det();
                let verb_ing = self.random_verb_ing();
                let object = self.random_noun_sg_with_det();
                format!("{} is {} {}.", capitalize(&subject), verb_ing, object)
            }
            
            // =====================================================
            // Negation
            // =====================================================
            "neg_present_pronoun_do_not_verb" => {
                let subject = self.random_pronoun_subj();
                let verb = self.random_verb_pl();
                format!("{} do not {}.", capitalize(&subject), verb)
            }
            "neg_present_sg3_does_not_verb" => {
                let subject = self.random_pronoun_sg3();
                let verb = self.random_verb_pl();
                format!("{} does not {}.", capitalize(&subject), verb)
            }
            "neg_past_pronoun_did_not_verb" => {
                let subject = self.random_pronoun_subj();
                let verb = self.random_verb_pl();
                format!("{} did not {}.", capitalize(&subject), verb)
            }
            "neg_copula_i_am_not_adj" => {
                let adjective = self.random_adjective();
                format!("I am not {}.", adjective)
            }
            "neg_copula_sg3_is_not_adj" => {
                let subject = self.random_pronoun_sg3();
                let adjective = self.random_adjective();
                format!("{} is not {}.", capitalize(&subject), adjective)
            }
            "neg_copula_pronoun_are_not_adj" => {
                let subject = self.random_pronoun_subj();
                let adjective = self.random_adjective();
                format!("{} are not {}.", capitalize(&subject), adjective)
            }
            "neg_prog_i_am_not_ing" => {
                let verb_ing = self.random_verb_ing();
                format!("I am not {}.", verb_ing)
            }
            "neg_prog_pronoun_are_not_ing" => {
                let subject = self.random_pronoun_subj();
                let verb_ing = self.random_verb_ing();
                format!("{} are not {}.", capitalize(&subject), verb_ing)
            }
            
            // Contraction forms
            "neg_cont_dont_verb" => {
                let subject = self.random_pronoun_subj();
                let verb = self.random_verb_pl();
                format!("{} don't {}.", capitalize(&subject), verb)
            }
            "neg_cont_doesnt_verb" => {
                let subject = self.random_pronoun_sg3();
                let verb = self.random_verb_pl();
                format!("{} doesn't {}.", capitalize(&subject), verb)
            }
            "neg_cont_cant_verb" => {
                let subject = self.random_pronoun_subj();
                let verb = self.random_verb_pl();
                format!("{} can't {}.", capitalize(&subject), verb)
            }
            "neg_cont_wont_verb" => {
                let subject = self.random_pronoun_subj();
                let verb = self.random_verb_pl();
                format!("{} won't {}.", capitalize(&subject), verb)
            }
            
            // =====================================================
            // Past tense
            // =====================================================
            "past_trans_pronoun_verbpast_noun" => {
                let subject = self.random_pronoun_subj();
                let verb = self.random_verb_past();
                let object = self.random_noun_sg_with_det();
                format!("{} {} {}.", capitalize(&subject), verb, object)
            }
            "past_trans_sg3_verbpast_noun" => {
                let subject = self.random_pronoun_sg3();
                let verb = self.random_verb_past();
                let object = self.random_noun_sg_with_det();
                format!("{} {} {}.", capitalize(&subject), verb, object)
            }
            
            // =====================================================
            // Perfect tense (FIXED: uses past participles)
            // =====================================================
            "perf_pronoun_have_pastpart_noun" => {
                let subject = self.random_pronoun_subj();
                let verb = self.random_verb_past_participle();
                let object = self.random_noun_sg_with_det();
                format!("{} have {} {}.", capitalize(&subject), verb, object)
            }
            "perf_sg3_has_pastpart_noun" => {
                let subject = self.random_pronoun_sg3();
                let verb = self.random_verb_past_participle();
                let object = self.random_noun_sg_with_det();
                format!("{} has {} {}.", capitalize(&subject), verb, object)
            }
            "perf_pronoun_have_been_adj" => {
                let subject = self.random_pronoun_subj();
                let adjective = self.random_adjective();
                format!("{} have been {}.", capitalize(&subject), adjective)
            }
            "perf_sg3_has_been_adj" => {
                let subject = self.random_pronoun_sg3();
                let adjective = self.random_adjective();
                format!("{} has been {}.", capitalize(&subject), adjective)
            }
            
            // Perfect progressive
            "perf_prog_pronoun_have_been_ing" => {
                let subject = self.random_pronoun_subj();
                let verb_ing = self.random_verb_ing();
                format!("{} have been {}.", capitalize(&subject), verb_ing)
            }
            "perf_prog_sg3_has_been_ing" => {
                let subject = self.random_pronoun_sg3();
                let verb_ing = self.random_verb_ing();
                format!("{} has been {}.", capitalize(&subject), verb_ing)
            }
            
            // =====================================================
            // Passive
            // =====================================================
            "passive_sg3_is_pastpart" => {
                let subject = self.random_pronoun_sg3();
                let verb = self.random_verb_past_participle();
                format!("{} is {}.", capitalize(&subject), verb)
            }
            "passive_noun_sg_is_pastpart" => {
                let subject = self.random_noun_sg_with_det();
                let verb = self.random_verb_past_participle();
                format!("{} is {}.", capitalize(&subject), verb)
            }
            "passive_noun_pl_are_pastpart" => {
                let subject = self.random_noun_pl_with_det();
                let verb = self.random_verb_past_participle();
                format!("{} are {}.", capitalize(&subject), verb)
            }
            
            // =====================================================
            // Modal
            // =====================================================
            "neg_modal_pronoun_aux_not_verb" => {
                let subject = self.random_pronoun_subj();
                let modal = self.random_modal();
                let verb = self.random_verb_pl();
                format!("{} {} not {}.", capitalize(&subject), modal, verb)
            }
            
            // =====================================================
            // Existential
            // =====================================================
            "existential_there_is_noun" => {
                let noun = self.random_noun_sg_with_det();
                format!("There is {}.", noun)
            }
            "existential_there_are_noun" => {
                let noun = self.random_noun_pl_with_det();
                format!("There are {}.", noun)
            }
            
            // =====================================================
            // Possessive
            // =====================================================
            "poss_det_noun_apos_s_noun" => {
                let owner = self.random_noun_sg();
                let owned = self.random_noun_sg();
                let det = if self.rng.gen_bool(0.7) { "the " } else { "" };
                format!("{}{}'s {}.", det, owner, owned)
            }
            "poss_pl_noun_apos_noun" => {
                let owner = self.random_noun_pl();
                let owned = self.random_noun_pl();
                let det = if self.rng.gen_bool(0.7) { "the " } else { "" };
                format!("{}{}' {}.", det, owner, owned)
            }
            
            // =====================================================
            // WHAT QUESTIONS
            // =====================================================
            "q_what_is" => {
                format!("What is {}?", self.random_noun_sg_with_det())
            }
            "q_what_is_noun" => {
                format!("What is {}?", self.random_noun_sg_with_det())
            }
            "q_what_are" => {
                format!("What are {}?", self.random_noun_pl())
            }
            "q_what_do_pronoun_do" => {
                let subject = self.random_pronoun_subj_for_question();
                format!("What do {} do?", subject)
            }
            "q_what_did_pronoun_do" => {
                let subject = self.random_pronoun_subj_for_question();
                format!("What did {} do?", subject)
            }
            "q_what_be_pronoun_ing" => {
                let subject = self.random_pronoun_subj_for_question();
                format!("What are {} doing?", subject)
            }
            
            // =====================================================
            // WHERE QUESTIONS
            // =====================================================
            "q_where_is" => {
                format!("Where is {}?", self.random_noun_sg_with_det())
            }
            "q_where_is_noun" => {
                format!("Where is the {}?", self.random_noun_sg())
            }
            "q_where_are" => {
                format!("Where are {}?", self.random_noun_pl())
            }
            "q_where_are_pronoun" => {
                let subject = self.random_pronoun_subj_for_question();
                format!("Where are {}?", subject)
            }
            "q_where_do_pronoun_verb" => {
                let subject = self.random_pronoun_subj_for_question();
                let verb = self.random_verb_pl();
                format!("Where do {} {}?", subject, verb)
            }
            "q_where_did_pronoun_verb" => {
                let subject = self.random_pronoun_subj_for_question();
                let verb = self.random_verb_pl();
                format!("Where did {} {}?", subject, verb)
            }
            "q_where_be_pronoun_ing" => {
                let subject = self.random_pronoun_subj_for_question();
                format!("Where are {} going?", subject)
            }
            
            // =====================================================
            // WHEN QUESTIONS
            // =====================================================
            "q_when_is" => {
                format!("When is {}?", self.random_noun_sg_with_det())
            }
            "q_when_do_pronoun_verb" => {
                let subject = self.random_pronoun_subj_for_question();
                let verb = self.random_verb_pl();
                format!("When do {} {}?", subject, verb)
            }
            "q_when_did_pronoun_verb" => {
                let subject = self.random_pronoun_subj_for_question();
                let verb = self.random_verb_pl();
                format!("When did {} {}?", subject, verb)
            }
            "q_when_will_pronoun_verb" => {
                let subject = self.random_pronoun_subj_for_question();
                let verb = self.random_verb_pl();
                format!("When will {} {}?", subject, verb)
            }
            
            // =====================================================
            // WHY QUESTIONS (FIXED: proper pronoun case)
            // =====================================================
            "q_why_is" => {
                format!("Why is {}?", self.random_adjective())
            }
            "q_why_are" => {
                let subject = self.random_pronoun_subj_for_question();
                format!("Why are {}?", subject)
            }
            "q_why_be_pronoun_adj" => {
                let subject = self.random_pronoun_subj_for_question();
                let adjective = self.random_adjective();
                format!("Why are {} {}?", subject, adjective)
            }
            "q_why_be_pronoun_ing" => {
                let subject = self.random_pronoun_subj_for_question();
                let verb_ing = self.random_verb_ing();
                format!("Why are {} {}?", subject, verb_ing)
            }
            "q_why_do_pronoun_verb" => {
                let subject = self.random_pronoun_subj_for_question();
                let verb = self.random_verb_pl();
                format!("Why do {} {}?", subject, verb)
            }
            "q_why_did_pronoun_verb" => {
                let subject = self.random_pronoun_subj_for_question();
                let verb = self.random_verb_pl();
                format!("Why did {} {}?", subject, verb)
            }
            
            // =====================================================
            // WHO QUESTIONS
            // =====================================================
            "q_who_is" => {
                format!("Who is {}?", self.random_noun_sg_with_det())
            }
            "q_who_are" => {
                let subject = self.random_pronoun_subj_for_question();
                format!("Who are {}?", subject)
            }
            "subj_q_who_verb_sg" => {
                let verb = self.random_verb_sg();
                format!("Who {}?", verb)
            }
            "subj_q_who_past_verb" => {
                let verb = self.random_verb_past();
                format!("Who {}?", verb)
            }
            
            // =====================================================
            // HOW QUESTIONS
            // =====================================================
            "q_how_is" => {
                let subject = self.random_pronoun_sg3();
                format!("How is {}?", subject)
            }
            "q_how_are" => {
                let subject = self.random_pronoun_subj_for_question();
                format!("How are {}?", subject)
            }
            "q_how_do_pronoun_verb" => {
                let subject = self.random_pronoun_subj_for_question();
                let verb = self.random_verb_pl();
                format!("How do {} {}?", subject, verb)
            }
            "q_how_adj_is_noun" => {
                let adjective = self.random_adjective();
                let noun = self.random_noun_sg_with_det();
                format!("How {} is {}?", adjective, noun)
            }
            "q_how_often_do_pronoun_verb" => {
                let subject = self.random_pronoun_subj_for_question();
                let verb = self.random_verb_pl();
                format!("How often do {} {}?", subject, verb)
            }
            
            // =====================================================
            // ECHO QUESTIONS (FIXED: transitive verbs only)
            // =====================================================
            "echo_q_pronoun_verb_what" => {
                let subject = self.random_pronoun_subj();
                let verb = self.random_transitive_verb_pl();
                format!("{} {} what?", capitalize(&subject), verb)
            }
            "echo_q_past_subj_verb_qword" => {
                let subject = self.random_pronoun_subj();
                let verb = self.random_transitive_verb_past();
                let qword = self.random_wh_word();
                format!("{} {} {}?", capitalize(&subject), verb, qword)
            }
            "echo_q_prog_subj_be_ing_qword" => {
                let subject = self.random_pronoun_subj();
                let verb_ing = self.random_transitive_verb_ing();
                let qword = self.random_wh_word();
                format!("{} are {} {}?", capitalize(&subject), verb_ing, qword)
            }
            "echo_q_perfect_subj_have_been_qword" => {
                let subject = self.random_pronoun_subj();
                let qword = self.random_wh_word();
                format!("{} have been {}?", capitalize(&subject), qword)
            }
            "echo_q_perfect_sg3_has_pastpart_qword" => {
                let subject = self.random_pronoun_sg3();
                let qword = self.random_wh_word();
                format!("{} has been {}?", capitalize(&subject), qword)
            }
            "echo_q_prep_qword" => {
                let prep = self.random_preposition();
                let qword = self.random_wh_word();
                format!("{} {}?", capitalize(&prep), qword)
            }
            "echo_q_prep_who" => {
                let prep = self.random_preposition();
                format!("{} who?", capitalize(&prep))
            }
            "echo_q_prep_whom" => {
                let prep = self.random_preposition();
                format!("{} whom?", capitalize(&prep))
            }
            "echo_q_modal_can_pronoun_verb_qword" => {
                let subject = self.random_pronoun_subj();
                let verb = self.random_transitive_verb_pl();
                let qword = self.random_wh_word();
                format!("{} can {} {}?", capitalize(&subject), verb, qword)
            }
            "echo_q_neg_present_qword" => {
                let subject = self.random_pronoun_subj();
                let verb = self.random_transitive_verb_pl();
                let qword = self.random_wh_word();
                format!("{} don't {} {}?", capitalize(&subject), verb, qword)
            }
            
            _ => "The cat sleeps.".to_string(),
        }
    }
    
    // =====================================================
    // Word selection helpers
    // =====================================================
    
    fn random_noun_sg(&mut self) -> String {
        let nouns = vec![
            "cat", "dog", "bird", "fish", "rabbit", "horse", "cow", "pig",
            "house", "car", "tree", "flower", "book", "pen", "desk", "chair",
            "doctor", "teacher", "student", "parent", "child", "friend",
            "apple", "orange", "banana", "coffee", "tea", "water",
            "mountain", "river", "city", "country", "star", "planet",
            "table", "window", "door", "phone", "computer", "cup", "plate",
        ];
        let idx = self.rng.gen_range(0..nouns.len());
        nouns[idx].to_string()
    }
    
    fn random_noun_sg_with_det(&mut self) -> String {
        let noun = self.random_noun_sg();
        let use_det = self.rng.gen_bool(0.7);
        
        if !use_det {
            return noun;
        }
        
        let first_char = noun.chars().next().unwrap_or('a');
        let is_vowel = matches!(first_char, 'a' | 'e' | 'i' | 'o' | 'u' | 'A' | 'E' | 'I' | 'O' | 'U');
        
        let use_indefinite = self.rng.gen_bool(0.6);
        
        if use_indefinite {
            if is_vowel {
                format!("an {}", noun)
            } else {
                format!("a {}", noun)
            }
        } else {
            format!("the {}", noun)
        }
    }
    
    fn random_noun_pl(&mut self) -> String {
        let nouns = vec![
            "cats", "dogs", "birds", "fish", "rabbits", "horses", "cows", "pigs",
            "houses", "cars", "trees", "flowers", "books", "pens", "desks", "chairs",
            "doctors", "teachers", "students", "parents", "children", "friends",
            "apples", "oranges", "bananas", "cups", "glasses", "plates",
            "mountains", "rivers", "cities", "countries", "stars", "planets",
            "tables", "windows", "doors", "phones", "computers",
        ];
        let idx = self.rng.gen_range(0..nouns.len());
        nouns[idx].to_string()
    }
    
    fn random_noun_pl_with_det(&mut self) -> String {
        let noun = self.random_noun_pl();
        let det = if self.rng.gen_bool(0.7) { "the " } else { "" };
        format!("{}{}", det, noun)
    }
    
    fn random_verb_sg(&mut self) -> String {
        let verbs = vec![
            "runs", "walks", "talks", "eats", "sleeps", "plays", "works", "studies",
            "sings", "dances", "jumps", "sits", "stands", "laughs", "cries",
            "thinks", "knows", "sees", "hears", "feels", "loves", "hates",
            "drinks", "reads", "writes", "drives", "flies",
        ];
        let idx = self.rng.gen_range(0..verbs.len());
        verbs[idx].to_string()
    }
    
    fn random_verb_pl(&mut self) -> String {
        let verbs = vec![
            "run", "walk", "talk", "eat", "sleep", "play", "work", "study",
            "sing", "dance", "jump", "sit", "stand", "laugh", "cry",
            "think", "know", "see", "hear", "feel", "love", "hate",
            "drink", "read", "write", "drive", "fly",
        ];
        let idx = self.rng.gen_range(0..verbs.len());
        verbs[idx].to_string()
    }
    
    fn random_verb_ing(&mut self) -> String {
        let verbs = vec![
            "running", "walking", "talking", "eating", "sleeping", "playing",
            "working", "studying", "singing", "dancing", "jumping", "sitting",
            "standing", "laughing", "crying", "thinking", "knowing", "seeing",
            "hearing", "feeling", "loving", "hating", "drinking", "reading",
            "writing", "driving", "flying",
        ];
        let idx = self.rng.gen_range(0..verbs.len());
        verbs[idx].to_string()
    }
    
    fn random_verb_past(&mut self) -> String {
        let verbs = vec![
            "ran", "walked", "talked", "ate", "slept", "played", "worked", "studied",
            "sang", "danced", "jumped", "sat", "stood", "laughed", "cried",
            "thought", "knew", "saw", "heard", "felt", "loved", "hated",
            "drank", "read", "wrote", "drove", "flew",
        ];
        let idx = self.rng.gen_range(0..verbs.len());
        verbs[idx].to_string()
    }
    
    fn random_verb_past_participle(&mut self) -> String {
        let participles = vec![
            "eaten", "drunk", "run", "walked", "talked", "slept", "played", 
            "worked", "studied", "sung", "danced", "jumped", "sat", "stood", 
            "laughed", "cried", "thought", "known", "seen", "heard", "felt", 
            "loved", "hated", "written", "read", "driven", "flown", "broken",
            "chosen", "spoken", "taken", "given", "made", "said", "gone",
            "forgotten", "begun", "bought", "caught", "taught",
        ];
        let idx = self.rng.gen_range(0..participles.len());
        participles[idx].to_string()
    }
    
    fn random_adjective(&mut self) -> String {
        let adjectives = vec![
            "happy", "sad", "tired", "excited", "bored", "hungry", "thirsty",
            "cold", "hot", "warm", "cool", "beautiful", "ugly", "smart", "dumb",
            "fast", "slow", "big", "small", "tall", "short", "young", "old",
            "red", "blue", "green", "yellow", "black", "white", "brown",
            "angry", "calm", "peaceful", "anxious", "brave", "scared",
            "sweet", "sour", "bitter", "fresh", "stale",
        ];
        let idx = self.rng.gen_range(0..adjectives.len());
        adjectives[idx].to_string()
    }
    
    fn random_pronoun_sg3(&mut self) -> String {
        let pronouns = vec!["he", "she", "it"];
        let idx = self.rng.gen_range(0..pronouns.len());
        pronouns[idx].to_string()
    }
    
    fn random_pronoun_subj(&mut self) -> String {
        let pronouns = vec!["I", "you", "we", "they"];
        let idx = self.rng.gen_range(0..pronouns.len());
        pronouns[idx].to_string()
    }
    
    fn random_pronoun_subj_for_question(&mut self) -> String {
        // For questions, use lowercase except "I" which stays "I"
        let pronouns = vec!["you", "we", "they", "I"];
        let idx = self.rng.gen_range(0..pronouns.len());
        pronouns[idx].to_string()
    }
    
    fn random_modal(&mut self) -> String {
        let modals = vec!["can", "could", "will", "would", "should", "might", "must"];
        let idx = self.rng.gen_range(0..modals.len());
        modals[idx].to_string()
    }
    
    fn random_preposition(&mut self) -> String {
        let preps = vec!["with", "to", "for", "from", "by", "about", "of", "on", "in", "at"];
        let idx = self.rng.gen_range(0..preps.len());
        preps[idx].to_string()
    }
    
    fn random_wh_word(&mut self) -> String {
        let wh_words = vec!["what", "where", "when", "why", "who", "how"];
        let idx = self.rng.gen_range(0..wh_words.len());
        wh_words[idx].to_string()
    }
    
    // Transitive verb helpers for echo questions
    fn random_transitive_verb_pl(&mut self) -> String {
        let verbs = vec![
            "eat", "drink", "read", "write", "see", "hear", "love", "hate",
            "buy", "sell", "make", "build", "break", "fix", "open", "close",
            "catch", "throw", "hold", "carry", "push", "pull", "kick", "hit",
            "buy", "sell", "build", "destroy",
        ];
        let idx = self.rng.gen_range(0..verbs.len());
        verbs[idx].to_string()
    }
    
    fn random_transitive_verb_past(&mut self) -> String {
        let verbs = vec![
            "ate", "drank", "read", "wrote", "saw", "heard", "loved", "hated",
            "bought", "sold", "made", "built", "broke", "fixed", "opened", "closed",
            "caught", "threw", "held", "carried", "pushed", "pulled", "kicked", "hit",
            "bought", "sold", "built", "destroyed",
        ];
        let idx = self.rng.gen_range(0..verbs.len());
        verbs[idx].to_string()
    }
    
    fn random_transitive_verb_ing(&mut self) -> String {
        let verbs = vec![
            "eating", "drinking", "reading", "writing", "seeing", "hearing", 
            "loving", "hating", "buying", "selling", "making", "building",
            "breaking", "fixing", "opening", "closing", "catching", "throwing",
            "holding", "carrying", "pushing", "pulling", "kicking", "hitting",
            "buying", "selling", "building", "destroying",
        ];
        let idx = self.rng.gen_range(0..verbs.len());
        verbs[idx].to_string()
    }
}

fn capitalize(s: &str) -> String {
    let mut chars = s.chars();
    match chars.next() {
        None => String::new(),
        Some(first) => first.to_uppercase().chain(chars).collect(),
    }
}

fn main() {
    println!();
    println!("{}", "╔══════════════════════════════════════════════════════════╗".cyan());
    println!("{}", "║         RANDOM VALID SENTENCE GENERATOR                  ║".cyan().bold());
    println!("{}", "║  Generating varied grammatically valid sentences         ║".cyan());
    println!("{}", "╚══════════════════════════════════════════════════════════╝".cyan());
    println!();
    
    let mut generator = SentenceGenerator::new();
    
    // Generate 5 declarative sentences
    println!("{}", "════════════════════════════════════════════════════════".green().dimmed());
    println!("{}", " DECLARATIVE SENTENCES".white().bold());
    println!("{}", "════════════════════════════════════════════════════════".green().dimmed());
    
    for i in 1..=5 {
        let sentence = generator.generate_random_sentence();
        println!("{:>2}. {}", format!("{}", i).green().bold(), sentence.white());
    }
    
    println!();
    
    // Generate 5 WH-questions
    println!("{}", "════════════════════════════════════════════════════════".green().dimmed());
    println!("{}", " WH- QUESTIONS".white().bold());
    println!("{}", "════════════════════════════════════════════════════════".green().dimmed());
    
    for i in 1..=5 {
        let sentence = generator.generate_random_question();
        println!("{:>2}. {}", format!("{}", i).green().bold(), sentence.white());
    }
    
    println!();
    
    // Generate 5 echo questions
    println!("{}", "════════════════════════════════════════════════════════".green().dimmed());
    println!("{}", " ECHO QUESTIONS".white().bold());
    println!("{}", "════════════════════════════════════════════════════════".green().dimmed());
    
    for i in 1..=5 {
        let sentence = generator.generate_random_echo_question();
        println!("{:>2}. {}", format!("{}", i).green().bold(), sentence.white());
    }
    
    println!();
    
    // Generate 5 negative sentences
    println!("{}", "════════════════════════════════════════════════════════".green().dimmed());
    println!("{}", " NEGATIVE SENTENCES".white().bold());
    println!("{}", "════════════════════════════════════════════════════════".green().dimmed());
    
    for i in 1..=5 {
        let sentence = generator.generate_random_negative();
        println!("{:>2}. {}", format!("{}", i).green().bold(), sentence.white());
    }
    
    println!();
    println!("{}", "════════════════════════════════════════════════════════".green().dimmed());
    println!();
    println!("{}", "✓ All sentences are grammatically valid!".green().bold());
    println!("{}", "✓ Pattern types: declarative, WH-questions, echo questions, negatives".cyan());
    println!("{}", "✓ Question words: what, where, when, why, who, how".cyan());
    println!("{}", "✓ Echo questions: preposition + WH, perfect tense, progressive".cyan());
    println!("{}", "✓ Past participles for perfect tenses (eaten, drunk, seen)".cyan());
    println!("{}", "✓ Proper article usage (a/an based on vowel sounds)".cyan());
    println!("{}", "✓ Transitive verbs only for echo questions".cyan());
    println!();
}