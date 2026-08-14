//! The engine as a TOOL the model consults, rather than a judge that grades it
//! afterwards.
//!
//! Everywhere else in this crate the arrow points one way: the model speaks and
//! the validator marks the answer. That leaves the engine's actual KNOWLEDGE
//! unused. `math::calc` can differentiate; `science` holds all 118 elements and
//! the particle ontology; the thesaurus holds definitions, synonyms and
//! antonyms. A 1.5B reasoning model asked for `2 + 2` spends four hundred
//! tokens of chain-of-thought on a question the CAS answers exactly, instantly,
//! and without a chance of being wrong.
//!
//! Two kinds of result, and the distinction is the whole design:
//!
//!   * [`Kind::Computed`] — the engine DERIVED it (arithmetic, algebra,
//!     calculus, the truth of a numeric claim). It is the answer. The model is
//!     skipped entirely, because a paraphrase of an exact result can only lose
//!     information, and a 1.5B model asked to restate "4" sometimes doesn't.
//!   * [`Kind::LookedUp`] — the engine KNOWS it (a definition, an element, a
//!     synonym set, a zoology fact). That is prose, and the model phrases prose
//!     better than a template does, so it goes into the prompt as a fact to be
//!     used rather than replacing the reply. This is grounding, not routing.
//!
//! What this is NOT: it does not touch scoring. The model still scores every
//! sentence and the agreement tally still records it, so consulting the engine
//! for a reply cannot quietly flatter the model/engine comparison this crate
//! exists to measure.

use crate::enkyklios::PredicateSignature;
use lexicon_grammaticae::lexicon::Lexicon;

/// How the engine came by an answer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// Derived by the CAS. Exact, and final.
    Computed,
    /// Retrieved from a knowledge base. True, but still wants phrasing.
    LookedUp,
}

/// WHERE a looked-up answer came from.
///
/// `Kind` says how much to trust it; this says who said it. They are not the
/// same question, and collapsing them is how a zoology fact from a Prolog pack
/// came to be announced to the model as coming from a dictionary. Provenance
/// is part of the fact: a reader who cannot tell a derived answer from a
/// consulted one cannot check either.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Source {
    /// Derived by the CAS.
    Cas,
    /// The engine's own reference data — thesaurus definitions, the elements,
    /// the particle ontology.
    Dictionary,
    /// A Prolog knowledge pack, consulted through Enkyklios.
    Knowledge,
}

impl Source {
    /// How the source is named INSIDE the prompt, as a noun phrase that reads
    /// naturally after "from".
    pub fn label(self) -> &'static str {
        match self {
            Source::Cas => "an exact calculation",
            Source::Dictionary => "a dictionary",
            Source::Knowledge => "a knowledge base",
        }
    }

    /// How it is named on SCREEN, where the user is deciding whether to
    /// believe a suddenly well-informed reply.
    pub fn screen_label(self) -> &'static str {
        match self {
            Source::Cas => "computed exactly",
            Source::Dictionary => "the engine's dictionary",
            Source::Knowledge => "the Prolog knowledge base",
        }
    }
}

/// An answer the engine produced on its own.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Consulted {
    pub kind: Kind,
    pub source: Source,
    pub answer: String,
}

impl Consulted {
    /// Should the model be skipped and this printed as the reply?
    pub fn is_final(&self) -> bool {
        self.kind == Kind::Computed
    }

    /// A looked-up result rendered for the system prompt, in the same shape as
    /// [`crate::recall::as_prompt_block`] so the two concatenate cleanly.
    ///
    /// Empty for a computed answer: that path never reaches the model, and
    /// emitting a block for it would put the same fact in twice on a caller
    /// that forgot to check [`Self::is_final`].
    ///
    /// Collapsed to one line and capped. A multi-paragraph definition dropped
    /// into a chat prompt does not read as a fact — it reads as the start of
    /// the transcript, and small models continue it instead of using it.
    pub fn as_prompt_block(&self) -> String {
        if self.is_final() {
            return String::new();
        }
        let mut flat = self.answer.split_whitespace().collect::<Vec<_>>().join(" ");
        if flat.chars().count() > MAX_FACT_CHARS {
            flat = flat.chars().take(MAX_FACT_CHARS).collect::<String>();
            flat.push('…');
        }
        format!(
            " Reference (from {}, true — use it, do not contradict it): {flat}",
            self.source.label()
        )
    }
}

