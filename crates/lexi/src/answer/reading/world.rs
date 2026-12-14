//! A TOLERANT reader for short narratives about people, places and things.
//!
//! The other readers in this module are all-or-nothing: one sentence they
//! cannot apply rejects the whole passage, so a story with a single unfamiliar
//! turn of phrase is answered as though it were one statement. This one keeps
//! a world model — who is where, who holds what, who gave what to whom — and
//! applies each sentence to it on its own. A sentence it cannot interpret is
//! SKIPPED, not fatal; the passage is claimed only when most of it was
//! understood (see [`World::parse`]), so ordinary chat is not taken for a story.
//!
//! WHO DID WHAT comes from the engine's role analysis (`ValidationDetails::
//! clauses`), not from string prefixes, so any verb the engine can analyse is
//! available. The reader repairs the analysis only where it is known to fall
//! short, and each repair is local and named:
//!
//! - a coordinated subject ("John and Mary went") reaches the clause as its
//!   last conjunct, so the subject span is re-read for every name in it;
//! - a phrasal particle ("picked UP the milk") arrives as a preposition, so an
//!   `up`/`down` oblique is read as the object;
//! - negation ("is no longer in") and disjunction ("is either in X or Y") are
//!   not on the clause, so they are read from the words;
//! - the double object ("handed Jeff the football") keeps only the first.
//!
//! VERB CLASSES (motion, taking, dropping, giving) come from a few seed verbs
//! widened one hop through the engine's thesaurus, so "journey", "hurry" or
//! "fetch" need no entry here. Answers carry the sentences they rest on.
//!
//! `LEXI_WORLD_TRACE=1` prints each sentence as read or skipped, and the world
//! model when a question arrives — with `lexi_test`'s `probe_world` example,
//! that is how a wrong answer is traced to the sentence that caused it.

use std::collections::BTreeMap;

use lexicon_grammaticae::lexicon::{thesaurus, WordType};
use lexicon_grammaticae::roles::{Argument, Clause};
use lexicon_grammaticae::utils::split_sentences;
use lexicon_grammaticae::Validator;

/// Where a person is, as far as the passage says.
#[derive(Clone, Debug, PartialEq)]
enum Loc {
    At(String),
    NotAt(String),
    Either(String, String),
}

/// A fact with its place in the story. `time` orders events whose telling is
/// not chronological ("Yesterday Julie went…" told after "This morning…").
#[derive(Clone, Debug)]
struct Fact<T> {
    what: T,
    step: usize,
    time: u8,
}

/// An untimed event sorts by telling order alone.
const UNTIMED: u8 = u8::MAX;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Act {
    Move,
    Take,
    Drop,
    Give,
}

const SEEDS: &[(Act, &[&str])] = &[
    (Act::Give, &["give", "hand", "pass", "offer"]),
    (Act::Take, &["take", "get", "grab", "pick", "collect", "fetch", "obtain", "acquire"]),
    (Act::Drop, &["drop", "discard", "leave", "put", "abandon", "release"]),
    (Act::Move, &["go", "move", "travel", "journey", "walk", "run", "return", "head", "proceed"]),
];

/// The classes a verb lemma belongs to: a seed itself, or a verb whose own
/// thesaurus synonyms include a seed. Several can apply ("get" takes and
/// arrives); the clause's arguments decide which.
fn classes(lemma: &str) -> Vec<Act> {
    let synonyms = thesaurus::synonyms(lemma);
    SEEDS
        .iter()
        .filter(|(_, seeds)| seeds.contains(&lemma) || synonyms.iter().any(|s| seeds.contains(&s.as_str())))
        .map(|(act, _)| *act)
        .collect()
}

/// Story-relative time of a sentence, if it says.
fn time_of(words: &[String]) -> u8 {
    let has = |a: &str, b: &str| words.windows(2).any(|w| w[0] == a && w[1] == b);
    if words.iter().any(|w| w == "yesterday") {
        0
    } else if has("this", "morning") {
        1
    } else if has("this", "afternoon") {
        2
    } else if has("this", "evening") {
        3
    } else {
        UNTIMED
    }
}

const NUMBERS: [&str; 11] = [
    "none", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten",
];

fn bare(s: &str) -> &str {
    ["the ", "a ", "an "].iter().find_map(|p| s.strip_prefix(p)).unwrap_or(s)
}

