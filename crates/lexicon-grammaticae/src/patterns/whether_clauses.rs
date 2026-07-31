// patterns/whether_clauses.rs - "whether" interrogative complements and
// "whether ... or (not)" alternative concessive clauses.
// "I wonder whether she knows", "I don't know whether to go",
// "Whether he comes or not, we leave", "It depends on whether they agree".
//
// Tagging notes: "whether" → Conjunction; "or"/"nor" → Conjunction; "not" → Adverb.
// A fronted "Whether ... or not" clause does not trigger the question route. The
// matrix clause keeps its own agreement. All are COMPLETE SENTENCES.

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    let s = PatternPurpose::Sentence;
    use WordType::*;

    // =========================================================
    // VERB + "whether"-complement
    // "I wonder whether she knows"
    // =========================================================
    lexicon.add_pattern_with_purpose("whe_vbase_whether_subj_vsg", vec![
        r(PronounSubj), r(VerbBase), r(Conjunction), r(PronounSubj), r(VerbSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("whe_vpl_whether_subj_vpl", vec![
        r(PronounSubj), r(VerbPl), r(Conjunction), r(PronounSubj), r(VerbPl),
    ], s.clone());
    lexicon.add_pattern_with_purpose("whe_vpast_whether_subj_vpast", vec![
        r(PronounSubj), r(VerbPast), r(Conjunction), r(PronounSubj), r(VerbPast),
    ], s.clone());
    lexicon.add_pattern_with_purpose("whe_vbase_whether_subj_vsg_obj", vec![
        r(PronounSubj), r(VerbBase), r(Conjunction), r(PronounSubj), r(VerbSg), r(Determiner), r(NounSg),
    ], s.clone());
    // "I don't know whether to go" → whether + to + verb
    lexicon.add_pattern_with_purpose("whe_vpl_whether_to_verb", vec![
        r(PronounSubj), r(VerbPl), r(Conjunction), r(Preposition), r(VerbBase),
    ], s.clone());
    lexicon.add_pattern_with_purpose("whe_vbase_whether_to_verb", vec![
        r(PronounSubj), r(VerbBase), r(Conjunction), r(Preposition), r(VerbBase),
    ], s.clone());

    // =========================================================
    // "whether ... or not" complement
    // "I wonder whether she knows or not"
    // =========================================================
    lexicon.add_pattern_with_purpose("whe_vbase_whether_subj_vsg_or_not", vec![
        r(PronounSubj), r(VerbBase), r(Conjunction), r(PronounSubj), r(VerbSg), r(Conjunction), r(Adverb),
    ], s.clone());
    lexicon.add_pattern_with_purpose("whe_vpl_whether_subj_vpl_or_not", vec![
        r(PronounSubj), r(VerbPl), r(Conjunction), r(PronounSubj), r(VerbPl), r(Conjunction), r(Adverb),
    ], s.clone());

    // =========================================================
    // FRONTED "Whether ... or not, main clause"
    // "Whether he comes or not, we leave"
    // =========================================================
    lexicon.add_pattern_with_purpose("whe_front_subj_vsg_or_not_subj_vpl", vec![
        r(Conjunction), r(PronounSubj), r(VerbSg), r(Conjunction), r(Adverb), r(PronounSubj), r(VerbPl),
    ], s.clone());
    lexicon.add_pattern_with_purpose("whe_front_subj_vpl_or_not_subj_vpl", vec![
        r(Conjunction), r(PronounSubj), r(VerbPl), r(Conjunction), r(Adverb), r(PronounSubj), r(VerbPl),
    ], s.clone());
    lexicon.add_pattern_with_purpose("whe_front_subj_vsg_or_subj_vsg_subj_vpl", vec![
        r(Conjunction), r(PronounSubj), r(VerbSg), r(Conjunction), r(PronounSubj), r(VerbSg), r(PronounSubj), r(VerbPl),
    ], s.clone());

    // =========================================================
    // "depends on whether" — preposition + whether-clause
    // "It depends on whether they agree"
    // =========================================================
    lexicon.add_pattern_with_purpose("whe_depends_on_whether_subj_vpl", vec![
        r(PronounSubj), r(VerbSg), r(Preposition), r(Conjunction), r(PronounSubj), r(VerbPl),
    ], s.clone());
    lexicon.add_pattern_with_purpose("whe_depends_on_whether_subj_vsg", vec![
        r(PronounSubj), r(VerbSg), r(Preposition), r(Conjunction), r(PronounSubj), r(VerbSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("whe_vbase_whether_or_subj_vsg", vec![
        r(PronounSubj), r(VerbBase), r(Conjunction), r(PronounSubj), r(VerbSg), r(Conjunction), r(PronounSubj), r(VerbSg),
    ], s);
}
