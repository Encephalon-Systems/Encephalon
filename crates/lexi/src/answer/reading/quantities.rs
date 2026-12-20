//! Word problems: a LEDGER of counts, each kept for an owner and a unit
//! ("Sara" × sticker), changed by what the verbs do.
//!
//!   Sara had 12 stickers. She gave 5 stickers to her friend.
//!   -> sara·sticker = 12, then -5 (and the friend +5)
//!
//! What a verb DOES to a count is a short commonsense table (give, eat,
//! lose take away; get, buy, find add; have and hold state), the same kind
//! of knowledge as `needs` and `signs`, and a count can be stated relative
//! to another ("3 more marbles than Lee") and resolved when asked. Each
//! answer carries its working, because an arithmetic answer the reader
//! cannot check is worth less than the sum it hides.
//!
//! The reply is the bare number. The passage's own numbers are exactly the
//! wrong answers a careless reader gives, so they belong in the working,
//! never in the reply.
//!
//! Anything the ledger does not settle — an owner never counted, a unit no
//! sentence mentions, a relative count whose base is missing — is left
//! unanswered rather than guessed at.

use std::collections::HashMap;

use lexicon_grammaticae::utils::split_sentences;
use lexicon_grammaticae::Validator;
use lexicon_grammaticae::lexicon::WordType;

use super::logic::Logic;

pub(super) use lexicon_semantica::number;
/// Verbs that take a count AWAY from their subject.
const TAKE_AWAY: &[&str] = &["give", "lose", "eat", "use", "spend", "sell", "drop", "break", "lend", "pay", "throw", "pop"];
/// Verbs that ADD to their subject's count.
const ADD: &[&str] = &["get", "receive", "find", "buy", "win", "earn", "collect", "pick", "catch", "make", "bake", "grow", "borrow"];
/// Verbs that STATE a count.
const STATE: &[&str] = &["have", "own", "hold", "contain", "carry", "keep"];
/// Verbs that COUNT without owning: what was seen is not held.
const SEE: &[&str] = &["see", "spot", "count", "notice", "watch"];
/// Verbs that OCCUPY a place, one each: "18 people are sitting on the bus"
/// fill 18 of its seats.
const OCCUPY: &[&str] = &["sit", "stand", "ride", "sleep", "park", "stay"];

/// A count: a base (a number, or another owner's count plus a difference)
/// and the changes made to it since, each with the sentence that made it.
#[derive(Clone, Debug)]
enum Base {
    Num(i64),
    Relative { other: String, by: i64 },
    /// N of these, each holding M of something: "4 boxes. Each box holds 6".
    Product { of: String, each: i64 },
}

#[derive(Clone, Debug)]
struct Count {
    base: Base,
    changes: Vec<i64>,
}

#[derive(Clone, Debug, Default)]
pub(super) struct Quantities {
    transfers: Vec<(lexicon_semantica::Transfer, usize)>,
    /// (owner, unit) -> count. The owner "" is a pool nobody holds: "There
    /// are 4 boxes", "A pizza is cut into 8 slices".
    ledger: HashMap<(String, String), Count>,
    /// unit -> how many are occupying something ("18 people are sitting").
    occupants: Vec<(String, i64)>,
    sentences: Vec<String>,
    /// The last clause read STATED a holding ("Ben has 3 red balls"), so a
    /// verbless count after it ("and 4 blue balls") is another holding.
    last_state: bool,
    /// Owners a change was stated for that could not be applied ("He gives
    /// 2 to Ann" when he holds two kinds of thing). Their counts are no longer
    /// known: answering from the ledger would report the count BEFORE the
    /// change as if it were after.
    doubtful: Vec<String>,
    /// Purchases with a stated price: (buyer, total, currency, working).
    /// "I bought 3 notebooks for 2 dollars each" -> ("i", 6, "dollar",
    /// "3 × 2"). Kept apart from the ledger, because the buyer's money is
    /// usually not counted, so the cost is an amount spent. When it IS
    /// counted ("I had 20 dollars. I bought a sandwich for 7 dollars."),
    /// `pay` also takes the price off it: that answered "20." before.
    costs: Vec<(String, i64, String, String)>,
    /// The buyer of the clause just read, when it was a priced purchase:
    /// "…a hat for 7 dollars AND a scarf for 3 euros" — the verbless second
    /// part is another purchase, and skipping it answered 7 dollars.
    last_buyer: Option<String>,
    /// A count stated of ONE of a kind: "A spider has eight legs." ->
    /// ("spider", 8, "leg", sentence). "How many legs do two spiders have?"
    /// multiplies it. It is not anyone's holding, so it stays off the ledger.
    rates: Vec<(String, i64, String, String)>,
    /// Counts SEEN, not held: "I saw three boats and two seagulls."
    /// (owner, unit, n). Off the ledger, or "how many boats do I have"
    /// would answer 3.
    sightings: Vec<(String, String, i64)>,
    /// The seer of the clause just read, for "… and two seagulls".
    seer: Option<String>,
    /// What a give clause handed over: (recipient, unit, n, sentence).
    /// "He gave five to his sister" says how many she GOT, even when her
    /// own count was never stated and so is not on the ledger.
    received: Vec<(String, String, i64, usize)>,
}

