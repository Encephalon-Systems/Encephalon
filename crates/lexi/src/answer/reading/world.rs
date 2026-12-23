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
use lexicon_grammaticae::{get_semantic_field, Lexicon, SemanticField};
use lexicon_logos::rankings::{Ranking, Rankings};

use super::comparisons::FORMS;
use super::super::needs;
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
    /// "Winona is a sheep", "Cats are mammals": an individual or a kind ->
    /// (its kind, step). Kinds are keyed SINGULAR, so the chain can be walked.
    kinds: BTreeMap<String, (String, usize)>,
    /// "Bernhard is white", "Swans are white": adjectives stated of an
    /// individual or a kind.
    traits: BTreeMap<String, Vec<(String, usize)>>,
    /// "Sheep are afraid of wolves": (subject, "afraid of", object, step).
    relations: Vec<(String, String, String, usize)>,
    /// Surface form -> key ("wolves" -> "wolf"), so a question can name a
    /// kind in the plural without the answerer needing the lexicon.
    aliases: BTreeMap<String, String>,
    /// Strict orderings — left/right, above/below, and every comparative pair
    /// the comparisons reader knows — kept by Logos, which derives transitive
    /// answers WITH their chain and earns a No only from the reverse chain.
    orders: Rankings,
    ordered: bool,
    /// Grid alignments: a vertical statement ("A is below B") puts A and B in
    /// the same COLUMN, a horizontal one in the same ROW. Keyed by the axis
    /// the alignment helps answer: (axis, a, b, sentence).
    aligned: Vec<(usize, String, String, String)>,
    /// A compass MAP: (a, direction, b, sentence) for "a is <direction> of b".
    /// Adjacency, not an ordering — "the hallway is west of the bedroom" and
    /// "the bedroom is west of the kitchen" do NOT make the hallway the thing
    /// west of the kitchen — so it is kept apart from `orders`.
    map: Vec<(String, &'static str, String, String)>,
}

const COMPASS: [(&str, &str); 4] = [("north", "south"), ("south", "north"), ("east", "west"), ("west", "east")];

fn opposite(direction: &str) -> Option<&'static str> {
    COMPASS.iter().find(|(d, _)| *d == direction).map(|(_, o)| *o)
}

/// An ordering phrase as the passage states it: (phrase, axis, the subject
/// ranks HIGH). The comparative pairs come from the comparisons reader's
/// table, so both readers agree on what "taller" means; "fits inside" is the
/// size axis read downwards, so it combines with "bigger than". Longest
/// phrases first, so "fits inside" wins over "fits in".
fn order_phrases() -> Vec<(String, usize, bool)> {
    let horizontal = FORMS.len();
    let vertical = horizontal + 1;
    let size = FORMS.iter().position(|f| f[0] == "bigger").unwrap_or(0);
    let mut out: Vec<(String, usize, bool)> = vec![
        ("to the right of".into(), horizontal, true),
        ("to the left of".into(), horizontal, false),
        ("above".into(), vertical, true),
        ("below".into(), vertical, false),
        ("larger than".into(), size, true),
    ];
    for (axis, forms) in FORMS.iter().enumerate() {
        out.push((format!("{} than", forms[0]), axis, true));
        out.push((format!("{} than", forms[1]), axis, false));
    }
    for fit in ["fits inside", "fits in", "fit inside", "fit in"] {
        out.push((fit.into(), size, false));
    }
    out.sort_by_key(|(p, ..)| std::cmp::Reverse(p.len()));
    out
}

