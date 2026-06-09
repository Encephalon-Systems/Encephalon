// Generated corpus test: instantiate every pattern in the catalogue into a
// concrete sentence and assert the validator returns the verdict that pattern's
// purpose implies. One generated case per pattern (~5000), so the catalogue is
// proven satisfiable end-to-end (generate -> validate round-trip).
//
// The instantiator fills each required slot with an exemplar word, choosing the
// first subject + finite verb so they agree (the matcher only enforces agreement
// on that first pair), and picking prepositions/numbers context-sensitively so
// the resolver re-tags the assembled sentence back to the intended slot types.

use lexicon_grammaticae::{init_patterns, Lexicon, Validator, ValidationResult, WordType};
use lexicon_grammaticae::lexicon::{Slot, PatternPurpose};

fn build() -> Lexicon {
    let mut lexicon = Lexicon::new();
    lexicon.load_all();
    init_patterns(&mut lexicon);
    lexicon
}

/// Required slot types of a pattern (optional slots are dropped — by definition a
/// pattern still matches without them).
fn req_types(slots: &[Slot]) -> Vec<WordType> {
    slots.iter().filter(|s| !s.optional).map(|s| s.word_type.clone()).collect()
}

fn is_verb(t: &WordType) -> bool {
    matches!(t, WordType::VerbSg | WordType::VerbPl | WordType::VerbBase
        | WordType::VerbBe | WordType::VerbIng | WordType::VerbPast)
}
fn is_finite(t: &WordType) -> bool {
    matches!(t, WordType::VerbSg | WordType::VerbPl | WordType::VerbBe)
}
fn is_subject(t: &WordType) -> bool {
    matches!(t, WordType::NounSg | WordType::NounPl | WordType::PronounSubj | WordType::PronounSg3)
}

/// Index of the clause subject, skipping a fronted prepositional phrase's object
/// noun ("In the house they live" — the subject is "they", not "house"). Mirrors
/// the matcher's subject detection so generated agreement stays consistent.
fn subject_position(types: &[WordType]) -> Option<usize> {
    let mut pp_pending = false;
    for (i, t) in types.iter().enumerate() {
        if *t == WordType::Preposition {
            pp_pending = true;
        } else if pp_pending && matches!(t, WordType::NounSg | WordType::NounPl) {
            pp_pending = false; // prepositional object, not the subject
        } else if is_subject(t) {
            return Some(i);
        }
    }
    None
}

/// Build a sentence (sequence of words) from required slot types.
fn instantiate(types: &[WordType]) -> Vec<String> {
    // Non-finite clause-initial subject ("Running ...", "To run ...") is singular.
    let nonfinite = matches!(types.first(), Some(WordType::VerbIng))
        || (matches!(types.first(), Some(WordType::Preposition))
            && matches!(types.get(1), Some(WordType::VerbPl) | Some(WordType::VerbBase)));

    let subj_i = subject_position(types);
    let first_finite = types.iter().position(is_finite);

    // Decide the number of the (first) subject so it agrees with the first finite verb.
    let plural = if nonfinite {
        false
    } else if let Some(si) = subj_i {
        match types[si] {
            WordType::NounPl => true,
            WordType::NounSg | WordType::PronounSg3 => false,
            WordType::PronounSubj => matches!(first_finite.map(|fi| &types[fi]),
                Some(WordType::VerbPl)),
            _ => false,
        }
    } else {
        false
    };

    let mut out: Vec<String> = Vec::with_capacity(types.len());
    for (i, t) in types.iter().enumerate() {
        let prev = if i > 0 { Some(&types[i - 1]) } else { None };
        let next = types.get(i + 1);
        let word = match t {
            WordType::Determiner => "the",
            WordType::NounSg => "boy",
            WordType::NounPl => "men",
            WordType::PronounSubj => if Some(i) == subj_i {
                if plural { "they" } else { "he" }
            } else { "they" },
            WordType::PronounObj => "them",
            WordType::PronounSg3 => "he",
            WordType::Auxiliary => "will",
            WordType::VerbSg => "eats",
            WordType::VerbPl => "eat",
            WordType::VerbBase => "eat",
            WordType::VerbPast => "walked",
            WordType::VerbIng => "eating",
            WordType::VerbBe => {
                if matches!(prev, Some(WordType::Auxiliary)) { "be" }
                else if plural { "are" } else { "is" }
            }
            WordType::Adjective => "big",
            WordType::Adverb => "quickly",
            WordType::Conjunction => "and",
            WordType::Interjection => "no",
            WordType::QuestionWord => "what",
            WordType::Ordinal => "third",
            WordType::Apostrophe => "'s", // kept intact by split_words, tags Apostrophe
            WordType::Number => match next {
                Some(WordType::NounSg) => "one",
                _ => "three",
            },
            WordType::Preposition => match next {
                // "to run" (infinitive); "in running" (prep + gerund); else a plain PP.
                Some(WordType::VerbBase) | Some(WordType::VerbPl) => "to",
                Some(WordType::VerbIng) => "in",
                _ => "in",
            },
            WordType::Unknown => "thing",
        };
        out.push(word.to_string());
    }
    out
}

