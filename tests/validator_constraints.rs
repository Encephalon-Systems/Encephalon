// Regression tests for the validator's reject-only constraint checks added to
// improve generated-speech quality: modal + base-form agreement and
// subject-pronoun-as-object case. Each check must reject the clear error while
// leaving valid constructions (including subject-auxiliary inversion) alone.

use lexicon_grammaticae::{init_patterns, Lexicon, Validator};

fn validator(lex: &Lexicon) -> Validator<'_> {
    Validator::new(lex)
}

fn build() -> Lexicon {
    let mut lexicon = Lexicon::new();
    lexicon.load_all();
    init_patterns(&mut lexicon);
    lexicon
}

#[test]
fn modal_requires_base_form() {
    let lex = build();
    let v = validator(&lex);

    // A modal followed by a finite verb is rejected ("could were", "can are").
    assert!(!v.is_valid("tall systems could were fearless"));
    assert!(!v.is_valid("the dogs can are running"));

    // The base form after a modal is fine — including "be" itself.
    assert!(v.is_valid("the dog could be happy"));
    assert!(v.is_valid("the dogs can run"));

    // Homograph safety: a base form that coincides with a past form must NOT be
    // flagged ("could read" is correct, not "could reads").
    assert!(v.is_valid("she could read"));
}

#[test]
fn subject_pronoun_as_object_is_rejected() {
    let lex = build();
    let v = validator(&lex);

    // SVO with a subject-form pronoun in object position is rejected, including
    // inside a coordinated clause.
    assert!(!v.is_valid("the dog barked but the cat chased they"));

    // The object form is accepted.
    assert!(v.is_valid("the dog barked but the cat chased them"));
    assert!(v.is_valid("the cat chased them"));
}

#[test]
fn subject_auxiliary_inversion_is_not_a_case_error() {
    let lex = build();
    let v = validator(&lex);

    // "So do I" / "Neither do they" invert the auxiliary before the subject —
    // the trailing pronoun is correctly the subject, not an object.
    assert!(v.is_valid("So do I."));
    assert!(v.is_valid("Neither do they."));
}
