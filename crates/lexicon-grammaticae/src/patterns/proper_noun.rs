// patterns/proper_noun.rs - Sentences with a BARE proper-noun subject.
//
// A proper noun ("Martin", "Atlanta", "Himmler") is a complete singular noun
// phrase: it takes no determiner and agrees as a third-person singular subject.
// Ordinary common nouns cannot head a bare subject ("Cat sleeps." stays invalid),
// so every pattern here leads with a `ProperNoun` slot — only words the names
// module tagged can fill it. The proper noun also satisfies `NounSg` object/
// complement slots (see `slot_accepts`), so only the *subject* shapes need new
// patterns; objects fall out of the existing transitive/copular frames.
//
// Verb agreement is handled by the matcher's agreement walk, which treats a
// ProperNoun subject as 3sg: "Martin runs" ok, "Martin run"/"Martin are" out.

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::{r, o};

pub fn load(lexicon: &mut Lexicon) {
    use WordType::*;
    let sent = PatternPurpose::Sentence;

    // --- Copular: Name + be + complement -------------------------------------
    // "Martin is tall.", "Martin was famous."
    lexicon.add_pattern_with_purpose("pn_be_adj", vec![
        r(ProperNoun), r(VerbBe), r(Adjective)
    ], sent.clone());
    // "Martin is very famous."
    lexicon.add_pattern_with_purpose("pn_be_adv_adj", vec![
        r(ProperNoun), r(VerbBe), r(Adverb), r(Adjective)
    ], sent.clone());
    // "Martin is a minister.", "Martin was a leader." (Det + NounSg complement)
    lexicon.add_pattern_with_purpose("pn_be_det_noun", vec![
        r(ProperNoun), r(VerbBe), r(Determiner), r(NounSg)
    ], sent.clone());
    // "Martin was a famous minister." (Det + Adj + NounSg complement)
    lexicon.add_pattern_with_purpose("pn_be_det_adj_noun", vec![
        r(ProperNoun), r(VerbBe), r(Determiner), r(Adjective), r(NounSg)
    ], sent.clone());
    // "Martin was a Baptist minister." (Det + noun-noun compound complement, where
    // the first noun is an attributive modifier that doesn't tag as an adjective).
    lexicon.add_pattern_with_purpose("pn_be_det_noun_noun", vec![
        r(ProperNoun), r(VerbBe), r(Determiner), r(NounSg), r(NounSg)
    ], sent.clone());
    // "Martin is here.", "Martin was there."
    lexicon.add_pattern_with_purpose("pn_be_adverb", vec![
        r(ProperNoun), r(VerbBe), r(Adverb)
    ], sent.clone());
    // "Martin is in Atlanta.", "Martin was at the march." (locative PP)
    lexicon.add_pattern_with_purpose("pn_be_prep_obj", vec![
        r(ProperNoun), r(VerbBe), r(Preposition), o(Determiner), o(Adjective), r(NounSg)
    ], sent.clone());

    // --- Intransitive: Name + verb (+ adjunct) -------------------------------
    // "Martin spoke.", "Martin died." (past); "Martin speaks." (present 3sg)
    lexicon.add_pattern_with_purpose("pn_verb_past", vec![
        r(ProperNoun), r(VerbPast)
    ], sent.clone());
    lexicon.add_pattern_with_purpose("pn_verb_sg", vec![
        r(ProperNoun), r(VerbSg)
    ], sent.clone());
    // "Martin spoke eloquently.", "Martin works hard."
    lexicon.add_pattern_with_purpose("pn_verb_past_adv", vec![
        r(ProperNoun), r(VerbPast), r(Adverb)
    ], sent.clone());
    lexicon.add_pattern_with_purpose("pn_verb_sg_adv", vec![
        r(ProperNoun), r(VerbSg), r(Adverb)
    ], sent.clone());
    // "Martin lived in Atlanta.", "Martin spoke at the rally." (verb + PP)
    lexicon.add_pattern_with_purpose("pn_verb_past_pp", vec![
        r(ProperNoun), r(VerbPast), r(Preposition), o(Determiner), o(Adjective), r(NounSg)
    ], sent.clone());
    lexicon.add_pattern_with_purpose("pn_verb_sg_pp", vec![
        r(ProperNoun), r(VerbSg), r(Preposition), o(Determiner), o(Adjective), r(NounSg)
    ], sent.clone());

    // --- Transitive: Name + verb + object ------------------------------------
    // "Martin led a movement.", "Martin won the prize."
    lexicon.add_pattern_with_purpose("pn_verb_past_det_obj", vec![
        r(ProperNoun), r(VerbPast), r(Determiner), o(Adjective), r(NounSg)
    ], sent.clone());
    lexicon.add_pattern_with_purpose("pn_verb_sg_det_obj", vec![
        r(ProperNoun), r(VerbSg), r(Determiner), o(Adjective), r(NounSg)
    ], sent.clone());
    // "Martin met him.", "Martin helped them." (pronoun object)
    lexicon.add_pattern_with_purpose("pn_verb_past_pro_obj", vec![
        r(ProperNoun), r(VerbPast), r(PronounObj)
    ], sent.clone());
    lexicon.add_pattern_with_purpose("pn_verb_sg_pro_obj", vec![
        r(ProperNoun), r(VerbSg), r(PronounObj)
    ], sent.clone());
    // "Martin led a movement in Atlanta." (transitive + trailing PP)
    lexicon.add_pattern_with_purpose("pn_verb_past_det_obj_pp", vec![
        r(ProperNoun), r(VerbPast), r(Determiner), o(Adjective), r(NounSg),
        r(Preposition), o(Determiner), o(Adjective), r(NounSg)
    ], sent.clone());

    // --- Progressive: Name + be + V-ing --------------------------------------
    // "Martin is running.", "Martin was speaking to the crowd."
    lexicon.add_pattern_with_purpose("pn_be_ving", vec![
        r(ProperNoun), r(VerbBe), r(VerbIng)
    ], sent.clone());
    lexicon.add_pattern_with_purpose("pn_be_ving_det_obj", vec![
        r(ProperNoun), r(VerbBe), r(VerbIng), r(Determiner), o(Adjective), r(NounSg)
    ], sent.clone());

    // --- Passive: Name + be + past participle (+ agent / PP) -----------------
    // "Martin was elected.", "Martin was born in Atlanta."
    lexicon.add_pattern_with_purpose("pn_be_pastpart", vec![
        r(ProperNoun), r(VerbBe), r(VerbPast)
    ], sent.clone());
    lexicon.add_pattern_with_purpose("pn_be_pastpart_pp", vec![
        r(ProperNoun), r(VerbBe), r(VerbPast), r(Preposition), o(Determiner), o(Adjective), r(NounSg)
    ], sent.clone());

    // --- Auxiliary / modal: Name + aux + base verb ---------------------------
    // "Martin can lead.", "Martin will speak.", "Martin did win the prize."
    lexicon.add_pattern_with_purpose("pn_aux_base", vec![
        r(ProperNoun), r(Auxiliary), r(VerbBase)
    ], sent.clone());
    lexicon.add_pattern_with_purpose("pn_aux_base_det_obj", vec![
        r(ProperNoun), r(Auxiliary), r(VerbBase), r(Determiner), o(Adjective), r(NounSg)
    ], sent.clone());

    // --- A few interrogative / negative shapes for names ---------------------
    // "Is Martin tall?", "Was Martin a leader?"
    lexicon.add_pattern_with_purpose("pn_q_be_adj", vec![
        r(VerbBe), r(ProperNoun), r(Adjective)
    ], PatternPurpose::Question);
    lexicon.add_pattern_with_purpose("pn_q_be_det_noun", vec![
        r(VerbBe), r(ProperNoun), r(Determiner), o(Adjective), r(NounSg)
    ], PatternPurpose::Question);
    // "Did Martin lead the movement?"
    lexicon.add_pattern_with_purpose("pn_q_aux_base", vec![
        r(Auxiliary), r(ProperNoun), r(VerbBase), o(Determiner), o(Adjective), o(NounSg)
    ], PatternPurpose::Question);
    // "Martin is not tall.", "Martin did not lead."
    lexicon.add_pattern_with_purpose("pn_neg_be", vec![
        r(ProperNoun), r(VerbBe), r(Adverb), r(Adjective)
    ], PatternPurpose::Negative);
    lexicon.add_pattern_with_purpose("pn_neg_aux", vec![
        r(ProperNoun), r(Auxiliary), r(Adverb), r(VerbBase)
    ], PatternPurpose::Negative);
}