#[derive(Clone, Debug, Default)]
pub(in crate::answer) struct World {
    /// Understood sentences; a fact's `step` indexes this.
    sentences: Vec<String>,
    /// Display form of each person's key ("mary" -> "Mary").
    names: BTreeMap<String, String>,
    people: BTreeMap<String, Vec<Fact<Loc>>>,
    holder: BTreeMap<String, Option<String>>,
    /// Where each thing has been, most recent last (in story time).
    things: BTreeMap<String, Vec<Fact<String>>>,
    /// (giver, thing, recipient, step)
    gives: Vec<(String, String, String, usize)>,
    /// The most recent actors, for "he"/"she"/"they".
    last: Vec<String>,
}

impl World {
    /// Read `raw` sentence by sentence. Claimed as a passage only when at
    /// least two sentences AND at least half of them were understood, and
    /// someone in it is somewhere — the guard that keeps a two-sentence chat
    /// turn from being treated as a story.
    pub(super) fn parse(raw: &str, v: &Validator) -> Option<Self> {
        let mut world = Self::default();
        let sentences = split_sentences(raw);
        for sentence in &sentences {
            let ok = world.read(sentence, v);
            if std::env::var_os("LEXI_WORLD_TRACE").is_some() {
                eprintln!("WORLD {} {sentence}", if ok { "ok  " } else { "SKIP" });
            }
            if ok {
                world.sentences.push(sentence.trim().to_string());
            }
        }
        let understood = world.sentences.len();
        (understood >= 2 && understood * 2 >= sentences.len() && !world.people.is_empty())
            .then_some(world)
    }

    fn read(&mut self, sentence: &str, v: &Validator) -> bool {
        let d = v.validate(sentence);
        let clauses = d.clauses(v.lexicon);
        let Some(c) = clauses.first() else { return false };
        let (words, tags) = (&d.words, &d.tags);
        let Some(actors) = self.actors(c, words, tags) else { return false };
        let time = time_of(words);
        let step = self.sentences.len();
        let phrase = |a: &Argument| -> String {
            let mut parts: Vec<&str> = a
                .modifiers
                .iter()
                .map(|&m| words[m].as_str())
                .filter(|w| !matches!(*w, "yesterday" | "there"))
                .collect();
            parts.push(&words[a.head]);
            parts.join(" ")
        };
        let oblique = |preps: &[&str]| {
            c.obliques
                .iter()
                .find(|(p, _)| preps.contains(&words[*p].as_str()))
                .map(|(_, a)| a)
        };

        if c.lemma == "be" {
            let Some(place) = oblique(&["in", "at", "inside"]).map(&phrase) else { return false };
            let negated = words.iter().any(|w| w == "not")
                || words.windows(2).any(|w| w[0] == "no" && w[1] == "longer");
            let loc = if words.iter().any(|w| w == "either") {
                // "either in the kitchen OR THE PARK": the alternative is not
                // on the clause, so take the noun after "or".
                let or = words.iter().position(|w| w == "or");
                let alt = or.and_then(|i| {
                    (i + 1..words.len()).find(|&j| matches!(tags[j], WordType::NounSg | WordType::NounPl))
                });
                match alt {
                    Some(j) => Loc::Either(place, words[j].clone()),
                    None => return false,
                }
            } else if negated {
                Loc::NotAt(place)
            } else {
                Loc::At(place)
            };
            for who in &actors {
                self.locate(who, loc.clone(), step, time);
            }
            self.last = actors;
            return true;
        }

        let acts = classes(&c.lemma);
        // The object, repairing a particle read as a preposition ("picked UP
        // the milk", "put DOWN the football"); "went BACK to" is not one.
        let object = c
            .object
            .as_ref()
            .filter(|o| !matches!(words[o.head].as_str(), "back" | "there" | "up" | "down" | "away"))
            .or_else(|| oblique(&["up", "down", "away"]))
            .map(&phrase);
        let to = oblique(&["to", "into", "towards", "toward"]).map(&phrase);
        let ok = if acts.contains(&Act::Give) {
            let recipient = c.indirect_object.as_ref().map(&phrase).or_else(|| to.clone());
            // "handed JEFF the football": the person landed in the object slot
            // and the thing was dropped. Recover the last noun after the verb.
            let (thing, recipient) = match (object, recipient) {
                (Some(o), Some(r)) => (o, r),
                (Some(o), None) if self.people.contains_key(&o) => {
                    let Some(j) = (c.predicate + 1..words.len())
                        .rev()
                        .find(|&j| matches!(tags[j], WordType::NounSg | WordType::NounPl) && words[j] != o)
                    else {
                        return false;
                    };
                    (words[j].clone(), o)
                }
                _ => return false,
            };
            let [giver] = actors.as_slice() else { return false };
            self.give(giver, &thing, &recipient, step, time);
            true
        } else if acts.contains(&Act::Take) && object.is_some() {
            let thing = object.unwrap_or_default();
            // "left the kitchen" is not dropping a thing.
            if self.is_place(&thing) {
                return false;
            }
            for who in &actors {
                self.take(who, &thing, step, time);
            }
            true
        } else if acts.contains(&Act::Drop) && object.is_some() {
            let thing = object.unwrap_or_default();
            if self.is_place(&thing) {
                return false;
            }
            for who in &actors {
                self.drop(who, &thing, step, time);
            }
            true
        } else if acts.contains(&Act::Move) {
            let Some(place) = to else { return false };
            for who in &actors {
                self.locate(who, Loc::At(place.clone()), step, time);
            }
            true
        } else {
            false
        };
        if ok {
            self.last = actors;
        }
        ok
    }

