// patterns/purpose_final_infinitive.rs - clause-final purpose infinitive after a
// full predicate. "He left early to catch the train", "She studies hard to pass",
// "They saved money to buy a house".
//
// Tagging notes: "to" → Preposition, the purpose verb → VerbBase. Distinct from the
// existing purpose_infinitive module, which handles fronted/"in order to" cases; here
// the infinitive trails an adverbial-modified main clause. COMPLETE SENTENCES.

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    let s = PatternPurpose::Sentence;
    use WordType::*;

    // "SUBJ VERBpast ADV to VERB OBJECT"
    lexicon.add_pattern_with_purpose("purpfin_vpast_adv_to_vbase_det_noun", vec![
        r(PronounSubj), r(VerbPast), r(Adverb), r(Preposition), r(VerbBase), r(Determiner), r(NounSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("purpfin_vsg_adv_to_vbase_det_noun", vec![
        r(PronounSubj), r(VerbSg), r(Adverb), r(Preposition), r(VerbBase), r(Determiner), r(NounSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("purpfin_vpl_adv_to_vbase_det_noun", vec![
        r(PronounSubj), r(VerbPl), r(Adverb), r(Preposition), r(VerbBase), r(Determiner), r(NounSg),
    ], s.clone());

    // "SUBJ VERBpast ADV to VERB"
    lexicon.add_pattern_with_purpose("purpfin_vpast_adv_to_vbase", vec![
        r(PronounSubj), r(VerbPast), r(Adverb), r(Preposition), r(VerbBase),
    ], s.clone());
    lexicon.add_pattern_with_purpose("purpfin_vsg_adv_to_vbase", vec![
        r(PronounSubj), r(VerbSg), r(Adverb), r(Preposition), r(VerbBase),
    ], s.clone());

    // "SUBJ VERBpast OBJECT to VERB OBJECT"
    lexicon.add_pattern_with_purpose("purpfin_vpast_obj_to_vbase_det_noun", vec![
        r(PronounSubj), r(VerbPast), r(Determiner), r(NounSg), r(Preposition), r(VerbBase), r(Determiner), r(NounSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("purpfin_vpast_noun_to_vbase_det_noun", vec![
        r(PronounSubj), r(VerbPast), r(NounSg), r(Preposition), r(VerbBase), r(Determiner), r(NounSg),
    ], s.clone());

    // det+noun subject
    lexicon.add_pattern_with_purpose("purpfin_detnoun_vpast_adv_to_vbase", vec![
        r(Determiner), r(NounSg), r(VerbPast), r(Adverb), r(Preposition), r(VerbBase),
    ], s.clone());
    lexicon.add_pattern_with_purpose("purpfin_detnoun_vpast_obj_to_vbase_obj", vec![
        r(Determiner), r(NounSg), r(VerbPast), r(Determiner), r(NounSg), r(Preposition), r(VerbBase), r(Determiner), r(NounSg),
    ], s.clone());

    // "SUBJ VERBpast PP to VERB" ("He went to town to buy bread")
    lexicon.add_pattern_with_purpose("purpfin_vpast_pp_to_vbase_noun", vec![
        r(PronounSubj), r(VerbPast), r(Preposition), r(NounSg), r(Preposition), r(VerbBase), r(NounSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("purpfin_vpast_to_vbase_pronobj", vec![
        r(PronounSubj), r(VerbPast), r(Adverb), r(Preposition), r(VerbBase), r(PronounObj),
    ], s.clone());

    // negative-purpose "so as not to" stays elsewhere; here adverbial "just to"
    lexicon.add_pattern_with_purpose("purpfin_vpast_to_vbase_adv", vec![
        r(PronounSubj), r(VerbPast), r(Preposition), r(VerbBase), r(Adverb),
    ], s.clone());
    lexicon.add_pattern_with_purpose("purpfin_vpast_obj_to_vbase", vec![
        r(PronounSubj), r(VerbPast), r(Determiner), r(NounSg), r(Preposition), r(VerbBase),
    ], s.clone());
    lexicon.add_pattern_with_purpose("purpfin_vpl_adv_to_vbase_det_noun", vec![
        r(PronounSubj), r(VerbPl), r(Adverb), r(Preposition), r(VerbBase), r(Determiner), r(NounSg),
    ], s);
}
