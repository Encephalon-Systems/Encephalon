// patterns/frequency_temporal.rs - Frequency adverbs and time-adjunct sentences
// "She always arrives early", "I usually walk to work", "We meet here every day"
// All are COMPLETE SENTENCES.

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    let s = PatternPurpose::Sentence;

    // =========================================================
    // SUBJECT + FREQUENCY ADVERB + VERB
    // "She always arrives", "They never listen"
    // =========================================================

    lexicon.add_pattern_with_purpose("freq_sg3_adv_verb", vec![
        r(WordType::PronounSubj), r(WordType::Adverb), r(WordType::VerbSg),
    ], s.clone());

    lexicon.add_pattern_with_purpose("freq_subj_adv_verb", vec![
        r(WordType::PronounSubj), r(WordType::Adverb), r(WordType::VerbPl),
    ], s.clone());

    // "She always arrives early"
    lexicon.add_pattern_with_purpose("freq_sg3_adv_verb_adv", vec![
        r(WordType::PronounSubj), r(WordType::Adverb), r(WordType::VerbSg),
        r(WordType::Adverb),
    ], s.clone());

    lexicon.add_pattern_with_purpose("freq_subj_adv_verb_adv", vec![
        r(WordType::PronounSubj), r(WordType::Adverb), r(WordType::VerbPl),
        r(WordType::Adverb),
    ], s.clone());

    // "I usually drink coffee" (frequency + transitive)
    lexicon.add_pattern_with_purpose("freq_subj_adv_verb_det_noun", vec![
        r(WordType::PronounSubj), r(WordType::Adverb), r(WordType::VerbPl),
        r(WordType::Determiner), r(WordType::NounSg),
    ], s.clone());

    lexicon.add_pattern_with_purpose("freq_sg3_adv_verb_det_noun", vec![
        r(WordType::PronounSubj), r(WordType::Adverb), r(WordType::VerbSg),
        r(WordType::Determiner), r(WordType::NounSg),
    ], s.clone());

    // "I usually walk to work" (frequency adverb + intransitive verb + PP)
    lexicon.add_pattern_with_purpose("freq_subj_adv_verb_prep_noun", vec![
        r(WordType::PronounSubj), r(WordType::Adverb), r(WordType::VerbPl),
        r(WordType::Preposition), r(WordType::NounSg),
    ], s.clone());

    lexicon.add_pattern_with_purpose("freq_sg3_adv_verb_prep_noun", vec![
        r(WordType::PronounSubj), r(WordType::Adverb), r(WordType::VerbSg),
        r(WordType::Preposition), r(WordType::NounSg),
    ], s.clone());

    // =========================================================
    // FULL-NP SUBJECT + FREQUENCY ADVERB + VERB
    // "The dog never barks", "the dogs rarely bark" — same shapes as
    // above but with a det-noun (or bare-plural) subject instead of a
    // pronoun. Number agrees within the pattern (sg+sg / pl+pl), so the
    // agreement walk is satisfied.
    // =========================================================

    lexicon.add_pattern_with_purpose("freq_det_nounsg_adv_verbsg", vec![
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::Adverb),
        r(WordType::VerbSg),
    ], s.clone());

    lexicon.add_pattern_with_purpose("freq_det_nounpl_adv_verbpl", vec![
        r(WordType::Determiner), r(WordType::NounPl), r(WordType::Adverb),
        r(WordType::VerbPl),
    ], s.clone());

    // Bare plural: "dogs never bark"
    lexicon.add_pattern_with_purpose("freq_nounpl_adv_verbpl", vec![
        r(WordType::NounPl), r(WordType::Adverb), r(WordType::VerbPl),
    ], s.clone());

    // Past tense: "the dog never barked", "the dogs never barked"
    lexicon.add_pattern_with_purpose("freq_det_nounsg_adv_verbpast", vec![
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::Adverb),
        r(WordType::VerbPast),
    ], s.clone());

    lexicon.add_pattern_with_purpose("freq_det_nounpl_adv_verbpast", vec![
        r(WordType::Determiner), r(WordType::NounPl), r(WordType::Adverb),
        r(WordType::VerbPast),
    ], s.clone());

    // Adjective in the subject NP: "the old dog never barks"
    lexicon.add_pattern_with_purpose("freq_det_adj_nounsg_adv_verbsg", vec![
        r(WordType::Determiner), r(WordType::Adjective), r(WordType::NounSg),
        r(WordType::Adverb), r(WordType::VerbSg),
    ], s.clone());

    // Trailing manner adverb: "the dog never barks loudly"
    lexicon.add_pattern_with_purpose("freq_det_nounsg_adv_verbsg_adv", vec![
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::Adverb),
        r(WordType::VerbSg), r(WordType::Adverb),
    ], s.clone());

    // Transitive: "the dog never chases the cat", "the dog never chased the cat"
    lexicon.add_pattern_with_purpose("freq_det_nounsg_adv_verbsg_det_nounsg", vec![
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::Adverb),
        r(WordType::VerbSg), r(WordType::Determiner), r(WordType::NounSg),
    ], s.clone());

    lexicon.add_pattern_with_purpose("freq_det_nounsg_adv_verbpast_det_nounsg", vec![
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::Adverb),
        r(WordType::VerbPast), r(WordType::Determiner), r(WordType::NounSg),
    ], s.clone());

    // Plural object: "the man never eats cars"
    lexicon.add_pattern_with_purpose("freq_det_nounsg_adv_verbsg_nounpl", vec![
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::Adverb),
        r(WordType::VerbSg), r(WordType::NounPl),
    ], s.clone());

    // =========================================================
    // FREQUENCY ADVERB WITH "BE"
    // "He is always late", "They are never on time"
    // =========================================================

    lexicon.add_pattern_with_purpose("freq_sg3_be_adv_adj", vec![
        r(WordType::PronounSubj), r(WordType::VerbBe), r(WordType::Adverb),
        r(WordType::Adjective),
    ], s.clone());

    lexicon.add_pattern_with_purpose("freq_subj_be_adv_adj", vec![
        r(WordType::PronounSubj), r(WordType::VerbBe), r(WordType::Adverb),
        r(WordType::Adjective),
    ], s.clone());

    // =========================================================
    // FREQUENCY WITH MODALS/AUX
    // "She will always remember", "I have never seen it"
    // =========================================================

    lexicon.add_pattern_with_purpose("freq_subj_aux_adv_verb", vec![
        r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::Adverb),
        r(WordType::VerbPl),
    ], s.clone());

    lexicon.add_pattern_with_purpose("freq_sg3_aux_adv_verb", vec![
        r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::Adverb),
        r(WordType::VerbPl),
    ], s.clone());

    // "I have never seen it" (perfect + frequency + participle)
    lexicon.add_pattern_with_purpose("freq_subj_aux_adv_verbpast_pron", vec![
        r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::Adverb),
        r(WordType::VerbPast), r(WordType::PronounObj),
    ], s.clone());

    // =========================================================
    // TIME ADJUNCT FINAL: "We met yesterday", "She left this morning"
    // =========================================================

    lexicon.add_pattern_with_purpose("temp_subj_verbpast_adv", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::Adverb),
    ], s.clone());

    // "I work every day" (det + noun time phrase as adjunct)
    lexicon.add_pattern_with_purpose("temp_subj_verb_det_noun_time", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Determiner),
        r(WordType::NounSg),
    ], s.clone());

    // "We arrived last night" (adj + noun time phrase)
    lexicon.add_pattern_with_purpose("temp_subj_verbpast_adj_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::Adjective),
        r(WordType::NounSg),
    ], s.clone());

    // =========================================================
    // TIME ADJUNCT INITIAL: "Yesterday we met", "Every morning she runs"
    // =========================================================

    lexicon.add_pattern_with_purpose("temp_det_noun_subj_verb", vec![
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::PronounSubj),
        r(WordType::VerbPl),
    ], s.clone());

    lexicon.add_pattern_with_purpose("temp_det_noun_sg3_verb", vec![
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::PronounSubj),
        r(WordType::VerbSg),
    ], s.clone());

    // =========================================================
    // PREPOSITIONAL TIME PHRASE: "She works on Mondays", "We meet in the morning"
    // =========================================================

    lexicon.add_pattern_with_purpose("temp_subj_verb_prep_det_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Preposition),
        r(WordType::Determiner), r(WordType::NounSg),
    ], s.clone());

    lexicon.add_pattern_with_purpose("temp_sg3_verb_prep_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbSg), r(WordType::Preposition),
        r(WordType::NounPl),
    ], s.clone());

    // "Every day I read for an hour" — handled by initial det-noun above; add count phrase
    lexicon.add_pattern_with_purpose("temp_subj_verb_prep_det_noun_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Preposition),
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::NounSg),
    ], s);
}