    /// The people a clause is about. Coordinated subjects are re-read from the
    /// subject span (the clause keeps only the last conjunct); pronouns resolve
    /// to the most recent actors.
    fn actors(&mut self, c: &Clause, words: &[String], tags: &[WordType]) -> Option<Vec<String>> {
        let head = words[c.subject.head].as_str();
        match head {
            "he" | "she" | "him" | "her" => return self.last.last().map(|w| vec![w.clone()]),
            "they" | "them" => return (!self.last.is_empty()).then(|| self.last.clone()),
            "i" | "you" | "we" | "it" => return None,
            _ => {}
        }
        let span = &words[..c.predicate];
        let names: Vec<usize> = if span.iter().any(|w| w == "and") {
            (0..c.predicate)
                .filter(|&i| matches!(tags[i], WordType::ProperNoun | WordType::NounSg | WordType::NounPl))
                .filter(|&i| !matches!(words[i].as_str(), "yesterday" | "morning" | "afternoon" | "evening"))
                .collect()
        } else {
            vec![c.subject.head]
        };
        let mut out = Vec::new();
        for i in names {
            // People are named; a noun subject is "the dog".
            let display = if tags[i] == WordType::ProperNoun {
                let mut s = words[i].clone();
                if let Some(f) = s.get_mut(..1) {
                    f.make_ascii_uppercase();
                }
                s
            } else {
                format!("the {}", words[i])
            };
            self.names.entry(words[i].clone()).or_insert(display);
            // Someone who only ever handles things is still someone the
            // passage is about ("Mary got the milk." — what is Mary carrying?).
            self.people.entry(words[i].clone()).or_default();
            out.push(words[i].clone());
        }
        (!out.is_empty()).then_some(out)
    }

    fn is_place(&self, word: &str) -> bool {
        self.people.values().flatten().any(|f| match &f.what {
            Loc::At(p) | Loc::NotAt(p) => p == word,
            Loc::Either(a, b) => a == word || b == word,
        })
    }

    /// Where `who` is now, in story time.
    fn current(&self, who: &str) -> Option<&Fact<Loc>> {
        self.people.get(who)?.iter().max_by_key(|f| (f.time, f.step))
    }

    fn place_of(&self, who: &str) -> Option<String> {
        match &self.current(who)?.what {
            Loc::At(p) => Some(p.clone()),
            _ => None,
        }
    }

    fn locate(&mut self, who: &str, loc: Loc, step: usize, time: u8) {
        if let Loc::At(place) = &loc {
            // Whatever they carry goes with them.
            let carried: Vec<String> = self
                .holder
                .iter()
                .filter(|(_, h)| h.as_deref() == Some(who))
                .map(|(t, _)| t.clone())
                .collect();
            for t in carried {
                self.things.entry(t).or_default().push(Fact { what: place.clone(), step, time });
            }
        }
        self.people.entry(who.into()).or_default().push(Fact { what: loc, step, time });
    }

    fn take(&mut self, who: &str, thing: &str, step: usize, time: u8) {
        self.holder.insert(thing.into(), Some(who.into()));
        if let Some(place) = self.place_of(who) {
            self.things.entry(thing.into()).or_default().push(Fact { what: place, step, time });
        } else {
            self.things.entry(thing.into()).or_default();
        }
    }

    fn drop(&mut self, who: &str, thing: &str, step: usize, time: u8) {
        if self.holder.get(thing).is_some_and(|h| h.as_deref() == Some(who)) {
            self.holder.insert(thing.into(), None);
        }
        if let Some(place) = self.place_of(who) {
            self.things.entry(thing.into()).or_default().push(Fact { what: place, step, time });
        }
    }

