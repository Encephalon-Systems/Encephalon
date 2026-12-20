// Tests that Lexi's conversational layer actually SPEAKS the sense verdict.
//
// The semantic checker had every one of these opinions already — it was simply
// never consulted when composing a reply, so "The rock sleeps." and "The cat
// sleeps." both came back "Noted — a valid statement." These protect the wiring,
// not the checker: each case pairs an implausible sentence with a control that
// must still get the ordinary reply, so a regression that always objects (or
// never does) fails here rather than looking fine.

use lexi::answer::{reply_with_mind, Context, Mind};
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

/// The predicate-nominal tier: an identity the taxonomy actively refutes.
///
/// This dimension was measured and DECLINED in an earlier pass, because
/// comparing semantic fields cannot tell "the dog is a chair" from "the chef is a
/// genius". It is safe now only because the taxonomy states exclusivity outright
/// — so the controls here are the point, and the metaphor case especially: with a
/// human subject, "is a machine" is ordinary English and must not be objected to.
#[test]
fn the_predicate_nominal_tier_reaches_the_conversation() {
    let lex = engine();
    let v = Validator::new(&lex);

    let r = say(&lex, &v, "The dog is a chair.");
    assert!(r.contains("doesn't add up"), "{r}");
    assert!(r.contains("organism") || r.contains("artifact"), "must say why: {r}");

    // Exclusive kinds, not just exclusive roots.
    assert!(say(&lex, &v, "The whale is a fish.").contains("doesn't add up"));

    // Controls. A true identity, an unrecorded one, a role, and — the case that
    // got this tier declined last time — metaphor with a human subject.
    for ok in [
        "The dog is an animal.",
        "The dog is a pet.",
        "The woman is a doctor.",
        "The man is a machine.",
        "My brother is an animal.",
        "The dog is not a chair.",
    ] {
        let r = say(&lex, &v, ok);
        assert!(!r.contains("doesn't add up"), "false alarm on {ok:?}: {r}");
    }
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
    // The rules' reflection, or Lingua's rewording of it: a question about
    // the feeling either way.
    assert!(r.ends_with('?') && r.contains("happy"), "{r}");
}

/// A misgiving is an ASIDE; an objection REPLACES the reply. Keeping them
/// distinct is the whole point of `notes` existing beside `violations`, and it
/// is easy to lose by routing both through `sense_objection`.
#[test]
fn odd_sentences_are_remarked_on_not_refused() {
    use lexi::answer::{sense_misgiving, sense_objection};

    let lex = engine();
    let v = Validator::new(&lex);

    // ODD: abstract object. A misgiving, no objection — and Lexi still answers
    // the turn normally, which is what "odd, not wrong" has to mean in practice.
    for s in ["The dog ate the theorem.", "The man drank the idea."] {
        let details = v.validate(s);
        assert!(
            sense_misgiving(&details).is_some(),
            "{s:?} should draw a misgiving"
        );
        assert!(
            sense_objection(&details).is_none(),
            "{s:?} is odd, not wrong — it must NOT be objected to"
        );
        let reply = say(&lex, &v, s);
        assert!(
            !reply.contains("doesn't add up"),
            "{s:?} must still get an ordinary reply, got {reply:?}"
        );
    }

    // WRONG: a real selectional violation. An objection, and no misgiving.
    // Note that notes and violations are disjoint by construction today — a
    // note is only attached where the hard check stayed silent — so this half
    // holds for that reason rather than because of the `!plausible` guard in
    // sense_misgiving. It is still worth pinning: it is the property that would
    // break first if a future check started attaching both.
    for s in ["The dog ate the wrench.", "The man read the rock."] {
        let details = v.validate(s);
        assert!(
            sense_objection(&details).is_some(),
            "{s:?} should still be objected to"
        );
        assert!(
            sense_misgiving(&details).is_none(),
            "{s:?} is wrong, not merely odd — it must not be softened to a misgiving"
        );
    }

    // FINE: canonical objects stay completely silent. The regression guard for
    // an over-eager note (grading passers by similarity flagged "meat"/"water").
    for s in [
        "The dog ate the bone.",
        "The dog ate the meat.",
        "The man drank the water.",
    ] {
        let details = v.validate(s);
        assert!(
            sense_misgiving(&details).is_none(),
            "{s:?} drew an unearned misgiving"
        );
        assert!(sense_objection(&details).is_none(), "{s:?} is fine");
    }
}