fn words(s: &str) -> Vec<String> {
    s.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).map(str::to_lowercase).collect()
}

impl Quantities {
    fn unit(v: &Validator, w: &str) -> String {
        v.lexicon.singular_of(w)
    }

    /// The unit starting at `ws[i]`, WITH its modifiers: "red balls" -> "red
    /// ball". Accept a plural head or a singular head after adjectives. With none,
    /// the single word at `i`, exactly as `unit` reads it. Keeping the modifier
    /// is what lets "3 red balls and 4 blue balls" be two counts, and "how many
    /// balls" add them up (see `answer`).
    fn unit_phrase(v: &Validator, ws: &[String], i: usize) -> Option<String> {
        let first = ws.get(i)?;
        let head = (i..(i + 3).min(ws.len())).find(|&j| {
            let w = &ws[j];
            if j > i && matches!(w.as_str(), "does" | "do" | "did") {
                return false;
            }
            number(w).is_none()
                && (v.lexicon.has_type(w, &WordType::NounPl) || v.lexicon.singular_of(w) != *w
                    || (j > i && v.lexicon.has_type(w, &WordType::NounSg)
                        && !v.lexicon.has_type(w, &WordType::Adjective)))
        });
        Some(match head {
            // Every modifier must be an ADJECTIVE: "how many stickers DOES
            // Sara have" otherwise found `does` (the plural of doe) as a head
            // and asked about "stickers doe".
            Some(h) if h > i && ws[i..h].iter().all(|m| v.lexicon.has_type(m, &WordType::Adjective)) => {
                let mut parts: Vec<String> = ws[i..h].to_vec();
                parts.push(Self::unit(v, &ws[h]));
                parts.join(" ")
            }
            _ => Self::unit(v, first),
        })
    }

    /// The count of `unit` held by `owner`; when no count names the unit
    /// exactly and the question gave no modifier, the SUM of the counts
    /// sharing its head ("balls" = red balls + blue balls).
    fn total(&self, owner: &str, unit: &str) -> Option<(i64, String)> {
        if let Some(found) = self.value(&(owner.to_string(), unit.to_string()), 0) {
            return Some(found);
        }
        if unit.contains(' ') {
            return None;
        }
        let mut parts: Vec<(i64, String)> = self
            .ledger
            .keys()
            .filter(|(o, u)| o == owner && u.rsplit(' ').next() == Some(unit) && u.contains(' '))
            .map(|k| self.value(k, 0))
            .collect::<Option<_>>()?;
        // A KIND the counts belong to: "two brothers and one sister" answers
        // "how many siblings" (brother and sister are siblings in the
        // taxonomy). Only the counts that ARE that kind are summed: of "3
        // cats and 2 apples", "how many animals" is 3.
        if parts.is_empty() {
            let wordnet = super::super::needs::wordnet();
            // A PET is an animal someone keeps, and every count here is
            // already somebody's: "how many pets" is the owner's animals.
            let unit = if matches!(unit, "pet" | "pets") { "animal" } else { unit };
            let mine: Vec<&(String, String)> = self.ledger.keys().filter(|(o, _)| o == owner).collect();
            let kinds: Vec<&&(String, String)> = mine
                .iter()
                .filter(|(_, u)| wordnet.is_a(u.rsplit(' ').next().unwrap_or(u), unit))
                .collect();
            if !kinds.is_empty() {
                parts = kinds.iter().map(|k| self.value(k, 0)).collect::<Option<_>>()?;
            }
        }
        if parts.is_empty() {
            return None;
        }
        let n = parts.iter().try_fold(0i64, |sum, (n, _)| sum.checked_add(*n))?;
        let work = parts.iter().map(|(_, w)| w.clone()).collect::<Vec<_>>().join(" + ");
        Some((n, work))
    }

    /// A priced purchase: record the cost, and take it off the buyer's OWN
    /// count of that currency when one was stated (never the pool's, and an
    /// unstated count stays unstated — it is not zero).
    fn pay(&mut self, owner: &str, total: i64, currency: String, work: String) {
        if let Some(c) = self.ledger.get_mut(&(owner.to_string(), currency.clone())) {
            c.changes.push(-total);
        }
        self.costs.push((owner.to_string(), total, currency, work));
    }

