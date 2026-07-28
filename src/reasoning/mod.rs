// src/reasoning/ - Inference over the concept graph.
//
// src/concepts answers "how are these connected?". This module answers "what
// follows from that?" — and, just as importantly, WHY.
//
// EVERY conclusion carries its derivation. In a rule-based engine an
// unexplained inference is nearly worthless: you cannot tell a correct
// conclusion from a lucky one, and you cannot debug the taxonomy when it is
// wrong. So `Entailment` holds the chain that produced it, and a caller can
// print the reasoning rather than just the answer. This is also the difference
// between this module and simply calling `graph.is_a()`, which returns a bare
// bool.
//
// WHAT IT WILL NOT DO. Absence of evidence is reported as Unknown, never as
// falsehood. The taxonomy is broad but far from complete — "man" is not in it
// at all — so treating "no path found" as "false" would manufacture confident
// wrong answers out of data gaps. `Verdict` therefore has three values, not
// two, and the tests pin that down.

use crate::concepts::{ConceptGraph, Edge, Path};

/// The outcome of a yes/no question put to the reasoner.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Verdict {
    /// Supported, with the chain that supports it.
    Yes(Entailment),
    /// Actively contradicted, with the conflict.
    No(Contradiction),
    /// Nothing in the graph settles it. NOT the same as "no".
    Unknown,
}

impl Verdict {
    pub fn is_yes(&self) -> bool {
        matches!(self, Verdict::Yes(_))
    }
    pub fn is_unknown(&self) -> bool {
        matches!(self, Verdict::Unknown)
    }
    /// A sentence explaining the verdict, suitable for saying out loud.
    pub fn explain(&self) -> String {
        match self {
            Verdict::Yes(e) => e.explain(),
            Verdict::No(c) => c.explain(),
            Verdict::Unknown => "I don't know either way.".to_string(),
        }
    }
}

/// A supported conclusion and the path that supports it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entailment {
    pub subject: String,
    pub edge: Edge,
    pub object: String,
    /// The chain walked to get there. Empty for a directly held fact.
    pub because: Path,
}

impl Entailment {
    pub fn explain(&self) -> String {
        if self.because.is_empty() {
            return format!("{} {} {}.", self.subject, self.edge.phrase(), self.object);
        }
        format!(
            "Yes — {}.",
            self.because.explain()
        )
    }
    /// How many inference steps were needed. 1 is a directly stored edge.
    pub fn depth(&self) -> usize {
        self.because.len()
    }
}

/// Why a claim is rejected.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Contradiction {
    pub subject: String,
    pub claim: String,
    /// What the graph holds instead.
    pub conflicts_with: String,
    pub reason: String,
}

impl Contradiction {
    pub fn explain(&self) -> String {
        format!(
            "No — {} {} ({}).",
            self.subject, self.reason, self.conflicts_with
        )
    }
}

/// A property a concept inherits from somewhere above it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Inherited {
    pub property: String,
    /// The ancestor the property was stated of ("mammal"), or the concept
    /// itself when it holds the property directly.
    pub from: String,
    /// True when stated directly of the concept rather than inherited.
    pub direct: bool,
}

/// Draws conclusions from a concept graph. Borrows rather than owns, so one
/// graph can back several reasoners and stay the single source of truth.
pub struct Reasoner<'g> {
    graph: &'g ConceptGraph,
    /// How far a chain may run before the reasoner gives up. The taxonomy is
    /// dense near its roots; see the note in concepts::path.
    max_depth: usize,
}

impl<'g> Reasoner<'g> {
    pub fn new(graph: &'g ConceptGraph) -> Self {
        Self { graph, max_depth: 6 }
    }

    pub fn with_max_depth(graph: &'g ConceptGraph, max_depth: usize) -> Self {
        Self { graph, max_depth }
    }

