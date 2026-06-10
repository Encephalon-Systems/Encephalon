// src/lexicon/semantics/coherence.rs - Semantic coherence checking

use super::semantic_fields::{get_semantic_field, are_compatible, SemanticField};
use crate::lexicon::WordType;
use once_cell::sync::Lazy;
use std::collections::HashSet;

#[derive(Debug, Clone)]
pub struct CoherenceResult {
    pub plausible: bool,
    pub plausibility: f32,
    pub violations: Vec<String>,
}

pub struct CoherenceChecker;

impl CoherenceChecker {
    pub fn new() -> Self {
        Self
    }
    
    pub fn check(&self, sentence: &str) -> CoherenceResult {
        let words: Vec<&str> = sentence.split_whitespace().collect();
        let mut violations = Vec::new();
        let mut score: f32 = 1.0;
        
        // Check subject-verb compatibility
        if words.len() >= 2 {
            let subject = words[0];
            let verb = words[1];
            
            if !self.subject_verb_compatible(subject, verb) {
                violations.push(format!("Subject '{}' and verb '{}' may be semantically incompatible", subject, verb));
                score -= 0.3;
            }
        }
        
        // Check adjective-noun compatibility
        for i in 0..words.len().saturating_sub(1) {
            let current = words[i];
            let next = words[i + 1];
            
            let field1 = get_semantic_field(current);
            let field2 = get_semantic_field(next);
            
            // Adjective-noun pairs should be compatible
            if self.is_adjective(current) && self.is_noun(next) {
                if !are_compatible(&field1, &field2) {
                    violations.push(format!("Adjective '{}' may not fit with noun '{}'", current, next));
                    score -= 0.2;
                }
            }
        }
        
        let plausibility = if score < 0.0 { 0.0 } else if score > 1.0 { 1.0 } else { score };
        
        CoherenceResult {
            plausible: plausibility > 0.5,
            plausibility,
            violations,
        }
    }
    
    /// Tag-aware coherence check. Unlike `check`, this uses the validator's
    /// resolved POS tags to locate the real subject head noun and main (action)
    /// verb, then applies *conservative* selectional restrictions. Two kinds:
    ///
    /// 1. **Subject animacy** — flagged only when an unambiguously inanimate
    ///    subject is paired with a verb that requires a sentient/animate agent
    ///    (e.g. "the rock sleeps").
    /// 2. **Object selection** — flagged only when a verb with a clear object
    ///    requirement (eat → edible, drink → drinkable, ride → rideable,
    ///    marry → a person) takes a direct object whose semantic field is a
    ///    known concrete kind outside that requirement (e.g. "the man eats a
    ///    car"). Oblique nouns behind a preposition are never treated as the
    ///    object, and abstract/unknown objects draw no opinion.
    ///
    /// When no subject+action-verb pair is present (questions, fragments,
    /// copular "X is Y"), it returns None — there is nothing to judge.
    pub fn check_tagged(&self, words: &[String], tags: &[WordType]) -> Option<CoherenceResult> {
        let (subj_i, verb_i) = find_subject_and_verb(tags)?;
        let subject = words[subj_i].to_lowercase();
        let verb = words[verb_i].to_lowercase();

        let subj_field = get_semantic_field(&subject);
        let mut violations = Vec::new();
        let mut score: f32 = 1.0;

        if animacy(&subj_field) == Animacy::Inanimate {
            if let Some(base) = animate_verb_base(&verb) {
                violations.push(format!("'{}' (inanimate) can't '{}'", subject, base));
                score -= 0.6;
            }
        }

        // Object selectional restriction: e.g. you can eat food but not a car.
        if let Some((base, sel)) = object_selection(&verb) {
            if let Some(obj_i) = find_object(tags, verb_i) {
                let object = words[obj_i].to_lowercase();
                let obj_field = get_semantic_field(&object);
                if is_concrete(&obj_field) && !sel.allowed.contains(&obj_field) {
                    violations.push(format!(
                        "can't '{}' {} '{}' — '{}' isn't {}",
                        base, indefinite_article(&object), object, object, sel.label
                    ));
                    score -= 0.6;
                }
            }
        }

        let plausibility = score.clamp(0.0, 1.0);
        Some(CoherenceResult {
            plausible: plausibility > 0.5,
            plausibility,
            violations,
        })
    }

