// patterns/discourse_markers.rs - Parenthetical discourse markers and dramatic structures
// Covers: "all things considered", "little did I know", locative inversion, "come to think of it"

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::{r, o};

pub fn load(lexicon: &mut Lexicon) {
    let valid_fragment = PatternPurpose::ValidFragment;
    let fragment = PatternPurpose::Fragment;
    let sentence = PatternPurpose::Sentence;

    // =====================================================
    // PREPOSITIONAL DISCOURSE MARKERS
    // "In a way", "At any rate", "In other words"
    // "On second thought", "On the contrary", "On the other hand"
    // =====================================================

    lexicon.add_pattern_with_purpose("disc_in_a_way", vec![
        r(WordType::Preposition), r(WordType::Determiner), r(WordType::NounSg)
    ], valid_fragment.clone());

    lexicon.add_pattern_with_purpose("disc_at_any_rate", vec![
        r(WordType::Preposition), r(WordType::Determiner), r(WordType::NounSg)
    ], valid_fragment.clone());

    lexicon.add_pattern_with_purpose("disc_in_other_words", vec![
        r(WordType::Preposition), r(WordType::Adjective), r(WordType::NounPl)
    ], valid_fragment.clone());

    lexicon.add_pattern_with_purpose("disc_on_second_thought", vec![
        r(WordType::Preposition), r(WordType::Adjective), r(WordType::NounSg)
    ], valid_fragment.clone());

    lexicon.add_pattern_with_purpose("disc_on_the_contrary", vec![
        r(WordType::Preposition), r(WordType::Determiner), r(WordType::NounSg)
    ], valid_fragment.clone());

    lexicon.add_pattern_with_purpose("disc_on_the_other_hand", vec![
        r(WordType::Preposition), r(WordType::Determiner), r(WordType::Adjective), r(WordType::NounSg)
    ], valid_fragment.clone());

    lexicon.add_pattern_with_purpose("disc_for_what_its_worth", vec![
        r(WordType::Preposition), r(WordType::Determiner), r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::Adjective)
    ], valid_fragment.clone());

    lexicon.add_pattern_with_purpose("disc_for_better_or_worse", vec![
        r(WordType::Preposition), r(WordType::Adjective), r(WordType::Conjunction), r(WordType::Adjective)
    ], valid_fragment.clone());

    lexicon.add_pattern_with_purpose("disc_for_what_its_worth_long", vec![
        r(WordType::Preposition), r(WordType::Determiner), r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::Adjective)
    ], valid_fragment.clone());

    // =====================================================
    // PARTICIPIAL/ABSOLUTE PHRASES
    // "All things considered", "That said", "All said and done"
    // "Generally speaking", "Broadly speaking", "Strictly speaking"
    // =====================================================

    lexicon.add_pattern_with_purpose("disc_all_things_considered", vec![
        r(WordType::Determiner), r(WordType::NounPl), r(WordType::VerbPast)
    ], valid_fragment.clone());

    lexicon.add_pattern_with_purpose("disc_that_said", vec![
        r(WordType::Determiner), r(WordType::VerbPast)
    ], valid_fragment.clone());

    lexicon.add_pattern_with_purpose("disc_all_said_and_done", vec![
        r(WordType::Determiner), r(WordType::VerbPast), r(WordType::Conjunction), r(WordType::VerbPast)
    ], valid_fragment.clone());

    // "Generally speaking", "Broadly speaking"
    lexicon.add_pattern_with_purpose("disc_adv_speaking", vec![
        r(WordType::Adverb), r(WordType::VerbIng)
    ], valid_fragment.clone());

    // "Given that..." (discourse-fronted)
    lexicon.add_pattern_with_purpose("disc_given_that_subj_verb", vec![
        r(WordType::VerbPast), r(WordType::Conjunction), r(WordType::PronounSubj), r(WordType::VerbPl)
    ], fragment.clone());

    lexicon.add_pattern_with_purpose("disc_given_that_sg3_verb", vec![
        r(WordType::VerbPast), r(WordType::Conjunction), r(WordType::PronounSg3), r(WordType::VerbSg)
    ], fragment.clone());

    // =====================================================
    // FIXED ADVERBIAL CLUSTERS
    // "All in all", "By and large", "More or less", "Sooner or later"
    // "Once and for all", "First and foremost"
    // =====================================================

    lexicon.add_pattern_with_purpose("disc_all_in_all", vec![
        r(WordType::Determiner), r(WordType::Preposition), r(WordType::Determiner)
    ], valid_fragment.clone());

    lexicon.add_pattern_with_purpose("disc_by_and_large", vec![
        r(WordType::Preposition), r(WordType::Conjunction), r(WordType::Adjective)
    ], valid_fragment.clone());

    lexicon.add_pattern_with_purpose("disc_more_or_less", vec![
        r(WordType::Adverb), r(WordType::Conjunction), r(WordType::Adverb)
    ], valid_fragment.clone());

    lexicon.add_pattern_with_purpose("disc_sooner_or_later", vec![
        r(WordType::Adjective), r(WordType::Conjunction), r(WordType::Adjective)
    ], valid_fragment.clone());

    lexicon.add_pattern_with_purpose("disc_once_and_for_all", vec![
        r(WordType::Adverb), r(WordType::Conjunction), r(WordType::Preposition), r(WordType::Determiner)
    ], valid_fragment.clone());

    lexicon.add_pattern_with_purpose("disc_first_and_foremost", vec![
        r(WordType::Adverb), r(WordType::Conjunction), r(WordType::Adjective)
    ], valid_fragment.clone());

    // =====================================================
    // SO TO SPEAK / COME TO THINK OF IT / AS IT WERE
    // =====================================================

    lexicon.add_pattern_with_purpose("disc_so_to_speak", vec![
        r(WordType::Adverb), r(WordType::Preposition), r(WordType::VerbPl)
    ], valid_fragment.clone());

    // (Removed: disc_come_to_think_of_it wanted a clause-final PronounSg3, but a
    // post-prepositional "it" resolves to PronounObj, so the frame could never
    // fire on the real phrase. "Come to think of it" is accepted lexically by
    // the validator's fixed-formula route.)

    // "Come to that" (British English for "come to think of it")
    lexicon.add_pattern_with_purpose("disc_come_to_that", vec![
        r(WordType::VerbPl), r(WordType::Preposition), r(WordType::Determiner)
    ], valid_fragment.clone());

    // "As it were" (parenthetical)
    lexicon.add_pattern_with_purpose("disc_as_it_were", vec![
        r(WordType::Conjunction), r(WordType::PronounSg3), r(WordType::VerbBe)
    ], valid_fragment.clone());

    // "As it happens" / "As it turns out"
    lexicon.add_pattern_with_purpose("disc_as_it_happens", vec![
        r(WordType::Conjunction), r(WordType::PronounSg3), r(WordType::VerbSg)
    ], valid_fragment.clone());

    // =====================================================
    // LITTLE DID I KNOW (dramatic inverted discovery)
    // Fronted negative adverb triggers subject-auxiliary inversion
    // =====================================================

    // "Little did I know"
    lexicon.add_pattern_with_purpose("disc_little_did_subj_know", vec![
        r(WordType::Adjective), r(WordType::VerbPast), r(WordType::PronounSubj), r(WordType::VerbPl)
    ], sentence.clone());

    lexicon.add_pattern_with_purpose("disc_little_did_sg3_know", vec![
        r(WordType::Adjective), r(WordType::VerbPast), r(WordType::PronounSg3), r(WordType::VerbPl)
    ], sentence.clone());

    // "Little did I know that..."
    lexicon.add_pattern_with_purpose("disc_little_did_subj_know_that", vec![
        r(WordType::Adjective), r(WordType::VerbPast), r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Conjunction)
    ], fragment.clone());

    // "Not once did I..."
    lexicon.add_pattern_with_purpose("disc_not_once_did_subj_verb", vec![
        r(WordType::Adverb), r(WordType::Adverb), r(WordType::VerbPast), r(WordType::PronounSubj), r(WordType::VerbPl)
    ], sentence.clone());

    // "At no point did I..."
    lexicon.add_pattern_with_purpose("disc_at_no_point_did_subj_verb", vec![
        r(WordType::Preposition), r(WordType::Adverb), r(WordType::NounSg), r(WordType::VerbPast), r(WordType::PronounSubj), r(WordType::VerbPl)
    ], sentence.clone());

    // =====================================================
    // LOCATIVE INVERSION (Down came the rain, In walked a stranger)
    // Directional/locative adverb or preposition fronted before verb
    // =====================================================

    // "Down came the rain"
    lexicon.add_pattern_with_purpose("disc_locative_adv_verb_det_noun", vec![
        r(WordType::Adverb), r(WordType::VerbPast), r(WordType::Determiner), r(WordType::NounSg)
    ], sentence.clone());

    // "In walked a stranger"
    lexicon.add_pattern_with_purpose("disc_locative_prep_verb_det_noun", vec![
        r(WordType::Preposition), r(WordType::VerbPast), r(WordType::Determiner), r(WordType::NounSg)
    ], sentence.clone());

    // "Up went the balloon"
    lexicon.add_pattern_with_purpose("disc_locative_adv_verb_det_noun_pl", vec![
        r(WordType::Adverb), r(WordType::VerbPast), r(WordType::Determiner), r(WordType::NounPl)
    ], sentence.clone());

    // "There stood an old house" (existential-locative inversion)
    lexicon.add_pattern_with_purpose("disc_locative_there_verb_det_noun", vec![
        r(WordType::Adverb), r(WordType::VerbPast), r(WordType::Determiner), r(WordType::Adjective), r(WordType::NounSg)
    ], sentence.clone());

    // =====================================================
    // WHO KNOWS / WHO CARES / WHO WOULD HAVE THOUGHT
    // Rhetorical questions used as discourse markers
    // =====================================================

    lexicon.add_pattern_with_purpose("disc_who_knows", vec![
        r(WordType::QuestionWord), r(WordType::VerbSg)
    ], valid_fragment.clone());

    lexicon.add_pattern_with_purpose("disc_who_cares", vec![
        r(WordType::QuestionWord), r(WordType::VerbSg)
    ], valid_fragment.clone());

    // "Who would have thought?"
    lexicon.add_pattern_with_purpose("disc_who_would_have_thought", vec![
        r(WordType::QuestionWord), r(WordType::Auxiliary), r(WordType::VerbPl), r(WordType::VerbPast)
    ], valid_fragment.clone());

    // "Who would have known?"
    lexicon.add_pattern_with_purpose("disc_who_would_have_known", vec![
        r(WordType::QuestionWord), r(WordType::Auxiliary), r(WordType::VerbPl), r(WordType::VerbPast)
    ], valid_fragment.clone());

    // "What can I say?"
    lexicon.add_pattern_with_purpose("disc_what_can_subj_say", vec![
        r(WordType::QuestionWord), r(WordType::Auxiliary), r(WordType::PronounSubj), r(WordType::VerbPl)
    ], valid_fragment.clone());

    // "What do you know?"
    lexicon.add_pattern_with_purpose("disc_what_do_you_know", vec![
        r(WordType::QuestionWord), r(WordType::VerbPl), r(WordType::PronounSubj), r(WordType::VerbPl)
    ], valid_fragment.clone());

    // =====================================================
    // BE THAT AS IT MAY (concessive)
    // =====================================================

    lexicon.add_pattern_with_purpose("disc_be_that_as_it_may", vec![
        r(WordType::VerbBe), r(WordType::Determiner), r(WordType::Conjunction), r(WordType::PronounSg3), r(WordType::Auxiliary)
    ], valid_fragment.clone());

    // =====================================================
    // WOULD THAT IT WERE (wish/lament)
    // =====================================================

    lexicon.add_pattern_with_purpose("disc_would_that_it_were", vec![
        r(WordType::Auxiliary), r(WordType::Conjunction), r(WordType::PronounSg3), r(WordType::VerbBe)
    ], sentence.clone());

    // "Would that it were so"
    lexicon.add_pattern_with_purpose("disc_would_that_it_were_adv", vec![
        r(WordType::Auxiliary), r(WordType::Conjunction), r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::Adverb)
    ], sentence.clone());

    // =====================================================
    // NEEDLESS TO SAY / SUFFICE IT TO SAY
    // =====================================================

    // "Needless to say"
    lexicon.add_pattern_with_purpose("disc_needless_to_say", vec![
        r(WordType::Adjective), r(WordType::Preposition), r(WordType::VerbPl)
    ], valid_fragment.clone());

    // "Suffice it to say"
    lexicon.add_pattern_with_purpose("disc_suffice_it_to_say", vec![
        r(WordType::VerbPl), r(WordType::PronounSg3), r(WordType::Preposition), r(WordType::VerbPl)
    ], valid_fragment.clone());
}
