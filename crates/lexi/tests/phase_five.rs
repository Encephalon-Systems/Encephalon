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

#[test]
fn saved_lessons_events_and_deadlines() {
    let mut lex = Lexicon::new();
    lex.load_all();
    init_patterns(&mut lex);
    let v = Validator::new(&lex);
    let path =
        std::env::temp_dir().join(format!("lexi-phase-five-{}.postcard", std::process::id()));
    let mut mind = Mind::new();
    let mut ctx = Context::new();
    macro_rules! check {
        ($q:expr,$want:expr) => {{
            let reply = reply_to_turn(&mut ctx, &mut mind, &lex, &v, $q);
            println!("{} => {reply}", $q);
            assert!(reply.to_lowercase().contains($want));
        }};
    }
    check!("Sarah gave Tom three apples at the park.", "apples");
    check!("Sarah gave Tom two books at the library.", "books");
    check!("My exam is in 15 days.", "remember");
    check!("My rehearsal is tomorrow.", "remember");
    check!("A glim is a fictional bird.", "eat");
    check!("It eats seeds.", "remember");
    check!("A zorb is a fictional bird.", "eat");
    check!("It eats seeds.", "remember");
    check!("A flen is a fictional bird.", "eat");
    check!("A trenn is a fictional tool.", "used for");
    mind.save(&path).unwrap();
    mind = Mind::load(&path).unwrap();
    std::fs::remove_file(path).unwrap();
    ctx = Context::new();
    check!("Find events about Sarah.", "which event");
    check!("The second one.", "library");
    check!("Recall the event about Tom and apples.", "park");
    check!(
        "How many days between my exam and my rehearsal?",
        "14 days before"
    );
    check!("How many Mondays before my exam?", "2 between");
    check!("List unfinished lessons.", "flen");
    check!("Resume lesson about a flen.", "eat");
    check!("What else do you need to know?", "guess");
    check!("Why?", "seeds");
    check!("What does it eat?", "haven't");
    check!("It eats berries.", "remember");
    check!("What is missing?", "live");
    check!("It lives in forests.", "remember");
    check!("What is missing?", "usual details");
}

#[test]
fn integrated_conversation() {
    let mut lex = Lexicon::new();
    lex.load_all();
    init_patterns(&mut lex);
    let v = Validator::new(&lex);
    let (mut ctx, mut mind) = (Context::new(), Mind::new());
    let mut failures = Vec::new();
    for (input, expected) in [
        ("My exam is in 15 days.", "remember"),
        (
            "How many minutes will I spend rowing from 08:40 to 09:15 every Tuesday before my exam?",
            "70 minutes",
        ),
        ("Why?", "2 × 35"),
        ("Switch to thread weather.", "weather"),
        (
            "I left my chocolate in the sun from 09:45 to 11:00.",
            "75 minutes",
        ),
        ("Why do you ask?", "heat"),
        ("No.", "probably melted"),
        ("Actually, yes.", "protected"),
        ("Switch to thread main.", "main"),
        ("I went out rowing with Lina.", "lina"),
        ("My concert is tomorrow.", "remember"),
        ("How many days between my concert and my exam?", "14 days"),
        ("Switch to thread packing.", "packing"),
        ("Lina put the token in the pouch.", "pouch"),
        ("Lina put the pouch in the suitcase.", "suitcase"),
        ("Is the token still in the suitcase?", "yes"),
        ("Why?", "pouch"),
        ("Switch to thread weather.", "weather"),
        ("Why?", "protection"),
        ("Switch to thread main.", "main"),
        ("Move my exam 7 days later.", "remember"),
        (
            "How many minutes will I spend rowing from 08:40 to 09:15 every Tuesday before my exam?",
            "105 minutes",
        ),
        ("Why?", "3 × 35"),
        (
            "How many minutes will I spend hiking from 12:00 to 12:45 every Monday before my recital?",
            "when is your recital",
        ),
        ("How many days between my exam and my concert?", "21 days"),
    ] {
        let reply = reply_to_turn(&mut ctx, &mut mind, &lex, &v, input);
        println!("{input} => {reply}");
        if !reply.to_lowercase().contains(expected) {
            failures.push((input, expected, reply));
        }
    }
    assert!(failures.is_empty(), "{failures:?}");
}
