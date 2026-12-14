// src/planning/knowledge.rs - Planning how to ANSWER, over the engine's own
// knowledge sources.
//
// The core planner (mod.rs) is domain-agnostic: states and actions, nothing
// about grammar or Lexi. This is the piece that connects it to the rest of the
// system, and it is what makes the four modules one system rather than three
// plus a spare:
//
//     src/memory     what is already known          -> "recall"
//     src/concepts   how concepts relate            -> "consult the taxonomy"
//     src/reasoning  what follows from those        -> "infer"
//     src/planning   which of those to do, in order -> here
//
// THE ACTIONS ARE DERIVED, NOT DECLARED. A fixed action list would let the
// planner produce routes that cannot actually run — "recall it from memory"
// when memory holds nothing, "infer it" with no chain to infer along. Instead
// `actions_for` inspects the live memory and graph for the topic at hand and
// only emits an action when its knowledge source really can deliver. So a plan
// is executable by construction, and the plan CHANGES as Lexi learns: teach it
// a fact and the same question is answered by recall instead of inference.
//
// ASKING IS THE LAST RESORT, not a failure. When nothing internal can settle a
// question, "ask" still establishes the goal — that is a legitimate plan, and
// modelling it as one is what stops the planner reporting Unreachable for
// anything simply not yet known. It carries no preconditions, so it is always
// available; breadth-first search means it is only chosen when nothing shorter
// exists.

use crate::concepts::{ConceptGraph, Edge};
use crate::KnowledgeSource;
use crate::reasoning::Reasoner;

use super::{state, Action, Plan, PlanError, Planner, State};

/// The goal atom for knowing about a topic.
pub fn knows(topic: &str) -> String {
    format!("know about {}", topic.trim().to_lowercase())
}

/// The goal atom for knowing whether `subject` is a kind of `category`.
pub fn knows_is_a(subject: &str, category: &str) -> String {
    format!(
        "know whether {} is a {}",
        subject.trim().to_lowercase(),
        category.trim().to_lowercase()
    )
}

/// Build the action set available for a topic, given what is actually known.
///
/// Each action is emitted only when its source can really answer, so any plan
/// built from these is executable. See the module note.
pub fn actions_for(
    topic: &str,
    memory: &impl KnowledgeSource,
    graph: &ConceptGraph,
) -> Vec<Action> {
    let topic = topic.trim().to_lowercase();
    let mut actions = Vec::new();

    // 1. Recall — only if the store actually holds something about the topic.
    if memory.has_subject(&topic) {
        actions.push(
            Action::new(&format!("recall what I already know about {topic}"))
                .establishing(&[&knows(&topic)]),
        );
    }

    // 2. Consult the taxonomy — only if the concept is in the graph at all.
    if graph.knows(&topic) {
        actions.push(
            Action::new(&format!("look up {topic} in the taxonomy"))
                .establishing(&[&format!("have taxonomy for {topic}"), &knows(&topic)]),
        );

        // 3. Infer — requires the taxonomy step first, so the plan shows the
        //    dependency rather than pretending inference is free.
        let parents = graph.neighbors_by(&topic, Edge::IsA);
        if let Some(parent) = parents.first() {
            actions.push(
                Action::new(&format!("infer from {topic} being a kind of {parent}"))
                    .requiring(&[&format!("have taxonomy for {topic}")])
                    .establishing(&[&format!("have inferences about {topic}"), &knows(&topic)]),
            );
        }
    }

    // 4. Ask. Always available, no preconditions — the last resort that keeps
    //    "not yet known" from being reported as unreachable.
    actions.push(
        Action::new(&format!("ask the user about {topic}")).establishing(&[&knows(&topic)]),
    );

    actions
}

/// What Lexi already has in hand about a topic, as a starting state.
pub fn initial_state(topic: &str, memory: &impl KnowledgeSource, graph: &ConceptGraph) -> State {
    let topic = topic.trim().to_lowercase();
    // Note what is NOT asserted: being in the taxonomy is not the same as
    // having consulted it, so no "have taxonomy for X" atom is seeded here —
    // the plan should still show the lookup step it depends on.
    let mut atoms: Vec<String> = Vec::new();
    if !memory.has_subject(&topic) && !graph.knows(&topic) {
        atoms.push(format!("nothing known about {topic}"));
    }
    state(atoms)
}

/// Plan how to come to know about `topic`.
///
/// Returns the shortest route given what is actually available: recall when the
/// fact is held, a taxonomy lookup when the concept is shipped, and asking when
/// neither applies.
pub fn plan_to_learn(
    topic: &str,
    memory: &impl KnowledgeSource,
    graph: &ConceptGraph,
) -> Result<Plan, PlanError> {
    let actions = actions_for(topic, memory, graph);
    let planner = Planner::new(actions);
    let start = initial_state(topic, memory, graph);
    let goal = knows(topic);
    planner.plan(&start, &[&goal])
}

/// Plan how to settle whether `subject` is a kind of `category`.
///
/// When the reasoner can already settle it, the plan is a single "state the
/// conclusion" step carrying the derivation — so the caller gets the ANSWER and
/// the route to it together. Otherwise the plan falls back to gathering.
pub fn plan_to_settle(
    subject: &str,
    category: &str,
    memory: &impl KnowledgeSource,
    graph: &ConceptGraph,
) -> Result<Plan, PlanError> {
    let reasoner = Reasoner::new(graph);
    let verdict = reasoner.is_a(subject, category);
    let goal = knows_is_a(subject, category);

    if !verdict.is_unknown() {
        // Already derivable: one step, and it explains itself.
        let planner = Planner::new(vec![
            Action::new(&format!("answer: {}", verdict.explain())).establishing(&[&goal])
        ]);
        return planner.plan(&state(Vec::<String>::new()), &[&goal]);
    }

    // Not derivable yet — plan to gather what is missing, then conclude.
    let mut actions = actions_for(subject, memory, graph);
    actions.push(
        Action::new(&format!(
            "decide whether {} is a {}",
            subject.trim().to_lowercase(),
            category.trim().to_lowercase()
        ))
        .requiring(&[&knows(subject)])
        .establishing(&[&goal]),
    );
    let planner = Planner::new(actions);
    planner.plan(&initial_state(subject, memory, graph), &[&goal])
}
