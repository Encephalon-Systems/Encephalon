// src/answer/recall.rs - The conversational face of src/memory.
//
// Turns that TEACH, QUERY or FORGET a long-term fact are handled here; anything
// else falls through to the ordinary pipeline untouched.
//
// A deliberate design choice: every route below requires an EXPLICIT memory
// cue — "remember that ...", "what do you know about ...", "forget ...", "my
// name is ...". Lexi does not quietly harvest facts from ordinary statements.
// Silently storing whatever someone says would make the store unpredictable
// (every passing remark becomes a permanent belief) and would collide with the
// reflective-follow-up route, which already has a claim on first-person
// statements. Explicit cues keep what is remembered legible to the user.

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

/// Parse "X is a Y" / "X is Y" / "X likes Y" into a fact.
fn parse_fact(claim: &str) -> Option<Fact> {
    // Longest patterns first, so "is a" is not shadowed by "is".
    const FORMS: &[(&str, Relation)] = &[
        (" is part of ", Relation::PartOf),
        (" is named ", Relation::HasName),
        (" is an ", Relation::IsA),
        (" is a ", Relation::IsA),
        (" dislikes ", Relation::Dislikes),
        (" likes ", Relation::Likes),
        (" is ", Relation::HasProperty),
    ];
    for (marker, relation) in FORMS {
        if let Some(at) = claim.find(marker) {
            let subject = bare(claim[..at].trim());
            let object = bare(claim[at + marker.len()..].trim());
            if !subject.is_empty() && !object.is_empty() {
                return Some(Fact::new(subject, relation.clone(), object));
            }
        }
    }
    None
}

/// Handle a memory turn, or return None to let the normal pipeline run.
pub fn respond(memory: &mut LongTermMemory, lower: &str) -> Option<String> {
    let s = lower.trim().trim_end_matches(['.', '!', '?']).trim();

    // ---- teach ------------------------------------------------------------
    if let Some(claim) = after(s, &["remember that ", "remember ", "please remember that "]) {
        let Some(fact) = parse_fact(claim) else {
            return Some(
                "I can remember things like \"remember that a dog is an animal\" — \
                 I need a subject and something said about it."
                    .to_string(),
            );
        };
        // Mention a clash before overwriting, so a correction is visible rather
        // than silent.
        let clash = memory.conflict(&fact).map(|f| f.object.clone());
        return Some(match memory.remember(fact.clone()) {
            Learned::AlreadyKnown => format!("I already knew that {}.", fact.to_sentence()),
            Learned::Updated(old) => match clash {
                Some(_) => format!(
                    "Noted — I had {} as {}, and I've updated it to {}.",
                    old.subject, old.object, fact.object
                ),
                None => format!("Noted: {}.", fact.to_sentence()),
            },
            Learned::Stored => format!("Noted: {}.", fact.to_sentence()),
        });
    }

    // "my name is X" is common enough to deserve its own route.
    if let Some(name) = after(s, &["my name is ", "i am called ", "call me "]) {
        if !name.is_empty() {
            let fact = Fact::new("user", Relation::HasName, name);
            let previous = memory.conflict(&fact).map(|f| f.object.clone());
            memory.remember(fact);
            return Some(match previous {
                Some(old) => format!("I'll remember that — I had you as {old}."),
                None => format!("Nice to meet you, {name}. I'll remember that."),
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
