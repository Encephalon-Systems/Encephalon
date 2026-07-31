// patterns/appended_clauses.rs - Appended/trailing clauses and rhetorical reversals
// Patterns like "Or am I?", "Or so I thought", "Not that it matters"

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::{r, o};

pub fn load(lexicon: &mut Lexicon) {
    let question = PatternPurpose::Question;
    let fragment = PatternPurpose::Fragment;
    let valid_fragment = PatternPurpose::ValidFragment;
    let sentence = PatternPurpose::Sentence;

    // =====================================================
    // OR + INVERTED BE (rhetorical doubt reversals)
    // "Or am I?", "Or is it?", "Or are we?"
    // =====================================================

    lexicon.add_pattern_with_purpose("appended_or_am_i", vec![
        r(WordType::Conjunction), r(WordType::VerbBe), r(WordType::PronounSubj)
    ], question.clone());

    lexicon.add_pattern_with_purpose("appended_or_is_it", vec![
        r(WordType::Conjunction), r(WordType::VerbBe), r(WordType::PronounSg3)
    ], question.clone());

    lexicon.add_pattern_with_purpose("appended_or_is_sg3_adj", vec![
        r(WordType::Conjunction), r(WordType::VerbBe), r(WordType::PronounSg3), r(WordType::Adjective)
    ], question.clone());

    lexicon.add_pattern_with_purpose("appended_or_are_we", vec![
        r(WordType::Conjunction), r(WordType::VerbPl), r(WordType::PronounSubj)
    ], question.clone());

    lexicon.add_pattern_with_purpose("appended_or_was_i", vec![
        r(WordType::Conjunction), r(WordType::VerbBe), r(WordType::PronounSubj)
    ], question.clone());

    lexicon.add_pattern_with_purpose("appended_or_was_it", vec![
        r(WordType::Conjunction), r(WordType::VerbPast), r(WordType::PronounSg3)
    ], question.clone());

    lexicon.add_pattern_with_purpose("appended_or_were_we", vec![
        r(WordType::Conjunction), r(WordType::VerbBe), r(WordType::PronounSubj)
    ], question.clone());

    // =====================================================
    // OR + INVERTED MODAL/AUXILIARY
    // "Or should I?", "Or could it be?", "Or would it?"
    // =====================================================

    lexicon.add_pattern_with_purpose("appended_or_modal_i", vec![
        r(WordType::Conjunction), r(WordType::Auxiliary), r(WordType::PronounSubj)
    ], question.clone());

    lexicon.add_pattern_with_purpose("appended_or_modal_it", vec![
        r(WordType::Conjunction), r(WordType::Auxiliary), r(WordType::PronounSg3)
    ], question.clone());

    // "Or could it be?"
    lexicon.add_pattern_with_purpose("appended_or_modal_it_be", vec![
        r(WordType::Conjunction), r(WordType::Auxiliary), r(WordType::PronounSg3), r(WordType::VerbPl)
    ], question.clone());

    // "Or should I even try?"
    lexicon.add_pattern_with_purpose("appended_or_modal_subj_adv_verb", vec![
        r(WordType::Conjunction), r(WordType::Auxiliary), r(WordType::PronounSubj), r(WordType::Adverb), r(WordType::VerbPl)
    ], question.clone());

    // =====================================================
    // OR NOT (standalone and extended)
    // "Or not", "Or maybe not", "Or perhaps not"
    // =====================================================

    lexicon.add_pattern_with_purpose("appended_or_not", vec![
        r(WordType::Conjunction), r(WordType::Adverb)
    ], valid_fragment.clone());

    lexicon.add_pattern_with_purpose("appended_or_maybe_not", vec![
        r(WordType::Conjunction), r(WordType::Adverb), r(WordType::Adverb)
    ], fragment.clone());

    // =====================================================
    // OR SO constructions
    // "Or so", "Or so I thought", "Or so they say", "Or so I've heard"
    // =====================================================

    lexicon.add_pattern_with_purpose("appended_or_so", vec![
        r(WordType::Conjunction), r(WordType::Adverb)
    ], valid_fragment.clone());

    lexicon.add_pattern_with_purpose("appended_or_so_subj_verb_past", vec![
        r(WordType::Conjunction), r(WordType::Adverb), r(WordType::PronounSubj), r(WordType::VerbPast)
    ], sentence.clone());

    lexicon.add_pattern_with_purpose("appended_or_so_they_say", vec![
        r(WordType::Conjunction), r(WordType::Adverb), r(WordType::PronounSubj), r(WordType::VerbPl)
    ], sentence.clone());

    lexicon.add_pattern_with_purpose("appended_or_so_sg3_says", vec![
        r(WordType::Conjunction), r(WordType::Adverb), r(WordType::PronounSg3), r(WordType::VerbSg)
    ], sentence.clone());

    // "Or so I've heard"
    lexicon.add_pattern_with_purpose("appended_or_so_subj_have_pastpart", vec![
        r(WordType::Conjunction), r(WordType::Adverb), r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::VerbPast)
    ], sentence.clone());

    // =====================================================
    // OR RATHER / OR INSTEAD / OR AT LEAST
    // =====================================================

    lexicon.add_pattern_with_purpose("appended_or_rather", vec![
        r(WordType::Conjunction), r(WordType::Adverb)
    ], valid_fragment.clone());

    lexicon.add_pattern_with_purpose("appended_or_rather_adj", vec![
        r(WordType::Conjunction), r(WordType::Adverb), r(WordType::Adjective)
    ], fragment.clone());

    lexicon.add_pattern_with_purpose("appended_or_at_least", vec![
        r(WordType::Conjunction), r(WordType::Preposition), r(WordType::Adverb)
    ], valid_fragment.clone());

    lexicon.add_pattern_with_purpose("appended_or_at_least_subj_verb", vec![
        r(WordType::Conjunction), r(WordType::Preposition), r(WordType::Adverb), r(WordType::PronounSubj), r(WordType::VerbPl)
    ], sentence.clone());

    // =====================================================
    // NOT THAT + clause (dismissive softener)
    // "Not that it matters", "Not that I care", "Not that I'm complaining"
    // =====================================================

    lexicon.add_pattern_with_purpose("appended_not_that_sg3_verb", vec![
        r(WordType::Adverb), r(WordType::Conjunction), r(WordType::PronounSg3), r(WordType::VerbSg)
    ], fragment.clone());

    lexicon.add_pattern_with_purpose("appended_not_that_subj_verb", vec![
        r(WordType::Adverb), r(WordType::Conjunction), r(WordType::PronounSubj), r(WordType::VerbPl)
    ], fragment.clone());

    lexicon.add_pattern_with_purpose("appended_not_that_subj_be_ing", vec![
        r(WordType::Adverb), r(WordType::Conjunction), r(WordType::PronounSubj), r(WordType::VerbBe), r(WordType::VerbIng)
    ], fragment.clone());

    lexicon.add_pattern_with_purpose("appended_not_that_subj_modal_verb", vec![
        r(WordType::Adverb), r(WordType::Conjunction), r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::VerbPl)
    ], fragment.clone());

    lexicon.add_pattern_with_purpose("appended_not_that_it_matters", vec![
        r(WordType::Adverb), r(WordType::Conjunction), r(WordType::PronounSg3), r(WordType::VerbSg), r(WordType::Adverb)
    ], fragment.clone());

    // =====================================================
    // THEN AGAIN constructions
    // "Then again", "Then again, maybe not", "Then again, who knows?"
    // =====================================================

    lexicon.add_pattern_with_purpose("appended_then_again", vec![
        r(WordType::Adverb), r(WordType::Adverb)
    ], valid_fragment.clone());

    // "Then again, maybe not"
    lexicon.add_pattern_with_purpose("appended_then_again_adv_not", vec![
        r(WordType::Adverb), r(WordType::Adverb), r(WordType::Adverb), r(WordType::Adverb)
    ], fragment.clone());

    // "Then again, who knows?" (question sentence)
    lexicon.add_pattern_with_purpose("appended_then_again_who_knows", vec![
        r(WordType::Adverb), r(WordType::Adverb), r(WordType::QuestionWord), r(WordType::VerbSg)
    ], question.clone());

    // =====================================================
    // MAYBE NOT / MAYBE SO / APPARENTLY NOT / PRESUMABLY SO
    // Two-word epistemic fragments
    // =====================================================

    lexicon.add_pattern_with_purpose("appended_maybe_not", vec![
        r(WordType::Adverb), r(WordType::Adverb)
    ], valid_fragment.clone());

    lexicon.add_pattern_with_purpose("appended_maybe_so", vec![
        r(WordType::Adverb), r(WordType::Adverb)
    ], valid_fragment.clone());

    lexicon.add_pattern_with_purpose("appended_apparently_not", vec![
        r(WordType::Adverb), r(WordType::Adverb)
    ], valid_fragment.clone());

    lexicon.add_pattern_with_purpose("appended_apparently_so", vec![
        r(WordType::Adverb), r(WordType::Adverb)
    ], valid_fragment.clone());

    lexicon.add_pattern_with_purpose("appended_presumably_not", vec![
        r(WordType::Adverb), r(WordType::Adverb)
    ], valid_fragment.clone());

    lexicon.add_pattern_with_purpose("appended_presumably_so", vec![
        r(WordType::Adverb), r(WordType::Adverb)
    ], valid_fragment.clone());

    // =====================================================
    // AS IF + clause (skeptical/dismissive)
    // "As if I would", "As if she could", "As if that helps"
    // =====================================================

    lexicon.add_pattern_with_purpose("appended_as_if_subj_modal", vec![
        r(WordType::Conjunction), r(WordType::Conjunction), r(WordType::PronounSubj), r(WordType::Auxiliary)
    ], fragment.clone());

    lexicon.add_pattern_with_purpose("appended_as_if_subj_modal_verb", vec![
        r(WordType::Conjunction), r(WordType::Conjunction), r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::VerbPl)
    ], fragment.clone());

    lexicon.add_pattern_with_purpose("appended_as_if_sg3_verb", vec![
        r(WordType::Conjunction), r(WordType::Conjunction), r(WordType::PronounSg3), r(WordType::VerbSg)
    ], fragment.clone());

    // =====================================================
    // EVEN SO / EVEN THEN / EVEN NOW
    // Concessive adverbial fragments
    // =====================================================

    lexicon.add_pattern_with_purpose("appended_even_so", vec![
        r(WordType::Adverb), r(WordType::Adverb)
    ], valid_fragment.clone());

    lexicon.add_pattern_with_purpose("appended_even_then", vec![
        r(WordType::Adverb), r(WordType::Adverb)
    ], valid_fragment.clone());

    lexicon.add_pattern_with_purpose("appended_even_now", vec![
        r(WordType::Adverb), r(WordType::Adverb)
    ], valid_fragment.clone());

    // =====================================================
    // IF ONLY / IF ANYTHING / IF EVER
    // Conditional tail fragments
    // =====================================================

    lexicon.add_pattern_with_purpose("appended_if_only", vec![
        r(WordType::Conjunction), r(WordType::Adverb)
    ], fragment.clone());

    lexicon.add_pattern_with_purpose("appended_if_anything", vec![
        r(WordType::Conjunction), r(WordType::Determiner)
    ], fragment.clone());

    lexicon.add_pattern_with_purpose("appended_if_ever", vec![
        r(WordType::Conjunction), r(WordType::Adverb)
    ], valid_fragment.clone());

    // "If only I had..."
    lexicon.add_pattern_with_purpose("appended_if_only_subj_modal", vec![
        r(WordType::Conjunction), r(WordType::Adverb), r(WordType::PronounSubj), r(WordType::Auxiliary)
    ], fragment.clone());

    // =====================================================
    // BUT STILL / BUT EVEN SO / BUT THEN AGAIN
    // Concessive continuations
    // =====================================================

    lexicon.add_pattern_with_purpose("appended_but_still", vec![
        r(WordType::Conjunction), r(WordType::Adverb)
    ], valid_fragment.clone());

    lexicon.add_pattern_with_purpose("appended_but_even_so", vec![
        r(WordType::Conjunction), r(WordType::Adverb), r(WordType::Adverb)
    ], valid_fragment.clone());

    lexicon.add_pattern_with_purpose("appended_but_then_again", vec![
        r(WordType::Conjunction), r(WordType::Adverb), r(WordType::Adverb)
    ], valid_fragment.clone());

    // =====================================================
    // AND YET / AND STILL / AND NOW
    // Adversative continuations
    // =====================================================

    lexicon.add_pattern_with_purpose("appended_and_yet", vec![
        r(WordType::Conjunction), r(WordType::Adverb)
    ], valid_fragment.clone());

    lexicon.add_pattern_with_purpose("appended_and_still", vec![
        r(WordType::Conjunction), r(WordType::Adverb)
    ], valid_fragment.clone());

    lexicon.add_pattern_with_purpose("appended_and_yet_subj_verb", vec![
        r(WordType::Conjunction), r(WordType::Adverb), r(WordType::PronounSubj), r(WordType::VerbPl)
    ], sentence.clone());

    lexicon.add_pattern_with_purpose("appended_and_yet_sg3_verb", vec![
        r(WordType::Conjunction), r(WordType::Adverb), r(WordType::PronounSg3), r(WordType::VerbSg)
    ], sentence.clone());
}
