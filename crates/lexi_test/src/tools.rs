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

    if let Some((subject, relation_words, wants)) = extract_question_parts(&words) {
        // The question's OWN words first. Only if they reach nothing is the
        // engine's thesaurus used to rephrase the relation — "how fast" has to
        // find `speed_kmh`, and `fast` is a synonym of `speedy`. Second,
        // because a synonym is weaker evidence than the word actually asked,
        // and this pass decides which fact is presented to the model as true.
        if let Some(found) = answer_from_predicates(kb, &predicates, &subject, &relation_words, wants)
        {
            return Some(found);
        }
        for alternative in synonyms_for(&relation_words) {
            if let Some(found) =
                answer_from_predicates(kb, &predicates, &subject, &[alternative], wants)
            {
                return Some(found);
            }
        }
    }

    // No relation was asked for, or none was found. "What is a lion?" names a
    // subject and NO relation, so every frame above declines — and the KB was
    // then passed over for the dictionary on a subject it holds thirty facts
    // about. The KB must be the one to say it has nothing, not merely fail to
    // parse the question.
    let subject = extract_bare_subject(&words)?;
    describe_subject(kb, &predicates, &subject)
}

/// The subject of a question that asks WHAT something is, with no relation.
///
/// "What is a lion?", "Define lion.", "Tell me about a lion." Each names a
/// subject and nothing else, which is exactly the shape every relation frame
/// declines. Returns `None` for anything carrying a relation, so this can only
/// ever run after those frames have had their turn.
fn extract_bare_subject(words: &[String]) -> Option<String> {
    // A relation word means this is not a bare subject; "of" in particular is
    // the relation frame's own marker.
    if words.iter().any(|w| w == "of") {
        return None;
    }

    let rest: &[String] = match words.first().map(String::as_str) {
        Some("what") | Some("who") => {
            let second = words.get(1).map(String::as_str)?;
            if !matches!(second, "is" | "are" | "was" | "were") {
                return None;
            }
            &words[2..]
        }
        Some("define") | Some("describe") => &words[1..],
        // "tell me about X"
        Some("tell") => {
            let about = words.iter().position(|w| w == "about")?;
            &words[about + 1..]
        }
        _ => return None,
    };

    let mut rest = rest.to_vec();
    while matches!(rest.first().map(String::as_str), Some("a" | "an" | "the")) {
        rest.remove(0);
    }
    // A multi-word tail here is a sentence, not a subject; keeping it would
    // manufacture atoms like `a_lion_that_lives_in_africa`.
    if rest.is_empty() || rest.len() > MAX_SUBJECT_WORDS {
        return None;
    }
    Some(rest.join("_"))
}

/// Longest subject a bare "what is …" may name. Two covers "blue whale".
const MAX_SUBJECT_WORDS: usize = 2;

/// Say what the knowledge base holds a subject to BE.
///
/// Reads the arity-1 predicates that succeed for the subject — in this pack
/// `mammal`, `carnivore`, `vertebrate`, `warm_blooded` — which is a generic
/// notion of category membership, not a list of zoology predicates compiled
/// into Rust. Ordered MOST SPECIFIC first, specificity being how few subjects
/// satisfy the predicate: `needs_water` holds of everything and says nothing,
/// `dangerous_animal` holds of few and says a lot. Capped, because this is
/// grounding for one prompt line, not a database dump.
fn describe_subject(
    kb: &mut crate::enkyklios::KnowledgeBase,
    predicates: &[PredicateSignature],
    subject: &str,
) -> Option<Consulted> {
    let unary: Vec<&PredicateSignature> =
        predicates.iter().filter(|p| p.arity == 1).collect();

    // The subject as asked, then whatever the pack calls it — the same
    // species-vs-genus problem the relation path has.
    let mut atoms = vec![subject.to_string()];
    for predicate in &unary {
        if kb.query_succeeds(&format!("{}({}).", predicate.name, subject)).unwrap_or(false) {
            atoms.truncate(1);
            break;
        }
        atoms.extend(resolve_subject(kb, predicate, subject));
        if atoms.len() > 1 {
            break;
        }
    }

    for atom in atoms {
        let mut held: Vec<(usize, String)> = Vec::new();
        for predicate in &unary {
            if !kb
                .query_succeeds(&format!("{}({}).", predicate.name, atom))
                .unwrap_or(false)
            {
                continue;
            }
            // How many subjects satisfy it — lower is more informative.
            let breadth = kb
                .query_all(&format!("{}(S).", predicate.name))
                .map(|s| s.len())
                .unwrap_or(usize::MAX);
            held.push((breadth, predicate.name.clone()));
        }
        let facts = identifying_facts(kb, predicates, &atom);
        if held.is_empty() && facts.is_empty() {
            continue;
        }
        held.sort();
        let categories: Vec<String> =
            held.into_iter().take(MAX_CATEGORIES).map(|(_, name)| name).collect();

        // Categories say what KIND of thing it is; the facts say WHICH thing.
        // Both, because categories alone are nearly identical for any two
        // animals — lion and gray wolf shared five of six — and a model handed
        // only those has nothing to tell them apart, so it reaches for its own
        // weights and answers "Ursidae" for a wolf.
        let mut answer = format!("{} is: {}", atom.replace('_', " "), categories.join(", "));
        if !facts.is_empty() {
            answer.push_str("; ");
            answer.push_str(&facts.join(", "));
        }
        return Some(Consulted {
            kind: Kind::LookedUp,
            source: Source::Knowledge,
            answer,
        });
    }
    None
}

