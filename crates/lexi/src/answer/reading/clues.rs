//! What an UNKNOWN word means, read from the passage around it — the
//! context-clue skill a fifth grader is taught by name. Five kinds, tried
//! from the most explicit to the most inferred:
//!
//! - **definition**: the passage says it — "the petrichor, the fresh, earthy
//!   smell that comes after rain"; "a glimmet (a small basket)".
//! - **synonym**: "tuckered out, or very tired"; a participle restating it
//!   ("hung cattywampus, tilted to one side").
//! - **restatement**: the next sentence says it again of the same subject —
//!   "Grandpa was gobsmacked. He was so surprised…".
//! - **consequence**: what followed is a SIGN of a state (`answer::signs`) —
//!   "so knackered that he fell asleep" is tired.
//! - **contrast**: "thought she would be disappointed, but she was chuffed"
//!   — the thesaurus's antonym of the contrasted word.
//!
//! Two rules keep it honest. It answers only for a word the DICTIONARY
//! cannot define (no entry, or a bulk-import placeholder): a real entry is
//! better evidence than an inference. And what is stated is said plainly
//! while what is inferred is "probably"; the clue itself goes in the
//! evidence, because the passage's other words are exactly the wrong
//! answers a careless reader gives.

use lexicon_grammaticae::{Validator, WordType};

use crate::answer::signs::STATES;

/// Words that end a defining noun phrase: "the smell THAT comes after rain".
const NP_END: &[&str] = &[
    "that", "which", "who", "whom", "whose", "where", "when", "while", "until", "because", "so", "and", "but",
    "in", "on", "of", "at", "after", "before", "for", "from", "with", "to", "by", "over", "under", "about", "into", "than",
];
const BE: &[&str] = &["is", "was", "are", "were", "be", "been", "feel", "felt", "feels", "seemed", "looked", "became", "got"];
const DEGREE: &[&str] = &["so", "very", "really", "too", "quite", "extremely", "rather"];
const DETERMINERS: &[&str] = &["a", "an", "the", "this", "that", "his", "her", "their", "my", "our", "some"];

/// Words and the punctuation that carries clues (, : ; ( ) and dashes).
fn tokens(s: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut word = String::new();
    for c in s.chars() {
        if c.is_alphanumeric() || c == '\'' || c == '-' && !word.is_empty() {
            word.extend(c.to_lowercase());
        } else {
            if !word.is_empty() {
                out.push(std::mem::take(&mut word));
            }
            if matches!(c, ',' | ':' | ';' | '(' | ')' | '—' | '–') {
                out.push(c.to_string());
            }
        }
    }
    if !word.is_empty() {
        out.push(word);
    }
    out
}

fn is_punct(t: &str) -> bool {
    matches!(t, "," | ":" | ";" | "(" | ")" | "—" | "–")
}

/// The word a question asks the meaning of.
fn target(q: &str) -> Option<String> {
    let q = q.trim().trim_end_matches('?').trim().to_lowercase();
    let x = q
        .strip_prefix("what does ")
        .or_else(|| q.strip_prefix("what do "))
        .and_then(|r| r.strip_suffix(" mean").or_else(|| r.strip_suffix(" mean here")).or_else(|| r.strip_suffix(" mean in this passage")))
        .or_else(|| q.strip_prefix("what is the meaning of "))
        .or_else(|| q.strip_prefix("what is meant by "))?;
    let x = x.trim_matches(|c: char| c == '"' || c == '\'' || c == '“' || c == '”');
    (!x.is_empty() && x.chars().all(|c| c.is_alphabetic() || c == '-')).then(|| x.to_string())
}

/// The run of words from `from` up to the next punctuation mark.
fn phrase(t: &[String], from: usize) -> Vec<String> {
    t[from.min(t.len())..].iter().take_while(|w| !is_punct(w)).cloned().collect()
}

struct Reading<'a> {
    v: &'a Validator<'a>,
}