    fn give(&mut self, giver: &str, thing: &str, to: &str, step: usize, time: u8) {
        self.names.entry(to.into()).or_insert_with(|| {
            let mut s = to.to_string();
            if let Some(f) = s.get_mut(..1) {
                f.make_ascii_uppercase();
            }
            s
        });
        self.people.entry(to.into()).or_default();
        self.holder.insert(thing.into(), Some(to.into()));
        self.gives.push((giver.into(), thing.into(), to.into(), step));
        // A handoff puts both in the same place.
        if let Some(place) = self.place_of(giver) {
            self.locate(to, Loc::At(place), step, time);
        }
    }

    fn name(&self, key: &str) -> String {
        self.names.get(key).cloned().unwrap_or_else(|| key.to_string())
    }

    fn proof(&self, steps: impl IntoIterator<Item = usize>) -> String {
        let mut steps: Vec<usize> = steps.into_iter().collect();
        steps.sort_unstable();
        steps.dedup();
        steps.iter().map(|&i| self.sentences[i].as_str()).collect::<Vec<_>>().join(" ")
    }

    /// The key a question's noun phrase names: a person, or a thing (exactly,
    /// or as the head of a longer description).
    fn person_key(&self, phrase: &str) -> Option<String> {
        let p = bare(phrase.trim());
        self.people.contains_key(p).then(|| p.to_string())
    }

    fn thing_key(&self, phrase: &str) -> Option<String> {
        let p = bare(phrase.trim());
        let suffix = format!(" {p}");
        let mut keys = self.things.keys().filter(|k| k.as_str() == p || k.ends_with(&suffix));
        let first = keys.next()?.clone();
        keys.next().is_none().then_some(first)
    }

    /// The distinct places, in story time, a person or thing has been.
    fn path(&self, key: &str) -> Vec<(String, usize)> {
        let mut facts: Vec<(u8, usize, String)> = if let Some(fs) = self.people.get(key) {
            fs.iter()
                .filter_map(|f| match &f.what {
                    Loc::At(p) => Some((f.time, f.step, p.clone())),
                    _ => None,
                })
                .collect()
        } else {
            self.things.get(key).map_or_else(Vec::new, |fs| {
                fs.iter().map(|f| (f.time, f.step, f.what.clone())).collect()
            })
        };
        facts.sort_by_key(|(t, s, _)| (*t, *s));
        let mut out: Vec<(String, usize)> = Vec::new();
        for (_, step, place) in facts {
            if out.last().is_none_or(|(p, _)| *p != place) {
                out.push((place, step));
            }
        }
        out
    }

    pub(super) fn answer(&mut self, q: &str) -> Option<(String, String)> {
        let q = q.trim().trim_end_matches('?').trim();
        if std::env::var_os("LEXI_WORLD_TRACE").is_some() {
            eprintln!("WORLD Q {q:?}\n  people {:?}\n  things {:?}\n  holder {:?}", self.people, self.things, self.holder);
        }

        if let Some(rest) = q.strip_prefix("where was ") {
            let (who, place) = rest.split_once(" before ")?;
            let place = bare(place);
            let key = self.person_key(who).or_else(|| self.thing_key(who))?;
            let path = self.path(&key);
            let i = path.iter().rposition(|(p, _)| p == place)?;
            let (prev, s1) = path.get(i.checked_sub(1)?)?;
            let subject = self.display(&key);
            return Some((
                format!("Before that, {subject} was in the {prev}."),
                self.proof([*s1, path[i].1]),
            ));
        }
        if let Some(who) = q.strip_prefix("where is ") {
            if let Some(key) = self.person_key(who) {
                let fact = self.current(&key)?;
                let name = self.name(&key);
                let reply = match &fact.what {
                    Loc::At(p) => format!("{name} is in the {p}."),
                    Loc::NotAt(p) => format!("The passage only says {name} is not in the {p}."),
                    Loc::Either(a, b) => format!("{name} is either in the {a} or the {b}."),
                };
                return Some((reply, self.proof([fact.step])));
            }
            let key = self.thing_key(who)?;
            let path = self.path(&key);
            let (place, step) = path.last()?;
            return Some((format!("The {key} is in the {place}."), self.proof([*step])));
        }
        if let Some(rest) = q.strip_prefix("is ") {
            let (who, place) = rest.split_once(" in ")?;
            let place = bare(place);
            let key = self.person_key(who)?;
            let fact = self.current(&key)?;
            let name = self.name(&key);
            let reply = match &fact.what {
                Loc::At(p) if p == place => format!("Yes, {name} is in the {p}."),
                Loc::At(p) => format!("No, {name} is in the {p}."),
                Loc::NotAt(p) if p == place => format!("No, {name} is not in the {p}."),
                Loc::NotAt(p) => format!("Maybe — I only know {name} is not in the {p}."),
                Loc::Either(a, b) if a == place || b == place => {
                    format!("Maybe — {name} is either in the {a} or the {b}.")
                }
                Loc::Either(a, b) => format!("No, {name} is either in the {a} or the {b}."),
            };
            return Some((reply, self.proof([fact.step])));
        }
        if let Some(who) = q
            .strip_prefix("how many objects is ")
            .or_else(|| q.strip_prefix("how many things is "))
            .and_then(|s| s.strip_suffix(" carrying").or_else(|| s.strip_suffix(" holding")))
        {
            let key = self.person_key(who)?;
            let carried = self.carried(&key);
            let name = self.name(&key);
            let reply = match carried.len() {
                0 => format!("None — {name} is not carrying anything."),
                n => format!("{} — {name} is carrying {}.", capital(NUMBERS.get(n).copied().unwrap_or("several")), self.list(&carried)),
            };
            return Some((reply, self.carry_proof(&carried)));
        }
        if let Some(who) = q
            .strip_prefix("what is ")
            .and_then(|s| s.strip_suffix(" carrying").or_else(|| s.strip_suffix(" holding")))
        {
            let key = self.person_key(who)?;
            let carried = self.carried(&key);
            let name = self.name(&key);
            let reply = if carried.is_empty() {
                format!("Nothing — {name} is not carrying anything.")
            } else {
                format!("{name} is carrying {}.", self.list(&carried))
            };
            return Some((reply, self.carry_proof(&carried)));
        }
        self.answer_give(q)
    }