/// How much of a looked-up answer reaches the prompt. Roughly a long sentence.
const MAX_FACT_CHARS: usize = 240;

/// A one-word turn that is conversation rather than a lookup.
///
/// Only single words are tested: "hello" is a greeting, but "what does hello
/// mean" is a question about the word and should be answered. Deliberately a
/// list and not a parser — this decides whether to ATTACH a true fact to a
/// prompt, so a miss costs a less-grounded reply and a false hit an irrelevant
/// one. Neither is worth more machinery than this.
pub fn is_social(input: &str) -> bool {
    let word = input.trim().trim_end_matches(['.', '!', '?', ',']).to_lowercase();
    if word.contains(char::is_whitespace) {
        return false;
    }
    matches!(
        word.as_str(),
        "hello"
            | "hi"
            | "hey"
            | "yo"
            | "greetings"
            | "thanks"
            | "thank"
            | "cheers"
            | "ok"
            | "okay"
            | "yes"
            | "yeah"
            | "no"
            | "nope"
            | "sure"
            | "please"
            | "sorry"
            | "bye"
            | "goodbye"
            | "right"
            | "really"
            | "maybe"
            | "well"
            | "so"
            | "oh"
            | "wow"
            | "nice"
            | "cool"
            | "good"
            | "great"
    )
}

/// Ask the engine whether it can answer `input` itself.
///
/// Returns `None` for ordinary conversation, which is most turns.
pub fn consult(lexicon: &Lexicon, input: &str) -> Option<Consulted> {
    // Computed first, and ungated. `answer::computed` already demands an
    // operator and a digit before it will hand anything to the CAS, so ordinary
    // prose cannot fall into it and no phrasing test is needed on top.
    if let Some(answer) = lexi::answer::computed(input) {
        return Some(Consulted { kind: Kind::Computed, source: Source::Cas, answer });
    }
    // One gate, and it is narrow on purpose. `answer` recognises its own query
    // frames ("what is X", "define X", "a synonym for X"), so a plain statement
    // already falls through it. The single shape that over-fires is a BARE
    // content word, which `answer` defines on sight — and "hello" is a word in
    // the dictionary. Left ungated, a greeting reaches the model with a
    // definition of "hello" attached as a fact to answer from.
    if is_social(input) {
        return None;
    }
    lexi::answer::answer(lexicon, input)
        .map(|answer| Consulted { kind: Kind::LookedUp, source: Source::Dictionary, answer })
}

/// Ask the engine, with Enkyklios as a dynamic knowledge source.
///
/// No knowledge-pack name, Prolog filename, or predicate name is embedded in
/// this function. Enkyklios reports the predicates it discovered, and this
/// small compiler matches the words in the user's question to those predicate
/// names. A future grammar/LM layer can replace this compiler with a richer
/// intermediate representation without changing the Enkyklios API.
pub fn consult_with_enkyklios(
    lexicon: &Lexicon,
    enkyklios: &mut Option<crate::enkyklios::KnowledgeBase>,
    input: &str,
) -> Option<Consulted> {
    if let Some(answer) = lexi::answer::computed(input) {
        return Some(Consulted { kind: Kind::Computed, source: Source::Cas, answer });
    }

    if let Some(kb) = enkyklios {
        if let Some(consulted) = consult_dynamic_kb(kb, input) {
            return Some(consulted);
        }
    }

    if is_social(input) {
        return None;
    }

    lexi::answer::answer(lexicon, input).map(|answer| Consulted {
        kind: Kind::LookedUp,
        source: Source::Dictionary,
        answer,
    })
}

/// Backwards-compatible alias for callers that still use the old name.
pub fn consult_with_zoology(
    lexicon: &Lexicon,
    enkyklios: &mut Option<crate::enkyklios::KnowledgeBase>,
    input: &str,
) -> Option<Consulted> {
    consult_with_enkyklios(lexicon, enkyklios, input)
}

