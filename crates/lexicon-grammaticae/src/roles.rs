//! Dependency and role analysis for simple clauses. Every index refers to
//! the normalized tokens in the original ValidationDetails, including repeats.
use crate::lexicon::semantics::coherence::{
    action_verb_at, clause_segments, passive_participle, subject_candidate, verb_lemmas,
};
use crate::{Lexicon, ValidationDetails, WordType};
use WordType::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Role {
    Agent,
    Theme,
    Experiencer,
    Possessor,
    Recipient,
    Material,
    Oblique,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Argument {
    pub head: usize,
    /// Adjectives and nominal compounds directly attached to this head.
    pub modifiers: Vec<usize>,
    pub role: Role,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Clause {
    pub predicate: usize,
    pub lemma: String,
    pub passive: bool,
    pub subject: Argument,
    pub object: Option<Argument>,
    pub indirect_object: Option<Argument>,
    pub by_agent: Option<Argument>,
    pub complement: Option<usize>,
    /// Preposition index and its dependent, excluding by-agents and recipients.
    pub obliques: Vec<(usize, Argument)>,
}

impl Clause {
    pub fn arguments(&self) -> impl Iterator<Item = &Argument> {
        std::iter::once(&self.subject)
            .chain(&self.object)
            .chain(&self.indirect_object)
            .chain(&self.by_agent)
            .chain(self.obliques.iter().map(|(_, a)| a))
    }
}

fn noun(t: &WordType) -> bool {
    matches!(t, NounSg | NounPl | ProperNoun)
}

fn argument(tags: &[WordType], lo: usize, head: usize, role: Role) -> Argument {
    let mut start = head;
    while start > lo && (noun(&tags[start - 1]) || tags[start - 1] == Adjective) {
        start -= 1;
    }
    Argument {
        head,
        modifiers: (start..head).collect(),
        role,
    }
}

// Consume just one noun phrase. A preposition or a new determiner starts
// a separate constituent, so "the bat near the tree" ends at "bat".
fn nominal(tags: &[WordType], start: usize, hi: usize, role: Role) -> Option<Argument> {
    let mut i = start;
    while i < hi && matches!(tags[i], Determiner | Adjective | Number | Ordinal | Adverb) {
        i += 1;
    }
    if i >= hi {
        return None;
    }
    if matches!(tags[i], PronounObj | PronounSubj | PronounSg3) {
        return Some(argument(tags, start, i, role));
    }
    if !noun(&tags[i]) {
        return None;
    }
    while i + 1 < hi && noun(&tags[i + 1]) {
        i += 1;
    }
    Some(argument(tags, start, i, role))
}

/// A verb's base form ("climbed" -> climb, "ate" -> eat) as the role
/// analysis computes it, for readers that segment clauses themselves.
pub fn verb_lemma(lex: &Lexicon, word: &str, tag: &WordType) -> String {
    lemma(lex, word, tag)
}

fn lemma(lex: &Lexicon, word: &str, tag: &WordType) -> String {
    if *tag == VerbBe {
        return "be".into();
    }
    if let Some(base) = crate::lexicon::base_of_irregular(word) {
        return base.into();
    }
    verb_lemmas(word)
        .into_iter()
        .skip(1)
        .find(|w| lex.has_type(w, &VerbBase) || lex.has_type(w, &VerbPl))
        .unwrap_or_else(|| word.to_owned())
}

impl ValidationDetails {
    /// Find the main predicate and its dependents in each simple segment.
    /// Omit segments without a recognizable subject and predicate.
    pub fn clauses(&self, lex: &Lexicon) -> Vec<Clause> {
        let (w, t) = (&self.words, &self.tags);
        if w.len() != t.len() {
            return vec![];
        }
        clause_segments(t)
            .into_iter()
            .filter_map(|(lo, hi)| {
                let v = (lo..hi).find(|&i| {
                    if t[i] == VerbBe {
                        let next = (i + 1..hi).find(|&j| t[j] != Adverb);
                        return !next.is_some_and(|j| matches!(t[j], VerbPast | VerbIng));
                    }
                    action_verb_at(t, lo, i)
                })?;
                let subject = (lo..v).rev().find(|&i| {
                    subject_candidate(w, t, lo, i)
                        || (t[i] == ProperNoun && (i == lo || t[i - 1] != Preposition))
                })?;
                let passive = passive_participle(w, t, lo, v);
                let lemma = lemma(lex, &w[v], &t[v]);
                let role = match lemma.as_str() {
                    _ if passive => Role::Theme,
                    "be" | "fall" | "break" | "arrive" | "exist" => Role::Theme,
                    "have" | "own" => Role::Possessor,
                    "see" | "hear" | "feel" | "know" | "like" | "love" => Role::Experiencer,
                    _ => Role::Agent,
                };
                let mut clause = Clause {
                    predicate: v,
                    lemma,
                    passive,
                    subject: argument(t, lo, subject, role),
                    object: None,
                    indirect_object: None,
                    by_agent: None,
                    complement: None,
                    obliques: Vec::new(),
                };
                if passive {
                    clause.by_agent = (v + 1..hi)
                        .find(|&i| w[i] == "by")
                        .and_then(|by| nominal(t, by + 1, hi, Role::Agent));
                } else if t[v] == VerbBe {
                    clause.complement =
                        nominal(t, v + 1, hi, Role::Theme)
                            .map(|a| a.head)
                            .or_else(|| {
                                (v + 1..hi)
                                    .take_while(|&j| t[j] != Preposition)
                                    .find(|&j| matches!(t[j], Adjective | Unknown))
                            });
                } else {
                    clause.object = nominal(t, v + 1, hi, Role::Theme);
                    // In "the bat had wings" the plural object can share
                    // its spelling with a third-person verb.
                    if clause.lemma == "have"
                        && v + 1 < hi
                        && t[v + 1] == VerbSg
                        && (lex.has_type(&w[v + 1], &NounPl)
                            || w[v + 1].strip_suffix('s').is_some_and(|base| {
                                lex.has_type(base, &NounSg)
                                    || lex
                                        .lookup(base)
                                        .is_some_and(|entry| !entry.part_of.is_empty())
                            }))
                    {
                        clause.object = Some(argument(t, v + 1, v + 1, Role::Theme));
                    }
                    if matches!(
                        clause.lemma.as_str(),
                        "give" | "send" | "show" | "lend" | "offer"
                    ) {
                        if let Some(first) = &clause.object {
                            let next = first.head + 1;
                            if next < hi && w[next] == "to" {
                                clause.indirect_object = nominal(t, next + 1, hi, Role::Recipient);
                            } else if let Some(second) = nominal(t, next, hi, Role::Theme) {
                                clause.indirect_object = clause.object.replace(second);
                                if let Some(recipient) = &mut clause.indirect_object {
                                    recipient.role = Role::Recipient;
                                }
                            }
                        }
                    }
                }
                for prep in v + 1..hi {
                    if t[prep] != Preposition
                        || (passive && w[prep] == "by")
                        || (w[prep] == "to" && clause.indirect_object.is_some())
                    {
                        continue;
                    }
                    let role = if passive
                        && clause.lemma == "make"
                        && matches!(w[prep].as_str(), "of" | "from")
                    {
                        Role::Material
                    } else {
                        Role::Oblique
                    };
                    let dependent = nominal(t, prep + 1, hi, role).or_else(|| {
                        // Material names such as "metal" can also be adjectives.
                        (role == Role::Material && prep + 1 < hi && t[prep + 1] == Adjective)
                            .then(|| argument(t, prep + 1, prep + 1, role))
                    });
                    if let Some(arg) = dependent {
                        clause.obliques.push((prep, arg));
                    }
                }
                Some(clause)
            })
            .collect()
    }
}
