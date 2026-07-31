// patterns/sentence_extensions.rs - Extended core sentence coverage
// Fills gaps left by transitive.rs, copular.rs, hedging.rs, negation.rs, and questions modules.
// Targets: past-tense objects, plural objects, copular-locative, perfect tenses,
// adverb-initial, modal complements, negative questions, infinitive complements.

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    let s = PatternPurpose::Sentence;
    let q = PatternPurpose::Question;
    let n = PatternPurpose::Negative;

    // =========================================================
    // BLOCK 1: TRANSITIVE PAST + PRONOUN OBJECT
    // =========================================================

    lexicon.add_pattern_with_purpose("trans_past_pronoun_verb_pronoun", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::PronounObj),
    ], s.clone());

    lexicon.add_pattern_with_purpose("trans_past_sg3_verb_pronoun", vec![
        r(WordType::PronounSg3), r(WordType::VerbPast), r(WordType::PronounObj),
    ], s.clone());

    lexicon.add_pattern_with_purpose("trans_past_det_noun_sg_verb_pronoun", vec![
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbPast), r(WordType::PronounObj),
    ], s.clone());

    lexicon.add_pattern_with_purpose("trans_past_det_noun_pl_verb_pronoun", vec![
        r(WordType::Determiner), r(WordType::NounPl), r(WordType::VerbPast), r(WordType::PronounObj),
    ], s.clone());

    // =========================================================
    // BLOCK 2: TRANSITIVE + PLURAL NOUN OBJECT
    // =========================================================

    lexicon.add_pattern_with_purpose("trans_pronoun_verbpl_det_noun_pl", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Determiner), r(WordType::NounPl),
    ], s.clone());

    lexicon.add_pattern_with_purpose("trans_sg3_verbsg_det_noun_pl", vec![
        r(WordType::PronounSg3), r(WordType::VerbSg), r(WordType::Determiner), r(WordType::NounPl),
    ], s.clone());

    lexicon.add_pattern_with_purpose("trans_det_noun_sg_verbsg_det_noun_pl", vec![
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbSg),
        r(WordType::Determiner), r(WordType::NounPl),
    ], s.clone());

    lexicon.add_pattern_with_purpose("trans_pronoun_verbpast_det_noun_pl", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::Determiner), r(WordType::NounPl),
    ], s.clone());

    lexicon.add_pattern_with_purpose("trans_sg3_verbpast_det_noun_pl", vec![
        r(WordType::PronounSg3), r(WordType::VerbPast), r(WordType::Determiner), r(WordType::NounPl),
    ], s.clone());

    lexicon.add_pattern_with_purpose("trans_det_noun_sg_verbpast_det_noun_pl", vec![
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbPast),
        r(WordType::Determiner), r(WordType::NounPl),
    ], s.clone());

    lexicon.add_pattern_with_purpose("trans_det_noun_pl_verbpl_det_noun_pl", vec![
        r(WordType::Determiner), r(WordType::NounPl), r(WordType::VerbPl),
        r(WordType::Determiner), r(WordType::NounPl),
    ], s.clone());

    // =========================================================
    // BLOCK 3: TRANSITIVE + TRAILING ADVERB
    // =========================================================

    lexicon.add_pattern_with_purpose("trans_pronoun_verbpl_pronoun_adv", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::PronounObj), r(WordType::Adverb),
    ], s.clone());

    lexicon.add_pattern_with_purpose("trans_sg3_verbsg_pronoun_adv", vec![
        r(WordType::PronounSg3), r(WordType::VerbSg), r(WordType::PronounObj), r(WordType::Adverb),
    ], s.clone());

    lexicon.add_pattern_with_purpose("trans_past_pronoun_verb_pronoun_adv", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::PronounObj), r(WordType::Adverb),
    ], s.clone());

    lexicon.add_pattern_with_purpose("trans_pronoun_verbpl_det_noun_adv", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl),
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::Adverb),
    ], s.clone());

    lexicon.add_pattern_with_purpose("trans_sg3_verbsg_det_noun_adv", vec![
        r(WordType::PronounSg3), r(WordType::VerbSg),
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::Adverb),
    ], s.clone());

    lexicon.add_pattern_with_purpose("trans_past_pronoun_verb_det_noun_adv", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast),
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::Adverb),
    ], s.clone());

    lexicon.add_pattern_with_purpose("trans_past_sg3_verb_det_noun_adv", vec![
        r(WordType::PronounSg3), r(WordType::VerbPast),
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::Adverb),
    ], s.clone());

    lexicon.add_pattern_with_purpose("trans_det_noun_verbsg_det_noun_adv", vec![
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbSg),
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::Adverb),
    ], s.clone());

    // =========================================================
    // BLOCK 4: COPULAR-LOCATIVE (Subject + be + prep phrase / adverb)
    // =========================================================

    lexicon.add_pattern_with_purpose("cop_pronoun_be_adv", vec![
        r(WordType::PronounSubj), r(WordType::VerbBe), r(WordType::Adverb),
    ], s.clone());

    lexicon.add_pattern_with_purpose("cop_sg3_be_adv", vec![
        r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::Adverb),
    ], s.clone());

    lexicon.add_pattern_with_purpose("cop_det_noun_be_adv", vec![
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbBe), r(WordType::Adverb),
    ], s.clone());

    lexicon.add_pattern_with_purpose("cop_pronoun_be_prep_det_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbBe),
        r(WordType::Preposition), r(WordType::Determiner), r(WordType::NounSg),
    ], s.clone());

    lexicon.add_pattern_with_purpose("cop_sg3_be_prep_det_noun", vec![
        r(WordType::PronounSg3), r(WordType::VerbBe),
        r(WordType::Preposition), r(WordType::Determiner), r(WordType::NounSg),
    ], s.clone());

    lexicon.add_pattern_with_purpose("cop_det_noun_sg_be_prep_det_noun", vec![
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbBe),
        r(WordType::Preposition), r(WordType::Determiner), r(WordType::NounSg),
    ], s.clone());

    lexicon.add_pattern_with_purpose("cop_det_noun_pl_be_prep_det_noun", vec![
        r(WordType::Determiner), r(WordType::NounPl), r(WordType::VerbPl),
        r(WordType::Preposition), r(WordType::Determiner), r(WordType::NounSg),
    ], s.clone());

    lexicon.add_pattern_with_purpose("cop_pronoun_be_prep_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbBe),
        r(WordType::Preposition), r(WordType::NounSg),
    ], s.clone());

    lexicon.add_pattern_with_purpose("cop_sg3_be_prep_noun", vec![
        r(WordType::PronounSg3), r(WordType::VerbBe),
        r(WordType::Preposition), r(WordType::NounSg),
    ], s.clone());

    lexicon.add_pattern_with_purpose("cop_pronoun_be_prep_det_noun_pl", vec![
        r(WordType::PronounSubj), r(WordType::VerbBe),
        r(WordType::Preposition), r(WordType::Determiner), r(WordType::NounPl),
    ], s.clone());

    // =========================================================
    // BLOCK 5: INTRANSITIVE + PREPOSITIONAL PHRASE
    // =========================================================

    lexicon.add_pattern_with_purpose("intrans_pronoun_verbpast_prep_det_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast),
        r(WordType::Preposition), r(WordType::Determiner), r(WordType::NounSg),
    ], s.clone());

    lexicon.add_pattern_with_purpose("intrans_sg3_verbpast_prep_det_noun", vec![
        r(WordType::PronounSg3), r(WordType::VerbPast),
        r(WordType::Preposition), r(WordType::Determiner), r(WordType::NounSg),
    ], s.clone());

    lexicon.add_pattern_with_purpose("intrans_det_noun_sg_verbsg_prep_det_noun", vec![
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbSg),
        r(WordType::Preposition), r(WordType::Determiner), r(WordType::NounSg),
    ], s.clone());

    lexicon.add_pattern_with_purpose("intrans_det_noun_pl_verbpl_prep_det_noun", vec![
        r(WordType::Determiner), r(WordType::NounPl), r(WordType::VerbPl),
        r(WordType::Preposition), r(WordType::Determiner), r(WordType::NounSg),
    ], s.clone());

    lexicon.add_pattern_with_purpose("intrans_pronoun_verbpl_prep_adv", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Preposition), r(WordType::Adverb),
    ], s.clone());

    lexicon.add_pattern_with_purpose("intrans_sg3_verbsg_prep_adv", vec![
        r(WordType::PronounSg3), r(WordType::VerbSg), r(WordType::Preposition), r(WordType::Adverb),
    ], s.clone());

    lexicon.add_pattern_with_purpose("intrans_pronoun_verbpast_prep_det_noun_pl", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast),
        r(WordType::Preposition), r(WordType::Determiner), r(WordType::NounPl),
    ], s.clone());

    lexicon.add_pattern_with_purpose("intrans_pronoun_verbpl_adv_prep_det_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Adverb),
        r(WordType::Preposition), r(WordType::Determiner), r(WordType::NounSg),
    ], s.clone());

    // =========================================================
    // BLOCK 6: PERFECT TENSE (have/has/had + past participle)
    // =========================================================

    // Simple perfect
    lexicon.add_pattern_with_purpose("perfect_pronoun_have_pastpart", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::VerbPast),
    ], s.clone());

    lexicon.add_pattern_with_purpose("perfect_sg3_has_pastpart", vec![
        r(WordType::PronounSg3), r(WordType::VerbSg), r(WordType::VerbPast),
    ], s.clone());

    lexicon.add_pattern_with_purpose("perfect_det_noun_sg_has_pastpart", vec![
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbSg), r(WordType::VerbPast),
    ], s.clone());

    lexicon.add_pattern_with_purpose("perfect_det_noun_pl_have_pastpart", vec![
        r(WordType::Determiner), r(WordType::NounPl), r(WordType::VerbPl), r(WordType::VerbPast),
    ], s.clone());

    // Perfect + noun object
    lexicon.add_pattern_with_purpose("perfect_pronoun_have_pastpart_det_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::VerbPast),
        r(WordType::Determiner), r(WordType::NounSg),
    ], s.clone());

    lexicon.add_pattern_with_purpose("perfect_sg3_has_pastpart_det_noun", vec![
        r(WordType::PronounSg3), r(WordType::VerbSg), r(WordType::VerbPast),
        r(WordType::Determiner), r(WordType::NounSg),
    ], s.clone());

    lexicon.add_pattern_with_purpose("perfect_pronoun_have_pastpart_det_noun_pl", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::VerbPast),
        r(WordType::Determiner), r(WordType::NounPl),
    ], s.clone());

    // Perfect + pronoun object
    lexicon.add_pattern_with_purpose("perfect_pronoun_have_pastpart_pronoun", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::VerbPast), r(WordType::PronounObj),
    ], s.clone());

    lexicon.add_pattern_with_purpose("perfect_sg3_has_pastpart_pronoun", vec![
        r(WordType::PronounSg3), r(WordType::VerbSg), r(WordType::VerbPast), r(WordType::PronounObj),
    ], s.clone());

    // Past perfect (had + past participle)
    lexicon.add_pattern_with_purpose("past_perfect_pronoun_had_pastpart", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::VerbPast),
    ], s.clone());

    lexicon.add_pattern_with_purpose("past_perfect_sg3_had_pastpart", vec![
        r(WordType::PronounSg3), r(WordType::VerbPast), r(WordType::VerbPast),
    ], s.clone());

    lexicon.add_pattern_with_purpose("past_perfect_pronoun_had_pastpart_det_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::VerbPast),
        r(WordType::Determiner), r(WordType::NounSg),
    ], s.clone());

    // Perfect + adverb
    lexicon.add_pattern_with_purpose("perfect_pronoun_have_pastpart_adv", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::VerbPast), r(WordType::Adverb),
    ], s.clone());

    lexicon.add_pattern_with_purpose("perfect_sg3_has_pastpart_adv", vec![
        r(WordType::PronounSg3), r(WordType::VerbSg), r(WordType::VerbPast), r(WordType::Adverb),
    ], s.clone());

    // =========================================================
    // BLOCK 7: MODAL + OBJECT / PREP COMPLEMENT
    // =========================================================

    lexicon.add_pattern_with_purpose("modal_pronoun_aux_verb_det_noun", vec![
        r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::VerbPl),
        r(WordType::Determiner), r(WordType::NounSg),
    ], s.clone());

    lexicon.add_pattern_with_purpose("modal_sg3_aux_verb_det_noun", vec![
        r(WordType::PronounSg3), r(WordType::Auxiliary), r(WordType::VerbPl),
        r(WordType::Determiner), r(WordType::NounSg),
    ], s.clone());

    lexicon.add_pattern_with_purpose("modal_pronoun_aux_verb_pronoun", vec![
        r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::VerbPl), r(WordType::PronounObj),
    ], s.clone());

    lexicon.add_pattern_with_purpose("modal_sg3_aux_verb_pronoun", vec![
        r(WordType::PronounSg3), r(WordType::Auxiliary), r(WordType::VerbPl), r(WordType::PronounObj),
    ], s.clone());

    lexicon.add_pattern_with_purpose("modal_pronoun_aux_verb_det_noun_pl", vec![
        r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::VerbPl),
        r(WordType::Determiner), r(WordType::NounPl),
    ], s.clone());

    lexicon.add_pattern_with_purpose("modal_pronoun_aux_verb_prep_det_noun", vec![
        r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::VerbPl),
        r(WordType::Preposition), r(WordType::Determiner), r(WordType::NounSg),
    ], s.clone());

    lexicon.add_pattern_with_purpose("modal_sg3_aux_verb_prep_det_noun", vec![
        r(WordType::PronounSg3), r(WordType::Auxiliary), r(WordType::VerbPl),
        r(WordType::Preposition), r(WordType::Determiner), r(WordType::NounSg),
    ], s.clone());

    lexicon.add_pattern_with_purpose("modal_det_noun_sg_aux_verb", vec![
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::Auxiliary), r(WordType::VerbPl),
    ], s.clone());

    lexicon.add_pattern_with_purpose("modal_det_noun_pl_aux_verb", vec![
        r(WordType::Determiner), r(WordType::NounPl), r(WordType::Auxiliary), r(WordType::VerbPl),
    ], s.clone());

    lexicon.add_pattern_with_purpose("modal_det_noun_sg_aux_verb_det_noun", vec![
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::Auxiliary), r(WordType::VerbPl),
        r(WordType::Determiner), r(WordType::NounSg),
    ], s.clone());

    // =========================================================
    // BLOCK 8: ADVERB-INITIAL SENTENCES
    // =========================================================

    lexicon.add_pattern_with_purpose("adv_init_pronoun_be_adj", vec![
        r(WordType::Adverb), r(WordType::PronounSubj), r(WordType::VerbBe), r(WordType::Adjective),
    ], s.clone());

    lexicon.add_pattern_with_purpose("adv_init_sg3_be_adj", vec![
        r(WordType::Adverb), r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::Adjective),
    ], s.clone());

    lexicon.add_pattern_with_purpose("adv_init_pronoun_verbpl_det_noun", vec![
        r(WordType::Adverb), r(WordType::PronounSubj), r(WordType::VerbPl),
        r(WordType::Determiner), r(WordType::NounSg),
    ], s.clone());

    lexicon.add_pattern_with_purpose("adv_init_sg3_verbsg_det_noun", vec![
        r(WordType::Adverb), r(WordType::PronounSg3), r(WordType::VerbSg),
        r(WordType::Determiner), r(WordType::NounSg),
    ], s.clone());

    lexicon.add_pattern_with_purpose("adv_init_pronoun_verbpast_det_noun", vec![
        r(WordType::Adverb), r(WordType::PronounSubj), r(WordType::VerbPast),
        r(WordType::Determiner), r(WordType::NounSg),
    ], s.clone());

    lexicon.add_pattern_with_purpose("adv_init_sg3_verbpast_det_noun", vec![
        r(WordType::Adverb), r(WordType::PronounSg3), r(WordType::VerbPast),
        r(WordType::Determiner), r(WordType::NounSg),
    ], s.clone());

    lexicon.add_pattern_with_purpose("adv_init_pronoun_verbpl_adv", vec![
        r(WordType::Adverb), r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Adverb),
    ], s.clone());

    lexicon.add_pattern_with_purpose("adv_init_pronoun_verbpast_adv", vec![
        r(WordType::Adverb), r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::Adverb),
    ], s.clone());

    lexicon.add_pattern_with_purpose("adv_init_det_noun_sg_verbsg_det_noun", vec![
        r(WordType::Adverb), r(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbSg),
        r(WordType::Determiner), r(WordType::NounSg),
    ], s.clone());

    lexicon.add_pattern_with_purpose("adv_init_pronoun_verbpl_pronoun", vec![
        r(WordType::Adverb), r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::PronounObj),
    ], s.clone());

    // =========================================================
    // BLOCK 9: MORE COPULAR PATTERNS
    // =========================================================

    // Subject + be + Det + Noun (predicate nominative)
    lexicon.add_pattern_with_purpose("cop_sg3_be_det_noun", vec![
        r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::Determiner), r(WordType::NounSg),
    ], s.clone());

    lexicon.add_pattern_with_purpose("cop_pronoun_be_det_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Determiner), r(WordType::NounSg),
    ], s.clone());

    lexicon.add_pattern_with_purpose("cop_det_noun_sg_be_det_noun", vec![
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbBe),
        r(WordType::Determiner), r(WordType::NounSg),
    ], s.clone());

    lexicon.add_pattern_with_purpose("cop_det_noun_pl_be_adj", vec![
        r(WordType::Determiner), r(WordType::NounPl), r(WordType::VerbPl), r(WordType::Adjective),
    ], s.clone());

    lexicon.add_pattern_with_purpose("cop_det_noun_pl_be_det_noun_pl", vec![
        r(WordType::Determiner), r(WordType::NounPl), r(WordType::VerbPl),
        r(WordType::Determiner), r(WordType::NounPl),
    ], s.clone());

    // Past copular
    lexicon.add_pattern_with_purpose("cop_pronoun_past_be_adj", vec![
        r(WordType::PronounSubj), r(WordType::VerbBe), r(WordType::Adjective),
    ], s.clone());

    lexicon.add_pattern_with_purpose("cop_sg3_past_be_adj", vec![
        r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::Adjective),
    ], s.clone());

    lexicon.add_pattern_with_purpose("cop_det_noun_sg_past_be_adj", vec![
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbBe), r(WordType::Adjective),
    ], s.clone());

    // Adverb-modified copular ("She is still happy", "He is already here")
    lexicon.add_pattern_with_purpose("cop_pronoun_be_adv_adj", vec![
        r(WordType::PronounSubj), r(WordType::VerbBe), r(WordType::Adverb), r(WordType::Adjective),
    ], s.clone());

    lexicon.add_pattern_with_purpose("cop_sg3_be_adv_adj", vec![
        r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::Adverb), r(WordType::Adjective),
    ], s.clone());

    lexicon.add_pattern_with_purpose("cop_det_noun_sg_be_adv_adj", vec![
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbBe),
        r(WordType::Adverb), r(WordType::Adjective),
    ], s.clone());

    // =========================================================
    // BLOCK 10: MORE WH-QUESTION PATTERNS
    // =========================================================

    // What is/are + noun phrase?
    lexicon.add_pattern_with_purpose("q_what_be_det_noun", vec![
        r(WordType::QuestionWord), r(WordType::VerbBe), r(WordType::Determiner), r(WordType::NounSg),
    ], q.clone());

    lexicon.add_pattern_with_purpose("q_what_be_det_noun_pl", vec![
        r(WordType::QuestionWord), r(WordType::VerbPl), r(WordType::Determiner), r(WordType::NounPl),
    ], q.clone());

    // Where/When/Why + does/did + subj + verb?
    lexicon.add_pattern_with_purpose("q_wh_verbsg_sg3_verbpl", vec![
        r(WordType::QuestionWord), r(WordType::VerbSg), r(WordType::PronounSg3), r(WordType::VerbPl),
    ], q.clone());

    lexicon.add_pattern_with_purpose("q_wh_verbpl_pronoun_verbpl", vec![
        r(WordType::QuestionWord), r(WordType::VerbPl), r(WordType::PronounSubj), r(WordType::VerbPl),
    ], q.clone());

    lexicon.add_pattern_with_purpose("q_wh_verbpast_pronoun_verbpl", vec![
        r(WordType::QuestionWord), r(WordType::VerbPast), r(WordType::PronounSubj), r(WordType::VerbPl),
    ], q.clone());

    lexicon.add_pattern_with_purpose("q_wh_verbpast_sg3_verbpl", vec![
        r(WordType::QuestionWord), r(WordType::VerbPast), r(WordType::PronounSg3), r(WordType::VerbPl),
    ], q.clone());

    // What/Where + are/is + subject + doing?
    lexicon.add_pattern_with_purpose("q_wh_be_pronoun_verbIng", vec![
        r(WordType::QuestionWord), r(WordType::VerbBe), r(WordType::PronounSubj), r(WordType::VerbIng),
    ], q.clone());

    lexicon.add_pattern_with_purpose("q_wh_be_sg3_verbIng", vec![
        r(WordType::QuestionWord), r(WordType::VerbBe), r(WordType::PronounSg3), r(WordType::VerbIng),
    ], q.clone());

    // How long/far/many/much questions
    lexicon.add_pattern_with_purpose("q_how_adj_be_det_noun", vec![
        r(WordType::QuestionWord), r(WordType::Adjective), r(WordType::VerbBe),
        r(WordType::Determiner), r(WordType::NounSg),
    ], q.clone());

    lexicon.add_pattern_with_purpose("q_how_adj_verbpast_pronoun_verbpl", vec![
        r(WordType::QuestionWord), r(WordType::Adjective), r(WordType::VerbPast),
        r(WordType::PronounSubj), r(WordType::VerbPl),
    ], q.clone());

    // What/Who + subject + verb + object?
    lexicon.add_pattern_with_purpose("q_what_verbpast_sg3_verbpl_det_noun", vec![
        r(WordType::QuestionWord), r(WordType::VerbPast), r(WordType::PronounSg3),
        r(WordType::VerbPl), r(WordType::Determiner), r(WordType::NounSg),
    ], q.clone());

    lexicon.add_pattern_with_purpose("q_what_verbpast_pronoun_verbpl_det_noun", vec![
        r(WordType::QuestionWord), r(WordType::VerbPast), r(WordType::PronounSubj),
        r(WordType::VerbPl), r(WordType::Determiner), r(WordType::NounSg),
    ], q.clone());

    // Where + be + subject (simple location questions)
    lexicon.add_pattern_with_purpose("q_where_be_pronoun", vec![
        r(WordType::QuestionWord), r(WordType::VerbBe), r(WordType::PronounSubj),
    ], q.clone());

    lexicon.add_pattern_with_purpose("q_where_be_det_noun", vec![
        r(WordType::QuestionWord), r(WordType::VerbBe), r(WordType::Determiner), r(WordType::NounSg),
    ], q.clone());

    // =========================================================
    // BLOCK 11: MORE NEGATION PATTERNS
    // =========================================================

    // With noun objects
    lexicon.add_pattern_with_purpose("neg_present_pronoun_do_not_verb_noun_pl", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Adverb), r(WordType::VerbPl),
        r(WordType::Determiner), r(WordType::NounPl),
    ], n.clone());

    lexicon.add_pattern_with_purpose("neg_present_sg3_does_not_verb_det_noun", vec![
        r(WordType::PronounSg3), r(WordType::VerbSg), r(WordType::Adverb), r(WordType::VerbPl),
        r(WordType::Determiner), r(WordType::NounSg),
    ], n.clone());

    // With pronoun objects
    lexicon.add_pattern_with_purpose("neg_present_pronoun_do_not_verb_pronoun", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Adverb),
        r(WordType::VerbPl), r(WordType::PronounObj),
    ], n.clone());

    lexicon.add_pattern_with_purpose("neg_present_sg3_does_not_verb_pronoun", vec![
        r(WordType::PronounSg3), r(WordType::VerbSg), r(WordType::Adverb),
        r(WordType::VerbPl), r(WordType::PronounObj),
    ], n.clone());

    // Modal negation
    lexicon.add_pattern_with_purpose("neg_modal_pronoun_aux_not_verb", vec![
        r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::Adverb), r(WordType::VerbPl),
    ], n.clone());

    lexicon.add_pattern_with_purpose("neg_modal_sg3_aux_not_verb", vec![
        r(WordType::PronounSg3), r(WordType::Auxiliary), r(WordType::Adverb), r(WordType::VerbPl),
    ], n.clone());

    lexicon.add_pattern_with_purpose("neg_modal_pronoun_aux_not_verb_pronoun", vec![
        r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::Adverb),
        r(WordType::VerbPl), r(WordType::PronounObj),
    ], n.clone());

    lexicon.add_pattern_with_purpose("neg_modal_pronoun_aux_not_verb_det_noun", vec![
        r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::Adverb),
        r(WordType::VerbPl), r(WordType::Determiner), r(WordType::NounSg),
    ], n.clone());

    // Past negation — extra variants
    lexicon.add_pattern_with_purpose("neg_past_sg3_did_not_verb", vec![
        r(WordType::PronounSg3), r(WordType::VerbPast), r(WordType::Adverb), r(WordType::VerbPl),
    ], n.clone());

    lexicon.add_pattern_with_purpose("neg_past_det_noun_did_not_verb", vec![
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbPast),
        r(WordType::Adverb), r(WordType::VerbPl),
    ], n.clone());

    // Copular negation with noun
    lexicon.add_pattern_with_purpose("neg_copula_sg3_is_not_det_noun", vec![
        r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::Adverb),
        r(WordType::Determiner), r(WordType::NounSg),
    ], n.clone());

    lexicon.add_pattern_with_purpose("neg_copula_pronoun_are_not_det_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Adverb),
        r(WordType::Determiner), r(WordType::NounSg),
    ], n.clone());

    // =========================================================
    // BLOCK 12: NEGATIVE QUESTIONS
    // =========================================================

    lexicon.add_pattern_with_purpose("neg_q_be_not_pronoun_adj", vec![
        r(WordType::VerbBe), r(WordType::Adverb), r(WordType::PronounSubj), r(WordType::Adjective),
    ], q.clone());

    lexicon.add_pattern_with_purpose("neg_q_be_not_sg3_adj", vec![
        r(WordType::VerbBe), r(WordType::Adverb), r(WordType::PronounSg3), r(WordType::Adjective),
    ], q.clone());

    lexicon.add_pattern_with_purpose("neg_q_aux_not_pronoun_verbpl", vec![
        r(WordType::Auxiliary), r(WordType::Adverb), r(WordType::PronounSubj), r(WordType::VerbPl),
    ], q.clone());

    lexicon.add_pattern_with_purpose("neg_q_aux_not_sg3_verbpl", vec![
        r(WordType::Auxiliary), r(WordType::Adverb), r(WordType::PronounSg3), r(WordType::VerbPl),
    ], q.clone());

    lexicon.add_pattern_with_purpose("neg_q_verbpl_not_pronoun_verbpl", vec![
        r(WordType::VerbPl), r(WordType::Adverb), r(WordType::PronounSubj), r(WordType::VerbPl),
    ], q.clone());

    lexicon.add_pattern_with_purpose("neg_q_verbsg_not_sg3_verbpl", vec![
        r(WordType::VerbSg), r(WordType::Adverb), r(WordType::PronounSg3), r(WordType::VerbPl),
    ], q.clone());

    lexicon.add_pattern_with_purpose("neg_q_verbpast_not_pronoun_verbpl", vec![
        r(WordType::VerbPast), r(WordType::Adverb), r(WordType::PronounSubj), r(WordType::VerbPl),
    ], q.clone());

    lexicon.add_pattern_with_purpose("neg_q_verbpast_not_sg3_verbpl", vec![
        r(WordType::VerbPast), r(WordType::Adverb), r(WordType::PronounSg3), r(WordType::VerbPl),
    ], q.clone());

    // Negative copular questions with a NOUN predicate ("Isn't he a doctor?",
    // "Aren't you a teacher?", "Ain't I a woman?" — 'ain't' expands to
    // "is not").
    lexicon.add_pattern_with_purpose("neg_q_be_not_pronoun_det_noun", vec![
        r(WordType::VerbBe), r(WordType::Adverb), r(WordType::PronounSubj),
        r(WordType::Determiner), r(WordType::NounSg),
    ], q.clone());
    lexicon.add_pattern_with_purpose("neg_q_be_not_sg3_det_noun", vec![
        r(WordType::VerbBe), r(WordType::Adverb), r(WordType::PronounSg3),
        r(WordType::Determiner), r(WordType::NounSg),
    ], q.clone());
    lexicon.add_pattern_with_purpose("neg_q_be_not_pronoun_det_adj_noun", vec![
        r(WordType::VerbBe), r(WordType::Adverb), r(WordType::PronounSubj),
        r(WordType::Determiner), r(WordType::Adjective), r(WordType::NounSg),
    ], q.clone());
    lexicon.add_pattern_with_purpose("neg_q_be_not_sg3_det_adj_noun", vec![
        r(WordType::VerbBe), r(WordType::Adverb), r(WordType::PronounSg3),
        r(WordType::Determiner), r(WordType::Adjective), r(WordType::NounSg),
    ], q.clone());

    // =========================================================
    // BLOCK 13: INFINITIVE COMPLEMENT SENTENCES
    // =========================================================

    // Subject + want/need/try + to + verb
    lexicon.add_pattern_with_purpose("inf_pronoun_verbpl_to_verbpl", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Preposition), r(WordType::VerbPl),
    ], s.clone());

    lexicon.add_pattern_with_purpose("inf_sg3_verbsg_to_verbpl", vec![
        r(WordType::PronounSg3), r(WordType::VerbSg), r(WordType::Preposition), r(WordType::VerbPl),
    ], s.clone());

    lexicon.add_pattern_with_purpose("inf_pronoun_verbpast_to_verbpl", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::Preposition), r(WordType::VerbPl),
    ], s.clone());

    lexicon.add_pattern_with_purpose("inf_pronoun_verbpl_to_verbpl_det_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Preposition), r(WordType::VerbPl),
        r(WordType::Determiner), r(WordType::NounSg),
    ], s.clone());

    lexicon.add_pattern_with_purpose("inf_sg3_verbsg_to_verbpl_det_noun", vec![
        r(WordType::PronounSg3), r(WordType::VerbSg), r(WordType::Preposition), r(WordType::VerbPl),
        r(WordType::Determiner), r(WordType::NounSg),
    ], s.clone());

    lexicon.add_pattern_with_purpose("inf_det_noun_sg_verbsg_to_verbpl", vec![
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbSg),
        r(WordType::Preposition), r(WordType::VerbPl),
    ], s.clone());

    lexicon.add_pattern_with_purpose("inf_pronoun_verbpl_to_verbpl_adv", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Preposition),
        r(WordType::VerbPl), r(WordType::Adverb),
    ], s.clone());

    // =========================================================
    // BLOCK 14: PREPOSITIONAL PHRASE OPENER SENTENCES
    // =========================================================

    lexicon.add_pattern_with_purpose("prep_open_prep_det_noun_pronoun_verbpl", vec![
        r(WordType::Preposition), r(WordType::Determiner), r(WordType::NounSg),
        r(WordType::PronounSubj), r(WordType::VerbPl),
    ], s.clone());

    lexicon.add_pattern_with_purpose("prep_open_prep_det_noun_sg3_verbsg", vec![
        r(WordType::Preposition), r(WordType::Determiner), r(WordType::NounSg),
        r(WordType::PronounSg3), r(WordType::VerbSg),
    ], s.clone());

    lexicon.add_pattern_with_purpose("prep_open_prep_det_noun_pronoun_verbpast", vec![
        r(WordType::Preposition), r(WordType::Determiner), r(WordType::NounSg),
        r(WordType::PronounSubj), r(WordType::VerbPast),
    ], s.clone());

    lexicon.add_pattern_with_purpose("prep_open_prep_det_noun_pronoun_be_adj", vec![
        r(WordType::Preposition), r(WordType::Determiner), r(WordType::NounSg),
        r(WordType::PronounSubj), r(WordType::VerbBe), r(WordType::Adjective),
    ], s.clone());

    lexicon.add_pattern_with_purpose("prep_open_prep_det_noun_pronoun_verbpl_det_noun", vec![
        r(WordType::Preposition), r(WordType::Determiner), r(WordType::NounSg),
        r(WordType::PronounSubj), r(WordType::VerbPl),
        r(WordType::Determiner), r(WordType::NounSg),
    ], s.clone());

    // =========================================================
    // BLOCK 15: COORDINATED VPs ("She runs and jumps")
    // =========================================================

    lexicon.add_pattern_with_purpose("coord_vp_pronoun_verbpl_conj_verbpl", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl),
        r(WordType::Conjunction), r(WordType::VerbPl),
    ], s.clone());

    lexicon.add_pattern_with_purpose("coord_vp_sg3_verbsg_conj_verbsg", vec![
        r(WordType::PronounSg3), r(WordType::VerbSg),
        r(WordType::Conjunction), r(WordType::VerbSg),
    ], s.clone());

    lexicon.add_pattern_with_purpose("coord_vp_pronoun_verbpast_conj_verbpast", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast),
        r(WordType::Conjunction), r(WordType::VerbPast),
    ], s.clone());

    lexicon.add_pattern_with_purpose("coord_vp_pronoun_verbpl_det_noun_conj_verbpl_det_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Determiner), r(WordType::NounSg),
        r(WordType::Conjunction), r(WordType::VerbPl), r(WordType::Determiner), r(WordType::NounSg),
    ], s.clone());

    lexicon.add_pattern_with_purpose("coord_vp_sg3_verbsg_det_noun_conj_verbsg_det_noun", vec![
        r(WordType::PronounSg3), r(WordType::VerbSg), r(WordType::Determiner), r(WordType::NounSg),
        r(WordType::Conjunction), r(WordType::VerbSg), r(WordType::Determiner), r(WordType::NounSg),
    ], s.clone());

    // =========================================================
    // BLOCK 16: DOUBLE PREPOSITIONAL (verb + PP + PP)
    // "She walked to the store with her friend"
    // =========================================================

    lexicon.add_pattern_with_purpose("double_prep_pronoun_verbpast_prep_det_noun_prep_det_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast),
        r(WordType::Preposition), r(WordType::Determiner), r(WordType::NounSg),
        r(WordType::Preposition), r(WordType::Determiner), r(WordType::NounSg),
    ], s.clone());

    lexicon.add_pattern_with_purpose("double_prep_sg3_verbsg_prep_det_noun_prep_det_noun", vec![
        r(WordType::PronounSg3), r(WordType::VerbSg),
        r(WordType::Preposition), r(WordType::Determiner), r(WordType::NounSg),
        r(WordType::Preposition), r(WordType::Determiner), r(WordType::NounSg),
    ], s.clone());

    lexicon.add_pattern_with_purpose("double_prep_pronoun_verbpl_prep_det_noun_prep_det_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl),
        r(WordType::Preposition), r(WordType::Determiner), r(WordType::NounSg),
        r(WordType::Preposition), r(WordType::Determiner), r(WordType::NounSg),
    ], s.clone());

    // =========================================================
    // BLOCK 17: SUBJECT COMPLEMENT WITH ADJECTIVE + PREP PHRASE
    // "She is happy about it", "He is good at math"
    // =========================================================

    lexicon.add_pattern_with_purpose("cop_sg3_be_adj_prep_pronoun", vec![
        r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::Adjective),
        r(WordType::Preposition), r(WordType::PronounObj),
    ], s.clone());

    lexicon.add_pattern_with_purpose("cop_pronoun_be_adj_prep_pronoun", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Adjective),
        r(WordType::Preposition), r(WordType::PronounObj),
    ], s.clone());

    lexicon.add_pattern_with_purpose("cop_sg3_be_adj_prep_det_noun", vec![
        r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::Adjective),
        r(WordType::Preposition), r(WordType::Determiner), r(WordType::NounSg),
    ], s.clone());

    lexicon.add_pattern_with_purpose("cop_pronoun_be_adj_prep_det_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Adjective),
        r(WordType::Preposition), r(WordType::Determiner), r(WordType::NounSg),
    ], s.clone());

    lexicon.add_pattern_with_purpose("cop_det_noun_be_adj_prep_det_noun", vec![
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbBe), r(WordType::Adjective),
        r(WordType::Preposition), r(WordType::Determiner), r(WordType::NounSg),
    ], s.clone());

    // =========================================================
    // BLOCK 18: PAST PROGRESSIVE (was/were + VerbIng)
    // =========================================================

    lexicon.add_pattern_with_purpose("past_prog_pronoun_was_ing_det_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbBe), r(WordType::VerbIng),
        r(WordType::Determiner), r(WordType::NounSg),
    ], s.clone());

    lexicon.add_pattern_with_purpose("past_prog_sg3_was_ing_det_noun", vec![
        r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::VerbIng),
        r(WordType::Determiner), r(WordType::NounSg),
    ], s.clone());

    lexicon.add_pattern_with_purpose("past_prog_pronoun_was_ing_prep_det_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbBe), r(WordType::VerbIng),
        r(WordType::Preposition), r(WordType::Determiner), r(WordType::NounSg),
    ], s.clone());

    lexicon.add_pattern_with_purpose("past_prog_sg3_was_ing_adv", vec![
        r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::VerbIng), r(WordType::Adverb),
    ], s.clone());

    lexicon.add_pattern_with_purpose("past_prog_det_noun_pl_were_ing", vec![
        r(WordType::Determiner), r(WordType::NounPl), r(WordType::VerbPl), r(WordType::VerbIng),
    ], s.clone());

    // =========================================================
    // BLOCK 19: WANNA / GONNA / HAFTA TYPE STRUCTURES
    // =========================================================

    lexicon.add_pattern_with_purpose("gonna_pronoun_verbpl_to_verbpl_adj", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Preposition),
        r(WordType::VerbBe), r(WordType::Adjective),
    ], s.clone());

    lexicon.add_pattern_with_purpose("gonna_pronoun_verbpl_to_verbpl_det_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Preposition),
        r(WordType::VerbBe), r(WordType::Determiner), r(WordType::NounSg),
    ], s.clone());

    lexicon.add_pattern_with_purpose("gonna_sg3_verbsg_to_verbpl_det_noun", vec![
        r(WordType::PronounSg3), r(WordType::VerbSg), r(WordType::Preposition),
        r(WordType::VerbPl), r(WordType::Determiner), r(WordType::NounSg),
    ], s.clone());

    // =========================================================
    // BLOCK 20: EXPLETIVE "IT" + COPULAR
    // "It is important to...", "It seems that..."
    // =========================================================

    lexicon.add_pattern_with_purpose("expl_it_be_adj_to_verbpl", vec![
        r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::Adjective),
        r(WordType::Preposition), r(WordType::VerbPl),
    ], s.clone());

    lexicon.add_pattern_with_purpose("expl_it_be_adj_conj_pronoun_verbpl", vec![
        r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::Adjective),
        r(WordType::Conjunction), r(WordType::PronounSubj), r(WordType::VerbPl),
    ], s.clone());

    lexicon.add_pattern_with_purpose("expl_it_past_adj_conj_sg3_verbpast", vec![
        r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::Adjective),
        r(WordType::Conjunction), r(WordType::PronounSg3), r(WordType::VerbPast),
    ], s.clone());

    lexicon.add_pattern_with_purpose("expl_it_verbsg_adj", vec![
        r(WordType::PronounSg3), r(WordType::VerbSg), r(WordType::Adjective),
    ], s.clone());

    lexicon.add_pattern_with_purpose("expl_it_verbsg_conj_pronoun_verbpl", vec![
        r(WordType::PronounSg3), r(WordType::VerbSg), r(WordType::Conjunction),
        r(WordType::PronounSubj), r(WordType::VerbPl),
    ], s.clone());

    // =========================================================
    // BLOCK 21: SUBJECT + VERB + ADJ COMPLEMENT ("She became happy")
    // =========================================================

    lexicon.add_pattern_with_purpose("linking_pronoun_verbpl_adj", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Adjective),
    ], s.clone());

    lexicon.add_pattern_with_purpose("linking_sg3_verbsg_adj", vec![
        r(WordType::PronounSg3), r(WordType::VerbSg), r(WordType::Adjective),
    ], s.clone());

    lexicon.add_pattern_with_purpose("linking_pronoun_verbpast_adj", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::Adjective),
    ], s.clone());

    lexicon.add_pattern_with_purpose("linking_sg3_verbpast_adj", vec![
        r(WordType::PronounSg3), r(WordType::VerbPast), r(WordType::Adjective),
    ], s.clone());

    lexicon.add_pattern_with_purpose("linking_det_noun_verbsg_adj", vec![
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbSg), r(WordType::Adjective),
    ], s.clone());

    lexicon.add_pattern_with_purpose("linking_det_noun_verbpast_adj", vec![
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbPast), r(WordType::Adjective),
    ], s.clone());

    lexicon.add_pattern_with_purpose("linking_pronoun_verbpl_det_noun_as_adj", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Adjective), r(WordType::Adverb),
    ], s.clone());

    // =========================================================
    // BLOCK 22: TIME-EXPRESSION SENTENCES
    // "She left yesterday", "He arrives tomorrow"
    // =========================================================

    lexicon.add_pattern_with_purpose("time_pronoun_verbpast_time_adv", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::Adverb),
    ], s.clone());

    lexicon.add_pattern_with_purpose("time_sg3_verbpast_time_adv", vec![
        r(WordType::PronounSg3), r(WordType::VerbPast), r(WordType::Adverb),
    ], s.clone());

    lexicon.add_pattern_with_purpose("time_det_noun_verbpast_time_adv", vec![
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbPast), r(WordType::Adverb),
    ], s.clone());

    lexicon.add_pattern_with_purpose("time_pronoun_verbpl_time_adv", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Adverb),
    ], s.clone());

    lexicon.add_pattern_with_purpose("time_pronoun_verbpast_det_noun_time_adv", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast),
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::Adverb),
    ], s.clone());

    lexicon.add_pattern_with_purpose("time_pronoun_verbpast_prep_det_noun_time_adv", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast),
        r(WordType::Preposition), r(WordType::Determiner), r(WordType::NounSg),
        r(WordType::Adverb),
    ], s.clone());

    // =========================================================
    // BLOCK 23: PASSIVE + PREP AGENT ("by + noun")
    // =========================================================

    lexicon.add_pattern_with_purpose("passive_agent_pronoun_be_pastpart_by_det_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbBe), r(WordType::VerbPast),
        r(WordType::Preposition), r(WordType::Determiner), r(WordType::NounSg),
    ], s.clone());

    lexicon.add_pattern_with_purpose("passive_agent_sg3_be_pastpart_by_det_noun", vec![
        r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::VerbPast),
        r(WordType::Preposition), r(WordType::Determiner), r(WordType::NounSg),
    ], s.clone());

    lexicon.add_pattern_with_purpose("passive_agent_det_noun_be_pastpart_by_det_noun", vec![
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbBe), r(WordType::VerbPast),
        r(WordType::Preposition), r(WordType::Determiner), r(WordType::NounSg),
    ], s.clone());

    lexicon.add_pattern_with_purpose("passive_agent_det_noun_pl_be_pastpart_by_det_noun", vec![
        r(WordType::Determiner), r(WordType::NounPl), r(WordType::VerbPl), r(WordType::VerbPast),
        r(WordType::Preposition), r(WordType::Determiner), r(WordType::NounSg),
    ], s.clone());

    // =========================================================
    // BLOCK 24: ECHO QUESTIONS (extended)
    // =========================================================

    lexicon.add_pattern_with_purpose("echo_pronoun_verbpl_det_noun_qword", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl),
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::QuestionWord),
    ], PatternPurpose::EchoQuestion);

    lexicon.add_pattern_with_purpose("echo_sg3_verbsg_det_noun_qword", vec![
        r(WordType::PronounSg3), r(WordType::VerbSg),
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::QuestionWord),
    ], PatternPurpose::EchoQuestion);

    lexicon.add_pattern_with_purpose("echo_pronoun_verbpast_det_noun_qword", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast),
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::QuestionWord),
    ], PatternPurpose::EchoQuestion);

    lexicon.add_pattern_with_purpose("echo_pronoun_be_adj_qword", vec![
        r(WordType::PronounSubj), r(WordType::VerbBe), r(WordType::Adjective),
        r(WordType::QuestionWord),
    ], PatternPurpose::EchoQuestion);

    lexicon.add_pattern_with_purpose("echo_sg3_be_adj_qword", vec![
        r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::Adjective),
        r(WordType::QuestionWord),
    ], PatternPurpose::EchoQuestion);

    lexicon.add_pattern_with_purpose("echo_pronoun_be_prep_det_noun_qword", vec![
        r(WordType::PronounSubj), r(WordType::VerbBe),
        r(WordType::Preposition), r(WordType::Determiner), r(WordType::NounSg),
        r(WordType::QuestionWord),
    ], PatternPurpose::EchoQuestion);

    // =========================================================
    // BLOCK 25: MISC SENTENCES FILLING REMAINING GAPS
    // =========================================================

    // Subject + verb + adj + noun (e.g. "She has a good job")
    lexicon.add_pattern_with_purpose("trans_pronoun_verbpl_adj_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl),
        r(WordType::Determiner), r(WordType::Adjective), r(WordType::NounSg),
    ], s.clone());

    lexicon.add_pattern_with_purpose("trans_sg3_verbsg_adj_noun", vec![
        r(WordType::PronounSg3), r(WordType::VerbSg),
        r(WordType::Determiner), r(WordType::Adjective), r(WordType::NounSg),
    ], s.clone());

    lexicon.add_pattern_with_purpose("trans_pronoun_verbpast_adj_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast),
        r(WordType::Determiner), r(WordType::Adjective), r(WordType::NounSg),
    ], s.clone());

    // Subject + feel/look/sound + adj
    lexicon.add_pattern_with_purpose("sense_pronoun_verbpl_adj_adv", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Adjective), r(WordType::Adverb),
    ], s.clone());

    lexicon.add_pattern_with_purpose("sense_sg3_verbsg_adj_adv", vec![
        r(WordType::PronounSg3), r(WordType::VerbSg), r(WordType::Adjective), r(WordType::Adverb),
    ], s.clone());

    // With two adverbs
    lexicon.add_pattern_with_purpose("intrans_pronoun_verbpl_adv_adv", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Adverb), r(WordType::Adverb),
    ], s.clone());

    lexicon.add_pattern_with_purpose("intrans_sg3_verbsg_adv_adv", vec![
        r(WordType::PronounSg3), r(WordType::VerbSg), r(WordType::Adverb), r(WordType::Adverb),
    ], s.clone());

    // Noun phrase subject + be + adj + adv
    lexicon.add_pattern_with_purpose("cop_det_noun_sg_be_adj_adv", vec![
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbBe),
        r(WordType::Adjective), r(WordType::Adverb),
    ], s.clone());

    // Modal perfect ("She must have left")
    lexicon.add_pattern_with_purpose("modal_perfect_sg3_aux_have_pastpart", vec![
        r(WordType::PronounSg3), r(WordType::Auxiliary), r(WordType::VerbPl), r(WordType::VerbPast),
    ], s.clone());

    lexicon.add_pattern_with_purpose("modal_perfect_pronoun_aux_have_pastpart", vec![
        r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::VerbPl), r(WordType::VerbPast),
    ], s.clone());

    lexicon.add_pattern_with_purpose("modal_perfect_pronoun_aux_have_pastpart_det_noun", vec![
        r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::VerbPl), r(WordType::VerbPast),
        r(WordType::Determiner), r(WordType::NounSg),
    ], s.clone());

    // Question + answer short forms ("Yes, he does.", "No, she doesn't.")
    lexicon.add_pattern_with_purpose("short_ans_yes_pronoun_aux", vec![
        r(WordType::Adverb), r(WordType::PronounSg3), r(WordType::VerbSg),
    ], PatternPurpose::ValidFragment);

    lexicon.add_pattern_with_purpose("short_ans_no_pronoun_aux_not", vec![
        r(WordType::Adverb), r(WordType::PronounSg3), r(WordType::VerbSg), r(WordType::Adverb),
    ], PatternPurpose::ValidFragment);

    lexicon.add_pattern_with_purpose("short_ans_yes_pronoun_do", vec![
        r(WordType::Adverb), r(WordType::PronounSubj), r(WordType::VerbPl),
    ], PatternPurpose::ValidFragment);

    // Prepositional question forms
    lexicon.add_pattern_with_purpose("q_prep_qword_verbpast_pronoun_verbpl", vec![
        r(WordType::Preposition), r(WordType::QuestionWord), r(WordType::VerbPast),
        r(WordType::PronounSubj), r(WordType::VerbPl),
    ], q.clone());

    lexicon.add_pattern_with_purpose("q_prep_qword_verbpast_sg3_verbpl", vec![
        r(WordType::Preposition), r(WordType::QuestionWord), r(WordType::VerbPast),
        r(WordType::PronounSg3), r(WordType::VerbPl),
    ], q.clone());

    // =========================================================
    // BLOCK 26: FIXES FOR SPECIFIC TAGGING GAPS
    // =========================================================

    // Perfect with adverb in middle (PronounSubj — "she has already finished")
    lexicon.add_pattern_with_purpose("perfect_pronoun_verbsg_adv_pastpart_det_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbSg), r(WordType::Adverb),
        r(WordType::VerbPast), r(WordType::Determiner), r(WordType::NounSg),
    ], s.clone());

    lexicon.add_pattern_with_purpose("perfect_pronoun_verbsg_adv_pastpart", vec![
        r(WordType::PronounSubj), r(WordType::VerbSg), r(WordType::Adverb), r(WordType::VerbPast),
    ], s.clone());

    lexicon.add_pattern_with_purpose("perfect_pronoun_verbpl_adv_pastpart_det_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Adverb),
        r(WordType::VerbPast), r(WordType::Determiner), r(WordType::NounSg),
    ], s.clone());

    // Modal + transitive + trailing adverb
    lexicon.add_pattern_with_purpose("modal_pronoun_aux_verb_det_noun_adv", vec![
        r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::VerbPl),
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::Adverb),
    ], s.clone());

    lexicon.add_pattern_with_purpose("modal_sg3_aux_verb_det_noun_adv", vec![
        r(WordType::PronounSg3), r(WordType::Auxiliary), r(WordType::VerbPl),
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::Adverb),
    ], s.clone());

    lexicon.add_pattern_with_purpose("modal_pronoun_aux_verb_pronoun_adv", vec![
        r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::VerbPl),
        r(WordType::PronounObj), r(WordType::Adverb),
    ], s.clone());

    // Modal perfect + adverb or adjective ("He must have left early")
    lexicon.add_pattern_with_purpose("modal_perfect_pronoun_aux_have_pastpart_adv", vec![
        r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::VerbPl),
        r(WordType::VerbPast), r(WordType::Adverb),
    ], s.clone());

    lexicon.add_pattern_with_purpose("modal_perfect_sg3_aux_have_pastpart_adv", vec![
        r(WordType::PronounSg3), r(WordType::Auxiliary), r(WordType::VerbPl),
        r(WordType::VerbPast), r(WordType::Adverb),
    ], s.clone());

    lexicon.add_pattern_with_purpose("modal_perfect_pronoun_aux_have_pastpart_adj", vec![
        r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::VerbPl),
        r(WordType::VerbPast), r(WordType::Adjective),
    ], s.clone());

    // Progressive + bare noun + adverb ("They were eating dinner quietly")
    lexicon.add_pattern_with_purpose("prog_pronoun_be_ing_noun_adv", vec![
        r(WordType::PronounSubj), r(WordType::VerbBe), r(WordType::VerbIng),
        r(WordType::NounSg), r(WordType::Adverb),
    ], s.clone());

    lexicon.add_pattern_with_purpose("prog_sg3_be_ing_noun_adv", vec![
        r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::VerbIng),
        r(WordType::NounSg), r(WordType::Adverb),
    ], s.clone());

    lexicon.add_pattern_with_purpose("prog_pronoun_be_ing_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbBe), r(WordType::VerbIng), r(WordType::NounSg),
    ], s.clone());

    // Intransitive + noun + adverb ("She went home soon" — home as bare NounSg)
    lexicon.add_pattern_with_purpose("intrans_pronoun_verbpast_noun_adv", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::NounSg), r(WordType::Adverb),
    ], s.clone());

    lexicon.add_pattern_with_purpose("intrans_sg3_verbpast_noun_adv", vec![
        r(WordType::PronounSg3), r(WordType::VerbPast), r(WordType::NounSg), r(WordType::Adverb),
    ], s.clone());

    lexicon.add_pattern_with_purpose("intrans_pronoun_verbpast_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::NounSg),
    ], s.clone());

    lexicon.add_pattern_with_purpose("intrans_sg3_verbpast_noun", vec![
        r(WordType::PronounSg3), r(WordType::VerbPast), r(WordType::NounSg),
    ], s.clone());

    // Bare intransitive past with a full-NP subject ("the dog barked",
    // "the dogs barked", "dogs barked", "the old dog barked") — until now
    // this shape only existed as a coordination component, never standalone.
    lexicon.add_pattern_with_purpose("intrans_det_noun_sg_verbpast", vec![
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbPast),
    ], s.clone());

    lexicon.add_pattern_with_purpose("intrans_det_noun_pl_verbpast", vec![
        r(WordType::Determiner), r(WordType::NounPl), r(WordType::VerbPast),
    ], s.clone());

    lexicon.add_pattern_with_purpose("intrans_noun_pl_verbpast", vec![
        r(WordType::NounPl), r(WordType::VerbPast),
    ], s.clone());

    lexicon.add_pattern_with_purpose("intrans_det_adj_noun_sg_verbpast", vec![
        r(WordType::Determiner), r(WordType::Adjective), r(WordType::NounSg),
        r(WordType::VerbPast),
    ], s.clone());

    // ...and with a trailing manner adverb ("the dog barked loudly").
    lexicon.add_pattern_with_purpose("intrans_det_noun_sg_verbpast_adv", vec![
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbPast),
        r(WordType::Adverb),
    ], s.clone());

    lexicon.add_pattern_with_purpose("intrans_det_noun_pl_verbpast_adv", vec![
        r(WordType::Determiner), r(WordType::NounPl), r(WordType::VerbPast),
        r(WordType::Adverb),
    ], s.clone());

    // Infinitive complement with VerbBase slot (learn, know, etc. tagged VerbBase)
    // PronounSubj + VerbSg covers "he/she/it wants to learn the truth"
    lexicon.add_pattern_with_purpose("inf_pronoun_verbsg_to_verbbase_det_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbSg), r(WordType::Preposition),
        r(WordType::VerbBase), r(WordType::Determiner), r(WordType::NounSg),
    ], s.clone());

    lexicon.add_pattern_with_purpose("inf_sg3_verbsg_to_verbbase_det_noun", vec![
        r(WordType::PronounSg3), r(WordType::VerbSg), r(WordType::Preposition),
        r(WordType::VerbBase), r(WordType::Determiner), r(WordType::NounSg),
    ], s.clone());

    lexicon.add_pattern_with_purpose("inf_pronoun_verbpl_to_verbbase_det_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Preposition),
        r(WordType::VerbBase), r(WordType::Determiner), r(WordType::NounSg),
    ], s.clone());

    lexicon.add_pattern_with_purpose("inf_pronoun_verbpast_to_verbbase_det_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::Preposition),
        r(WordType::VerbBase), r(WordType::Determiner), r(WordType::NounSg),
    ], s.clone());

    lexicon.add_pattern_with_purpose("inf_pronoun_verbpl_to_verbbase", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Preposition), r(WordType::VerbBase),
    ], s.clone());

    lexicon.add_pattern_with_purpose("inf_sg3_verbsg_to_verbbase", vec![
        r(WordType::PronounSg3), r(WordType::VerbSg), r(WordType::Preposition), r(WordType::VerbBase),
    ], s.clone());

    lexicon.add_pattern_with_purpose("inf_det_noun_sg_verbsg_to_verbbase", vec![
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbSg),
        r(WordType::Preposition), r(WordType::VerbBase),
    ], s.clone());

    // Prep-opener with PronounSubj (not just PronounSg3) + object
    lexicon.add_pattern_with_purpose("prep_open_det_noun_pronoun_verbsg_det_noun", vec![
        r(WordType::Preposition), r(WordType::Determiner), r(WordType::NounSg),
        r(WordType::PronounSubj), r(WordType::VerbSg),
        r(WordType::Determiner), r(WordType::NounSg),
    ], s.clone());

    lexicon.add_pattern_with_purpose("prep_open_det_noun_pronoun_verbpast_det_noun", vec![
        r(WordType::Preposition), r(WordType::Determiner), r(WordType::NounSg),
        r(WordType::PronounSubj), r(WordType::VerbPast),
        r(WordType::Determiner), r(WordType::NounSg),
    ], s.clone());

    lexicon.add_pattern_with_purpose("prep_open_det_noun_pronoun_verbpl_det_noun_pl", vec![
        r(WordType::Preposition), r(WordType::Determiner), r(WordType::NounSg),
        r(WordType::PronounSubj), r(WordType::VerbPl),
        r(WordType::Determiner), r(WordType::NounPl),
    ], s.clone());

    // Transitive past + adverb (catches "together", "apart", etc. as adverbs)
    lexicon.add_pattern_with_purpose("trans_pronoun_verbpast_det_noun_adv2", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast),
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::Adverb),
    ], s.clone());

    lexicon.add_pattern_with_purpose("trans_sg3_verbpast_det_noun_adv", vec![
        r(WordType::PronounSg3), r(WordType::VerbPast),
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::Adverb),
    ], s.clone());

    // Intransitive + adverb + adverb ("She ran very quickly")
    lexicon.add_pattern_with_purpose("intrans_pronoun_verbpast_adv", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::Adverb),
    ], s.clone());

    lexicon.add_pattern_with_purpose("intrans_sg3_verbpast_adv", vec![
        r(WordType::PronounSg3), r(WordType::VerbPast), r(WordType::Adverb),
    ], s.clone());

    lexicon.add_pattern_with_purpose("intrans_det_noun_verbpast_adv", vec![
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbPast), r(WordType::Adverb),
    ], s.clone());
}
