// Lexi learns from ordinary statements, between turns.
//
// The property under test is ACCUMULATION: something said in one turn has to be
// usable in the next, without an explicit "remember that" cue. Every case here
// therefore spans at least two turns on ONE Mind, because a single-turn check
// would pass even if the fact were discarded immediately after being echoed.
//
// The gates matter as much as the learning — an engine that believes whatever
// it is told is credulous, not smart — so the refusals are tested too.

use lexicon_grammaticae::answer::{reply_with_mind, Context, Mind};
use lexicon_grammaticae::{init_patterns, Lexicon, Validator};

fn engine() -> Lexicon {
    let mut lex = Lexicon::new();
    lex.load_all();
    init_patterns(&mut lex);
    lex
}

/// A conversation: several turns against one Mind, returning every reply.
fn conversation(lex: &Lexicon, v: &Validator, turns: &[&str]) -> Vec<String> {
    let (mut ctx, mut mind) = (Context::new(), Mind::new());
    turns
        .iter()
        .map(|t| reply_with_mind(&mut ctx, &mut mind, lex, v, t))
        .collect()
}

#[test]
fn a_plain_statement_is_learned_and_reasoned_over_next_turn() {
    let lex = engine();
    let v = Validator::new(&lex);
    let r = conversation(&lex, &v, &["A gizmo is a dog.", "Is a gizmo an animal?"]);

    // The acknowledgement must name what was stored, not just say "noted".
    assert!(r[0].contains("gizmo") && r[0].contains("dog"), "{:?}", r[0]);
    // The point of the feature: the NEXT turn can use it, via the concept graph.
    assert!(r[1].to_lowercase().starts_with("yes"), "{:?}", r[1]);
    assert!(r[1].contains("dog"), "the answer should show its chain: {:?}", r[1]);
}

#[test]
fn what_was_said_is_recallable_later() {
    let lex = engine();
    let v = Validator::new(&lex);
    let r = conversation(
        &lex,
        &v,
        &["A widget is part of a machine.", "What do you know about widget?"],
    );
    assert!(r[1].contains("widget") && r[1].contains("machine"), "{:?}", r[1]);
}

#[test]
fn plural_generics_are_learned() {
    // "Dogs are animals." is how people most naturally state a general fact.
    // Before this the parser rejected the shape outright — even the explicit
    // "remember that" route failed on it.
    let lex = engine();
    let v = Validator::new(&lex);
    let r = conversation(&lex, &v, &["Gizmos are dogs.", "Is a gizmo an animal?"]);
    // Stored singular, or the reasoner could never chain it to "a gizmo".
    assert!(r[0].contains("gizmo is a dog"), "{:?}", r[0]);
    assert!(r[1].to_lowercase().starts_with("yes"), "{:?}", r[1]);
}

#[test]
fn a_plural_property_is_not_mistaken_for_a_kind() {
    // With no article, the object's own plurality is the only cue: "gizmos are
    // dogs" is a kind, "gizmos are friendly" is a property.
    let lex = engine();
    let v = Validator::new(&lex);
    let r = conversation(&lex, &v, &["Gizmos are friendly."]);
    assert!(r[0].contains("friendly"), "{:?}", r[0]);
    assert!(!r[0].contains("is a friendly"), "property read as a kind: {:?}", r[0]);
}

#[test]
fn an_incoherent_claim_is_not_believed() {
    // The semantic checker has a veto. "The rock is hungry." parses fine, so
    // without the veto it would be filed as a fact about rocks.
    let lex = engine();
    let v = Validator::new(&lex);
    let r = conversation(
        &lex,
        &v,
        &["The rock is hungry.", "What do you know about rock?"],
    );
    assert!(r[0].contains("doesn't add up"), "{:?}", r[0]);
    assert!(
        !r[1].contains("hungry"),
        "an objected-to claim must not have been stored: {:?}",
        r[1]
    );
}

#[test]
fn conversational_remarks_are_not_filed_as_facts() {
    // A pronoun or deictic subject is a remark about the conversation, not a
    // topic; filing "that is interesting" under "that" fills memory with junk.
    let lex = engine();
    let v = Validator::new(&lex);
    let (mut ctx, mut mind) = (Context::new(), Mind::new());
    for turn in ["That is interesting.", "It is fine.", "I am happy"] {
        reply_with_mind(&mut ctx, &mut mind, &lex, &v, turn);
    }
    assert_eq!(
        mind.memory().len(),
        0,
        "nothing here is a fact: {:?}",
        mind.memory().facts().iter().map(|f| f.to_sentence()).collect::<Vec<_>>()
    );
}

#[test]
fn the_reflective_route_still_owns_first_person_turns() {
    let lex = engine();
    let v = Validator::new(&lex);
    let r = conversation(&lex, &v, &["I am happy"]);
    assert!(r[0].contains("Why are you"), "{:?}", r[0]);
}

#[test]
fn questions_are_never_learned_from() {
    // A question mentioning a fact shape must not assert it.
    let lex = engine();
    let v = Validator::new(&lex);
    let (mut ctx, mut mind) = (Context::new(), Mind::new());
    reply_with_mind(&mut ctx, &mut mind, &lex, &v, "Is a gizmo a dog?");
    assert_eq!(mind.memory().len(), 0, "a question is not an assertion");
}