    fn set(&mut self, owner: &str, unit: &str, base: Base) {
        self.ledger.insert((owner.into(), unit.into()), Count { base, changes: Vec::new() });
    }

    /// Change `owner`'s count of `unit`; with no such count, the pool's —
    /// "Tom eats 3 slices" eats from the pizza, not from slices Tom owns.
    fn change(&mut self, owner: &str, unit: &str, by: i64) -> bool {
        let key = if self.ledger.contains_key(&(owner.into(), unit.into())) { (owner.to_string(), unit.to_string()) } else { (String::new(), unit.to_string()) };
        match self.ledger.get_mut(&key) {
            Some(c) => {
                c.changes.push(by);
                true
            }
            None => false,
        }
    }

    /// The unit of a count whose noun is LEFT OUT — "gives 2 to Ann", "ate 3",
    /// "gave 2 of them away" — or None when a noun follows the number. The
    /// elided unit is the one thing the owner is counted in; with none, the
    /// one thing the pool holds ("Tom eats 3" of the pizza's slices).
    /// `Some(None)` means the unit is elided but ambiguous.
    fn elided_unit(&self, v: &Validator, ws: &[String], ni: usize, owner: &str) -> Option<Option<String>> {
        let elided = match ws.get(ni + 1) {
            None => true,
            Some(w) => {
                matches!(w.as_str(), "away" | "back")
                    || (v.lexicon.has_type(w, &WordType::Preposition) && !v.lexicon.has_type(w, &WordType::NounPl))
            }
        };
        if !elided {
            return None;
        }
        let only = |who: &str| {
            let mut units: Vec<&String> = self.ledger.keys().filter(|(o, _)| o == who).map(|(_, u)| u).collect();
            units.sort();
            units.dedup();
            (units.len() == 1).then(|| units[0].clone())
        };
        let held = self.ledger.keys().any(|(o, _)| o == owner);
        Some(if held { only(owner) } else { only("") })
    }

