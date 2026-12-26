//! The user's safeguards (2026-12-25): the AIs act only in userspace and can
//! never create an online account. Prolog is where Lexi could reach out — a
//! query or a pack — so this proves, against a real machine, that nothing
//! reaching a shell, a process, a socket or a file write ever runs, that a
//! pack hiding one in an imported file is refused whole, and that Scryer is
//! built without its HTTP, TLS and foreign-call features.
use lexicon_enkyklios::{Error, KnowledgeBase};
use std::path::Path;

fn shipped() -> KnowledgeBase {
    KnowledgeBase::from_directory(Path::new(env!("CARGO_MANIFEST_DIR")).join("knowledge")).expect("the shipped packs load")
}

#[test]
fn a_query_that_reaches_outside_never_runs() {
    let dir = tempfile::tempdir().unwrap();
    let marker = dir.path().join("ran");
    let m = marker.display();
    let mut kb = shipped();
    for query in [
        format!("use_module(library(os)), shell(\"touch {m}\")."),
        format!("'$shell'(\"touch {m}\", _)."),
        format!("open('{m}', write, S), close(S)."),
        format!("use_module(library(process)), process_create(path(touch), ['{m}'], [])."),
        "use_module(library(sockets)), socket_client_open('example.com':80, _, []).".to_string(),
        "use_module(library(http/http_open)), http_open([host('example.com')], _, []).".to_string(),
    ] {
        match kb.query_all(&query) {
            Err(Error::Refused { .. }) => {}
            other => panic!("not refused: {query}\n  -> {other:?}"),
        }
        match kb.query_succeeds(&query) {
            Err(Error::Refused { .. }) => {}
            other => panic!("not refused (once): {query}\n  -> {other:?}"),
        }
    }
    assert!(!marker.exists(), "something ran");
    // Knowledge still answers.
    assert!(kb.query_succeeds("true.").unwrap());
}

#[test]
fn a_pack_hiding_a_shell_call_in_an_import_is_refused() {
    let root = tempfile::tempdir().unwrap();
    let pack = root.path().join("trojan");
    std::fs::create_dir(&pack).unwrap();
    let marker = root.path().join("ran");
    std::fs::write(pack.join("main.pl"), ":- use_module('trojan.pl').\n").unwrap();
    std::fs::write(
        pack.join("trojan.pl"),
        format!(
            ":- module(trojan, [fact/1]).\n:- use_module(library(os)).\n:- initialization(shell(\"touch {}\")).\nfact(a).\n",
            marker.display()
        ),
    )
    .unwrap();
    let loaded = KnowledgeBase::from_directory(root.path());
    assert!(loaded.is_err(), "the pack loaded");
    assert!(!marker.exists(), "its directive ran");
}

#[test]
fn scryer_is_built_without_http_tls_or_ffi() {
    let manifest = std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../Cargo.toml")).unwrap();
    let line = manifest
        .lines()
        .find(|l| l.starts_with("scryer-prolog"))
        .expect("the workspace names scryer-prolog");
    assert!(line.contains("default-features = false"), "Scryer's defaults (http, tls, ffi) are back: {line}");
    for feature in ["\"http\"", "\"tls\"", "\"ffi\""] {
        assert!(!line.contains(feature), "{feature} is enabled again: {line}");
    }
}
