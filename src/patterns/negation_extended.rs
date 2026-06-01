// patterns/negation_extended.rs - Extended negation coverage
//
// Fills the gaps in negation.rs:
//   • Negated copular with noun predicate ("I am not a doctor")
//   • Negated copular with adjective+noun ("She is not a good teacher")
//   • Negated copular with location / prepositional phrase ("He is not here")
//   • Noun-phrase subjects in negation ("The dog is not happy")
//   • Negated perfect tenses ("I have not finished the work")
//   • Negated progressive with object ("She is not reading the book")
//   • Negated modal perfect ("She might not have left")
//   • Negated transitive with adverb ("He does not run fast")

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    let n = PatternPurpose::Negative;

    // =========================================================
    // NEGATED COPULAR + NOUN PREDICATE  ("I am not a doctor")
    // =========================================================

    // Pronoun subjects — present
    lexicon.add_pattern_with_purpose("neg_cop_i_am_not_det_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbBe), r(WordType::Adverb),
        r(WordType::Determiner), r(WordType::NounSg),
    ], n.clone());

    lexicon.add_pattern_with_purpose("neg_cop_sg3_is_not_det_noun", vec![
        r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::Adverb),
        r(WordType::Determiner), r(WordType::NounSg),
    ], n.clone());

    lexicon.add_pattern_with_purpose("neg_cop_pronoun_are_not_det_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Adverb),
        r(WordType::Determiner), r(WordType::NounSg),
    ], n.clone());

    // Plural noun predicate ("They are not doctors")
    lexicon.add_pattern_with_purpose("neg_cop_pronoun_are_not_det_noun_pl", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Adverb),
        r(WordType::Determiner), r(WordType::NounPl),
    ], n.clone());

    lexicon.add_pattern_with_purpose("neg_cop_sg3_is_not_det_noun_pl", vec![
        r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::Adverb),
        r(WordType::Determiner), r(WordType::NounPl),
    ], n.clone());

    // Adjective + noun predicate ("I am not a good doctor", "She is not a real friend")
    lexicon.add_pattern_with_purpose("neg_cop_i_am_not_det_adj_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbBe), r(WordType::Adverb),
        r(WordType::Determiner), r(WordType::Adjective), r(WordType::NounSg),
    ], n.clone());

    lexicon.add_pattern_with_purpose("neg_cop_sg3_is_not_det_adj_noun", vec![
        r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::Adverb),
        r(WordType::Determiner), r(WordType::Adjective), r(WordType::NounSg),
    ], n.clone());

    lexicon.add_pattern_with_purpose("neg_cop_pronoun_are_not_det_adj_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Adverb),
        r(WordType::Determiner), r(WordType::Adjective), r(WordType::NounSg),
    ], n.clone());

    // Bare noun predicate, no article ("She is not family", "He is not royalty")
    lexicon.add_pattern_with_purpose("neg_cop_sg3_is_not_noun", vec![
        r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::Adverb), r(WordType::NounSg),
    ], n.clone());

    lexicon.add_pattern_with_purpose("neg_cop_pronoun_are_not_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Adverb), r(WordType::NounSg),
    ], n.clone());

    // Past tense negated copular with noun ("She was not a teacher")
    lexicon.add_pattern_with_purpose("neg_cop_sg3_was_not_det_noun", vec![
        r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::Adverb),
        r(WordType::Determiner), r(WordType::NounSg),
    ], n.clone());

    lexicon.add_pattern_with_purpose("neg_cop_pronoun_was_not_det_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbBe), r(WordType::Adverb),
        r(WordType::Determiner), r(WordType::NounSg),
    ], n.clone());

    // =========================================================
    // NOUN-PHRASE SUBJECTS IN NEGATION
    // =========================================================

    // Det + NounSg + VerbBe + not + Adj
    lexicon.add_pattern_with_purpose("neg_det_noun_sg_be_not_adj", vec![
        r(WordType::Determiner), r(WordType::NounSg),
        r(WordType::VerbBe), r(WordType::Adverb), r(WordType::Adjective),
    ], n.clone());

    lexicon.add_pattern_with_purpose("neg_det_noun_pl_be_not_adj", vec![
        r(WordType::Determiner), r(WordType::NounPl),
        r(WordType::VerbPl), r(WordType::Adverb), r(WordType::Adjective),
    ], n.clone());

    // Det + NounSg + VerbBe + not + Det + NounSg  ("The man is not a doctor")
    lexicon.add_pattern_with_purpose("neg_det_noun_sg_be_not_det_noun", vec![
        r(WordType::Determiner), r(WordType::NounSg),
        r(WordType::VerbBe), r(WordType::Adverb),
        r(WordType::Determiner), r(WordType::NounSg),
    ], n.clone());

    lexicon.add_pattern_with_purpose("neg_det_noun_sg_be_not_det_adj_noun", vec![
        r(WordType::Determiner), r(WordType::NounSg),
        r(WordType::VerbBe), r(WordType::Adverb),
        r(WordType::Determiner), r(WordType::Adjective), r(WordType::NounSg),
    ], n.clone());

    // Det + NounSg/Pl + VerbSg/Pl + not + VerbPl  ("The cat does not run")
    lexicon.add_pattern_with_purpose("neg_det_noun_sg_does_not_verb", vec![
        r(WordType::Determiner), r(WordType::NounSg),
        r(WordType::VerbSg), r(WordType::Adverb), r(WordType::VerbPl),
    ], n.clone());

    lexicon.add_pattern_with_purpose("neg_det_noun_pl_do_not_verb", vec![
        r(WordType::Determiner), r(WordType::NounPl),
        r(WordType::VerbPl), r(WordType::Adverb), r(WordType::VerbPl),
    ], n.clone());

    // With noun object  ("The cat does not see the mouse")
    lexicon.add_pattern_with_purpose("neg_det_noun_sg_does_not_verb_det_noun", vec![
        r(WordType::Determiner), r(WordType::NounSg),
        r(WordType::VerbSg), r(WordType::Adverb), r(WordType::VerbPl),
        r(WordType::Determiner), r(WordType::NounSg),
    ], n.clone());

    lexicon.add_pattern_with_purpose("neg_det_noun_pl_do_not_verb_det_noun", vec![
        r(WordType::Determiner), r(WordType::NounPl),
        r(WordType::VerbPl), r(WordType::Adverb), r(WordType::VerbPl),
        r(WordType::Determiner), r(WordType::NounSg),
    ], n.clone());

    // Past  ("The dog did not bark")
    lexicon.add_pattern_with_purpose("neg_det_noun_sg_did_not_verb", vec![
        r(WordType::Determiner), r(WordType::NounSg),
        r(WordType::VerbPast), r(WordType::Adverb), r(WordType::VerbPl),
    ], n.clone());

    // Bare plural predicate ("They are not students", "We are not experts")
    lexicon.add_pattern_with_purpose("neg_cop_pronoun_be_not_noun_pl", vec![
        r(WordType::PronounSubj), r(WordType::VerbBe), r(WordType::Adverb), r(WordType::NounPl),
    ], n.clone());

    lexicon.add_pattern_with_purpose("neg_cop_sg3_be_not_noun_pl", vec![
        r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::Adverb), r(WordType::NounPl),
    ], n.clone());

    // =========================================================
    // NEGATED COPULAR + LOCATION / PREPOSITIONAL PHRASE
    // ("She is not here", "He is not in the house")
    // =========================================================

    // With adverb ("not here", "not there", "not anywhere")
    lexicon.add_pattern_with_purpose("neg_cop_sg3_is_not_adv", vec![
        r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::Adverb), r(WordType::Adverb),
    ], n.clone());

    lexicon.add_pattern_with_purpose("neg_cop_pronoun_are_not_adv", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Adverb), r(WordType::Adverb),
    ], n.clone());

    lexicon.add_pattern_with_purpose("neg_cop_i_am_not_adv", vec![
        r(WordType::PronounSubj), r(WordType::VerbBe), r(WordType::Adverb), r(WordType::Adverb),
    ], n.clone());

    // With preposition phrase
    lexicon.add_pattern_with_purpose("neg_cop_sg3_is_not_prep_det_noun", vec![
        r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::Adverb),
        r(WordType::Preposition), r(WordType::Determiner), r(WordType::NounSg),
    ], n.clone());

    lexicon.add_pattern_with_purpose("neg_cop_pronoun_are_not_prep_det_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Adverb),
        r(WordType::Preposition), r(WordType::Determiner), r(WordType::NounSg),
    ], n.clone());

    lexicon.add_pattern_with_purpose("neg_cop_i_am_not_prep_det_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbBe), r(WordType::Adverb),
        r(WordType::Preposition), r(WordType::Determiner), r(WordType::NounSg),
    ], n.clone());

    lexicon.add_pattern_with_purpose("neg_det_noun_sg_be_not_prep_det_noun", vec![
        r(WordType::Determiner), r(WordType::NounSg),
        r(WordType::VerbBe), r(WordType::Adverb),
        r(WordType::Preposition), r(WordType::Determiner), r(WordType::NounSg),
    ], n.clone());

    // =========================================================
    // NEGATED PERFECT TENSES
    // ("I have not finished", "She has not seen the movie")
    // =========================================================

    // Simple  ("I have not left")
    lexicon.add_pattern_with_purpose("neg_perfect_pronoun_have_not_pastpart", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Adverb), r(WordType::VerbPast),
    ], n.clone());

    lexicon.add_pattern_with_purpose("neg_perfect_sg3_has_not_pastpart", vec![
        r(WordType::PronounSg3), r(WordType::VerbSg), r(WordType::Adverb), r(WordType::VerbPast),
    ], n.clone());

    // With noun object
    lexicon.add_pattern_with_purpose("neg_perfect_pronoun_have_not_pastpart_det_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Adverb),
        r(WordType::VerbPast), r(WordType::Determiner), r(WordType::NounSg),
    ], n.clone());

    lexicon.add_pattern_with_purpose("neg_perfect_sg3_has_not_pastpart_det_noun", vec![
        r(WordType::PronounSg3), r(WordType::VerbSg), r(WordType::Adverb),
        r(WordType::VerbPast), r(WordType::Determiner), r(WordType::NounSg),
    ], n.clone());

    lexicon.add_pattern_with_purpose("neg_perfect_pronoun_have_not_pastpart_det_noun_pl", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Adverb),
        r(WordType::VerbPast), r(WordType::Determiner), r(WordType::NounPl),
    ], n.clone());

    // With pronoun object
    lexicon.add_pattern_with_purpose("neg_perfect_pronoun_have_not_pastpart_pronoun", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Adverb),
        r(WordType::VerbPast), r(WordType::PronounObj),
    ], n.clone());

    lexicon.add_pattern_with_purpose("neg_perfect_sg3_has_not_pastpart_pronoun", vec![
        r(WordType::PronounSg3), r(WordType::VerbSg), r(WordType::Adverb),
        r(WordType::VerbPast), r(WordType::PronounObj),
    ], n.clone());

    // Det + noun subject  ("The team has not won")
    lexicon.add_pattern_with_purpose("neg_perfect_det_noun_has_not_pastpart", vec![
        r(WordType::Determiner), r(WordType::NounSg),
        r(WordType::VerbSg), r(WordType::Adverb), r(WordType::VerbPast),
    ], n.clone());

    // Past perfect  ("He had not finished")
    lexicon.add_pattern_with_purpose("neg_past_perfect_pronoun_had_not_pastpart", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::Adverb), r(WordType::VerbPast),
    ], n.clone());

    lexicon.add_pattern_with_purpose("neg_past_perfect_sg3_had_not_pastpart", vec![
        r(WordType::PronounSg3), r(WordType::VerbPast), r(WordType::Adverb), r(WordType::VerbPast),
    ], n.clone());

    // Past perfect + trailing adverb ("He had not left yet", "I had not been there before")
    lexicon.add_pattern_with_purpose("neg_past_perfect_pronoun_had_not_pastpart_adv", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::Adverb),
        r(WordType::VerbPast), r(WordType::Adverb),
    ], n.clone());

    lexicon.add_pattern_with_purpose("neg_past_perfect_sg3_had_not_pastpart_adv", vec![
        r(WordType::PronounSg3), r(WordType::VerbPast), r(WordType::Adverb),
        r(WordType::VerbPast), r(WordType::Adverb),
    ], n.clone());

    // =========================================================
    // NEGATED PROGRESSIVE WITH OBJECT
    // ("She is not reading the book", "I am not watching TV")
    // =========================================================

    lexicon.add_pattern_with_purpose("neg_prog_i_am_not_ing_det_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbBe), r(WordType::Adverb),
        r(WordType::VerbIng), r(WordType::Determiner), r(WordType::NounSg),
    ], n.clone());

    lexicon.add_pattern_with_purpose("neg_prog_sg3_is_not_ing_det_noun", vec![
        r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::Adverb),
        r(WordType::VerbIng), r(WordType::Determiner), r(WordType::NounSg),
    ], n.clone());

    lexicon.add_pattern_with_purpose("neg_prog_pronoun_are_not_ing_det_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Adverb),
        r(WordType::VerbIng), r(WordType::Determiner), r(WordType::NounSg),
    ], n.clone());

    // Bare noun object  ("She is not eating dinner", "They are not playing football")
    lexicon.add_pattern_with_purpose("neg_prog_sg3_is_not_ing_noun", vec![
        r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::Adverb),
        r(WordType::VerbIng), r(WordType::NounSg),
    ], n.clone());

    lexicon.add_pattern_with_purpose("neg_prog_pronoun_be_not_ing_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbBe), r(WordType::Adverb),
        r(WordType::VerbIng), r(WordType::NounSg),
    ], n.clone());

    // Pronoun object  ("I am not watching it")
    lexicon.add_pattern_with_purpose("neg_prog_i_am_not_ing_pronoun", vec![
        r(WordType::PronounSubj), r(WordType::VerbBe), r(WordType::Adverb),
        r(WordType::VerbIng), r(WordType::PronounObj),
    ], n.clone());

    lexicon.add_pattern_with_purpose("neg_prog_sg3_is_not_ing_pronoun", vec![
        r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::Adverb),
        r(WordType::VerbIng), r(WordType::PronounObj),
    ], n.clone());

    // Det + noun subject  ("The dog is not sleeping")
    lexicon.add_pattern_with_purpose("neg_prog_det_noun_sg_is_not_ing", vec![
        r(WordType::Determiner), r(WordType::NounSg),
        r(WordType::VerbBe), r(WordType::Adverb), r(WordType::VerbIng),
    ], n.clone());

    lexicon.add_pattern_with_purpose("neg_prog_det_noun_pl_are_not_ing", vec![
        r(WordType::Determiner), r(WordType::NounPl),
        r(WordType::VerbPl), r(WordType::Adverb), r(WordType::VerbIng),
    ], n.clone());

    // =========================================================
    // NEGATED MODAL PERFECT
    // ("She might not have left", "He could not have done it")
    // =========================================================

    lexicon.add_pattern_with_purpose("neg_modal_perfect_sg3_aux_not_have_pastpart", vec![
        r(WordType::PronounSg3), r(WordType::Auxiliary), r(WordType::Adverb),
        r(WordType::VerbPl), r(WordType::VerbPast),
    ], n.clone());

    lexicon.add_pattern_with_purpose("neg_modal_perfect_pronoun_aux_not_have_pastpart", vec![
        r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::Adverb),
        r(WordType::VerbPl), r(WordType::VerbPast),
    ], n.clone());

    lexicon.add_pattern_with_purpose("neg_modal_perfect_pronoun_aux_not_have_pastpart_det_noun", vec![
        r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::Adverb),
        r(WordType::VerbPl), r(WordType::VerbPast),
        r(WordType::Determiner), r(WordType::NounSg),
    ], n.clone());

    // =========================================================
    // NEGATED TRANSITIVE WITH TRAILING ADVERB
    // ("He does not run fast", "She did not leave quietly")
    // =========================================================

    lexicon.add_pattern_with_purpose("neg_trans_pronoun_do_not_verb_adv", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Adverb),
        r(WordType::VerbPl), r(WordType::Adverb),
    ], n.clone());

    lexicon.add_pattern_with_purpose("neg_trans_sg3_does_not_verb_adv", vec![
        r(WordType::PronounSg3), r(WordType::VerbSg), r(WordType::Adverb),
        r(WordType::VerbPl), r(WordType::Adverb),
    ], n.clone());

    // PronounSubj covers "he/she/it does not run fast" (they tag as PronounSubj)
    lexicon.add_pattern_with_purpose("neg_trans_pronoun_does_not_verb_adv", vec![
        r(WordType::PronounSubj), r(WordType::VerbSg), r(WordType::Adverb),
        r(WordType::VerbPl), r(WordType::Adverb),
    ], n.clone());

    lexicon.add_pattern_with_purpose("neg_trans_pronoun_does_not_verb_adj", vec![
        r(WordType::PronounSubj), r(WordType::VerbSg), r(WordType::Adverb),
        r(WordType::VerbPl), r(WordType::Adjective),
    ], n.clone());

    lexicon.add_pattern_with_purpose("neg_trans_pronoun_did_not_verb_adv", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::Adverb),
        r(WordType::VerbPl), r(WordType::Adverb),
    ], n.clone());

    lexicon.add_pattern_with_purpose("neg_trans_pronoun_do_not_verb_det_noun_adv", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Adverb),
        r(WordType::VerbPl), r(WordType::Determiner), r(WordType::NounSg),
        r(WordType::Adverb),
    ], n.clone());

    // =========================================================
    // NEGATED COPULAR + ADVERB MODIFIER
    // ("She is not always happy", "He is not usually here")
    // =========================================================

    lexicon.add_pattern_with_purpose("neg_cop_sg3_is_not_adv_adj", vec![
        r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::Adverb),
        r(WordType::Adverb), r(WordType::Adjective),
    ], n.clone());

    lexicon.add_pattern_with_purpose("neg_cop_pronoun_are_not_adv_adj", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Adverb),
        r(WordType::Adverb), r(WordType::Adjective),
    ], n.clone());

    // =========================================================
    // NEGATED INFINITIVE COMPLEMENT
    // ("She does not want to go", "He did not try to leave")
    // =========================================================

    lexicon.add_pattern_with_purpose("neg_inf_pronoun_do_not_verb_to_verb", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Adverb),
        r(WordType::VerbPl), r(WordType::Preposition), r(WordType::VerbPl),
    ], n.clone());

    lexicon.add_pattern_with_purpose("neg_inf_sg3_does_not_verb_to_verb", vec![
        r(WordType::PronounSg3), r(WordType::VerbSg), r(WordType::Adverb),
        r(WordType::VerbPl), r(WordType::Preposition), r(WordType::VerbPl),
    ], n.clone());

    // PronounSubj covers "she/he/it does not want to go" (they tag as PronounSubj)
    lexicon.add_pattern_with_purpose("neg_inf_pronoun_does_not_verb_to_verb", vec![
        r(WordType::PronounSubj), r(WordType::VerbSg), r(WordType::Adverb),
        r(WordType::VerbPl), r(WordType::Preposition), r(WordType::VerbPl),
    ], n.clone());

    lexicon.add_pattern_with_purpose("neg_inf_pronoun_did_not_verb_to_verb", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::Adverb),
        r(WordType::VerbPl), r(WordType::Preposition), r(WordType::VerbPl),
    ], n.clone());

    // =========================================================
    // NEGATED PREPOSITIONAL VERB
    // ("She does not live in the city", "He did not go to the store")
    // =========================================================

    lexicon.add_pattern_with_purpose("neg_prep_pronoun_do_not_verb_prep_det_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Adverb),
        r(WordType::VerbPl), r(WordType::Preposition), r(WordType::Determiner), r(WordType::NounSg),
    ], n.clone());

    lexicon.add_pattern_with_purpose("neg_prep_sg3_does_not_verb_prep_det_noun", vec![
        r(WordType::PronounSg3), r(WordType::VerbSg), r(WordType::Adverb),
        r(WordType::VerbPl), r(WordType::Preposition), r(WordType::Determiner), r(WordType::NounSg),
    ], n.clone());

    lexicon.add_pattern_with_purpose("neg_prep_pronoun_did_not_verb_prep_det_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::Adverb),
        r(WordType::VerbPl), r(WordType::Preposition), r(WordType::Determiner), r(WordType::NounSg),
    ], n.clone());

    lexicon.add_pattern_with_purpose("neg_prep_sg3_did_not_verb_prep_det_noun", vec![
        r(WordType::PronounSg3), r(WordType::VerbPast), r(WordType::Adverb),
        r(WordType::VerbPl), r(WordType::Preposition), r(WordType::Determiner), r(WordType::NounSg),
    ], n.clone());

    // =========================================================
    // CONTRACTION FORMS — EXTENDED
    // ("She isn't a doctor", "They aren't happy", "He wasn't there")
    // =========================================================

    // isn't / aren't + noun predicate
    lexicon.add_pattern_with_purpose("neg_cont_sg3_isnt_det_noun", vec![
        r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::Adverb),
        r(WordType::Determiner), r(WordType::NounSg),
    ], n.clone());

    lexicon.add_pattern_with_purpose("neg_cont_pronoun_arent_det_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Adverb),
        r(WordType::Determiner), r(WordType::NounSg),
    ], n.clone());

    // wasn't / weren't + adj
    lexicon.add_pattern_with_purpose("neg_cont_sg3_wasnt_adj", vec![
        r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::Adverb), r(WordType::Adjective),
    ], n.clone());

    lexicon.add_pattern_with_purpose("neg_cont_pronoun_werent_adj", vec![
        r(WordType::PronounSubj), r(WordType::VerbBe), r(WordType::Adverb), r(WordType::Adjective),
    ], n.clone());

    // hasn't / haven't + past participle
    lexicon.add_pattern_with_purpose("neg_cont_sg3_hasnt_pastpart", vec![
        r(WordType::PronounSg3), r(WordType::VerbSg), r(WordType::Adverb), r(WordType::VerbPast),
    ], n.clone());

    lexicon.add_pattern_with_purpose("neg_cont_pronoun_havent_pastpart", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Adverb), r(WordType::VerbPast),
    ], n.clone());

    // shouldn't / wouldn't / couldn't + verb
    lexicon.add_pattern_with_purpose("neg_cont_pronoun_shouldnt_verb", vec![
        r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::Adverb), r(WordType::VerbPl),
    ], n.clone());

    lexicon.add_pattern_with_purpose("neg_cont_sg3_shouldnt_verb", vec![
        r(WordType::PronounSg3), r(WordType::Auxiliary), r(WordType::Adverb), r(WordType::VerbPl),
    ], n.clone());

    lexicon.add_pattern_with_purpose("neg_cont_pronoun_shouldnt_verb_det_noun", vec![
        r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::Adverb),
        r(WordType::VerbPl), r(WordType::Determiner), r(WordType::NounSg),
    ], n.clone());

    lexicon.add_pattern_with_purpose("neg_cont_pronoun_shouldnt_verb_pronoun", vec![
        r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::Adverb),
        r(WordType::VerbPl), r(WordType::PronounObj),
    ], n.clone());
}