impl Reading<'_> {
    /// Can `w` be an adjective — by the tagger's readings OR the
    /// dictionary's senses? Participles the tagger reads as verbs ("to be
    /// BORING") are adjectives the dictionary defines.
    fn adjective(&self, w: &str) -> bool {
        self.v.lexicon.has_type(w, &WordType::Adjective)
            || self.v.lexicon.define(w).iter().any(|(t, g)| *t == WordType::Adjective && !lexicon_grammaticae::lexicon::thesaurus::is_placeholder_gloss(w, g))
    }

    /// Is the target used as a NOUN ("a huge hullabaloo") rather than as a
    /// predicate ("was knackered")? Read from what precedes it.
    fn used_as_noun(&self, t: &[String], j: usize) -> bool {
        let mut i = j;
        while i > 0 && self.adjective(&t[i - 1]) && !BE.contains(&t[i - 1].as_str()) {
            i -= 1;
        }
        i > 0 && DETERMINERS.contains(&t[i - 1].as_str())
    }

    /// A predicate adjective in `t[from..]`: be/feel + (degree) + ADJ.
    fn predicate_adjective(&self, t: &[String]) -> Option<String> {
        (0..t.len()).find_map(|i| {
            if !BE.contains(&t[i].as_str()) {
                return None;
            }
            let mut k = i + 1;
            while k < t.len() && (DEGREE.contains(&t[k].as_str()) || t[k] == "not") {
                k += 1;
            }
            let w = t.get(k)?;
            (self.adjective(w) && !t[i + 1..k].contains(&"not".to_string())).then(|| w.clone())
        })
    }

    /// Definition and synonym clues, right after the word.
    fn stated(&self, t: &[String], j: usize) -> Option<(String, &'static str)> {
        let mut k = j + 1;
        // A noun's own place phrase comes before its appositive: "a
        // kerfuffle IN THE LUNCHROOM, a noisy fuss". Stepped over only when
        // an appositive (comma + article) is what follows it.
        if self.used_as_noun(t, j) && t.get(k).is_some_and(|w| matches!(w.as_str(), "in" | "on" | "at")) {
            let end = (k + 1..t.len()).find(|&i| is_punct(&t[i]));
            if let Some(e) = end.filter(|&e| t[e] == "," && t.get(e + 1).is_some_and(|w| DETERMINERS[..3].contains(&w.as_str())) && e - k <= 4) {
                k = e;
                return self.appositive(t, k);
            }
        }
        // "tuckered OUT, or very tired"
        if t.get(k).is_some_and(|w| matches!(w.as_str(), "out" | "up" | "down" | "off")) && t.get(k + 1).is_some_and(|w| is_punct(w)) {
            k += 1;
        }
        match (t.get(k).map(String::as_str), t.get(k + 1).map(String::as_str)) {
            // "X (a small basket)"
            (Some("("), _) => {
                let y = phrase(t, k + 1);
                (!y.is_empty()).then(|| (y.join(" "), "the passage defines it in brackets"))
            }
            // "X, or slippery," / "X — or slippery"
            (Some("," | "—" | "–"), Some("or")) => {
                let y = phrase(t, k + 2);
                (!y.is_empty()).then(|| (y.join(" "), "the passage gives another word for it, after \"or\""))
            }
            // "X, which means Y" / "X, that is, Y"
            (Some(","), Some("which" | "that")) if t.get(k + 2).is_some_and(|w| matches!(w.as_str(), "means" | "is")) => {
                let from = if t.get(k + 3).is_some_and(|w| w == ",") { k + 4 } else { k + 3 };
                let y = phrase(t, from);
                (!y.is_empty()).then(|| (y.join(" "), "the passage says what it means"))
            }
            // An appositive: "the petrichor, the fresh, earthy smell that…".
            // Commas between adjectives stay inside it.
            (Some(","), Some(d)) if DETERMINERS[..3].contains(&d) && self.used_as_noun(t, j) => self.appositive(t, k),
            // A participle or adjective restating it: "hung X, tilted to one
            // side, until…".
            (Some(","), Some(w)) if !self.used_as_noun(t, j) && w.ends_with("ed") && self.v.lexicon.has_type(w, &WordType::VerbPast) => {
                let y = phrase(t, k + 1);
                Some((y.join(" "), "the passage restates it right after the word"))
            }
            // "X: they lit candles … and felt cozy" — what it consists of.
            (Some(":"), _) => {
                let adj = self.predicate_adjective(&t[k + 1..])?;
                Some((format!("feeling {adj}"), "the passage describes it after the colon"))
            }
            _ => None,
        }
    }

    /// The noun phrase after "X," — "the fresh, earthy smell that comes
    /// after rain" -> "a fresh, earthy smell". Commas between adjectives
    /// stay inside it; a relative clause or preposition ends it.
    fn appositive(&self, t: &[String], k: usize) -> Option<(String, &'static str)> {
        // The passage's own commas are kept ("fresh, earthy smell"; "noisy
        // fuss" has none); a trailing one is not.
        let mut y: Vec<String> = t[k + 2..]
            .iter()
            .take_while(|w| !NP_END.contains(&w.as_str()) && !matches!(w.as_str(), ";" | ":" | "(" | ")"))
            .cloned()
            .collect();
        while y.last().is_some_and(|w| w == ",") {
            y.pop();
        }
        if y.is_empty() {
            return None;
        }
        let y = y.join(" ").replace(" ,", ",");
        let article = if lexicon_grammaticae::utils::starts_with_vowel_sound(&y) { "an" } else { "a" };
        Some((format!("{article} {y}"), "the passage explains it right after the word"))
    }

    /// The next sentence says it again: "Grandpa was gobsmacked. He was so
    /// surprised…". Only for a short sentence ending on the word, which is
    /// what announces that the next will explain it.
    fn restated(&self, t: &[String], j: usize, next: Option<&str>) -> Option<String> {
        if j + 1 != t.len() || j == 0 || !BE.contains(&t[j - 1].as_str()) {
            return None;
        }
        let n = tokens(next?);
        if !matches!(n.first().map(String::as_str), Some("he" | "she" | "they" | "it")) && n.first() != t.first() {
            return None;
        }
        self.predicate_adjective(&n)
    }

    /// A sign of a state near the word: in what follows it, then the rest of
    /// its sentence, then the next sentence.
    fn consequence(&self, t: &[String], j: usize, next: Option<&str>) -> Option<&'static crate::answer::signs::State> {
        let after: Vec<String> = t[j + 1..].iter().filter(|w| !is_punct(w)).cloned().collect();
        let whole: Vec<String> = t.iter().filter(|w| !is_punct(w)).cloned().collect();
        let following: Vec<String> = next.map(tokens).unwrap_or_default().into_iter().filter(|w| !is_punct(w)).collect();
        // The most specific sign wins: "cannot buy a snack" is a sign of
        // having no money ("cannot buy") before it is one of hunger ("snack").
        let shows = |ws: &[String]| {
            STATES
                .iter()
                .filter_map(|s| {
                    let best = s.signs.iter().filter(|sign| sign.iter().all(|w| ws.iter().any(|x| x == w))).map(|sign| sign.len()).max()?;
                    Some((best, s))
                })
                .max_by_key(|(len, s)| (*len, std::cmp::Reverse(STATES.iter().position(|x| std::ptr::eq(x, *s)))))
                .map(|(_, s)| s)
        };
        // A NOUN is described by what follows it ("a hullabaloo … cheering,
        // shouting"); what precedes is about someone else ("Grandma
        // laughed and called her grandson a whippersnapper"). A state
        // word's subject is the sentence's, so all of it counts.
        if self.used_as_noun(t, j) {
            return shows(&after);
        }
        shows(&after).or_else(|| shows(&whole)).or_else(|| shows(&following))
    }

    /// "…disappointed …, but she was chuffed": the opposite of the
    /// predicate on the other side of the contrast word.
    fn contrast(&self, t: &[String], j: usize) -> Option<(String, String)> {
        let c = t.iter().position(|w| matches!(w.as_str(), "but" | "however" | "although" | "though" | "yet"))?;
        let other: &[String] = if c < j { &t[..c] } else { &t[c + 1..] };
        let adj = self.predicate_adjective(other)?;
        let entry = self.v.lexicon.lookup(&adj)?;
        let opposite = entry.senses.iter().flat_map(|s| s.antonyms.iter()).find(|a| !a.contains(' '))?.clone();
        Some((opposite, adj))
    }
}

