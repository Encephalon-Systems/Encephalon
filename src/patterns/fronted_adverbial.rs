// patterns/fronted_adverbial.rs - Sentence-initial adverbials (a single adverb, a
// prepositional phrase, or a temporal noun phrase) preceding a full clause.
// "Yesterday he arrived", "Suddenly the door opened",
// "In the morning she runs", "After the game they celebrated",
// "However he left", "Honestly I agree".
//
// Commas are stripped by the tokenizer, so no comma slot is needed. Adverb-fronted
// frames are agreement-safe (the adverb introduces no competing noun). PP-fronted
// frames keep the trailing clause in a form whose verb agrees with its own
// subject. All are COMPLETE SENTENCES.

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    let s = PatternPurpose::Sentence;
    use WordType::*;

    // =========================================================
    // SINGLE ADVERB FRONTED + clause
    // "Yesterday he arrived", "Suddenly it stopped", "However we agree"
    // =========================================================
    lexicon.add_pattern_with_purpose("fadv_adv_subj_vpast", vec![
        r(Adverb), r(PronounSubj), r(VerbPast),
    ], s.clone());
    lexicon.add_pattern_with_purpose("fadv_adv_subj_vsg", vec![
        r(Adverb), r(PronounSubj), r(VerbSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("fadv_adv_subj_vpl", vec![
        r(Adverb), r(PronounSubj), r(VerbPl),
    ], s.clone());
    lexicon.add_pattern_with_purpose("fadv_adv_subj_be_adj", vec![
        r(Adverb), r(PronounSubj), r(VerbBe), r(Adjective),
    ], s.clone());
    lexicon.add_pattern_with_purpose("fadv_adv_subj_aux_verb", vec![
        r(Adverb), r(PronounSubj), r(Auxiliary), r(VerbPl),
    ], s.clone());
    lexicon.add_pattern_with_purpose("fadv_adv_det_noun_vpast", vec![
        r(Adverb), r(Determiner), r(NounSg), r(VerbPast),
    ], s.clone());
    lexicon.add_pattern_with_purpose("fadv_adv_det_noun_vsg", vec![
        r(Adverb), r(Determiner), r(NounSg), r(VerbSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("fadv_adv_det_noun_pl_vpl", vec![
        r(Adverb), r(Determiner), r(NounPl), r(VerbPl),
    ], s.clone());
    lexicon.add_pattern_with_purpose("fadv_adv_subj_vpast_obj", vec![
        r(Adverb), r(PronounSubj), r(VerbPast), r(Determiner), r(NounSg),
    ], s.clone());

    // =========================================================
    // PREPOSITIONAL-PHRASE FRONTED + clause
    // "In the morning she runs", "After the game they celebrated"
    // (the fronted PP noun is not the subject; the trailing clause's own
    //  subject/verb agreement is what the matcher enforces)
    // =========================================================
    lexicon.add_pattern_with_purpose("fadv_pp_subj_vsg", vec![
        r(Preposition), r(Determiner), r(NounSg), r(PronounSubj), r(VerbSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("fadv_pp_subj_vpast", vec![
        r(Preposition), r(Determiner), r(NounSg), r(PronounSubj), r(VerbPast),
    ], s.clone());
    lexicon.add_pattern_with_purpose("fadv_pp_subj_be_adj", vec![
        r(Preposition), r(Determiner), r(NounSg), r(PronounSubj), r(VerbBe), r(Adjective),
    ], s.clone());
    lexicon.add_pattern_with_purpose("fadv_pp_subj_aux_verb", vec![
        r(Preposition), r(Determiner), r(NounSg), r(PronounSubj), r(Auxiliary), r(VerbPl),
    ], s.clone());
    lexicon.add_pattern_with_purpose("fadv_pp_det_noun_vpast", vec![
        r(Preposition), r(Determiner), r(NounSg), r(Determiner), r(NounSg), r(VerbPast),
    ], s.clone());
    lexicon.add_pattern_with_purpose("fadv_pp_subj_vpast_obj", vec![
        r(Preposition), r(Determiner), r(NounSg), r(PronounSubj), r(VerbPast), r(Determiner), r(NounSg),
    ], s.clone());

    // =========================================================
    // TWO STACKED ADVERBS / CONNECTIVE + ADVERB
    // "However suddenly he left", "Therefore quickly we agreed"
    // =========================================================
    lexicon.add_pattern_with_purpose("fadv_adv_adv_subj_vpast", vec![
        r(Adverb), r(Adverb), r(PronounSubj), r(VerbPast),
    ], s.clone());
    lexicon.add_pattern_with_purpose("fadv_adv_adv_subj_vpl", vec![
        r(Adverb), r(Adverb), r(PronounSubj), r(VerbPl),
    ], s.clone());

    // =========================================================
    // TEMPORAL NOUN-PHRASE FRONTED (no preposition)
    // "Every morning she runs", "Last week they left"
    // (determiner-led temporal NP; trailing clause carries agreement)
    // =========================================================
    lexicon.add_pattern_with_purpose("fadv_tnp_subj_vsg", vec![
        r(Determiner), r(NounSg), r(PronounSubj), r(VerbSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("fadv_tnp_subj_vpast", vec![
        r(Determiner), r(NounSg), r(PronounSubj), r(VerbPast),
    ], s.clone());
    lexicon.add_pattern_with_purpose("fadv_tnp_subj_aux_verb", vec![
        r(Determiner), r(NounSg), r(PronounSubj), r(Auxiliary), r(VerbPl),
    ], s);
}