    /// Is `subject` a kind of `category`? Reports Unknown rather than No when
    /// the graph simply has nothing to say.
    pub fn is_a(&self, subject: &str, category: &str) -> Verdict {
        if self.graph.is_a(subject, category) {
            // Re-walk to recover the chain, so the answer can justify itself.
            let because = self
                .graph
                .path(subject, category, self.max_depth)
                .unwrap_or(Path { from: subject.to_lowercase(), steps: Vec::new() });
            return Verdict::Yes(Entailment {
                subject: subject.to_lowercase(),
                edge: Edge::IsA,
                object: category.to_lowercase(),
                because,
            });
        }

        // A category the subject demonstrably falls under, which is DISJOINT
        // from the claimed one, refutes the claim. Disjointness is approximated
        // by an explicit antonym edge — the only disjointness the data records.
        for anc in self.graph.ancestors(subject) {
            for opposite in self.graph.neighbors_by(&anc, Edge::AntonymOf) {
                if opposite == category.to_lowercase() {
                    return Verdict::No(Contradiction {
                        subject: subject.to_lowercase(),
                        claim: format!("is a {}", category.to_lowercase()),
                        conflicts_with: format!("it is a {anc}"),
                        reason: format!(
                            "is a {anc}, and {anc} is the opposite of {}",
                            category.to_lowercase()
                        ),
                    });
                }
            }
        }

        // Nothing known either way. Do NOT read this as false: the taxonomy has
        // real gaps, so silence is silence.
        Verdict::Unknown
    }

    /// Properties the concept holds, directly or by inheritance from an
    /// ancestor ("a dog is warm-blooded, because a dog is a mammal").
    ///
    /// Nearest source first, and each property is reported once — the closest
    /// ancestor that states it wins, so the explanation names the most specific
    /// reason rather than an arbitrary one.
    pub fn properties(&self, concept: &str) -> Vec<Inherited> {
        let mut out: Vec<Inherited> = Vec::new();
        let mut seen: std::collections::HashSet<String> = std::collections::HashSet::new();

        for p in self.graph.neighbors_by(concept, Edge::HasProperty) {
            if seen.insert(p.clone()) {
                out.push(Inherited { property: p, from: concept.to_lowercase(), direct: true });
            }
        }
        for anc in self.graph.ancestors(concept) {
            for p in self.graph.neighbors_by(&anc, Edge::HasProperty) {
                if seen.insert(p.clone()) {
                    out.push(Inherited { property: p, from: anc.clone(), direct: false });
                }
            }
        }
        out
    }

    /// Does the concept have this property, directly or inherited?
    pub fn has_property(&self, concept: &str, property: &str) -> Verdict {
        let want = property.trim().to_lowercase();
        match self.properties(concept).into_iter().find(|p| p.property == want) {
            Some(p) if p.direct => Verdict::Yes(Entailment {
                subject: concept.to_lowercase(),
                edge: Edge::HasProperty,
                object: want,
                because: Path { from: concept.to_lowercase(), steps: Vec::new() },
            }),
            Some(p) => {
                // Justify by the ancestor that actually carries the property.
                let because = self
                    .graph
                    .path(concept, &p.from, self.max_depth)
                    .unwrap_or(Path { from: concept.to_lowercase(), steps: Vec::new() });
                Verdict::Yes(Entailment {
                    subject: concept.to_lowercase(),
                    edge: Edge::HasProperty,
                    object: want,
                    because,
                })
            }
            None => {
                // An explicit opposite is a refutation; mere absence is not.
                for p in self.properties(concept) {
                    if self
                        .graph
                        .neighbors_by(&p.property, Edge::AntonymOf)
                        .iter()
                        .any(|o| *o == want)
                    {
                        return Verdict::No(Contradiction {
                            subject: concept.to_lowercase(),
                            claim: format!("is {want}"),
                            conflicts_with: format!("it is {}", p.property),
                            reason: format!(
                                "is {}, which is the opposite of {want}",
                                p.property
                            ),
                        });
                    }
                }
                Verdict::Unknown
            }
        }
    }

    /// How two concepts relate, if the graph connects them at all.
    pub fn how_related(&self, a: &str, b: &str) -> Option<Path> {
        self.graph.path(a, b, self.max_depth)
    }

    /// The nearest category covering both — "a dog and a cat are both mammals".
    pub fn generalize(&self, a: &str, b: &str) -> Option<String> {
        self.graph.common_ancestor(a, b)
    }

    /// Classic syllogism: every `middle` is an `end`, and `subject` is a
    /// `middle`, therefore `subject` is an `end`. Returns the conclusion only
    /// when BOTH premises actually hold in the graph, so a caller cannot get a
    /// conclusion out of a premise the engine does not have.
    pub fn syllogism(&self, subject: &str, middle: &str, end: &str) -> Verdict {
        if !self.graph.is_a(subject, middle) || !self.graph.is_a(middle, end) {
            return Verdict::Unknown;
        }
        self.is_a(subject, end)
    }
}