fn consult_dynamic_kb(
    kb: &mut crate::enkyklios::KnowledgeBase,
    input: &str,
) -> Option<Consulted> {
    let words = normalize_words(input);
    if words.is_empty() {
        return None;
    }

    let predicates = kb.predicates().to_vec();
    let (subject, relation_words) = extract_question_parts(&words)?;

    // The question's OWN words first. Only if they reach nothing is the
    // engine's thesaurus used to rephrase the relation — "how fast" has to
    // find `speed_kmh`, and `fast` is a synonym of `speedy`. Second, because a
    // synonym is weaker evidence than the word actually asked, and this pass
    // decides which fact is presented to the model as true.
    if let Some(found) = answer_from_predicates(kb, &predicates, &subject, &relation_words) {
        return Some(found);
    }
    for alternative in synonyms_for(&relation_words) {
        if let Some(found) = answer_from_predicates(kb, &predicates, &subject, &[alternative]) {
            return Some(found);
        }
    }
    None
}

/// Every single-word rephrasing of a relation the engine's thesaurus offers.
///
/// Deliberately the engine's own lexicon rather than a table of zoology words
/// compiled into Rust: the pack can gain a domain without this file changing.
/// Multi-word relations are left alone — their words are already specific.
fn synonyms_for(relation_words: &[String]) -> Vec<String> {
    let [word] = relation_words else {
        return Vec::new();
    };
    let Some(entry) = lexicon_grammaticae::lexicon::thesaurus::lookup(word) else {
        return Vec::new();
    };
    let mut seen = std::collections::HashSet::new();
    let mut out: Vec<String> = entry
        .senses
        .iter()
        .flat_map(|s| s.synonyms.iter())
        // A synonym with a space cannot name a predicate part.
        .filter(|s| !s.contains(char::is_whitespace))
        .map(|s| s.to_lowercase())
        // Order is preference (the first sense is the likeliest), so dedup
        // must PRESERVE it — sorting to dedup would reshuffle that.
        .filter(|s| seen.insert(s.clone()))
        .collect();
    out.truncate(MAX_SYNONYMS);
    out
}

/// How many rephrasings one relation may be tried under. `lookup` merges every
/// sense, so an ambiguous word ("fast" is also fasting) brings unrelated words
/// with it; the cap bounds how far a wrong sense can wander.
const MAX_SYNONYMS: usize = 12;

fn answer_from_predicates(
    kb: &mut crate::enkyklios::KnowledgeBase,
    predicates: &[PredicateSignature],
    subject: &str,
    relation_words: &[String],
) -> Option<Consulted> {
    let relation = relation_words.join("_");

    // RANK the candidates rather than taking the first that matches. The
    // predicate list is sorted alphabetically, so a plain filter handed
    // "how much does a lion weigh" to `birth_weight_kg` (1.5) instead of
    // `weight_kg` (190) purely because b sorts before w — a wrong fact, which
    // is worse than no fact, because a looked-up answer is presented to the
    // model as true.
    let mut candidates: Vec<(i32, &PredicateSignature)> = predicates
        .iter()
        .filter_map(|p| relation_score(&p.name, relation_words, &relation).map(|s| (s, p)))
        .collect();
    // Best score first; ties broken by the shorter (less qualified) name, then
    // alphabetically so the choice never depends on iteration order.
    candidates.sort_by(|a, b| {
        b.0.cmp(&a.0)
            .then(a.1.name.len().cmp(&b.1.name.len()))
            .then(a.1.name.cmp(&b.1.name))
    });

    let subject_atom = subject.replace(' ', "_");
    for (_, predicate) in candidates {
        if !matches!(predicate.arity, 1 | 2) {
            continue;
        }

        // The subject as asked, then — only if that finds nothing — whatever
        // the pack actually calls it. Both are PULLS: the resolution asks
        // Prolog which subjects this predicate holds of, so no atom table is
        // read into Rust ahead of time and none reaches the prompt.
        for atom in std::iter::once(subject_atom.clone())
            .chain(resolve_subject(kb, predicate, &subject_atom))
        {
            if predicate.arity == 2 {
                if let Ok(bindings) = kb.query_all(&format!("{}({}, V).", predicate.name, atom)) {
                    if let Some(binding) = bindings.first().and_then(|b| b.get("V")) {
                        let value = lexicon_enkyklios::term_to_display(binding);
                        return Some(Consulted {
                            kind: Kind::LookedUp,
                            source: Source::Knowledge,
                            // The RESOLVED subject is named, not the one asked
                            // about: "elephant" may have landed on the African
                            // one, and a fact whose subject is silently swapped
                            // is a fact the reader cannot check.
                            answer: format!(
                                "{}: {} = {}",
                                atom.replace('_', " "),
                                predicate.name,
                                value
                            ),
                        });
                    }
                }
            }

            let query = match predicate.arity {
                1 => format!("{}({}).", predicate.name, atom),
                _ => format!("{}({}, true).", predicate.name, atom),
            };
            if kb.query_succeeds(&query).unwrap_or(false) {
                return Some(Consulted {
                    kind: Kind::LookedUp,
                    source: Source::Knowledge,
                    answer: format!("{}: {} is true.", atom.replace('_', " "), predicate.name),
                });
            }
        }
    }

    None
}