    fn clause(&mut self, v: &Validator, ws: &[String], last_owner: &mut String) -> bool {
        if ws.is_empty() {
            return false;
        }
        // "… and two seagulls": a bare count continuing a sighting.
        if let (Some(seer), Some(n)) = (self.seer.clone(), number(&ws[0])) {
            if let Some(u) = Self::unit_phrase(v, ws, 1) {
                self.sightings.push((seer, u, n));
                return true;
            }
        }
        self.seer = None;
        let buyer = self.last_buyer.take();
        // A verbless purchase continuing the last one: "and a scarf for 3
        // euros", "and 2 pens for 1 dollar each".
        if let Some(buyer) = buyer {
            let count = match ws[0].as_str() {
                "a" | "an" => Some(1),
                w => number(w),
            };
            // Count + noun + for/at + price IS a purchase, however its noun
            // can also be read ("2 PADS at 1 dollar each": pad is a verb).
            let p = ws.iter().position(|w| matches!(w.as_str(), "for" | "at"));
            let shaped = count.is_some() && p.is_some_and(|p| (2..=4).contains(&p));
            if shaped || !ws.iter().any(|w| Logic::verb_at(v, w).is_some()) {
                if let (Some(n), Some(p)) = (count, p) {
                    if let (Some(price), Some(cur)) = (ws.get(p + 1).and_then(|w| number(w)), ws.get(p + 2)) {
                        let each = ws.get(p + 3).is_some_and(|w| matches!(w.as_str(), "each" | "apiece"));
                        let (total, work) =
                            if each { (n.checked_mul(price), format!("{n} × {price}")) } else { (Some(price), price.to_string()) };
                        if let Some(total) = total {
                            self.pay(&buyer, total, Self::unit(v, cur), work);
                            self.last_buyer = Some(buyer);
                            return true;
                        }
                    }
                }
                // Something verbless we cannot price: the buyer's total is no
                // longer known.
                self.doubtful.push(buyer);
                return false;
            }
        }
        // "There are 4 boxes."
        if ws[0] == "there" {
            if let Some(i) = (1..ws.len()).find(|&i| number(&ws[i]).is_some()) {
                if let Some(u) = ws.get(i + 1) {
                    self.set("", &Self::unit(v, u), Base::Num(number(&ws[i]).unwrap_or(0)));
                    return true;
                }
            }
            return false;
        }
        // "A spider has eight legs." — a generic: so many per one.
        if matches!(ws[0].as_str(), "a" | "an") && ws.len() == 5
            && matches!(ws[2].as_str(), "has" | "have")
        {
            if let Some(n) = number(&ws[3]) {
                let line = format!("{}.", ws.join(" "));
                // Also read as usual below: "A van has 12 seats." is the van's
                // count of seats too ("How many seats are empty?").
                self.rates.push((Self::unit(v, &ws[1]), n, Self::unit(v, &ws[4]), line));
            }
        }
        // "Each box holds 6 crayons."
        if ws[0] == "each" && ws.len() >= 5 {
            let of = Self::unit(v, &ws[1]);
            if let Some(i) = (2..ws.len()).find(|&i| number(&ws[i]).is_some()) {
                if let Some(u) = ws.get(i + 1) {
                    self.set("", &Self::unit(v, u), Base::Product { of, each: number(&ws[i]).unwrap_or(0) });
                    return true;
                }
            }
            return false;
        }
        // "I have two cats and A DOG": the article is a count of one, in the
        // same verbless continuation of a STATE clause as "… and 4 blue
        // balls" below — and only there, where the noun phrase is the whole
        // clause (the dog went uncounted, so "how many pets" said 2).
        if matches!(ws[0].as_str(), "a" | "an") && self.last_state && !last_owner.is_empty() && ws.len() >= 2 {
            if let Some(unit) = Self::unit_phrase(v, ws, 1).filter(|u| u.split_whitespace().count() == ws.len() - 1) {
                self.set(&last_owner.clone(), &unit, Base::Num(1));
                return true;
            }
        }
        // "18 people are sitting on the bus."
        if let Some(n) = number(&ws[0]) {
            // Intransitive losses affect the shared pool. "Two pencils
            // broke" has no named owner. Do not debit an arbitrary person.
            if matches!(ws.last().map(String::as_str), Some("broke" | "popped" | "disappeared"))
                && (3..=5).contains(&ws.len())
            {
                let Some(unit) = Self::unit_phrase(v, &ws[..ws.len() - 1], 1) else { return false };
                if unit.split_whitespace().count() == ws.len() - 2 {
                    return self.change("", &unit, -n);
                }
            }
            let occupying = ws.iter().skip(2).any(|w| Logic::verb_at(v, w).is_some_and(|l| OCCUPY.contains(&l.as_str())));
            if occupying && ws.len() > 1 {
                self.occupants.push((Self::unit(v, &ws[1]), n));
                return true;
            }
            // "…has 3 red balls AND 4 blue balls": the second count arrives as
            // its own clause with no verb. It belongs to the owner of a STATE
            // clause just read — never to an eat/give clause, where it would
            // be read as a holding rather than a change.
            // A noun phrase covering the whole rest is a count however its
            // head can ALSO be read: "4 blue CARDS" (card is a verb) was
            // dropped, leaving the owner a single unit.
            let unit = Self::unit_phrase(v, ws, 1);
            let covers = unit.as_ref().is_some_and(|u| u.split_whitespace().count() == ws.len() - 1);
            let verbless = covers || !ws.iter().skip(1).any(|w| Logic::verb_at(v, w).is_some());
            if verbless && self.last_state && !last_owner.is_empty() {
                if let Some(unit) = unit {
                    self.set(&last_owner.clone(), &unit, Base::Num(n));
                    return true;
                }
            }
            return false;
        }
        // "A pizza is cut into 8 slices." — a pool of slices.
        if let Some(i) = ws.iter().position(|w| w == "into") {
            if let (Some(n), Some(u)) = (ws.get(i + 1).and_then(|w| number(w)), ws.get(i + 2)) {
                self.set("", &Self::unit(v, u), Base::Num(n));
                return true;
            }
        }
        // "Yesterday Tom walked…" / "Then he bought…": a leading time
        // adverb is not part of the owner.
        let ws: &[String] = if ws.len() > 2 && matches!(ws[0].as_str(), "yesterday" | "today" | "then" | "later" | "next" | "finally" | "first" | "afterwards" | "after" | "so") && !matches!(ws[1].as_str(), "of") {
            &ws[1..]
        } else {
            ws
        };
        // Subject + verb + count.
        let start = if matches!(ws[0].as_str(), "a" | "an" | "the" | "this" | "that" | "his" | "her" | "my") { 2 } else { 1 };
        let Some(vi) = (start..ws.len()).find(|&i| Logic::verb_at(v, &ws[i]).is_some()) else { return false };
        let mut owner = ws[start - 1..vi].join(" ");
        if matches!(owner.as_str(), "he" | "she" | "they" | "it") {
            owner = last_owner.clone();
        }
        let lemma = Logic::verb_at(v, &ws[vi]).unwrap_or_default();
        // Whoever a sentence is about is who "he" means next, count or not:
        // "Tom walked to the harbor. He saw three boats."
        if !owner.is_empty() && !owner.contains(' ') {
            *last_owner = owner.clone();
        }
        // "He bought a book for 5 dollars": ONE thing, and its price is the
        // only number — never the count.
        if lemma == "buy" && ws.get(vi + 1).is_some_and(|w| matches!(w.as_str(), "a" | "an")) {
            if let Some(p) = (vi + 2..ws.len()).find(|&i| matches!(ws[i].as_str(), "for" | "at")) {
                if let (Some(price), Some(cur)) = (ws.get(p + 1).and_then(|w| number(w)), ws.get(p + 2)) {
                    *last_owner = owner.clone();
                    self.pay(&owner, price, Self::unit(v, cur), price.to_string());
                    self.last_buyer = Some(owner);
                    return true;
                }
            }
        }
        let Some(mut ni) = (vi + 1..ws.len()).find(|&i| number(&ws[i]).is_some()) else { return false };
        let n = number(&ws[ni]).unwrap_or(0);
        *last_owner = owner.clone();
        // "buys 4 more (apples)" with no "than" is an ordinary addition: the
        // count is read past "more", as if it were not there.
        if ws.get(ni + 1).is_some_and(|w| w == "more") && !ws.iter().any(|w| w == "than") {
            ni += 1;
        }
        // "3 more marbles than Lee" / "2 fewer marbles than Lee"
        if let Some(cmp) = ws.get(ni + 1).filter(|w| matches!(w.as_str(), "more" | "fewer" | "less")) {
            let (Some(u), Some(than)) = (ws.get(ni + 2), ws.iter().position(|w| w == "than")) else { return false };
            let other = ws[than + 1..].iter().filter(|w| !matches!(w.as_str(), "the" | "a" | "does" | "do" | "has" | "have")).cloned().collect::<Vec<_>>().join(" ");
            let by = if cmp == "more" { n } else { -n };
            self.set(&owner, &Self::unit(v, u), Base::Relative { other, by });
            return true;
        }
        // "bought 3 notebooks for 2 dollars each" / "at 2 dollars each" /
        // "for 6 dollars" (a total). A price needs the count's own unit to
        // differ from the currency, or "spent 6 dollars" would price itself.
        if lemma == "buy" {
            if let Some(p) = (ni + 1..ws.len()).find(|&i| matches!(ws[i].as_str(), "for" | "at")) {
                if let (Some(price), Some(cur)) = (ws.get(p + 1).and_then(|w| number(w)), ws.get(p + 2)) {
                    let currency = Self::unit(v, cur);
                    let each = ws.get(p + 3).is_some_and(|w| matches!(w.as_str(), "each" | "apiece"));
                    let (total, work) = if each {
                        (n.checked_mul(price), format!("{n} × {price}"))
                    } else {
                        (Some(price), price.to_string())
                    };
                    if let Some(total) = total {
                        self.pay(&owner, total, currency, work);
                        self.last_buyer = Some(owner.clone());
                    }
                }
            }
        }
        if SEE.contains(&lemma.as_str()) {
            let Some(u) = Self::unit_phrase(v, ws, ni + 1) else { return false };
            self.sightings.push((owner.clone(), u, n));
            self.seer = Some(owner);
            return true;
        }
        // Holdings, additions and transfers must use the same ledger key.
        let changes = TAKE_AWAY.contains(&lemma.as_str()) || ADD.contains(&lemma.as_str());
        let elided = if changes { self.elided_unit(v, ws, ni, &owner) } else { None };
        let unit = match elided {
            Some(Some(u)) => u,
            Some(None) => {
                // A change happened to SOMETHING of theirs; which is unknown.
                self.doubtful.push(owner);
                return false;
            }
            None => match Self::unit_phrase(v, ws, ni + 1) {
                Some(u) => u,
                None => return false,
            },
        };
        self.last_state = STATE.contains(&lemma.as_str());
        if STATE.contains(&lemma.as_str()) {
            // "Ben has 3 red balls and 4 blue balls": each count is its own
            // unit, modifiers kept, so neither overwrites the other.
            self.set(&owner, &unit, Base::Num(n));
            for k in ni + 1..ws.len().saturating_sub(2) {
                if ws[k] == "and" {
                    if let (Some(m), Some(more)) = (number(&ws[k + 1]), Self::unit_phrase(v, ws, k + 2)) {
                        self.set(&owner, &more, Base::Num(m));
                    }
                }
            }
            true
        } else if TAKE_AWAY.contains(&lemma.as_str()) {
            let done = self.change(&owner, &unit, -n);
            // "…to Bo": the receiver gains them — if Bo's count was stated.
            // Starting Bo at zero would invent a fact the passage never gave.
            if let Some(to) = ws[ni..].iter().position(|w| w == "to") {
                let rec = ws[ni + to + 1..].iter().filter(|w| !matches!(w.as_str(), "the" | "a" | "her" | "his" | "their" | "my")).cloned().collect::<Vec<_>>().join(" ");
                if let Some(c) = self.ledger.get_mut(&(rec.clone(), unit.clone())) {
                    c.changes.push(n);
                }
                if lemma == "give" && !rec.is_empty() {
                    self.received.push((rec, unit.clone(), n, self.sentences.len()));
                }
            }
            done
        } else if ADD.contains(&lemma.as_str()) {
            self.change(&owner, &unit, n)
        } else {
            false
        }
    }

