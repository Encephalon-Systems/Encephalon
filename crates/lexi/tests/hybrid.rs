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
