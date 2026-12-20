// Lexi learns from ordinary statements, between turns.
//
// The property under test is ACCUMULATION: something said in one turn has to be
// usable in the next, without an explicit "remember that" cue. Every case here
// therefore spans at least two turns on ONE Mind, because a single-turn check
// would pass even if the fact were discarded immediately after being echoed.
//
// The gates matter as much as the learning — an engine that believes whatever
// it is told is credulous, not smart — so the refusals are tested too.

use lexi::answer::{reply_with_mind, Context, Mind};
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
    // A follow-up question about the feeling — the rules' "Why are you
    // happy?" or, since stock reflections may be Lingua's, "What are you
    // happy about?" — never a learned fact.
    assert!(r[0].ends_with('?') && r[0].contains("happy"), "{:?}", r[0]);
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

#[test]
fn short_followups_use_the_current_turn_and_clear_on_reset() {
    let lex = engine();
    let v = Validator::new(&lex);
    let mut ctx = Context::new();
    let mut mind = Mind::new();
    let mut ask = |s: &str| reply_with_mind(&mut ctx, &mut mind, &lex, &v, s);

    ask("My name is Mira.");
    let name = ask("What is my name?");
    assert!(name.contains("Mira"));
    assert_eq!(ask("Repeat that."), name);
    assert_eq!(ask("What did I just ask?"), "You asked: What is my name?");
    assert_eq!(ask("Say that again."), name);

    ask("A synonym for happy");
    assert!(ask("And sad?").starts_with("Synonyms for \"sad\""));
    assert!(ask("An antonym").starts_with("Antonyms for \"sad\""));
    ask("What is a dog?");
    // The follow-up still reaches the definition route, now as a short
    // explanation rather than the raw entry (dictionary::explain).
    assert!(ask("And a cat?").starts_with("A cat is"));

    ask("A gizmo is a dog.");
    let chain = ask("Is it an animal?");
    assert!(chain.contains("gizmo is a dog") && chain.contains("animal"), "{chain}");
    assert!(ask("What is a gizmo?").contains("gizmo is a dog"));
    ask("Forget gizmo.");
    assert!(!ask("What did I just ask?").contains("gizmo"));
    assert!(!ask("What is a gizmo?").contains("gizmo is a dog"));
    ctx.clear();
    assert!(ctx.topic().is_none());
    assert!(ctx.meta_reply("repeat that").unwrap().contains("haven't"));
}

#[test]
fn followups_explain_evidence_and_explore_related_words() {
    let lex = engine();
    let v = Validator::new(&lex);
    let r = conversation(&lex, &v, &[
        "Why?",
        "A gizmo is a dog.",
        "Is it an animal?",
        "How do you know?",
        "Repeat that.",
        "Is a dog a bird?",
        "Why?",
        "What is a volcano?",
        "Is it dangerous?",
        "Why?",
        "Tell me more about it.",
        "What is a dog?",
        "Tell me more.",
        "Anything else?",
        "What are we talking about?",
        "Why?",
    ]);
    assert!(r[0].contains("Which claim"));
    assert!(r[3].contains("a gizmo is a dog") && r[3].contains("a dog is an animal"));
    assert_eq!(r[3], r[4]);
    assert!(r[6].contains("mammal") && r[6].contains("bird"));
    assert!(r[9].contains("enough evidence"));
    assert!(r[10].contains("volcano") && !r[10].contains("a thing or concept:"));
    assert_ne!(r[10], r[7]);
    assert!(r[12].contains("puppy") && r[12].contains("young dog"));
    assert!(r[13].contains("canine"));
    assert_eq!(r[14], "We were talking about \"dog\".");
    assert_eq!(r[15], r[0]);
}

#[test]
fn clarification_keeps_readings_separate_and_expires_on_topic_change() {
    let lex = engine();
    let v = Validator::new(&lex);
    let r = conversation(&lex, &v, &[
        "What is a bat?",
        "No, I meant the animal.",
        "No, I meant the other one.",
        "Is it an animal?",
        "Tell me more.",
        "Repeat that.",
        "What is a spring?",
        "The third one.",
        "The other one.",
        "2",
        "Define light.",
        "The noun.",
        "What is a dog?",
        "The other one.",
    ]);
    assert!(r[0].contains("animal") && r[0].contains("sports"));
    assert!(r[1].contains("mammal"));
    assert!(r[2].contains("baseball"));
    assert!(r[3].starts_with("No") && r[3].contains("baseball"));
    assert!(r[4].contains("sports") && !r[4].contains("mammal"));
    assert_eq!(r[4], r[5]);
    assert!(r[7].contains("elastic"));
    assert_eq!(r[6], r[8]);
    assert!(r[9].contains("water"));
    assert!(r[10].contains("noun") && r[10].contains("verb"));
    assert!(r[11].contains("noun sense"));
    assert!(r[12].starts_with("A dog is"), "{}", r[12]);
    assert!(r[13].contains("Which word"));
}

#[test]
fn followups_and_teaching_use_the_selected_graph_node() {
    let lex = engine();
    let v = Validator::new(&lex);
    let r = conversation(&lex, &v, &[
        "What is a bat?",
        "The animal.",
        "Is it warm-blooded?",
        "Why?",
        "The other one.",
        "What parts does it have?",
        "Remember that it is varnished.",
        "Is it varnished?",
        "The other one.",
        "Is it varnished?",
        "What parts does it have?",
        "What are we talking about?",
        "Does it have wings?",
        "The other one.",
        "Does it have a handle?",
    ]);
    assert!(r[2].starts_with("Yes"), "{r:?}");
    assert!(r[3].contains("mammal") && r[3].contains("warm-blooded"));
    assert!(r[5].contains("handle") && !r[5].contains("wing"));
    assert!(r[6].contains("sports bat"), "{r:?}");
    assert!(r[7].contains("sports bat is varnished"), "{r:?}");
    assert!(r[9].contains("don't know"), "{r:?}");
    assert!(r[10].contains("wing") && !r[10].contains("handle"));
    assert_eq!(r[11], "We were talking about \"bat\".");
    assert!(r[12].starts_with("Yes") && r[12].contains("wing"));
    assert!(r[14].starts_with("Yes") && r[14].contains("handle"));
}

#[test]
fn can_senses_and_grammatical_roles() {
    let lex = engine();
    let v = Validator::new(&lex);
    let r = conversation(&lex, &v, &[
        "Define can.",
        "The fourth one.",
        "Is it a modal verb?",
        "Possibility.",
        "Ability.",
        "Preservation.",
        "What is a can?",
        "Is it a container?",
        "What does “can” mean in “Can you can a can of peaches?”",
    ]);
    for label in ["ability", "permission", "possibility", "container", "preservation"] {
        assert!(r[0].contains(label), "{r:?}");
    }
    assert!(r[1].contains("allowed"));
    assert!(r[2].starts_with("Yes"));
    assert!(r[3].contains("Accidents can happen"));
    assert!(r[4].contains("I can swim"));
    assert!(r[5].contains("preserve food"));
    assert!(r[6].contains("metal container"));
    assert!(r[7].starts_with("Yes"));
    assert!(r[8].contains("1. modal auxiliary") && r[8].contains("2. verb") && r[8].contains("3. noun"), "{r:?}");
}
