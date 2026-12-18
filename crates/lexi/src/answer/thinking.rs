// src/answer/thinking.rs - Conversational access to reasoning and planning.
//
// recall.rs gave Lexi a voice for MEMORY (remember / what do you know / forget).
// This gives it one for the other two: questions that need an inference, a
// traversal of the concept graph, or a plan.
//
// Every reply here states its GROUNDS, not just its conclusion. "Yes — gizmo is
// a dog, which is an animal" is worth far more than "yes": it is checkable, and
// when the taxonomy is wrong it shows exactly where. That is the whole reason
// src/reasoning carries derivations, and it would be wasted if the
// conversational layer threw them away.
//
// UNKNOWN IS SAID OUT LOUD. The reasoner distinguishes "contradicted" from "not
// known", and so does the phrasing here — "I don't know either way" rather than
// a bare no. Collapsing the two at the last step would undo the care taken to
// keep the verdict three-valued.

use super::mind::Mind;
use lexicon_grammaticae::lexicon::{irregular_singular_of, plural_form};
use crate::planning::knowledge::plan_to_settle;
use super::{after, bare};

/// Candidate singulars for a possibly-plural word, most likely first.
///
/// Only the REGULAR rules; irregulars come from the lexicon's own table.
fn regular_singulars(w: &str) -> Vec<String> {
    let mut out = Vec::new();
    if let Some(stem) = w.strip_suffix("ies") {
        out.push(format!("{stem}y"));
    }
    // "oes" too: tomatoes, potatoes, heroes (graph-checked, so "shoes"
    // still falls through to "shoe").
    for suffix in ["ses", "xes", "zes", "ches", "shes", "oes"] {
        if let Some(stem) = w.strip_suffix(suffix) {
            out.push(format!("{stem}{}", &suffix[..suffix.len() - 2]));
        }
    }
    if let Some(stem) = w.strip_suffix('s') {
        if !stem.is_empty() {
            out.push(stem.to_string());
        }
    }
    out
}

/// The form of a word the concept graph actually files things under.
///
/// The taxonomy stores singulars ("dog", not "dogs"), so a plural question has
/// to be mapped before it can be looked up — otherwise "are dogs animals?"
/// misses a concept the engine plainly has.
///
/// Candidates are TRIED AGAINST THE GRAPH rather than applied blindly, because
/// naive de-pluralisation mangles ordinary words: "gas" would become "ga" and
/// "lens" would become "len". The word as given wins if the graph knows it, so
/// a singular is never damaged, and the fallback only strips an "s" when the
/// word actually ends in one — which keeps concepts the graph has not heard of
/// (a plural the user just taught) working too.
fn concept_form(mind: &Mind, w: &str) -> String {
    let w = bare(w).trim().to_lowercase();
    if w.is_empty() || mind.graph().knows(&w) {
        return w;
    }
    if let Some(sg) = irregular_singular_of(&w) {
        if mind.graph().knows(sg) {
            return sg.to_string();
        }
    }
    let candidates = regular_singulars(&w);
    for c in &candidates {
        if mind.graph().knows(c) {
            return c.clone();
        }
    }
    // Nothing is known either way. Return the word AS TYPED rather than a
    // guessed singular: a de-pluralised form is never likelier to be right than
    // what the user wrote, and guessing here is exactly what turns "gas" into
    // "ga". The verdict is Unknown in this branch regardless, so a guess could
    // only add a way to be wrong. (The irregular table is safe, being an
    // explicit list, so it still applies.)
    irregular_singular_of(&w).map(str::to_string).unwrap_or(w)
}

/// "x", "x and y", "x, y and z" — a list that reads as English.
fn join_and(items: &[String]) -> String {
    match items {
        [] => String::new(),
        [one] => one.clone(),
        [head @ .., last] => format!("{} and {last}", head.join(", ")),
    }
}

/// Split "X and Y" / "X to Y" into two concepts.
fn pair<'a>(s: &'a str, seps: &[&str]) -> Option<(&'a str, &'a str)> {
    for sep in seps {
        if let Some(at) = s.find(sep) {
            let a = bare(s[..at].trim());
            let b = bare(s[at + sep.len()..].trim());
            if !a.is_empty() && !b.is_empty() {
                return Some((a, b));
            }
        }
    }
    None
}