    pub fn subject_verb_compatible(&self, subject: &str, verb: &str) -> bool {
        let subj_field = get_semantic_field(subject);
        let verb_field = get_semantic_field(verb);
        
        // Animate subjects can perform actions
        match subj_field {
            SemanticField::Animal | SemanticField::Human => {
                matches!(verb_field, 
                    SemanticField::Movement | 
                    SemanticField::Communication | 
                    SemanticField::Creation)
            }
            SemanticField::Vehicle => {
                matches!(verb_field, SemanticField::Movement)
            }
            SemanticField::Building => {
                matches!(verb_field, SemanticField::Unknown) // Buildings don't typically act
            }
            _ => true,
        }
    }
    
    fn is_adjective(&self, word: &str) -> bool {
        let lower = word.to_lowercase();
        matches!(get_semantic_field(&lower),
            SemanticField::Emotion |
            SemanticField::Color |
            SemanticField::Shape |
            SemanticField::Quality |
            SemanticField::Quantity
        )
    }
    
    fn is_noun(&self, word: &str) -> bool {
        let lower = word.to_lowercase();
        matches!(get_semantic_field(&lower),
            SemanticField::Animal |
            SemanticField::Human |
            SemanticField::Vehicle |
            SemanticField::Building |
            SemanticField::Food |
            SemanticField::Artifact
        )
    }
}

#[derive(PartialEq)]
enum Animacy {
    Animate,
    Inanimate,
    Unknown,
}

/// Coarse animacy of a noun's semantic field. Only `Inanimate` drives a
/// violation; `Unknown` (e.g. bare pronouns, words outside the field map) is
/// deliberately treated as "no opinion" so the check never guesses.
fn animacy(field: &SemanticField) -> Animacy {
    use SemanticField::*;
    match field {
        Animal | Human | Family => Animacy::Animate,
        Artifact | Vehicle | Building | Food | Liquid | Clothing | Tool | Plant
        | Body | Nature | Weather | Shape | Color | Sound | Thought | Time | Text => Animacy::Inanimate,
        _ => Animacy::Unknown,
    }
}

/// Locate (subject-index, verb-index): the first subject noun/pronoun and the
/// first *action* verb that follows it. A copular `be` is skipped — "the rock
/// is heavy" ascribes a property and is perfectly coherent.
fn find_subject_and_verb(tags: &[WordType]) -> Option<(usize, usize)> {
    let subj = tags.iter().position(|t| {
        matches!(
            t,
            WordType::NounSg | WordType::NounPl | WordType::PronounSubj | WordType::PronounSg3
        )
    })?;
    let verb = tags[subj + 1..].iter().position(|t| {
        matches!(
            t,
            WordType::VerbSg | WordType::VerbPl | WordType::VerbBase | WordType::VerbPast
        )
    })?;
    Some((subj, subj + 1 + verb))
}

/// Verbs whose subject must be a sentient/animate agent: predicates of
/// perception, cognition, emotion, communication, and bodily life. Movement is
/// deliberately excluded (rivers flow, cars move), keeping the check
/// false-positive-averse.
static ANIMATE_VERBS: Lazy<HashSet<&'static str>> = Lazy::new(|| {
    [
        // perception / cognition
        "see", "hear", "smell", "taste", "feel", "watch", "notice", "think",
        "believe", "know", "understand", "realize", "realise", "remember",
        "forget", "learn", "imagine", "wonder", "decide", "guess", "consider",
        "read", "study", "plan", "choose", "ponder", "recall", "doubt",
        "expect", "intend", "assume", "suspect", "dream",
        // emotion / volition
        "love", "hate", "like", "dislike", "enjoy", "want", "wish", "hope",
        "fear", "worry", "prefer", "mind", "desire", "crave", "admire",
        "respect", "trust", "regret", "grieve", "mourn", "celebrate",
        // communication
        "speak", "talk", "say", "tell", "ask", "answer", "reply", "shout",
        "whisper", "sing", "argue", "promise", "complain", "greet", "apologize",
        "apologise", "agree", "disagree", "explain", "boast", "scold",
        // bodily / life
        "sleep", "eat", "drink", "breathe", "wake", "laugh", "cry",
        "smile", "blink", "chew", "swallow", "yawn", "die", "live", "weep",
        "grin", "frown", "nod", "wink", "sneeze", "cough", "snore",
        // intentional acts
        "pray", "worship", "kneel", "meditate",
    ]
    .into_iter()
    .collect()
});

