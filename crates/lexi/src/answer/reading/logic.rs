//! Quantifiers, syllogisms and negation over short passages: "All birds have
//! feathers. A robin is a bird. Does a robin have feathers?", "None of the
//! students were absent. Was any student absent?", "Jake did not go to the
//! park. Did Jake go to the park?".
//!
//! Every sentence becomes one of four claims about a PREDICATE (a verb lemma
//! plus its complement, normalised so "has feathers" and "have feathers" are
//! one thing, and "wearing a hat" and "without a hat" are each other's
//! negation):
//!
//! - a RULE about a kind: all/every/each (positive), no/none (negative);
//! - SOME of a kind, either way ("some are red", "the rest are green" — the
//!   rest are NOT red), and NOT ALL;
//! - MEMBERSHIP: "a robin is a bird", "Priya is a student in the class";
//! - a FACT about one individual, either way ("Jake did not go to the park").
//!
//! Answers follow the square of opposition, and as everywhere in Lexi a No
//! must be EARNED: it comes from a negative rule, a counterexample, a negated
//! fact, or — for "is this shape a square?" — modus tollens against a fact
//! that CONTRADICTS the rule (three sides is not four: a count is a single
//! value). Anything the claims do not settle falls through, unanswered here.

use lexicon_grammaticae::roles::verb_lemma;
use lexicon_grammaticae::utils::split_sentences;
use lexicon_grammaticae::{Validator, WordType};

#[derive(Clone, Debug, PartialEq)]
struct Pred {
    /// "have", "be", "breathe", "go"; possession verbs (have, wear, carry,
    /// hold) and "be with" all become "with".
    verb: String,
    /// Content of the complement, articles dropped: ["four", "sides"].
    rest: Vec<String>,
    positive: bool,
}

#[derive(Clone, Debug)]
enum Claim {
    /// all/every/each Kind Pred (pred.positive), or no/none (negative).
    Rule { kind: String, pred: Pred },
    Some { kind: String, pred: Pred },
    NotAll { kind: String, pred: Pred },
    Member { who: String, kind: String },
    Fact { who: String, pred: Pred },
}

#[derive(Clone, Debug)]
pub(super) struct Logic {
    claims: Vec<(Claim, String)>,
    pending_question: Option<(String, String)>,
}

const NUMBERS: &[&str] = &["one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten"];
const POSSESS: &[&str] = &["have", "wear", "carry", "hold", "own"];

fn words(s: &str) -> Vec<String> {
    s.split(|c: char| !c.is_alphanumeric() && c != '\'').filter(|w| !w.is_empty()).map(str::to_lowercase).collect()
}

/// A noun phrase as a kind key: articles dropped, the head singular,
/// modifiers kept ("the students in the class" -> "student in the class").
fn kind_key(v: &Validator, phrase: &[String]) -> String {
    let mut ws: Vec<&String> = phrase.iter().filter(|w| !matches!(w.as_str(), "the" | "a" | "an" | "of" | "this" | "that")).collect();
    // "a KIND OF gadget" is a gadget: filed as "kind gadget" it met no rule.
    if ws.len() > 1 && matches!(ws[0].as_str(), "kind" | "type" | "sort" | "kinds" | "types" | "sorts") {
        ws.remove(0);
    }
    let head = ws.iter().position(|w| w.as_str() == "in" || w.as_str() == "on").map_or(ws.len(), |p| p).saturating_sub(1);
    ws.iter()
        .enumerate()
        .map(|(i, w)| if i == head { v.lexicon.singular_of(w) } else { (*w).clone() })
        .collect::<Vec<_>>()
        .join(" ")
}

fn individual(phrase: &[String]) -> String {
    phrase.iter().filter(|w| !matches!(w.as_str(), "a" | "an" | "the")).cloned().collect::<Vec<_>>().join(" ")
}

