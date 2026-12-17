//! Whole TURNS, as typed — the failures found by holding a conversation with
//! the `lexi` binary, each paired with a control. `reply_to_turn` is what the
//! binary calls; `reply_with_mind` answers one move.
use lexi::answer::{reply_to_turn, Context, Mind};
use lexicon_grammaticae::{init_patterns, Lexicon, Validator};

#[test]
fn turns() {
    let mut lex = Lexicon::new();
    lex.load_all();
    init_patterns(&mut lex);
    let cases: &[(&str, fn(&Lexicon))] = &[
        ("a_passage_and_its_question_in_one_turn", a_passage_and_its_question_in_one_turn),
        ("a_greeting_is_its_own_move", a_greeting_is_its_own_move),
        ("a_name_ends_at_the_next_clause", a_name_ends_at_the_next_clause),
        ("is_called_names_a_possession", is_called_names_a_possession),
        ("a_names_gender_yields_to_the_pronoun", a_names_gender_yields_to_the_pronoun),
        ("a_reject_says_why", a_reject_says_why),
        ("an_introduction_and_an_occupation", an_introduction_and_an_occupation),
        ("a_taught_name_answers_who", a_taught_name_answers_who),
        ("an_exclamation_is_not_a_question", an_exclamation_is_not_a_question),
        ("reminders_are_scheduled_and_recalled", reminders_are_scheduled_and_recalled),
        ("prose_objects_and_order", prose_objects_and_order),
        ("arithmetic_in_words", arithmetic_in_words),
        ("some_does_not_settle_all", some_does_not_settle_all),
        ("remember_me_is_answered_from_memory", remember_me_is_answered_from_memory),
        ("feeling_today_is_a_statement", feeling_today_is_a_statement),
        ("a_concept_is_explained_not_dumped", a_concept_is_explained_not_dumped),
    ];
    let failed: Vec<&str> = cases
        .iter()
        .filter(|(_, case)| std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| case(&lex))).is_err())
        .map(|(name, _)| *name)
        .collect();
    assert!(failed.is_empty(), "failed: {failed:?}");
}

/// Play `turns` against a fresh mind; the replies, lowercased.
fn talk(lex: &Lexicon, turns: &[&str]) -> Vec<String> {
    let v = Validator::new(lex);
    let (mut ctx, mut mind) = (Context::new(), Mind::new());
    turns
        .iter()
        .map(|t| reply_to_turn(&mut ctx, &mut mind, lex, &v, t).to_lowercase())
        .collect()
}

fn a_passage_and_its_question_in_one_turn(lex: &Lexicon) {
    let r = talk(lex, &["Mary went to the kitchen. John went to the garden. Mary picked up the apple. Where is the apple?"]);
    assert!(r[0].contains("kitchen"), "{}", r[0]);
    let r = talk(lex, &["Sara had 12 stickers. She gave 5 stickers to her friend. How many stickers does Sara have now?"]);
    assert_eq!(r[0], "7.");
    let r = talk(lex, &["Jupiter is bigger than Earth. Earth is bigger than Mars. Is Jupiter bigger than Mars?"]);
    assert!(r[0].starts_with("yes"), "{}", r[0]);
    // Control: a passage alone is still read, not split.
    let r = talk(lex, &["Mary went to the kitchen. Mary picked up the apple.", "Where is the apple?"]);
    assert!(r[0].contains("read the passage"), "{}", r[0]);
    assert!(r[1].contains("kitchen"), "{}", r[1]);
    // Control: one sentence is never touched.
    let r = talk(lex, &["What is 17 times 23?"]);
    assert!(r[0].contains("391"), "{}", r[0]);
}

fn a_greeting_is_its_own_move(lex: &Lexicon) {
    let r = talk(lex, &["Hello! My name is Sam.", "What is my name?"]);
    assert!(r[0].starts_with("hello!") && r[0].contains("nice to meet you, sam"), "{}", r[0]);
    assert_eq!(r[1], "you're sam.");
}

fn a_name_ends_at_the_next_clause(lex: &Lexicon) {
    let r = talk(lex, &["My name is Sam and I love astronomy.", "What is my name?"]);
    assert!(r[0].contains("nice to meet you, sam.") && r[0].contains("astronomy"), "{}", r[0]);
    assert_eq!(r[1], "you're sam.");
    // Restating the same name is not a correction.
    let r = talk(lex, &["My name is Sam.", "My name is Sam."]);
    assert!(!r[1].contains("i had you as"), "{}", r[1]);
}