fn expected_valid(_purpose: &PatternPurpose) -> bool {
    // Every (positive) purpose in the live catalogue is an acceptable utterance.
    true
}

/// error_/warning_ patterns are negative detectors, not generatable positives:
/// the string they describe is deliberately ill-formed, and whether a generic
/// exemplar fill trips the specific error is undefined. Exclude them from the
/// positive generate->validate round-trip.
fn is_negative_detector(name: &str, purpose: &PatternPurpose) -> bool {
    name.starts_with("error_") || name.starts_with("warning_")
        || matches!(purpose, PatternPurpose::Error)
}

/// Render the final sentence string, adding the punctuation its purpose needs.
fn render(words: &[String], purpose: &PatternPurpose) -> String {
    let body = words.join(" ");
    match purpose {
        PatternPurpose::Question | PatternPurpose::EchoQuestion => format!("{}?", body),
        _ => format!("{}.", body),
    }
}

#[test]
fn every_pattern_has_a_validating_instance() {
    let lexicon = build();
    let v = Validator::new(&lexicon);

    use std::collections::BTreeMap;
    let mut pass: BTreeMap<String, usize> = BTreeMap::new();
    let mut fail: BTreeMap<String, usize> = BTreeMap::new();
    let mut total = 0usize;
    let mut examples: Vec<(String, String, String, String)> = Vec::new(); // purpose,name,sentence,verdict

    for p in lexicon.patterns.iter() {
        if p.category.is_some() { continue; } // composition sub-pattern, not standalone
        if is_negative_detector(&p.name, &p.purpose) { continue; } // negative example, not a positive
        let types = req_types(&p.slots);
        if types.is_empty() { continue; }
        total += 1;

        let words = instantiate(&types);
        let sentence = render(&words, &p.purpose);
        let verdict = v.validate_simple(&sentence);
        let ok = matches!(verdict, ValidationResult::Valid);
        let key = format!("{:?}", p.purpose);

        if ok == expected_valid(&p.purpose) {
            *pass.entry(key).or_insert(0) += 1;
        } else {
            *fail.entry(key).or_insert(0) += 1;
            if examples.len() < 5000 {
                let tags = v.get_tags(&sentence);
                examples.push((format!("{:?}", p.purpose), p.name.clone(),
                    sentence, format!("want={:?} got_tags={:?}", types, tags)));
            }
        }
    }

    let total_pass: usize = pass.values().sum();
    let total_fail: usize = fail.values().sum();
    println!("\n=== Generated corpus: {} patterns instantiated ===", total);
    println!("  PASS: {}   FAIL: {}", total_pass, total_fail);
    println!("  by-purpose PASS: {:?}", pass);
    println!("  by-purpose FAIL: {:?}", fail);
    if !examples.is_empty() {
        println!("\n--- sample failures ---");
        for (pp, name, sent, verdict) in &examples {
            println!("  [{}] {} -> {}\n      {:?}", pp, name, verdict, sent);
        }
    }
    println!();

    assert_eq!(total_fail, 0, "{} patterns produced the wrong verdict", total_fail);
}