/// A plain noun phrase naming one thing: one to four words, letters only,
/// not a pronoun. Returns it without its article.
fn entity(phrase: &str) -> Option<&str> {
    // Case-insensitive: the subject opens the sentence, so its article is
    // capitalised ("The triangle"), and `bare` alone would keep it.
    let t = phrase.trim();
    let p = ["the ", "a ", "an "]
        .iter()
        .find(|a| t.len() > a.len() && t[..a.len()].eq_ignore_ascii_case(a))
        .map_or(t, |a| &t[a.len()..]);
    let words: Vec<&str> = p.split_whitespace().collect();
    ((1..=4).contains(&words.len())
        && words.iter().all(|w| w.chars().all(char::is_alphabetic))
        && !matches!(p.to_lowercase().as_str(), "it" | "he" | "she" | "they" | "we" | "i" | "you"))
    .then_some(p)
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
        let about_something = !world.people.is_empty() || world.ordered || !world.map.is_empty();
        (understood >= 2 && understood * 2 >= sentences.len() && about_something).then_some(world)
    }

    fn read(&mut self, sentence: &str, v: &Validator) -> bool {
        if self.read_order(sentence) || self.read_map(sentence) {
            return true;
        }
        let d = v.validate(sentence);
        let clauses = d.clauses(v.lexicon);
        let Some(c) = clauses.first() else { return false };
        let (words, tags) = (&d.words, &d.tags);
        let located = c
            .obliques
            .iter()
            .any(|(p, _)| matches!(words[*p].as_str(), "in" | "at" | "inside"));
        if c.lemma == "be" && c.complement.is_some() && !located {
            return self.read_copula(c, words, tags, v.lexicon);
        }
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
            // "left his keys IN THE KITCHEN": the clause says where, so the
            // person was there when they let go of it — even when the story
            // opens with it and nobody has been placed yet. Only a room-like
            // "in/at/inside": "put the cup on the table" is not being AT it.
            if let Some(place) = oblique(&["in", "at", "inside"]).map(&phrase) {
                for who in &actors {
                    self.locate(who, Loc::At(place.clone()), step, time);
                }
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

    /// A copular sentence about an individual or a kind: "X is a Y", "Ys are
    /// Zs", "X is ADJ", "Ys are ADJ PREP Zs". A negated one is skipped rather
    /// than recorded backwards — "Winona is not a sheep" is not modelled, and
    /// reading it as "is a sheep" would be worse than not reading it.
    fn read_copula(&mut self, c: &Clause, words: &[String], tags: &[WordType], lex: &Lexicon) -> bool {
        if words.iter().any(|w| w == "not" || w == "never") {
            return false;
        }
        let head = c.subject.head;
        let subject = match tags[head] {
            WordType::ProperNoun => {
                self.names.entry(words[head].clone()).or_insert_with(|| capital(&words[head]));
                self.people.entry(words[head].clone()).or_default();
                words[head].clone()
            }
            WordType::NounSg | WordType::NounPl => self.kind_key(&words[head], lex),
            _ => return false,
        };
        let Some(comp) = c.complement else { return false };
        let step = self.sentences.len();
        match tags[comp] {
            WordType::NounSg | WordType::NounPl => {
                let kind = self.kind_key(&words[comp], lex);
                self.kinds.insert(subject, (kind, step));
            }
            WordType::Adjective => match c.obliques.first() {
                Some((p, object)) => {
                    let predicate = format!("{} {}", words[comp], words[*p]);
                    let object = self.kind_key(&words[object.head], lex);
                    self.relations.push((subject, predicate, object, step));
                }
                None => self.traits.entry(subject).or_default().push((words[comp].clone(), step)),
            },
            _ => return false,
        }
        true
    }

    /// "The triangle is to the left of the red square.", "The chocolate fits
    /// inside the box." Read from the WORDS against a closed table of
    /// ordering phrases rather than from the role analysis, because both the
    /// phrase ("to the left of") and the entities ("the box of chocolates")
    /// span several words that the clause splits across obliques.
    fn read_order(&mut self, sentence: &str) -> bool {
        let text = sentence.trim().trim_end_matches(['.', '!']);
        let lower = text.to_lowercase();
        for (phrase, axis, high) in order_phrases() {
            let copular = format!(" is {phrase} ");
            let verbal = format!(" {phrase} ");
            let at = lower
                .find(&copular)
                .map(|i| (i, copular.len()))
                .or_else(|| phrase.starts_with("fit").then(|| lower.find(&verbal).map(|i| (i, verbal.len()))).flatten());
            let Some((i, len)) = at else { continue };
            // Same byte offsets in the original: keep the passage's casing.
            let (Some(a), Some(b)) = (entity(&text[..i]), entity(&text[i + len..])) else {
                return false;
            };
            let (hi, lo) = if high { (a, b) } else { (b, a) };
            self.orders.record(axis, hi, lo, format!("{text}."));
            // A spatial statement on one axis aligns the pair on the other.
            let horizontal = FORMS.len();
            if axis == horizontal || axis == horizontal + 1 {
                let other = if axis == horizontal { horizontal + 1 } else { horizontal };
                self.aligned.push((other, a.to_lowercase(), b.to_lowercase(), format!("{text}.")));
            }
            self.ordered = true;
            return true;
        }
        false
    }

    /// "The hallway is east of the bathroom." — one map edge.
    fn read_map(&mut self, sentence: &str) -> bool {
        let text = sentence.trim().trim_end_matches(['.', '!']);
        let lower = text.to_lowercase();
        for (direction, _) in COMPASS {
            let Some(i) = lower.find(&format!(" is {direction} of ")) else { continue };
            let len = direction.len() + 8;
            let (Some(a), Some(b)) = (entity(&text[..i]), entity(&text[i + len..])) else {
                return false;
            };
            self.map.push((a.to_lowercase(), direction, b.to_lowercase(), format!("{text}.")));
            return true;
        }
        false
    }

    /// Every step out of `place`: (direction you walk, where you arrive,
    /// the sentence that says so). "A is east of B" lets you walk east from B
    /// to A, and west from A to B.
    fn exits(&self, place: &str) -> Vec<(&'static str, String, String)> {
        let mut out = Vec::new();
        for (a, direction, b, sentence) in &self.map {
            if b == place {
                out.push((*direction, a.clone(), sentence.clone()));
            }
            if a == place {
                if let Some(back) = opposite(direction) {
                    out.push((back, b.clone(), sentence.clone()));
                }
            }
        }
        out
    }

    /// Task 4: "What is west of the kitchen?" / "What is the bathroom east
    /// of?" — one hop. Task 19: "How do you go from the bathroom to the
    /// hallway?" — the SHORTEST route, its directions in walking order.
    /// And "Is the kitchen north of the garden?", which only a stated edge can
    /// answer: the map is adjacency, so no chain makes it true or false.
    fn answer_map(&self, q: &str) -> Option<(String, String)> {
        if self.map.is_empty() {
            return None;
        }
        let place = |p: &str| entity(p).map(str::to_lowercase);
        let named = |p: &str| format!("The {p}.");
        if let Some(rest) = q.strip_prefix("how do you go from ").or_else(|| q.strip_prefix("how do you get from ")) {
            let (from, to) = rest.split_once(" to ")?;
            let (from, to) = (place(from)?, place(to)?);
            let mut seen = vec![from.clone()];
            let mut queue = std::collections::VecDeque::from([(from, Vec::<(&str, String)>::new())]);
            while let Some((here, route)) = queue.pop_front() {
                if here == to {
                    if route.is_empty() {
                        return Some(("You are already there.".into(), String::new()));
                    }
                    let steps: Vec<&str> = route.iter().map(|(d, _)| *d).collect();
                    let evidence: Vec<String> = route.iter().map(|(_, s)| s.clone()).collect();
                    return Some((format!("Go {}.", steps.join(", then ")), evidence.join(" ")));
                }
                for (direction, next, sentence) in self.exits(&here) {
                    if !seen.contains(&next) {
                        seen.push(next.clone());
                        let mut r = route.clone();
                        r.push((direction, sentence));
                        queue.push_back((next, r));
                    }
                }
            }
            return Some(("I don't know a way there from the passage.".into(), String::new()));
        }
        if let Some(rest) = q.strip_prefix("is ") {
            for (direction, _) in COMPASS {
                let Some((a, b)) = rest.split_once(&format!(" {direction} of ")) else { continue };
                let (a, b) = (place(a)?, place(b)?);
                // Walking `direction` from b reaches a: yes. Walking it from b
                // reaches somewhere ELSE, or a lies the other way: no — a map
                // cell has one neighbour per side. Nothing stated: unknown.
                let exits = self.exits(&b);
                let reply = match exits.iter().find(|(d, ..)| *d == direction) {
                    Some((_, n, s)) if *n == a => (format!("Yes, the {a} is {direction} of the {b}."), s.clone()),
                    Some((_, n, s)) => (format!("No, the {n} is {direction} of the {b}."), s.clone()),
                    None => match exits.iter().find(|(_, n, _)| *n == a) {
                        Some((d, _, s)) => (format!("No, the {a} is {d} of the {b}."), s.clone()),
                        None => ("I don't know — the passage doesn't place them side by side.".into(), String::new()),
                    },
                };
                return Some(reply);
            }
            return None;
        }
        let rest = q.strip_prefix("what is ")?;
        for (direction, _) in COMPASS {
            // "what is west of the kitchen": the place whose WEST neighbour…
            if let Some(b) = rest.strip_prefix(&format!("{direction} of ")) {
                let b = place(b)?;
                let (_, found, s) = self.exits(&b).into_iter().find(|(d, ..)| *d == direction)?;
                return Some((named(&found), s));
            }
            // "what is the bathroom east of": the place it is east OF, i.e.
            // walking the opposite way from it.
            if let Some(a) = rest.strip_suffix(&format!(" {direction} of")) {
                let a = place(a)?;
                let opp = opposite(direction)?;
                let (_, found, s) = self.exits(&a).into_iter().find(|(d, ..)| *d == opp)?;
                return Some((named(&found), s));
            }
        }
        None
    }

    /// "Is the pink rectangle to the right of the red square?", "Does the box
    /// fit in the chocolate?", "Is the chocolate bigger than the box?". Yes
    /// when a chain says so; No ONLY when the reverse chain does (a strict
    /// order is asymmetric); otherwise the passage does not say, and the
    /// reply says that rather than guessing a No.
    fn answer_order(&self, q: &str) -> Option<(String, String)> {
        if !self.ordered {
            return None;
        }
        // Superlatives: "who is the tallest", "which box is the lightest",
        // "which mountain is highest". The ranking's top, in either
        // direction, with the chain that puts it there; a tie or a gap in the
        // chain is "I don't know", as for a pair.
        let words: Vec<&str> = q.split_whitespace().collect();
        if matches!(words.first(), Some(&"who" | &"which" | &"what")) && words.contains(&"is") {
            if let Some((axis, inverse)) = words.last().and_then(|w| {
                FORMS.iter().enumerate().find_map(|(axis, f)| {
                    [f[2], f[3]].iter().position(|x| x == w).map(|i| (axis, i == 1))
                })
            }) {
                return Some(match self.orders.rank(axis, inverse, None) {
                    Ranking::Known { winner, evidence } => {
                        let name = self.orders.name(winner).unwrap_or(winner);
                        let shown = if name.starts_with(char::is_uppercase) { name.to_string() } else { format!("the {name}") };
                        (format!("{}.", capital(&shown)), evidence)
                    }
                    Ranking::Conflict(proof) => ("The passage contradicts itself about that.".into(), proof),
                    Ranking::Unknown => ("I don't know — the comparisons don't single one out.".into(), String::new()),
                });
            }
        }
        let (rest, verbal) = match q.strip_prefix("is ").or_else(|| q.strip_prefix("are ")) {
            Some(r) => (r, false),
            None => (q.strip_prefix("does ").or_else(|| q.strip_prefix("do "))?, true),
        };
        for (phrase, axis, high) in order_phrases() {
            if verbal != phrase.starts_with("fit") {
                continue;
            }
            let Some((a, b)) = rest.split_once(&format!(" {phrase} ")) else { continue };
            let (a, b) = (entity(a)?, entity(b)?);
            let show = |x: &str| {
                let name = self.orders.name(x).unwrap_or(x);
                if name.starts_with(char::is_uppercase) { name.to_string() } else { format!("the {name}") }
            };
            let (sa, sb) = (show(a), show(b));
            let fit = phrase.split_whitespace().last().unwrap_or("in");
            return Some(match self.orders.rank(axis, false, Some((a, b))) {
                Ranking::Known { winner, evidence } => {
                    let yes = winner.eq_ignore_ascii_case(a) == high;
                    let said = match (yes, verbal) {
                        (true, false) => format!("Yes, {sa} is {phrase} {sb}."),
                        (false, false) => format!("No, {sa} is not {phrase} {sb}."),
                        (true, true) => format!("Yes, {sa} fits {fit} {sb}."),
                        (false, true) => format!("No, {sa} does not fit {fit} {sb}."),
                    };
                    (capital(&said), evidence)
                }
                // Same column (or row) under the grid reading: neither is to
                // the left of the other.
                Ranking::Unknown if self.aligned_with(axis, a).iter().skip(1).any(|(m, _)| m.eq_ignore_ascii_case(b)) => {
                    let path = self
                        .aligned_with(axis, a)
                        .into_iter()
                        .find(|(m, _)| m.eq_ignore_ascii_case(b))
                        .map(|(_, p)| p.join(" "))
                        .unwrap_or_default();
                    let line = if axis == FORMS.len() { "column" } else { "row" };
                    (
                        capital(&format!("No, {sa} is not {phrase} {sb} — they are in the same {line}, assuming the shapes are lined up in a grid.")),
                        path,
                    )
                }
                Ranking::Unknown => match self.via_grid(axis, a, b) {
                    // The grid reading: bAbI's convention, and a child's
                    // picture of "the red square is below the blue square" —
                    // but an ASSUMPTION, so the reply says it is one.
                    Some((a_high, evidence)) => {
                        let yes = a_high == high;
                        let said = if yes {
                            format!("Yes, {sa} is {phrase} {sb}")
                        } else {
                            format!("No, {sa} is not {phrase} {sb}")
                        };
                        (format!("{} — assuming the shapes are lined up in a grid.", capital(&said)), evidence)
                    }
                    None => (
                        format!("I don't know — nothing in the passage relates {sa} and {sb} that way."),
                        "No chain of statements connects them on that dimension.".into(),
                    ),
                },
                Ranking::Conflict(proof) => ("The passage contradicts itself about that.".into(), proof),
            });
        }
        None
    }

    /// Everything aligned with `x` on `axis` (same column for the horizontal
    /// axis, same row for the vertical), each with the sentences that align
    /// it. `x` itself is included with no sentences.
    fn aligned_with(&self, axis: usize, x: &str) -> Vec<(String, Vec<String>)> {
        let mut out = vec![(x.to_lowercase(), Vec::new())];
        let mut i = 0;
        while i < out.len() {
            let (here, path) = out[i].clone();
            for (ax, a, b, sentence) in &self.aligned {
                let next = if *ax != axis { None } else if *a == here { Some(b) } else if *b == here { Some(a) } else { None };
                if let Some(n) = next {
                    if !out.iter().any(|(m, _)| m == n) {
                        let mut p = path.clone();
                        p.push(sentence.clone());
                        out.push((n.clone(), p));
                    }
                }
            }
            i += 1;
        }
        out
    }

    /// Decide `a` against `b` on a spatial axis by standing in for either
    /// with something in its column (or row): whether `a` ranks HIGH, and the
    /// evidence, alignments included.
    fn via_grid(&self, axis: usize, a: &str, b: &str) -> Option<(bool, String)> {
        let horizontal = FORMS.len();
        if axis != horizontal && axis != horizontal + 1 {
            return None;
        }
        for (a2, pa) in self.aligned_with(axis, a) {
            for (b2, pb) in self.aligned_with(axis, b) {
                if pa.is_empty() && pb.is_empty() || a2 == b2 {
                    continue;
                }
                if let Ranking::Known { winner, evidence } = self.orders.rank(axis, false, Some((&a2, &b2))) {
                    let mut all: Vec<String> = pa.iter().chain(&pb).cloned().collect();
                    all.push(evidence);
                    return Some((winner.eq_ignore_ascii_case(&a2), all.join(" ")));
                }
            }
        }
        None
    }

    /// The singular key of a kind noun, remembering the surface form.
    fn kind_key(&mut self, word: &str, lex: &Lexicon) -> String {
        let key = lex.singular_of(word);
        self.aliases.insert(word.to_string(), key.clone());
        key
    }

    fn key_of(&self, phrase: &str) -> String {
        let p = bare(phrase.trim());
        self.aliases.get(p).cloned().unwrap_or_else(|| p.to_string())
    }

    /// `key` and every kind above it, each with the step that says so —
    /// Emily -> cat -> mammal. Bounded, so a cyclic passage cannot hang it.
    fn chain(&self, key: &str) -> Vec<(String, Option<usize>)> {
        let mut out = vec![(key.to_string(), None)];
        while let Some((kind, step)) = self.kinds.get(&out.last().unwrap().0) {
            if out.iter().any(|(k, _)| k == kind) || out.len() > 16 {
                break;
            }
            out.push((kind.clone(), Some(*step)));
        }
        out
    }

    /// "What is Emily afraid of?" — the individual's own statement, else
    /// DEDUCTION down the kind chain: Emily is a cat, cats are afraid of
    /// wolves. The evidence is every link used.
    fn answer_relation(&self, who: &str, predicate: &str) -> Option<(String, String)> {
        let chain = self.chain(&self.key_of(who));
        for (depth, (subject, _)) in chain.iter().enumerate() {
            let Some((_, _, object, step)) = self
                .relations
                .iter()
                .rev()
                .find(|(s, p, _, _)| s == subject && p == predicate)
            else {
                continue;
            };
            let links = chain[..=depth].iter().filter_map(|(_, s)| *s);
            return Some((format!("{}.", capital(&with_article(object))), self.proof(links.chain([*step]))));
        }
        None
    }

    /// "What color is Brian?" — an adjective in the asked FIELD (from the
    /// engine's semantic-field map, so no colour list lives here). Own trait
    /// first, then DEDUCTION from a kind ("Swans are white"), and only then
    /// INDUCTION from another member of the same kind, which is reported as
    /// "probably" and names the member it rests on. Induction is weaker
    /// evidence, and the reply says so rather than stating it as fact.
    fn answer_trait(&self, who: &str, field: &SemanticField) -> Option<(String, String)> {
        let in_field = |key: &str| -> Option<(String, usize)> {
            self.traits
                .get(key)?
                .iter()
                .rev()
                .find(|(adj, _)| get_semantic_field(adj) == *field)
                .cloned()
        };
        let chain = self.chain(&self.key_of(who));
        for (depth, (subject, _)) in chain.iter().enumerate() {
            if let Some((adj, step)) = in_field(subject) {
                let links = chain[..=depth].iter().filter_map(|(_, s)| *s);
                return Some((format!("{}.", capital(&adj)), self.proof(links.chain([step]))));
            }
        }
        // Induction: the most common value among the other members of the
        // nearest kind (ties go to the latest stated).
        let (key, kind_step) = match chain.get(1) {
            Some((kind, Some(step))) => (kind.clone(), *step),
            _ => return None,
        };
        let me = &chain[0].0;
        let mut votes: BTreeMap<String, (usize, usize, String, usize, usize)> = BTreeMap::new();
        for (peer, (kind, peer_kind_step)) in &self.kinds {
            if kind != &key || peer == me {
                continue;
            }
            if let Some((adj, step)) = in_field(peer) {
                let v = votes.entry(adj).or_insert((0, 0, String::new(), 0, 0));
                v.0 += 1;
                if step >= v.1 {
                    *v = (v.0, step, peer.clone(), *peer_kind_step, step);
                }
            }
        }
        let (adj, (_, _, peer, peer_kind_step, trait_step)) =
            votes.into_iter().max_by_key(|(_, (n, latest, ..))| (*n, *latest))?;
        let peer = self.name(&peer);
        Some((
            format!("Probably {adj} — {peer} is also {}, and {peer} is {adj}.", with_article(&key)),
            self.proof([kind_step, peer_kind_step, trait_step]),
        ))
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

        if let Some(found) = self.answer_order(q).or_else(|| self.answer_map(q)).or_else(|| self.answer_motive(q)) {
            return Some(found);
        }
        // "what color is Brian" — the noun names a semantic field.
        if let Some((field_word, who)) = q.strip_prefix("what ").and_then(|r| r.split_once(" is ")) {
            if let Some(field) = field_named(field_word) {
                return self.answer_trait(who, &field);
            }
        }
        // "what is Emily afraid of", "what are sheep afraid of" — any
        // predicate the passage stated.
        if let Some(rest) = q.strip_prefix("what is ").or_else(|| q.strip_prefix("what are ")) {
            let predicate = self
                .relations
                .iter()
                .map(|(_, p, _, _)| p)
                .find(|p| rest.ends_with(&format!(" {p}")));
            if let Some(p) = predicate {
                let who = &rest[..rest.len() - p.len() - 1];
                return self.answer_relation(who, p);
            }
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
        // "Where are the keys?" / "Where are his keys?": a plural thing.
        if let Some(what) = q.strip_prefix("where are ") {
            let what = ["his ", "her ", "their "].iter().find_map(|p| what.strip_prefix(p)).unwrap_or(what);
            let key = self.thing_key(what)?;
            if self.holder.get(&key).is_some_and(Option::is_some) {
                return None;
            }
            let path = self.path(&key);
            let (place, step) = path.last()?;
            return Some((format!("The {key} are in the {place}."), self.proof([*step])));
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

    /// The needs a person's stated traits name, most recent first, each with
    /// the adjective as the passage said it and the sentence that said it.
    fn needs_of(&self, key: &str) -> Vec<(&'static needs::Need, String, usize)> {
        self.traits
            .get(key)
            .into_iter()
            .flatten()
            .rev()
            .filter_map(|(adj, step)| needs::need_named(adj).map(|n| (n, adj.clone(), *step)))
            .collect()
    }

    /// Task 20 — motives. "Where will Jason go?" predicts from a stated need
    /// (hedged: it is a guess about a choice); "Why did Jason go to the
    /// kitchen?" and "Why did Jason get the milk?" explain an act by the
    /// need it meets. The reply names only what was asked; the need, the
    /// commonsense step and the sentence are the evidence.
    fn answer_motive(&self, q: &str) -> Option<(String, String)> {
        let why = |n: &needs::Need, step: usize, tail: String| {
            format!("{} Someone {} wants to {}, and {tail}.", self.proof([step]), n.state, n.act)
        };
        if let Some(who) = q.strip_prefix("where will ").and_then(|r| r.strip_suffix(" go")) {
            let key = self.person_key(who)?;
            let name = self.name(&key);
            return Some(match self.needs_of(&key).first() {
                Some((n, _, step)) => (format!("Probably to the {}.", n.place), why(n, *step, n.because.to_string())),
                None => (format!("I don't know — the passage doesn't say what {name} needs."), String::new()),
            });
        }
        let rest = q.strip_prefix("why did ")?;
        let (who, act) = rest.split_once(' ')?;
        let key = self.person_key(who)?;
        let name = self.name(&key);
        let unknown = || (format!("I don't know — nothing in the passage says why {name} did that."), String::new());
        let gone = act
            .strip_prefix("go back to ")
            .or_else(|| act.strip_prefix("go to "))
            .or_else(|| act.strip_prefix("travel to "))
            .or_else(|| act.strip_prefix("journey to "))
            .or_else(|| act.strip_prefix("move to "));
        if let Some(place) = gone {
            let place = bare(place);
            return Some(
                self.needs_of(&key)
                    .into_iter()
                    .find(|(n, ..)| n.place == place)
                    .map_or_else(unknown, |(n, adj, step)| (format!("Because {name} is {adj}."), why(n, step, n.because.to_string()))),
            );
        }
        let thing = ["get ", "take ", "grab ", "pick up ", "fetch "]
            .iter()
            .find_map(|v| act.strip_prefix(v))
            .map(|t| bare(t.trim_end_matches(" up")))?;
        Some(
            self.needs_of(&key)
                .into_iter()
                .find(|(n, ..)| needs::serves(n, thing))
                .map_or_else(unknown, |(n, adj, step)| {
                    (format!("Because {name} is {adj}."), why(n, step, format!("{} is among {}", with_article(thing), n.things)))
                }),
        )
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

/// The semantic field a question's noun asks about ("what COLOR is …").
fn field_named(word: &str) -> Option<SemanticField> {
    match word {
        "color" | "colour" => Some(SemanticField::Color),
        "shape" => Some(SemanticField::Shape),
        _ => None,
    }
}

fn with_article(noun: &str) -> String {
    let article = if lexicon_grammaticae::utils::starts_with_vowel_sound(noun) { "an" } else { "a" };
    format!("{article} {noun}")
}

fn capital(s: &str) -> String {
    let mut c = s.chars();
    c.next().map_or_else(String::new, |f| f.to_uppercase().chain(c).collect())
}
