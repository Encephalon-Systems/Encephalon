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
use super::{r, o};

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
    // "Historians' Assessment" (the possessive apostrophe is stripped by the
    // tokenizer, leaving a plural-first compound).
    lexicon.add_pattern_with_purpose("hf_compound_pl_sg", vec![
        r(NounPl), r(NounSg)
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
    ], vf.clone());

    // ── Modal + phrasal adverb sentence ("We cannot turn back.") ─────────────
    lexicon.add_pattern_with_purpose("hf_modal_phrasal_adv", vec![
        r(PronounSubj), r(Auxiliary), r(VerbBase), r(Adverb)
    ], s.clone());

    // ── Wave 2 (second log round) ────────────────────────────────────────────
    // NP + PP with plural heads and optional modifiers: "Prosecution of
    // homosexuals", "Sources for further research" ("further" resolves as an
    // adverb, hence the optional Adverb slot).
    lexicon.add_pattern_with_purpose("hf_nounsg_prep_nounpl", vec![
        r(NounSg), r(Preposition), o(Adjective), o(Adverb), r(NounPl)
    ], vf.clone());
    lexicon.add_pattern_with_purpose("hf_nounpl_prep_nounsg", vec![
        r(NounPl), r(Preposition), o(Adjective), o(Adverb), r(NounSg)
    ], vf.clone());
    lexicon.add_pattern_with_purpose("hf_nounpl_prep_nounpl", vec![
        r(NounPl), r(Preposition), o(Adjective), o(Adverb), r(NounPl)
    ], vf.clone());
    // Double PP: "Abuse of power for personal protection".
    lexicon.add_pattern_with_purpose("hf_np_pp_pp", vec![
        r(NounSg), r(Preposition), r(NounSg), r(Preposition), o(Adjective), r(NounSg)
    ], vf.clone());
    // Compound + participle postmodifier: "Key Positions Held".
    lexicon.add_pattern_with_purpose("hf_compound_participle", vec![
        r(NounSg), r(NounPl), r(VerbPast)
    ], vf.clone());
    // Reduced relative heading: "Considerations supporting this view".
    lexicon.add_pattern_with_purpose("hf_nounpl_gerund_np", vec![
        r(NounPl), r(VerbIng), r(Determiner), r(NounSg)
    ], vf.clone());
    // Participle + PP fragment: "Involved in the bureaucratic machinery"
    // ("bureaucratic" resolves as a noun, so the head is a compound),
    // "Kidnapped into Slavery" (bare PP object).
    lexicon.add_pattern_with_purpose("hf_participle_pp", vec![
        r(VerbPast), r(Preposition), o(Determiner), r(NounSg), o(NounSg)
    ], vf.clone());
    // Adjective-led coordination: "Temporary Disgrace and Transfer".
    lexicon.add_pattern_with_purpose("hf_adj_noun_conj_noun", vec![
        r(Adjective), r(NounSg), r(Conjunction), r(NounSg)
    ], vf.clone());
    // Gerund + object + PP: "Putting survivors on the witness stand".
    lexicon.add_pattern_with_purpose("hf_gerund_np_pp", vec![
        r(VerbIng), r(NounPl), r(Preposition), r(Determiner), r(NounSg), o(NounSg)
    ], vf.clone());

    // ── Name headings (wave 3: capitalization-inferred proper nouns) ─────────
    // A multi-token name collapses to one ProperNoun before matching, so a
    // single slot covers "Emmett Till", "William Wells Brown", "NAACP Field
    // Secretary"; the determiner variant covers "The Witold Report".
    let q = PatternPurpose::Question;
    lexicon.add_pattern_with_purpose("hf_bare_name", vec![
        r(ProperNoun)
    ], vf.clone());
    lexicon.add_pattern_with_purpose("hf_det_name", vec![
        r(Determiner), r(ProperNoun)
    ], vf.clone());
    // "Who was Bull Connor?"
    lexicon.add_pattern_with_purpose("hf_who_be_name", vec![
        r(QuestionWord), r(VerbBe), r(ProperNoun)
    ], q);

    // Imperative bullets (Sentence purpose): "Identify networks of homosexual
    // contacts", "Track individuals who moved between cities".
    lexicon.add_pattern_with_purpose("hf_imp_obj_of_compound", vec![
        r(VerbBase), r(NounPl), r(Preposition), r(NounSg), r(NounPl)
    ], s.clone());
    lexicon.add_pattern_with_purpose("hf_imp_obj_of_pl", vec![
        r(VerbBase), r(NounPl), r(Preposition), o(Adjective), r(NounPl)
    ], s.clone());
    lexicon.add_pattern_with_purpose("hf_imp_obj_whorel", vec![
        r(VerbBase), r(NounPl), r(PronounSubj), r(VerbPast), r(Preposition), r(NounPl)
    ], s);
}