impl Logic {
    /// The lemma of `w` if it can be a verb. The auxiliaries fold to their
    /// base ("has" and "have" are one predicate), and an -ing form, which
    /// the lexicon derives on the fly rather than registering, is traced
    /// back to its base: wearing -> wear, making -> make, sitting -> sit.
    pub(super) fn verb_at(v: &Validator, w: &str) -> Option<String> {
        match w {
            "is" | "are" | "was" | "were" | "am" | "be" | "been" => return Some("be".into()),
            "has" | "have" | "had" => return Some("have".into()),
            "does" | "do" | "did" => return Some("do".into()),
            _ => {}
        }
        const VERBS: [WordType; 5] = [WordType::VerbBe, WordType::VerbPast, WordType::VerbSg, WordType::VerbPl, WordType::VerbBase];
        if let Some(t) = VERBS.iter().find(|t| v.lexicon.has_type(w, t)) {
            return Some(verb_lemma(v.lexicon, w, t));
        }
        let stem = w.strip_suffix("ing").filter(|s| s.len() >= 2)?;
        let undoubled = stem.len() >= 3 && stem.as_bytes()[stem.len() - 1] == stem.as_bytes()[stem.len() - 2];
        [stem.to_string(), format!("{stem}e"), if undoubled { stem[..stem.len() - 1].to_string() } else { String::new() }]
            .into_iter()
            .find(|b| !b.is_empty() && v.lexicon.has_type(b, &WordType::VerbBase))
    }

    /// Can `ws[i]` be the clause's verb? Not if a determiner or preposition
    /// sits right before it: "every player on the TEAM wears", "in the
    /// ROOM" — there it is the head of a noun phrase, whatever else it can
    /// be.
    fn verb_here(v: &Validator, ws: &[String], i: usize) -> bool {
        const NP_OPENERS: &[&str] = &["the", "a", "an", "this", "that", "these", "those", "my", "his", "her", "their", "our", "its", "in", "on", "at", "of", "with", "for", "from"];
        Self::verb_at(v, &ws[i]).is_some() && !(i > 0 && NP_OPENERS.contains(&ws[i - 1].as_str()))
    }

    /// The predicate starting at `words[i]` (a verb, an auxiliary or "not").
    fn pred(v: &Validator, ws: &[String]) -> Option<Pred> {
        let mut positive = true;
        let mut i = 0;
        // did not go / was not / were wearing / is cut
        let mut lemma = Self::verb_at(v, ws.get(i)?)?;
        loop {
            match ws.get(i + 1).map(String::as_str) {
                Some("not") => {
                    positive = false;
                    i += 1;
                }
                Some(next) if matches!(lemma.as_str(), "do" | "be" | "have") => {
                    // An auxiliary only if the next word is a verb form that
                    // is not also the complement ("is red" stays be + red).
                    let is_participle = (next.ends_with("ing") || lemma == "do") && Self::verb_at(v, next).is_some();
                    if is_participle {
                        lemma = Self::verb_at(v, next).unwrap_or(lemma);
                        i += 1;
                        if lemma == "be" {
                            continue;
                        }
                    }
                    break;
                }
                _ => break,
            }
            if !matches!(lemma.as_str(), "do" | "be" | "have") {
                break;
            }
        }
        let mut rest: Vec<String> = ws[i + 1..]
            .iter()
            .filter(|w| !matches!(w.as_str(), "a" | "an" | "the" | "today"))
            .cloned()
            .collect();
        let mut verb = lemma;
        // "without a hat" is the negation of "with a hat"; possession verbs
        // ("has a hat", "was wearing a hat") are "with a hat".
        if verb == "be" && rest.first().is_some_and(|w| w == "without") {
            rest.remove(0);
            verb = "with".into();
            positive = !positive;
        } else if verb == "be" && rest.first().is_some_and(|w| w == "with") {
            rest.remove(0);
            verb = "with".into();
        } else if POSSESS.contains(&verb.as_str()) {
            verb = "with".into();
        }
        // Singular and bare plural objects can describe the same property.
        // Never discard numbers or modifiers in counted noun phrases.
        if verb == "with" && rest.len() == 1 {
            rest[0] = v.lexicon.singular_of(&rest[0]);
        }
        Some(Pred { verb, rest, positive })
    }

