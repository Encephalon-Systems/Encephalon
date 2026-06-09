// patterns/so_that_result.rs - Degree + result clauses: "so ADJ that ..." and
// "such (a) N that ...".
// "He was so tired that he slept", "She is so kind that we love her",
// "It was such a good film that we watched it twice",
// "He ran so fast that he won".
//
// Tagging notes: "so" → Adverb, "such" → Adverb, result "that" → Conjunction. In
// "such a good film", "good" may resolve to a NounSg homograph, so an extra
// noun-slot variant is included. The matrix copula/verb keeps its own agreement;
// the result clause after "that" is not re-checked. All are COMPLETE SENTENCES.

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    let s = PatternPurpose::Sentence;
    use WordType::*;

    // =========================================================
    // "be so ADJ that + clause"
    // "He was so tired that he slept"
    // =========================================================
    lexicon.add_pattern_with_purpose("sothat_be_so_adj_that_subj_vpast", vec![
        r(PronounSubj), r(VerbBe), r(Adverb), r(Adjective), r(Conjunction), r(PronounSubj), r(VerbPast),
    ], s.clone());
    lexicon.add_pattern_with_purpose("sothat_be_so_adj_that_subj_vsg", vec![
        r(PronounSubj), r(VerbBe), r(Adverb), r(Adjective), r(Conjunction), r(PronounSubj), r(VerbSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("sothat_be_so_adj_that_subj_aux", vec![
        r(PronounSubj), r(VerbBe), r(Adverb), r(Adjective), r(Conjunction), r(PronounSubj), r(Auxiliary), r(VerbBase),
    ], s.clone());
    lexicon.add_pattern_with_purpose("sothat_be_so_adj_that_subj_vpast_obj", vec![
        r(PronounSubj), r(VerbBe), r(Adverb), r(Adjective), r(Conjunction), r(PronounSubj), r(VerbPast), r(Determiner), r(NounSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("sothat_npsubj_be_so_adj_that", vec![
        r(Determiner), r(NounSg), r(VerbBe), r(Adverb), r(Adjective), r(Conjunction), r(PronounSubj), r(VerbPast),
    ], s.clone());

    // =========================================================
    // "VERB so ADV that + clause"
    // "He ran so fast that he won", "She works so hard that she succeeds"
    // =========================================================
    lexicon.add_pattern_with_purpose("sothat_vpast_so_adv_that_subj_vpast", vec![
        r(PronounSubj), r(VerbPast), r(Adverb), r(Adverb), r(Conjunction), r(PronounSubj), r(VerbPast),
    ], s.clone());
    lexicon.add_pattern_with_purpose("sothat_vsg_so_adv_that_subj_vsg", vec![
        r(PronounSubj), r(VerbSg), r(Adverb), r(Adverb), r(Conjunction), r(PronounSubj), r(VerbSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("sothat_vpl_so_adv_that_subj_vpl", vec![
        r(PronounSubj), r(VerbPl), r(Adverb), r(Adverb), r(Conjunction), r(PronounSubj), r(VerbPl),
    ], s.clone());
    // "She ran so fast that she won" — "fast" resolves to an Adjective here
    lexicon.add_pattern_with_purpose("sothat_vpast_so_adj_that_subj_vpast", vec![
        r(PronounSubj), r(VerbPast), r(Adverb), r(Adjective), r(Conjunction), r(PronounSubj), r(VerbPast),
    ], s.clone());
    lexicon.add_pattern_with_purpose("sothat_vsg_so_adj_that_subj_vsg", vec![
        r(PronounSubj), r(VerbSg), r(Adverb), r(Adjective), r(Conjunction), r(PronounSubj), r(VerbSg),
    ], s.clone());

    // =========================================================
    // "be such (a) (ADJ) N that + clause"
    // "It was such a good film that we watched it twice"
    // (good may tag NounSg → two noun slots before "that")
    // =========================================================
    lexicon.add_pattern_with_purpose("sothat_such_det_adj_noun_that", vec![
        r(PronounSubj), r(VerbBe), r(Adverb), r(Determiner), r(Adjective), r(NounSg), r(Conjunction), r(PronounSubj), r(VerbPast),
    ], s.clone());
    lexicon.add_pattern_with_purpose("sothat_such_det_noun_noun_that", vec![
        r(PronounSubj), r(VerbBe), r(Adverb), r(Determiner), r(NounSg), r(NounSg), r(Conjunction), r(PronounSubj), r(VerbPast),
    ], s.clone());
    lexicon.add_pattern_with_purpose("sothat_such_det_noun_that", vec![
        r(PronounSubj), r(VerbBe), r(Adverb), r(Determiner), r(NounSg), r(Conjunction), r(PronounSubj), r(VerbPast),
    ], s.clone());
    lexicon.add_pattern_with_purpose("sothat_such_det_noun_noun_that_obj", vec![
        r(PronounSubj), r(VerbBe), r(Adverb), r(Determiner), r(NounSg), r(NounSg), r(Conjunction), r(PronounSubj), r(VerbPast), r(PronounObj),
    ], s.clone());
    // "... that we watched it twice" — "it" tags PronounSubj, "twice" an Adverb
    lexicon.add_pattern_with_purpose("sothat_such_det_noun_noun_that_pron_adv", vec![
        r(PronounSubj), r(VerbBe), r(Adverb), r(Determiner), r(NounSg), r(NounSg), r(Conjunction), r(PronounSubj), r(VerbPast), r(PronounSubj), r(Adverb),
    ], s.clone());

    // =========================================================
    // present-tense "so ADJ that" with a copular result clause
    // "She is so kind that she helps everyone" (result with verb + obj)
    // =========================================================
    lexicon.add_pattern_with_purpose("sothat_be_so_adj_that_subj_vsg_obj", vec![
        r(PronounSubj), r(VerbBe), r(Adverb), r(Adjective), r(Conjunction), r(PronounSubj), r(VerbSg), r(Determiner), r(NounSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("sothat_be_so_adv_adj_that", vec![
        r(PronounSubj), r(VerbBe), r(Adverb), r(Adverb), r(Adjective), r(Conjunction), r(PronounSubj), r(VerbPast),
    ], s.clone());

    // bare-result (no "that"): "He was so tired he slept"
    lexicon.add_pattern_with_purpose("sothat_bare_be_so_adj_subj_vpast", vec![
        r(PronounSubj), r(VerbBe), r(Adverb), r(Adjective), r(PronounSubj), r(VerbPast),
    ], s.clone());
    lexicon.add_pattern_with_purpose("sothat_bare_vpast_so_adv_subj_vpast", vec![
        r(PronounSubj), r(VerbPast), r(Adverb), r(Adverb), r(PronounSubj), r(VerbPast),
    ], s.clone());

    // "so much / so many ... that"
    lexicon.add_pattern_with_purpose("sothat_vpast_so_adv_noun_that", vec![
        r(PronounSubj), r(VerbPast), r(Adverb), r(Adverb), r(NounPl), r(Conjunction), r(PronounSubj), r(VerbPast),
    ], s.clone());
    lexicon.add_pattern_with_purpose("sothat_have_so_adv_noun_that", vec![
        r(PronounSubj), r(VerbPl), r(Adverb), r(Adverb), r(NounPl), r(Conjunction), r(PronounSubj), r(VerbPl),
    ], s);
}
