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
    /// verb, then applies a *conservative* selectional restriction: it flags a
    /// claim only when an unambiguously inanimate subject is paired with a verb
    /// that requires a sentient/animate agent (e.g. "the rock sleeps"). When no
    /// subject+action-verb pair is present (questions, fragments, copular
    /// "X is Y"), it returns None — there is nothing to judge.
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
        Artifact | Vehicle | Building | Food | Clothing | Tool | Plant | Body
        | Nature | Weather | Shape | Color | Sound | Thought | Time => Animacy::Inanimate,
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
    ];
    for (form, base) in IRREGULAR {
        if w == *form {
            out.push((*base).to_string());
        }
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