fn is_called_names_a_possession(lex: &Lexicon) {
    let r = talk(lex, &["My cat is called Luna.", "What is my cat called?", "What is my cat's name?"]);
    assert!(r[1].contains("luna") && r[2].contains("luna"), "{r:?}");
    // Control: a CLASS is not a name.
    let r = talk(lex, &["A fern is called a plant.", "What is a fern called?"]);
    assert!(!r[0].contains("named"), "{}", r[0]);
}

fn a_names_gender_yields_to_the_pronoun(lex: &Lexicon) {
    let r = talk(lex, &["Sam is happy. She smiled at her friend.", "Who smiled?"]);
    assert_eq!(r[1], "sam.");
    // Controls: strict agreement still decides, and a LEXICAL gender never yields.
    let r = talk(lex, &["Sam met Mary. She smiled at him.", "Who smiled?"]);
    assert_eq!(r[1], "mary.");
    let r = talk(lex, &["The man was happy. She smiled at her friend.", "Who smiled?"]);
    assert!(!r[1].contains("man"), "{}", r[1]);
}

fn a_reject_says_why(lex: &Lexicon) {
    let r = talk(lex, &["Him went to the store."]);
    assert!(r[0].contains("object pronoun") && r[0].contains("he went to the store"), "{}", r[0]);
    let r = talk(lex, &["Sam is happy. Him went to the store."]);
    assert!(r[0].contains("him went to the store") && r[0].contains("object pronoun"), "{}", r[0]);
    let r = talk(lex, &["Colorless green ideas sleep furiously."]);
    assert!(!r[0].contains("unfamiliar"), "{}", r[0]);
}

fn an_introduction_and_an_occupation(lex: &Lexicon) {
    let r = talk(lex, &["Hi there! I'm Priya and I work as a nurse.", "What is my name?", "What do I do for work?"]);
    assert!(r[0].contains("priya") && r[0].contains("nurse"), "{}", r[0]);
    assert_eq!(r[1], "you're priya.");
    assert_eq!(r[2], "you're a nurse.");
    // Control: an interest after the name is still answered as one move.
    let r = talk(lex, &["I'm Priya and I like painting."]);
    assert!(r[0].contains("painting"), "{}", r[0]);
    // Control: not every "I am a …" is an occupation.
    let r = talk(lex, &["I am a bit tired.", "What do I do?"]);
    assert!(!r[1].starts_with("you're a"), "{}", r[1]);
}

fn a_taught_name_answers_who(lex: &Lexicon) {
    let r = talk(lex, &["My brother is called Arjun.", "Who is Arjun?"]);
    assert_eq!(r[1], "arjun is your brother.");
    // An untaught name is admitted, never defined by a placeholder gloss.
    let r = talk(lex, &["Who is Arjun?"]);
    assert!(!r[0].contains("thing or concept"), "{}", r[0]);
}

fn an_exclamation_is_not_a_question(lex: &Lexicon) {
    let r = talk(lex, &["What a beautiful day it is!"]);
    assert_eq!(r[0], "it does sound like a beautiful day!");
    // Control: a real what-question still asks.
    let r = talk(lex, &["What is a day?"]);
    assert!(r[0].contains("time"), "{}", r[0]);
}

fn reminders_are_scheduled_and_recalled(lex: &Lexicon) {
    let r = talk(lex, &["Remind me to call John tomorrow.", "What do I need to do tomorrow?"]);
    assert!(r[0].starts_with("i'll remind you to call john"), "{}", r[0]);
    assert!(r[1].contains("call john"), "{}", r[1]);
    let r = talk(lex, &["Remind me to call my mom tomorrow."]);
    assert!(r[0].contains("call your mom"), "{}", r[0]);
}

fn prose_objects_and_order(lex: &Lexicon) {
    let story = "Lily planted seeds in the spring. She watered them every day. By summer, tall sunflowers grew in her garden.";
    let r = talk(lex, &[story, "What did Lily plant?", "What happened first?"]);
    assert_eq!(r[1], "seeds.");
    assert!(r[2].contains("planted seeds"), "{}", r[2]);
}

