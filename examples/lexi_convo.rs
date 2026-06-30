// examples/lexi_convo.rs - A conversational Lexi that speaks its own sentences.
//
// Run with:  cargo run --example lexi_convo --features ml
//
// A simple factual question — arithmetic, a science fact, a definition, a
// synonym/antonym — is answered for real from the knowledge base (`answer::answer`).
// For everything else, Lexi speaks a sentence it GENERATES itself via the
// quarantined textgen model — sampled as a POS skeleton, realized from the live
// lexicon, then filtered to be grammatical (Validator) and semantically plausible
// (the tag-aware coherence checker). The convo dialogue-act classifier reads each
// user turn so Lexi can frame its self-composed reply to fit the move (greeting,
// statement, farewell…).
//
// This is an ml-only example (`required-features = ["ml"]`): the generator is the
// whole point, so there is no rule-only fallback path.

// Pull in the two sealed model modules without touching src/lib.rs.
#[path = "../src/textgen/mod.rs"]
mod textgen;
#[path = "../src/convo/mod.rs"]
mod convo;

use std::io::{self, BufRead, Write};

use colored::*;
use rand::Rng;

use lexicon_grammaticae::lexicon::semantics::CoherenceChecker;
use lexicon_grammaticae::{answer, init_patterns, Lexicon, Validator, WordType};

use convo::guard::Understanding;
use convo::Act;

fn main() {
    // Build the lexicon and grammar, then a validator over them.
    let mut lexicon = Lexicon::new();
    lexicon.load_all();
    init_patterns(&mut lexicon);
    let validator = Validator::new(&lexicon);

    // convo: understands each user turn (a confident dialogue-act read lets Lexi
    // frame its reply). Optional — without it Lexi still talks, just unframed.
    let convo_model = convo::train::load(convo::MODEL_PATH, convo::features::FEATURE_DIM);
    match &convo_model {
        Some(_) => println!("{}", "(understanding model loaded — I'll read each turn's intent)".dimmed()),
        None => println!("{}", "(no understanding model — run: cargo run --example convo --features ml)".dimmed()),
    }

    // textgen: the generator that gives Lexi its own voice. Without it there is
    // nothing to say, so we stop.
    let textgen_model = textgen::train::load(textgen::MODEL_PATH);
    let realizer = textgen::realize::Realizer::from_lexicon(&lexicon);
    let Some(textgen_model) = textgen_model else {
        println!(
            "{}",
            "(no text generator yet — train one first: cargo run --example textgen --features ml)".yellow()
        );
        return;
    };
    println!("{}", "(text generator loaded — every sentence below is one I compose myself)".dimmed());

    let mut rng = rand::thread_rng();

    println!();
    println!("┌──────────────────────────────────────────────────────┐");
    println!("│  Lexi — I answer simple questions; otherwise I speak │");
    println!("│  in sentences I compose myself  ·  quit to leave     │");
    println!("└──────────────────────────────────────────────────────┘");
    println!();

    let stdin = io::stdin();
    let mut stdout = io::stdout();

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
            // Even the farewell is self-composed.
            speak(&textgen_model, &realizer, &validator, &mut rng, "Goodbye —", 1);
            break;
        }

        // Read the user's move (a dim aside) so a fallback reply can be framed.
        let understanding = convo_model
            .as_ref()
            .map(|m| convo::guard::understand(m, &validator, input));
        if let Some(u) = understanding {
            print_understanding(u);
        }

        // Lexi's conversational backbone: the rule engine handles the human moves
        // — greetings, thanks, identity, "how are you", a real knowledge-base
        // answer (arithmetic, a science fact, a definition), or a reflective
        // follow-up to a personal statement. That is how Lexi talks like a person.
        let rule_reply = answer::reply(&lexicon, &validator, input);
        if is_grammar_feedback(&rule_reply) {
            // The rules had no real conversational content (a bare statement or a
            // non-parse). Rather than grade the user's grammar, Lexi answers in a
            // sentence it composes itself, framed to the dialogue act.
            let act = understanding.and_then(Understanding::confident_act);
            let (lead, count) = frame_for(act);
            speak(&textgen_model, &realizer, &validator, &mut rng, lead, count);
        } else {
            print_reply(&rule_reply);
        }
    }
}

/// Compose `count` fresh sentences and print them behind a short `lead` framing,
/// so the whole reply is Lexi's own generated language.
fn speak<R: Rng>(
    model: &textgen::train::InferModel,
    realizer: &textgen::realize::Realizer,
    validator: &Validator,
    rng: &mut R,
    lead: &str,
    count: usize,
) {
    let mut parts = Vec::new();
    for _ in 0..count {
        if let Some(s) = generate(model, realizer, validator, rng) {
            parts.push(s);
        }
    }
    let body = if parts.is_empty() {
        "… I couldn't compose a clean sentence just now — try me again?".to_string()
    } else {
        parts.join(" ")
    };
    print_reply(&format!("{lead} {body}"));
}

