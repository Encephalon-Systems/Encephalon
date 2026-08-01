// Tests for src/reasoning/ — inference over the concept graph.
//
// The property these pin down hardest is the THREE-valued verdict. The taxonomy
// has real gaps, so reporting "no path found" as No would manufacture confident
// wrong answers out of missing data. Unknown must stay distinct from No.
//
// Since the reasoner CAN now answer No, that property is held from both sides:
// `exclusive_categories_are_refuted_rather_than_shrugged_at` checks the No routes
// fire, and `roles_and_gaps_stay_unknown_rather_than_becoming_no` checks they stay
// silent where the data does not license them. Weakening either one alone will
// look like a passing suite.

use lexi::concepts::{ConceptGraph, Edge};
use lexicon_grammaticae::WordNet;
use lexi::reasoning::{Reasoner, Verdict};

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
    //
    // This used to ask whether a dog is a philosopher. That stopped being a data
    // gap once `philosopher` was filed under person: the engine can now derive
    // that a dog is not a human and a philosopher is, so No became the CORRECT
    // answer (see `exclusive_categories_are_refuted_rather_than_shrugged_at`).
    // "pet" is a genuine gap — a cross-cutting category the taxonomy has never
    // held — so it tests the property this test is actually about.
    let v = r.is_a("dog", "pet");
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

/// The reasoner may now answer No to a taxonomic question, which it previously
/// could not do at all. Each No here comes from a different rule.
#[test]
fn exclusive_categories_are_refuted_rather_than_shrugged_at() {
    let g = ConceptGraph::new();
    let r = Reasoner::new(&g);

    // Declared exclusivity, found above both concepts: organism vs artifact.
    let v = r.is_a("dog", "vehicle");
    let Verdict::No(c) = v else { panic!("a dog is not a vehicle, got {v:?}") };
    assert!(c.reason.contains("organism"), "should name the witness: {}", c.reason);
    assert!(r.is_a("car", "animal").explain().starts_with("No"));

    // The vertebrate classes.
    assert!(matches!(r.is_a("dog", "bird"), Verdict::No(_)));
    assert!(matches!(r.is_a("whale", "fish"), Verdict::No(_)), "a whale is a mammal");

    // Siblings under a category declared to partition into exclusive kinds.
    assert!(matches!(r.is_a("dog", "cat"), Verdict::No(_)));
    assert!(matches!(r.is_a("apple", "banana"), Verdict::No(_)));

    // Two steps of inference: a dog is not a human, and a philosopher is one.
    // This is only reachable because `philosopher` was given a parent — the words
    // for people were the taxonomy's largest hole.
    let v = r.is_a("dog", "philosopher");
    let Verdict::No(c) = v else { panic!("a dog is not a philosopher, got {v:?}") };
    assert!(c.conflicts_with.contains("human"), "{}", c.conflicts_with);

    // Asymmetry: the claim has the hierarchy upside down.
    let v = r.is_a("animal", "dog");
    let Verdict::No(c) = v else { panic!("an animal is not a dog, got {v:?}") };
    assert!(c.reason.contains("broader"), "{}", c.reason);

    // Every explanation is a readable sentence, with agreeing articles — these
    // are read out loud, and "a organism" makes a right answer sound broken.
    for (a, b) in [("dog", "vehicle"), ("car", "animal"), ("dog", "cat"), ("animal", "dog")] {
        let text = r.is_a(a, b).explain();
        assert!(text.starts_with("No — "), "{text}");
        assert!(!text.contains("a a") && !text.contains("a organism") && !text.contains("a artifact")
            && !text.contains("a animal") && !text.contains("a an"), "bad article: {text}");
        // The old template prefixed the subject onto a verb phrase, which read as
        // "dog dog is not a cat" once a rule needed to name the subject itself.
        assert!(!text.contains(&format!("{a} {a}")), "subject printed twice: {text}");
    }
}

