// patterns/questions/yes_no.rs - Yes/No questions (Complete)
// FIXED: All patterns have PatternPurpose::Question
// FIXED: "am" only used with "I"
// FIXED: Proper subject-verb agreement

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::super::{r, o};

pub fn load(lexicon: &mut Lexicon) {
    // =====================================================
    // YES/NO QUESTIONS - BE VERBS
    // Valid forms (Priority 180)
    // =====================================================
    
    // "Am I" - CORRECT (only "am" question form)
    lexicon.add_pattern_with_priority_and_purpose("q_am_i", vec![
        r(WordType::VerbBe), r(WordType::PronounSubj)
    ], 180, PatternPurpose::Question);
    
    lexicon.add_pattern_with_priority_and_purpose("q_am_i_adj", vec![
        r(WordType::VerbBe), r(WordType::PronounSubj), r(WordType::Adjective)
    ], 180, PatternPurpose::Question);
    
    lexicon.add_pattern_with_priority_and_purpose("q_am_i_noun", vec![
        r(WordType::VerbBe), r(WordType::PronounSubj), o(WordType::Determiner), r(WordType::NounSg)
    ], 180, PatternPurpose::Question);
    
    lexicon.add_pattern_with_priority_and_purpose("q_am_i_ing", vec![
        r(WordType::VerbBe), r(WordType::PronounSubj), r(WordType::VerbIng)
    ], 180, PatternPurpose::Question);
    
    lexicon.add_pattern_with_priority_and_purpose("q_am_i_prep", vec![
        r(WordType::VerbBe), r(WordType::PronounSubj), r(WordType::Preposition), r(WordType::NounSg)
    ], 180, PatternPurpose::Question);
    
    // "Is he/she/it" - CORRECT
    lexicon.add_pattern_with_priority_and_purpose("q_is_he", vec![
        r(WordType::VerbBe), r(WordType::PronounSg3)
    ], 180, PatternPurpose::Question);
    
    lexicon.add_pattern_with_priority_and_purpose("q_is_he_adj", vec![
        r(WordType::VerbBe), r(WordType::PronounSg3), r(WordType::Adjective)
    ], 180, PatternPurpose::Question);
    
    lexicon.add_pattern_with_priority_and_purpose("q_is_she", vec![
        r(WordType::VerbBe), r(WordType::PronounSg3)
    ], 180, PatternPurpose::Question);
    
    lexicon.add_pattern_with_priority_and_purpose("q_is_she_adj", vec![
        r(WordType::VerbBe), r(WordType::PronounSg3), r(WordType::Adjective)
    ], 180, PatternPurpose::Question);
    
    lexicon.add_pattern_with_priority_and_purpose("q_is_it", vec![
        r(WordType::VerbBe), r(WordType::PronounSg3)
    ], 180, PatternPurpose::Question);
    
    lexicon.add_pattern_with_priority_and_purpose("q_is_it_adj", vec![
        r(WordType::VerbBe), r(WordType::PronounSg3), r(WordType::Adjective)
    ], 180, PatternPurpose::Question);
    
    // "Is noun" - CORRECT (e.g., "Is the cat sleeping?")
    lexicon.add_pattern_with_priority_and_purpose("q_is_det_noun_sg", vec![
        r(WordType::VerbBe), r(WordType::Determiner), r(WordType::NounSg)
    ], 180, PatternPurpose::Question);
    
    lexicon.add_pattern_with_priority_and_purpose("q_is_det_adj_noun_sg", vec![
        r(WordType::VerbBe), r(WordType::Determiner), r(WordType::Adjective), r(WordType::NounSg)
    ], 180, PatternPurpose::Question);
    
    // "Are you/we/they" - CORRECT
    lexicon.add_pattern_with_priority_and_purpose("q_are_you", vec![
        r(WordType::VerbPl), r(WordType::PronounSubj)
    ], 180, PatternPurpose::Question);
    
    lexicon.add_pattern_with_priority_and_purpose("q_are_you_adj", vec![
        r(WordType::VerbPl), r(WordType::PronounSubj), r(WordType::Adjective)
    ], 180, PatternPurpose::Question);
    
    lexicon.add_pattern_with_priority_and_purpose("q_are_you_noun", vec![
        r(WordType::VerbPl), r(WordType::PronounSubj), o(WordType::Determiner), r(WordType::NounSg)
    ], 180, PatternPurpose::Question);
    
    lexicon.add_pattern_with_priority_and_purpose("q_are_you_ing", vec![
        r(WordType::VerbPl), r(WordType::PronounSubj), r(WordType::VerbIng)
    ], 180, PatternPurpose::Question);
    
    lexicon.add_pattern_with_priority_and_purpose("q_are_we", vec![
        r(WordType::VerbPl), r(WordType::PronounSubj)
    ], 180, PatternPurpose::Question);
    
    lexicon.add_pattern_with_priority_and_purpose("q_are_we_adj", vec![
        r(WordType::VerbPl), r(WordType::PronounSubj), r(WordType::Adjective)
    ], 180, PatternPurpose::Question);
    
    lexicon.add_pattern_with_priority_and_purpose("q_are_they", vec![
        r(WordType::VerbPl), r(WordType::PronounSubj)
    ], 180, PatternPurpose::Question);
    
    lexicon.add_pattern_with_priority_and_purpose("q_are_they_adj", vec![
        r(WordType::VerbPl), r(WordType::PronounSubj), r(WordType::Adjective)
    ], 180, PatternPurpose::Question);
    
    // "Are plural nouns" - CORRECT
    lexicon.add_pattern_with_priority_and_purpose("q_are_det_noun_pl", vec![
        r(WordType::VerbPl), r(WordType::Determiner), r(WordType::NounPl)
    ], 180, PatternPurpose::Question);
    
    lexicon.add_pattern_with_priority_and_purpose("q_are_det_adj_noun_pl", vec![
        r(WordType::VerbPl), r(WordType::Determiner), r(WordType::Adjective), r(WordType::NounPl)
    ], 180, PatternPurpose::Question);
    
    // =====================================================
    // YES/NO QUESTIONS - DO/DOES/DID
    // =====================================================
    
    // "Do I/you/we/they" - CORRECT
    lexicon.add_pattern_with_priority_and_purpose("q_do_i", vec![
        r(WordType::VerbPl), r(WordType::PronounSubj), r(WordType::VerbPl)
    ], 180, PatternPurpose::Question);
    
    lexicon.add_pattern_with_priority_and_purpose("q_do_you", vec![
        r(WordType::VerbPl), r(WordType::PronounSubj), r(WordType::VerbPl)
    ], 180, PatternPurpose::Question);
    
    lexicon.add_pattern_with_priority_and_purpose("q_do_we", vec![
        r(WordType::VerbPl), r(WordType::PronounSubj), r(WordType::VerbPl)
    ], 180, PatternPurpose::Question);
    
    lexicon.add_pattern_with_priority_and_purpose("q_do_they", vec![
        r(WordType::VerbPl), r(WordType::PronounSubj), r(WordType::VerbPl)
    ], 180, PatternPurpose::Question);
    
    // "Does he/she/it" - CORRECT
    lexicon.add_pattern_with_priority_and_purpose("q_does_he", vec![
        r(WordType::VerbSg), r(WordType::PronounSg3), r(WordType::VerbPl)
    ], 180, PatternPurpose::Question);
    
    lexicon.add_pattern_with_priority_and_purpose("q_does_she", vec![
        r(WordType::VerbSg), r(WordType::PronounSg3), r(WordType::VerbPl)
    ], 180, PatternPurpose::Question);
    
    lexicon.add_pattern_with_priority_and_purpose("q_does_it", vec![
        r(WordType::VerbSg), r(WordType::PronounSg3), r(WordType::VerbPl)
    ], 180, PatternPurpose::Question);
    
    // "Does singular noun" - CORRECT
    lexicon.add_pattern_with_priority_and_purpose("q_does_det_noun_sg", vec![
        r(WordType::VerbSg), r(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbPl)
    ], 180, PatternPurpose::Question);
    
    // "Did" (past tense) - CORRECT (same for all subjects)
    lexicon.add_pattern_with_priority_and_purpose("q_did_i", vec![
        r(WordType::VerbPast), r(WordType::PronounSubj), r(WordType::VerbPl)
    ], 180, PatternPurpose::Question);
    
    lexicon.add_pattern_with_priority_and_purpose("q_did_you", vec![
        r(WordType::VerbPast), r(WordType::PronounSubj), r(WordType::VerbPl)
    ], 180, PatternPurpose::Question);
    
    lexicon.add_pattern_with_priority_and_purpose("q_did_he", vec![
        r(WordType::VerbPast), r(WordType::PronounSg3), r(WordType::VerbPl)
    ], 180, PatternPurpose::Question);
    
    lexicon.add_pattern_with_priority_and_purpose("q_did_she", vec![
        r(WordType::VerbPast), r(WordType::PronounSg3), r(WordType::VerbPl)
    ], 180, PatternPurpose::Question);
    
    lexicon.add_pattern_with_priority_and_purpose("q_did_it", vec![
        r(WordType::VerbPast), r(WordType::PronounSg3), r(WordType::VerbPl)
    ], 180, PatternPurpose::Question);
    
    lexicon.add_pattern_with_priority_and_purpose("q_did_we", vec![
        r(WordType::VerbPast), r(WordType::PronounSubj), r(WordType::VerbPl)
    ], 180, PatternPurpose::Question);
    
    lexicon.add_pattern_with_priority_and_purpose("q_did_they", vec![
        r(WordType::VerbPast), r(WordType::PronounSubj), r(WordType::VerbPl)
    ], 180, PatternPurpose::Question);
    
    // =====================================================
    // YES/NO QUESTIONS - MODAL VERBS
    // =====================================================
    
    // "Can"
    lexicon.add_pattern_with_priority_and_purpose("q_can_i", vec![
        r(WordType::Auxiliary), r(WordType::PronounSubj), r(WordType::VerbPl)
    ], 180, PatternPurpose::Question);
    
    lexicon.add_pattern_with_priority_and_purpose("q_can_you", vec![
        r(WordType::Auxiliary), r(WordType::PronounSubj), r(WordType::VerbPl)
    ], 180, PatternPurpose::Question);
    
    lexicon.add_pattern_with_priority_and_purpose("q_can_he", vec![
        r(WordType::Auxiliary), r(WordType::PronounSg3), r(WordType::VerbPl)
    ], 180, PatternPurpose::Question);
    
    lexicon.add_pattern_with_priority_and_purpose("q_can_she", vec![
        r(WordType::Auxiliary), r(WordType::PronounSg3), r(WordType::VerbPl)
    ], 180, PatternPurpose::Question);
    
    lexicon.add_pattern_with_priority_and_purpose("q_can_it", vec![
        r(WordType::Auxiliary), r(WordType::PronounSg3), r(WordType::VerbPl)
    ], 180, PatternPurpose::Question);
    
    lexicon.add_pattern_with_priority_and_purpose("q_can_we", vec![
        r(WordType::Auxiliary), r(WordType::PronounSubj), r(WordType::VerbPl)
    ], 180, PatternPurpose::Question);
    
    lexicon.add_pattern_with_priority_and_purpose("q_can_they", vec![
        r(WordType::Auxiliary), r(WordType::PronounSubj), r(WordType::VerbPl)
    ], 180, PatternPurpose::Question);
    
    // "Could"
    lexicon.add_pattern_with_priority_and_purpose("q_could_i", vec![
        r(WordType::Auxiliary), r(WordType::PronounSubj), r(WordType::VerbPl)
    ], 180, PatternPurpose::Question);
    
    lexicon.add_pattern_with_priority_and_purpose("q_could_you", vec![
        r(WordType::Auxiliary), r(WordType::PronounSubj), r(WordType::VerbPl)
    ], 180, PatternPurpose::Question);
    
    // "Will"
    lexicon.add_pattern_with_priority_and_purpose("q_will_i", vec![
        r(WordType::Auxiliary), r(WordType::PronounSubj), r(WordType::VerbPl)
    ], 180, PatternPurpose::Question);
    
    lexicon.add_pattern_with_priority_and_purpose("q_will_you", vec![
        r(WordType::Auxiliary), r(WordType::PronounSubj), r(WordType::VerbPl)
    ], 180, PatternPurpose::Question);
    
    lexicon.add_pattern_with_priority_and_purpose("q_will_he", vec![
        r(WordType::Auxiliary), r(WordType::PronounSg3), r(WordType::VerbPl)
    ], 180, PatternPurpose::Question);
    
    lexicon.add_pattern_with_priority_and_purpose("q_will_she", vec![
        r(WordType::Auxiliary), r(WordType::PronounSg3), r(WordType::VerbPl)
    ], 180, PatternPurpose::Question);
    
    lexicon.add_pattern_with_priority_and_purpose("q_will_it", vec![
        r(WordType::Auxiliary), r(WordType::PronounSg3), r(WordType::VerbPl)
    ], 180, PatternPurpose::Question);
    
    lexicon.add_pattern_with_priority_and_purpose("q_will_we", vec![
        r(WordType::Auxiliary), r(WordType::PronounSubj), r(WordType::VerbPl)
    ], 180, PatternPurpose::Question);
    
    lexicon.add_pattern_with_priority_and_purpose("q_will_they", vec![
        r(WordType::Auxiliary), r(WordType::PronounSubj), r(WordType::VerbPl)
    ], 180, PatternPurpose::Question);
    
    // "Would"
    lexicon.add_pattern_with_priority_and_purpose("q_would_you", vec![
        r(WordType::Auxiliary), r(WordType::PronounSubj), r(WordType::VerbPl)
    ], 180, PatternPurpose::Question);
    
    // "Should"
    lexicon.add_pattern_with_priority_and_purpose("q_should_i", vec![
        r(WordType::Auxiliary), r(WordType::PronounSubj), r(WordType::VerbPl)
    ], 180, PatternPurpose::Question);
    
    lexicon.add_pattern_with_priority_and_purpose("q_should_you", vec![
        r(WordType::Auxiliary), r(WordType::PronounSubj), r(WordType::VerbPl)
    ], 180, PatternPurpose::Question);
    
    // "May"
    lexicon.add_pattern_with_priority_and_purpose("q_may_i", vec![
        r(WordType::Auxiliary), r(WordType::PronounSubj), r(WordType::VerbPl)
    ], 180, PatternPurpose::Question);
    
    // "Might"
    lexicon.add_pattern_with_priority_and_purpose("q_might_he", vec![
        r(WordType::Auxiliary), r(WordType::PronounSg3), r(WordType::VerbPl)
    ], 180, PatternPurpose::Question);
    
    // "Must"
    lexicon.add_pattern_with_priority_and_purpose("q_must_we", vec![
        r(WordType::Auxiliary), r(WordType::PronounSubj), r(WordType::VerbPl)
    ], 180, PatternPurpose::Question);

    // =====================================================
    // YES/NO WITH OBJECT ("Did she call you?", "Can he see me?")
    // =====================================================

    lexicon.add_pattern_with_priority_and_purpose("q_did_sg3_verb_obj", vec![
        r(WordType::VerbPast), r(WordType::PronounSg3), r(WordType::VerbPl), r(WordType::PronounObj)
    ], 180, PatternPurpose::Question);

    lexicon.add_pattern_with_priority_and_purpose("q_did_subj_verb_obj", vec![
        r(WordType::VerbPast), r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::PronounObj)
    ], 180, PatternPurpose::Question);

    lexicon.add_pattern_with_priority_and_purpose("q_aux_sg3_verb_obj", vec![
        r(WordType::Auxiliary), r(WordType::PronounSg3), r(WordType::VerbPl), r(WordType::PronounObj)
    ], 180, PatternPurpose::Question);

    lexicon.add_pattern_with_priority_and_purpose("q_aux_subj_verb_obj", vec![
        r(WordType::Auxiliary), r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::PronounObj)
    ], 180, PatternPurpose::Question);

    // With noun objects ("Did she read the book?")
    lexicon.add_pattern_with_priority_and_purpose("q_did_sg3_verb_det_noun", vec![
        r(WordType::VerbPast), r(WordType::PronounSg3), r(WordType::VerbPl),
        r(WordType::Determiner), r(WordType::NounSg)
    ], 180, PatternPurpose::Question);

    lexicon.add_pattern_with_priority_and_purpose("q_did_subj_verb_det_noun", vec![
        r(WordType::VerbPast), r(WordType::PronounSubj), r(WordType::VerbPl),
        r(WordType::Determiner), r(WordType::NounSg)
    ], 180, PatternPurpose::Question);

    // NEGATED inverted question ("Did he not eat the bread?"). The negator sits
    // between the inverted subject and the verb, and no yes/no pattern allowed
    // for it, so every negated do-question was rejected.
    lexicon.add_pattern_with_priority_and_purpose("q_did_subj_not_verb_det_noun", vec![
        r(WordType::VerbPast), r(WordType::PronounSubj), r(WordType::Adverb),
        r(WordType::VerbPl), o(WordType::Determiner), r(WordType::NounSg)
    ], 180, PatternPurpose::Question);

    lexicon.add_pattern_with_priority_and_purpose("q_did_subj_not_verb_det_noun_pl", vec![
        r(WordType::VerbPast), r(WordType::PronounSubj), r(WordType::Adverb),
        r(WordType::VerbPl), o(WordType::Determiner), r(WordType::NounPl)
    ], 180, PatternPurpose::Question);

    lexicon.add_pattern_with_priority_and_purpose("q_do_subj_not_verb_det_noun", vec![
        r(WordType::VerbPl), r(WordType::PronounSubj), r(WordType::Adverb),
        r(WordType::VerbPl), o(WordType::Determiner), r(WordType::NounSg)
    ], 180, PatternPurpose::Question);

    lexicon.add_pattern_with_priority_and_purpose("q_does_subj_not_verb_det_noun", vec![
        r(WordType::VerbSg), r(WordType::PronounSubj), r(WordType::Adverb),
        r(WordType::VerbPl), o(WordType::Determiner), r(WordType::NounSg)
    ], 180, PatternPurpose::Question);

    lexicon.add_pattern_with_priority_and_purpose("q_aux_sg3_verb_det_noun", vec![
        r(WordType::Auxiliary), r(WordType::PronounSg3), r(WordType::VerbPl),
        r(WordType::Determiner), r(WordType::NounSg)
    ], 180, PatternPurpose::Question);

    // "Do you read the books?" — plural noun object with determiner. (The pronoun,
    // bare-plural, and det+sg-noun object cases are covered by the comprehensive
    // do/does object section further below.)
    lexicon.add_pattern_with_priority_and_purpose("q_do_subj_verb_det_noun_pl", vec![
        r(WordType::VerbPl), r(WordType::PronounSubj), r(WordType::VerbPl),
        r(WordType::Determiner), r(WordType::NounPl)
    ], 180, PatternPurpose::Question);

    // Infinitive questions ("Do you want to go?", "Can you help me do this?")
    lexicon.add_pattern_with_priority_and_purpose("q_aux_subj_verb_to_verb", vec![
        r(WordType::VerbPl), r(WordType::PronounSubj), r(WordType::VerbPl),
        r(WordType::Preposition), r(WordType::VerbPl)
    ], 175, PatternPurpose::Question);

    lexicon.add_pattern_with_priority_and_purpose("q_aux_sg3_verb_to_verb", vec![
        r(WordType::VerbSg), r(WordType::PronounSg3), r(WordType::VerbPl),
        r(WordType::Preposition), r(WordType::VerbPl)
    ], 175, PatternPurpose::Question);

    lexicon.add_pattern_with_priority_and_purpose("q_modal_subj_verb_to_verb", vec![
        r(WordType::Auxiliary), r(WordType::PronounSubj), r(WordType::VerbPl),
        r(WordType::Preposition), r(WordType::VerbPl)
    ], 175, PatternPurpose::Question);

    lexicon.add_pattern_with_priority_and_purpose("q_modal_sg3_verb_to_verb", vec![
        r(WordType::Auxiliary), r(WordType::PronounSg3), r(WordType::VerbPl),
        r(WordType::Preposition), r(WordType::VerbPl)
    ], 175, PatternPurpose::Question);

    // =====================================================
    // DO / DOES YES-NO QUESTIONS WITH OBJECTS
    // The existing object patterns above only cover "did" (VerbPast) and modals
    // (Auxiliary). "do" (VerbPl) and "does" (VerbSg) need their own object slots.
    // "she/he" frequently tag as PronounSubj, so cover both pronoun types.
    // =====================================================

    // "Do you understand me?" / "Do they like dogs?" / "Do you read the book?"
    lexicon.add_pattern_with_priority_and_purpose("q_do_subj_verb_pobj", vec![
        r(WordType::VerbPl), r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::PronounObj)
    ], 180, PatternPurpose::Question);

    lexicon.add_pattern_with_priority_and_purpose("q_do_subj_verb_nounpl", vec![
        r(WordType::VerbPl), r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::NounPl)
    ], 180, PatternPurpose::Question);

    lexicon.add_pattern_with_priority_and_purpose("q_do_subj_verb_det_noun", vec![
        r(WordType::VerbPl), r(WordType::PronounSubj), r(WordType::VerbPl),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg)
    ], 180, PatternPurpose::Question);

    // "Does she know?" — bare form, "she/he" tagged PronounSubj (q_does_he covers PronounSg3)
    lexicon.add_pattern_with_priority_and_purpose("q_does_subj_bare", vec![
        r(WordType::VerbSg), r(WordType::PronounSubj), r(WordType::VerbPl)
    ], 180, PatternPurpose::Question);

    // "Does she know the answer?" / "Does he like me?" / "Does it have wheels?"
    lexicon.add_pattern_with_priority_and_purpose("q_does_subj_verb_pobj", vec![
        r(WordType::VerbSg), r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::PronounObj)
    ], 180, PatternPurpose::Question);

    lexicon.add_pattern_with_priority_and_purpose("q_does_subj_verb_nounpl", vec![
        r(WordType::VerbSg), r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::NounPl)
    ], 180, PatternPurpose::Question);

    lexicon.add_pattern_with_priority_and_purpose("q_does_subj_verb_det_noun", vec![
        r(WordType::VerbSg), r(WordType::PronounSubj), r(WordType::VerbPl),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg)
    ], 180, PatternPurpose::Question);

    lexicon.add_pattern_with_priority_and_purpose("q_does_sg3_verb_pobj", vec![
        r(WordType::VerbSg), r(WordType::PronounSg3), r(WordType::VerbPl), r(WordType::PronounObj)
    ], 180, PatternPurpose::Question);

    lexicon.add_pattern_with_priority_and_purpose("q_does_sg3_verb_nounpl", vec![
        r(WordType::VerbSg), r(WordType::PronounSg3), r(WordType::VerbPl), r(WordType::NounPl)
    ], 180, PatternPurpose::Question);

    lexicon.add_pattern_with_priority_and_purpose("q_does_sg3_verb_det_noun", vec![
        r(WordType::VerbSg), r(WordType::PronounSg3), r(WordType::VerbPl),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg)
    ], 180, PatternPurpose::Question);

    // Modal + PronounSubj with noun object ("Can you see the dog?", "Will they bring food?")
    lexicon.add_pattern_with_priority_and_purpose("q_aux_subj_verb_det_noun", vec![
        r(WordType::Auxiliary), r(WordType::PronounSubj), r(WordType::VerbPl),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg)
    ], 180, PatternPurpose::Question);

    // =====================================================
    // DO-SUPPORT QUESTIONS WITH FULL-NP SUBJECTS
    // "Did the dog bark?", "Does the cat sleep?", "Do the dogs bark?"
    // Optional trailing object covers transitive cases ("Did the dog chase the cat?").
    // =====================================================

    // "Did the dog bark?" / "Did the children play?"
    lexicon.add_pattern_with_priority_and_purpose("q_did_det_noun_sg_verb", vec![
        r(WordType::VerbPast), r(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbPl),
        o(WordType::PronounObj), o(WordType::Determiner), o(WordType::Adjective), o(WordType::NounSg)
    ], 180, PatternPurpose::Question);

    lexicon.add_pattern_with_priority_and_purpose("q_did_det_noun_pl_verb", vec![
        r(WordType::VerbPast), r(WordType::Determiner), r(WordType::NounPl), r(WordType::VerbPl),
        o(WordType::PronounObj), o(WordType::Determiner), o(WordType::Adjective), o(WordType::NounSg)
    ], 180, PatternPurpose::Question);

    // "Does the cat sleep?" (singular NP subject pairs with "does")
    lexicon.add_pattern_with_priority_and_purpose("q_does_det_noun_sg_verb", vec![
        r(WordType::VerbSg), r(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbPl),
        o(WordType::PronounObj), o(WordType::Determiner), o(WordType::Adjective), o(WordType::NounSg)
    ], 180, PatternPurpose::Question);

    // "Do the dogs bark?" (plural NP subject pairs with "do")
    lexicon.add_pattern_with_priority_and_purpose("q_do_det_noun_pl_verb", vec![
        r(WordType::VerbPl), r(WordType::Determiner), r(WordType::NounPl), r(WordType::VerbPl),
        o(WordType::PronounObj), o(WordType::Determiner), o(WordType::Adjective), o(WordType::NounSg)
    ], 180, PatternPurpose::Question);
}