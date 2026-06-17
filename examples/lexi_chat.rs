//! Lexi, conversational — wired to all three quarantined models.
//!
//! A chat REPL on top of the `lexicon_grammaticae` library. Lexi's rule-based AI
//! (`answer::reply`) is always the backbone — it answers questions, makes small
//! talk, reflects statements, and critiques grammar. With `--features ml`, the
//! three sealed Burn models join the conversation, each in its natural role:
//!
//!   * convo   (src/convo/)   — UNDERSTANDS each turn, classifying its dialogue
//!                              act. When the rules don't recognise a turn but
//!                              convo confidently reads a social move (a greeting,
//!                              thanks, a farewell, ...), Lexi answers that move
//!                              instead of falling back to canned grammar
//!                              feedback. Its read is shown as a dim aside.
//!   * ml      (src/ml/)      — JUDGES grammaticality, and becomes Lexi's grammar
//!                              voice: confidence- and agreement-aware feedback.
//!   * textgen (src/textgen/) — GENERATES a fresh, validated sentence on `:gen`.
//!
//! Run rule-only:        cargo run --example lexi_chat
//! Run with the models:  cargo run --example lexi_chat --features ml
//!   (train them first:  cargo run --example convo      --features ml
//!                       cargo run --example ml_grammar --features ml
//!                       cargo run --example textgen    --features ml)
//!
//! Without the feature the ML code is compiled out entirely and Lexi behaves
//! exactly as the rule engine alone.

use std::io::{self, BufRead, Write};

use colored::*;
use lexicon_grammaticae::{answer, init_patterns, Lexicon, Validator};
#[cfg(feature = "ml")]
use lexicon_grammaticae::lexicon::semantics::CoherenceChecker;

// Pull in the sealed model code only when the `ml` feature is active; src/lib.rs
// is never touched. See each module's mod.rs for the quarantine contract.
#[cfg(feature = "ml")]
#[path = "../src/ml/mod.rs"]
mod ml;
#[cfg(feature = "ml")]
#[path = "../src/textgen/mod.rs"]
mod textgen;
#[cfg(feature = "ml")]
#[path = "../src/convo/mod.rs"]
mod convo;

#[cfg(feature = "ml")]
use convo::guard::Understanding;

fn main() {
    // Build the lexicon and grammar, then a validator over them.
    let mut lexicon = Lexicon::new();
    lexicon.load_all();
    init_patterns(&mut lexicon);
    let validator = Validator::new(&lexicon);

    // ---- load the three trained models (ml feature only) ----

    // convo: the conversational-understanding (dialogue-act) classifier.
    #[cfg(feature = "ml")]
    let convo_model = {
        let model = convo::train::load(convo::MODEL_PATH, convo::features::FEATURE_DIM);
        match &model {
            Some(_) => println!("(understanding model loaded — I'll read each turn's intent)"),
            None => println!(
                "(no understanding model yet — run: cargo run --example convo --features ml)"
            ),
        }
        model
    };

    // ml: the grammaticality classifier (Lexi's grammar voice).
    #[cfg(feature = "ml")]
    let grammar_model = {
        let model = ml::train::load(ml::MODEL_PATH, ml::features::FEATURE_DIM);
        match &model {
            Some(_) => println!("(grammar model loaded — it'll weigh in as we talk)"),
            None => println!(
                "(no grammar model yet — run: cargo run --example ml_grammar --features ml)"
            ),
        }
        model
    };

    // textgen: the neural sentence generator (skeleton model + lexicon realizer).
    #[cfg(feature = "ml")]
    let textgen = {
        let model = textgen::train::load(textgen::MODEL_PATH);
        match &model {
            Some(_) => println!("(text generator loaded — type :gen for a fresh sentence)"),
            None => println!(
                "(no text generator yet — run: cargo run --example textgen --features ml)"
            ),
        }
        model.map(|m| (m, textgen::realize::Realizer::from_lexicon(&lexicon)))
    };
    #[cfg(feature = "ml")]
    let mut rng = rand::thread_rng();

    println!();
    println!("┌────────────────────────────────────────────────────┐");
    println!("│  Lexi — conversational grammar engine              │");
    println!("│  Ask a question, make small talk, or test a clause │");
    println!("│  :gen for a generated sentence · quit to leave     │");
    println!("└────────────────────────────────────────────────────┘");
    println!();

    let stdin = io::stdin();
    let mut stdout = io::stdout();
    #[cfg(feature = "ml")]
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
        // The rule-based conversational reply is always the backbone of the turn.
        let rule_reply = answer::reply(&lexicon, &validator, input);

        // With models loaded, convo understands the turn (and may answer social
        // moves the rules missed) and ml supplies the grammar voice. The dim
        // "understood:" aside makes convo's read visible.
        #[cfg(feature = "ml")]
        let reply = {
            turn += 1;
            let understanding =
                convo_model.as_ref().map(|m| convo::guard::understand(m, &validator, input));
            let reply = compose_reply(
                &validator,
                grammar_model.as_ref(),
                understanding,
                input,
                rule_reply,
                turn,
            );
            if let Some(u) = understanding {
                print_understanding(u);
            }
            reply
        };
        #[cfg(not(feature = "ml"))]
        let reply = rule_reply;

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
// Three-model turn composition (ml feature only)
// ===========================================================================

/// Decide the turn's reply, blending the three models around the rule backbone:
///   0. A confident `Negate` overrides the rule reply outright — the rules'
///      substring matching misfires on negations (e.g. "no thanks" trips the
///      "thanks" branch and replies "You're welcome!"), so convo's read wins.
///   1. If the rules fell back to canned grammar feedback but convo confidently
///      reads any other *social* act, answer that act (extends small-talk cover).
///   2. Otherwise hand off to ml's grammar voice (which itself keeps real content
///      and only reshapes grammar-feedback turns).
#[cfg(feature = "ml")]
fn compose_reply(
    validator: &Validator,
    grammar_model: Option<&ml::train::InferModel>,
    understanding: Option<Understanding>,
    input: &str,
    rule_reply: String,
    turn: usize,
) -> String {
    // Step 0: a confident negation overrides the rule backbone, whatever it said.
    if let Some(Understanding::Act { act: convo::Act::Negate, .. }) = understanding {
        if let Some(spoken) = social_response(convo::Act::Negate) {
            return spoken.to_string();
        }
    }

    // Step 1: convo takeover for un-recognised social turns.
    if RULE_GRAMMAR_FEEDBACK.iter().any(|c| *c == rule_reply) {
        if let Some(Understanding::Act { act, .. }) = understanding {
            if let Some(spoken) = social_response(act) {
                return spoken.to_string();
            }
        }
    }

    // Step 2: ml grammar voice (or the bare rule reply without the model).
    match grammar_model {
        Some(model) => model_voice(validator, model, input, rule_reply, turn),
        None => rule_reply,
    }
}

/// A ready-made reply for a social dialogue act convo recognised but the rules
/// did not. `None` for content acts (question/statement), which ml/the rules
/// handle better.
#[cfg(feature = "ml")]
fn social_response(act: convo::Act) -> Option<&'static str> {
    use convo::Act::*;
    Some(match act {
        Greeting => "Hello! Good to see you. What can I do for you?",
        Farewell => "Goodbye — take care!",
        Thanks => "You're very welcome.",
        Wellbeing => "I'm running well, thanks for asking. How are you?",
        Identity => "I'm Lexi — a grammar engine that can chat, answer questions, and define words.",
        Capability => {
            "I can check grammar, answer arithmetic and science questions, define words, \
             generate a sentence (:gen), and make small talk."
        }
        Affirm => "Glad to hear it.",
        Negate => "Understood — no problem.",
        Question | Statement => return None,
    })
}

