// patterns/heading_fragments.rs - NP fragments that head prose sections.
//
// Mined from logs/ (2026-07-13): a Markdown corpus's section headings reach
// the validator as standalone "sentences" and were all INVALID. Each class
// below appeared dozens of times:
//   • coordinated bare nouns      — "Death and Legacy", "Arrest and Survival"
//   • gerund-phrase titles        — "Helping the Franks", "Building a Movement"
//   • noun-noun compounds         — "War Crimes", "Key Excerpts"
//   • determined compounds        — "A Confederate Fanatic"
//   • imperative + particle/adverb — "See Also", "Wake Up"
// Plus one real missing SENTENCE shape from the same log:
//   • modal + phrasal-adverb      — "We cannot turn back."

use crate::lexicon::{Lexicon, PatternPurpose, WordType::*};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    let vf = PatternPurpose::ValidFragment;
    let s = PatternPurpose::Sentence;

    // ── Coordinated bare-noun headings ───────────────────────────────────────
    lexicon.add_pattern_with_purpose("hf_nounsg_conj_nounsg", vec![
        r(NounSg), r(Conjunction), r(NounSg)
    ], vf.clone());
    lexicon.add_pattern_with_purpose("hf_nounsg_conj_nounpl", vec![
        r(NounSg), r(Conjunction), r(NounPl)
    ], vf.clone());
    lexicon.add_pattern_with_purpose("hf_nounpl_conj_nounpl", vec![
        r(NounPl), r(Conjunction), r(NounPl)
    ], vf.clone());
    lexicon.add_pattern_with_purpose("hf_nounpl_conj_nounsg", vec![
        r(NounPl), r(Conjunction), r(NounSg)
    ], vf.clone());

    // ── Gerund-phrase headings ───────────────────────────────────────────────
    lexicon.add_pattern_with_purpose("hf_gerund_det_nounsg", vec![
        r(VerbIng), r(Determiner), r(NounSg)
    ], vf.clone());
    lexicon.add_pattern_with_purpose("hf_gerund_det_nounpl", vec![
        r(VerbIng), r(Determiner), r(NounPl)
    ], vf.clone());
    lexicon.add_pattern_with_purpose("hf_gerund_nounpl", vec![
        r(VerbIng), r(NounPl)
    ], vf.clone());

    // ── Compound-noun headings ───────────────────────────────────────────────
    lexicon.add_pattern_with_purpose("hf_compound_sg_pl", vec![
        r(NounSg), r(NounPl)
    ], vf.clone());
    lexicon.add_pattern_with_purpose("hf_compound_sg_sg", vec![
        r(NounSg), r(NounSg)
    ], vf.clone());
    lexicon.add_pattern_with_purpose("hf_compound_det_sg_sg", vec![
        r(Determiner), r(NounSg), r(NounSg)
    ], vf.clone());

    // ── NP + bare PP ("Justice at Last", "Conviction at Last") ──────────────
    lexicon.add_pattern_with_purpose("hf_noun_prep_noun", vec![
        r(NounSg), r(Preposition), r(NounSg)
    ], vf.clone());

    // ── Imperative + adverb/particle ("See Also", "Wake up") ─────────────────
    lexicon.add_pattern_with_purpose("hf_imper_adv_pl", vec![
        r(VerbPl), r(Adverb)
    ], vf.clone());
    lexicon.add_pattern_with_purpose("hf_imper_adv_base", vec![
        r(VerbBase), r(Adverb)
    ], vf);

    // ── Modal + phrasal adverb sentence ("We cannot turn back.") ─────────────
    lexicon.add_pattern_with_purpose("hf_modal_phrasal_adv", vec![
        r(PronounSubj), r(Auxiliary), r(VerbBase), r(Adverb)
    ], s);
}