/// The declarations that license a No must not contradict the taxonomy they are
/// declared over. This is the guard on the data: if a future edit files something
/// under two categories declared exclusive, that combination is now unanswerable
/// (the exclusion says No, the hierarchy says Yes), and this test says so.
#[test]
fn exclusivity_declarations_agree_with_the_taxonomy() {
    use lexicon_grammaticae::lexicon::semantics::WordNet;
    let wn = WordNet::new();
    let g = ConceptGraph::new();

    let mut bad: Vec<String> = Vec::new();
    for group in wn.exclusive_groups() {
        for concept in wn.concepts() {
            let under: Vec<&&str> = group.iter().filter(|m| g.is_a(&concept, m)).collect();
            if under.len() > 1 {
                bad.push(format!("{concept} is under {under:?}, declared exclusive"));
            }
        }
    }
    assert!(bad.is_empty(), "exclusive groups contradict the taxonomy:\n{}", bad.join("\n"));

    // And no recorded is-a pair may come out exclusive: subsumption always wins.
    let mut bad: Vec<String> = Vec::new();
    for concept in wn.concepts() {
        for ancestor in g.ancestors(&concept) {
            if let Some(x) = g.disjoint(&concept, &ancestor) {
                bad.push(format!(
                    "{concept} is a {ancestor}, yet judged exclusive via {}/{}",
                    x.left, x.right
                ));
            }
        }
    }
    assert!(bad.is_empty(), "exclusion overruled a recorded is-a:\n{}", bad.join("\n"));
}

/// Synonymy and antonymy are closed under symmetry.
///
/// The tables are authored one way — `syn("car", &["automobile", ...])` with no
/// reverse entry — so before the closure `get_synonyms("automobile")` returned
/// nothing and the word had no edges in the graph at all. Reasoning could not
/// reach it, silently.
///
/// The closure has a cost worth stating: a HYPERNYM mistakenly listed as a
/// synonym becomes a backwards claim. `syn("car")` did name "vehicle", which after
/// closure asserted that a vehicle means the same as a car and let explanations
/// walk it that way; that entry is fixed and pinned below. There is no general
/// rule against it, because the verb entries legitimately pair a word with a
/// broader one (jog/run, devour/eat) — those read fine as thesaurus synonyms and
/// only the taxonomic nouns matter here.
#[test]
fn synonymy_and_antonymy_are_symmetric() {
    use lexicon_grammaticae::lexicon::semantics::WordNet;
    let wn = WordNet::new();

    let mut asymmetric: Vec<String> = Vec::new();
    for w in wn.concepts() {
        for s in wn.get_synonyms(&w) {
            if !wn.get_synonyms(&s).contains(&w) {
                asymmetric.push(format!("syn: {w} → {s} has no reverse entry"));
            }
        }
        for a in wn.get_antonyms(&w) {
            if !wn.get_antonyms(&a).contains(&w) {
                asymmetric.push(format!("ant: {w} → {a} has no reverse entry"));
            }
        }
    }
    assert!(asymmetric.is_empty(), "relation not closed under symmetry:\n{}", asymmetric.join("\n"));

    // What the closure unlocked, and what must not creep back in.
    assert!(wn.get_synonyms("automobile").contains(&"car".to_string()));
    assert!(wn.get_antonyms("cold-blooded").contains(&"warm-blooded".to_string()));
    assert!(
        !wn.get_synonyms("car").contains(&"vehicle".to_string()),
        "vehicle is a hypernym of car, not a synonym — it belongs in hyp()"
    );
}

/// The counter-pressure to the test above: exclusivity must NOT be inferred where
/// the data does not license it. Roles are the case that kills any rule phrased
/// over siblings — `mammal`'s children are exclusive but `person`'s are not, and
/// they are the same shape in the graph. An actor may well also be a baker.
#[test]
fn roles_and_gaps_stay_unknown_rather_than_becoming_no() {
    let g = ConceptGraph::new();
    let r = Reasoner::new(&g);

    for (a, b) in [
        ("actor", "baker"),      // both children of person: cross-cutting roles
        ("teacher", "doctor"),
        ("dog", "pet"),          // the category is simply not in the taxonomy
        ("chicken", "food"),     // true, but unrecorded — must not be denied
        ("woman", "doctor"),     // a role, reached through person
    ] {
        let v = r.is_a(a, b);
        assert!(v.is_unknown(), "is_a({a}, {b}) must stay Unknown, got {v:?}");
    }
}

