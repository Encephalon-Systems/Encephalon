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
    gguf::GgufModel, grounding, model::LanguageModel as _, models, recall,
    safetensors::SafetensorsModel, tools, Run,
};
use lexicon_grammaticae::{Validator, WordNet};
use rand::SeedableRng;
use std::io::{self, BufRead, Write};

const MAX_PROPOSALS: usize = 40;

fn main() {
    println!("{}", "loading the engine…".dimmed());
    let lexicon = lexi_bert::engine();
    let validator = Validator::new(&lexicon);
    // Which model? Weights are a gitignored download, so what this checkout can
    // run is a question about the filesystem. Ask it, then let the user choose.
    let weights_root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("weights");
    let available = models::discover(&weights_root);
    let chosen = choose_model(&available);
    let llama = chosen.as_ref().and_then(|d| match Speaker::load(d) {
        Ok(m) => Some(m),
        Err(e) => {
            println!("  {}", format!("could not load {}: {e}", d.name).yellow());
            None
        }
    });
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
        (Some(m), _) => println!(
            "  speaker:   {}",
            format!("{} generates, the engine validates", m.name()).dimmed()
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
            save(&tally, &turns, llama.as_ref().map(|m| m.name()).unwrap_or(scorer.name()));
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
        // The SELECTED model scores as well as speaks, when one was chosen —
        // reporting one model's verdict beside another's reply would make the
        // agreement column meaningless.
        let (score, model_valid) = match &llama {
            Some(m) => (m.score_sentence(input), m.accepts(input)),
            None => (scorer.score_sentence(input), scorer.accepts(input)),
        };
        let agree = model_valid == v.valid;
        println!(
            "  {} {:.4} ({}) — {}",
            "model: ".bold(),
            score,
            if model_valid { "accepts" } else { "rejects" },
            if agree { "agrees".green() } else { "DISAGREES".yellow() }
        );
        record(&mut tally, input, v.valid, model_valid, score, v.issues);

        // ---- what the ENGINE can answer ITSELF -----------------------------
        // Consulted AFTER scoring, never before, so using the engine as a tool
        // cannot remove a turn from the agreement tally this crate exists to
        // measure. A computed answer ends the turn; a looked-up one is handed
        // to the model below as a fact.
        let consulted = tools::consult(&lexicon, input);
        if let Some(c) = &consulted {
            if c.is_final() {
                println!("  {} {}", "lexi_bert >".cyan().bold(), c.answer);
                println!(
                    "      {}",
                    "the engine computed this exactly — no model was asked".dimmed()
                );
                memory.remember(input, &c.answer);
                println!();
                continue;
            }
        }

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
            // A looked-up answer is TRUE but wants phrasing, so it goes in the
            // prompt rather than on the screen. Announced, because a reply that
            // is suddenly well-informed should say where that came from.
            let reference = consulted.as_ref().map(|c| c.as_prompt_block()).unwrap_or_default();
            if !reference.is_empty() {
                println!("      {}", "the engine supplied a definition to answer from".dimmed());
            }

            let mut said: Option<(String, bool, Vec<grounding::Contradiction>, usize)> = None;
            for attempt in 1..=3 {
                seed = seed.wrapping_add(1);
                // Draw the prompt history from persisted memory, so the model
                // picks up where the LAST session left off, not just this one.
                // Translate the Postcard store into stated facts, not just
                // replayed turns — the transcript alone did not make the model
                // recall a name it had literally been told.
                let known = recall::as_prompt_block(&recall::facts(&memory)) + &reference;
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

/// Whichever decoder backend was selected.
///
/// An enum rather than a trait object because replying takes conversation
/// history and persisted facts, which is more than the [`LanguageModel`] trait
/// carries — and widening that trait for two implementations would make every
/// future backend implement chat whether or not it can generate.
enum Speaker {
    Gguf(GgufModel),
    Safetensors(SafetensorsModel),
    /// llama.cpp on the GPU. Measured 7.5x over CPU on an RX 7600 XT.
    #[cfg(feature = "vulkan")]
    Vulkan(lexi_bert::vulkan::VulkanModel),
}

impl Speaker {
    fn load(d: &models::Discovered) -> Result<Self, String> {
        match d.format {
            // Prefer the GPU for GGUF when it was compiled in, but fall BACK to
            // candle rather than failing: a machine with the feature enabled and
            // no working Vulkan runtime should still get a working chatbot.
            #[cfg(feature = "vulkan")]
            models::Format::Gguf => match lexi_bert::vulkan::VulkanModel::load(&d.dir) {
                Ok(m) => Ok(Speaker::Vulkan(m)),
                Err(e) => {
                    println!("  {}", format!("Vulkan unavailable ({e}) — using the CPU").yellow());
                    GgufModel::load(&d.dir).map(Speaker::Gguf)
                }
            },
            #[cfg(not(feature = "vulkan"))]
            models::Format::Gguf => GgufModel::load(&d.dir).map(Speaker::Gguf),
            models::Format::Safetensors => {
                SafetensorsModel::load(&d.dir).map(Speaker::Safetensors)
            }
        }
    }

    fn name(&self) -> &str {
        match self {
            Speaker::Gguf(m) => m.name(),
            Speaker::Safetensors(m) => m.name(),
            #[cfg(feature = "vulkan")]
            Speaker::Vulkan(m) => m.name(),
        }
    }

    fn reply_with_facts(
        &self,
        history: &[(String, String)],
        user: &str,
        facts: &str,
        seed: u64,
    ) -> Result<String, String> {
        match self {
            Speaker::Gguf(m) => m.reply_with_facts(history, user, facts, seed),
            Speaker::Safetensors(m) => m.reply_with_facts(history, user, facts, seed),
            #[cfg(feature = "vulkan")]
            Speaker::Vulkan(m) => m.reply_with_facts(history, user, facts, seed),
        }
    }

    fn score_sentence(&self, s: &str) -> f32 {
        match self {
            Speaker::Gguf(m) => m.score_sentence(s),
            Speaker::Safetensors(m) => m.score_sentence(s),
            #[cfg(feature = "vulkan")]
            Speaker::Vulkan(m) => m.score_sentence(s),
        }
    }

    fn accepts(&self, s: &str) -> bool {
        match self {
            Speaker::Gguf(m) => m.accepts(s),
            Speaker::Safetensors(m) => m.accepts(s),
            #[cfg(feature = "vulkan")]
            Speaker::Vulkan(m) => m.accepts(s),
        }
    }
}

/// Pick a model at start-up.
///
/// Three ways in, in order: an explicit `--model <name>` argument, an
/// interactive menu, and — when stdin is not a terminal — the first usable
/// model automatically. That last case is not a nicety: this REPL is driven by
/// piped input in tests and scripts, and a menu that blocks on a tty that is
/// not there would hang them forever.
///
/// Unusable models are SHOWN with their reason rather than filtered out.
/// "my download is missing from the menu" is a worse failure than "your
/// download is the wrong format".
fn choose_model(available: &[models::Discovered]) -> Option<models::Discovered> {
    use std::io::IsTerminal;

    if available.is_empty() {
        println!("  {}", "no models in weights/ — see the README for what to download".yellow());
        return None;
    }

    // --model <name> wins outright.
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        if a == "--model" {
            let want = args.next().unwrap_or_default();
            return match available.iter().find(|d| d.name == want) {
                Some(d) if d.usable() => Some(d.clone()),
                Some(d) => {
                    println!("  {}", format!("{}: {}", d.name, d.blocker.clone().unwrap_or_default()).yellow());
                    None
                }
                None => {
                    println!("  {}", format!("no model called {want:?} in weights/").yellow());
                    None
                }
            };
        }
    }

    println!("{}", "  models found in weights/:".bold());
    for (i, d) in available.iter().enumerate() {
        match &d.blocker {
            None => println!(
                "    {}) {:<12} {:>8}  {}",
                i + 1,
                d.name,
                d.size(),
                d.format.label().dimmed()
            ),
            Some(why) => println!(
                "    {}  {:<12} {:>8}  {}",
                "-".dimmed(),
                d.name.dimmed(),
                d.size().dimmed(),
                why.yellow()
            ),
        }
    }
    let first_usable = available.iter().find(|d| d.usable()).cloned();

    if !std::io::stdin().is_terminal() {
        if let Some(d) = &first_usable {
            println!("  {}", format!("(not a terminal — using {})", d.name).dimmed());
        }
        return first_usable;
    }

    let Some(default) = first_usable.clone() else {
        println!("  {}", "none of these can be loaded".yellow());
        return None;
    };
    print!("  select [{}] (0 for none): ", default.name);
    let _ = std::io::stdout().flush();
    let mut line = String::new();
    if std::io::stdin().read_line(&mut line).is_err() {
        return Some(default);
    }
    let pick = line.trim();
    if pick.is_empty() {
        return Some(default);
    }
    if pick == "0" {
        println!("  {}", "no language model — the engine's own nets only".dimmed());
        return None;
    }
    match pick.parse::<usize>().ok().and_then(|n| available.get(n.wrapping_sub(1))) {
        Some(d) if d.usable() => Some(d.clone()),
        Some(d) => {
            println!("  {}", format!("{}: {}", d.name, d.blocker.clone().unwrap_or_default()).yellow());
            Some(default)
        }
        None => Some(default),
    }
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