    fn sentence(v: &Validator, s: &str) -> Vec<Claim> {
        let ws = words(s);
        let n = ws.len();
        if n < 3 {
            return Vec::new();
        }
        let verb_index = |from: usize| (from..n).find(|&i| Self::verb_here(v, &ws, i));
        let first = ws[0].as_str();
        // not all Xs are P
        if first == "not" && ws.get(1).is_some_and(|w| w == "all") {
            // The kind is at least one word ("not all FRUITS are", where
            // fruits can also be a verb).
            let vi = verb_index(3);
            if let Some(vi) = vi {
                if let Some(pred) = Self::pred(v, &ws[vi..]) {
                    return vec![Claim::NotAll { kind: kind_key(v, &ws[2..vi]), pred }];
                }
            }
            return Vec::new();
        }
        // all / every / each / no / none of / some (of) / the rest
        let (quant, from) = match first {
            "all" | "every" | "each" => ("all", 1),
            "no" => ("no", 1),
            "none" if ws.get(1).is_some_and(|w| w == "of") => ("no", 2),
            "some" if ws.get(1).is_some_and(|w| w == "of") => ("some", 2),
            "some" => ("some", 1),
            "the" if ws.get(1).is_some_and(|w| w == "rest") => ("rest", 2),
            _ => ("", 0),
        };
        if !quant.is_empty() {
            let vi = (from + usize::from(quant != "rest")..n).find(|&i| Self::verb_here(v, &ws, i));
            let Some(vi) = vi else { return Vec::new() };
            let Some(mut pred) = Self::pred(v, &ws[vi..]) else { return Vec::new() };
            let kind = kind_key(v, &ws[from..vi]);
            return match quant {
                "all" => vec![Claim::Rule { kind, pred }],
                "no" => {
                    pred.positive = !pred.positive;
                    vec![Claim::Rule { kind, pred }]
                }
                "some" => vec![Claim::Some { kind, pred }],
                // "the rest are green": the kind is the last SOME's, and the
                // rest are not what the some were. Resolved in `parse`.
                _ => vec![Claim::Some { kind: String::new(), pred }],
            };
        }
        // A BARE PLURAL subject is a generic — "Gadgets are useful." is a
        // rule about every gadget, the way people most often state one. Read
        // as a fact about an individual named "gadgets", it met no member.
        // A plural only (singular_of moves it), and no name: "James is…" is
        // not the plural of anything the lexicon registers.
        if Self::verb_here(v, &ws, 1) && v.lexicon.singular_of(first) != first {
            if let Some(pred) = Self::pred(v, &ws[1..]) {
                return vec![Claim::Rule { kind: kind_key(v, &ws[..1]), pred }];
            }
        }
        // Membership: "a robin is a bird", "Priya is a student in the class".
        // "I am an engineer." — the speaker, a member like anyone named.
        if let Some(is) = ws.iter().position(|w| w == "is" || w == "are" || (w == "am" && ws[0] == "i")) {
            if ws.get(is + 1).is_some_and(|w| matches!(w.as_str(), "a" | "an")) && is > 0 && !ws[..is].contains(&"not".to_string()) {
                return vec![Claim::Member { who: individual(&ws[..is]), kind: kind_key(v, &ws[is + 2..]) }];
            }
        }
        // A fact about one individual: "Jake did not go to the park", "This
        // shape has three sides".
        // The subject is a name, or a determiner and its noun ("this
        // shape" — whose noun may itself have a verb reading).
        let start = if matches!(first, "the" | "a" | "an" | "this" | "that" | "these" | "those" | "my" | "his" | "her" | "their") { 2 } else { 1 };
        if let Some(vi) = verb_index(start) {
            if let Some(pred) = Self::pred(v, &ws[vi..]) {
                return vec![Claim::Fact { who: individual(&ws[..vi]), pred }];
            }
        }
        Vec::new()
    }

