// Tests for src/reasoning/ — inference over the concept graph.
//
// The property these pin down hardest is the THREE-valued verdict. The
// taxonomy has real gaps ("man" is not in it at all), so reporting "no path
// found" as No would manufacture confident wrong answers out of missing data.
// Unknown must stay distinct from No.

use lexicon_grammaticae::concepts::{ConceptGraph, Edge};
use lexicon_grammaticae::reasoning::{Reasoner, Verdict};

#[test]
fn entailment_carries_the_chain_that_justifies_it() {
    let g = ConceptGraph::new();
    let r = Reasoner::new(&g);

    let v = r.is_a("dog", "animal");
    let Verdict::Yes(e) = v else { panic!("dog should entail animal, got {v:?}") };
    assert_eq!(e.subject, "dog");
    assert_eq!(e.object, "animal");
    // The justification must be a real chain, not an assertion.
    assert!(e.depth() >= 1, "expected a derivation: {e:?}");
    let text = e.explain();
    assert!(text.contains("dog"), "{text}");
    assert!(text.to_lowercase().starts_with("yes"), "{text}");
}

#[test]
fn absent_evidence_is_unknown_not_false() {
    let g = ConceptGraph::new();
    let r = Reasoner::new(&g);

    // Nothing in the taxonomy settles this. It must NOT come back as No.
    let v = r.is_a("dog", "philosopher");
    assert!(v.is_unknown(), "a data gap must read Unknown, got {v:?}");
    assert!(!v.is_yes());
    assert_eq!(v.explain(), "I don't know either way.");

    // A concept the taxonomy has never heard of.
    assert!(r.is_a("blorptangle", "animal").is_unknown());
}

#[test]
fn learned_facts_are_reasoned_over_like_shipped_ones() {
    let mut g = ConceptGraph::new();
    let baseline = Reasoner::new(&g).is_a("gizmo", "animal");
    assert!(baseline.is_unknown(), "nothing taught yet");

    g.learn("gizmo", Edge::IsA, "dog");
    let r = Reasoner::new(&g);
    let v = r.is_a("gizmo", "animal");
    assert!(v.is_yes(), "a taught fact should support inference: {v:?}");
    let text = v.explain();
    assert!(text.contains("dog"), "explanation should route through what was taught: {text}");
}

#[test]
fn properties_are_inherited_from_the_nearest_ancestor_that_states_them() {
    let mut g = ConceptGraph::new();
    // State a property of a mid-level category and a more specific one below.
    g.learn("mammal", Edge::HasProperty, "warm-blooded");
    g.learn("gizmo", Edge::IsA, "dog");
    g.learn("gizmo", Edge::HasProperty, "small");
    let r = Reasoner::new(&g);

    let props = r.properties("gizmo");
    let names: Vec<&str> = props.iter().map(|p| p.property.as_str()).collect();
    assert!(names.contains(&"small"), "direct property missing: {names:?}");
    assert!(names.contains(&"warm-blooded"), "inherited property missing: {names:?}");

    // Direct properties are marked as such and come first.
    let direct = props.iter().find(|p| p.property == "small").unwrap();
    assert!(direct.direct);
    assert_eq!(direct.from, "gizmo");

    let inherited = props.iter().find(|p| p.property == "warm-blooded").unwrap();
    assert!(!inherited.direct);
    assert_eq!(inherited.from, "mammal", "should name the ancestor that carries it");

    // ...and the yes/no form agrees, with a justification.
    let v = r.has_property("gizmo", "warm-blooded");
    assert!(v.is_yes(), "{v:?}");
    assert!(r.has_property("gizmo", "purple").is_unknown());
}

#[test]
fn a_syllogism_needs_both_premises_to_actually_hold() {
    let mut g = ConceptGraph::new();
    g.learn("gizmo", Edge::IsA, "dog");
    let r = Reasoner::new(&g);

    // Both premises hold: gizmo is a dog, a dog is an animal.
    assert!(r.syllogism("gizmo", "dog", "animal").is_yes());

    // The minor premise is false — gizmo is not a vehicle — so no conclusion is
    // offered, rather than one being manufactured from a premise we don't have.
    assert!(r.syllogism("gizmo", "vehicle", "artifact").is_unknown());
    // The major premise is false: a dog is not a vehicle.
    assert!(r.syllogism("gizmo", "dog", "vehicle").is_unknown());
}

#[test]
fn relating_and_generalizing_two_concepts() {
    let g = ConceptGraph::new();
    let r = Reasoner::new(&g);

    assert_eq!(r.generalize("dog", "cat").as_deref(), Some("mammal"));

    let p = r.how_related("wheel", "vehicle").expect("wheel relates to vehicle");
    assert!(p.explain().contains("part of"), "{}", p.explain());

    // Unrelated within the depth bound → no path, rather than a vacuous one
    // routed through the top of the taxonomy.
    assert!(r.how_related("dog", "blorptangle").is_none());
}