    pub(super) fn parse(raw: &str, v: &Validator) -> Option<Self> {
        if raw.contains('?') {
            return None;
        }
        let mut q = Self::default();
        let mut last_owner = String::new();
        let mut read = 0;
        for s in split_sentences(raw) {
            if let Some(t) = super::super::semantica::transfer(&s, v) {
                last_owner = t.actor.to_lowercase();
                q.last_state = false;
                // Apply opposite changes only to explicitly stated balances.
                for (owner, delta) in t.possession_changes() {
                    if let Some(c) = q.ledger.get_mut(&(owner.to_lowercase(), t.object.clone())) {
                        c.changes.push(delta);
                    }
                }
                q.transfers.push((t, q.sentences.len()));
                q.sentences.push(s.trim().to_string());
                continue;
            }
            let ws = words(&s);
            // Coordinated clauses ("Tom eats 3 slices and Ann eats 2
            // slices") are read one at a time.
            for (i, part) in ws.split(|w| w == "and").enumerate() {
                // "…to her brother and THEN BOUGHT 5 more": a later part
                // that opens on a verb shares the subject before it. Read
                // without one, its count was dropped and the count from
                // before the change answered.
                let part = if i > 0 { part.strip_prefix(&["then".to_string()][..]).unwrap_or(part) } else { part };
                let shared: Vec<String>;
                let part = if i > 0 && !last_owner.is_empty() && part.first().is_some_and(|w| Logic::verb_at(v, w).is_some()) {
                    shared = std::iter::once(last_owner.clone()).chain(part.iter().cloned()).collect();
                    &shared[..]
                } else {
                    part
                };
                if q.clause(v, part, &mut last_owner) {
                    read += 1;
                }
            }
            q.sentences.push(s.trim().to_string());
        }
        if std::env::var_os("LEXI_QUANTITY_TRACE").is_some() {
            eprintln!("QUANTITY ledger {:?} occupants {:?}", q.ledger, q.occupants);
        }
        ((read > 0 && !q.ledger.is_empty())
            || !q.received.is_empty() || !q.transfers.is_empty() || !q.costs.is_empty() || !q.rates.is_empty() || !q.sightings.is_empty())
            .then_some(q)
    }

