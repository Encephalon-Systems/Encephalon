use lexi::answer::{Context, Mind, reply_to_turn};
use lexicon_grammaticae::{Lexicon, Validator, init_patterns};
#[test]
fn dialogue_across_engines() {
    let mut lex = Lexicon::new();
    lex.load_all();
    init_patterns(&mut lex);
    let v = Validator::new(&lex);
    let (mut ctx, mut mind) = (Context::new(), Mind::new());
    let mut check = |input: &str, want: &str| {
        let reply = reply_to_turn(&mut ctx, &mut mind, &lex, &v, input);
        assert!(
            reply.to_lowercase().contains(want),
            "{input} => {reply}, expected {want}"
        );
    };
    check(
        "Could you tell me what a barometer measures?",
        "air pressure",
    );
    check("What is a petal part of?", "flower");
    check("Where does a beaver shelter?", "lodge");
    check("Back to the petal.", "petal");
    check("What is the role of it?", "pollinators");
    check("Let's go back to the barometer.", "barometer");
    check("What does it measure?", "air pressure");
    check("Could we return to the beaver?", "beaver");
    check("Where does it shelter?", "lodge");
    check("The book was handed to Jane by Rose.", "jane");
    check("By the way, what is 6 times 7?", "42");
    check("Do you know who has it?", "jane");
    check("New topic.", "discuss");
    check(
        "If Alice is ready and Beth is calm, then Carl is happy.",
        "premise",
    );
    check("Alice is ready.", "premise");
    check("Is Carl happy?", "not enough");
    check("Beth is calm.", "premise");
    check("Is Carl happy?", "yes");
    check("How do you know?", "beth is calm");
    check("Carl is not happy.", "premise");
    check("Is Carl happy?", "conflict");
    check("Change the subject.", "discuss");
    check("Suppose if Mia is happy, then Anna is not sad.", "story");
    check("Mia is happy.", "premise");
    check("Is Anna sad?", "no —");
    check("End story.", "discarded");
    assert_eq!(mind.memory().len(), 0);
    assert_eq!(mind.memory().event_count(), 1);
}

#[test]
fn interrupted_conversation_keeps_the_right_question() {
    let mut lex = Lexicon::new();
    lex.load_all();
    init_patterns(&mut lex);
    let v = Validator::new(&lex);
    let (mut ctx, mut mind) = (Context::new(), Mind::new());
    for (input, expected) in [
        ("What does a barometer measure?", "air pressure"),
        ("What about a thermometer?", "temperature"),
        ("No, I meant a rain gauge.", "rainfall"),
        ("Why?", "rainfall"),
        ("Where does a beaver shelter?", "lodge"),
        ("Remind me about the barometer.", "air pressure"),
        ("Return to the beaver, where does it shelter?", "lodge"),
        ("Back to topic 2.", "barometer"),
        ("What did you say about it?", "air pressure"),
        ("Hold that thought.", "temporary"),
        ("What does a stopwatch measure?", "elapsed time"),
        ("And an anemometer?", "wind speed"),
        ("Why?", "wind speed"),
        ("Hold that thought.", "already"),
        ("End detour.", "barometer"),
        ("And a thermometer?", "temperature"),
        ("New topic.", "discuss"),
        ("List recent topics.", "haven't"),
        ("Mia put a coin in the box.", "box"),
        ("She put another coin in the bag.", "second coin"),
        ("Where is the coin?", "which"),
        ("What were my options?", "first coin"),
        ("Hold that thought.", "temporary"),
        ("What is 9 times 7?", "63"),
        ("Forget everything.", "end the detour"),
        ("Back to where we were.", "second coin"),
        ("The first one.", "box"),
        ("Where is the coin?", "which"),
        ("Never mind.", "cancelled"),
        ("Repeat the choices.", "no choices"),
        ("A glim is a fictional animal.", "eat"),
        ("Pause this conversation.", "temporary"),
        ("What does a ruler measure?", "length"),
        ("End detour.", "what does a glim eat"),
        ("Ask me again.", "what does a glim eat"),
        ("It eats berries.", "where does it live"),
        ("What does it eat?", "berries"),
    ] {
        let answer = reply_to_turn(&mut ctx, &mut mind, &lex, &v, input);
        assert!(
            answer.to_lowercase().contains(expected),
            "{input} => {answer}, expected {expected}"
        );
    }
    assert_eq!(mind.memory().event_count(), 2);
    assert_eq!(mind.memory().len(), 0);
}

#[test]
fn separate_threads_and_hypotheses() {
    let mut lex = Lexicon::new();
    lex.load_all();
    init_patterns(&mut lex);
    let v = Validator::new(&lex);
    let (mut ctx, mut mind) = (Context::new(), Mind::new());
    for (input, expected) in [
        ("What does a barometer measure?", "air pressure"),
        ("Switch to thread rules.", "temporary"),
        (
            "If Alice is ready and Beth is calm, then Carl is happy.",
            "premise",
        ),
        (
            "If Alice is ready and Beth is calm, would Carl be happy?",
            "yes",
        ),
        ("Why?", "assuming"),
        ("Is Carl happy?", "not enough"),
        ("Switch to thread packing.", "temporary"),
        ("Maya put the coin in the case.", "case"),
        ("Maya put the case in the bag.", "bag"),
        ("Would the coin move if I moved the bag?", "yes"),
        ("Why?", "case"),
        ("Switch to thread rules.", "rules"),
        ("Is Carl happy?", "not enough"),
        ("List threads.", "packing"),
        ("Switch to thread packing.", "packing"),
        ("Maya put the coin in the drawer.", "drawer"),
        ("Would the coin move if I moved the bag?", "can't tell"),
        ("Switch to thread three.", "temporary"),
        ("Switch to thread four.", "temporary"),
        ("Switch to thread five.", "four temporary"),
        ("Close thread.", "closed four"),
        ("Switch to thread five.", "temporary"),
        ("Switch to thread main.", "main"),
        ("What does it measure?", "air pressure"),
    ] {
        let answer = reply_to_turn(&mut ctx, &mut mind, &lex, &v, input);
        println!("{input} => {answer}");
        assert!(answer.to_lowercase().contains(expected));
    }
    assert_eq!(mind.memory().event_count(), 0);
}