    fn display(&self, key: &str) -> String {
        if self.people.contains_key(key) { self.name(key) } else { format!("the {key}") }
    }

    fn carried(&self, who: &str) -> Vec<String> {
        self.holder
            .iter()
            .filter(|(_, h)| h.as_deref() == Some(who))
            .map(|(t, _)| t.clone())
            .collect()
    }

    fn list(&self, things: &[String]) -> String {
        things.iter().map(|t| format!("the {t}")).collect::<Vec<_>>().join(" and ")
    }

    fn carry_proof(&self, things: &[String]) -> String {
        let steps = things
            .iter()
            .filter_map(|t| self.things.get(t))
            .flat_map(|fs| fs.iter().map(|f| f.step));
        let proof = self.proof(steps);
        if proof.is_empty() { "Nobody in the passage is holding anything for them.".into() } else { proof }
    }

    /// "Who gave the football?", "Who received the football?", "What did
    /// Fred give to Jeff?", "Who gave the football to Jeff?", "Who did Fred
    /// give the football to?" — the LATEST matching handoff. The reply names
    /// only what was asked; the handoff itself is the evidence.
    fn answer_give(&self, q: &str) -> Option<(String, String)> {
        type Give = (String, String, String, usize);
        let latest = |f: &dyn Fn(&Give) -> bool| self.gives.iter().rev().find(|g| f(g)).cloned();
        let say = |text: String, g: &Give| Some((text, self.proof([g.3])));
        if let Some(rest) = q.strip_prefix("who gave ") {
            let g = match rest.split_once(" to ") {
                Some((thing, to)) => {
                    let (thing, to) = (bare(thing), bare(to));
                    latest(&|g| g.1 == thing && g.2 == to)?
                }
                None => {
                    let thing = bare(rest);
                    latest(&|g| g.1 == thing)?
                }
            };
            return say(format!("{} did.", self.name(&g.0)), &g);
        }
        if let Some(rest) = q.strip_prefix("who received ") {
            let thing = bare(rest);
            let g = latest(&|g| g.1 == thing)?;
            return say(format!("{} did.", self.name(&g.2)), &g);
        }
        if let Some(rest) = q.strip_prefix("what did ") {
            let (giver, to) = rest.split_once(" give to ")?;
            let g = latest(&|g| g.0 == giver && g.2 == to)?;
            return say(format!("The {}.", g.1), &g);
        }
        if let Some(rest) = q.strip_prefix("who did ") {
            let (giver, thing) = rest.strip_suffix(" to")?.split_once(" give ")?;
            let thing = bare(thing);
            let g = latest(&|g| g.0 == giver && g.1 == thing)?;
            return say(format!("To {}.", self.name(&g.2)), &g);
        }
        None
    }
}

fn capital(s: &str) -> String {
    let mut c = s.chars();
    c.next().map_or_else(String::new, |f| f.to_uppercase().chain(c).collect())
}