/// Ask the knowledge base which of ITS subjects the question meant.
///
/// The pack keys facts on species (`african_elephant`, `ball_python`) while a
/// question says "elephant" or "python", so an exact-atom query finds nothing
/// about data that is plainly there. Rather than compiling a synonym table
/// into Rust — which would have to be re-edited every time the pack gains a
/// species — this asks Prolog for the subjects the chosen predicate holds of
/// and keeps the ones whose name contains the asked-for word as a whole
/// underscore-separated part.
///
/// Bounded on purpose: at most [`MAX_SUBJECT_CANDIDATES`] are tried, sorted, so
/// an ambiguous word ("elephant" -> African and Asian) resolves the same way
/// every run instead of following solution order.
fn resolve_subject(
    kb: &mut crate::enkyklios::KnowledgeBase,
    predicate: &PredicateSignature,
    subject_atom: &str,
) -> Vec<String> {
    let query = match predicate.arity {
        1 => format!("{}(S).", predicate.name),
        2 => format!("{}(S, _).", predicate.name),
        _ => return Vec::new(),
    };
    let Ok(bindings) = kb.query_all(&query) else {
        return Vec::new();
    };

    let mut found: Vec<String> = bindings
        .iter()
        .filter_map(|b| b.get("S"))
        .filter_map(|term| match term {
            lexicon_enkyklios::Term::Atom(a) => Some(a.clone()),
            _ => None,
        })
        .filter(|atom| atom != subject_atom && names_the_same_thing(atom, subject_atom))
        .collect();
    found.sort();
    found.dedup();
    found.truncate(MAX_SUBJECT_CANDIDATES);
    found
}

/// Does `atom` contain `subject` as a whole underscore-separated part?
///
/// Part-wise, never substring: `lion` must not match `sea_lion`'s relative
/// `dandelion`, and matching on raw substrings is how a knowledge lookup
/// starts returning facts about the wrong animal.
fn names_the_same_thing(atom: &str, subject: &str) -> bool {
    let parts: Vec<&str> = atom.split('_').collect();
    subject
        .split('_')
        .all(|word| parts.iter().any(|p| *p == word))
}

/// How many pack subjects one ambiguous word may be tried against.
const MAX_SUBJECT_CANDIDATES: usize = 4;

