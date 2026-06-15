//! Lexi, conversational.
//!
//! A small chat REPL built on the `lexicon_grammaticae` library. It drives
//! Lexi's rule-based AI (`answer::reply`) over a real input loop: every line
//! becomes a turn, and Lexi answers questions, makes small talk, reflects
//! statements back, or critiques grammar.
//!
//! Run it with:
//!
//! ```text
//! cargo run --example lexi_chat
//! ```
//!
//! With the quarantined Burn grammaticality model loaded (train it first with
//! `cargo run --example ml_grammar --features ml`):
//!
//! ```text
//! cargo run --example lexi_chat --features ml
//! ```
//!
//! With `--features ml`, the learned model becomes an active conversational
//! voice: instead of Lexi's canned grammar feedback, it reacts to how well-formed
//! your sentence is *and how confident it is*, and it speaks up when its trained
//! ear disagrees with the rule engine. Without the feature, this example and Lexi
//! behave exactly as before — the ML code is compiled out entirely.

use std::io::{self, BufRead, Write};

use colored::*;
use lexicon_grammaticae::{answer, init_patterns, Lexicon, Validator};

// Pull in the sealed model code only when the `ml` feature is active; src/lib.rs
// is never touched. See src/ml/mod.rs for the quarantine contract.
#[cfg(feature = "ml")]
#[path = "../src/ml/mod.rs"]
mod ml;

// The neural sentence-skeleton generator (separate quarantined model).
#[cfg(feature = "ml")]
#[path = "../src/textgen/mod.rs"]
mod textgen;

fn main() {
    // Build the lexicon and grammar, then a validator over them.
    let mut lexicon = Lexicon::new();
    lexicon.load_all();
    init_patterns(&mut lexicon);
    let validator = Validator::new(&lexicon);

    // Load the trained grammaticality model if present (ml feature only).
    #[cfg(feature = "ml")]
    let grammar_model = {
        let model = ml::train::load(ml::MODEL_PATH, ml::features::FEATURE_DIM);
        match &model {
            Some(_) => println!("(grammar model loaded — it'll weigh in as we talk)\n"),
            None => println!(
                "(no grammar model yet — run: cargo run --example ml_grammar --features ml)\n"
            ),
        }
        model
    };

    // Load the neural text generator (skeleton model + lexicon realizer).
    #[cfg(feature = "ml")]
    let textgen = {
        let model = textgen::train::load(textgen::MODEL_PATH);
        match &model {
            Some(_) => println!("(text generator loaded — type :gen for a fresh sentence)\n"),
            None => println!(
                "(no text generator yet — run: cargo run --example textgen --features ml)\n"
            ),
        }
        model.map(|m| (m, textgen::realize::Realizer::from_lexicon(&lexicon)))
    };
    #[cfg(feature = "ml")]
    let mut rng = rand::thread_rng();

    println!("┌────────────────────────────────────────────────────┐");
    println!("│  Lexi — conversational grammar engine              │");
    println!("│  Ask a question, make small talk, or test a clause │");
    println!("│  Type 'quit' or Ctrl-D to leave.                   │");
    println!("└────────────────────────────────────────────────────┘");
    println!();

    let stdin = io::stdin();
    let mut stdout = io::stdout();
    let mut turn: usize = 0;

    loop {
        print!("{} ", "you  >".green().bold());
        let _ = stdout.flush();

        let mut line = String::new();
        match stdin.lock().read_line(&mut line) {
            Ok(0) => break, // EOF (Ctrl-D)
            Ok(_) => {}
            Err(_) => break,
        }
        let input = line.trim();
        if input.is_empty() {
            continue;
        }
        if matches!(input.to_lowercase().as_str(), "quit" | "exit" | ":quit" | ":q") {
            println!("{} {}", "lexi >".magenta().bold(), "Goodbye!".cyan().bold());
            break;
        }

        // `:gen` — have Lexi compose and speak a fresh, validated sentence.
        if matches!(input.to_lowercase().as_str(), ":gen" | "gen") {
            #[cfg(feature = "ml")]
            {
                let line = match textgen.as_ref() {
                    Some((model, realizer)) => match generate(model, realizer, &validator, &mut rng) {
                        Some(s) => format!("Here's one I composed: {s}"),
                        None => "I couldn't compose a clean one just now — ask again?".to_string(),
                    },
                    None => "I don't have a text-generation model loaded.".to_string(),
                };
                print_reply(&line);
            }
            #[cfg(not(feature = "ml"))]
            print_reply("Text generation needs the ml build: cargo run --example lexi_chat --features ml");
            continue;
        }
        turn += 1;

        // The rule-based conversational reply (small talk / knowledge / reflection
        // / grammar feedback) is always the backbone of the turn.
        let reply = answer::reply(&lexicon, &validator, input);

        // With the model loaded, let it take over the grammar-feedback voice and
        // chime in on disagreements; otherwise the rule reply stands alone.
        #[cfg(feature = "ml")]
        let reply = match grammar_model.as_ref() {
            Some(model) => model_voice(&validator, model, input, reply, turn),
            None => reply,
        };

        print_reply(&reply);
    }
}

