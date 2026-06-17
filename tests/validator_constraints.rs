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

    // A present participle is transitive too ("chasing they" -> them).
    assert!(!v.is_valid("the boy is chasing they"));
    assert!(v.is_valid("the boy is chasing them"));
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

#[test]
fn subject_be_form_must_agree() {
    let lex = build();
    let v = validator(&lex);

    // Plural subject + singular be-form is rejected (including in a coordinated
    // clause, which is how the generator slipped "they was" through).
    assert!(!v.is_valid("the dogs was running"));
    assert!(!v.is_valid("we is ready"));
    assert!(!v.is_valid("the blueprint is essaying or they was frying"));
    // "I" / 3rd-sg pronoun mismatches.
    assert!(!v.is_valid("i are late"));
    assert!(!v.is_valid("she are happy"));

    // Correct agreement stays valid.
    assert!(v.is_valid("the dogs were running"));
    assert!(v.is_valid("we are ready"));
    assert!(v.is_valid("i am late"));
    assert!(v.is_valid("she is happy"));
}

#[test]
fn be_agreement_spares_subjunctive_and_gerund_subjects() {
    let lex = build();
    let v = validator(&lex);

    // Subjunctive "were" with a singular subject is not a disagreement.
    assert!(v.is_valid("if i were you i would go"));
    // A gerund-phrase subject is notionally singular, so a plural object noun
    // inside it must not force "are": "reading books is useful".
    assert!(v.is_valid("reading books is useful"));
    // 2nd-person "you" always takes were/are.
    assert!(v.is_valid("you were late"));
}
