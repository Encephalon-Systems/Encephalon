use lexicon_grammaticae::{
    Lexicon, Validator, WordType, init_patterns, utils::levenshtein_distance,
};

#[test]
fn diagnostics_follow_contextual_tags() {
    let mut lex = Lexicon::new();
    lex.load_all();
    init_patterns(&mut lex);
    let validator = Validator::new(&lex);
    for sentence in [
        "He doesn't care.",
        "Emmett Till was here.",
        "They can can fish.",
        "A zzzqxvv ran.",
        "",
    ] {
        let details = validator.validate(sentence);
        let unknown: Vec<_> = details
            .words
            .iter()
            .zip(&details.tags)
            .filter(|(_, tag)| **tag == WordType::Unknown)
            .map(|(word, _)| word.clone())
            .collect();
        let diag = validator.diagnose(sentence);
        assert_eq!(diag.unknown, unknown, "{sentence}");
        if let Some(fail) = diag.best_fail {
            assert_eq!(fail.word, details.words[fail.position], "{sentence}");
            assert_eq!(fail.actual, details.tags[fail.position], "{sentence}");
        }
    }
}

#[test]
fn nearest_five_are_stable_and_exclude_exact_matches() {
    let mut lex = Lexicon::new();
    for word in [
        "act", "bat", "cat", "cut", "cart", "cot", "cats", "dog", "at",
    ] {
        lex.add_word(word, WordType::NounSg);
    }
    assert_eq!(
        lex.suggest_corrections("CAT"),
        ["at", "bat", "cart", "cats", "cot"]
    );
    assert!(lex.suggest_corrections("unrelated").is_empty());
}

#[test]
fn edit_distance_counts_characters() {
    for (a, b, distance) in [
        ("", "", 0),
        ("", "é", 1),
        ("café", "cafe", 1),
        ("kitten", "sitting", 3),
    ] {
        assert_eq!(levenshtein_distance(a, b), distance);
        assert_eq!(levenshtein_distance(b, a), distance);
    }
}

#[test]
fn can_changes_role_inside_a_single_question() {
    use WordType::*;
    let mut lex = Lexicon::new();
    lex.load_all();
    init_patterns(&mut lex);
    let v = Validator::new(&lex);
    for (sentence, expected) in [
        (
            "Can you can a can of peaches?",
            vec![Auxiliary, VerbBase, NounSg],
        ),
        ("Can you open the can?", vec![Auxiliary, NounSg]),
        ("Can birds fly?", vec![Auxiliary]),
        ("They can peaches.", vec![VerbPl]),
        ("We can the tomatoes.", vec![VerbPl]),
        ("They can fish.", vec![Auxiliary]),
        ("I can open a can.", vec![Auxiliary, NounSg]),
        ("Can you eat peaches?", vec![Auxiliary]),
    ] {
        let details = v.validate(sentence);
        let roles: Vec<_> = details
            .words
            .iter()
            .zip(details.tags)
            .filter(|(w, _)| *w == "can")
            .map(|(_, t)| t)
            .collect();
        assert_eq!(roles, expected, "{sentence}");
        assert!(v.is_valid(sentence), "{sentence}");
    }
    for sentence in [
        "Can she eats peaches?",
        "They can runs.",
        "Can you can swim?",
        "She can peaches.",
    ] {
        assert!(!v.is_valid(sentence), "{sentence}");
    }
    assert_eq!(
        lex.define("can")
            .iter()
            .filter(|(t, _)| *t == Auxiliary)
            .count(),
        3
    );
}