/// Print a (possibly multi-line) reply with a "lexi >" prefix, indenting
/// continuation lines so multi-line facts stay readable.
fn print_reply(reply: &str) {
    let mut lines = reply.lines();
    if let Some(first) = lines.next() {
        println!("{} {}", "lexi >".magenta().bold(), first.cyan().bold());
        for line in lines {
            println!("       {}", line.cyan().bold());
        }
    }
    println!();
}

// ===========================================================================
// Model-as-conversational-voice (ml feature only)
// ===========================================================================

/// The canned grammar-feedback lines `answer::reply` falls back to when the turn
/// is neither small talk nor a knowledge query. When the rule engine produces one
/// of these, the model speaks in its place; anything else (a fact, a greeting, a
/// reflection) is real content we keep and only lightly annotate.
#[cfg(feature = "ml")]
const RULE_GRAMMAR_FEEDBACK: &[&str] = &[
    "That's a well-formed question.",
    "A valid exclamation!",
    "Noted — a valid statement.",
    "I follow, though some words are unfamiliar.",
    "Understood.",
    "Hmm — that doesn't parse as a grammatical sentence. Try rephrasing it?",
];

/// Blend the model into the turn: replace canned grammar feedback with a
/// confidence- and agreement-aware line, and append a brief aside to genuine
/// content when the model strongly disagrees with the rule verdict.
#[cfg(feature = "ml")]
fn model_voice(
    validator: &Validator,
    model: &ml::train::InferModel,
    input: &str,
    rule_reply: String,
    turn: usize,
) -> String {
    let feats = ml::features::encode(&validator.get_tags(input));
    let conf = ml::train::predict_proba(model, &[feats], ml::features::FEATURE_DIM)[0];
    let rule_valid = validator.is_valid(input);

    if RULE_GRAMMAR_FEEDBACK.iter().any(|c| *c == rule_reply) {
        // A grammar-feedback turn: let the model carry the response.
        grammar_voice(rule_valid, conf, turn)
    } else {
        // Real content (fact / small talk / reflection). Keep it, but let the
        // model murmur if its read of the sentence's form clashes with the rules.
        match aside(rule_valid, conf, input) {
            Some(note) => format!("{rule_reply}\n{note}"),
            None => rule_reply,
        }
    }
}

/// Round a probability to a whole-percent string.
#[cfg(feature = "ml")]
fn pct(conf: f32) -> String {
    format!("{:.0}%", (conf * 100.0).round())
}

/// Pick one of `opts` deterministically but with turn-to-turn variety, so
/// repeated verdicts don't read like a stuck record.
#[cfg(feature = "ml")]
fn rotate<'a>(opts: &[&'a str], turn: usize) -> &'a str {
    opts[turn % opts.len()]
}