/// Handle a reasoning/planning turn, or None to let the pipeline continue.
pub fn respond(ctx: &mut super::Context, mind: &Mind, lower: &str) -> Option<String> {
    let s = lower.trim().trim_end_matches(['.', '!', '?']).trim();

    // ---- where will X go? -------------------------------------------------
    // A need the user stated ("Jason is thirsty.") predicts a place. Hedged,
    // since it guesses a choice; the need and the commonsense step are the
    // explanation, so "why?" shows them.
    if let Some(who) = s.strip_prefix("where will ").and_then(|r| r.strip_suffix(" go")) {
        let who = bare(who);
        let need = mind
            .memory()
            .recall_relation(who, &crate::memory::Relation::HasProperty)
            .into_iter()
            .rev()
            .find_map(|f| super::needs::need_named(&f.object).map(|n| (n, f.object.clone())));
        if let Some((n, adj)) = need {
            // Memory keys are lowercase; a person's name is not.
            let mut name = who.to_string();
            if let Some(first) = name.get_mut(..1) {
                first.make_ascii_uppercase();
            }
            ctx.explanation = Some(format!(
                "You told me {name} is {adj}. Someone {} wants to {}, and {}.",
                n.state, n.act, n.because
            ));
            return Some(format!("Probably to the {}.", n.place));
        }
    }

    // ---- is X part of Y? --------------------------------------------------
    // Before the is-a route, which would otherwise split "is a wheel part of a
    // car?" on its second " a " and ask whether "wheel part of" is a car.
    if let Some(rest) = after(s, &["is ", "are "]) {
        if let Some((part, whole)) = pair(rest, &[" part of "]) {
            let (part, whole) = (concept_form(mind, part), concept_form(mind, whole));
            if !part.is_empty() && !whole.is_empty() {
                return Some(ctx.verdict(mind.reasoner().part_of(&part, &whole)));
            }
        }
    }

    // ---- is X a Y? / are Xs Ys? / is X <property>? ------------------------
    if let Some(rest) = after(s, &["is ", "are "]) {
        // Singular, with an article on the predicate: "is a dog an animal?"
        if let Some((subject, category)) = pair(rest, &[" a ", " an ", " kind of "]) {
            let verdict = mind
                .reasoner()
                .is_a(&concept_form(mind, subject), &concept_form(mind, category));
            return Some(ctx.verdict(verdict));
        }
        // Two content words, once any article is off the front. That covers a
        // bare plural ("are dogs animals?") and a property ("is a dog
        // warm-blooded?"), which are indistinguishable by shape — a property is
        // not marked by an article the way a category is. So both are asked, and
        // whichever route has an actual verdict answers. Anything longer than two
        // words is a different kind of question and falls through rather than
        // being guessed at.
        let words: Vec<&str> = bare(rest).split_whitespace().collect();
        if words.len() == 2 {
            let subject = concept_form(mind, words[0]);
            let category = concept_form(mind, words[1]);
            if !subject.is_empty() && !category.is_empty() {
                let reasoner = mind.reasoner();
                let as_category = reasoner.is_a(&subject, &category);
                if !as_category.is_unknown() {
                    return Some(ctx.verdict(as_category));
                }
                // Properties are looked up under the word AS TYPED: they are not
                // taxonomy entries, so de-pluralising one ("warm-blooded" is not
                // a plural) could only turn a hit into a miss.
                let as_property = reasoner.has_property(&subject, words[1]);
                if !as_property.is_unknown() {
                    return Some(ctx.verdict(as_property));
                }
                return Some(ctx.verdict(as_category));
            }
        }
    }

    // ---- what is X made of? -----------------------------------------------
    if let Some(rest) = after(s, &["what is ", "what are ", "what's "]) {
        for tail in [" made of", " made from", " composed of"] {
            if let Some(head) = rest.strip_suffix(tail) {
                let c = concept_form(mind, head);
                let parts = mind.reasoner().parts(&c);
                if parts.is_empty() {
                    return Some(format!("I don't know what {c} is made of."));
                }
                // Plural, and capped: a car has sixteen recorded parts, and
                // reciting all of them as bare singulars ("a car has axle, brake,
                // bumper, ...") is a data dump, not an answer.
                const SHOWN: usize = 6;
                let listed: Vec<String> = parts.iter().take(SHOWN).map(|p| plural_form(p)).collect();
                let more = parts.len().saturating_sub(SHOWN);
                return Some(if more > 0 {
                    format!("A {c} has {}, among {more} other parts I know of.", join_and(&listed))
                } else {
                    format!("A {c} has {}.", join_and(&listed))
                });
            }
        }
    }

    // ---- what kind of thing is X? -----------------------------------------
    // Deliberately NOT plain "what is X": that reaches the dictionary later in
    // the pipeline, and a definition is more informative than a taxonomy
    // summary. This phrasing asks specifically where the concept SITS.
    if let Some(rest) = after(
        s,
        &["what kind of thing is ", "what sort of thing is ", "what kind of thing are "],
    ) {
        let c = concept_form(mind, rest);
        return Some(match mind.reasoner().describe(&c) {
            Some(text) => text,
            None => format!("I don't know what sort of thing {c} is."),
        });
    }

    // ---- how are X and Y related? -----------------------------------------
    if let Some(rest) = after(
        s,
        &["how are ", "how is ", "how does "],
    ) {
        let rest = rest
            .trim_end_matches(" related")
            .trim_end_matches(" connected")
            .trim();
        if let Some((a, b)) = pair(rest, &[" and ", " relate to ", " related to "]) {
            // Same plural mapping as the is/are route: the taxonomy files
            // singulars, so "how are wheels and vehicles related?" must reach
            // the same concepts the singular question does.
            let (a, b) = (concept_form(mind, a), concept_form(mind, b));
            let (a, b) = (a.as_str(), b.as_str());
            return Some(match mind.reasoner().how_related(a, b) {
                Some(path) if path.is_empty() => format!("{a} and {b} are the same thing."),
                Some(path) => format!("{}.", path.explain()),
                None => format!("I can't find a connection between {a} and {b}."),
            });
        }
    }

    // ---- what do X and Y have in common? ----------------------------------
    if let Some(rest) = after(s, &["what do ", "what does "]) {
        let rest = rest
            .trim_end_matches(" have in common")
            .trim_end_matches(" share")
            .trim();
        if let Some((a, b)) = pair(rest, &[" and "]) {
            let (a, b) = (concept_form(mind, a), concept_form(mind, b));
            let (a, b) = (a.as_str(), b.as_str());
            return Some(match mind.reasoner().generalize(a, b) {
                Some(c) => format!("Both {a} and {b} are kinds of {c}."),
                None => format!("I can't see anything {a} and {b} have in common."),
            });
        }
    }

    // ---- how would you find out about X? ----------------------------------
    if let Some(topic) = after(
        s,
        &[
            "how would you find out about ",
            "how would you answer about ",
            "how would you learn about ",
        ],
    ) {
        let topic = bare(topic);
        // Planning about a topic is phrased as settling a question about it, so
        // the plan reports the route rather than a bare capability list.
        return Some(
            match crate::planning::knowledge::plan_to_learn(topic, mind.memory(), mind.graph()) {
                Ok(plan) => format!("Here's how I'd go about it: {}", plan.explain()),
                Err(e) => e.explain(),
            },
        );
    }

    // ---- how would you decide whether X is a Y? ---------------------------
    if let Some(rest) = after(
        s,
        &["how would you decide whether ", "how would you tell whether "],
    ) {
        if let Some((subject, category)) = pair(rest, &[" is a ", " is an "]) {
            return Some(
                match plan_to_settle(bare(subject), category, mind.memory(), mind.graph()) {
                    Ok(plan) => format!("Here's how I'd go about it: {}", plan.explain()),
                    Err(e) => e.explain(),
                },
            );
        }
    }

    None
}
