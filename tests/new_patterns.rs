// Integration test exercising the 20 new grammar pattern modules.
// Run with:  cargo test --test new_patterns -- --nocapture

use lexicon_grammaticae::{init_patterns, Lexicon, Validator, ValidationResult, WordType};

fn build() -> Lexicon {
    let mut lexicon = Lexicon::new();
    lexicon.load_all();
    init_patterns(&mut lexicon);
    lexicon
}

/// (module, sentence) — one representative sentence per new module (3 each).
const CASES: &[(&str, &str)] = &[
    ("ditransitive", "She gave him a book."),
    ("ditransitive", "I told her the truth."),
    ("ditransitive", "We sent them a letter."),
    ("verb_complementation", "I want you to leave."),
    ("verb_complementation", "She made him cry."),
    ("verb_complementation", "We let them go."),
    ("light_verb", "I take a shower."),
    ("light_verb", "She made a decision."),
    ("light_verb", "We had a meeting."),
    ("wish_preference", "I wish I knew."),
    ("wish_preference", "I would rather stay."),
    ("wish_preference", "She prefers tea."),
    ("frequency_temporal", "She always arrives early."),
    ("frequency_temporal", "I usually walk to work."),
    ("frequency_temporal", "We meet here every day."),
    ("prepositional_verbs", "I depend on you."),
    ("prepositional_verbs", "She believes in herself."),
    ("prepositional_verbs", "We agreed on a plan."),
    ("it_extraposition", "It is important to study."),
    ("it_extraposition", "It seems that he left."),
    ("it_extraposition", "It takes time to learn."),
    ("degree_result", "It was so cold."),
    ("degree_result", "She is such a kind person."),
    ("degree_result", "It is too hot to sleep."),
    ("stative_mental", "I know the answer."),
    ("stative_mental", "She loves music."),
    ("stative_mental", "We understand the problem."),
    ("adjective_complementation", "I am glad to help."),
    ("adjective_complementation", "She is afraid of dogs."),
    ("adjective_complementation", "We are interested in art."),
    ("spatial_motion", "The book is on the table."),
    ("spatial_motion", "She went to the store."),
    ("spatial_motion", "We came from London."),
    ("subordinate_expanded", "She studied so that she could pass."),
    ("subordinate_expanded", "He left because he was tired."),
    ("subordinate_expanded", "Although it rained, we went out."),
    ("comparison_equative", "She is as tall as her brother."),
    ("comparison_equative", "It costs the same as before."),
    ("comparison_equative", "He runs as fast as me."),
    ("reflexive_emphatic", "She hurt herself."),
    ("reflexive_emphatic", "They helped each other."),
    ("reflexive_emphatic", "I do like it."),
    ("partitive", "Some of the students passed."),
    ("partitive", "Most of them agree."),
    ("partitive", "A lot of people came."),
    ("existential_modal", "There might be a problem."),
    ("existential_modal", "There has been a delay."),
    ("existential_modal", "There seems to be an issue."),
    ("measure_predicates", "She is ten years old."),
    ("measure_predicates", "It costs five dollars."),
    ("measure_predicates", "The room is three meters wide."),
    ("compound_predicates", "She sang and danced."),
    ("compound_predicates", "He opened the door and left."),
    ("compound_predicates", "We laughed and cried."),
    ("aspectual_phase", "She started to cry."),
    ("aspectual_phase", "He stopped working."),
    ("aspectual_phase", "They kept talking."),
    ("future_habitual", "I am going to leave."),
    ("future_habitual", "She used to smoke."),
    ("future_habitual", "We would walk to school."),
];