    /// "How many marbles did his sister get?": what was handed to her, summed
    /// over the give clauses — not her total, which the passage never gave.
    fn received_answer(&self, v: &Validator, q: &str) -> Option<(String, String)> {
        let ws = words(q);
        if ws.len() < 6 || ws[0] != "how" || ws[1] != "many" || !matches!(ws.last()?.as_str(), "get" | "receive") {
            return None;
        }
        let d = ws.iter().position(|w| matches!(w.as_str(), "did" | "does"))?;
        let unit = Self::unit(v, &ws[d - 1]);
        let rec = ws[d + 1..ws.len() - 1]
            .iter()
            .filter(|w| !matches!(w.as_str(), "the" | "a" | "her" | "his" | "their" | "my"))
            .cloned()
            .collect::<Vec<_>>()
            .join(" ");
        let hits: Vec<&(String, String, i64, usize)> = self.received.iter().filter(|(r, u, ..)| *r == rec && *u == unit).collect();
        if hits.is_empty() {
            return None;
        }
        let total = hits.iter().try_fold(0i64, |a, h| a.checked_add(h.2))?;
        let evidence = hits.iter().filter_map(|h| self.sentences.get(h.3).cloned()).collect::<Vec<_>>().join(" ");
        Some((format!("{total}."), evidence))
    }

