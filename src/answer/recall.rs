// src/answer/recall.rs - The conversational face of src/memory.
//
// Turns that TEACH, QUERY or FORGET a long-term fact are handled here; anything
// else falls through to the ordinary pipeline untouched.
//
// Every route below requires an EXPLICIT memory cue — "remember that ...",
// "what do you know about ...", "forget ...", "my name is ...".
//
// Ordinary statements can teach too, but that route is NOT here: it lives in
// `answer::learn_from_statement`, which reuses this module's `parse_fact` and
// `store_and_report` and then applies gates this module has no business
// knowing about (the grammar verdict and the semantic checker's veto). The
// concerns that once argued against implicit learning are what those gates
// answer: a first-person remark is left to the reflective route, a pronoun
// subject is refused so no passing remark becomes a permanent belief, and
// every acknowledgement names the fact stored, so what is remembered stays
// legible to the user.

use crate::memory::{Fact, Learned, LongTermMemory, Relation};

/// Strip a leading politeness/command wrapper, returning the payload.
fn after<'a>(s: &'a str, prefixes: &[&str]) -> Option<&'a str> {
    for p in prefixes {
        if let Some(rest) = s.strip_prefix(p) {
            return Some(rest.trim().trim_end_matches(['.', '!', '?']).trim());
        }
    }
    None
}

/// Drop a leading article, so "a gizmo" is stored as the concept `gizmo`.
///
/// Without this a taught fact is filed under a subject nobody ever asks about:
/// "remember that a gizmo is a dog" would store "a gizmo", and the later
/// question "is a gizmo an animal?" — which resolves to the bare concept —
/// would miss it entirely, so the fact could be taught and never used.
fn bare(s: &str) -> &str {
    for a in ["a ", "an ", "the "] {
        if let Some(rest) = s.strip_prefix(a) {
            return rest.trim();
        }
    }
    s.trim()
}

/// "<X>'s name is <Y>" -> X has_name Y.
///
/// Without this the generic " is " form fires first and stores the whole
/// possessive phrase as the subject — "my mother's name" has_property
/// "jovetta" — which is both the wrong shape and unreachable, since nobody
/// asks about "my mother's name" as an entity. The natural fact is about the
/// PERSON, so the possessor becomes the subject and the relation is HasName.
fn parse_possessive_name(claim: &str, original: &str) -> Option<Fact> {
    let at = claim.find("'s name is ").or_else(|| claim.find("s' name is "))?;
    let possessor = claim[..at].trim();
    if possessor.is_empty() {
        return None;
    }
    // Recover the name's original capitalisation from the untouched input.
    let lower_name = claim[at + "'s name is ".len()..].trim();
    let name = original
        .to_lowercase()
        .find(lower_name)
        .map(|i| original[i..i + lower_name.len()].trim())
        .unwrap_or(lower_name);
    (!name.is_empty()).then(|| Fact::naming(possessor, name))
}

/// Store `fact` and describe what happened, mentioning a clash before
/// overwriting so a correction is visible rather than silent.
///
/// Shared by the explicit "remember that ..." route and the implicit learning
/// that picks facts out of ordinary statements, so both report a teach the same
/// way — the user should not have to tell which route they hit.
pub(super) fn store_and_report(memory: &mut LongTermMemory, fact: Fact) -> String {
    let clash = memory.conflict(&fact).map(|f| f.object.clone());
    match memory.remember(fact.clone()) {
        Learned::AlreadyKnown => format!("I already knew that {}.", fact.to_sentence()),
        Learned::Updated(old) => match clash {
            Some(_) => format!(
                "Noted — I had {} as {}, and I've updated it to {}.",
                old.subject, old.object, fact.object
            ),
            None => format!("Noted: {}.", fact.to_sentence()),
        },
        Learned::Stored => format!("Noted: {}.", fact.to_sentence()),
    }
}

pub(super) fn parse_fact(claim: &str) -> Option<Fact> {
    // Longest patterns first, so "is a" is not shadowed by "is".
    const FORMS: &[(&str, Relation)] = &[
        (" is part of ", Relation::PartOf),
        (" is named ", Relation::HasName),
        (" is an ", Relation::IsA),
        (" is a ", Relation::IsA),
        (" dislikes ", Relation::Dislikes),
        (" likes ", Relation::Likes),
        (" is ", Relation::HasProperty),
        // Plural generics — "dogs are animals" is how people most naturally
        // state a general fact, and without these the parser rejected the
        // sentence outright, explicit "remember that ..." included.
        (" are part of ", Relation::PartOf),
        (" are ", Relation::IsA),
    ];
    for (marker, relation) in FORMS {
        if let Some(at) = claim.find(marker) {
            let subject = bare(claim[..at].trim());
            let object = bare(claim[at + marker.len()..].trim());
            if subject.is_empty() || object.is_empty() {
                continue;
            }
            // Facts are held about singular concepts, so the reasoner can chain
            // them: stored as "dogs is-a animals", "is a gizmo an animal?" would
            // never connect.
            if *marker == " are " || *marker == " are part of " {
                let subject = singular(subject);
                // With a plural subject there is no article to tell "are dogs"
                // (a kind) from "are friendly" (a property) — the object's own
                // plurality is the only signal available.
                return Some(if *marker == " are " && !looks_plural(object) {
                    Fact::new(&subject, Relation::HasProperty, object)
                } else {
                    Fact::new(&subject, relation.clone(), &singular(object))
                });
            }
            return Some(Fact::new(subject, relation.clone(), object));
        }
    }
    None
}

