// patterns/as_for_topic.rs - "as for X" topic framing.
//   "As for me, I prefer tea."
//   "As for the rest, it can wait."
//
// Tagging: both "as" and "for" resolve to Conjunction, so the construction is
// the main source of a Conjunction + Conjunction prefix. COMPLETE SENTENCES.

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    let s = PatternPurpose::Sentence;
    use WordType::*;

    // "As for me, I prefer tea."
    lexicon.add_pattern_with_purpose("asfor_pron_vpl_nsg", vec![
        r(Conjunction), r(Conjunction), r(PronounObj), r(PronounSubj), r(VerbPl), r(NounSg),
    ], s.clone());
    // "As for the rest, it can wait."
    lexicon.add_pattern_with_purpose("asfor_detnoun_aux_vbase", vec![
        r(Conjunction), r(Conjunction), r(Determiner), r(NounSg),
        r(PronounSubj), r(Auxiliary), r(VerbBase),
    ], s);
}