/// The model's spoken grammar verdict, shaped by whether it agrees with the rule
/// engine and how confident it is. Always ends with an opening to keep talking.
#[cfg(feature = "ml")]
fn grammar_voice(rule_valid: bool, conf: f32, turn: usize) -> String {
    let model_valid = conf >= 0.5;
    let p = pct(conf);

    match (rule_valid, model_valid) {
        // Both agree it's grammatical.
        (true, true) if conf >= 0.85 => rotate(
            &[
                "That scans cleanly — well-formed and natural. What else is on your mind?",
                "Grammatical, and it reads smoothly to me. Tell me more.",
                "Yes — that holds together nicely. Go on.",
            ],
            turn,
        )
        .to_string(),
        (true, true) => format!(
            "That works as a sentence, though it's a touch unusual to my ear ({p} sure it's well-formed). Care to expand on it?"
        ),

        // Both agree it's not grammatical.
        (false, false) => rotate(
            &[
                "That doesn't quite hold together as a sentence, and my trained ear agrees. Want to rephrase it?",
                "I'm not parsing that as well-formed — and my model is doubtful too. Try reordering the words?",
            ],
            turn,
        )
        .to_string(),

        // Rules accept it; the model is unconvinced.
        (true, false) => format!(
            "The rules accept that, but my trained ear hesitates — only {p} sure it's grammatical. It's phrased unusually; did you mean it that way?"
        ),

        // Rules reject it; the model thinks it sounds fine.
        (false, true) => format!(
            "Strictly it doesn't parse for me, yet it sounds plausible — my trained ear is {p} on it being well-formed. Maybe it's a construction my rules don't cover. Rephrase and I'll look again?"
        ),
    }
}

/// Compose a fresh sentence: sample a clause skeleton, realize it with lexicon
/// words, and keep the first the Validator certifies grammatical.
#[cfg(feature = "ml")]
fn generate<R: rand::Rng>(
    model: &textgen::train::InferModel,
    realizer: &textgen::realize::Realizer,
    validator: &Validator,
    rng: &mut R,
) -> Option<String> {
    for _ in 0..400 {
        let skel = textgen::train::sample(model, rng, 1.0, 14);
        if !is_clause(&skel) {
            continue;
        }
        for _ in 0..6 {
            let words = realizer.realize(&skel, rng);
            let sentence = words.join(" ");
            if validator.is_valid(&sentence) {
                return Some(capitalize(&sentence));
            }
        }
    }
    None
}

/// A clause has a subject before a finite verb.
#[cfg(feature = "ml")]
fn is_clause(skel: &[lexicon_grammaticae::WordType]) -> bool {
    use lexicon_grammaticae::WordType::*;
    let subj = skel.iter().position(|t| matches!(t, NounSg | NounPl | PronounSubj | PronounSg3));
    let verb = skel.iter().position(|t| matches!(t, VerbSg | VerbPl | VerbPast | VerbBe));
    matches!((subj, verb), (Some(s), Some(v)) if s < v)
}

/// Capitalize the first letter and add a period.
#[cfg(feature = "ml")]
fn capitalize(s: &str) -> String {
    let mut c = s.chars();
    match c.next() {
        Some(f) => f.to_uppercase().collect::<String>() + c.as_str() + ".",
        None => s.to_string(),
    }
}

/// A short dimmed aside for content turns, only when the model's read of the
/// form strongly contradicts the rule verdict (and the input is a real clause,
/// not a one-word greeting). Returns None to stay quiet.
#[cfg(feature = "ml")]
fn aside(rule_valid: bool, conf: f32, input: &str) -> Option<String> {
    if input.split_whitespace().count() < 3 {
        return None;
    }
    let note = if rule_valid && conf < 0.2 {
        format!("[aside: that phrasing reads oddly to my trained ear — {} grammatical]", pct(conf))
    } else if !rule_valid && conf > 0.8 {
        format!("[aside: odd — my trained ear actually finds that well-formed, {}]", pct(conf))
    } else {
        return None;
    };
    Some(note.dimmed().to_string())
}
