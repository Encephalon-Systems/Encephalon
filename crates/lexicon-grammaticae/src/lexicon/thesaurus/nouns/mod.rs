// src/lexicon/thesaurus/nouns/mod.rs - Noun dictionary/thesaurus data.
//
// General high-frequency nouns live in `general()` below. More specialized
// vocabulary is organized as a taxonomic tree of submodules (living_things,
// inanimate) whose entries() are concatenated here.

use crate::lexicon::thesaurus::WordSense;

mod general;
mod living_things;
mod inanimate;
mod health;
mod body;
mod transport;
mod occupations;
mod tools;
mod buildings;
mod household;
mod music;
mod sports;
mod commerce;
mod law_government;
mod education;
mod technology;
mod clothing;
mod furniture;
mod animals;
mod food;
mod nature;
mod objects;
mod places;
mod abstractions;
mod people;
mod history;
mod diseases;

pub(super) fn entries() -> Vec<(&'static str, WordSense)> {
    let mut v = general::entries();
    v.extend(living_things::entries());
    v.extend(inanimate::entries());
    v.extend(health::entries());
    v.extend(diseases::entries());
    v.extend(body::entries());
    v.extend(transport::entries());
    v.extend(occupations::entries());
    v.extend(tools::entries());
    v.extend(buildings::entries());
    v.extend(household::entries());
    v.extend(music::entries());
    v.extend(sports::entries());
    v.extend(commerce::entries());
    v.extend(law_government::entries());
    v.extend(education::entries());
    v.extend(technology::entries());
    v.extend(clothing::entries());
    v.extend(furniture::entries());
    v.extend(animals::entries());
    v.extend(food::entries());
    v.extend(nature::entries());
    v.extend(objects::entries());
    v.extend(places::entries());
    v.extend(abstractions::entries());
    v.extend(people::entries());
    v.extend(history::entries());
    v
}

/// Every headword in the noun thesaurus, in load order. Used by the POS noun
/// loader to fill tagging gaps: a noun the dictionary defines should also be
/// taggable as a noun, with no second word list to maintain.
pub(crate) fn headwords() -> Vec<&'static str> {
    entries().into_iter().map(|(w, _)| w).collect()
}

/// (headword, definition) for every authored noun sense. The definition text
/// is a usable animacy signal ("a person who ...", "a small domesticated ...")
/// for nouns that live only in the thesaurus and so never pass through a
/// sublexicon's animacy tagging ("voice", "stone", "job").
pub(crate) fn definitions() -> Vec<(&'static str, String)> {
    entries()
        .into_iter()
        .filter_map(|(w, s)| s.definition.map(|d| (w, d)))
        .collect()
}

/// The taxonomic category of a noun-thesaurus domain module. This is the
/// thesaurus's own vocabulary; `semantics` translates it into a `SemanticField`.
/// It exists so the semantic-field map can be *derived* from the thesaurus tree
/// instead of hand-mirrored, which is what keeps the two from drifting apart.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum NounCategory {
    Animal,
    Plant,
    Human,
    Tool,
    Building,
    Artifact,
    Clothing,
    Body,
    Food,
}

/// Every noun that lives in a *single-category* domain module, paired with that
/// category. Heterogeneous modules (general, transport, music, commerce, law,
/// education, technology, sports, health, chemistry, geology) are intentionally
/// excluded — their entries mix fields, so they stay in the hand-curated map.
///
/// Because this is computed from the same `entries()` the dictionary serves, a
/// noun added to any of these modules is classified automatically: there is no
/// second list to update.
pub(crate) fn categorized_nouns() -> Vec<(&'static str, NounCategory)> {
    use NounCategory::*;
    let mut v: Vec<(&'static str, NounCategory)> = Vec::new();
    let mut push = |entries: Vec<(&'static str, WordSense)>, cat: NounCategory| {
        v.extend(entries.into_iter().map(|(w, _)| (w, cat)));
    };
    push(occupations::entries(), Human);
    push(people::entries(), Human);
    push(tools::entries(), Tool);
    push(buildings::entries(), Building);
    push(household::entries(), Artifact);
    push(furniture::entries(), Artifact);
    push(clothing::entries(), Clothing);
    push(body::entries(), Body);
    // food.rs is a single-domain module: every entry is a food or drink. The
    // beverages within it are re-classified to SemanticField::Liquid by the
    // hand-curated override layer in `semantics`, so "drink" can require a
    // liquid while "eat" accepts both.
    push(food::entries(), Food);
    drop(push);
    v.extend(living_things::categorized_nouns());
    v
}
