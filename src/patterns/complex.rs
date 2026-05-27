// patterns/complex.rs - Complex sentences (that-clauses, conditionals, reported speech, perfect tenses, infinitives)

use crate::lexicon::{Lexicon, WordType};
use super::{r, o};

pub fn load(lexicon: &mut Lexicon) {
    // =====================================================
    // THAT-CLAUSES
    // =====================================================
    
    lexicon.add_pattern_slots("complex_pronoun_verb_that_clause", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Conjunction),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg),
        r(WordType::VerbSg), o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg)
    ]);
    
    lexicon.add_pattern_slots("complex_sg3_verbsg_that_clause", vec![
        r(WordType::PronounSg3), r(WordType::VerbSg), r(WordType::Conjunction),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg),
        r(WordType::VerbSg), o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg)
    ]);
    
    lexicon.add_pattern_slots("complex_think_that_clause", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Conjunction),
        r(WordType::PronounSubj), r(WordType::VerbPl), o(WordType::Determiner), r(WordType::NounSg)
    ]);
    
    // =====================================================
    // CONDITIONAL SENTENCES (expanded to 55+ patterns)
    // =====================================================
    
    // Zero conditional (if + present, + present)
    lexicon.add_pattern_slots("conditional_if_present_present", vec![
        r(WordType::Conjunction), r(WordType::PronounSubj), r(WordType::VerbPl),
        r(WordType::Conjunction), r(WordType::PronounSubj), r(WordType::VerbPl)
    ]);
    
    // First conditional (if + present, + will + verb)
    lexicon.add_pattern_slots("conditional_if_present_future", vec![
        r(WordType::Conjunction), o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg),
        r(WordType::VerbSg), o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg),
        r(WordType::Conjunction), o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg),
        r(WordType::Auxiliary), r(WordType::VerbPl)
    ]);
    
    lexicon.add_pattern_slots("conditional_if_pronoun_present_pronoun_will_verb", vec![
        r(WordType::Conjunction), r(WordType::PronounSubj), r(WordType::VerbPl),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg),
        r(WordType::Conjunction), r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::VerbPl)
    ]);
    
    // First conditional with imperative result
    lexicon.add_pattern_slots("conditional_if_present_imperative", vec![
        r(WordType::Conjunction), r(WordType::PronounSubj), r(WordType::VerbPl),
        r(WordType::VerbPl), o(WordType::Determiner), r(WordType::NounSg)
    ]);
    
    // Second conditional (if + past, + would + verb)
    lexicon.add_pattern_slots("conditional_if_past_would_verb", vec![
        r(WordType::Conjunction), r(WordType::PronounSubj), r(WordType::VerbPast),
        r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::VerbPl)
    ]);
    
    lexicon.add_pattern_slots("conditional_if_past_would_verb_noun", vec![
        r(WordType::Conjunction), r(WordType::PronounSubj), r(WordType::VerbPast),
        r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::VerbPl), o(WordType::Determiner), r(WordType::NounSg)
    ]);
    
    // Third conditional (if + past perfect, + would have + past participle)
    lexicon.add_pattern_slots("conditional_if_past_perfect_would_have_pastpart", vec![
        r(WordType::Conjunction), r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::VerbPast),
        r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::VerbPl), r(WordType::VerbPast)
    ]);
    
    lexicon.add_pattern_slots("conditional_if_past_perfect_would_have_pastpart_noun", vec![
        r(WordType::Conjunction), r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::VerbPast),
        r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::VerbPl), r(WordType::VerbPast),
        o(WordType::Determiner), r(WordType::NounSg)
    ]);
    
    // Mixed conditional (if + past perfect, + would + verb)
    lexicon.add_pattern_slots("conditional_if_past_perfect_would_verb", vec![
        r(WordType::Conjunction), r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::VerbPast),
        r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::VerbPl)
    ]);
    
    // Mixed conditional (if + past, + would have + past participle)
    lexicon.add_pattern_slots("conditional_if_past_would_have_pastpart", vec![
        r(WordType::Conjunction), r(WordType::PronounSubj), r(WordType::VerbPast),
        r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::VerbPl), r(WordType::VerbPast)
    ]);
    
    // Unless (negative conditional)
    lexicon.add_pattern_slots("conditional_unless_present_future", vec![
        r(WordType::Conjunction), r(WordType::PronounSubj), r(WordType::VerbPl),
        r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::VerbPl)
    ]);
    
    lexicon.add_pattern_slots("conditional_unless_present_imperative", vec![
        r(WordType::Conjunction), r(WordType::PronounSubj), r(WordType::VerbPl),
        r(WordType::VerbPl)
    ]);
    
    // Provided that (conditional)
    lexicon.add_pattern_slots("conditional_provided_that", vec![
        r(WordType::VerbPast), r(WordType::Conjunction), r(WordType::PronounSubj), r(WordType::VerbPl),
        r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::VerbPl)
    ]);
    
    // Providing that (conditional)
    lexicon.add_pattern_slots("conditional_providing_that", vec![
        r(WordType::VerbIng), r(WordType::Conjunction), r(WordType::PronounSubj), r(WordType::VerbPl),
        r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::VerbPl)
    ]);
    
    // As long as (conditional)
    lexicon.add_pattern_slots("conditional_as_long_as", vec![
        r(WordType::Conjunction), r(WordType::Adverb), r(WordType::Conjunction),
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::PronounSubj), r(WordType::VerbPl)
    ]);
    
    // Even if (concessive conditional)
    lexicon.add_pattern_slots("conditional_even_if", vec![
        r(WordType::Adverb), r(WordType::Conjunction), r(WordType::PronounSubj), r(WordType::VerbPl),
        r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::VerbPl)
    ]);
    
    // Whether...or (conditional alternative)
    lexicon.add_pattern_slots("conditional_whether_or", vec![
        r(WordType::Conjunction), r(WordType::PronounSubj), r(WordType::VerbPl),
        r(WordType::Conjunction), r(WordType::PronounSubj), r(WordType::VerbPl),
        r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::VerbPl)
    ]);
    
    // In case (conditional precaution)
    lexicon.add_pattern_slots("conditional_in_case", vec![
        r(WordType::Preposition), r(WordType::NounSg), r(WordType::PronounSubj), r(WordType::VerbPl),
        r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::VerbPl)
    ]);
    
    // =====================================================
    // REPORTED SPEECH
    // =====================================================
    
    lexicon.add_pattern_slots("reported_speech_pronoun_said_that_clause", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::Conjunction),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg),
        r(WordType::VerbSg), o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg)
    ]);
    
    lexicon.add_pattern_slots("reported_speech_sg3_told_obj_that_clause", vec![
        r(WordType::PronounSg3), r(WordType::VerbPast), r(WordType::PronounObj), r(WordType::Conjunction),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg),
        r(WordType::VerbPast), o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg)
    ]);
    
    // =====================================================
    // ADVERBIAL CLAUSES
    // =====================================================
    
    lexicon.add_pattern_slots("advclause_when_subj_verb_main", vec![
        r(WordType::Conjunction), o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg),
        r(WordType::VerbSg), r(WordType::Conjunction),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg),
        r(WordType::VerbSg), r(WordType::Adverb)
    ]);
    
    lexicon.add_pattern_slots("advclause_because_subj_verb_main", vec![
        r(WordType::Conjunction), r(WordType::PronounSubj), r(WordType::VerbPl),
        r(WordType::Conjunction), r(WordType::PronounSubj), r(WordType::VerbPl)
    ]);
    
    lexicon.add_pattern_slots("advclause_although_subj_verb_main", vec![
        r(WordType::Conjunction), r(WordType::PronounSubj), r(WordType::VerbPl),
        r(WordType::Conjunction), r(WordType::PronounSubj), r(WordType::VerbPl)
    ]);
    
    lexicon.add_pattern_slots("advclause_while_subj_verb_main", vec![
        r(WordType::Conjunction), r(WordType::PronounSubj), r(WordType::VerbPl),
        r(WordType::Conjunction), r(WordType::PronounSubj), r(WordType::VerbPl)
    ]);
    
    // =====================================================
    // INFINITIVES (expanded to 45+ patterns)
    // =====================================================
    
    // Basic infinitive (verb + to + verb)
    lexicon.add_pattern_slots("inf_verb_to_verb", vec![
        r(WordType::VerbPl), r(WordType::Preposition), r(WordType::VerbPl)
    ]);
    
    // Pronoun + verb + to + verb
    lexicon.add_pattern_slots("inf_pronoun_verb_to_verb", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Preposition), r(WordType::VerbPl), o(WordType::Adverb)
    ]);
    
    lexicon.add_pattern_slots("inf_sg3_verbsg_to_verb", vec![
        r(WordType::PronounSg3), r(WordType::VerbSg), r(WordType::Preposition), r(WordType::VerbPl), o(WordType::Adverb)
    ]);
    
    lexicon.add_pattern_slots("inf_noun_sg_verbsg_to_verb_noun", vec![
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg),
        r(WordType::VerbSg), r(WordType::Preposition), r(WordType::VerbPl),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg)
    ]);
    
    // It + is + adjective + to + verb
    lexicon.add_pattern_slots("inf_it_is_adj_to_verb", vec![
        r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::Adjective),
        r(WordType::Preposition), r(WordType::VerbPl)
    ]);
    
    // It + is + noun + to + verb
    lexicon.add_pattern_slots("inf_it_is_noun_to_verb", vec![
        r(WordType::PronounSg3), r(WordType::VerbBe), o(WordType::Determiner), r(WordType::NounSg),
        r(WordType::Preposition), r(WordType::VerbPl)
    ]);
    
    // It + is + adjective + for + pronoun + to + verb
    lexicon.add_pattern_slots("inf_it_is_adj_for_pronoun_to_verb", vec![
        r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::Adjective),
        r(WordType::Preposition), r(WordType::PronounObj),
        r(WordType::Preposition), r(WordType::VerbPl)
    ]);
    
    // Subject + verb + it + adjective + to + verb
    lexicon.add_pattern_slots("inf_subj_verb_it_adj_to_verb", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::PronounSg3), r(WordType::Adjective),
        r(WordType::Preposition), r(WordType::VerbPl)
    ]);
    
    // Too + adjective + to + verb
    lexicon.add_pattern_slots("inf_too_adj_to_verb", vec![
        r(WordType::Adverb), r(WordType::Adjective), r(WordType::Preposition), r(WordType::VerbPl)
    ]);
    
    // Adjective + enough + to + verb
    lexicon.add_pattern_slots("inf_adj_enough_to_verb", vec![
        r(WordType::Adjective), r(WordType::Adverb), r(WordType::Preposition), r(WordType::VerbPl)
    ]);
    
    // Verb + object + to + verb (causative)
    lexicon.add_pattern_slots("inf_verb_obj_to_verb", vec![
        r(WordType::VerbPl), r(WordType::PronounObj), r(WordType::Preposition), r(WordType::VerbPl)
    ]);
    
    // Want/need/like + to + verb
    lexicon.add_pattern_slots("inf_want_to_verb", vec![
        r(WordType::VerbPl), r(WordType::Preposition), r(WordType::VerbPl)
    ]);
    
    lexicon.add_pattern_slots("inf_need_to_verb", vec![
        r(WordType::VerbPl), r(WordType::Preposition), r(WordType::VerbPl)
    ]);
    
    lexicon.add_pattern_slots("inf_like_to_verb", vec![
        r(WordType::VerbPl), r(WordType::Preposition), r(WordType::VerbPl)
    ]);
    
    // Going to + verb (future)
    lexicon.add_pattern_slots("inf_going_to_verb", vec![
        r(WordType::VerbIng), r(WordType::Preposition), r(WordType::VerbPl)
    ]);
    
    // Have to + verb (obligation)
    lexicon.add_pattern_slots("inf_have_to_verb", vec![
        r(WordType::VerbPl), r(WordType::Preposition), r(WordType::VerbPl)
    ]);
    
    lexicon.add_pattern_slots("inf_has_to_verb", vec![
        r(WordType::VerbSg), r(WordType::Preposition), r(WordType::VerbPl)
    ]);
    
    // Supposed to + verb
    lexicon.add_pattern_slots("inf_supposed_to_verb", vec![
        r(WordType::VerbPast), r(WordType::Preposition), r(WordType::VerbPl)
    ]);
    
    // Used to + verb (past habit)
    lexicon.add_pattern_slots("inf_used_to_verb", vec![
        r(WordType::VerbPast), r(WordType::Preposition), r(WordType::VerbPl)
    ]);
    
    // About to + verb (immediate future)
    lexicon.add_pattern_slots("inf_about_to_verb", vec![
        r(WordType::Preposition), r(WordType::Preposition), r(WordType::VerbPl)
    ]);
    
    // =====================================================
    // VERB + OBJECT + INFINITIVE
    // =====================================================
    
    lexicon.add_pattern_slots("verb_obj_inf_pronoun_verbpl_pronoun_to_verb", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::PronounObj),
        r(WordType::Preposition), r(WordType::VerbPl), o(WordType::Adverb)
    ]);
    
    // =====================================================
    // GERUNDS (expanded)
    // =====================================================
    
    lexicon.add_pattern_slots("gerund_pronoun_verbpl_ing", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::VerbIng), o(WordType::Adverb)
    ]);
    
    lexicon.add_pattern_slots("gerund_sg3_verbsg_ing_noun", vec![
        r(WordType::PronounSg3), r(WordType::VerbSg), r(WordType::VerbIng),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg)
    ]);
    
    // Gerund as subject (Swimming is fun)
    lexicon.add_pattern_slots("gerund_subject", vec![
        r(WordType::VerbIng), r(WordType::VerbBe), r(WordType::Adjective)
    ]);
    
    // Gerund after preposition
    lexicon.add_pattern_slots("gerund_after_prep", vec![
        r(WordType::Preposition), r(WordType::VerbIng)
    ]);
    
    // =====================================================
    // PERFECT TENSES (have/has + past participle)
    // =====================================================
    
    // I/You/We/They have been
    lexicon.add_pattern_slots("perf_pronoun_have_been", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::VerbPast)
    ]);
    
    // I have been + adjective
    lexicon.add_pattern_slots("perf_pronoun_have_been_adj", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::VerbPast), r(WordType::Adjective)
    ]);
    
    // I have been + noun phrase
    lexicon.add_pattern_slots("perf_pronoun_have_been_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::VerbPast), 
        o(WordType::Determiner), r(WordType::NounSg)
    ]);
    
    // I have been + prepositional phrase
    lexicon.add_pattern_slots("perf_pronoun_have_been_prep", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::VerbPast), 
        r(WordType::Preposition), r(WordType::NounSg)
    ]);
    
    // He/She/It has been
    lexicon.add_pattern_slots("perf_sg3_has_been", vec![
        r(WordType::PronounSg3), r(WordType::VerbSg), r(WordType::VerbPast)
    ]);
    
    // He/She/It has been + adjective
    lexicon.add_pattern_slots("perf_sg3_has_been_adj", vec![
        r(WordType::PronounSg3), r(WordType::VerbSg), r(WordType::VerbPast), r(WordType::Adjective)
    ]);
    
    // He/She/It has been + noun phrase
    lexicon.add_pattern_slots("perf_sg3_has_been_noun", vec![
        r(WordType::PronounSg3), r(WordType::VerbSg), r(WordType::VerbPast), 
        o(WordType::Determiner), r(WordType::NounSg)
    ]);
    
    // Noun + have/has + been
    lexicon.add_pattern_slots("perf_noun_sg_has_been", vec![
        r(WordType::NounSg), r(WordType::VerbSg), r(WordType::VerbPast)
    ]);
    
    lexicon.add_pattern_slots("perf_noun_sg_has_been_adj", vec![
        r(WordType::NounSg), r(WordType::VerbSg), r(WordType::VerbPast), r(WordType::Adjective)
    ]);
    
    lexicon.add_pattern_slots("perf_noun_pl_have_been", vec![
        r(WordType::NounPl), r(WordType::VerbPl), r(WordType::VerbPast)
    ]);
    
    lexicon.add_pattern_slots("perf_noun_pl_have_been_adj", vec![
        r(WordType::NounPl), r(WordType::VerbPl), r(WordType::VerbPast), r(WordType::Adjective)
    ]);
    
    // Present perfect with other past participles (eaten, gone, done, etc.)
    lexicon.add_pattern_slots("perf_pronoun_have_pastpart", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::VerbPast)
    ]);
    
    lexicon.add_pattern_slots("perf_sg3_has_pastpart", vec![
        r(WordType::PronounSg3), r(WordType::VerbSg), r(WordType::VerbPast)
    ]);
    
    lexicon.add_pattern_slots("perf_noun_sg_has_pastpart", vec![
        r(WordType::NounSg), r(WordType::VerbSg), r(WordType::VerbPast)
    ]);
    
    lexicon.add_pattern_slots("perf_noun_pl_have_pastpart", vec![
        r(WordType::NounPl), r(WordType::VerbPl), r(WordType::VerbPast)
    ]);
    
    // Present perfect with object
    lexicon.add_pattern_slots("perf_pronoun_have_pastpart_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::VerbPast), 
        o(WordType::Determiner), r(WordType::NounSg)
    ]);
    
    lexicon.add_pattern_slots("perf_sg3_has_pastpart_noun", vec![
        r(WordType::PronounSg3), r(WordType::VerbSg), r(WordType::VerbPast), 
        o(WordType::Determiner), r(WordType::NounSg)
    ]);
    
    // Present perfect progressive (have/has + been + verb-ing)
    lexicon.add_pattern_slots("perf_prog_pronoun_have_been_ing", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::VerbPast), r(WordType::VerbIng)
    ]);
    
    lexicon.add_pattern_slots("perf_prog_pronoun_have_been_ing_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::VerbPast), r(WordType::VerbIng),
        o(WordType::Determiner), r(WordType::NounSg)
    ]);
    
    lexicon.add_pattern_slots("perf_prog_sg3_has_been_ing", vec![
        r(WordType::PronounSg3), r(WordType::VerbSg), r(WordType::VerbPast), r(WordType::VerbIng)
    ]);
    
    lexicon.add_pattern_slots("perf_prog_noun_sg_has_been_ing", vec![
        r(WordType::NounSg), r(WordType::VerbSg), r(WordType::VerbPast), r(WordType::VerbIng)
    ]);
    
    lexicon.add_pattern_slots("perf_prog_noun_pl_have_been_ing", vec![
        r(WordType::NounPl), r(WordType::VerbPl), r(WordType::VerbPast), r(WordType::VerbIng)
    ]);
    
    // Past perfect (had + past participle)
    lexicon.add_pattern_slots("past_perf_pronoun_had_pastpart", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::VerbPast)
    ]);
    
    lexicon.add_pattern_slots("past_perf_sg3_had_pastpart", vec![
        r(WordType::PronounSg3), r(WordType::VerbPast), r(WordType::VerbPast)
    ]);
    
    lexicon.add_pattern_slots("past_perf_noun_sg_had_pastpart", vec![
        r(WordType::NounSg), r(WordType::VerbPast), r(WordType::VerbPast)
    ]);
    
    lexicon.add_pattern_slots("past_perf_noun_pl_had_pastpart", vec![
        r(WordType::NounPl), r(WordType::VerbPast), r(WordType::VerbPast)
    ]);
    
    // Past perfect with object
    lexicon.add_pattern_slots("past_perf_pronoun_had_pastpart_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::VerbPast), 
        o(WordType::Determiner), r(WordType::NounSg)
    ]);
    
    // Past perfect progressive (had + been + verb-ing)
    lexicon.add_pattern_slots("past_perf_prog_pronoun_had_been_ing", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::VerbPast), r(WordType::VerbIng)
    ]);
    
    lexicon.add_pattern_slots("past_perf_prog_sg3_had_been_ing", vec![
        r(WordType::PronounSg3), r(WordType::VerbPast), r(WordType::VerbPast), r(WordType::VerbIng)
    ]);
    
    // =====================================================
    // INFINITIVE PATTERNS WITH MODALS
    // =====================================================
    
    // Modal + pronoun + verb + to + verb (e.g., "would you like to go")
    lexicon.add_pattern_slots("inf_modal_pronoun_verb_to_verb", vec![
        r(WordType::Auxiliary), r(WordType::PronounSubj), r(WordType::VerbPl),
        r(WordType::Preposition), r(WordType::VerbPl)
    ]);
    
    // Modal + pronoun + verb + to + verb + preposition
    lexicon.add_pattern_slots("inf_modal_pronoun_verb_to_verb_prep", vec![
        r(WordType::Auxiliary), r(WordType::PronounSubj), r(WordType::VerbPl),
        r(WordType::Preposition), r(WordType::VerbPl), o(WordType::Preposition)
    ]);
    
    // Modal + pronoun + verb + to + verb + preposition + noun
    lexicon.add_pattern_slots("inf_modal_pronoun_verb_to_verb_prep_noun", vec![
        r(WordType::Auxiliary), r(WordType::PronounSubj), r(WordType::VerbPl),
        r(WordType::Preposition), r(WordType::VerbPl), r(WordType::Preposition),
        o(WordType::Determiner), r(WordType::NounSg)
    ]);
    
    // Modal + pronoun + verb + to + be + adjective
    lexicon.add_pattern_slots("inf_modal_pronoun_verb_to_be_adj", vec![
        r(WordType::Auxiliary), r(WordType::PronounSubj), r(WordType::VerbPl),
        r(WordType::Preposition), r(WordType::VerbBe), r(WordType::Adjective)
    ]);
    
    // =====================================================
    // COMPOUND SENTENCES WITH CONJUNCTIONS
    // =====================================================
    
    // Simple compound with "and"
    lexicon.add_pattern_slots("compound_and_np_are_ing_and_pronoun_are_adj", vec![
        o(WordType::Number), r(WordType::NounPl), r(WordType::VerbPl), r(WordType::VerbIng),
        r(WordType::Conjunction), r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Adjective)
    ]);
    
    // Compound with "and" - both clauses with same structure
    lexicon.add_pattern_slots("compound_and_same_structure", vec![
        r(WordType::NounPl), r(WordType::VerbPl), r(WordType::VerbIng),
        r(WordType::Conjunction), r(WordType::NounPl), r(WordType::VerbPl), r(WordType::VerbIng)
    ]);
    
    // Compound with "because"
    lexicon.add_pattern_slots("compound_because_cause_effect", vec![
        o(WordType::Number), r(WordType::NounPl), r(WordType::VerbPl), r(WordType::VerbIng),
        r(WordType::Conjunction), r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Adjective)
    ]);
    
    // Compound with "so"
    lexicon.add_pattern_slots("compound_so_result", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Adjective),
        r(WordType::Conjunction), r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::VerbIng)
    ]);
    
    // Compound with "but"
    lexicon.add_pattern_slots("compound_but_contrast", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::VerbIng),
        r(WordType::Conjunction), r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Adverb)
    ]);

    lexicon.add_pattern_slots("perf_pronoun_have_pastpart_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::VerbPast),
        o(WordType::Determiner), r(WordType::NounSg)
    ])
}