/// Show convo's read of the turn as a dim aside above the reply.
#[cfg(feature = "ml")]
fn print_understanding(u: Understanding) {
    let line = match u {
        Understanding::Act { act, confidence } => {
            format!("· understood as {} ({})", convo::act_name(act), pct(confidence))
        }
        Understanding::Uncertain { best, confidence } => {
            format!("· read as {} but unsure ({})", convo::act_name(best), pct(confidence))
        }
        Understanding::Empty => return,
    };
    println!("       {}", line.dimmed());
}

/// The canned grammar-feedback lines `answer::reply` falls back to when the turn
/// is neither small talk nor a knowledge query. When the rule engine produces one
/// of these, the models speak in its place; anything else (a fact, a greeting, a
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

/// Blend the ml model into the turn: replace canned grammar feedback with a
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
        grammar_voice(rule_valid, conf, turn)
    } else {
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

/// Pick one of `opts` deterministically but with turn-to-turn variety.
#[cfg(feature = "ml")]
fn rotate<'a>(opts: &[&'a str], turn: usize) -> &'a str {
    opts[turn % opts.len()]
}

/// The ml model's spoken grammar verdict, shaped by whether it agrees with the
/// rule engine and how confident it is.
#[cfg(feature = "ml")]
fn grammar_voice(rule_valid: bool, conf: f32, turn: usize) -> String {
    let model_valid = conf >= 0.5;
    let p = pct(conf);

    match (rule_valid, model_valid) {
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
        (false, false) => rotate(
            &[
                "That doesn't quite hold together as a sentence, and my trained ear agrees. Want to rephrase it?",
                "I'm not parsing that as well-formed — and my model is doubtful too. Try reordering the words?",
            ],
            turn,
        )
        .to_string(),
        (true, false) => format!(
            "The rules accept that, but my trained ear hesitates — only {p} sure it's grammatical. It's phrased unusually; did you mean it that way?"
        ),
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
    // The semantic sense checker: a generated sentence must be not only
    // grammatical but plausible. The skeleton tags align 1:1 with the realized
    // words, so we can run the tag-aware coherence check directly and reject
    // implausible compositions ("a gaur is puking the orchard").
    let coherence = CoherenceChecker::new();
    for _ in 0..400 {
        let skel = textgen::train::sample(model, rng, 1.0, 14);
        if !is_clause(&skel) {
            continue;
        }
        for _ in 0..6 {
            let words = realizer.realize(&skel, rng);
            let sentence = words.join(" ");
            if !validator.is_valid(&sentence) {
                continue;
            }
            // Reject sentences the sense checker finds implausible; None means it
            // had no opinion, which we treat as acceptable.
            if let Some(res) = coherence.check_tagged(&words, &skel) {
                if !res.plausible {
                    continue;
                }
            }
            return Some(capitalize(&sentence));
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

/// A short dimmed aside for content turns, only when the ml model's read of the
/// form strongly contradicts the rule verdict (and the input is a real clause).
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
