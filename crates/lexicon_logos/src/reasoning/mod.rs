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
// falsehood. The taxonomy is broad but far from complete, so treating "no path
// found" as "false" would manufacture confident wrong answers out of data gaps.
// `Verdict` therefore has three values, not two, and the tests pin that down.
// ("man" used to be the standing example of the gap; it has since been filed
// under person, which is what made the Socrates syllogism work end to end.)
//
// A No must therefore be EARNED, from one of exactly three routes: exclusivity
// the taxonomy DECLARES (nothing is both an organism and an artifact), the
// asymmetry of is-a (an animal is not a dog — some are), or an explicit antonym
// edge. Every affirmative route is tried before any of them, because a recorded
// is-a chain has to beat a derived exclusion: a concept filed under two parents
// would otherwise refute itself. Note that sibling exclusivity is NOT derivable
// here — `mammal`'s children are mutually exclusive but `person`'s are roles and
// are not, and the graph cannot tell them apart — which is why the declarations
// are hand-written and guarded by a consistency test.

use crate::concepts::{ConceptGraph, Edge, Path, Step};
use lexicon_grammaticae::lexicon::plural_form;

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
    /// Give each premise its own subject when the speaker asks how we know.
    pub fn explain_steps(&self) -> String {
        if self.because.is_empty() {
            return format!("I have this recorded directly: {}", self.clause());
        }
        let mut from = self.because.from.as_str();
        let mut claims = Vec::new();
        for step in &self.because.steps {
            let object = match step.edge {
                Edge::IsA => format!("is {}", an(&step.to)),
                edge => format!("{} {}", edge.phrase(), step.to),
            };
            claims.push(format!("{} {object}", an(from)));
            from = &step.to;
        }
        if self.edge == Edge::HasProperty {
            claims.push(format!("{} is {}", an(from), self.object));
        }
        format!("Because {}.", claims.join(", and "))
    }

    /// The bare fact, "widget is small." — the premise of a direct answer.
    /// The subject is left as stored: it may be a person ("sam is tall").
    fn clause(&self) -> String {
        // "shoe is a clothing" — a mass category takes no article.
        if self.edge == Edge::IsA && lexicon_grammaticae::lexicon::is_mass_noun(&self.object) {
            return format!("{} is {}.", self.subject, self.object);
        }
        format!("{} {} {}.", self.subject, self.edge.phrase(), self.object)
    }

    pub fn explain(&self) -> String {
        // A direct answer is still an answer: "Is a widget small?" came back
        // "widget is small." with no Yes, unlike every inherited one.
        if self.because.is_empty() {
            return format!("Yes — {}", self.clause());
        }
        let mut text = self.because.explain();
        // An inherited property needs its last step spelled out. The chain only
        // reaches the ANCESTOR that carries the property, so on its own it answers
        // a different question: "is a dog warm-blooded?" came back "Yes — dog is a
        // mammal", which states a premise and leaves the conclusion implied.
        if self.edge == Edge::HasProperty {
            let source = self
                .because
                .steps
                .last()
                .map(|s| s.to.as_str())
                .unwrap_or(&self.subject);
            text.push_str(&format!(", and {} is {}", an(source), self.object));
        }
        format!("Yes — {text}.")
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
    /// A COMPLETE clause naming the subject ("a dog is a mammal, and nothing is
    /// both a mammal and a bird"). It used to be a bare verb phrase that
    /// `explain` prefixed with the subject, which read as "dog dog is not a cat"
    /// as soon as a rule needed to mention the subject twice.
    pub reason: String,
}