#[test]
fn repeating_a_statement_is_recognised_not_re_stored() {
    let lex = engine();
    let v = Validator::new(&lex);
    let (mut ctx, mut mind) = (Context::new(), Mind::new());
    reply_with_mind(&mut ctx, &mut mind, &lex, &v, "A gizmo is a dog.");
    let second = reply_with_mind(&mut ctx, &mut mind, &lex, &v, "A gizmo is a dog.");
    assert!(second.contains("already knew"), "{second}");
    assert_eq!(mind.memory().len(), 1, "the fact should not be duplicated");
}

#[test]
fn a_second_kind_is_kept_alongside_the_first() {
    // is-a is NOT functional in this store, and deliberately so: a gizmo may be
    // both a dog and a pet. So a second kind must accumulate rather than
    // silently replace the first. (Only has_name overwrites, being functional.)
    let lex = engine();
    let v = Validator::new(&lex);
    let (mut ctx, mut mind) = (Context::new(), Mind::new());
    reply_with_mind(&mut ctx, &mut mind, &lex, &v, "A gizmo is a dog.");
    reply_with_mind(&mut ctx, &mut mind, &lex, &v, "A gizmo is a pet.");
    assert_eq!(mind.memory().len(), 2, "both kinds should be remembered");
}

#[test]
fn the_user_is_reachable_by_pronoun_and_by_name() {
    // "my name is Joey" files the name under the `user` entity. Asking about
    // "me" — or about "Joey" — must reach it; the name was a value the store
    // could repeat back but never a way of referring to its owner.
    let lex = engine();
    let v = Validator::new(&lex);
    let r = conversation(
        &lex,
        &v,
        &["My name is Joey.", "What do you know about me?", "What do you know about Joey?"],
    );
    assert!(r[1].contains("Joey"), "\"me\" should reach the user: {:?}", r[1]);
    assert!(r[2].contains("Joey"), "the user's own name should too: {:?}", r[2]);
    // ...and spoken in the second person, not as the internal key.
    assert!(!r[1].contains("user is"), "{:?}", r[1]);
}

#[test]
fn lexi_does_not_echo_the_users_possessive_as_its_own() {
    // "I don't know my mother's name" out of Lexi's mouth is about LEXI's
    // mother. Everything said back about a first-person subject shifts person.
    let lex = engine();
    let v = Validator::new(&lex);
    let r = conversation(
        &lex,
        &v,
        &["What is my mother's name?", "My mother's name is Jovetta.", "What is my mother's name?"],
    );
    assert!(r[0].contains("your mother"), "{:?}", r[0]);
    assert!(r[1].contains("your mother"), "{:?}", r[1]);
    assert!(r[2].contains("Jovetta"), "{:?}", r[2]);
    assert!(!r[0].contains("my mother") && !r[1].contains("my mother"), "{r:?}");
}

#[test]
fn possession_is_learned_from_a_first_person_statement() {
    // "I have two mothers." drew "Tell me more about that." and was forgotten;
    // even "Remember that I have two mothers." was refused as unparseable.
    let lex = engine();
    let v = Validator::new(&lex);
    let r = conversation(&lex, &v, &["I have two mothers.", "What do you know about me?"]);
    assert!(r[0].contains("you have two mothers"), "{:?}", r[0]);
    assert!(r[1].contains("two mothers"), "{:?}", r[1]);
}

#[test]
fn a_specific_plural_subject_is_not_collapsed_to_the_singular() {
    // "my mothers" filed as "my mother" merges two people into one — and into
    // whoever "my mother" already named. Only BARE generics are singularized.
    let lex = engine();
    let v = Validator::new(&lex);
    let (mut ctx, mut mind) = (Context::new(), Mind::new());
    reply_with_mind(&mut ctx, &mut mind, &lex, &v, "My mother's name is Jovetta.");
    let r = reply_with_mind(
        &mut ctx,
        &mut mind,
        &lex,
        &v,
        "Remember that my mothers are a same sex couple.",
    );
    assert!(r.contains("your mothers"), "plural must survive: {r}");
    // ...and it must agree, and keep the article: "is a same sex couple" was
    // the giveaway that the subject had been collapsed.
    assert!(r.contains("are a same sex couple"), "{r}");
    let subjects: Vec<String> = mind.memory().facts().iter().map(|f| f.subject.clone()).collect();
    assert!(subjects.contains(&"my mothers".to_string()), "{subjects:?}");
    assert!(subjects.contains(&"my mother".to_string()), "{subjects:?}");
}

#[test]
fn names_keep_their_capitals_and_coordinations_agree() {
    // "Noted: jovetta and brenda is a same sex couple." — wrong on both counts.
    let lex = engine();
    let v = Validator::new(&lex);
    let r = conversation(&lex, &v, &["Jovetta and Brenda are a same sex couple."]);
    assert!(r[0].contains("Jovetta and Brenda"), "capitals: {:?}", r[0]);
    assert!(r[0].contains("are a"), "coordination is plural: {:?}", r[0]);
}

#[test]
fn the_indefinite_article_agrees_with_the_object() {
    // "Noted: dog is a animal."
    let lex = engine();
    let v = Validator::new(&lex);
    let r = conversation(&lex, &v, &["Dogs are animals."]);
    assert!(r[0].contains("is an animal"), "{:?}", r[0]);
}
