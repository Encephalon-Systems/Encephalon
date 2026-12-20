use std::{
    io::Write,
    path::Path,
    process::{Command, Stdio},
};

fn chat(profile: &Path, turns: &str) -> String {
    let mut child = Command::new(env!("CARGO_BIN_EXE_lexi"))
        .arg(profile)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    writeln!(child.stdin.take().unwrap(), "{turns}\nquit").unwrap();
    let out = child.wait_with_output().unwrap();
    assert!(out.status.success());
    String::from_utf8(out.stdout).unwrap()
}

#[test]
fn shared_interest_survives_restart() {
    let dir = std::env::temp_dir().join(format!("lexi-hybrid-{}", std::process::id()));
    std::fs::create_dir(&dir).unwrap();
    let file = dir.join("test.postcard");
    let first = chat(
        &file,
        // Plain turn: `:lingua` now talks to Lingua DIRECTLY (and is not
        // remembered); it used to be a stripped prefix on an ordinary turn.
        "I like skating.\nWhy do I like skating?\nI enjoy baking.",
    );
    let next = chat(
        &file,
        "Because it gives me time to think.\nWhy do I like baking?\nWhy do I like skating?",
    );
    std::fs::remove_dir_all(dir).unwrap();
    // The same plan in either verb: Lingua chose "enjoy", Sermo and the rules
    // "like".
    assert!(
        first.contains("What do you enjoy about baking?") || first.contains("What do you like about baking?"),
        "{first}"
    );
    assert!(
        next.contains("You said it's because it gives you time to think."),
        "{next}"
    );
    assert!(
        next.contains("You haven't told me why yet. What do you like about skating?"),
        "{next}"
    );
}

#[test]
fn cli_exercises_are_temporary_and_reminders_are_editable() {
    let dir = std::env::temp_dir().join(format!("lexi-exercises-{}", std::process::id()));
    std::fs::create_dir(&dir).unwrap();
    let file = dir.join("test.postcard");
    let first = chat(&file, "I have 3 bags with 4 apples in each bag. How many apples do I have?
Omar likes rowing. Who likes it?
Ben has 3 red balls and 4 blue balls. Ben gives 2 red balls to Amy. How many red balls does Ben have?
How many balls does Ben have?
How many red balls does Amy have?
Ben has 1 red ball and 4 blue balls. Ben buys 2 red balls. How many balls does Ben have?
Can you remind me to call John tomorrow?
Remind me to call JOHN tomorrow.
What do I have tomorrow?");
    let next = chat(
        &file,
        ":facts
Move my call john one day later.
When is my call John?
Cancel my call John.
What do I have in two days?
Can you remind me to buy milk tomorrow?
What do I have tomorrow?",
    );
    std::fs::remove_dir_all(dir).unwrap();
    let replies: Vec<_> = first
        .lines()
        .filter_map(|s| s.split_once("lexi > ").map(|(_, answer)| answer))
        .collect();
    assert_eq!(replies[0], "12 apples.", "{first}");
    assert!(replies[1].contains("Omar likes rowing."), "{first}");
    assert_eq!(&replies[2..4], &["1.", "5."], "{first}");
    assert!(replies[4].contains("doesn't say enough"), "{first}");
    assert_eq!(replies[5], "7.", "{first}");
    assert!(replies[6].contains("call John"), "{first}");
    assert!(
        replies[8].contains("call JOHN") && !replies[8].contains(';'),
        "{first}"
    );
    assert!(first.contains("saved 0 facts and 0 events"), "{first}");
    assert!(
        next.contains("nothing remembered yet")
            && next.contains("in 2 days")
            && next.contains("I removed")
            && next.contains("don't have anything noted")
            && next.contains("I'll remind you to buy milk")
            && next.contains(": buy milk."),
        "{next}"
    );
}

#[test]
fn a_story_never_replaces_the_real_event_or_schedules_a_reminder() {
    let dir = std::env::temp_dir().join(format!("lexi-story-cli-{}", std::process::id()));
    std::fs::create_dir(&dir).unwrap();
    let file = dir.join("test.postcard");
    let first = chat(
        &file,
        "Mia put a key in the drawer.
Imagine Mia put a key in the box.
Mia gave the key to Ian.
Ian handed it to Zoe.
Who has it?
Who had it before that?
How do you know?
She returned it.
Who has it now?
Back to reality.
Where is it?
Suppose Mia put the key in the garage.
Mia gave Ian the key.
Remind me to call Ian tomorrow.
My name is Zora.
:save",
    );
    let reopened = chat(
        &file,
        "Where is the key?
What do I have tomorrow?
What's my name?",
    );
    std::fs::remove_dir_all(dir).unwrap();
    let replies: Vec<_> = first
        .lines()
        .filter_map(|line| line.split_once("lexi > ").map(|(_, s)| s))
        .collect();
    assert_eq!(replies[4], "Zoe has the key.", "{first}");
    assert_eq!(replies[5], "Ian had the key before that.", "{first}");
    assert!(replies[6].contains("Ian handed Zoe"), "{first}");
    assert_eq!(replies[8], "Ian has the key.", "{first}");
    assert_eq!(replies[10], "The key is in the drawer.", "{first}");
    assert!(
        reopened.contains("The key is in the drawer.")
            && reopened.contains("don't have anything noted")
            && !reopened.contains("Zora")
            && reopened.contains("saved 0 facts and 1 events"),
        "{reopened}"
    );
}

#[test]
fn reading_selects_only_supported_activity_facts() {
    use lexi::answer::{Context, Mind, reply_to_turn};
    use lexicon_grammaticae::{Lexicon, Validator, init_patterns};
    let mut lex = Lexicon::new();
    lex.load_all();
    init_patterns(&mut lex);
    let v = Validator::new(&lex);
    let mut mind = Mind::new();
    let mut ctx = Context::new();
    let mut ask = |input| reply_to_turn(&mut ctx, &mut mind, &lex, &v, input);
    let answer = ask("Omar likes rowing. Maya likes hiking. Can you tell me what Omar likes?");
    assert!(answer.contains("Omar likes rowing."), "{answer}");
    assert!(!answer.contains("hiking"));
    let why = ask("How do you know?");
    assert!(why.contains("Omar likes rowing."), "{why}");
    let answer = ask("Omar likes rowing. Maya likes hiking. Who likes hiking?");
    assert!(answer.contains("Maya likes hiking."), "{answer}");
    let unclear = ask("Omar likes rowing. Maya likes hiking. Who likes it?");
    assert!(unclear.contains("More than one"), "{unclear}");
    assert_eq!(mind.memory().event_count(), 0);
}