impl Contradiction {
    pub fn explain(&self) -> String {
        // The parenthetical is supporting evidence, and some rules have none to
        // add beyond the reason itself. Printing it regardless produced lines
        // like "nothing is both a mammal and a bird (a bird is a bird)".
        if self.conflicts_with.is_empty() {
            return format!("No — {}.", self.reason);
        }
        format!("No — {} ({}).", self.reason, self.conflicts_with)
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
    ///
    /// The routes are tried in order of how much they are trusted, and every
    /// affirmative route is tried before any negative one — a recorded is-a
    /// chain must always beat a derived exclusion, or a concept filed under two
    /// parents would refute itself.
    pub fn is_a(&self, subject: &str, category: &str) -> Verdict {
        let (subj, cat) = (subject.to_lowercase(), category.to_lowercase());

        if self.graph.is_a(&subj, &cat) {
            // Re-walk to recover the chain, so the answer can justify itself.
            let because = self
                .graph
                .path(&subj, &cat, self.max_depth)
                .unwrap_or(Path { from: subj.clone(), steps: Vec::new() });
            return Verdict::Yes(Entailment {
                subject: subj,
                edge: Edge::IsA,
                object: cat,
                because,
            });
        }

        // Same thing under another name. Asked as an is-a question ("is a human a
        // person?") this is a Yes, and it has to be settled here: person and human
        // are also an is-a pair, so leaving it to the negative rules below would
        // get it refuted by the asymmetry rule.
        if self.graph.are_synonyms(&subj, &cat) {
            return Verdict::Yes(Entailment {
                subject: subj.clone(),
                edge: Edge::SynonymOf,
                object: cat.clone(),
                because: Path {
                    from: subj,
                    steps: vec![Step { edge: Edge::SynonymOf, to: cat }],
                },
            });
        }

        // A synonym of the subject may reach the category when the subject
        // itself has no edges: "automobile" is not in the hypernym table at all,
        // but it means "car", and a car is a vehicle. The category is skipped as
        // a substitution target, so this cannot answer the question with itself.
        for syn in self.graph.synonyms(&subj) {
            if syn != cat && self.graph.is_a(&syn, &cat) {
                let mut steps = vec![Step { edge: Edge::SynonymOf, to: syn.clone() }];
                if let Some(rest) = self.graph.path(&syn, &cat, self.max_depth) {
                    steps.extend(rest.steps);
                }
                return Verdict::Yes(Entailment {
                    subject: subj.clone(),
                    edge: Edge::IsA,
                    object: cat.clone(),
                    because: Path { from: subj, steps },
                });
            }
        }

        // ---- negative routes --------------------------------------------------

        // Declared exclusivity: the subject falls under something nothing can
        // share with the claimed category.
        if let Some(x) = self.graph.disjoint(&subj, &cat) {
            let (mine, theirs) = (x.left, x.right);
            // Four shapes. A TAUGHT exclusion is attributed to whoever stated it
            // rather than dressed up as an inference — the user needs to see that
            // the answer rests on something they said, so they can correct it.
            let (reason, evidence) = if x.taught {
                (
                    format!("{} is not {}", an(&subj), an(&cat)),
                    if mine == subj && theirs == cat {
                        "you told me so".to_string()
                    } else {
                        format!("you told me {} is not {}", an(&mine), an(&theirs))
                    },
                )
            // Otherwise: found at the two concepts themselves (dog / cat), above
            // just one of them, or above both (dog is an organism, car an artifact).
            } else if mine == subj && theirs == cat {
                (
                    format!("{} is not {}", an(&subj), an(&cat)),
                    "they are different kinds of the same thing".to_string(),
                )
            } else if mine == subj {
                (
                    format!("{} is not {}", an(&subj), an(&theirs)),
                    evidence_for(&cat, &theirs),
                )
            } else {
                (
                    format!(
                        "{} is {}, and nothing is both {} and {}",
                        an(&subj),
                        an(&mine),
                        an(&mine),
                        an(&theirs)
                    ),
                    evidence_for(&cat, &theirs),
                )
            };
            return Verdict::No(Contradiction {
                subject: subj.clone(),
                claim: format!("is a {cat}"),
                conflicts_with: evidence,
                reason,
            });
        }

        // Asymmetry: the claimed category is a strict KIND of the subject, so the
        // claim has the hierarchy upside down. An animal is not a dog — some are.
        if self.graph.is_a(&cat, &subj) {
            return Verdict::No(Contradiction {
                subject: subj.clone(),
                claim: format!("is a {cat}"),
                conflicts_with: format!("{} is {}", an(&cat), an(&subj)),
                reason: format!("{subj} is the broader term — some are {cat}s, but not all"),
            });
        }

        // An explicit antonym edge above the subject also refutes the claim.
        for anc in self.graph.ancestors_or_self(&subj) {
            for opposite in self.graph.neighbors_by(&anc, Edge::AntonymOf) {
                if opposite == cat {
                    return Verdict::No(Contradiction {
                        subject: subj.clone(),
                        claim: format!("is a {cat}"),
                        conflicts_with: format!("{subj} is {}", an(&anc)),
                        reason: format!("{anc} is the opposite of {cat}"),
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
                            conflicts_with: if p.direct {
                                format!("stated of {} itself", p.from)
                            } else {
                                format!("because {} is {}", concept.to_lowercase(), an(&p.from))
                            },
                            reason: format!(
                                "{} is {}, which is the opposite of {want}",
                                concept.to_lowercase(),
                                p.property
                            ),
                        });
                    }
                }
                Verdict::Unknown
            }
        }
    }

