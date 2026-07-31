// patterns/subjunctive.rs - Subjunctive mood patterns
// All subjunctive patterns are COMPLETE SENTENCES

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::{r, o};

pub fn load(lexicon: &mut Lexicon) {
    let sentence_purpose = PatternPurpose::Sentence;
    let fragment_purpose = PatternPurpose::Fragment;
    
    // =====================================================
    // MANDATIVE SUBJUNCTIVE (recommend, suggest, insist, demand)
    // =====================================================
    
    // I suggest that he go
    lexicon.add_pattern_with_purpose("subj_suggest_that_sg3_verb", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Conjunction), r(WordType::PronounSg3), r(WordType::VerbPl)
    ], sentence_purpose.clone());
    
    // She insists that he be there
    lexicon.add_pattern_with_purpose("subj_insist_that_sg3_be", vec![
        r(WordType::PronounSg3), r(WordType::VerbSg), r(WordType::Conjunction), r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::Adverb)
    ], sentence_purpose.clone());
    
    // They demand that we leave
    lexicon.add_pattern_with_purpose("subj_demand_that_pronoun_verb", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Conjunction), r(WordType::PronounSubj), r(WordType::VerbPl)
    ], sentence_purpose.clone());
    
    // The rules require that he be present
    lexicon.add_pattern_with_purpose("subj_require_that_sg3_be", vec![
        r(WordType::Determiner), r(WordType::NounPl), r(WordType::VerbPl), r(WordType::Conjunction), r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::Adjective)
    ], sentence_purpose.clone());
    
    // It is important that she attend
    lexicon.add_pattern_with_purpose("subj_important_that_sg3_verb", vec![
        r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::Adjective), r(WordType::Conjunction), r(WordType::PronounSg3), r(WordType::VerbPl)
    ], sentence_purpose.clone());
    
    // It is essential that he be informed
    lexicon.add_pattern_with_purpose("subj_essential_that_sg3_be_pastpart", vec![
        r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::Adjective), r(WordType::Conjunction), r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::VerbPast)
    ], sentence_purpose.clone());
    
    // I recommend that she see a doctor
    lexicon.add_pattern_with_purpose("subj_recommend_that_sg3_verb_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Conjunction), r(WordType::PronounSg3), r(WordType::VerbPl), r(WordType::Determiner), r(WordType::NounSg)
    ], sentence_purpose.clone());
    
    // =====================================================
    // FORMULAIC SUBJUNCTIVE (fixed expressions)
    // =====================================================
    
    // (Removed: subj_god_bless [NounSg, VerbPl, PronounObj] and
    // subj_heaven_forbid [NounSg, VerbPl] — a frozen subjunctive pairs a
    // singular noun with a plural verb, which the agreement walk rejects for
    // any fill, so the POS frames could never fire. "God bless them" /
    // "Heaven forbid" are accepted lexically by the validator's fixed-formula
    // route, where memorized forms belong.)

    // Long live the king
    lexicon.add_pattern_with_purpose("subj_long_live", vec![
        r(WordType::Adverb), r(WordType::VerbPl), r(WordType::Determiner), r(WordType::NounSg)
    ], sentence_purpose.clone());

    // Suffice it to say
    lexicon.add_pattern_with_purpose("subj_suffice_it_to_say", vec![
        r(WordType::VerbPl), r(WordType::PronounSg3), r(WordType::Preposition), r(WordType::VerbPl)
    ], sentence_purpose.clone());
    
    // Far be it from me
    lexicon.add_pattern_with_purpose("subj_far_be_it", vec![
        r(WordType::Adverb), r(WordType::VerbBe), r(WordType::PronounSg3), r(WordType::Preposition), r(WordType::PronounObj)
    ], sentence_purpose.clone());
    
    // Come what may
    lexicon.add_pattern_with_purpose("subj_come_what_may", vec![
        r(WordType::VerbPl), r(WordType::Determiner), r(WordType::Auxiliary)
    ], sentence_purpose.clone());
    
    // Be that as it may
    lexicon.add_pattern_with_purpose("subj_be_that_as_it_may", vec![
        r(WordType::VerbBe), r(WordType::Determiner), r(WordType::Conjunction), r(WordType::PronounSg3), r(WordType::Auxiliary)
    ], sentence_purpose.clone());
    
    // =====================================================
    // WERE-SUBJUNCTIVE (unreal/hypothetical)
    // =====================================================
    
    // If I were rich
    lexicon.add_pattern_with_purpose("subj_if_i_were_adj_fragment", vec![
        r(WordType::Conjunction), r(WordType::PronounSubj), r(WordType::VerbBe), r(WordType::Adjective)
    ], fragment_purpose.clone());
    
    // I wish I were taller
    lexicon.add_pattern_with_purpose("subj_wish_i_were_adj", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::PronounSubj), r(WordType::VerbBe), r(WordType::Adjective)
    ], sentence_purpose.clone());
    
    // If she were here
    lexicon.add_pattern_with_purpose("subj_if_she_were_adv_fragment", vec![
        r(WordType::Conjunction), r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::Adverb)
    ], fragment_purpose.clone());
    
    // He acts as if he were the boss
    lexicon.add_pattern_with_purpose("subj_as_if_he_were_noun", vec![
        r(WordType::PronounSg3), r(WordType::VerbSg), r(WordType::Conjunction), r(WordType::Conjunction), r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::Determiner), r(WordType::NounSg)
    ], sentence_purpose.clone());
    
    // Even if I were wrong, I would stand my ground
    lexicon.add_pattern_with_purpose("subj_even_if_i_were_adj", vec![
        r(WordType::Adverb), r(WordType::Conjunction), r(WordType::PronounSubj), r(WordType::VerbBe), r(WordType::Adjective),
        r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::VerbPl), r(WordType::Determiner), r(WordType::NounSg)
    ], sentence_purpose.clone());

    // Full conditional + main clause: "If I were you I would leave"
    lexicon.add_pattern_with_purpose("subj_if_subj_were_obj_modal_verb", vec![
        r(WordType::Conjunction), r(WordType::PronounSubj), r(WordType::VerbBe), r(WordType::PronounObj),
        r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::VerbPl)
    ], sentence_purpose.clone());

    // "If he were here it would help" (adverbial protasis complement)
    lexicon.add_pattern_with_purpose("subj_if_subj_were_adv_modal_verb", vec![
        r(WordType::Conjunction), r(WordType::PronounSubj), r(WordType::VerbBe), r(WordType::Adverb),
        r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::VerbPl)
    ], sentence_purpose.clone());

    // "If I were rich I would travel" (adjectival protasis complement)
    lexicon.add_pattern_with_purpose("subj_if_subj_were_adj_modal_verb", vec![
        r(WordType::Conjunction), r(WordType::PronounSubj), r(WordType::VerbBe), r(WordType::Adjective),
        r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::VerbPl)
    ], sentence_purpose.clone());
    
    // =====================================================
    // WERE-TO SUBJUNCTIVE (hypothetical future)
    // =====================================================
    
    // If I were to win
    lexicon.add_pattern_with_purpose("subj_if_i_were_to_verb_fragment", vec![
        r(WordType::Conjunction), r(WordType::PronounSubj), r(WordType::VerbBe), r(WordType::Preposition), r(WordType::VerbPl)
    ], fragment_purpose.clone());
    
    // If she were to arrive late
    lexicon.add_pattern_with_purpose("subj_if_she_were_to_verb_adv_fragment", vec![
        r(WordType::Conjunction), r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::Preposition), r(WordType::VerbPl), r(WordType::Adverb)
    ], fragment_purpose.clone());
    
    // Were he to call, I would answer
    lexicon.add_pattern_with_purpose("subj_inv_were_he_to_verb", vec![
        r(WordType::VerbBe), r(WordType::PronounSg3), r(WordType::Preposition), r(WordType::VerbPl),
        r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::VerbPl)
    ], sentence_purpose.clone());
    
    // =====================================================
    // PAST SUBJUNCTIVE (unreal past)
    // =====================================================
    
    // I wish I had known
    lexicon.add_pattern_with_purpose("subj_wish_i_had_pastpart", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::VerbPast)
    ], sentence_purpose.clone());
    
    // If only she had listened
    lexicon.add_pattern_with_purpose("subj_if_only_she_had_pastpart", vec![
        r(WordType::Conjunction), r(WordType::Adverb), r(WordType::PronounSg3), r(WordType::VerbPast), r(WordType::VerbPast)
    ], sentence_purpose.clone());
    
    // He wishes he had studied harder
    lexicon.add_pattern_with_purpose("subj_wishes_he_had_pastpart_adv", vec![
        r(WordType::PronounSg3), r(WordType::VerbSg), r(WordType::PronounSg3), r(WordType::VerbPast), r(WordType::VerbPast), r(WordType::Adverb)
    ], sentence_purpose.clone());
    
    // =====================================================
    // SUBJUNCTIVE IN THAT-CLAUSES AFTER ADJECTIVES
    // =====================================================
    
    // It is vital that he be notified
    lexicon.add_pattern_with_purpose("subj_vital_that_he_be_pastpart", vec![
        r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::Adjective), r(WordType::Conjunction), r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::VerbPast)
    ], sentence_purpose.clone());
    
    // It is crucial that she understand
    lexicon.add_pattern_with_purpose("subj_crucial_that_she_verb", vec![
        r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::Adjective), r(WordType::Conjunction), r(WordType::PronounSg3), r(WordType::VerbPl)
    ], sentence_purpose.clone());
    
    // It is necessary that they be present
    lexicon.add_pattern_with_purpose("subj_necessary_that_they_be_adj", vec![
        r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::Adjective), r(WordType::Conjunction), r(WordType::PronounSubj), r(WordType::VerbBe), r(WordType::Adjective)
    ], sentence_purpose);
}