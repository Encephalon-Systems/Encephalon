// patterns/additive_so_neither.rs - short additive/agreement responses with inversion.
// "So do I", "Neither do I", "Neither does she", "So am I", "Nor did they".
//
// Tagging notes: "so"/"nor" → Conjunction; "neither" → Conjunction; the inverted
// auxiliary "do/does" resolves to NounSg/NounPl after "neither" but to VerbPl/VerbBe
// after "so". The trailing pronoun is PronounSubj. These are complete responses.

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    let s = PatternPurpose::Sentence;
    use WordType::*;

    // "So do I" / "So do they"
    lexicon.add_pattern_with_purpose("addit_so_vpl_subj", vec![
        r(Conjunction), r(VerbPl), r(PronounSubj),
    ], s.clone());
    lexicon.add_pattern_with_purpose("addit_so_vpast_subj", vec![
        r(Conjunction), r(VerbPast), r(PronounSubj),
    ], s.clone());
    lexicon.add_pattern_with_purpose("addit_so_be_subj", vec![
        r(Conjunction), r(VerbBe), r(PronounSubj),
    ], s.clone());
    lexicon.add_pattern_with_purpose("addit_so_aux_subj", vec![
        r(Conjunction), r(Auxiliary), r(PronounSubj),
    ], s.clone());

    // "Neither do I" (do/does resolve to NounSg/NounPl after neither)
    lexicon.add_pattern_with_purpose("addit_neither_nounsg_subj", vec![
        r(Conjunction), r(NounSg), r(PronounSubj),
    ], s.clone());
    lexicon.add_pattern_with_purpose("addit_neither_nounpl_subj", vec![
        r(Conjunction), r(NounPl), r(PronounSubj),
    ], s.clone());
    lexicon.add_pattern_with_purpose("addit_neither_vpl_subj", vec![
        r(Conjunction), r(VerbPl), r(PronounSubj),
    ], s.clone());
    lexicon.add_pattern_with_purpose("addit_neither_vpast_subj", vec![
        r(Conjunction), r(VerbPast), r(PronounSubj),
    ], s.clone());
    lexicon.add_pattern_with_purpose("addit_neither_be_subj", vec![
        r(Conjunction), r(VerbBe), r(PronounSubj),
    ], s.clone());

    // with det+noun subject: "So does the dog", "Neither did the cats"
    lexicon.add_pattern_with_purpose("addit_so_vsg_det_noun", vec![
        r(Conjunction), r(VerbSg), r(Determiner), r(NounSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("addit_so_vpast_det_noun", vec![
        r(Conjunction), r(VerbPast), r(Determiner), r(NounSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("addit_neither_nounsg_det_noun", vec![
        r(Conjunction), r(NounSg), r(Determiner), r(NounSg),
    ], s.clone());

    // "So it is" / "So they did" topic-confirming
    lexicon.add_pattern_with_purpose("addit_so_subj_be", vec![
        r(Conjunction), r(PronounSubj), r(VerbBe),
    ], s.clone());
    lexicon.add_pattern_with_purpose("addit_so_subj_vpast", vec![
        r(Conjunction), r(PronounSubj), r(VerbPast),
    ], s.clone());
    lexicon.add_pattern_with_purpose("addit_so_aux_det_noun", vec![
        r(Conjunction), r(Auxiliary), r(Determiner), r(NounSg),
    ], s);
}