/// Whether a word looks like a plural noun, the only cue available for telling
/// a kind from a property after "are". Deliberately crude — it only has to
/// separate "dogs" from "friendly", and the -ss/-us endings are the common
/// false friends ("glass", "famous").
fn looks_plural(word: &str) -> bool {
    let w = word.trim();
    w.ends_with('s') && !w.ends_with("ss") && !w.ends_with("us") && w.len() > 2
}

/// Singular form of a plural noun phrase, leaving anything else untouched.
fn singular(phrase: &str) -> String {
    let p = phrase.trim();
    if !looks_plural(p) {
        return p.to_string();
    }
    if let Some(stem) = p.strip_suffix("ies") {
        return format!("{stem}y");
    }
    // "boxes"/"dishes" lose "es"; "dogs" loses "s". Only strip "es" after a
    // sibilant, or "houses" would become "hous".
    if let Some(stem) = p.strip_suffix("es") {
        if stem.ends_with(['s', 'x', 'z']) || stem.ends_with("ch") || stem.ends_with("sh") {
            return stem.to_string();
        }
    }
    p.strip_suffix('s').unwrap_or(p).to_string()
}

/// Handle a memory turn, or return None to let the normal pipeline run.
pub fn respond(memory: &mut LongTermMemory, lower: &str) -> Option<String> {
    respond_with_original(memory, lower, lower)
}

/// As [`respond`], but with the caller's UNTOUCHED input alongside the
/// normalised form, so a stored name keeps its capitalisation.
pub fn respond_with_original(
    memory: &mut LongTermMemory,
    lower: &str,
    original: &str,
) -> Option<String> {
    let s = lower.trim().trim_end_matches(['.', '!', '?']).trim();

    // ---- teach ------------------------------------------------------------
    if let Some(claim) = after(s, &["remember that ", "remember ", "please remember that "]) {
        let fact = parse_possessive_name(claim, original).or_else(|| parse_fact(claim));
        let Some(fact) = fact else {
            return Some(
                "I can remember things like \"remember that a dog is an animal\" — \
                 I need a subject and something said about it."
                    .to_string(),
            );
        };
        return Some(store_and_report(memory, fact));
    }

    // "my name is X" is common enough to deserve its own route.
    if let Some(name) = after(s, &["my name is ", "i am called ", "call me "]) {
        if !name.is_empty() {
            // Recover the original capitalisation of the name.
            let display = original
                .to_lowercase()
                .find(name)
                .map(|i| original[i..i + name.len()].trim())
                .unwrap_or(name);
            let fact = Fact::naming("user", display);
            let previous = memory.conflict(&fact).map(|f| f.object.clone());
            memory.remember(fact);
            return Some(match previous {
                Some(old) => format!("I'll remember that — I had you as {old}."),
                None => format!("Nice to meet you, {display}. I'll remember that."),
            });
        }
    }

    // ---- query ------------------------------------------------------------
    if let Some(subject) = after(
        s,
        &[
            "what do you know about ",
            "what do you remember about ",
            "tell me what you know about ",
        ],
    ) {
        // Same normalisation as teaching, or a fact stored bare could never be
        // queried back with its article.
        let subject = bare(subject);
        let facts = memory.recall(subject);
        if facts.is_empty() {
            return Some(format!("I don't know anything about {subject} yet."));
        }
        let listed: Vec<String> = facts.iter().take(5).map(|f| f.to_sentence()).collect();
        return Some(format!("Here's what I remember: {}.", listed.join("; ")));
    }

    // "what is <X>'s name" — the query side of the possessive teach route.
    if let Some(rest) = after(s, &["what is ", "what's ", "whats "]) {
        if let Some(at) = rest.find("'s name").or_else(|| rest.find("s' name")) {
            let possessor = rest[..at].trim();
            if !possessor.is_empty() && possessor != "my" {
                return Some(match memory.recall_one(possessor, &Relation::HasName) {
                    Some(f) => format!("{}'s name is {}.", possessor, f.object),
                    None => format!("I don't know {possessor}'s name yet."),
                });
            }
        }
    }

    if matches!(s, "what is my name" | "do you know my name" | "who am i") {
        return Some(match memory.recall_one("user", &Relation::HasName) {
            Some(f) => format!("You're {}.", f.object),
            None => "I don't know your name yet — tell me and I'll remember.".to_string(),
        });
    }

    // ---- forget -----------------------------------------------------------
    if let Some(subject) = after(s, &["forget about ", "forget everything about ", "forget "]) {
        let subject = bare(subject);
        let n = memory.forget(subject);
        return Some(if n == 0 {
            format!("I had nothing stored about {subject}.")
        } else {
            format!("Forgotten — I dropped {n} thing(s) I knew about {subject}.")
        });
    }

    None
}
