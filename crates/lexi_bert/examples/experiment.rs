// The experiment: a language model against Lexicon Grammaticae, both ways.
//
//   cargo run --release -p lexi_bert --example experiment
//
// Arm 1 (model -> engine) scores the model on sentences the ENGINE has already
// labelled, and prints every disagreement. Arm 2 (engine -> model) gives the
// model a masked slot and checks whether its favourite filler survives the
// engine's verdict.
//
// The run is written to Postcard so a later run can be compared with it rather
// than remembered.

use std::path::PathBuf;

use colored::*;
use lexi_bert::{agreement, masked, model, store, Run};
use lexicon_grammaticae::Validator;

/// Sentences the engine's own negative ratchet labels by hand. Using its
/// ground truth rather than inventing new labels keeps the comparison honest.
const LABELLED: &[(&str, bool)] = &[
    ("The dog barked.", true),
    ("The cat slept on the mat.", true),
    ("She wants to go home.", true),
    ("He did not eat the bread.", true),
    ("Because the cat slept, the dog barked.", true),
    ("What does it take?", true),
    ("The child hit the ball.", true),
    // ...and the ungrammatical half.
    ("The dog eat the bone.", false),
    ("The cats is hungry.", false),
    ("Him went to the store.", false),
    ("She wants to goes home.", false),
    ("They was walking slowly.", false),
    ("What are I?", false),
    ("I have saw that movie.", false),
];

fn main() {
    let lexicon = lexi_bert::engine();
    let validator = Validator::new(&lexicon);
    let (model, note) = model::load_default(&lexicon);

    println!("{}", "═══ lexi_bert ═══".cyan().bold());
    println!("  {note}\n");

    // ---- Arm 1: does the model agree with the engine? --------------------
    println!("{}", "Arm 1 — model vs engine, on hand-labelled sentences".bold());
    let sentences: Vec<String> = LABELLED.iter().map(|(s, _)| s.to_string()).collect();
    let a = agreement::compare(model.as_ref(), &validator, &sentences);

    // The engine's own labels are the reference; check it against the human
    // labels first, or a disagreement cannot be attributed.
    let engine_wrong: Vec<&str> = LABELLED
        .iter()
        .filter(|(s, want)| lexi_bert::judge(&validator, s).valid != *want)
        .map(|(s, _)| *s)
        .collect();
    if engine_wrong.is_empty() {
        println!("  {}", "engine matches all human labels".green());
    } else {
        println!("  {} {:?}", "engine disagrees with the human labels on:".yellow(), engine_wrong);
    }

    let pct = |v: Option<f64>| v.map(|x| format!("{:.0}%", x * 100.0)).unwrap_or("n/a".into());
    println!(
        "  agreement {}   recall {}   specificity {}   ({} cases)",
        pct(a.accuracy()),
        pct(a.recall()),
        pct(a.specificity()),
        a.total()
    );
    if a.disagreements.is_empty() {
        println!("  {}", "no disagreements".dimmed());
    } else {
        for d in &a.disagreements {
            let who = if d.model_valid { "model accepts, engine rejects" } else { "model rejects, engine accepts" };
            println!("    {} {:<38} {}", "·".dimmed(), d.sentence, who.yellow());
        }
    }

    // ---- Arm 2: can the engine correct the model? ------------------------
    println!("\n{}", "Arm 2 — masked slot, model's ranking vs the engine's verdict".bold());
    let trials: &[(&str, &str, &[&str])] = &[
        ("The dog", ".", &["barked", "bark", "barks", "barking"]),
        ("The dogs", ".", &["bark", "barks", "barked", "barking"]),
        ("She", "to school.", &["went", "go", "goes", "going"]),
        ("The child", "the ball.", &["hit", "hits", "hitting", "hitted"]),
    ];
    let mut runs = Vec::new();
    for (prefix, suffix, cands) in trials {
        let cands: Vec<String> = cands.iter().map(|s| s.to_string()).collect();
        let t = masked::trial(model.as_ref(), &validator, prefix, suffix, &cands);
        let top = t.model_top();
        let verdict = match t.top_is_grammatical() {
            Some(true) => "model's pick is grammatical".green(),
            Some(false) => "model's pick is REJECTED by the engine".red(),
            None => "no candidates".dimmed(),
        };
        println!(
            "  {} ___ {}   top={:<9} {}",
            prefix,
            suffix,
            top.map(|v| v.filler.as_str()).unwrap_or("-"),
            verdict
        );
        let ok: Vec<&str> = t.grammatical().iter().map(|v| v.filler.as_str()).collect();
        println!("      engine accepts: {}", if ok.is_empty() { "(none)".to_string() } else { ok.join(", ") });
        runs.push(t);
    }

    // ---- Persist -----------------------------------------------------------
    let run = Run {
        model: model.name().to_string(),
        note: "default experiment".into(),
        agreement: Some(a),
        masked: runs,
    };
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("runs/latest.postcard");
    match store::save(&run, &path) {
        Ok(()) => println!("\n  {}", format!("run saved to {}", path.display()).dimmed()),
        Err(e) => println!("\n  {}", format!("could not save run: {e}").yellow()),
    }
}