    /// The value of a count, with its working, or None if it rests on
    /// something unknown.
    fn value(&self, key: &(String, String), depth: usize) -> Option<(i64, String)> {
        // A product can refer back to itself, just like a relative count.
        if depth > 8 {
            return None;
        }
        let c = self.ledger.get(key)?;
        let (mut n, mut work) = match &c.base {
            Base::Num(n) => (*n, n.to_string()),
            Base::Relative { other, by } => {
                let (o, _) = self.value(&(other.clone(), key.1.clone()), depth + 1)?;
                (o.checked_add(*by)?, format!("{o} {} {}", if *by < 0 { "-" } else { "+" }, by.unsigned_abs()))
            }
            Base::Product { of, each } => {
                let (o, _) = self.value(&(String::new(), of.clone()), depth + 1)?;
                (o.checked_mul(*each)?, format!("{o} × {each}"))
            }
        };
        for d in &c.changes {
            n = n.checked_add(*d)?;
            if n < 0 { return None; }
            work.push_str(&format!(" {} {}", if *d < 0 { "-" } else { "+" }, d.unsigned_abs()));
        }
        Some((n, work))
    }

    pub(super) fn answer(&self, v: &Validator, q: &str) -> Option<(String, String)> {
        if let Some(answer) = self.received_answer(v, q) {
            return Some(answer);
        }
        if let Some(query) = super::super::semantica::Amount::parse(q, v) {
            let mut hits = self
                .transfers
                .iter()
                .filter(|(t, _)| {
                    query.context_matches(t.place.as_deref(), t.time.as_deref())
                        && query.matches(&t.actor, &t.recipient, t.action.lemma(), &t.object)
                });
            let (t, source) = hits.next()?;
            if hits.next().is_some() {
                return Some((
                    "Which transfer do you mean?".into(),
                    "Several transfers match those details.".into(),
                ));
            }
            return Some((format!("{}.", t.quantity()), self.sentences.get(*source)?.clone()));
        }
        let mut ws = words(q);
        // "How much do I have left?" asks a count of MONEY: read as "how many"
        // with the owner's only unit, which must be a currency. It used to
        // die in the spending branch below, which takes only spend/pay/cost.
        let mut money = false;
        if ws.len() >= 4 && ws[0] == "how" && ws[1] == "much"
            && !ws.last().is_some_and(|w| matches!(w.as_str(), "spend" | "pay" | "cost"))
        {
            money = true;
            ws = std::iter::once("how".to_string()).chain(std::iter::once("many".to_string()))
                .chain(ws[2..].iter().filter(|w| *w != "money").cloned())
                .collect();
        }
        // "How much did I spend?" / "How much money did Sam pay?"
        if ws.len() >= 4 && ws[0] == "how" && ws[1] == "much" {
            let d = ws.iter().position(|w| matches!(w.as_str(), "did" | "does" | "do"))?;
            let verb = ws.last()?;
            if !matches!(verb.as_str(), "spend" | "pay" | "cost") || d + 1 >= ws.len() - 1 {
                return None;
            }
            let owner = ws[d + 1..ws.len() - 1].join(" ");
            if self.doubtful.contains(&owner) {
                return None;
            }
            let mine: Vec<&(String, i64, String, String)> =
                self.costs.iter().filter(|(o, ..)| *o == owner).collect();
            let first = mine.first()?;
            // Two currencies do not add up to one number.
            if mine.iter().any(|(_, _, c, _)| *c != first.2) {
                return None;
            }
            let total = mine.iter().try_fold(0i64, |sum, (_, t, ..)| sum.checked_add(*t))?;
            let work = mine.iter().map(|(_, _, _, w)| w.as_str()).collect::<Vec<_>>().join(" + ");
            let currency = if total == 1 {
                first.2.clone()
            } else {
                lexicon_grammaticae::lexicon::plural_form(&first.2)
            };
            let evidence = format!("{} So {work} = {total}.", self.sentences.join(" "));
            return Some((format!("{total} {currency}."), evidence));
        }
        if ws.len() < 3 || ws[0] != "how" || ws[1] != "many" {
            return None;
        }
        // "How many boats did I see?" — from what was seen.
        if ws.len() >= 6 && matches!(ws[3].as_str(), "did" | "do" | "does") {
            let verb = ws.last()?;
            let seen = SEE.iter().any(|s| Logic::verb_at(v, verb).as_deref() == Some(*s));
            if seen {
                let owner = ws[4..ws.len() - 1].join(" ");
                let unit = Self::unit(v, &ws[2]);
                let hits: Vec<i64> = self.sightings.iter().filter(|(o, u, _)| *o == owner && *u == unit).map(|t| t.2).collect();
                if hits.is_empty() {
                    return None;
                }
                let total = hits.iter().try_fold(0i64, |a, b| a.checked_add(*b))?;
                return Some((format!("{total}."), self.sentences.join(" ")));
            }
        }
        // "How many legs do two spiders have?" / "…does a spider have?"
        if ws.len() == 7 && matches!(ws[3].as_str(), "do" | "does") && matches!(ws[6].as_str(), "have" | "has") {
            let count = if matches!(ws[4].as_str(), "a" | "an" | "one") { Some(1) } else { number(&ws[4]) };
            let (what, of) = (Self::unit(v, &ws[2]), Self::unit(v, &ws[5]));
            if let (Some(k), Some((_, n, _, line))) =
                (count, self.rates.iter().find(|(o, _, u, _)| *o == of && *u == what))
            {
                let total = k.checked_mul(*n)?;
                return Some((format!("{total}."), format!("{line} So {k} × {n} = {total}.")));
            }
        }
        // "how many do I have left?" names no unit: it is the owner's ONLY
        // one, the same rule an elided unit in a statement follows ("gives 2
        // to Ann"). With two units it is ambiguous and is not answered.
        let elided = matches!(ws[2].as_str(), "do" | "does" | "did" | "are" | "is" | "were" | "was");
        let only_unit = |owner: &str| {
            let mut units = self.ledger.keys().filter(|(o, _)| o == owner).map(|(_, u)| u.clone());
            let first = units.next()?;
            // "How much" is answered only in money: "how much do I have"
            // of 12 apples is not a question the passage was asked.
            if money && !CURRENCIES.contains(&first.as_str()) {
                return None;
            }
            units.next().is_none().then_some(first)
        };
        let unit = if elided {
            String::new()
        } else {
            Self::unit_phrase(v, &ws, 2).unwrap_or_else(|| Self::unit(v, &ws[2]))
        };
        let (n, work) = if ws.contains(&"empty".to_string()) || ws.contains(&"free".to_string()) {
            // Capacity minus whatever occupies it, one each.
            let (cap, w) = self.ledger.iter().filter(|((_, u), _)| *u == unit).find_map(|(k, _)| self.value(k, 0))?;
            let occ = self.occupants.iter().try_fold(0i64, |sum, (_, n)| sum.checked_add(*n))?;
            if self.occupants.is_empty() {
                return None;
            }
            (cap.checked_sub(occ)?, format!("{w} - {occ}"))
        } else if let Some(d) = ws.iter().position(|w| matches!(w.as_str(), "does" | "do" | "did")) {
            // "how many marbles does Max have"
            // Require a subject before looking for a verb. Names such as
            // Mark and Rose can themselves be verbs. Use the holding verb
            // as the boundary so an unknown owner cannot match a shorter name.
            let start = d + 1 + usize::from(matches!(
                ws.get(d + 1).map(String::as_str), Some("the" | "a" | "an")
            ));
            let end = (start + 1..ws.len()).find(|&i| {
                Logic::verb_at(v, &ws[i]).is_some_and(|verb| STATE.contains(&verb.as_str()))
            })?;
            let mut owner = ws[start..end].join(" ");
            // "She has 10 marbles. She loses 3." — a pronoun with no named
            // antecedent is filed in the pool, so its question asks the pool.
            if matches!(owner.as_str(), "he" | "she" | "they" | "it")
                && !self.ledger.keys().any(|(o, _)| *o == owner)
            {
                owner = String::new();
            }
            if self.doubtful.contains(&owner) {
                return None;
            }
            let unit = if elided { only_unit(&owner)? } else { unit };
            self.total(&owner, &unit)?
        } else {
            // "how many slices are left", "how many crayons are there in all":
            // the pool.
            if self.doubtful.iter().any(String::is_empty) {
                return None;
            }
            let unit = if elided { only_unit("")? } else { unit };
            self.total("", &unit)?
        };
        let evidence = format!("{} So {work} = {n}.", self.sentences.join(" "));
        Some((format!("{n}."), evidence))
    }
}

/// Units "how much" can ask about.
const CURRENCIES: &[&str] = &[
    "dollar", "cent", "euro", "pound", "penny", "yen", "peso", "rupee", "franc", "buck", "coin",
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unresolved_counts_do_not_become_partial_or_wrapped_answers() {
        let mut q = Quantities::default();
        q.set("", "box", Base::Product { of: "box".into(), each: 2 });
        assert!(q.total("", "box").is_none());

        q.set("", "box", Base::Num(i64::MAX));
        q.set("", "red ball", Base::Product { of: "box".into(), each: 2 });
        q.set("", "blue ball", Base::Num(3));
        assert!(q.total("", "red ball").is_none());
        assert!(q.total("", "ball").is_none());

        q.change("", "box", 1);
        assert!(q.total("", "box").is_none());
    }
}
