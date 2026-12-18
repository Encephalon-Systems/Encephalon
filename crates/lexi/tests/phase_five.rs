use lexi::answer::{Context, Mind, reply_to_turn};
use lexicon_grammaticae::{Lexicon, Validator, init_patterns};

#[test]
fn sharing_preserves_the_original_collection() {
    let mut lex = Lexicon::new();
    lex.load_all();
    init_patterns(&mut lex);
    let v = Validator::new(&lex);
    let (mut ctx, mut mind) = (Context::new(), Mind::new());
    let mut ask = |q: &str| {
        let answer = reply_to_turn(&mut ctx, &mut mind, &lex, &v, q);
        println!("{q} => {answer}");
        answer
    };
    let story = "Sarah had twelve apples. She gave half to Tom, who ate two and shared the remainder equally with Alice.";
    assert_eq!(
        ask(&format!("{story} How many apples does everyone have?")),
        "Sarah has 6, Tom has 2, and Alice has 2. 10 apples remain."
    );
    assert!(ask("Why?").contains("(6 - 2) / 2 = 2"));
    assert_eq!(ask("How many apples does Alice have?"), "2.");
    assert_eq!(ask("How many apples are left?"), "10.");
    assert_eq!(ask("How many are left?"), "10.");
    assert_eq!(ask("How many apples has Sarah got?"), "6.");
    assert_eq!(
        ask(
            "Nora started with 24 tokens. Nora handed a third of them to Sam. Sam spent two tokens and then split the rest evenly with Jo. How many tokens does Jo have?"
        ),
        "3."
    );
    assert_eq!(
        ask(
            "Eli had 15 pencils. Eli gave eight pencils to Kai, who used four and divided what was left equally with Mia. How many pencils does Eli have?"
        ),
        "7."
    );
    for bad in [
        story.replace("twelve", "eleven"),
        story.replace("two", "seven"),
        story.replace("two", "three"),
    ] {
        assert!(ask(&format!("{bad} How many apples does everyone have?")).contains("whole items"));
    }
    assert_eq!(mind.memory().event_count(), 0);
}

#[test]
fn practical_followups_are_local_and_uncertain() {
    let mut lex = Lexicon::new();
    lex.load_all();
    init_patterns(&mut lex);
    let v = Validator::new(&lex);
    let (mut ctx, mut mind) = (Context::new(), Mind::new());
    for (input, expected) in [
        ("What is ice cream vulnerable to?", "heat"),
        ("What does a dry bag protect against?", "rain"),
        (
            "I left my ice cream outside in the sun for an hour.",
            "cooler",
        ),
        ("Why do you ask?", "heat"),
        ("Ask me again.", "cooler"),
        ("No.", "probably melted"),
        ("Actually, yes.", "may have protected"),
        ("I left my notebook in the rain all day.", "waterproof"),
        ("It was in a cooler.", "may have gotten wet"),
        ("It was in a dry bag.", "may have protected"),
        ("I left my chocolate in the sun.", "cooler"),
        ("No.", "may have melted"),
        ("I left my book in the rain.", "waterproof"),
        ("New topic.", "discuss"),
    ] {
        let reply = reply_to_turn(&mut ctx, &mut mind, &lex, &v, input);
        println!("{input} => {reply}");
        assert!(reply.to_lowercase().contains(expected));
    }
    assert!(!reply_to_turn(&mut ctx, &mut mind, &lex, &v, "Yes.").contains("protected"));
    assert_eq!(mind.memory().event_count(), 0);
}

#[test]
fn nested_placements_survive_motion_but_not_removal() {
    let mut lex = Lexicon::new();
    lex.load_all();
    init_patterns(&mut lex);
    let v = Validator::new(&lex);
    let (mut ctx, mut mind) = (Context::new(), Mind::new());
    for (input, expected) in [
        ("Maya put the coin in the case.", "case"),
        ("Maya put the case in the bag.", "bag"),
        ("Maya carried the bag to the park.", "park"),
        ("Is the coin still in the bag?", "yes"),
        ("Why?", "case"),
        ("Maya put the coin in the drawer.", "drawer"),
        ("Is the coin still in the bag?", "can't confirm"),
    ] {
        let reply = reply_to_turn(&mut ctx, &mut mind, &lex, &v, input);
        assert!(
            reply.to_lowercase().contains(expected),
            "{input} => {reply}"
        );
    }
}
