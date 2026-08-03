//! `lexi_bert` — an interactive chat where a language model and a grammar
//! engine work on each other in the open.
//!
//!   cargo run --release -p lexi_bert
//!
//! Every turn shows both halves of the experiment rather than hiding them
//! behind a reply:
//!
//!   * what the ENGINE makes of what you typed — verdict, reasons, and the
//!     sense checker's misgivings where it has any;
//!   * what the MODEL makes of it, and whether the two agree;
//!   * a reply the model PROPOSED and the engine ACCEPTED, with the count of
//!     proposals the engine threw away first.
//!
//! That last number is the point. A generative model with no grammar produces
//! fluent nonsense; a grammar with no model produces nothing. The rejects are
//! the honest measure of how well the two get on, and hiding them would make
//! this a chatbot demo rather than an experiment.

use colored::*;
use lexi_bert::{
    agreement::Agreement, generator::Generator, judge, model, store, store::Conversation,
    grounding, recall, tinyllama::TinyLlama, Run,
};
use lexicon_grammaticae::{Validator, WordNet};
use rand::SeedableRng;
use std::io::{self, BufRead, Write};

const MAX_PROPOSALS: usize = 40;

fn main() {
    println!("{}", "loading the engine…".dimmed());
    let lexicon = lexi_bert::engine();
    let validator = Validator::new(&lexicon);
    // TinyLlama does BOTH jobs when present: it scores what you type and it
    // speaks. The skeleton generator stays as the fallback speaker, because it
    // needs no download — but it produces grammatical sentences that mean
    // nothing, and the banner says so rather than letting them pass for a reply.
    let weights = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("weights/tinyllama");
    let llama = TinyLlama::load(&weights).ok();
    let (scorer, scorer_note) = model::load_default(&lexicon);
    let generator = Generator::load(&lexicon);
    let mut rng = rand::rngs::StdRng::from_entropy();

    println!();
    println!("┌──────────────────────────────────────────────────────────┐");
    println!("│  lexi_bert — a model and a grammar engine, out loud      │");
    println!("│  every turn: engine verdict · model verdict · a reply    │");
    println!("│  :stats · :save · :forget · quit                         │");
    println!("└──────────────────────────────────────────────────────────┘");
    println!("  scorer:    {}", scorer_note.dimmed());
    match (&llama, &generator) {
        (Some(_), _) => println!(
            "  speaker:   {}",
            "TinyLlama generates, the engine validates".dimmed()
        ),
        (None, Ok(_)) => println!(
            "  speaker:   {}",
            "skeleton model — GRAMMATICAL BUT MEANINGLESS (no TinyLlama weights)".yellow()
        ),
        (None, Err(e)) => println!("  speaker:   {}", format!("{e} — replies disabled").yellow()),
    }
    println!();

    let stdin = io::stdin();
    let mut stdout = io::stdout();
    let mut tally = Agreement::default();
    let mut turns: Vec<String> = Vec::new();
    let mut seed: u64 = 1;
    // The taxonomy is what lets a claim be TESTED rather than trusted.
    let wordnet = WordNet::new();

    // What the model remembers between runs. It is stateless — every reply is
    // a fresh forward pass — so "memory" is the transcript replayed into the
    // prompt. Without it, it forgets your name the moment you stop typing.
    let memory_path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("runs/memory.postcard");
    let mut memory = match store::load_conversation(&memory_path) {
        Ok(c) => c,
        Err(e) => {
            println!("  {}", format!("(couldn't read memory: {e} — starting fresh)").yellow());
            Conversation::default()
        }
    };
    if !memory.is_empty() {
        let known = recall::facts(&memory);
        println!(
            "  memory:    {}",
            format!(
                "{} exchange(s), {} fact(s) remembered from last time",
                memory.len(),
                known.len()
            )
            .dimmed()
        );
        for f in &known {
            println!("             {}", f.statement.dimmed());
        }
    }

    loop {
        print!("{} ", "you  >".green().bold());
        let _ = stdout.flush();
        let mut line = String::new();
        match stdin.lock().read_line(&mut line) {
            Ok(0) | Err(_) => break,
            Ok(_) => {}
        }
        let input = line.trim();
        if input.is_empty() {
            continue;
        }
        if matches!(input.to_lowercase().as_str(), "quit" | "exit" | ":quit" | ":q") {
            break;
        }
        if input == ":stats" {
            report(&tally);
            continue;
        }
        if input == ":save" {
            save(&tally, &turns, scorer.name());
            save_memory(&memory, &memory_path);
            continue;
        }
        if input == ":forget" {
            memory = Conversation::default();
            save_memory(&memory, &memory_path);
            println!("  {}", "memory cleared".dimmed());
            println!();
            continue;
        }

        turns.push(input.to_string());

        // ---- what the ENGINE makes of it ---------------------------------
        let v = judge(&validator, input);
        let verdict = if v.valid { "grammatical".green() } else { "rejected".red() };
        println!("  {} {}", "engine:".bold(), verdict);
        for issue in v.issues.iter().take(2) {
            println!("      {} {}", "·".dimmed(), issue.yellow());
        }
        for note in v.notes.iter().take(2) {
            println!("      {} {}", "·".dimmed(), note.dimmed());
        }

        // ---- what the MODEL makes of it ----------------------------------
        let score = scorer.score_sentence(input);
        let model_valid = scorer.accepts(input);
        let agree = model_valid == v.valid;
        println!(
            "  {} {:.4} ({}) — {}",
            "model: ".bold(),
            score,
            if model_valid { "accepts" } else { "rejects" },
            if agree { "agrees".green() } else { "DISAGREES".yellow() }
        );
        record(&mut tally, input, v.valid, model_valid, score, v.issues);

        // ---- a reply the model proposed and the engine judged -------------
        if let Some(llama) = &llama {
            // Generation is the slow part on CPU, so retry only a couple of
            // times. The engine's verdict is REPORTED either way rather than
            // used to suppress the reply: a small model saying something
            // meaningful but imperfectly formed is more useful than silence,
            // and hiding the verdict would waste the measurement.
            // What is this question ABOUT? If the taxonomy recognises the
            // topic it can check the answer; if not it says nothing rather
            // than guessing.
            let topic = grounding::topic_category(&wordnet, input);

            let mut said: Option<(String, bool, Vec<grounding::Contradiction>, usize)> = None;
            for attempt in 1..=3 {
                seed = seed.wrapping_add(1);
                // Draw the prompt history from persisted memory, so the model
                // picks up where the LAST session left off, not just this one.
                // Translate the Postcard store into stated facts, not just
                // replayed turns — the transcript alone did not make the model
                // recall a name it had literally been told.
                let known = recall::as_prompt_block(&recall::facts(&memory));
                match llama.reply_with_facts(&memory.recent(4), input, &known, seed) {
                    Ok(reply) if !reply.trim().is_empty() => {
                        let grammatical = validator.is_valid(&reply);
                        let wrong = topic
                            .as_deref()
                            .map(|c| grounding::contradictions(&wordnet, &reply, c))
                            .unwrap_or_default();
                        let clean = grammatical && wrong.is_empty();
                        said = Some((reply, grammatical, wrong, attempt));
                        // Retry on a FALSE CLAIM as well as bad grammar. This is
                        // the anti-hallucination lever that actually works —
                        // temperature only makes the model repeat itself.
                        if clean {
                            break;
                        }
                    }
                    Ok(_) => {}
                    Err(e) => {
                        println!("  {}", format!("generation failed: {e}").yellow());
                        break;
                    }
                }
            }
            match said {
                Some((reply, grammatical, wrong, attempts)) => {
                    println!("  {} {}", "lexi_bert >".cyan().bold(), reply);
                    let verdict = if grammatical {
                        "the engine accepts this reply".green()
                    } else {
                        "the engine REJECTS its own speaker's reply".yellow()
                    };
                    println!("      {} {}", verdict, format!("({attempts} attempt(s))").dimmed());
                    // REPORT the contradiction rather than suppressing the
                    // reply: the disagreement is the measurement, and hiding it
                    // would make this a chatbot instead of an experiment.
                    for c in &wrong {
                        println!("      {} {}", "false claim:".red(), c.to_string().yellow());
                    }
                    memory.remember(input, &reply);
                }
                None => println!("  {} {}", "lexi_bert >".cyan().bold(), "(nothing generated)".yellow()),
            }
            println!();
        } else if let Ok(g) = &generator {
            let p = g.reply_about(&validator, &mut rng, input, MAX_PROPOSALS);
            match &p.sentence {
                Some(s) => {
                    println!("  {} {}", "lexi_bert >".cyan().bold(), s);
                    println!(
                        "      {}",
                        format!(
                            "{} proposal(s), {} rejected — grammatical, but not a reply",
                            p.attempts,
                            p.rejected.len()
                        )
                        .dimmed()
                    );
                }
                None => println!(
                    "  {} {}",
                    "lexi_bert >".cyan().bold(),
                    format!("(nothing survived {} proposals)", p.attempts).yellow()
                ),
            }
            println!();
        } else {
            println!();
        }
    }

    report(&tally);
    // Save on the way out, so a session is remembered without having to ask.
    save_memory(&memory, &memory_path);
    println!("{}", "  bye.".dimmed());
}