    pub(super) fn parse(raw: &str, v: &Validator) -> Option<Self> {
        if raw.contains('?') {
            return None;
        }
        let mut claims: Vec<(Claim, String)> = Vec::new();
        let mut last_who: Option<String> = None;
        for s in split_sentences(raw) {
            let s = s.trim().to_string();
            for mut c in Self::sentence(v, &s) {
                match &mut c {
                    // "the rest are green" negates what the some were.
                    Claim::Some { kind, pred } if kind.is_empty() => {
                        let Some((Claim::Some { kind: k, pred: p }, _)) = claims.iter().rev().find(|(c, _)| matches!(c, Claim::Some { .. })) else { continue };
                        *kind = k.clone();
                        let mut not = p.clone();
                        not.positive = !not.positive;
                        let _ = pred;
                        c = Claim::Some { kind: kind.clone(), pred: not };
                    }
                    // "He stayed home": a pronoun is the last individual.
                    Claim::Fact { who, .. } if matches!(who.as_str(), "he" | "she" | "it" | "they") => {
                        if let Some(w) = &last_who {
                            *who = w.clone();
                        }
                    }
                    Claim::Fact { who, .. } | Claim::Member { who, .. } => last_who = Some(who.clone()),
                    _ => {}
                }
                claims.push((c, s.clone()));
            }
        }
        // For an unfamiliar noun, accept its regular plural only when
        // the passage itself supplies the singular in a membership claim.
        let local: std::collections::HashMap<_, _> = claims.iter().filter_map(|(c, _)| {
            let Claim::Member { kind, .. } = c else { return None };
            if kind.contains(' ') || kind.is_empty() { return None; }
            Some((lexicon_grammaticae::lexicon::plural_form(kind), kind.clone()))
        }).collect();
        for (claim, _) in &mut claims {
            if let Claim::Rule { kind, .. } = claim {
                if let Some(singular) = local.get(kind) {
                    *kind = singular.clone();
                }
            }
        }
        // Claimed when there is a quantified or membership claim, or a NEGATED
        // fact ("Jake did not go to the park") — a plain positive fact alone
        // is ordinary narrative and belongs to the other readers.
        let useful = claims.iter().any(|(c, _)| match c {
            Claim::Fact { pred, .. } => !pred.positive,
            _ => true,
        });
        if std::env::var_os("LEXI_LOGIC_TRACE").is_some() {
            for (c, s) in &claims {
                eprintln!("LOGIC {c:?}  <- {s}");
            }
        }
        useful.then_some(Self { claims, pending_question: None })
    }

    pub(super) fn quantified(&self) -> bool {
        self.claims.iter().any(|(c, _)| matches!(c, Claim::Rule { .. } | Claim::Some { .. } | Claim::NotAll { .. }))
    }

    pub(super) fn is_passage(&self) -> bool {
        self.quantified() && self.claims.iter().any(|(_, text)| text != &self.claims[0].1)
    }

    fn same(a: &Pred, b: &Pred) -> bool {
        a.verb == b.verb && a.rest == b.rest
    }

    /// "has three sides" against "has four sides": the same verb and noun
    /// with a different count. A count is one value, so they cannot both hold.
    fn contradicts(a: &Pred, b: &Pred) -> bool {
        if a.verb != b.verb || a.rest.len() != b.rest.len() || a.rest.is_empty() {
            return false;
        }
        let differ: Vec<usize> = (0..a.rest.len()).filter(|&i| a.rest[i] != b.rest[i]).collect();
        let count = |w: &str| NUMBERS.contains(&w) || w.parse::<u32>().is_ok();
        a.positive && b.positive && differ.len() == 1 && count(&a.rest[differ[0]]) && count(&b.rest[differ[0]])
    }

    fn kind_matches(rule: &str, asked: &str) -> bool {
        rule == asked || rule.starts_with(&format!("{asked} "))
    }

    fn kinds_of(&self, who: &str) -> Vec<(String, String)> {
        self.claims
            .iter()
            .filter_map(|(c, s)| match c {
                Claim::Member { who: w, kind } if w == who => Some((kind.clone(), s.clone())),
                _ => None,
            })
            .collect()
    }

    fn rules_for<'a>(&'a self, kind: &'a str) -> impl Iterator<Item = (&'a Pred, &'a String)> + 'a {
        self.claims.iter().filter_map(move |(c, s)| match c {
            Claim::Rule { kind: k, pred } if Self::kind_matches(k, kind) => Some((pred, s)),
            _ => None,
        })
    }