/// How well does a predicate NAME answer a question about `relation_words`?
///
/// Higher is better; `None` means it is not a candidate at all. The bands
/// exist to separate a predicate that IS the relation (`weight_kg` for
/// "weight") from one that merely mentions it (`birth_weight_kg`,
/// `weight_kg_male`) — a qualifier changes what the fact means, so an
/// unqualified predicate must win whenever one exists.
fn relation_score(name: &str, relation_words: &[String], relation: &str) -> Option<i32> {
    let tokens: Vec<&str> = name.split('_').collect();
    // Trailing units (`_kg`, `_years`, `_kmh`) are how this pack spells the
    // value's dimension, not extra qualification, so they cost little.
    let extra = tokens.len().saturating_sub(relation_words.len()) as i32;

    if name == relation {
        return Some(1000);
    }
    // `weight_kg` for "weight": the relation leads, a unit follows.
    if tokens.len() >= relation_words.len()
        && tokens
            .iter()
            .zip(relation_words)
            .all(|(t, w)| t.eq_ignore_ascii_case(w))
    {
        return Some(800 - extra);
    }
    // `weight_kg` for "weigh": the leading token still names the relation.
    // Guarded on length — a two-letter relation prefixes half the lexicon.
    if let (Some(first), Some(word)) = (tokens.first(), relation_words.first()) {
        let shared = first.len().min(word.len());
        if shared >= MIN_PREFIX && (first.starts_with(word.as_str()) || word.starts_with(*first)) {
            return Some(600 - extra);
        }
    }
    // The relation appears, but not in the head position — a qualified
    // predicate such as `birth_weight_kg`. Usable only if nothing better ran.
    if tokens
        .iter()
        .any(|t| relation_words.iter().any(|w| t == w))
    {
        return Some(400 - extra);
    }
    // NOTE: there is deliberately no bare-substring band here. One existed, and
    // it answered "what does a lion eat" with `threats = habitat_loss` —
    // because "thr-EAT-s" contains "eat". A predicate matched on an accidental
    // substring produces a confidently WRONG fact, and a looked-up answer is
    // handed to the model as true, so silence is strictly better.
    None
}

/// Shortest relation prefix allowed to match a predicate's leading token.
const MIN_PREFIX: usize = 4;

fn normalize_words(input: &str) -> Vec<String> {
    input
        .trim()
        .trim_end_matches(['?', '.', '!'])
        .to_lowercase()
        .split_whitespace()
        .map(|w| w.trim_matches(|c: char| !c.is_ascii_alphanumeric() && c != '_'))
        .filter(|w| !w.is_empty())
        .map(str::to_owned)
        .collect()
}

fn extract_question_parts(words: &[String]) -> Option<(String, Vec<String>)> {
    if words.len() < 3 {
        return None;
    }

    // "How much does a blue whale weigh" / "How heavy is a blue whale"
    if words.first().map(String::as_str) == Some("how") {
        if let Some(does) = words.iter().position(|w| w == "does") {
            if does + 2 < words.len() {
                let subject_start = does + 1;
                let relation = words[subject_start..].to_vec();
                if let Some(first_relation) = relation.iter().position(|w| w == "weigh" || w == "weight" || w == "heavy") {
                    let subject = relation[..first_relation].join(" ");
                    let relation_words = vec![relation[first_relation].clone()];
                    return subject_after_article(subject, relation_words);
                }
            }
        }
        if let Some(is) = words.iter().position(|w| w == "is") {
            if is > 1 && is + 1 < words.len() {
                let subject = words[is + 1..].join(" ");
                let relation = words[1..is].to_vec();
                return subject_after_article(subject, relation);
            }
        }
    }

    // "What does a lion eat" / "What does a blue whale weigh" — do-support with
    // the relation stranded at the end. The "how much does …" branch above only
    // fires for a fixed set of weight words, so every other verb had no frame
    // at all and the question was not even parsed.
    if matches!(words.first().map(String::as_str), Some("what" | "where" | "when")) {
        if let Some(does) = words.iter().position(|w| matches!(w.as_str(), "does" | "do" | "did")) {
            // Need a subject BETWEEN the operator and the stranded verb.
            if does + 2 < words.len() {
                let subject = words[does + 1..words.len() - 1].join(" ");
                let relation = vec![words[words.len() - 1].clone()];
                if let Some(parts) = subject_after_article(subject, relation) {
                    return Some(parts);
                }
            }
        }
    }

    // "What is the weight of a blue whale"
    if words.first().map(String::as_str) == Some("what") {
        if let Some(of) = words.iter().position(|w| w == "of") {
            if of > 1 && of + 1 < words.len() {
                let relation = words[1..of].iter().filter(|w| *w != "is" && *w != "the").cloned().collect();
                let subject = words[of + 1..].join(" ");
                return subject_after_article(subject, relation);
            }
        }
    }

    // "Is a lion dangerous" / "Is a tiger a carnivore"
    if words.first().map(String::as_str) == Some("is") || words.first().map(String::as_str) == Some("are") {
        let mut rest = words[1..].to_vec();
        while matches!(rest.first().map(String::as_str), Some("a" | "an" | "the")) {
            rest.remove(0);
        }
        if rest.len() >= 2 {
            let split = rest.iter().position(|w| w == "a" || w == "an").unwrap_or(rest.len() - 1);
            let subject = rest[..split].join(" ");
            let relation = rest[split..].iter().filter(|w| *w != "a" && *w != "an" && *w != "the").cloned().collect();
            return Some((subject, relation));
        }
    }

    None
}