/// The meaning of an unknown word asked about, from the clues around it.
pub(super) fn answer(v: &Validator, sentences: &[String], q: &str) -> Option<(String, String)> {
    let x = target(q)?;
    if v.lexicon.has_meaning(&x) {
        return None;
    }
    let (si, t, j) = sentences.iter().enumerate().find_map(|(i, s)| {
        let t = tokens(s);
        t.iter().position(|w| *w == x).map(|j| (i, t, j))
    })?;
    let sentence = sentences[si].trim();
    let next = sentences.get(si + 1).map(String::as_str);
    let r = Reading { v };
    if let Some((meaning, how)) = r.stated(&t, j) {
        return Some((format!("It means \"{meaning}\"."), format!("{sentence} — {how}.")));
    }
    if let Some(adj) = r.restated(&t, j, next) {
        return Some((format!("Probably \"{adj}\"."), format!("{sentence} {} — the next sentence says it again.", next.unwrap_or("").trim())));
    }
    if let Some(state) = r.consequence(&t, j, next) {
        let meaning = if r.used_as_noun(&t, j) { state.noun } else { state.names[0] };
        return Some((format!("Probably \"{meaning}\"."), format!("{sentence} — what happened is a sign of being {}.", state.names[0])));
    }
    if let Some((opposite, was)) = r.contrast(&t, j) {
        return Some((format!("Probably \"{opposite}\"."), format!("{sentence} — it is set against \"{was}\", so it means the opposite.")));
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_target_is_read_from_the_common_frames() {
        assert_eq!(target("What does petrichor mean?").as_deref(), Some("petrichor"));
        assert_eq!(target("what is the meaning of \"skint\"?").as_deref(), Some("skint"));
        assert_eq!(target("What does it mean?").as_deref(), Some("it"));
        assert_eq!(target("Where is the cat?"), None);
    }

    #[test]
    fn tokens_keep_the_punctuation_clues_live_in() {
        assert_eq!(tokens("hung cattywampus, tilted (oddly): yes"), ["hung", "cattywampus", ",", "tilted", "(", "oddly", ")", ":", "yes"]);
    }
}
