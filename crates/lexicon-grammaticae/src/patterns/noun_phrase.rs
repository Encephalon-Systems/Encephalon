// patterns/noun_phrase.rs - the noun phrase, stated ONCE.
//
// Every systematic wave in this tree enumerates its noun phrases inline: a
// table of subject shapes, a table of object shapes, and a nested loop that
// writes out the cross product. `examples/probe_np_compression.rs` measured the
// cost — 104,165 patterns are 14,812 distinct constructions once a noun phrase
// counts as ONE constituent, a 7x factor. The engine was not describing 104k
// things; it was describing ~15k things once per realization of the noun
// phrases inside them.
//
// This module registers those realizations as composition sub-patterns, so a
// frame can say `Slot::sub(Category::NounPhrase)` and cover all of them.
//
// WHY THIS WAS NOT POSSIBLE BEFORE. The waves hand-pair each subject shape with
// the verb forms it licenses — a plural subject never gets VerbSg — because a
// composed subject was invisible to the matcher's agreement walk, so nothing
// downstream would have caught "the dogs sees the man". That is fixed
// (`Lexicon::flattenings` hands the walk the flattened analysis), which is what
// makes ONE frame able to replace a hand-paired cross product: the frame states
// the construction and the walk filters the number mismatches.
//
// SINGULAR AND PLURAL ARE NOT SEPARATED HERE, deliberately. Splitting them into
// two categories would put the agreement decision back into the authoring,
// which is the enumeration this exists to remove.

use crate::lexicon::{Category, Lexicon, Slot, WordType};
use super::r;

/// The noun-phrase shapes the pattern modules actually enumerate.
///
/// Ordered longest-first so a composed match prefers the maximal reading: with
/// "the big dog", trying `[Det, Adj, NounSg]` before `[Det, NounSg]` means the
/// adjective is analysed as part of the phrase rather than left for the frame
/// to explain.
pub fn shapes() -> Vec<(&'static str, Vec<Slot>)> {
    use WordType::*;
    vec![
        // possessives: "the dog's big house", "the dog's owner"
        ("np_poss_adj_noun", vec![r(Determiner), r(NounSg), r(Apostrophe), r(Adjective), r(NounSg)]),
        ("np_poss_noun", vec![r(Determiner), r(NounSg), r(Apostrophe), r(NounSg)]),
        // stacked modifiers
        ("np_det_adj2_sg", vec![r(Determiner), r(Adjective), r(Adjective), r(NounSg)]),
        ("np_det_adj2_pl", vec![r(Determiner), r(Adjective), r(Adjective), r(NounPl)]),
        ("np_adj2_pl", vec![r(Adjective), r(Adjective), r(NounPl)]),
        // numerals and ordinals
        ("np_det_ord_sg", vec![r(Determiner), r(Ordinal), r(NounSg)]),
        ("np_det_num_pl", vec![r(Determiner), r(Number), r(NounPl)]),
        ("np_num_pl", vec![r(Number), r(NounPl)]),
        // the ordinary cases
        ("np_det_adj_sg", vec![r(Determiner), r(Adjective), r(NounSg)]),
        ("np_det_adj_pl", vec![r(Determiner), r(Adjective), r(NounPl)]),
        ("np_det_sg", vec![r(Determiner), r(NounSg)]),
        ("np_det_pl", vec![r(Determiner), r(NounPl)]),
        ("np_adj_pl", vec![r(Adjective), r(NounPl)]),
        // bare heads
        ("np_proper2", vec![r(ProperNoun), r(ProperNoun)]),
        ("np_proper", vec![r(ProperNoun)]),
        ("np_pron", vec![r(PronounSubj)]),
        ("np_bare_pl", vec![r(NounPl)]),
        ("np_bare_sg", vec![r(NounSg)]),
    ]
}

pub fn load(lexicon: &mut Lexicon) {
    for (name, slots) in shapes() {
        lexicon.add_subpattern(Category::NounPhrase, name, slots);
    }
}
