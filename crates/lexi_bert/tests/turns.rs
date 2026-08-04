//! A turn is what the user typed; a SENTENCE is what the engine judges.
//!
//! `lexi_bert::split_turn` is the seam between them, and it runs on every turn
//! the REPL sees — so the test that matters most is not "does it split", it is
//! "does it leave ordinary input completely alone".

use lexi_bert::split_turn;

#[test]
fn a_multi_sentence_turn_becomes_several_sentences() {
    // The reject recorded in CLAUDE.md, and its kin. Each of these validated
    // as nothing when judged as one string.
    assert_eq!(
        split_turn("I am interested. Where does my name originate?"),
        vec!["I am interested.", "Where does my name originate?"]
    );
    assert_eq!(
        split_turn("My name is Joey. What is my name?"),
        vec!["My name is Joey.", "What is my name?"]
    );
    assert_eq!(
        split_turn("I like bread. I like cheese. I like wine."),
        vec!["I like bread.", "I like cheese.", "I like wine."]
    );
    // Terminators other than the full stop count too.
    assert_eq!(split_turn("Stop! Look at that."), vec!["Stop!", "Look at that."]);
    assert_eq!(
        split_turn("Really? I did not know that."),
        vec!["Really?", "I did not know that."]
    );
}

/// The half that decides whether this change is worth making. Splitting runs on
/// EVERY turn, so a splitter that fragments ordinary input would be worse than
/// the bug it fixes — it would turn sentences the engine ACCEPTS into fragments
/// it rejects, which is the opposite of the point.
#[test]
fn an_ordinary_turn_is_left_exactly_alone() {
    for s in [
        "What is my name?",
        "He died in 2001.",
        "The answer is 3.14 exactly.",
        "Hello",
        "2 + 2",
        // Abbreviations: a full stop that is not a terminator. Without the
        // guard in `utils::split_sentences`, the first of these split into a
        // name and "died in 1968." — not a sentence — so splitting would have
        // MANUFACTURED a reject where the whole input validated.
        "Martin Luther King Jr. died in 1968.",
        "Dr. King spoke there.",
        "She works for the U.S. government.",
        "Franklin D. Roosevelt was president.",
    ] {
        assert_eq!(split_turn(s), vec![s], "{s:?} was split");
    }
}

/// Never empty, whatever it is handed — the REPL indexes the result.
#[test]
fn the_result_is_always_usable() {
    assert_eq!(split_turn("hello").len(), 1);
    assert_eq!(split_turn("...").len(), 1);
    assert_eq!(split_turn("   ").len(), 1);
    assert!(!split_turn("").is_empty());
}

/// Every sentence of a split turn is judged on its own, which is the whole
/// reason for splitting: a turn that could only ever be rejected as one string
/// becomes several honest verdicts.
#[test]
fn each_sentence_is_judged_separately() {
    let lexicon = lexi_bert::engine();
    let validator = lexicon_grammaticae::Validator::new(&lexicon);

    let input = "I am interested. Where does my name originate?";
    assert!(!validator.is_valid(input), "the whole turn should not be one sentence");
    for s in split_turn(input) {
        assert!(validator.is_valid(&s), "{s:?} should validate on its own");
    }
}