fn record(
    tally: &mut Agreement,
    sentence: &str,
    engine_valid: bool,
    model_valid: bool,
    score: f32,
    issues: Vec<String>,
) {
    // Agreement's fields are public precisely so a live session can accumulate
    // into it without a second bookkeeping type.
    match (engine_valid, model_valid) {
        (true, true) => tally.both_accept += 1,
        (false, false) => tally.both_reject += 1,
        (false, true) => tally.model_over_accepts += 1,
        (true, false) => tally.model_over_rejects += 1,
    }
    if engine_valid != model_valid {
        tally.disagreements.push(lexi_bert::Disagreement {
            sentence: sentence.to_string(),
            engine_valid,
            model_valid,
            model_score: score,
            engine_issues: issues,
        });
    }
}

fn report(tally: &Agreement) {
    if tally.total() == 0 {
        println!("  {}", "nothing measured yet".dimmed());
        return;
    }
    let pct = |v: Option<f64>| v.map(|x| format!("{:.0}%", x * 100.0)).unwrap_or("n/a".into());
    println!();
    println!("  {}", "── this session ──".bold());
    println!(
        "  {} turns · agreement {} · recall {} · specificity {}",
        tally.total(),
        pct(tally.accuracy()),
        pct(tally.recall()),
        pct(tally.specificity())
    );
    for d in tally.disagreements.iter().rev().take(3) {
        let who = if d.model_valid { "model accepted, engine rejected" } else { "model rejected, engine accepted" };
        println!("      {} {:<34} {}", "·".dimmed(), d.sentence, who.dimmed());
    }
    println!();
}

fn save_memory(memory: &Conversation, path: &std::path::Path) {
    match store::save_conversation(memory, path) {
        Ok(()) => println!(
            "  {}",
            format!("{} exchange(s) remembered", memory.len()).dimmed()
        ),
        Err(e) => println!("  {}", format!("could not save memory: {e}").yellow()),
    }
}

fn save(tally: &Agreement, turns: &[String], model_name: &str) {
    let run = Run {
        model: model_name.to_string(),
        note: format!("interactive session, {} turns", turns.len()),
        agreement: Some(tally.clone()),
        masked: vec![],
    };
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("runs/session.postcard");
    match store::save(&run, &path) {
        Ok(()) => println!("  {}", format!("saved to {}", path.display()).dimmed()),
        Err(e) => println!("  {}", format!("could not save: {e}").yellow()),
    }
    println!();
}