/// If `verb` (in any common inflection) requires an animate agent, return its
/// canonical base form (for a readable message); otherwise None.
fn animate_verb_base(verb: &str) -> Option<&'static str> {
    verb_lemmas(verb)
        .iter()
        .find_map(|l| ANIMATE_VERBS.get(l.as_str()).copied())
}

/// A verb that constrains the semantic kind of its direct object. `allowed`
/// lists the object fields that make sense; `label` describes the requirement
/// for the message (e.g. "edible").
struct ObjSel {
    verbs: &'static [&'static str],
    allowed: &'static [SemanticField],
    label: &'static str,
}

/// Verbs with a clear, hard-to-argue object requirement. Deliberately small and
/// high-precision — each entry is a verb whose unacceptable objects are
/// uncontroversial, so the check stays false-positive-averse. Polysemous verbs
/// ("build", "kill", "drive", "play", "wear") are intentionally omitted because
/// their idiomatic/metaphoric objects would trip false alarms.
static OBJECT_SELECTION: Lazy<Vec<ObjSel>> = Lazy::new(|| {
    use SemanticField::*;
    vec![
        // Ingestion — animals can be prey, so Animal counts as edible; liquids
        // can be consumed too (eat soup / drink water share an ingestible kind).
        ObjSel {
            verbs: &[
                "eat", "devour", "chew", "munch", "swallow", "gobble", "nibble",
                "bite", "gnaw", "chomp",
            ],
            allowed: &[Food, Liquid, Plant, Animal, Body],
            label: "edible",
        },
        // Drinking — strictly a liquid now that liquids are their own field.
        ObjSel {
            verbs: &["drink", "sip", "gulp", "guzzle", "swig", "slurp"],
            allowed: &[Liquid],
            label: "drinkable",
        },
        // Riding — vehicles and mountable animals.
        ObjSel {
            verbs: &["ride", "mount"],
            allowed: &[Vehicle, Animal],
            label: "rideable",
        },
        // Marrying — you marry a person.
        ObjSel {
            verbs: &["marry", "wed"],
            allowed: &[Human, Family],
            label: "a person",
        },
        // Reading / writing — the object must be something textual.
        ObjSel {
            verbs: &["read", "reread", "proofread", "skim"],
            allowed: &[Text],
            label: "readable",
        },
        ObjSel {
            verbs: &["write", "rewrite", "pen", "scribble", "draft", "compose"],
            allowed: &[Text],
            label: "something written",
        },
    ]
});

/// If `verb` (in any common inflection) constrains its object, return
/// (canonical base, restriction); otherwise None.
fn object_selection(verb: &str) -> Option<(&'static str, &'static ObjSel)> {
    for lemma in verb_lemmas(verb) {
        for sel in OBJECT_SELECTION.iter() {
            if let Some(base) = sel.verbs.iter().find(|v| **v == lemma) {
                return Some((base, sel));
            }
        }
    }
    None
}

/// "a" or "an" for a readable message, by the leading sound (approximated by
/// the first letter — good enough for the common nouns this check sees).
fn indefinite_article(word: &str) -> &'static str {
    match word.chars().next().map(|c| c.to_ascii_lowercase()) {
        Some('a' | 'e' | 'i' | 'o' | 'u') => "an",
        _ => "a",
    }
}

/// Concrete, physically-typed fields whose membership is a reliable signal for
/// object selection. Abstract / unknown fields are excluded so they draw no
/// opinion (consistent with the animacy check's treatment of `Unknown`).
fn is_concrete(field: &SemanticField) -> bool {
    use SemanticField::*;
    matches!(
        field,
        Animal | Human | Plant | Artifact | Vehicle | Building | Food | Liquid
            | Clothing | Tool | Body | Nature | Text
    )
}

/// Locate the head noun of the verb's *direct* object: the first noun after the
/// verb, skipping determiners/adjectives/numerals. Returns None the moment a
/// preposition, conjunction, or another verb intervenes — that means any noun
/// beyond it is oblique (e.g. "eats *at the table*"), not a direct object.
fn find_object(tags: &[WordType], verb_i: usize) -> Option<usize> {
    use WordType::*;
    for (offset, t) in tags[verb_i + 1..].iter().enumerate() {
        match t {
            NounSg | NounPl => return Some(verb_i + 1 + offset),
            // Pre-head modifiers that can sit before the object noun.
            Determiner | Adjective | Adverb | Number | Ordinal | Apostrophe => continue,
            // Anything else ends the noun phrase: no clean direct object.
            _ => return None,
        }
    }
    None
}

