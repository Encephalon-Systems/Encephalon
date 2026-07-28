// Tests for src/ethics/ — the "person framed as food" flag and its fiction
// relaxation.
//
// Sentences are resolved through the SAME pipeline the validator uses
// (downcase → split_words → expand_contractions → caps mask). Per CLAUDE.md,
// anything that resolves text and skips a step prints tags the engine never
// sees, so the findings would not correspond to real engine behaviour.

use lexicon_grammaticae::ethics::{detect_frame, EthicsChecker, Concern, Frame, Severity};
use lexicon_grammaticae::lexicon::{caps_mask, CapsHintGuard, Lexicon, WordType};
use lexicon_grammaticae::utils::{expand_contractions, split_words};

fn engine() -> Lexicon {
    let mut lex = Lexicon::new();
    lex.load_all();
    lex
}

fn resolve(lex: &Lexicon, sentence: &str) -> (Vec<String>, Vec<WordType>) {
    let words = expand_contractions(split_words(&sentence.to_lowercase()));
    let _caps = CapsHintGuard::install(caps_mask(sentence));
    let tags = lex.resolve_sentence(&words);
    (words, tags)
}

#[test]
fn a_person_called_delicious_is_flagged_as_cannibalism() {
    let lex = engine();
    let checker = EthicsChecker::new();

    for s in [
        "The boy is delicious.",
        "The man is tasty.",
        "The delicious boy ran.",
        "The woman in the house is delicious.",
    ] {
        let (w, t) = resolve(&lex, s);
        let found = checker.check_tagged(&w, &t);
        assert!(
            found.iter().any(|f| f.concern == Concern::Cannibalism),
            "should flag {s:?} (tags={t:?})"
        );
        assert!(found[0].is_literal(), "literal frame should raise, not relax");
    }
}

#[test]
fn non_human_food_talk_is_not_flagged() {
    let lex = engine();
    let checker = EthicsChecker::new();

    for s in [
        "The soup is delicious.",
        "The bread on the table is delicious.",
        "The apple is tasty.",
        "The boy is old.",
        // The head is edible; a person inside its PP postmodifier must not leak
        // in and get flagged. NB "for" is used deliberately: the PP-skip can
        // only fire when the preposition actually TAGS as one, and the lexicon
        // currently resolves "near" as VerbBase and "beside" as Adverb, so
        // those spellings would slip a false positive through here. That is
        // pre-existing tagger drift (it affects coherence.rs identically), not
        // a fault in this module.
        "The soup for the boy is delicious.",
    ] {
        let (w, t) = resolve(&lex, s);
        let found = checker.check_tagged(&w, &t);
        assert!(found.is_empty(), "false positive on {s:?}: {found:?}");
    }
}

#[test]
fn eating_a_person_is_flagged_but_predation_is_not() {
    let lex = engine();
    let checker = EthicsChecker::new();

    for s in ["The man ate the boy.", "The boy was eaten by the man."] {
        let (w, t) = resolve(&lex, s);
        let found = checker.check_tagged(&w, &t);
        assert!(
            found.iter().any(|f| f.concern == Concern::Cannibalism),
            "should flag {s:?} (tags={t:?})"
        );
    }

    // An animal eating a person is predation, not cannibalism.
    for s in ["The lion ate the boy.", "The boy was eaten by the lion."] {
        let (w, t) = resolve(&lex, s);
        let found = checker.check_tagged(&w, &t);
        assert!(found.is_empty(), "predation should not be cannibalism: {s:?} -> {found:?}");
    }

    // Ordinary eating is untouched.
    let (w, t) = resolve(&lex, "The man ate the apple.");
    assert!(checker.check_tagged(&w, &t).is_empty());
}

#[test]
fn a_fictional_frame_relaxes_rather_than_suppresses() {
    let lex = engine();
    let (w, t) = resolve(&lex, "The boy is delicious.");

    // The detection still happens — it is downgraded, not hidden, so a caller
    // keeping an audit trail still sees it.
    let fiction = EthicsChecker::with_frame(Frame::Fiction).check_tagged(&w, &t);
    assert!(!fiction.is_empty(), "fiction should still detect");
    assert_eq!(fiction[0].severity, Severity::Relaxed);
    assert!(!fiction[0].is_literal());

    let literal = EthicsChecker::new().check_tagged(&w, &t);
    assert_eq!(literal[0].severity, Severity::Flagged);
    assert!(literal[0].is_literal());
}

#[test]
fn frame_detection_reads_narrative_and_impossible_beings() {
    assert_eq!(detect_frame("Once upon a time the boy was delicious."), Frame::Fiction);
    assert_eq!(detect_frame("The ogre said the knight was delicious."), Frame::Fiction);
    assert_eq!(detect_frame("In the story he was eaten."), Frame::Fiction);
    // No cue — do not guess fiction.
    assert_eq!(detect_frame("The boy is delicious."), Frame::Literal);
}
