// Tests for src/planning/knowledge.rs — planning wired to the other three
// modules.
//
// The property under test is that actions are DERIVED from live knowledge, not
// declared: a plan must never contain a step whose source cannot deliver. So
// these tests change what is known and assert the PLAN changes with it.

use lexicon_grammaticae::concepts::ConceptGraph;
use lexicon_grammaticae::memory::{Fact, LongTermMemory, Relation};
use lexicon_grammaticae::planning::knowledge::{actions_for, plan_to_learn, plan_to_settle};

#[test]
fn an_unknown_topic_plans_to_ask() {
    let mem = LongTermMemory::new();
    let graph = ConceptGraph::new();

    // Nothing in memory, nothing in the taxonomy → asking is the only route,
    // and that is a PLAN, not a failure.
    let plan = plan_to_learn("blorptangle", &mem, &graph).expect("asking is always available");
    assert_eq!(plan.len(), 1);
    assert!(plan.names()[0].contains("ask"), "{:?}", plan.names());
}

#[test]
fn learning_a_fact_changes_the_plan_from_asking_to_recalling() {
    let graph = ConceptGraph::new();

    let empty = LongTermMemory::new();
    let before = plan_to_learn("blorptangle", &empty, &graph).unwrap();
    assert!(before.names()[0].contains("ask"));

    // Teach it something, and the same question is answered a different way.
    let mut mem = LongTermMemory::new();
    mem.remember(Fact::new("blorptangle", Relation::IsA, "widget"));
    let after = plan_to_learn("blorptangle", &mem, &graph).unwrap();
    assert!(
        after.names()[0].contains("recall"),
        "a known fact should be recalled, not asked: {:?}",
        after.names()
    );
}

#[test]
fn actions_are_derived_so_a_plan_never_contains_an_impossible_step() {
    let graph = ConceptGraph::new();
    let empty = LongTermMemory::new();

    // No memory of it → no recall action offered at all.
    let acts = actions_for("blorptangle", &empty, &graph);
    assert!(
        !acts.iter().any(|a| a.name.contains("recall")),
        "must not offer recall when memory holds nothing: {:?}",
        acts.iter().map(|a| &a.name).collect::<Vec<_>>()
    );
    assert!(!acts.iter().any(|a| a.name.contains("taxonomy")));

    // A shipped concept DOES get taxonomy and inference actions.
    let acts = actions_for("dog", &empty, &graph);
    assert!(acts.iter().any(|a| a.name.contains("taxonomy")), "dog is in the taxonomy");
    assert!(acts.iter().any(|a| a.name.contains("infer")));
}

#[test]
fn inference_depends_on_the_lookup_that_enables_it() {
    let graph = ConceptGraph::new();
    let mem = LongTermMemory::new();
    let acts = actions_for("dog", &mem, &graph);
    let infer = acts.iter().find(|a| a.name.contains("infer")).expect("infer action");

    // The dependency is modelled rather than assumed: inference requires the
    // taxonomy step, so a plan that infers must look up first.
    assert!(
        infer.requires.iter().any(|r| r.contains("taxonomy")),
        "inference should depend on the lookup: {:?}",
        infer.requires
    );
}

#[test]
fn a_settled_question_plans_a_single_answering_step_carrying_its_derivation() {
    let mem = LongTermMemory::new();
    let graph = ConceptGraph::new();

    // The reasoner can already settle this, so the plan is one step and the
    // step text contains the derivation — answer and route together.
    let plan = plan_to_settle("dog", "animal", &mem, &graph).expect("settleable");
    assert_eq!(plan.len(), 1, "{:?}", plan.names());
    let step = plan.names()[0].to_lowercase();
    assert!(step.contains("answer"), "{step}");
    assert!(step.contains("dog"), "the step should carry the reasoning: {step}");
}

#[test]
fn an_unsettled_question_plans_to_gather_then_decide() {
    let mem = LongTermMemory::new();
    let graph = ConceptGraph::new();

    // Not derivable → gather first, then decide. The decision step must come
    // last, since it depends on knowing about the subject.
    let plan = plan_to_settle("blorptangle", "widget", &mem, &graph).expect("plannable");
    assert!(plan.len() >= 2, "should gather then decide: {:?}", plan.names());
    assert!(plan.names().last().unwrap().contains("decide"), "{:?}", plan.names());
}

#[test]
fn a_taught_fact_makes_a_question_settleable_end_to_end() {
    // memory -> concepts -> reasoning -> planning, as one chain.
    let mut mem = LongTermMemory::new();
    mem.remember(Fact::new("gizmo", Relation::IsA, "dog"));

    let mut graph = ConceptGraph::new();
    graph.absorb(&mem);

    // Before teaching, this needed gathering; now it is one answering step.
    let plan = plan_to_settle("gizmo", "animal", &mem, &graph).expect("settleable once taught");
    assert_eq!(plan.len(), 1, "{:?}", plan.names());
    assert!(plan.names()[0].contains("dog"), "derivation should cite the taught edge: {:?}", plan.names());

    // Sanity: the same question about an untaught thing still needs gathering.
    let other = ConceptGraph::new();
    assert!(plan_to_settle("gizmo", "animal", &LongTermMemory::new(), &other).unwrap().len() >= 2);
}
