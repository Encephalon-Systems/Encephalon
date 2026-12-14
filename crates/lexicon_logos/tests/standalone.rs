//! Exercise Logos without depending on the Lexi agent or its memory format.
use lexicon_logos::{
    ConceptGraph, Edge, KnowledgeSource, Reasoner,
    planning::knowledge,
    rankings::{Ranking, Rankings},
};

struct Observations;

impl KnowledgeSource for Observations {
    fn has_subject(&self, subject: &str) -> bool {
        matches!(subject, "milo" | "notebook")
    }

    fn edges(&self) -> impl Iterator<Item = (&str, Edge, &str)> {
        [("milo", Edge::IsA, "dog")].into_iter()
    }
}

#[test]
fn graph_and_planning_use_host_knowledge() {
    let mut graph = ConceptGraph::new();
    assert_eq!(graph.absorb(&Observations), 1);
    let reasoner = Reasoner::new(&graph);
    assert!(reasoner.is_a("milo", "animal").is_yes());
    assert!(reasoner.is_a("milo", "unrecorded_category").is_unknown());
    let actions = knowledge::actions_for("notebook", &Observations, &graph);
    assert!(actions.iter().any(|a| a.name.contains("recall")));
}

#[test]
fn independent_orders_return_evidence_or_uncertainty() {
    let mut order = Rankings::default();
    order.record(0, "A", "B", "first".into());
    order.record(0, "B", "C", "second".into());
    assert_eq!(
        order.rank(0, false, Some(("C", "A"))),
        Ranking::Known {
            winner: "A",
            evidence: "first second".into()
        }
    );
    assert_eq!(order.rank(1, false, None), Ranking::Unknown);
    order.record(0, "C", "A", "third".into());
    assert!(matches!(order.rank(0, true, None), Ranking::Conflict(_)));
}
