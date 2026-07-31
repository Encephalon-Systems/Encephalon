// patterns/formulaic_language.rs - Formulaic expressions and routines
// These are FRAGMENTS or VALID FRAGMENTS

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    let valid_fragment = PatternPurpose::ValidFragment;
    
    // =====================================================
    // MEETING AND GREETING FORMULAS
    // =====================================================
    
    // How do you do?
    lexicon.add_pattern_with_purpose("formula_how_do_you_do", vec![
        r(WordType::QuestionWord), r(WordType::VerbPl), r(WordType::PronounSubj), r(WordType::VerbPl)
    ], valid_fragment.clone());
    
    // Nice to meet you
    lexicon.add_pattern_with_purpose("formula_nice_to_meet_you", vec![
        r(WordType::Adjective), r(WordType::Preposition), r(WordType::VerbPl), r(WordType::PronounObj)
    ], valid_fragment.clone());
    
    // Pleased to meet you
    lexicon.add_pattern_with_purpose("formula_pleased_to_meet_you", vec![
        r(WordType::Adjective), r(WordType::Preposition), r(WordType::VerbPl), r(WordType::PronounObj)
    ], valid_fragment.clone());
    
    // (Removed: formula_long_time_no_see [Adjective, NounSg, Adverb, VerbPl] —
    // the agreement walk rejects the singular noun + plural verb pairing for any
    // fill, so the frame could never fire. "Long time no see" is accepted
    // lexically by the validator's fixed-formula route.)
    
    // What's up?
    lexicon.add_pattern_with_purpose("formula_whats_up", vec![
        r(WordType::QuestionWord), r(WordType::VerbBe), r(WordType::Preposition)
    ], valid_fragment.clone());
    
    // How's it going?
    lexicon.add_pattern_with_purpose("formula_hows_it_going", vec![
        r(WordType::QuestionWord), r(WordType::VerbBe), r(WordType::PronounSg3), r(WordType::VerbIng)
    ], valid_fragment.clone());
    
    // =====================================================
    // FAREWELL FORMULAS
    // =====================================================
    
    // See you later
    lexicon.add_pattern_with_purpose("formula_see_you_later", vec![
        r(WordType::VerbPl), r(WordType::PronounObj), r(WordType::Adverb)
    ], valid_fragment.clone());
    
    // See you soon
    lexicon.add_pattern_with_purpose("formula_see_you_soon", vec![
        r(WordType::VerbPl), r(WordType::PronounObj), r(WordType::Adverb)
    ], valid_fragment.clone());
    
    // Take care
    lexicon.add_pattern_with_purpose("formula_take_care", vec![
        r(WordType::VerbPl), r(WordType::NounSg)
    ], valid_fragment.clone());
    
    // Have a nice day
    lexicon.add_pattern_with_purpose("formula_have_nice_day", vec![
        r(WordType::VerbPl), r(WordType::Determiner), r(WordType::Adjective), r(WordType::NounSg)
    ], valid_fragment.clone());
    
    // Until next time
    lexicon.add_pattern_with_purpose("formula_until_next_time", vec![
        r(WordType::Preposition), r(WordType::Adjective), r(WordType::NounSg)
    ], valid_fragment.clone());
    
    // =====================================================
    // APOLOGY FORMULAS
    // =====================================================
    
    // I'm sorry
    lexicon.add_pattern_with_purpose("formula_im_sorry", vec![
        r(WordType::PronounSubj), r(WordType::VerbBe), r(WordType::Adjective)
    ], valid_fragment.clone());
    
    // I apologize
    lexicon.add_pattern_with_purpose("formula_i_apologize", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl)
    ], valid_fragment.clone());
    
    // My bad
    lexicon.add_pattern_with_purpose("formula_my_bad", vec![
        r(WordType::Determiner), r(WordType::Adjective)
    ], valid_fragment.clone());
    
    // Please forgive me
    lexicon.add_pattern_with_purpose("formula_please_forgive_me", vec![
        r(WordType::Adverb), r(WordType::VerbPl), r(WordType::PronounObj)
    ], valid_fragment.clone());
    
    // =====================================================
    // THANKING FORMULAS
    // =====================================================
    
    // Thank you very much
    lexicon.add_pattern_with_purpose("formula_thank_you_very_much", vec![
        r(WordType::VerbPl), r(WordType::PronounObj), r(WordType::Adverb), r(WordType::Adverb)
    ], valid_fragment.clone());
    
    // Thanks a lot
    lexicon.add_pattern_with_purpose("formula_thanks_a_lot", vec![
        r(WordType::NounPl), r(WordType::Determiner), r(WordType::NounSg)
    ], valid_fragment.clone());
    
    // Much appreciated
    lexicon.add_pattern_with_purpose("formula_much_appreciated", vec![
        r(WordType::Adverb), r(WordType::VerbPast)
    ], valid_fragment.clone());
    
    // I appreciate it
    lexicon.add_pattern_with_purpose("formula_i_appreciate_it", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::PronounObj)
    ], valid_fragment.clone());
    
    // =====================================================
    // REQUEST FORMULAS
    // =====================================================
    
    // Could you please...
    lexicon.add_pattern_with_purpose("formula_could_you_please", vec![
        r(WordType::Auxiliary), r(WordType::PronounSubj), r(WordType::Adverb)
    ], valid_fragment.clone());
    
    // Would you mind...
    lexicon.add_pattern_with_purpose("formula_would_you_mind", vec![
        r(WordType::Auxiliary), r(WordType::PronounSubj), r(WordType::VerbPl)
    ], valid_fragment.clone());
    
    // Do you mind if...
    lexicon.add_pattern_with_purpose("formula_do_you_mind_if", vec![
        r(WordType::VerbPl), r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Conjunction)
    ], valid_fragment.clone());
    
    // I was wondering if...
    lexicon.add_pattern_with_purpose("formula_i_was_wondering_if", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::VerbIng), r(WordType::Conjunction)
    ], valid_fragment.clone());
    
    // =====================================================
    // OFFER FORMULAS
    // =====================================================
    
    // Can I help you?
    lexicon.add_pattern_with_purpose("formula_can_i_help_you", vec![
        r(WordType::Auxiliary), r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::PronounObj)
    ], valid_fragment.clone());
    
    // Would you like...?
    lexicon.add_pattern_with_purpose("formula_would_you_like", vec![
        r(WordType::Auxiliary), r(WordType::PronounSubj), r(WordType::VerbPl)
    ], valid_fragment.clone());
    
    // How about...?
    lexicon.add_pattern_with_purpose("formula_how_about", vec![
        r(WordType::QuestionWord), r(WordType::Preposition)
    ], valid_fragment.clone());
    
    // What about...?
    lexicon.add_pattern_with_purpose("formula_what_about", vec![
        r(WordType::QuestionWord), r(WordType::Preposition)
    ], valid_fragment.clone());
    
    // =====================================================
    // AGREEMENT FORMULAS
    // =====================================================
    
    // I agree with you
    lexicon.add_pattern_with_purpose("formula_i_agree_with_you", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Preposition), r(WordType::PronounObj)
    ], valid_fragment.clone());
    
    // You're right
    lexicon.add_pattern_with_purpose("formula_youre_right", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Adjective)
    ], valid_fragment.clone());
    
    // That's true
    lexicon.add_pattern_with_purpose("formula_thats_true", vec![
        r(WordType::Determiner), r(WordType::VerbBe), r(WordType::Adjective)
    ], valid_fragment.clone());
    
    // Exactly
    lexicon.add_pattern_with_purpose("formula_exactly", vec![
        r(WordType::Adverb)
    ], valid_fragment.clone());
    
    // Definitely
    lexicon.add_pattern_with_purpose("formula_definitely", vec![
        r(WordType::Adverb)
    ], valid_fragment.clone());
    
    // =====================================================
    // DISAGREEMENT FORMULAS
    // =====================================================
    
    // I disagree
    lexicon.add_pattern_with_purpose("formula_i_disagree", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl)
    ], valid_fragment.clone());
    
    // I don't think so
    lexicon.add_pattern_with_purpose("formula_i_dont_think_so", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Adverb), r(WordType::VerbPl), r(WordType::Adverb)
    ], valid_fragment.clone());
    
    // Not really
    lexicon.add_pattern_with_purpose("formula_not_really", vec![
        r(WordType::Adverb), r(WordType::Adverb)
    ], valid_fragment.clone());
    
    // I'm afraid not
    lexicon.add_pattern_with_purpose("formula_im_afraid_not", vec![
        r(WordType::PronounSubj), r(WordType::VerbBe), r(WordType::Adjective), r(WordType::Adverb)
    ], valid_fragment.clone());
    
    // =====================================================
    // CLOSING FORMULAS
    // =====================================================
    
    // Sincerely
    lexicon.add_pattern_with_purpose("formula_sincerely", vec![
        r(WordType::Adverb)
    ], valid_fragment.clone());
    
    // Best regards
    lexicon.add_pattern_with_purpose("formula_best_regards", vec![
        r(WordType::Adjective), r(WordType::NounPl)
    ], valid_fragment.clone());
    
    // Yours truly
    lexicon.add_pattern_with_purpose("formula_yours_truly", vec![
        r(WordType::PronounSubj), r(WordType::Adverb)
    ], valid_fragment.clone());
    
    // All the best
    lexicon.add_pattern_with_purpose("formula_all_the_best", vec![
        r(WordType::Determiner), r(WordType::Determiner), r(WordType::Adjective)
    ], valid_fragment);
}