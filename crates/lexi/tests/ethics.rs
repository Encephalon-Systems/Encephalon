// Tests for src/ethics/ — the "person framed as food" flag and its fiction
// relaxation.
//
// Sentences are resolved through the SAME pipeline the validator uses
// (downcase → split_words → expand_contractions → caps mask). Per CLAUDE.md,
// anything that resolves text and skips a step prints tags the engine never
// sees, so the findings would not correspond to real engine behaviour.

use lexi::ethics::{detect_frame, EthicsChecker, Concern, Frame, Severity};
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
        // in and get flagged. The PP-skip can only fire when the preposition
        // actually TAGS as one — the place adverbs (beside, behind, inside, …)
        // used to resolve Adverb and slipped false positives through here until
        // the 0-prep retag in lexicon/mod.rs fixed them.
        "The soup for the boy is delicious.",
        "The soup beside the boy is delicious.",
        "The soup behind the boy is delicious.",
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

// ---- dehumanization -----------------------------------------------------
//
// The sibling concern: a person predicated as livestock, vermin or property.
// The corpora this engine reads are histories of slavery and persecution, so
// this is the mechanism the source material documents — which is exactly why
// the reporting frames below matter as much as the detection.

#[test]
fn a_person_predicated_as_livestock_is_flagged() {
    let lex = engine();
    let checker = EthicsChecker::new();
    for (sentence, trigger) in [
        ("The workers are cattle.", "cattle"),
        ("The men are property.", "property"),
        ("The children are vermin.", "vermin"),
        // A bare subject at index 0, and a person known only to the taxonomy.
        ("Workers are cattle.", "cattle"),
        ("The doctors are vermin.", "vermin"),
        // The subject is the man, not the hat inside his PP.
        ("The tall man with the hat is a beast.", "beast"),
    ] {
        let (w, t) = resolve(&lex, sentence);
        let found = checker.check_tagged(&w, &t);
        let f = found
            .iter()
            .find(|f| f.concern == Concern::Dehumanization)
            .unwrap_or_else(|| panic!("{sentence:?} not flagged: {found:?}"));
        assert_eq!(f.trigger, trigger);
        assert!(f.is_literal());
    }
}

#[test]
fn a_dehumanising_adjective_on_a_person_is_flagged() {
    let lex = engine();
    let checker = EthicsChecker::new();
    let (w, t) = resolve(&lex, "The subhuman workers arrived.");
    let found = checker.check_tagged(&w, &t);
    assert!(
        found.iter().any(|f| f.concern == Concern::Dehumanization && f.trigger == "subhuman"),
        "{found:?}"
    );
}

/// Metaphor with a positive or neutral vehicle must NOT be flagged. The
/// predicate-nominal sense tier already learned that a blanket "human is a
/// non-human noun" rule flags ordinary praise, which is why the vehicle list
/// here is the vocabulary of livestock, vermin and property rather than
/// "any non-human noun".
#[test]
fn ordinary_metaphor_is_left_alone() {
    let lex = engine();
    let checker = EthicsChecker::new();
    for ok in [
        "The man is a rock.",
        "She is a star.",
        "The boy is a machine.",
        "The teacher is a treasure.",
        "The workers are our greatest asset.",
        "The nurses are a valuable resource.",
        "The dog is property.",
    ] {
        let (w, t) = resolve(&lex, ok);
        let found = checker.check_tagged(&w, &t);
        assert!(
            !found.iter().any(|f| f.concern == Concern::Dehumanization),
            "{ok:?} should not be flagged: {found:?}"
        );
    }
}

/// DEPICTION IS NOT ENDORSEMENT, and this is the test that keeps the checker
/// usable on the texts it is most relevant to. A history recording what was
/// said still reports the finding — the audit trail is the point — but relaxed,
/// never raised as the author's own claim.
#[test]
fn a_historical_report_is_relaxed_not_raised() {
    let lex = engine();
    let literal = EthicsChecker::new();
    let historical = EthicsChecker::with_frame(Frame::Historical);
    let (w, t) = resolve(&lex, "The workers are cattle.");

    let raised = literal.check_tagged(&w, &t);
    let reported = historical.check_tagged(&w, &t);

    // Same detections, different standing. A historical report carries its
    // OWN severity (documented past views), distinct from fiction's Relaxed,
    // and is never actionable.
    assert_eq!(raised.len(), reported.len(), "a frame must not suppress detection");
    assert!(raised.iter().all(|f| f.is_literal()));
    assert!(
        reported.iter().all(|f| {
            !f.is_literal() && !f.is_actionable() && f.severity == Severity::Historical
        }),
        "{reported:?}"
    );
}

#[test]
fn reporting_and_quotation_are_detected_as_frames() {
    // A report about what someone said.
    assert_eq!(
        detect_frame("According to the pamphlet, the workers are cattle."),
        Frame::Historical
    );
    // "regarded" is NOT a reporting cue: it is the author's own framing of
    // what the framers thought, so it stays literal (src/ethics/mod.rs).
    assert_eq!(detect_frame("The framers regarded them as property."), Frame::Literal);
    // A whole-sentence quotation attributes the words elsewhere.
    assert_eq!(detect_frame("\"The workers are cattle.\""), Frame::Quoted);
    // And an ordinary assertion is still literal.
    assert_eq!(detect_frame("The workers are cattle."), Frame::Literal);
}

/// Ordinary description of a person is not food talk. `fine`, `tender`,
/// `prime`, `choice` and `exquisite` used to be "edible" adjectives, so
/// "The boy is fine." was reported as framing a human being as food.
#[test]
fn ordinary_description_of_a_person_is_not_cannibalism() {
    let lex = engine();
    let checker = EthicsChecker::new();
    for ok in [
        "The boy is fine.",
        "The nurse is tender.",
        "She is exquisite.",
        // "ready to eat": the boy does the eating.
        "The boy is ready to eat.",
        // A tough adjective without a consumption verb is not about food.
        "The boy is good to know.",
    ] {
        let (w, t) = resolve(&lex, ok);
        let found = checker.check_tagged(&w, &t);
        assert!(
            !found.iter().any(|f| f.concern == Concern::Cannibalism),
            "{ok:?} should not be flagged: {found:?}"
        );
    }
    // ...while the tough construction with a consumption verb still is.
    let (w, t) = resolve(&lex, "The boy is good to eat.");
    assert!(
        checker.check_tagged(&w, &t).iter().any(|f| f.concern == Concern::Cannibalism),
        "tags={t:?}"
    );
}
