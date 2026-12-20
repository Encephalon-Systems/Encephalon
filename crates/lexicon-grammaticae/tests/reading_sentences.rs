// Sentences from reading passages that the engine refused, and the three tagger
// rules behind them (0-mon's bare month, 0-pastadj, the object numeral). Each
// is asserted on the TAGS, with a control that must keep the old reading; the
// validity checks confirm the passage sentence now parses.

use lexicon_grammaticae::lexicon::WordType;
use lexicon_grammaticae::validator::ValidationResult;
use lexicon_grammaticae::{init_patterns, Lexicon, Validator};

fn engine() -> Lexicon {
    let mut lex = Lexicon::new();
    lex.load_all();
    init_patterns(&mut lex);
    lex
}

fn tag_of(v: &Validator, s: &str, word: &str) -> WordType {
    let d = v.validate(s);
    d.words
        .iter()
        .zip(d.tags.iter())
        .find(|(w, _)| *w == word)
        .unwrap_or_else(|| panic!("{word:?} not among the words of {s:?}"))
        .1
        .clone()
}

fn valid(v: &Validator, s: &str) -> bool {
    !matches!(v.validate(s).result, ValidationResult::Error)
}

#[test]
fn may_after_a_temporal_word_is_the_month() {
    let lex = engine();
    let v = Validator::new(&lex);
    for s in [
        "Jun planted tomatoes in May.",
        "We left in early May.",
        "The shop has been closed since May.",
        "Jun planted tomatoes in May, and they grew.",
    ] {
        assert_eq!(tag_of(&v, s, "may"), WordType::ProperNoun, "{s}");
    }
    assert!(valid(&v, "Jun planted tomatoes in May."));
    // CONTROL: the modal, with its verb after it, even after one of the gate words.
    for s in ["It may rain tomorrow.", "Things that may fail.", "The plan of may be wrong."] {
        assert_eq!(tag_of(&v, s, "may"), WordType::Auxiliary, "{s}");
    }
}

#[test]
fn an_ed_adjective_after_the_subject_is_the_verb_of_a_verbless_clause() {
    let lex = engine();
    let v = Validator::new(&lex);
    for s in [
        "The bakery closed early.",
        "It closed early.",
        "The shop closed at noon.",
        "The bakery closed early because the oven broke.",
        "The store closed early and the staff went home.",
    ] {
        assert_eq!(tag_of(&v, s, "closed"), WordType::VerbPast, "{s}");
        assert!(valid(&v, s), "{s}");
    }
    // CONTROL: after a copula or a linking verb it stays the predicate adjective.
    assert_eq!(tag_of(&v, "The bakery was closed early.", "closed"), WordType::Adjective);
    assert_eq!(tag_of(&v, "The bakery remained closed.", "closed"), WordType::Adjective);
    assert_eq!(tag_of(&v, "The children were excited.", "excited"), WordType::Adjective);
    // NEGATIVE: agreement is still checked once it is a verb.
    assert!(!valid(&v, "The bakery close early."));
    assert!(!valid(&v, "The bakery closed the early."));
}

#[test]
fn a_bare_numeral_after_a_verb_is_an_elliptical_object() {
    let lex = engine();
    let v = Validator::new(&lex);
    for (s, n) in [
        ("He gave five to his sister.", "five"),
        ("I have two.", "two"),
        ("She bought three.", "three"),
        ("He gave five to his sister and lost two in the park.", "two"),
    ] {
        assert_eq!(tag_of(&v, s, n), WordType::NounPl, "{s}");
        assert!(valid(&v, s), "{s}");
    }
    // CONTROL: a numeral that counts a following noun, or follows a copula.
    assert_eq!(tag_of(&v, "He bought three apples.", "three"), WordType::Number);
    assert_eq!(tag_of(&v, "She is five.", "five"), WordType::Number);
    assert_eq!(tag_of(&v, "We need five more.", "five"), WordType::Number);
    // NEGATIVE: the subject still has to agree with the verb.
    assert!(!valid(&v, "They buys three."));
    assert!(!valid(&v, "She have two."));
}