fn subject_after_article(subject: String, relation: Vec<String>) -> Option<(String, Vec<String>)> {
    let subject = subject
        .strip_prefix("a ")
        .or_else(|| subject.strip_prefix("an "))
        .or_else(|| subject.strip_prefix("the "))
        .unwrap_or(&subject)
        .trim()
        .to_owned();
    if subject.is_empty() || relation.is_empty() {
        None
    } else {
        Some((subject, relation))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lexicon() -> Lexicon {
        crate::engine()
    }

    /// The bug this ranking exists to stop: "how much does a lion weigh"
    /// answered `birth_weight_kg = 1.5` instead of `weight_kg = 190`, because
    /// the predicate list is sorted and `b` precedes `w`. A qualified
    /// predicate is a DIFFERENT fact, and a looked-up answer is handed to the
    /// model as true, so picking the wrong one is worse than picking none.
    #[test]
    fn an_unqualified_predicate_outranks_a_qualified_one() {
        let relation = vec!["weight".to_string()];
        let plain = relation_score("weight_kg", &relation, "weight").expect("candidate");
        for qualified in ["birth_weight_kg", "weight_kg_male", "weight_range_kg"] {
            let score = relation_score(qualified, &relation, "weight");
            assert!(
                score.is_none_or(|s| s < plain),
                "{qualified} must not outrank weight_kg ({score:?} vs {plain})"
            );
        }

        // Same shape, and the one that shipped wrong in the other direction.
        let relation = vec!["conservation".to_string(), "status".to_string()];
        let status = relation_score("conservation_status", &relation, "conservation_status");
        let authority = relation_score("conservation_authority", &relation, "conservation_status");
        assert!(status > authority, "{status:?} vs {authority:?}");
    }

    /// "weigh" is not "weight", and the pack spells the value with its unit.
    #[test]
    fn a_verb_still_reaches_the_predicate_that_answers_it() {
        let relation = vec!["weigh".to_string()];
        let plain = relation_score("weight_kg", &relation, "weigh");
        assert!(plain.is_some(), "weight_kg should answer 'weigh'");
        assert!(plain > relation_score("birth_weight_kg", &relation, "weigh"));
    }

    /// The false positive a substring match produced: "what does a lion eat"
    /// answered `threats = habitat_loss`, because "thr-EAT-s" contains "eat".
    /// Answering nothing is correct here; answering that is not.
    #[test]
    fn an_accidental_substring_is_not_a_relation() {
        let relation = vec!["eat".to_string()];
        assert_eq!(relation_score("threats", &relation, "eat"), None);
        assert_eq!(relation_score("heat_tolerance", &relation, "eat"), None);
        // The real relation still scores, so this is not blanket silence.
        assert!(relation_score("weight_kg", &["weigh".to_string()], "weigh").is_some());
    }

    /// Subject matching is part-wise, never substring: a raw `contains` would
    /// let a question about a lion pull facts about a dandelion.
    #[test]
    fn a_subject_matches_whole_parts_not_substrings() {
        assert!(names_the_same_thing("african_elephant", "elephant"));
        assert!(names_the_same_thing("ball_python", "python"));
        assert!(names_the_same_thing("blue_whale", "blue_whale"));
        assert!(!names_the_same_thing("dandelion", "lion"));
        assert!(!names_the_same_thing("elephant_seal", "elephant_shrew"));
    }

    /// The complaint that started this: a reasoning model thinking about 2 + 2.
    #[test]
    fn arithmetic_is_computed_and_final() {
        for q in ["2 + 2", "What is 2 + 2?", "what's 2+2?", "12 times 12"] {
            let c = consult(&Lexicon::new(), q).unwrap_or_else(|| panic!("{q:?} unanswered"));
            assert_eq!(c.kind, Kind::Computed, "{q:?} -> {c:?}");
            assert!(c.is_final(), "{q:?}");
            assert!(c.as_prompt_block().is_empty(), "a final answer needs no prompt block");
        }
        assert!(consult(&Lexicon::new(), "2 + 2").unwrap().answer.contains('4'));
    }

    /// Calculus and algebra are computed too — the point is not that the engine
    /// can add, it is that anything the CAS derives beats a sampled guess.
    #[test]
    fn the_cas_answers_beyond_arithmetic() {
        let d = consult(&Lexicon::new(), "What is the derivative of x^2?").unwrap();
        assert_eq!(d.kind, Kind::Computed);
        assert!(d.answer.contains("2*x") || d.answer.contains("2x"), "{d:?}");

        let s = consult(&Lexicon::new(), "solve x + 3 = 7").unwrap();
        assert_eq!(s.kind, Kind::Computed);
        assert!(s.answer.contains('4'), "{s:?}");

        let r = consult(&Lexicon::new(), "What is the square root of 16?").unwrap();
        assert_eq!(r.kind, Kind::Computed);
        assert!(r.answer.contains('4'), "{r:?}");
    }

    /// A definition is grounding, not an answer: it must reach the model as a
    /// fact and must NOT replace the reply.
    #[test]
    fn a_definition_grounds_the_model_instead_of_replacing_it() {
        let c = consult(&lexicon(), "What is a dog?").expect("dog is in the lexicon");
        assert_eq!(c.kind, Kind::LookedUp);
        assert!(!c.is_final());
        let block = c.as_prompt_block();
        assert!(block.starts_with(" Reference"), "{block:?}");
        assert!(!block.contains('\n'), "a prompt fact is one line: {block:?}");
    }

    /// The gate. Without it every greeting carries a dictionary entry into the
    /// prompt — verified by the second half, which is what the gate lets past.
    #[test]
    fn a_greeting_is_not_a_lookup_but_a_bare_topic_is() {
        let l = lexicon();
        for social in ["hello", "Hi!", "thanks", "ok", "no"] {
            assert_eq!(consult(&l, social), None, "{social:?}");
        }
        assert_eq!(consult(&l, "I saw a dog."), None);
        for lookup in ["What is a dog?", "define dog", "helium", "a synonym for happy"] {
            assert!(consult(&l, lookup).is_some(), "{lookup:?}");
        }
    }

    /// Statements still reach the model untouched even when they contain a word
    /// the engine could define — the reply to "I like helium." is conversation,
    /// not an element datasheet.
    #[test]
    fn a_statement_about_a_known_word_is_left_alone() {
        assert_eq!(consult(&lexicon(), "I like helium."), None);
    }

    #[test]
    fn a_long_definition_is_capped_to_one_prompt_line() {
        let c = Consulted {
            kind: Kind::LookedUp,
            source: Source::Dictionary,
            answer: "word: ".to_string() + &"very long ".repeat(200),
        };
        let block = c.as_prompt_block();
        assert!(block.chars().count() < MAX_FACT_CHARS + 120, "{}", block.len());
        assert!(block.ends_with('…'));
    }

    /// A fact must say where it came from. A zoology fact pulled from a Prolog
    /// pack used to reach the model labelled "from a dictionary" — the label
    /// was hardcoded, so grounding misreported its own provenance.
    #[test]
    fn a_fact_is_labelled_with_the_source_it_actually_came_from() {
        let prolog = Consulted {
            kind: Kind::LookedUp,
            source: Source::Knowledge,
            answer: "lion: weight_kg = 190".to_string(),
        };
        let block = prolog.as_prompt_block();
        assert!(block.contains("knowledge base"), "{block}");
        assert!(!block.contains("dictionary"), "a Prolog fact is not a dictionary fact: {block}");

        let defined = Consulted {
            kind: Kind::LookedUp,
            source: Source::Dictionary,
            answer: "lion: a large cat".to_string(),
        };
        assert!(defined.as_prompt_block().contains("dictionary"));
    }
}