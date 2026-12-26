//! The user's safeguards (2026-12-25): Lexi acts only in userspace and can
//! never create an online account. The walls stand outside the models, so
//! this checks what Lexi is BUILT from, not what it says: no source of Lexi
//! or of anything it links (the engine and the lexicon_* crates) opens a
//! socket or starts a program, and no network client is in its dependency
//! tree. A new one fails here first, and must be a decision, not an accident.
use std::path::{Path, PathBuf};

const FORBIDDEN: &[&str] = &[
    "std::net", "TcpStream", "TcpListener", "UdpSocket", "UnixStream", "process::Command",
    "Command::new", "reqwest", "ureq::", "hyper::", "libc::system", "libc::exec",
];

fn sources(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            sources(&path, out);
        } else if path.extension().is_some_and(|e| e == "rs") {
            out.push(path);
        }
    }
}

#[test]
fn nothing_lexi_runs_can_reach_the_network_or_start_a_program() {
    let crates = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let mut files = Vec::new();
    for entry in std::fs::read_dir(&crates).unwrap() {
        let name = entry.unwrap().file_name().into_string().unwrap();
        // lexi_test is the harness, never linked into Lexi.
        if name == "lexi" || name == "lexicon-grammaticae" || name.starts_with("lexicon_") {
            let src = crates.join(&name).join("src");
            if src.is_dir() {
                sources(&src, &mut files);
            }
        }
    }
    assert!(files.len() > 100, "found only {} sources", files.len());
    let mut found = Vec::new();
    for file in &files {
        let text = std::fs::read_to_string(file).unwrap();
        for (n, line) in text.lines().enumerate() {
            let code = line.split("//").next().unwrap_or("");
            for f in FORBIDDEN {
                if code.contains(f) {
                    found.push(format!("{}:{}: {f}", file.display(), n + 1));
                }
            }
        }
    }
    assert!(found.is_empty(), "reaches outside:\n{}", found.join("\n"));
}

#[test]
fn no_network_client_is_linked() {
    let lock = std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../Cargo.lock")).unwrap();
    let output = std::process::Command::new(env!("CARGO"))
        .args(["tree", "-q", "-p", "lexi", "-e", "normal", "--prefix", "none", "--offline"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output();
    // The tree when cargo can give it; otherwise the lock file, coarser.
    let tree = match output {
        Ok(o) if o.status.success() => String::from_utf8_lossy(&o.stdout).into_owned(),
        _ => lock,
    };
    for client in ["reqwest ", "warp ", "native-tls ", "libffi ", "hyper ", "ureq ", "curl "] {
        assert!(!tree.lines().any(|l| l.starts_with(client)), "{} is linked into Lexi", client.trim());
    }
}
