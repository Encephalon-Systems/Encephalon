// Tests that Lexi's conversational layer actually SPEAKS the sense verdict.
//
// The semantic checker had every one of these opinions already — it was simply
// never consulted when composing a reply, so "The rock sleeps." and "The cat
// sleeps." both came back "Noted — a valid statement." These protect the wiring,
// not the checker: each case pairs an implausible sentence with a control that
// must still get the ordinary reply, so a regression that always objects (or
// never does) fails here rather than looking fine.

use lexicon_grammaticae::answer::{reply_with_mind, Context, Mind};
use lexicon_grammaticae::{init_patterns, Lexicon, Validator};

fn engine() -> Lexicon {
    let mut lex = Lexicon::new();
    lex.load_all();
    init_patterns(&mut lex);
    lex
}

fn say(lex: &Lexicon, v: &Validator, input: &str) -> String {
    let (mut ctx, mut mind) = (Context::new(), Mind::new());
    reply_with_mind(&mut ctx, &mut mind, lex, v, input)
}

#[test]
fn an_incoherent_statement_is_objected_to_not_merely_acknowledged() {
    let lex = engine();
    let v = Validator::new(&lex);

    let r = say(&lex, &v, "The rock sleeps.");
    assert!(
        r.contains("doesn't add up"),
        "Lexi should object to an implausible claim, said: {r}"
    );
    // The objection must name the reason, not just disapprove.
    assert!(r.contains("rock") && r.contains("sleep"), "{r}");
    // ...and must not imply the English was faulty — it wasn't.
    assert!(r.contains("grammatical"), "{r}");

    // CONTROL: the same shape, coherent, still gets the ordinary reply.
    let r = say(&lex, &v, "The cat sleeps.");
    assert!(!r.contains("doesn't add up"), "a cat may sleep: {r}");
}

#[test]
fn the_recipient_tier_reaches_the_conversation() {
    let lex = engine();
    let v = Validator::new(&lex);

    let r = say(&lex, &v, "She told the table a story.");
    assert!(r.contains("doesn't add up") && r.contains("receiver"), "{r}");

    let r = say(&lex, &v, "She told the boy a story.");
    assert!(!r.contains("doesn't add up"), "a boy may be told a story: {r}");
}

#[test]
fn questions_are_never_lectured_about_sense() {
    // "Can a rock sleep?" is a sensible thing to ASK; objecting to it would be a
    // non-sequitur. The gate is on the interrogative, so this must hold even
    // though the same content as a statement is flagged.
    let lex = engine();
    let v = Validator::new(&lex);
    for q in ["Can a rock sleep?", "Does the rock sleep?"] {
        let r = say(&lex, &v, q);
        assert!(!r.contains("doesn't add up"), "{q} -> {r}");
    }
}

#[test]
fn ungrammatical_input_still_gets_grammar_feedback() {
    // Sense is gated behind grammar, so a sentence that doesn't parse must fall
    // through to the parser's complaint rather than a semantic one.
    let lex = engine();
    let v = Validator::new(&lex);
    let r = say(&lex, &v, "The the of and.");
    assert!(!r.contains("doesn't add up"), "{r}");
}

#[test]
fn a_coherent_first_person_statement_still_gets_its_follow_up() {
    // The sense check runs before the reflective follow-up; it must not have
    // swallowed the ordinary conversational path.
    let lex = engine();
    let v = Validator::new(&lex);
    let r = say(&lex, &v, "I am happy");
    assert!(r.contains("Why are you"), "{r}");
}
