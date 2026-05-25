// patterns/complex.rs - Complex sentences (that-clauses, conditionals, reported speech, perfect tenses)

use crate::lexicon::{Lexicon, WordType};
use super::{r, o};

pub fn load(lexicon: &mut Lexicon) {
    // That-clauses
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
    
    // Conditional sentences (if... then...)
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
    lexicon.add_pattern_slots("conditional_if_present_imperative", vec![
        r(WordType::Conjunction), r(WordType::PronounSubj), r(WordType::VerbPl),
        r(WordType::Conjunction), r(WordType::VerbPl)
    ]);
    
    // Reported speech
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
    
    // Adverbial clauses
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
    
    // Infinitives
    lexicon.add_pattern_slots("inf_pronoun_verbpl_to_verb", vec![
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
    
    // Verb + Object + Infinitive
    lexicon.add_pattern_slots("verb_obj_inf_pronoun_verbpl_pronoun_to_verb", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::PronounObj),
        r(WordType::Preposition), r(WordType::VerbPl), o(WordType::Adverb)
    ]);
    
    // Gerunds
    lexicon.add_pattern_slots("gerund_pronoun_verbpl_ing", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::VerbIng), o(WordType::Adverb)
    ]);
    lexicon.add_pattern_slots("gerund_sg3_verbsg_ing_noun", vec![
        r(WordType::PronounSg3), r(WordType::VerbSg), r(WordType::VerbIng),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg)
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
    
    // You/We/They have been (already covered by perf_pronoun_have_been)
    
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
}