/// Candidate base forms for an inflected verb surface form, covering regular
/// -s/-es/-ing/-ed plus a few common irregular past forms.
fn verb_lemmas(word: &str) -> Vec<String> {
    let w = word.to_lowercase();
    let mut out = vec![w.clone()];

    const IRREGULAR: &[(&str, &str)] = &[
        ("slept", "sleep"), ("ate", "eat"), ("drank", "drink"),
        ("thought", "think"), ("knew", "know"), ("felt", "feel"),
        ("saw", "see"), ("heard", "hear"), ("woke", "wake"),
        ("said", "say"), ("spoke", "speak"), ("sang", "sing"),
        ("understood", "understand"), ("dreamt", "dream"), ("told", "tell"),
        ("rode", "ride"), ("bit", "bite"), ("ate", "eat"),
    ];
    for (form, base) in IRREGULAR {
        if w == *form {
            out.push((*base).to_string());
        }
    }

    // Consonant + y inflections: marries/married -> marry, carries -> carry.
    if let Some(s) = w.strip_suffix("ies") {
        out.push(format!("{}y", s));
    }
    if let Some(s) = w.strip_suffix("ied") {
        out.push(format!("{}y", s));
    }

    if let Some(s) = w.strip_suffix("ing") {
        out.push(s.to_string());
        out.push(format!("{}e", s)); // smiling -> smile
    }
    if let Some(s) = w.strip_suffix("ed") {
        out.push(s.to_string());
        out.push(format!("{}e", s)); // liked -> like
    }
    if let Some(s) = w.strip_suffix("es") {
        out.push(s.to_string());
    }
    if let Some(s) = w.strip_suffix("s") {
        out.push(s.to_string());
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lexicon::WordType::*;

    fn check(words: &[&str], tags: Vec<WordType>) -> Option<CoherenceResult> {
        let ws: Vec<String> = words.iter().map(|w| w.to_string()).collect();
        CoherenceChecker::new().check_tagged(&ws, &tags)
    }

    #[test]
    fn animate_subject_is_plausible() {
        // "the cat sleeps"
        let r = check(&["the", "cat", "sleeps"], vec![Determiner, NounSg, VerbSg]).unwrap();
        assert!(r.plausible);
        assert!(r.violations.is_empty());
    }

    #[test]
    fn inanimate_subject_with_sentience_verb_is_flagged() {
        // "the rock sleeps"
        let r = check(&["the", "rock", "sleeps"], vec![Determiner, NounSg, VerbSg]).unwrap();
        assert!(!r.plausible);
        assert!(r.violations[0].contains("rock"));
        // past-tense irregular: "the rock slept"
        let r = check(&["the", "rock", "slept"], vec![Determiner, NounSg, VerbPast]).unwrap();
        assert!(!r.plausible);
    }

    #[test]
    fn inanimate_subject_with_neutral_verb_is_fine() {
        // "the river flows" — movement is not an animacy violation
        let r = check(&["the", "river", "flows"], vec![Determiner, NounSg, VerbSg]).unwrap();
        assert!(r.plausible);
    }

    #[test]
    fn copular_be_is_not_judged() {
        // "the rock is heavy" has no action verb -> nothing to check
        assert!(check(&["the", "rock", "is", "heavy"], vec![Determiner, NounSg, VerbBe, Adjective]).is_none());
    }

    #[test]
    fn unknown_subject_is_not_guessed() {
        // pronoun "it sleeps" -> subject field unknown -> no opinion
        let r = check(&["it", "sleeps"], vec![PronounSubj, VerbSg]).unwrap();
        assert!(r.plausible);
    }

    #[test]
    fn edible_object_is_required_for_eat() {
        // "the man eats a car" — a car is not edible.
        let r = check(
            &["the", "man", "eats", "a", "car"],
            vec![Determiner, NounSg, VerbSg, Determiner, NounSg],
        )
        .unwrap();
        assert!(!r.plausible);
        assert!(r.violations.iter().any(|v| v.contains("edible")));
    }

    #[test]
    fn sensible_objects_pass_selectional_checks() {
        // food, plant, and animal objects are all edible / rideable as expected
        for (words, tags) in [
            (vec!["the", "cow", "eats", "grass"], vec![Determiner, NounSg, VerbSg, NounSg]),
            (vec!["the", "man", "eats", "an", "apple"], vec![Determiner, NounSg, VerbSg, Determiner, NounSg]),
            (vec!["she", "rides", "a", "horse"], vec![PronounSubj, VerbSg, Determiner, NounSg]),
            (vec!["the", "child", "drinks", "the", "milk"], vec![Determiner, NounSg, VerbSg, Determiner, NounSg]),
        ] {
            let r = check(&words, tags).unwrap();
            assert!(r.plausible, "{:?} should be plausible: {:?}", words, r.violations);
        }
    }

    #[test]
    fn unrideable_and_undrinkable_objects_are_flagged() {
        let r = check(
            &["she", "rides", "the", "table"],
            vec![PronounSubj, VerbSg, Determiner, NounSg],
        )
        .unwrap();
        assert!(!r.plausible && r.violations.iter().any(|v| v.contains("rideable")));

        let r = check(
            &["the", "child", "drinks", "the", "table"],
            vec![Determiner, NounSg, VerbSg, Determiner, NounSg],
        )
        .unwrap();
        assert!(!r.plausible && r.violations.iter().any(|v| v.contains("drinkable")));
    }

    #[test]
    fn marry_requires_a_person() {
        // present 3sg "marries" and past "married" must both lemmatize to marry
        let r = check(
            &["she", "marries", "a", "car"],
            vec![PronounSubj, VerbSg, Determiner, NounSg],
        )
        .unwrap();
        assert!(!r.plausible && r.violations.iter().any(|v| v.contains("a person")));
        let r = check(
            &["the", "woman", "married", "a", "doctor"],
            vec![Determiner, NounSg, VerbPast, Determiner, NounSg],
        )
        .unwrap();
        assert!(r.plausible, "marrying a doctor is fine: {:?}", r.violations);
    }

    #[test]
    fn read_and_write_require_text() {
        // "she reads a book" — book is Text now.
        let r = check(
            &["she", "reads", "a", "book"],
            vec![PronounSubj, VerbSg, Determiner, NounSg],
        )
        .unwrap();
        assert!(r.plausible, "reading a book is fine: {:?}", r.violations);
        // "she reads a car" — a car is not readable.
        let r = check(
            &["she", "reads", "a", "car"],
            vec![PronounSubj, VerbSg, Determiner, NounSg],
        )
        .unwrap();
        assert!(!r.plausible && r.violations.iter().any(|v| v.contains("readable")));
        // "the author writes a letter" — letter is Text.
        let r = check(
            &["the", "author", "writes", "a", "letter"],
            vec![Determiner, NounSg, VerbSg, Determiner, NounSg],
        )
        .unwrap();
        assert!(r.plausible, "writing a letter is fine: {:?}", r.violations);
    }

    #[test]
    fn drink_now_requires_a_liquid_not_just_food() {
        // Liquids split out of Food: solid food is no longer drinkable.
        let r = check(
            &["the", "child", "drinks", "an", "apple"],
            vec![Determiner, NounSg, VerbSg, Determiner, NounSg],
        )
        .unwrap();
        assert!(!r.plausible && r.violations.iter().any(|v| v.contains("drinkable")));
        // ...but a true liquid passes, and is still edible for "eat".
        let r = check(
            &["the", "child", "drinks", "the", "juice"],
            vec![Determiner, NounSg, VerbSg, Determiner, NounSg],
        )
        .unwrap();
        assert!(r.plausible, "juice is drinkable: {:?}", r.violations);
    }

    #[test]
    fn oblique_noun_behind_preposition_is_not_the_object() {
        // "the man eats at the restaurant" — restaurant is oblique, not eaten.
        let r = check(
            &["the", "man", "eats", "at", "the", "restaurant"],
            vec![Determiner, NounSg, VerbSg, Preposition, Determiner, NounSg],
        )
        .unwrap();
        assert!(r.plausible, "oblique object must not be flagged: {:?}", r.violations);
    }

    #[test]
    fn artifact_subjects_are_now_covered() {
        // The Artifact field was empty before the vocabulary expansion, so these
        // used to get "no opinion". Now they are correctly flagged.
        for noun in ["table", "computer", "chair", "engine"] {
            let r = check(&["the", noun, "thinks"], vec![Determiner, NounSg, VerbSg])
                .unwrap_or_else(|| panic!("{noun} produced no verdict"));
            assert!(!r.plausible, "'the {noun} thinks' should be implausible");
        }
    }
}