fn arithmetic_in_words(lex: &Lexicon) {
    let r = talk(lex, &["Ben has 3 red balls and 4 blue balls. How many balls does Ben have?"]);
    assert!(r[0].ends_with("7."), "{}", r[0]);
    let r = talk(lex, &["Ben has 3 red balls and 4 blue balls. How many blue balls does Ben have?"]);
    assert!(r[0].ends_with("4."), "{}", r[0]);
    // Controls: the benchmark shapes are unchanged.
    let r = talk(lex, &["Sara had 12 stickers. She gave 5 stickers to her friend. How many stickers does Sara have now?"]);
    assert_eq!(r[0], "7.");
    let r = talk(lex, &["What is 15% of 80?"]);
    assert!(r[0].ends_with("= 12"), "{}", r[0]);
    let r = talk(lex, &["If x + 5 = 12, what is x?"]);
    assert_eq!(r[0], "x = 7");
}

fn some_does_not_settle_all(lex: &Lexicon) {
    let r = talk(lex, &["Some students are tall. Are all students tall?"]);
    assert!(r[0].contains("can't tell"), "{}", r[0]);
    let r = talk(lex, &["All students are tall. Are all students tall?"]);
    assert!(r[0].starts_with("yes"), "{}", r[0]);
}

/// Found talking to Lexi: right after "My name is Maya.", "Do you remember
/// me?" answered "No — I don't remember across turns", and "Do you know who I
/// am?" answered "My name." (the prose reader, over the name statement).
fn remember_me_is_answered_from_memory(lex: &Lexicon) {
    let r = talk(lex, &["My name is Maya.", "Do you remember me?", "Do you know who I am?"]);
    assert!(r[1].starts_with("yes") && r[1].contains("maya"), "{}", r[1]);
    assert!(r[2].contains("maya"), "{}", r[2]);
    // With no name taught, say so rather than claim to know.
    let r = talk(lex, &["Do you remember me?"]);
    assert!(!r[0].starts_with("yes") && !r[0].starts_with("no —"), "{}", r[0]);
    // Memory is the one faculty Lexi has; it must not deny it.
    let r = talk(lex, &["Can you remember things?"]);
    assert!(r[0].starts_with("yes"), "{}", r[0]);
    let r = talk(lex, &["Can you think?"]);
    assert!(r[0].starts_with("no"), "{}", r[0]);
}

/// "I feel sad today." was rejected while "I feel sad." drew a follow-up.
fn feeling_today_is_a_statement(lex: &Lexicon) {
    let r = talk(lex, &["I feel sad today."]);
    assert!(!r[0].contains("doesn't parse"), "{}", r[0]);
}

/// "What is a wolf?" used to print every sense — the VERB first ("eat greedily
/// and quickly") — plus four relation lists. Now a short explanation, the full
/// entry kept for "why?".
fn a_concept_is_explained_not_dumped(lex: &Lexicon) {
    let r = talk(lex, &["What is a wolf?", "why?"]);
    // The noun sense, both noun glosses merged, the taxonomy and a property.
    assert!(r[0].starts_with("a wolf is a wild carnivorous mammal of the dog family that hunts in packs."), "{}", r[0]);
    assert!(r[0].contains("kind of canine") && r[0].contains("like all mammals"), "{}", r[0]);
    for dump in ["eat greedily", "synonyms", "broader", "(noun)", "devour"] {
        assert!(!r[0].contains(dump), "{dump}: {}", r[0]);
    }
    // The full entry is the evidence.
    assert!(r[1].contains("from the dictionary") && r[1].contains("eat greedily"), "{}", r[1]);
    // An uncountable noun takes no article; a plural finds its singular.
    let r = talk(lex, &["What is courage?", "tell me about whales"]);
    assert!(r[0].starts_with("courage is the ability"), "{}", r[0]);
    assert!(r[1].starts_with("a whale is a very large marine mammal"), "{}", r[1]);
    // Controls: "define" still asks which sense, science keeps its table, and
    // a knowledge-pack answer is untouched.
    let r = talk(lex, &["define wolf", "What is helium?", "What is a hammer?"]);
    assert!(r[0].contains("which meaning"), "{}", r[0]);
    assert!(r[1].contains("element 2"), "{}", r[1]);
    assert_eq!(r[2], "a hammer is a hand tool.");
}