    fn yes_no(yes: bool, because: &[&String]) -> (String, String) {
        let label = if yes { "Yes" } else { "No" };
        // Quoted back to the user, the speaker's own sentence is theirs:
        // "I am an engineer." is "You are an engineer." from Lexi.
        let why: Vec<String> = because.iter().map(|s| to_second_person(s)).collect();
        (format!("{label} — {}", why.join(" ")), why.join(" "))
    }

    /// Resolve only subjects of yes/no questions within the active passage.
    pub(super) fn pronoun_question(&mut self, v: &Validator, q: &str) -> Option<(String, String)> {
        let pending = self.pending_question.take();
        let mut parts = q.splitn(3, ' ');
        let verb = parts.next()?;
        if pending.is_none() && !matches!(verb, "is" | "does" | "did" | "was" | "can") {
            return None;
        }
        let names: std::collections::BTreeSet<_> = self.claims.iter().filter_map(|(claim, _)| {
            match claim {
                Claim::Member { who, .. } if !matches!(who.as_str(), "it" | "he" | "she" | "they") => Some(who.as_str()),
                _ => None,
            }
        }).collect();
        if let Some((aux, predicate)) = pending {
            if names.contains(q) {
                return self.answer(v, &format!("{aux} {q} {predicate}"));
            }
        }
        if !matches!(verb, "is" | "does" | "did" | "was" | "can")
            || !matches!(parts.next()?, "he" | "she" | "it") {
            return None;
        }
        let predicate = parts.next()?;
        if names.len() > 1 {
            self.pending_question = Some((verb.into(), predicate.into()));
            let options = names.into_iter().map(super::cap).collect::<Vec<_>>().join(" or ");
            return Some((format!("Do you mean {options}?"), "More than one subject fits that pronoun.".into()));
        }
        self.answer(v, &format!("{verb} {} {predicate}", names.first()?))
    }

    /// Both halves: what the passage's generalisations settle, then what it
    /// says of the individual directly.
    pub(super) fn answer(&self, v: &Validator, q: &str) -> Option<(String, String)> {
        self.deduce(v, q).or_else(|| self.recall(v, q))
    }

    /// A fact stated of the individual — "Jake did not go to the park". The
    /// latest wins if it was restated.
    fn recall(&self, v: &Validator, q: &str) -> Option<(String, String)> {
        let (who, asked) = self.individual_question(v, q)?.into_iter().next()?;
        for (c, s) in self.claims.iter().rev() {
            if let Claim::Fact { who: w, pred } = c {
                if *w == who && Self::same(pred, &asked) {
                    return Some(Self::yes_no(pred.positive == asked.positive, &[s]));
                }
            }
        }
        None
    }

    /// Every reading of "does a robin have feathers" as (individual,
    /// predicate). A one-word subject's noun can also read as a verb ("a
    /// WHALE", "this shape"), so each split at a verb-capable word is a
    /// candidate, earliest first.
    fn individual_question(&self, v: &Validator, q: &str) -> Option<Vec<(String, Pred)>> {
        let ws = words(q);
        let first = ws.first()?.as_str();
        if !matches!(first, "does" | "do" | "did" | "can" | "is" | "are" | "was" | "were") {
            return None;
        }
        let mut out = Vec::new();
        for vi in 2..ws.len() {
            let copular = matches!(first, "is" | "are" | "was" | "were");
            if !copular && (Self::verb_at(v, &ws[vi]).is_none() || v.lexicon.singular_of(&ws[vi]) != ws[vi]) {
                continue;
            }
            let who = individual(&ws[1..vi]);
            let pred = if copular {
                let mut pq = vec![first.to_string()];
                pq.extend(ws[vi..].iter().cloned());
                Self::pred(v, &pq)
            } else {
                Self::pred(v, &ws[vi..])
            };
            if let Some(p) = pred {
                out.push((who, p));
            }
        }
        Some(out)
    }

