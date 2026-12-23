// lexicon/nouns/mod.rs - Noun module

pub mod animacy;
mod homograph_nouns;
mod rules;
mod sublexicon;

use super::{Lexicon, WordType};
use rules::{apply_plural_rules, load_irregular_plurals};
use sublexicon::load_sublexicon;

pub use rules::detect_noun_form;
pub use rules::{correct_double_plural, is_invalid_s_plural};
pub use rules::{takes_no_regular_plural, is_mass_noun, is_invariant_noun, irregular_singular_of, irregular_plural_of, is_irregular_plural, make_plural, uncountable_singular_of};

pub fn load_nouns(lexicon: &mut Lexicon) {
    // Step 1: load singular base forms from all domain sublexicons
    load_sublexicon(lexicon);

    // Step 1.5: fill tagging gaps from the noun thesaurus. Every noun the
    // dictionary defines should be taggable as a noun, so the two lists can't
    // drift. A headword that lacks any noun reading gets a NounSg — which also
    // rescues nouns that were only present as a (spurious) verb, e.g. "tuxedo"
    // and "chisel", previously definable yet untaggable as nouns.
    load_thesaurus_gap_nouns(lexicon);

    // Step 1.6: add noun readings for ~200 common verb/noun homographs the
    // lexicon had as verb-only ("the attack", "a challenge", "his experience").
    homograph_nouns::load(lexicon);

    // Step 1.7: derive animacy for thesaurus-only nouns from their definitions
    // ("voice", "stone", "job" never pass through a sublexicon's tagging).
    // Runs after the sublexicons so their authoritative Animate tags win.
    tag_thesaurus_animacy();

    // Step 2: load irregular plurals (men, children, etc.)
    load_irregular_plurals(lexicon);

    // Step 3: generate regular plurals from all known singulars
    apply_plural_rules(lexicon);

    let sg_count = lexicon.list_words_by_type(&WordType::NounSg).len();
    let pl_count = lexicon.list_words_by_type(&WordType::NounPl).len();
    let (animate, inanimate) = animacy::counts();
    println!("✓ Nouns loaded ({} sg, {} pl)", sg_count, pl_count);
    println!("   ✓ Animacy tags: {} animate, {} inanimate", animate, inanimate);
}

/// Register a `NounSg` for every noun-thesaurus headword that has no noun
/// reading yet. Skips multi-word and non-alphabetic keys (the tagger works on
/// single lowercase tokens). A word that already tags as NounSg/NounPl is left
/// alone; one known only as another part of speech (a spurious verb, say) gains
/// its missing noun reading rather than being skipped, since every noun-
/// thesaurus headword is by definition a noun.
fn load_thesaurus_gap_nouns(lexicon: &mut Lexicon) {
    // `concrete.rs` nouns join only where the lexicon knows the word solely
    // as a VERB (sphere). Taken whole, that file would also give irregular
    // plurals a SINGULAR reading (they load later) and the colour words a
    // noun reading that changes how a red ball is tagged. Restricted
    // like this it touches seven: sphere, cube, pyramid, octagon, curve,
    // eclipse, sword.
    let verb_only = |w: &str| {
        lexicon.get_types(w).is_some_and(|ts| {
            !ts.is_empty()
                && ts.iter().all(|t| matches!(t, WordType::VerbBase | WordType::VerbPl | WordType::VerbSg | WordType::VerbPast | WordType::VerbIng))
        })
    };
    // Also a word the lexicon does not know at all (arc), and one known only
    // as an ADJECTIVE that is not a colour: metal, plastic, oval, rainbow
    // tagged adjective-only, so "Plastic is cheap." and "made of plastic"
    // rejected. Colours stay excluded, for the reason above.
    let unknown = |w: &str| lexicon.get_types(w).is_none_or(|ts| ts.is_empty());
    let adjective_only = |w: &str| {
        lexicon.get_types(w).is_some_and(|ts| !ts.is_empty() && ts.iter().all(|t| *t == WordType::Adjective))
            && crate::lexicon::semantics::get_semantic_field(w) != crate::lexicon::semantics::SemanticField::Color
    };
    let concrete: Vec<&str> = crate::lexicon::thesaurus::concrete_noun_headwords()
        .into_iter()
        .filter(|w| (verb_only(w) || unknown(w) || adjective_only(w))
            && !rules::is_irregular_plural(w) && !rules::takes_no_regular_plural(w))
        .collect();
    let headwords = crate::lexicon::thesaurus::noun_headwords().into_iter().chain(concrete);
    for word in headwords {
        if !word.bytes().all(|b| b.is_ascii_lowercase()) {
            continue; // multi-word ("frying pan") or hyphenated → not one token
        }
        if lexicon.has_type(word, &WordType::NounSg) || lexicon.has_type(word, &WordType::NounPl) {
            continue; // already taggable as a noun
        }
        lexicon.add_word(word, WordType::NounSg);
    }
}

/// Tag the animacy of thesaurus nouns the semantic checker cannot otherwise
/// resolve, deriving it from their definition text: a definition that
/// describes a living being ("a person who repairs wooden structures") marks
/// the word animate, anything else — things, places, concepts — inanimate.
///
/// Strictly a gap-filler: any word the checker already has an opinion on
/// (sublexicon registry tag, semantic-field map, WordNet taxonomy) is skipped,
/// because the registry is consulted first at check time and a heuristic tag
/// would shadow the stronger signal in both directions — "chair" (a known
/// artifact whose definition mentions "a seat for one person") must not turn
/// animate, and a species defined without a marker word must not turn
/// inanimate. For the true blanks this fills ("voice", "stone", "job"), a
/// falsely animate tag merely draws no opinion, so the marker list leans
/// generous.
fn tag_thesaurus_animacy() {
    use crate::lexicon::semantics::has_animacy_opinion;
    const ANIMATE_MARKERS: &[&str] = &[
        "person", "people", "someone", "somebody", "human", "animal",
        "creature", "being", "mammal", "bird", "fish", "insect", "reptile",
        "rodent", "primate", "deity", "spirit", "monarch", "ruler",
        "officer", "official", "member", "leader", "worker", "professional",
        "expert", "specialist", " who ", " man ", " woman ", " child",
    ];
    for (word, def) in crate::lexicon::thesaurus::noun_definitions() {
        if !word.bytes().all(|b| b.is_ascii_lowercase()) {
            continue; // multi-word / hyphenated → never a subject head token
        }
        if has_animacy_opinion(word) {
            continue; // a real signal exists — never shadow it
        }
        let d = def.to_lowercase();
        let a = if ANIMATE_MARKERS.iter().any(|m| d.contains(m)) {
            animacy::Animacy::Animate
        } else {
            animacy::Animacy::Inanimate
        };
        animacy::tag(word, a);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lexicon::Lexicon;

    #[test]
    fn every_thesaurus_noun_is_taggable() {
        // Drift guard for the dictionary ↔ tagger boundary: a noun the thesaurus
        // defines must be taggable as a noun. Single-token headwords only (the
        // tagger works on single lowercase tokens).
        let mut lex = Lexicon::new();
        lex.load_all();
        for word in crate::lexicon::thesaurus::noun_headwords() {
            if !word.bytes().all(|b| b.is_ascii_lowercase()) {
                continue;
            }
            assert!(
                lex.has_type(word, &WordType::NounSg) || lex.has_type(word, &WordType::NounPl),
                "thesaurus noun '{}' is not taggable as a noun (drift!)",
                word
            );
        }
    }
}