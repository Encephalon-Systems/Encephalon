// src/lexicon/verbs/transitivity.rs
// Strictly intransitive verbs: verbs that do not take a direct object.
//
// Each entry maps a verb to the preposition that typically introduces its
// complement ("smile" -> "at", as in "smiles at the cat"), or `None` when the
// verb simply cannot take any object at all ("sleep").
//
// This list is deliberately curated and conservative: it contains verbs that
// are (almost) never genuinely transitive, so flagging "<verb> + direct object"
// is safe. Ambitransitive verbs like "run" ("run a company") or "walk"
// ("walk the dog") are intentionally excluded to avoid false positives.

use std::collections::HashMap;
use once_cell::sync::Lazy;
use super::rules::{make_s_form, make_ed_form, make_ing_form};

// (base form, optional introducing preposition, extra irregular surface forms)
const INTRANSITIVE: &[(&str, Option<&str>, &[&str])] = &[
    // Gaze / facial-expression verbs -> "at"
    ("smile", Some("at"), &[]),
    ("laugh", Some("at"), &[]),
    ("stare", Some("at"), &[]),
    ("gaze", Some("at"), &[]),
    ("glance", Some("at"), &[]),
    ("glare", Some("at"), &[]),
    ("grin", Some("at"), &[]),
    ("wink", Some("at"), &[]),
    ("frown", Some("at"), &[]),
    ("arrive", Some("at"), &[]),
    // Communication / relation -> "to"
    ("listen", Some("to"), &[]),
    ("reply", Some("to"), &[]),
    ("respond", Some("to"), &[]),
    ("belong", Some("to"), &[]),
    ("object", Some("to"), &[]),
    ("refer", Some("to"), &[]),
    ("speak", Some("to"), &["spoke", "spoken"]),
    // Accord / discord -> "with"
    ("agree", Some("with"), &[]),
    ("argue", Some("with"), &[]),
    ("cope", Some("with"), &[]),
    // Reliance / focus -> "on"
    ("rely", Some("on"), &[]),
    ("depend", Some("on"), &[]),
    ("insist", Some("on"), &[]),
    ("concentrate", Some("on"), &[]),
    ("comment", Some("on"), &[]),
    // Desire / appeal -> "for"
    ("wait", Some("for"), &[]),
    ("hope", Some("for"), &[]),
    ("apologize", Some("for"), &[]),
    // Pure intransitives: no object of any kind
    ("sleep", None, &["slept"]),
    ("snore", None, &[]),
    ("yawn", None, &[]),
    ("sneeze", None, &[]),
    ("cough", None, &[]),
    ("faint", None, &[]),
    ("blink", None, &[]),
    ("shiver", None, &[]),
    ("tremble", None, &[]),
    ("sigh", None, &[]),
    ("weep", None, &["wept"]),
    ("sob", None, &[]),
    ("exist", None, &[]),
    ("vanish", None, &[]),
    ("disappear", None, &[]),
];

/// Map of every inflected surface form -> introducing preposition (if any).
static INTRANSITIVE_FORMS: Lazy<HashMap<String, Option<&'static str>>> = Lazy::new(|| {
    let mut m = HashMap::new();
    for (base, prep, irregulars) in INTRANSITIVE {
        let base = *base;
        m.insert(base.to_string(), *prep);
        m.insert(make_s_form(base), *prep);
        m.insert(make_ed_form(base), *prep);
        m.insert(make_ing_form(base), *prep);
        for f in *irregulars {
            m.insert(f.to_string(), *prep);
        }
    }
    m
});

/// If `verb` (in any inflected form) is a strictly intransitive verb, returns
/// `Some(prep)`, where `prep` is the preposition that typically introduces its
/// complement, or `None` if the verb cannot take any object. Returns the outer
/// `None` when the verb is not in the intransitive set.
pub fn intransitive_prep(verb: &str) -> Option<Option<&'static str>> {
    INTRANSITIVE_FORMS.get(&verb.to_lowercase()).copied()
}