    /// What the passage's GENERALISATIONS settle: quantified questions,
    /// deduction down a rule to a member, and modus tollens.
    fn deduce(&self, v: &Validator, q: &str) -> Option<(String, String)> {
        let ws = words(q);
        let first = ws.first()?.as_str();
        if !matches!(first, "does" | "do" | "did" | "is" | "are" | "was" | "were" | "can") {
            return None;
        }
        // "are all (of the) Xs P", "was any X P"
        let (quant, from) = match ws.get(1).map(String::as_str) {
            Some("all") if ws.get(2).is_some_and(|w| w == "of") => ("all", 3),
            Some("all") => ("all", 2),
            Some("any") => ("any", 2),
            _ => ("", 1),
        };
        if !quant.is_empty() {
            let mut undecided: Option<String> = None;
            // Where the kind ends and the predicate begins is not trusted to
            // the tags ("are all fruits SWEET" — sweet is also a noun), so
            // every split is tried against what the passage claims.
            for end in from + 1..ws.len() {
                let kind = kind_key(v, &ws[from..end]);
                let mut pq = vec![first.to_string()];
                pq.extend(ws[end..].iter().cloned());
                let Some(asked) = Self::pred(v, &pq) else { continue };
                for (c, s) in &self.claims {
                    let verdict = match c {
                        // all P answers yes to "all P?" and "any P?"; all
                        // not-P (no/none) answers no to both.
                        Claim::Rule { kind: k, pred } if Self::kind_matches(k, &kind) && Self::same(pred, &asked) => Some(pred.positive == asked.positive),
                        Claim::Some { kind: k, pred } | Claim::NotAll { kind: k, pred } if Self::kind_matches(k, &kind) && Self::same(pred, &asked) => {
                            let not_all = matches!(c, Claim::NotAll { .. });
                            match (quant, not_all, pred.positive == asked.positive) {
                                ("all", true, true) | ("all", false, false) => Some(false),
                                ("any", false, true) => Some(true),
                                // "Some are tall" does not settle "are ALL tall?"
                                // either way — say so, with the claim that
                                // falls short, rather than go silent.
                                ("all", false, true) => {
                                    // Kept as a FALLBACK: a later "the rest are
                                    // fine" (a NotAll) still settles it as No.
                                    undecided.get_or_insert_with(|| s.to_string());
                                    None
                                }
                                _ => None,
                            }
                        }
                        _ => None,
                    };
                    if let Some(yes) = verdict {
                        return Some(Self::yes_no(yes, &[s]));
                    }
                }
            }
            // "Some are tall" does not settle "are ALL tall?" either way — say
            // so, with the claim that falls short, rather than go silent.
            return undecided.map(|s| ("I can't tell — that some are doesn't mean all of them are.".to_string(), s));
        }
        // "is this shape a square" — membership, by modus tollens.
        if matches!(first, "is" | "are") {
            if let Some(a) = ws.iter().position(|w| w == "a" || w == "an").filter(|&a| a > 1) {
                let who = individual(&ws[1..a]);
                let kind = kind_key(v, &ws[a + 1..]);
                if let Some((_, s)) = self.kinds_of(&who).into_iter().find(|(k, _)| Self::kind_matches(k, &kind)) {
                    return Some(Self::yes_no(true, &[&s]));
                }
                for (rule, rs) in self.rules_for(&kind) {
                    for (c, fs) in &self.claims {
                        if let Claim::Fact { who: w, pred } = c {
                            let opposite = Self::same(pred, rule) && pred.positive != rule.positive;
                            if *w == who && (opposite || Self::contradicts(pred, rule)) {
                                return Some(Self::yes_no(false, &[rs, fs]));
                            }
                        }
                    }
                }
                // A broader class may still follow through several inclusions.
            }
        }
        // Look at both sides before committing to an answer. Do not let
        // a general rule hide a conflicting fact about this individual.
        let mut known_member = false;
        for (who, asked) in self.individual_question(v, q)? {
            let mut rules = lexicon_logos::implications::Implications::default();
            let mut members = Vec::new();
            let mut direct = None;
            for (id, (claim, _)) in self.claims.iter().enumerate() {
                match claim {
                    Claim::Member { who: name, kind } if *name == who => {
                        members.push((kind.as_str(), id));
                    }
                    Claim::Rule { kind, pred } => {
                        let nominal = pred.verb == "be" && asked.verb == "be"
                            && pred.rest.len() == 1 && asked.rest.len() == 1
                            && v.lexicon.has_type(&pred.rest[0], &WordType::NounPl)
                            && kind_key(v, &pred.rest) == kind_key(v, &asked.rest);
                        if nominal || Self::same(pred, &asked) {
                            rules.conclude(kind, pred.positive == asked.positive, id);
                        }
                        // Only nominal complements can introduce another class.
                        if pred.positive && pred.verb == "be" && pred.rest.len() == 1 {
                            let noun = &pred.rest[0];
                            if v.lexicon.has_type(noun, &WordType::NounPl)
                                || words(&self.claims[id].1).windows(2).any(|pair| {
                                    pair[0] == "is" && matches!(pair[1].as_str(), "a" | "an")
                                })
                            {
                                rules.include(kind, kind_key(v, &pred.rest), id);
                            }
                        }
                    }
                    Claim::Fact { who: name, pred } if *name == who && Self::same(pred, &asked) => {
                        direct = Some((pred.positive == asked.positive, id));
                    }
                    _ => {}
                }
            }
            // "Can WHALES fly?" asks about a KIND, not a member: a bare plural
            // stands for its kind, entered through a rule that names it, so
            // "all whales are mammals" chains like "Tweety is a bird".
            if members.is_empty() && v.lexicon.singular_of(&who) != who {
                let kind = v.lexicon.singular_of(&who);
                if let Some((id, k)) = self.claims.iter().enumerate().find_map(|(id, (c, _))| match c {
                    Claim::Rule { kind: k, .. } if *k == kind => Some((id, k.as_str())),
                    _ => None,
                }) {
                    members.push((k, id));
                }
            }
            if members.is_empty() {
                continue;
            }
            known_member = true;
            let mut proof = rules.infer(members);
            if let Some((supports, id)) = direct {
                proof.record(supports, vec![id]);
            }
            // Each claim once: a kind entered through its own rule cites it
            // as both the entry and the inclusion.
            let sources = |ids: &[usize]| {
                let mut seen = Vec::new();
                ids.iter().filter(|id| { let new = !seen.contains(*id); if new { seen.push(**id); } new })
                    .map(|&id| &self.claims[id].1).collect::<Vec<_>>()
            };
            match (proof.support, proof.opposition) {
                (Some(yes), Some(no)) => {
                    let mut ids = yes;
                    for id in no {
                        if !ids.contains(&id) { ids.push(id); }
                    }
                    let evidence = ids.iter().map(|&id| self.claims[id].1.as_str()).collect::<Vec<_>>().join(" ");
                    return Some((format!("The statements conflict. {evidence}"), evidence));
                }
                (Some(ids), None) => return Some(Self::yes_no(true, &sources(&ids))),
                (None, Some(ids)) => return Some(Self::yes_no(false, &sources(&ids))),
                _ => {}
            }
        }
        (known_member && self.claims.iter().any(|(c, _)| matches!(c, Claim::Rule {..} | Claim::Some {..}))).then(|| (
            "The passage doesn't say enough to decide.".into(),
            "No stated fact or applicable rule settles this for that individual.".into(),
        ))
    }
}

/// "I am an engineer." -> "You are an engineer."; other sentences as given.
fn to_second_person(s: &str) -> String {
    let swapped: Vec<String> = s
        .split(' ')
        .enumerate()
        .map(|(i, w)| match (i, w) {
            (0, "I") => "You".to_string(),
            (_, "am") if s.starts_with("I am") && i == 1 => "are".to_string(),
            (_, "I") => "you".to_string(),
            (_, "my") => "your".to_string(),
            (_, "My") => "Your".to_string(),
            (_, "me") => "you".to_string(),
            (_, "me.") => "you.".to_string(),
            _ => w.to_string(),
        })
        .collect();
    swapped.join(" ")
}
