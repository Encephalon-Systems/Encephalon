// Tests for src/concepts/ — the walkable concept graph.
//
// Assertions use concepts the shipped taxonomy actually contains, verified with
// examples/probe_concepts.rs first. NB "man" is NOT in the taxonomy (0 edges),
// which is why the learned-chaining tests below build on "dog" instead — a test
// asserting over concepts the data lacks would fail for the wrong reason.

use lexi::concepts::{ConceptGraph, Edge};
use lexi::memory::{Fact, LongTermMemory, Relation};

#[test]
fn shipped_taxonomy_is_walkable() {
    let g = ConceptGraph::new();

    // Transitive is-a, several levels up.
    assert!(g.is_a("dog", "animal"));
    assert!(g.is_a("dog", "organism"));
    assert!(!g.is_a("dog", "vehicle"));
    // Reflexive.
    assert!(g.is_a("dog", "dog"));

    // Nearest shared category, not merely *a* shared one.
    assert_eq!(g.common_ancestor("dog", "cat").as_deref(), Some("mammal"));

    // Ancestors come back nearest-first.
    let anc = g.ancestors("dog");
    assert!(anc.contains(&"mammal".to_string()));
    assert!(anc.contains(&"animal".to_string()));
    assert!(
        anc.iter().position(|a| a == "mammal") < anc.iter().position(|a| a == "animal"),
        "ancestors should be nearest-first: {anc:?}"
    );
}

#[test]
fn edges_are_typed_and_invertible() {
    assert_eq!(Edge::IsA.inverse(), Edge::HasKind);
    assert_eq!(Edge::HasKind.inverse(), Edge::IsA);
    assert_eq!(Edge::PartOf.inverse(), Edge::HasPart);
    // Symmetric relations are their own inverse.
    assert_eq!(Edge::SynonymOf.inverse(), Edge::SynonymOf);
    assert_eq!(Edge::AntonymOf.inverse(), Edge::AntonymOf);

    let g = ConceptGraph::new();
    assert!(g.neighbors_by("dog", Edge::IsA).contains(&"mammal".to_string()));
    // The same edge is walkable from the other end.
    assert!(g.neighbors_by("mammal", Edge::HasKind).contains(&"dog".to_string()));
}

#[test]
fn paths_connect_concepts_across_different_edge_kinds() {
    let g = ConceptGraph::new();

    // A meronym edge — the kind wordnet.rs could not traverse to.
    let p = g.path("wheel", "vehicle", 4).expect("wheel should reach vehicle");
    assert!(p.explain().contains("part of"), "{}", p.explain());

    // Up one branch and down another.
    let p = g.path("dog", "cat", 4).expect("dog should reach cat");
    assert!(p.len() >= 2, "should go up then back down: {}", p.explain());

    // A path to itself is empty, not missing.
    let self_path = g.path("dog", "dog", 3).expect("reflexive path");
    assert!(self_path.is_empty());

    // The depth bound is real: the taxonomy is dense near its roots, so an
    // unbounded search would "relate" anything to anything through `thing`.
    assert!(g.path("wheel", "vehicle", 0).is_none());
}

#[test]
fn learned_concepts_chain_through_the_shipped_taxonomy() {
    // This is the property that justifies the module: a fact taught at runtime
    // must participate in traversal exactly like a shipped one, rather than
    // forming an island the taxonomy cannot reach.
    let mut g = ConceptGraph::new();
    assert!(!g.is_a("gizmo", "animal"), "unknown concept, nothing inferred yet");

    g.learn("gizmo", Edge::IsA, "dog");
    assert!(g.is_a("gizmo", "animal"), "learned edge should chain into shipped is-a");
    assert!(g.is_a("gizmo", "organism"));

    let p = g.path("gizmo", "animal", 5).expect("learned path");
    let text = p.explain();
    assert!(text.contains("gizmo"), "{text}");
    assert!(text.contains("dog"), "path should route through the taught parent: {text}");
    // Article agreement, so explanations don't read "is a animal".
    assert!(text.contains("is an animal"), "{text}");
}

#[test]
fn a_memory_store_can_be_absorbed_but_only_structural_relations() {
    let mut mem = LongTermMemory::new();
    mem.remember(Fact::new("gizmo", Relation::IsA, "dog"));
    mem.remember(Fact::new("coffee", Relation::HasProperty, "bitter"));
    // Facts ABOUT someone, not structure BETWEEN concepts — these must not
    // become edges, or a traversal could wander from any person to whatever
    // they happen to like.
    mem.remember(Fact::new("user", Relation::HasName, "joey"));
    mem.remember(Fact::new("user", Relation::Likes, "coffee"));

    let mut g = ConceptGraph::new();
    let absorbed = g.absorb(&mem);
    assert_eq!(absorbed, 2, "only IsA and HasProperty are structural");
    assert_eq!(g.learned_count(), 2);

    assert!(g.is_a("gizmo", "animal"), "absorbed fact should chain");
    assert!(g.neighbors_by("coffee", Edge::HasProperty).contains(&"bitter".to_string()));
    // The non-structural facts left no trace.
    assert!(g.neighbors_by("user", Edge::IsA).is_empty());
    assert!(!g.neighbors("user").iter().any(|s| s.to == "coffee"));
}

#[test]
fn learning_is_idempotent_and_rejects_degenerate_edges() {
    let mut g = ConceptGraph::new();
    g.learn("gizmo", Edge::IsA, "dog");
    g.learn("gizmo", Edge::IsA, "dog");
    assert_eq!(g.learned_count(), 1, "the same edge twice must not accumulate");

    // Self-loops and empty endpoints are silently dropped rather than creating
    // a node that is its own parent.
    g.learn("gizmo", Edge::IsA, "gizmo");
    g.learn("", Edge::IsA, "dog");
    g.learn("gizmo", Edge::IsA, "  ");
    assert_eq!(g.learned_count(), 1);

    // Casing must not split a node, or learned and shipped knowledge diverge.
    g.learn("GIZMO", Edge::IsA, "Dog");
    assert_eq!(g.learned_count(), 1);
}

#[test]
fn distinct_sense_nodes_survive_graph_rebuilds() {
    use lexi::answer::Mind;
    use lexi::concepts::senses::SENSES;
    let mut mind = Mind::new();
    let mut seen = std::collections::HashSet::new();
    for sense in SENSES {
        assert!(seen.insert(sense.node));
        assert_ne!(sense.node, sense.word);
        for &(edge, target) in sense.facts {
            assert!(mind.graph().neighbors_by(sense.node, edge).iter().any(|v| v == target));
        }
    }
    assert_eq!(mind.graph().learned_count(), 0);
    mind.learn(Fact::new("sports bat", Relation::HasProperty, "varnished"));
    mind.resync();
    let r = mind.reasoner();
    assert!(r.has_property("sports bat", "varnished").is_yes());
    assert!(r.has_property("flying bat", "varnished").is_unknown());
    assert!(r.has_property("flying bat", "warm-blooded").is_yes());
    assert!(r.has_property("sports bat", "warm-blooded").is_unknown());
    assert!(r.part_of("tree bark", "tree").is_yes());
    assert!(!r.part_of("dog bark", "tree").is_yes());
    assert!(r.is_a("house mouse", "mammal").is_yes());
    assert!(!r.is_a("computer mouse", "mammal").is_yes());
}