#[test]
fn report_new_pattern_coverage() {
    let lexicon = build();
    let v = Validator::new(&lexicon);

    let mut valid = 0;
    let mut warn = 0;
    let mut err = 0;
    let mut failures: Vec<(&str, &str, String)> = Vec::new();

    for (module, sentence) in CASES {
        match v.validate_simple(sentence) {
            ValidationResult::Valid => valid += 1,
            ValidationResult::Warning => {
                warn += 1;
                let tags = v.get_tags(sentence);
                failures.push((module, sentence, format!("WARNING  tags={:?}", tags)));
            }
            ValidationResult::Error => {
                err += 1;
                let tags = v.get_tags(sentence);
                failures.push((module, sentence, format!("ERROR    tags={:?}", tags)));
            }
        }
    }

    println!("\n=== New-pattern coverage: {} cases ===", CASES.len());
    println!("  VALID:   {}", valid);
    println!("  WARNING: {}", warn);
    println!("  ERROR:   {}", err);
    if !failures.is_empty() {
        println!("\n--- Non-valid cases ---");
        for (m, s, info) in &failures {
            println!("  [{}] {:?}\n      {}", m, s, info);
        }
    }
    println!();
}

/// Known-good / known-bad sentences that must keep their verdict after lexicon
/// resolver changes. Guards against regressions in core tagging.
const REGRESSION: &[(&str, bool)] = &[
    ("The cat sleeps.", true),
    ("The cats sleep.", true),
    ("She runs quickly.", true),
    ("She run quickly.", false),
    ("He is happy.", true),
    ("He are happy.", false),
    ("They are running.", true),
    ("They is running.", false),
    ("I am a doctor.", true),
    ("Me am a doctor.", false),
    ("I have two cats.", true),
    ("I have one cat.", true),
    ("I have one cats.", false),
    ("I have two cat.", false),
    ("She ate three apples.", true),
    ("He is first in line.", true),
    ("We meet here every day.", true),
    ("He opened the door and left.", true),
    ("The dog runs fast.", true),
    ("She gave him a book.", true),
    ("I want you to leave.", true),
    ("The book is on the table.", true),
    ("She sang and danced.", true),
    ("I know the answer.", true),
    // Targeted guards for the resolver rules touched by the lexicon fixes:
    ("This is her book.", true),       // "her" stays possessive Determiner before a noun
    ("They saw her yesterday.", true), // "her" object pronoun after a verb
    ("She depends on you.", true),     // "you" object after preposition
    ("He is so tall.", true),          // "so" degree adverb before adjective
    ("She walks in the morning.", true), // preposition + determiner + noun
    ("The police report was filed.", true), // compound-noun head demotion still works
];

#[test]
fn regression_known_verdicts() {
    let lexicon = build();
    let v = Validator::new(&lexicon);
    let mut failures = Vec::new();
    for (sentence, expected_valid) in REGRESSION {
        let is_valid = matches!(v.validate_simple(sentence), ValidationResult::Valid);
        if is_valid != *expected_valid {
            failures.push((sentence, *expected_valid, v.get_tags(sentence)));
        }
    }
    if !failures.is_empty() {
        println!("\n=== REGRESSIONS ===");
        for (s, exp, tags) in &failures {
            println!("  {:?} expected valid={} tags={:?}", s, exp, tags);
        }
    }
    assert!(failures.is_empty(), "{} regression(s)", failures.len());
}

#[test]
fn probe_problem_words() {
    use lexicon_grammaticae::lexicon::multi_def_speech::get_possible_types;
    let lexicon = build();
    let words = ["her","stay","so","glad","dogs","interested","might",
                 "meters","dollars","tall","herself","seems","most","London"];
    println!("\n=== Problem-word classification ===");
    for w in words {
        let dynamic = lexicon.get_type_dynamic(w);
        let possible = get_possible_types(w);
        println!("  {:12} dynamic={:?}  possible={:?}", w, dynamic, possible);
    }
    println!();
}

/// Resolve a sentence and print the part-of-speech tag for each word — handy for
/// diagnosing whether a validation failure is a pattern gap or a lexicon mis-tag.
#[test]
fn probe_resolve() {
    let lexicon = build();
    for (_module, sent) in CASES {
        let words: Vec<String> = sent.trim_end_matches(['.', '?', '!']).split_whitespace()
            .map(|w| w.to_lowercase()).collect();
        let tags = lexicon.resolve_sentence(&words);
        println!("  {:?}", sent);
        for (w, t) in words.iter().zip(&tags) {
            println!("      {:12} -> {:?}", w, t);
        }
    }
}