/// How many categories a description may name. A prompt line, not a dump.
const MAX_CATEGORIES: usize = 4;

/// How many `key = value` facts ride along with the categories.
const MAX_FACTS: usize = 4;

/// The facts that pick this subject OUT, rather than group it in.
///
/// Ranked by how many distinct values the predicate takes across the whole
/// pack: `scientific_name` has one per animal and so says everything about
/// identity, `diet_type` has three and says almost nothing. That is the same
/// "specificity is fewness" idea the category ranking above uses, read from
/// the other end, and — like it — no domain predicate is named in Rust. A
/// chemistry pack's `atomic_number` would rank itself.
///
/// Only predicates holding ONE value for this subject are eligible. A
/// multi-valued one (several habitats, several continents, several prey
/// species) cannot be reported as a single fact without implying it is the
/// only one, and a fact that quietly drops its siblings is the kind of wrong
/// a `LookedUp` answer must not carry.
fn identifying_facts(
    kb: &mut crate::enkyklios::KnowledgeBase,
    predicates: &[PredicateSignature],
    atom: &str,
) -> Vec<String> {
    let mut scored: Vec<(usize, String, String)> = Vec::new();

    for predicate in predicates.iter().filter(|p| p.arity == 2) {
        let Ok(held) = kb.query_all(&format!("{}({}, V).", predicate.name, atom)) else {
            continue;
        };
        if held.len() != 1 {
            continue; // absent, or multi-valued — see above
        }
        let Some(value) = held[0].get("V") else { continue };
        let value = lexicon_enkyklios::term_to_display(value);

        // A value that just restates the subject is not a fact about it.
        // `common_name = Gray Wolf` for `gray_wolf` costs a slot and tells the
        // model something it was already told by the question.
        if normalize(&value) == normalize(atom) {
            continue;
        }
        // Prose is not a one-line fact. `diet_description` is ninety
        // characters and crowded out four real facts against the 240-char
        // prompt cap.
        if value.chars().count() > MAX_FACT_VALUE_CHARS {
            continue;
        }

        // How many DISTINCT values does this predicate take at all? Counted
        // rather than assumed, so the ranking follows the pack.
        let distinct = kb
            .query_all(&format!("{}(_, V).", predicate.name))
            .map(|rows| {
                rows.iter()
                    .filter_map(|b| b.get("V"))
                    .map(lexicon_enkyklios::term_to_display)
                    .collect::<std::collections::BTreeSet<_>>()
                    .len()
            })
            .unwrap_or(0);
        scored.push((distinct, predicate.name.clone(), value));
    }

    // Most distinct first — most identifying first.
    scored.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));

    // Two predicates carrying the SAME value are one fact said twice
    // (`scientific_name` and `species_name` are both "Canis lupus"). Keep the
    // first, which the ranking has already put in the better order.
    let mut seen: std::collections::BTreeSet<String> = std::collections::BTreeSet::new();
    scored
        .into_iter()
        .filter(|(_, _, value)| seen.insert(normalize(value)))
        .take(MAX_FACTS)
        .map(|(_, name, value)| format!("{name} = {value}"))
        .collect()
}

/// Longest value that still reads as a FACT rather than a paragraph.
const MAX_FACT_VALUE_CHARS: usize = 40;

/// Compare a Prolog atom and a display string without caring which is which:
/// `gray_wolf` and `Gray Wolf` name the same thing.
fn normalize(s: &str) -> String {
    s.chars()
        .filter(|c| c.is_alphanumeric())
        .flat_map(|c| c.to_lowercase())
        .collect()
}