/// The canned grammar-feedback lines `answer::reply` falls back to when a turn
/// is neither small talk, a knowledge query, nor a reflectable statement. When
/// Lexi would otherwise say one of these (which just grades the user's grammar),
/// it speaks a self-composed sentence instead — that keeps the conversation
/// feeling like a chat rather than a proofreading service.
const GRAMMAR_FEEDBACK: &[&str] = &[
    "That's a well-formed question.",
    "A valid exclamation!",
    "Noted — a valid statement.",
    "I follow, though some words are unfamiliar.",
    "Understood.",
    "Hmm — that doesn't parse as a grammatical sentence. Try rephrasing it?",
];

/// Whether `reply` is one of the bare grammar-feedback fallbacks (vs. real
/// conversational content).
fn is_grammar_feedback(reply: &str) -> bool {
    GRAMMAR_FEEDBACK.contains(&reply)
}

/// A short, act-appropriate lead phrase plus how many sentences to compose. The
/// lead is canned framing; the sentences after it are always self-generated.
fn frame_for(act: Option<Act>) -> (&'static str, usize) {
    match act {
        Some(Act::Greeting) => ("Hello there!", 1),
        Some(Act::Farewell) => ("Take care —", 1),
        Some(Act::Thanks) => ("My pleasure.", 1),
        Some(Act::Wellbeing) => ("I'm well, thanks for asking.", 1),
        Some(Act::Identity) => ("I'm Lexi — I only speak sentences I compose myself, like this:", 1),
        Some(Act::Capability) => ("Here's the sort of thing I can say:", 1),
        Some(Act::Affirm) => ("Agreed.", 1),
        Some(Act::Negate) => ("Fair enough.", 1),
        Some(Act::Question) => ("Let me put it this way:", 2),
        Some(Act::Statement) => ("I see. In my own words:", 1),
        None => ("Hm.", 1),
    }
}

/// Print a reply with a "lexi >" prefix.
fn print_reply(reply: &str) {
    println!("{} {}", "lexi >".magenta().bold(), reply.cyan().bold());
    println!();
}

/// A dim aside showing how convo read the user's turn.
fn print_understanding(u: Understanding) {
    let line = match u {
        Understanding::Act { act, confidence } => {
            format!("· understood as {} ({:.0}%)", convo::act_name(act), confidence * 100.0)
        }
        Understanding::Uncertain { best, confidence } => {
            format!("· read as {} but unsure ({:.0}%)", convo::act_name(best), confidence * 100.0)
        }
        Understanding::Empty => return,
    };
    println!("       {}", line.dimmed());
}

/// Compose one fresh sentence: sample a clause skeleton, realize it with lexicon
/// words, and keep the first that is both grammatical and semantically plausible.
fn generate<R: Rng>(
    model: &textgen::train::InferModel,
    realizer: &textgen::realize::Realizer,
    validator: &Validator,
    rng: &mut R,
) -> Option<String> {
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
            // Reject implausible compositions. Judge against the validator's
            // *resolved* tags, not the sampled skeleton: a realized word can be a
            // homograph the validator tags differently than the slot it filled
            // (e.g. "stone" → Adjective), and the coherence checker must see the
            // same subject/verb the rest of the engine does or it would miss the
            // anomaly. None means the checker had no opinion, which we accept.
            let tags = validator.get_tags(&sentence);
            if tags.len() == words.len() {
                if let Some(res) = coherence.check_tagged(&words, &tags) {
                    if !res.plausible {
                        continue;
                    }
                }
            }
            return Some(capitalize(&sentence));
        }
    }
    None
}

/// A clause has a subject before a finite verb.
fn is_clause(skel: &[WordType]) -> bool {
    use WordType::*;
    let subj = skel.iter().position(|t| matches!(t, NounSg | NounPl | PronounSubj | PronounSg3));
    let verb = skel.iter().position(|t| matches!(t, VerbSg | VerbPl | VerbPast | VerbBe));
    matches!((subj, verb), (Some(s), Some(v)) if s < v)
}

/// Capitalize the first letter and add a period.
fn capitalize(s: &str) -> String {
    let mut c = s.chars();
    match c.next() {
        Some(f) => f.to_uppercase().collect::<String>() + c.as_str() + ".",
        None => s.to_string(),
    }
}
