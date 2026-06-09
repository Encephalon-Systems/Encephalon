// patterns/wh_ever_clauses.rs - Free-choice "-ever" clauses (universal concessive
// conditionals) in subject and adverbial position.
// "Whatever happens, we will cope", "Whoever wins gets a prize",
// "Wherever you go, I follow", "However hard he tries, he fails".
//
// Tagging notes: "whatever"/"whoever" → NounSg (so, unlike bare wh-words, they do
// NOT trigger the question route and register as ordinary Sentences); "wherever"/
// "whenever" → Conjunction; "however" → Adverb. All are COMPLETE SENTENCES.

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    let s = PatternPurpose::Sentence;
    use WordType::*;

    // =========================================================
    // "Whatever/Whoever + VERB ... , main clause"  (noun-like wh-ever subject)
    // "Whatever happens, we will cope"
    // =========================================================
    lexicon.add_pattern_with_purpose("whev_noun_vsg_subj_modal", vec![
        r(NounSg), r(VerbSg), r(PronounSubj), r(Auxiliary), r(VerbBase),
    ], s.clone());
    lexicon.add_pattern_with_purpose("whev_noun_vsg_subj_vpast", vec![
        r(NounSg), r(VerbSg), r(PronounSubj), r(VerbPast),
    ], s.clone());
    lexicon.add_pattern_with_purpose("whev_noun_vsg_subj_vpl", vec![
        r(NounSg), r(VerbSg), r(PronounSubj), r(VerbPl),
    ], s.clone());
    // "Whoever wins gets a prize" (wh-ever subject of BOTH clauses, fused relative)
    lexicon.add_pattern_with_purpose("whev_noun_vsg_vsg_obj", vec![
        r(NounSg), r(VerbSg), r(VerbSg), r(Determiner), r(NounSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("whev_noun_vsg_vsg", vec![
        r(NounSg), r(VerbSg), r(VerbSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("whev_noun_vsg_obj_vsg_obj", vec![
        r(NounSg), r(VerbSg), r(Determiner), r(NounSg), r(VerbSg), r(Determiner), r(NounSg),
    ], s.clone());

    // =========================================================
    // "Wherever/Whenever + clause , main clause"  (conjunction wh-ever)
    // "Wherever you go, I follow"
    // =========================================================
    lexicon.add_pattern_with_purpose("whev_conj_subj_vpl_subj_vbase", vec![
        r(Conjunction), r(PronounSubj), r(VerbPl), r(PronounSubj), r(VerbBase),
    ], s.clone());
    lexicon.add_pattern_with_purpose("whev_conj_subj_vpl_subj_vpl", vec![
        r(Conjunction), r(PronounSubj), r(VerbPl), r(PronounSubj), r(VerbPl),
    ], s.clone());
    lexicon.add_pattern_with_purpose("whev_conj_subj_vpast_subj_vpast", vec![
        r(Conjunction), r(PronounSubj), r(VerbPast), r(PronounSubj), r(VerbPast),
    ], s.clone());
    lexicon.add_pattern_with_purpose("whev_conj_subj_vsg_subj_vsg", vec![
        r(Conjunction), r(PronounSubj), r(VerbSg), r(PronounSubj), r(VerbSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("whev_conj_subj_vpl_subj_modal", vec![
        r(Conjunction), r(PronounSubj), r(VerbPl), r(PronounSubj), r(Auxiliary), r(VerbBase),
    ], s.clone());

    // =========================================================
    // "However + ADJ/ADV + clause , main clause"
    // "However hard he tries, he fails"
    // =========================================================
    lexicon.add_pattern_with_purpose("whev_however_adj_subj_vsg_subj_vsg", vec![
        r(Adverb), r(Adjective), r(PronounSubj), r(VerbSg), r(PronounSubj), r(VerbSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("whev_however_adj_subj_vpl_subj_vpl", vec![
        r(Adverb), r(Adjective), r(PronounSubj), r(VerbPl), r(PronounSubj), r(VerbPl),
    ], s.clone());
    lexicon.add_pattern_with_purpose("whev_however_adj_subj_vpast_subj_vpast", vec![
        r(Adverb), r(Adjective), r(PronounSubj), r(VerbPast), r(PronounSubj), r(VerbPast),
    ], s.clone());
    lexicon.add_pattern_with_purpose("whev_however_adv_adj_subj_be_subj_vpl", vec![
        r(Adverb), r(Adverb), r(Adjective), r(PronounSubj), r(VerbBe), r(PronounSubj), r(VerbPl),
    ], s.clone());

    // "No matter what + clause" style — "matter" tags NounSg; keep a simple frame
    lexicon.add_pattern_with_purpose("whev_noun_vsg_subj_be_adj", vec![
        r(NounSg), r(VerbSg), r(PronounSubj), r(VerbBe), r(Adjective),
    ], s);
}