    /// Is `part` part of `whole`? Composes part-of with is-a, so a tyre comes
    /// out as part of a vehicle: a tyre is part of a wheel, a wheel is part of a
    /// car, and a car is a vehicle.
    ///
    /// The No route is narrow on purpose. It fires only when the claimed whole is
    /// exclusive of EVERY whole the part is known to belong to — a wheel is only
    /// ever part of artifacts, so it is not part of a dog. One non-exclusive
    /// candidate is enough to fall back to Unknown, because the part lists are
    /// far from complete and "not recorded" is not "not so".
    pub fn part_of(&self, part: &str, whole: &str) -> Verdict {
        let (p, w) = (part.to_lowercase(), whole.to_lowercase());
        let wholes = self.graph.wholes_of(&p);

        if wholes.iter().any(|x| *x == w) {
            let because = self
                .graph
                .path(&p, &w, self.max_depth)
                .unwrap_or(Path { from: p.clone(), steps: Vec::new() });
            return Verdict::Yes(Entailment {
                subject: p,
                edge: Edge::PartOf,
                object: w,
                because,
            });
        }

        if !wholes.is_empty() {
            let mut witness = None;
            let all_excluded = wholes.iter().all(|x| {
                match self.graph.disjoint(&w, x) {
                    Some(found) => {
                        witness.get_or_insert(found);
                        true
                    }
                    None => false,
                }
            });
            if all_excluded {
                let x = witness.expect("all_excluded implies a witness");
                let (mine, theirs) = (x.left, x.right);
                return Verdict::No(Contradiction {
                    subject: p.clone(),
                    claim: format!("is part of a {w}"),
                    conflicts_with: format!("{} is {}", an(&w), an(&mine)),
                    reason: format!(
                        "{p} is only ever part of {}, and nothing is both {} and {}",
                        an(&theirs),
                        an(&mine),
                        an(&theirs)
                    ),
                });
            }
        }
        Verdict::Unknown
    }

    /// What the concept is made of, one level down.
    pub fn parts(&self, concept: &str) -> Vec<String> {
        self.graph.neighbors_by(concept, Edge::HasPart)
    }

    /// Everything known about a concept as a short passage: what it is, what
    /// follows from that, and what it is made of.
    ///
    /// None when the graph has nothing at all — a summary assembled from no
    /// evidence would read exactly like one assembled from evidence.
    pub fn describe(&self, concept: &str) -> Option<String> {
        let c = concept.trim().to_lowercase();
        let anc = self.graph.ancestors(&c);
        let props = self.properties(&c);
        let parts = self.parts(&c);
        if anc.is_empty() && props.is_empty() && parts.is_empty() {
            return None;
        }

        let mut out = String::new();
        if let Some(nearest) = anc.first() {
            out.push_str(&format!("A {c} is {}", an(nearest)));
            // The rest of the chain, so the answer places it in the hierarchy
            // rather than naming one parent and stopping.
            if anc.len() > 1 {
                let rest: Vec<String> = anc.iter().skip(1).take(3).map(|a| an(a)).collect();
                let rest: Vec<&str> = rest.iter().map(String::as_str).collect();
                out.push_str(&format!(", and so {}", join_and(&rest)));
            }
            out.push('.');
        } else {
            out.push_str(&format!("I know a little about {c}."));
        }

        if !props.is_empty() {
            let names: Vec<&str> = props.iter().take(5).map(|p| p.property.as_str()).collect();
            out.push_str(&format!(" It is {}.", join_and(&names)));
        }
        if !parts.is_empty() {
            // Plural, because the parts are listed as bare singulars and "it has
            // door, engine" is not a sentence.
            let names: Vec<String> = parts.iter().take(5).map(|p| plural_form(p)).collect();
            let names: Vec<&str> = names.iter().map(String::as_str).collect();
            out.push_str(&format!(" It has {}.", join_and(&names)));
        }
        Some(out)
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

/// "a" or "an", agreeing with what follows.
fn article(word: &str) -> &'static str {
    // The engine's a/an rule (a university, an hour, a herbivore).
    if lexicon_grammaticae::utils::starts_with_vowel_sound(word) { "an" } else { "a" }
}

/// The word with its article: "a dog", "an organism". Every explanation in this
/// module is read out loud by the conversation layer, and "a organism" is the
/// kind of thing that makes a correct answer sound broken.
fn an(word: &str) -> String {
    if lexicon_grammaticae::lexicon::is_mass_noun(word) {
        return word.to_string();
    }
    format!("{} {word}", article(word))
}

/// "a bird is a vertebrate" as supporting evidence — or nothing at all when the
/// claimed category IS the excluded one and the clause would be a tautology.
fn evidence_for(category: &str, excluded: &str) -> String {
    if category == excluded {
        return String::new();
    }
    format!("{} is {}", an(category), an(excluded))
}

/// "x", "x and y", "x, y and z" — a list that reads as English.
fn join_and(items: &[&str]) -> String {
    match items {
        [] => String::new(),
        [one] => (*one).to_string(),
        [head @ .., last] => format!("{} and {last}", head.join(", ")),
    }
}
