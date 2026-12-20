//! Sermo against Lingua, on the same rules and the same cases.
//!
//!     cargo run --release -p lexi --example compare_speakers                      # Sermo
//!     LEXI_SPEAKER=lingua cargo run --release -p lexi --example compare_speakers  # Lingua
//!
//! Two levels:
//!
//! * MODEL: the model's own reply as Lexi would speak it (`model_reply`: a
//!   plan written by the engine, or free text past every guard), on Lingua's
//!   own evaluation sets (experiments/sermo/lingua_eval.tsv, exported from
//!   experiments/lingua) and on Sermo's fresh held-out set
//!   (experiments/sermo/heldout.tsv, written before Sermo was trained).
//!   A plan case passes on the exact expected reply; a DECLINE case passes
//!   when the model says nothing; FREE cases are printed for judgement.
//! * LEXI: the whole of Lexi, fresh per case, on the same prompts: the reply
//!   the user would actually get, and whether the model wrote it.

use std::collections::BTreeMap;

use lexi::answer::{model_reply, reply_to_turn, Context, Mind};
use lexicon_grammaticae::{init_patterns, Lexicon, Validator};

fn cases(path: &str) -> Vec<(String, String, String, String)> {
    std::fs::read_to_string(path)
        .unwrap_or_else(|e| panic!("{path}: {e}"))
        .lines()
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .map(|l| {
            let c: Vec<&str> = l.split('\t').collect();
            match c.as_slice() {
                [set, ctx, prompt, expected] => (set.to_string(), ctx.to_string(), prompt.to_string(), expected.to_string()),
                [ctx, prompt, expected] => ("fresh-held".into(), ctx.to_string(), prompt.to_string(), expected.to_string()),
                _ => panic!("bad row {l:?}"),
            }
        })
        .collect()
}

fn same(a: &str, b: &str) -> bool {
    a.trim().eq_ignore_ascii_case(b.trim())
}

fn main() {
    let speaker = if std::env::var("LEXI_SPEAKER").is_ok_and(|v| v == "lingua") { "lingua" } else { "sermo" };
    let mut lex = Lexicon::new();
    lex.load_all();
    init_patterns(&mut lex);
    let v = Validator::new(&lex);
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../experiments/sermo/");
    let mut all = cases(&format!("{root}lingua_eval.tsv"));
    all.extend(cases(&format!("{root}heldout.tsv")));
    let mind = Mind::new();
    let mut score: BTreeMap<String, (usize, usize)> = BTreeMap::new();
    let mut lexi_by_model = 0;
    println!("speaker: {speaker}");
    for (set, context, prompt, expected) in &all {
        let previous = (!context.is_empty()).then_some(context.as_str());
        let started = std::time::Instant::now();
        let reply = model_reply(&mind, &v, previous, prompt);
        let ms = started.elapsed().as_millis();
        let entry = score.entry(set.clone()).or_default();
        let shown = reply.clone().unwrap_or_else(|| "(declines)".into());
        if let Some(goal) = expected.strip_prefix("FREE:") {
            println!("  FREE  [{set}] {prompt:?} -> {shown}   (goal: {goal}) {ms}ms");
            continue;
        }
        entry.1 += 1;
        let pass = if expected == "DECLINE" {
            reply.is_none()
        } else {
            reply.as_deref().is_some_and(|r| same(r, expected))
        };
        if pass {
            entry.0 += 1;
        } else {
            println!("  MISS  [{set}] {prompt:?} -> {shown}   (want {expected}) {ms}ms");
        }
        // The whole of Lexi, fresh, on the same turn (without the context
        // line: Lexi's own previous reply cannot be planted).
        let (mut ctx, mut m) = (Context::new(), Mind::new());
        let said = reply_to_turn(&mut ctx, &mut m, &lex, &v, prompt);
        let why = reply_to_turn(&mut ctx, &mut m, &lex, &v, "Why?");
        if why.contains("Sermo") || why.contains("Lingua") {
            lexi_by_model += 1;
        }
        if std::env::var("SHOW_LEXI").is_ok() {
            println!("  LEXI  {prompt:?} -> {said}");
        }
    }
    println!("\n== {speaker} ==");
    for (set, (ok, n)) in &score {
        println!("{set:<24} {ok:>3}/{n}");
    }
    println!("turns where Lexi spoke the model's reply: {lexi_by_model}/{}", all.len());
}
