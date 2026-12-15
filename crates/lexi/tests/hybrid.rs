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
        "I like skating.\nWhy do I like skating?\n:lingua I enjoy baking.",
    );
    let next = chat(
        &file,
        "Because it gives me time to think.\nWhy do I like baking?\nWhy do I like skating?",
    );
    std::fs::remove_dir_all(dir).unwrap();
    #[cfg(feature = "lingua")]
    assert!(first.contains("What do you enjoy about baking?"), "{first}");
    #[cfg(not(feature = "lingua"))]
    assert!(first.contains("What do you like about baking?"), "{first}");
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
