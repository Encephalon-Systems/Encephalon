//! Lexicon Logos provides symbolic inference and planning over grammar
//! knowledge and facts supplied by the host application.
pub mod concepts;
pub mod evidence;
pub mod planning;
pub mod rankings;
pub mod reasoning;

pub use concepts::{ConceptGraph, Edge};
pub use reasoning::{Reasoner, Verdict};

/// Read-only access to the host's knowledge. The planner can consult a
/// subject even if its facts have no corresponding graph edges.
pub trait KnowledgeSource {
    fn has_subject(&self, subject: &str) -> bool;
    fn edges(&self) -> impl Iterator<Item = (&str, Edge, &str)>;
}
pub mod situation;
pub mod implications;
pub mod consequences;
pub mod conditions;

/// Account for one original collection, independent of any other possessions.
#[derive(Debug, PartialEq, Eq)]
pub struct Distribution {
    pub transferred: i64,
    pub retained: i64,
    pub each: i64,
    pub remaining: i64,
}

pub fn distribute(total: i64, count: Option<i64>, denominator: i64, used: i64, people: i64) -> Option<Distribution> {
    if total < 0 || count.is_some_and(|n| n < 0) || denominator <= 0 || people <= 0 || used < 0 {
        return None;
    }
    let amount = count.unwrap_or(total);
    if amount % denominator != 0 {
        return None;
    }
    let transferred = amount / denominator;
    if transferred > total || used > transferred || (transferred - used) % people != 0 {
        return None;
    }
    Some(Distribution {
        transferred,
        retained: total - transferred,
        each: (transferred - used) / people,
        remaining: total - used,
    })
}

/// Join a descriptive property to one unambiguous referent. Repeated
/// support for the same entity does not make it ambiguous.
pub fn unique_property<'a>(edges: &'a [(String,String,usize)], property: &str, kind: &str) -> Option<(&'a str,usize)> {
    let mut matches = edges.iter().filter(|(p,entity,_)|p==property && entity.split_whitespace().last()==Some(kind));
    let (_,entity,source) = matches.next()?;
    matches.all(|(_,other,_)|other==entity).then_some((entity,*source))
}

/// Trace an ordered chain of handoffs for one identified item. A later
/// sender must have received it. The first sender need not be its maker.
pub fn handoff_path<'a>(
    steps: impl IntoIterator<Item = (&'a str, &'a str, usize)>,
) -> Option<(&'a str, Vec<usize>)> {
    let mut holder = None;
    let mut proof = Vec::new();
    for (from, to, source) in steps {
        if from == to || holder.is_some_and(|h| h != from) {
            return None;
        }
        holder = Some(to);
        if proof.last() != Some(&source) {
            proof.push(source);
        }
    }
    Some((holder?, proof))
}

/// A contrast can suggest an obstacle. Only explicit user evidence can
/// establish the cause, even when the events are strongly associated.
pub fn plausible_obstacle(action: &str, event: &str) -> bool {
    match event {
        "it started pouring"
        | "it began to rain"
        | "it started raining"
        | "it was pouring"
        | "it was raining"
        | "there was a thunderstorm" => matches!(
            action,
            "go cycling"
                | "walk"
                | "go hiking"
                | "go running"
                | "play outside"
                | "have a picnic"
                | "play soccer"
                | "play tennis"
        ),
        "i missed the bus" | "my car broke down" => {
            action.starts_with("go to ") || action.starts_with("visit ")
        }
        "the power went out" => {
            matches!(action, "watch tv" | "use the computer" | "play video games")
        }
        _ => false,
    }
}

/// Avoid presenting an unconfirmed explanation as an established cause.
pub fn explain_obstacle(event: &str, confirmed: bool) -> String {
    if confirmed {
        format!("Because {event}.")
    } else {
        format!("Possibly because {event}, but you haven't confirmed that.")
    }
}