/// Every single-word rephrasing of a relation the engine's thesaurus offers.
///
/// Deliberately the engine's own lexicon rather than a table of zoology words
/// compiled into Rust: the pack can gain a domain without this file changing.
/// Multi-word relations are left alone — their words are already specific.
///
/// A verb's NOUN FORMS come first ("weigh" -> weight, mass; "eat" -> diet):
/// predicates are named by nouns, and the noun a verb is asked about is
/// stronger evidence than a synonym, which `lookup` merges across senses.
fn synonyms_for(relation_words: &[String]) -> Vec<String> {
    use lexicon_grammaticae::lexicon::thesaurus;
    let [word] = relation_words else {
        return Vec::new();
    };
    let noun_forms = thesaurus::noun_forms(word);
    let entry = thesaurus::lookup(word);
    let synonyms = entry.iter().flat_map(|e| e.senses.iter()).flat_map(|s| s.synonyms.iter());
    let mut seen = std::collections::HashSet::new();
    let mut out: Vec<String> = noun_forms
        .iter()
        .chain(synonyms)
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
    wants: Wants,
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
        // A magnitude question cannot be answered by `true`. See [`Wants`] —
        // without this, anatomy's `long_bone/1` answers "How long is a femur?"
        // and also shadows the synonym pass that finds `length_cm`.
        if wants == Wants::Value && predicate.arity == 1 {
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
                    // EVERY value, not the first: `diet_item(lion, _)` holds six
                    // times, and reporting zebra alone tells the model a lion
                    // eats only zebra — the same false implication that keeps
                    // multi-valued predicates out of `describe_subject`. Here
                    // the question named the relation, so the whole set is
                    // the answer. Deduplicated, solution order preserved.
                    let mut seen = std::collections::HashSet::new();
                    let values: Vec<String> = bindings
                        .iter()
                        .filter_map(|b| b.get("V"))
                        .map(lexicon_enkyklios::term_to_display)
                        .filter(|v| seen.insert(v.clone()))
                        .collect();
                    if !values.is_empty() {
                        let value = values.join(", ");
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

/// What SHAPE of answer a question frame demands.
///
/// Introduced when the anatomy pack landed beside zoology. Anatomy carries far
/// more derived CATEGORY predicates than zoology did (`long_bone/1`,
/// `vital_organ/1`, `hollow_organ/1`), and one of them shadowed a measurement:
/// "How long is a femur?" answered `long_bone is true.` instead of
/// `length_cm = 48`, because `long_bone` matches the word "long" exactly and so
/// outranks everything.
///
/// The answer is not a better score for `length_cm` — it is that a magnitude
/// question CANNOT be answered by `true`. An arity-1 predicate yields only
/// success, so it is not a candidate for a frame asking how much or how long.
/// Excluding it also unblocks the synonym fallback, which only runs when the
/// direct pass finds nothing: with `long_bone` out of the way, "long" rephrases
/// to "lengthy", which reaches `length_cm`. That is the whole fix — the
/// thesaurus route already worked and was simply never reached.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Wants {
    /// A magnitude or a named value.
    Value,
    /// A value or a plain yes — "Is a lion a carnivore?" is answered by `true`.
    Either,
}

fn extract_question_parts(words: &[String]) -> Option<(String, Vec<String>, Wants)> {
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
                    return subject_after_article(subject, relation_words, Wants::Value);
                }
            }
        }
        if let Some(is) = words.iter().position(|w| w == "is") {
            if is > 1 && is + 1 < words.len() {
                let subject = words[is + 1..].join(" ");
                let relation = words[1..is].to_vec();
                return subject_after_article(subject, relation, Wants::Value);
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
                if let Some(parts) = subject_after_article(subject, relation, Wants::Value) {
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
                // "What is the weight of a lion" names the relation and asks
                // for its value, so `true` is not an answer here either.
                return subject_after_article(subject, relation, Wants::Value);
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
            // "Is a lion a carnivore" / "Is a lion dangerous" — a yes IS the
            // answer, so arity-1 category predicates stay eligible here.
            return Some((subject, relation, Wants::Either));
        }
    }

    None
}

fn subject_after_article(
    subject: String,
    relation: Vec<String>,
    wants: Wants,
) -> Option<(String, Vec<String>, Wants)> {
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
        Some((subject, relation, wants))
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

    /// A grounding fact whose value merely restates the subject teaches the
    /// model nothing and costs a slot the real facts needed. `common_name =
    /// Gray Wolf` for `gray_wolf` is the case that occurred.
    #[test]
    fn a_subject_and_its_display_name_are_recognised_as_the_same_thing() {
        assert_eq!(normalize("gray_wolf"), normalize("Gray Wolf"));
        assert_eq!(normalize("african_elephant"), normalize("African Elephant"));
        // And genuinely different values stay different — a normalizer that
        // collapsed everything would silently drop every fact.
        assert_ne!(normalize("Canis lupus"), normalize("gray_wolf"));
        assert_ne!(normalize("Canidae"), normalize("Ursidae"));
    }

    /// Two predicates carrying the same value are one fact said twice
    /// (`scientific_name` and `species_name` are both "Canis lupus"), and the
    /// deduplication keys on the same normalization.
    #[test]
    fn the_same_value_under_two_names_is_one_fact() {
        let mut seen = std::collections::BTreeSet::new();
        assert!(seen.insert(normalize("Canis lupus")));
        assert!(!seen.insert(normalize("Canis lupus")), "the duplicate must be rejected");
        assert!(seen.insert(normalize("Canis")), "a shorter DIFFERENT value is not a duplicate");
    }
}