/// Same thing under another name. "automobile" has no hypernyms of its own; it
/// is reachable only through the synonym that does, and that route existed but
/// was dead because the synonym table was authored one-way and never closed
/// under symmetry.
#[test]
fn synonyms_reach_the_taxonomy_and_read_as_identity() {
    let g = ConceptGraph::new();
    let r = Reasoner::new(&g);

    assert!(!g.neighbors("automobile").is_empty(), "automobile had no edges at all");

    let v = r.is_a("automobile", "vehicle");
    assert!(v.is_yes(), "{v:?}");
    assert!(v.explain().contains("car"), "should route via the synonym: {}", v.explain());
    assert!(r.is_a("auto", "vehicle").is_yes());

    // person/human are BOTH an is-a pair and synonyms. Asked either way round it
    // is a Yes: without the synonym check the asymmetry rule would refute one
    // direction and report that a human is not a person.
    assert!(r.is_a("person", "human").is_yes());
    assert!(r.is_a("human", "person").is_yes(), "the asymmetry rule must not fire on synonyms");
}

/// Properties of categories, inherited. Before the taxonomy carried any, this
/// whole API answered nothing about shipped concepts: `properties("dog")` was
/// empty, so no question about what a dog IS could be settled.
#[test]
fn category_properties_are_inherited_by_everything_beneath_them() {
    let g = ConceptGraph::new();
    let r = Reasoner::new(&g);

    let v = r.has_property("dog", "warm-blooded");
    assert!(v.is_yes(), "{v:?}");
    assert!(v.explain().contains("mammal"), "should cite the ancestor: {}", v.explain());

    // Refuted, not shrugged at, because the two are recorded as opposites.
    let v = r.has_property("dog", "cold-blooded");
    assert!(matches!(v, Verdict::No(_)), "{v:?}");
    // ...and the fish it was stated of gets the opposite answer.
    assert!(r.has_property("salmon", "cold-blooded").is_yes());

    // Properties reach the top of the hierarchy, not just one tier up.
    assert!(r.has_property("dog", "alive").is_yes());
    assert!(r.has_property("car", "man-made").is_yes());
    assert!(matches!(r.has_property("car", "alive"), Verdict::No(_)));

    // Absence is still Unknown.
    assert!(r.has_property("dog", "purple").is_unknown());

    // Every listed property must read as an adjective, so a caller can splice it
    // into "a dog is ___". A verb phrase in the table ("bears live young") makes
    // every generated summary ungrammatical.
    let text = r.describe("dog").expect("dog is describable");
    // "canine", not "mammal": the taxonomy gained intermediate orders so that
    // similarity can tell a dog from a whale, and a concept's parents are
    // listed most-specific-first. The more precise answer is the better one,
    // and `lowest_common_hypernym` improves for the same reason.
    assert!(text.starts_with("A dog is a canine"), "{text}");
    assert!(text.contains("It is warm-blooded"), "{text}");
}

/// The oldest syllogism in logic, end to end: it needed a taxonomy hole filled
/// (`man` had no parents at all, which src/reasoning's own header complains
/// about) and the property table to carry "mortal".
#[test]
fn socrates_is_mortal() {
    let mut g = ConceptGraph::new();
    g.learn("socrates", Edge::IsA, "man");
    let r = Reasoner::new(&g);

    assert!(r.is_a("socrates", "human").is_yes());
    let v = r.has_property("socrates", "mortal");
    assert!(v.is_yes(), "got {v:?}");
    // The whole chain, not just the conclusion.
    let text = v.explain();
    assert!(text.contains("man") && text.contains("human"), "{text}");
}

/// Part-of composes with is-a going UP from the whole, and only up.
#[test]
fn part_of_composes_with_the_hierarchy() {
    let g = ConceptGraph::new();
    let r = Reasoner::new(&g);

    assert!(r.part_of("wheel", "car").is_yes());
    // A wheel is part of a car, and a car is a vehicle.
    assert!(r.part_of("wheel", "vehicle").is_yes());
    // Two part-of steps, then the hierarchy: tyre → wheel → car → vehicle.
    let v = r.part_of("tyre", "vehicle");
    assert!(v.is_yes(), "{v:?}");
    assert!(v.explain().contains("wheel"), "should show the chain: {}", v.explain());

    // Refuted only when the claimed whole is exclusive of every recorded one.
    assert!(matches!(r.part_of("wheel", "dog"), Verdict::No(_)));

    // A house IS an artifact, so nothing rules it out — and a wheel is not part
    // of one. Unknown is the honest answer; No would be a guess.
    assert!(r.part_of("wheel", "house").is_unknown());
}

