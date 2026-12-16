use lexicon_grammaticae::{Lexicon, ValidationResult, Validator, WordType, init_patterns};

#[test]
fn infinitive_complements_and_prepositions() {
    let mut lex = Lexicon::new();
    lex.load_all();
    init_patterns(&mut lex);
    let validator = Validator::new(&lex);
    for sentence in [
        "Can Oscar climb?",
        "Can Rose jump?",
        "Can Dawn swim?",
        "Will and Helen are friends.",
        "Helen and Will are friends.",
        "Can Finn read?",
        "Can a bird fly?",
    ] {
        let result = validator.validate(sentence);
        assert!(
            matches!(result.result, ValidationResult::Valid),
            "{sentence} {:?}",
            result.tags
        );
    }
    for (sentence, first) in [
        ("Will is happy.", WordType::ProperNoun),
        ("Will can dance.", WordType::ProperNoun),
        ("Rose had apples.", WordType::ProperNoun),
        ("Will she leave?", WordType::Auxiliary),
        ("Will the children sing?", WordType::Auxiliary),
    ] {
        assert_eq!(validator.validate(sentence).tags[0], first, "{sentence}");
    }
    assert_eq!(
        validator.validate("Can Finn read?").tags[2],
        WordType::VerbBase
    );
    assert!(matches!(
        validator.validate("Grace can was tired.").result,
        ValidationResult::Error
    ));
    for (sentence, correction) in [
        ("She hopes to were ready.", "to be ready"),
        ("They decided to went home.", "to go home"),
        ("We plan to not ate lunch.", "to not eat lunch"),
        ("Does he want to has a dog?", "to have a dog"),
        (
            "I tried to quickly wrote a letter.",
            "to quickly write a letter",
        ),
        ("They need to did it.", "to do it"),
    ] {
        let result = validator.validate(sentence);
        assert!(
            matches!(result.result, ValidationResult::Error),
            "{sentence}"
        );
        assert!(
            result.grammar_issues.iter().any(|s| s.contains(correction)),
            "{sentence} {:?}",
            result.grammar_issues
        );
    }
    for sentence in [
        "She hopes to be ready.",
        "We need to saw wood.",
        "Bob wants to read.",
        "They want to cut paper.",
        "We decided to go home.",
        "They want to have eaten by noon.",
        "I plan to quickly write a letter.",
        "The woman I spoke to was kind.",
        "The people we talked to were happy.",
        "She looks forward to being home.",
        "Do you want to?",
    ] {
        let result = validator.validate(sentence);
        assert!(
            !result
                .grammar_issues
                .iter()
                .any(|s| s.contains("infinitive 'to'")),
            "{sentence}"
        );
    }
}
