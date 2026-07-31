// patterns/questions/special.rs - Special question forms

use crate::lexicon::{Lexicon, WordType};
use super::super::r;

pub fn load(lexicon: &mut Lexicon) {
    // =====================================================
    // HOW COME QUESTIONS (informal alternative to "why")
    // =====================================================
    // (Removed: the q_how_come_* frames were authored as [Determiner, VerbPl, …]
    // on the premise that "how" tags Determiner. It tags QuestionWord, and a
    // genuine Determiner + plural-verb opening is unreachable — the resolver
    // retags a verb-homograph after an article as a noun — so the frames could
    // never fire. Real "How come they eat?" input resolves [QuestionWord,
    // VerbPl, PronounSubj, VerbPl] and validates via the q_*_do_pronoun_verb
    // wh-question frames.)

    // =====================================================
    // WHAT IF QUESTIONS
    // =====================================================
    
    lexicon.add_pattern_slots("q_what_if_pronoun_verb", vec![
        r(WordType::Determiner), r(WordType::Conjunction), r(WordType::PronounSubj), r(WordType::VerbPl)
    ]);
    
    lexicon.add_pattern_slots("q_what_if_noun_sg_verb", vec![
        r(WordType::Determiner), r(WordType::Conjunction), r(WordType::NounSg), r(WordType::VerbSg)
    ]);
    
    lexicon.add_pattern_slots("q_what_if_pronoun_past_verb", vec![
        r(WordType::Determiner), r(WordType::Conjunction), r(WordType::PronounSubj), r(WordType::VerbPast)
    ]);
    
    // =====================================================
    // WHAT ABOUT / HOW ABOUT (suggestions)
    // =====================================================
    
    lexicon.add_pattern_slots("q_what_about_noun", vec![
        r(WordType::Determiner), r(WordType::Preposition), r(WordType::NounSg)
    ]);
    
    lexicon.add_pattern_slots("q_what_about_noun_pl", vec![
        r(WordType::Determiner), r(WordType::Preposition), r(WordType::NounPl)
    ]);
    
    lexicon.add_pattern_slots("q_what_about_pronoun", vec![
        r(WordType::Determiner), r(WordType::Preposition), r(WordType::PronounObj)
    ]);
    
    lexicon.add_pattern_slots("q_what_about_ing", vec![
        r(WordType::Determiner), r(WordType::Preposition), r(WordType::VerbIng)
    ]);
    
    lexicon.add_pattern_slots("q_how_about_noun", vec![
        r(WordType::Determiner), r(WordType::Preposition), r(WordType::NounSg)
    ]);
    
    lexicon.add_pattern_slots("q_how_about_noun_pl", vec![
        r(WordType::Determiner), r(WordType::Preposition), r(WordType::NounPl)
    ]);
    
    lexicon.add_pattern_slots("q_how_about_pronoun", vec![
        r(WordType::Determiner), r(WordType::Preposition), r(WordType::PronounObj)
    ]);
    
    lexicon.add_pattern_slots("q_how_about_ing", vec![
        r(WordType::Determiner), r(WordType::Preposition), r(WordType::VerbIng)
    ]);
    
    // =====================================================
    // ISN'T IT THAT / IS IT THAT (rhetorical/emphatic)
    // =====================================================
    
    lexicon.add_pattern_slots("q_isnt_it_that_clause", vec![
        r(WordType::VerbBe), r(WordType::Adverb), r(WordType::PronounSg3), 
        r(WordType::Conjunction), r(WordType::PronounSubj), r(WordType::VerbPl)
    ]);
    
    lexicon.add_pattern_slots("q_is_it_that_clause", vec![
        r(WordType::VerbBe), r(WordType::PronounSg3), 
        r(WordType::Conjunction), r(WordType::PronounSubj), r(WordType::VerbPl)
    ]);
    
    // =====================================================
    // HOW EVER / WHO EVER (emphatic questions)
    // =====================================================
    
    lexicon.add_pattern_slots("q_who_ever_verb", vec![
        r(WordType::Determiner), r(WordType::Adverb), r(WordType::VerbSg)
    ]);
    
    lexicon.add_pattern_slots("q_who_ever_past_verb", vec![
        r(WordType::Determiner), r(WordType::Adverb), r(WordType::VerbPast)
    ]);
    
    lexicon.add_pattern_slots("q_how_ever_pronoun_verb", vec![
        r(WordType::Determiner), r(WordType::Adverb), r(WordType::PronounSubj), r(WordType::VerbPl)
    ]);
    
    lexicon.add_pattern_slots("q_how_ever_did_pronoun_verb", vec![
        r(WordType::Determiner), r(WordType::Adverb), r(WordType::VerbPast), r(WordType::PronounSubj), r(WordType::VerbPl)
    ]);
    
    lexicon.add_pattern_slots("q_what_ever_pronoun_verb", vec![
        r(WordType::Determiner), r(WordType::Adverb), r(WordType::PronounSubj), r(WordType::VerbPl)
    ]);
    
    lexicon.add_pattern_slots("q_where_ever_pronoun_verb", vec![
        r(WordType::Determiner), r(WordType::Adverb), r(WordType::PronounSubj), r(WordType::VerbPl)
    ]);
    
    // =====================================================
    // HOW MANY TIMES / HOW LONG AGO
    // =====================================================
    
    lexicon.add_pattern_slots("q_how_many_times_pronoun_verb", vec![
        r(WordType::Determiner), r(WordType::Determiner), r(WordType::NounPl), 
        r(WordType::PronounSubj), r(WordType::VerbPl)
    ]);
    
    // "How many times has he walked?" — "how" resolves QuestionWord (the old
    // Determiner-headed sigs never fired on real input); the wh-object-fronting
    // guard in the matcher keeps "times has/have" from failing agreement.
    lexicon.add_pattern_slots("q_how_many_times_has_sg3_pastpart", vec![
        r(WordType::QuestionWord), r(WordType::Determiner), r(WordType::NounPl),
        r(WordType::VerbSg), r(WordType::PronounSg3), r(WordType::VerbPast)
    ]);

    lexicon.add_pattern_slots("q_how_many_times_have_pronoun_pastpart", vec![
        r(WordType::QuestionWord), r(WordType::Determiner), r(WordType::NounPl),
        r(WordType::VerbPl), r(WordType::PronounSubj), r(WordType::VerbPast)
    ]);
    
    lexicon.add_pattern_slots("q_how_long_ago_did_pronoun_verb", vec![
        r(WordType::Determiner), r(WordType::Adverb), r(WordType::Adverb), 
        r(WordType::VerbPast), r(WordType::PronounSubj), r(WordType::VerbPl)
    ]);
    
    lexicon.add_pattern_slots("q_how_long_ago_was", vec![
        r(WordType::Determiner), r(WordType::Adverb), r(WordType::Adverb), r(WordType::VerbBe)
    ]);
    
    // =====================================================
    // COULD IT BE THAT... (speculative)
    // =====================================================
    
    lexicon.add_pattern_slots("q_could_it_be_that_clause", vec![
        r(WordType::Auxiliary), r(WordType::PronounSg3), r(WordType::VerbBe), 
        r(WordType::Conjunction), r(WordType::PronounSubj), r(WordType::VerbPl)
    ]);
    
    lexicon.add_pattern_slots("q_could_it_be_that_noun_verb", vec![
        r(WordType::Auxiliary), r(WordType::PronounSg3), r(WordType::VerbBe), 
        r(WordType::Conjunction), r(WordType::NounSg), r(WordType::VerbSg)
    ]);
    
    // =====================================================
    // PREPOSITION STRANDING IN QUESTIONS
    // =====================================================
    
    lexicon.add_pattern_slots("prep_strand_q_who_did_pronoun_verb_with", vec![
        r(WordType::Determiner), r(WordType::VerbPast), r(WordType::PronounSubj),
        r(WordType::VerbPl), r(WordType::Preposition)
    ]);

    lexicon.add_pattern_slots("prep_strand_q_where_did_pronoun_come_from", vec![
        r(WordType::Determiner), r(WordType::VerbPast), r(WordType::PronounSubj),
        r(WordType::VerbPl), r(WordType::Preposition)
    ]);

    // (Removed: the three [Determiner, VerbPl, …]-headed prep-stranding frames
    // (what_are_looking_for, who_do_work_for, what_are_talking_about) were stale
    // duplicates of the QuestionWord-headed versions in preposition_stranding.rs,
    // which are the shapes real input actually resolves to. A sentence-initial
    // Determiner + plural verb is unreachable — the resolver retags a
    // verb-homograph after an article as a noun — so these could never fire.)

    // Short preposition stranding forms
    lexicon.add_pattern_slots("prep_strand_with_who", vec![r(WordType::Preposition), r(WordType::Determiner)]);
    lexicon.add_pattern_slots("prep_strand_to_whom", vec![r(WordType::Preposition), r(WordType::Determiner)]);
    lexicon.add_pattern_slots("prep_strand_for_what", vec![r(WordType::Preposition), r(WordType::Determiner)]);
    lexicon.add_pattern_slots("prep_strand_in_where", vec![r(WordType::Preposition), r(WordType::Determiner)]);
}