/// Exclusivity can be TAUGHT, and applies to everything under what it was taught
/// of. It must also stay out of traversal: it is a constraint, not a connection.
#[test]
fn taught_exclusivity_is_honoured_but_never_walked() {
    let mut g = ConceptGraph::new();
    g.learn("gizmo", Edge::IsA, "dog");
    g.learn("widget", Edge::IsA, "cat");
    g.learn("dog", Edge::DistinctFrom, "robot");
    let r = Reasoner::new(&g);

    // Inherited by the taught instance.
    assert!(matches!(r.is_a("gizmo", "robot"), Verdict::No(_)));
    // And the shipped declarations still reach taught concepts.
    assert!(matches!(r.is_a("gizmo", "widget"), Verdict::No(_)), "a dog is not a cat");

    // No path may route through the exclusion, or explanations would read "a dog
    // is not a robot, which is an artifact" and call that a relationship.
    let related = g.path("dog", "robot", 4);
    assert!(related.is_none(), "exclusion must not be walkable: {related:?}");
    assert!(!g.neighbors("dog").iter().any(|s| s.edge == Edge::DistinctFrom));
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

/// Graded taxonomic similarity: a puppy is closer to a dog than to a whale.
///
/// The engine's verdicts are three-valued (yes / no / unknown). This is the
/// ranking layer over the same taxonomy — it answers "how alike?", not just
/// "is it one?". Asserted as TRIPLES rather than absolute scores: the exact
/// numbers are an artefact of where the taxonomy happens to be deep, whereas
/// the ORDERING is the claim worth defending. See
/// crates/lexicon-grammaticae/examples/probe_similarity.rs.
#[test]
fn taxonomic_similarity_ranks_by_shared_specificity() {
    let wn = WordNet::new();

    let nearer = |target: &str, near: &str, far: &str| {
        let (sn, lca_n) = wn.similarity(target, near).expect("near is in the taxonomy");
        let (sf, _) = wn.similarity(target, far).expect("far is in the taxonomy");
        assert!(
            sn > sf,
            "{target}/{near} ({sn:.3} via {lca_n:?}) should beat {target}/{far} ({sf:.3})"
        );
    };

    // The motivating case, and the reason young-animal terms were added.
    nearer("puppy", "dog", "whale");
    nearer("kitten", "cat", "salmon");
    // Intermediate mammal orders: without canine/cetacean these tie, because
    // every mammal used to be a direct child of "mammal".
    nearer("dog", "wolf", "whale");
    nearer("cow", "horse", "tiger");
    // Across the vertebrate classes, which always worked.
    nearer("eagle", "sparrow", "dog");
    nearer("salmon", "shark", "dog");
    // Artifacts.
    nearer("car", "truck", "dog");
    nearer("rose", "flower", "hammer");

    // Two things that must NOT be conflated. An unknown word is unjudgeable;
    // two KNOWN concepts under different roots score 0 and say why (nothing).
    assert!(wn.similarity("gizmo", "dog").is_none(), "unknown word is unjudgeable");
    let (score, shared) = wn.similarity("car", "dog").expect("both are known");
    assert_eq!(score, 0.0);
    assert!(shared.is_none(), "car and dog share no ancestor");

    // Identity, and the derivation that comes with every score.
    assert_eq!(wn.similarity("dog", "dog").map(|(s, _)| s), Some(1.0));
    assert_eq!(
        wn.similarity("dog", "wolf").and_then(|(_, l)| l).as_deref(),
        Some("canine"),
        "the score must carry the ancestor that justifies it"
    );

    // Depth is the LONGEST chain, not the shortest: the taxonomy carries
    // redundant edges (dog lists both canine and mammal), and a shortest-path
    // walk reports dog at the same depth as mammal, collapsing the signal.
    assert!(
        wn.depth("dog").unwrap() > wn.depth("mammal").unwrap(),
        "a dog must sit deeper than the category it belongs to"
    );
}
