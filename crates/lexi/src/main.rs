//! Lexi — the conversational REPL, on the default feature set. THE binary.
//!
//! The entry point that uses all four knowledge modules together — memory,
//! concepts, reasoning and planning, via `answer::Mind` — and the only one that
//! PERSISTS: the store is read at start-up and written on exit, so what Lexi is
//! told in one session is still known in the next.
//!
//! By default there is no Burn and no `ml` feature: the grammar engine and the
//! four knowledge modules are all on the main path, so this runs under a plain
//! `cargo run`.
//!
//! Under `--features ml` the quarantined dialogue-act model (`src/convo/`) is
//! compiled in and gets a look at every turn — see `Understander` below. Lingua runs
//! separately on supported conversation turns by default.
//!
//! This was `examples/lexi_chat.rs` until it was promoted: the shipped binary
//! used to be a grammar validation shell, while the entry point that actually
//! remembered, reasoned and showed its working was an example. The shell is now
//! `lg`, in the engine crate where an engine front-end belongs.
//!
//! MEMORIES ARE SAVE FILES. The store is Postcard, and lives under
//! `crates/lexi/memories/` — runtime state, gitignored, one file per memory, so
//! several can be kept side by side and switched between by passing a path.
//! The path is the first CLI argument.
//!
//! An older `lexi_memory.md` still loads: `store::load` sniffs the file and
//! falls back to the Markdown table, then the next exit writes it as a save
//! file. `store::save_markdown` remains as an EXPORT, so a memory can still be
//! dumped, hand-edited and loaded straight back.
//!
//!   make chat                       # or: cargo run --release -p lexi
//!   cargo run --release -p lexi -- crates/lexi/memories/other.postcard
//!   cargo run --release -p lexi --features ml
//!   printf 'remember that a gizmo is a dog\n:quit\n' | cargo run --release -p lexi

use std::io::{self, BufRead, Write};

use colored::*;

use lexi::answer::{phrase_fact, reply_to_turn, sense_misgiving, Context, Mind};
use lexicon_grammaticae::patterns::init_patterns;
use lexicon_grammaticae::validator::{ValidationResult, Validator};
use lexicon_grammaticae::Lexicon;

// The quarantined dialogue-act model, pulled in via #[path] exactly as the
// trainers do — but behind `#[cfg(feature = "ml")]`, so a default build never
// compiles it and never links Burn. The binary therefore ships on the default
// feature set, unlike examples/convo.rs which must carry
// `required-features = ["ml"]`.
//
// tests/quarantine.rs permits this ONE shape — a module declaration gated on
// `ml` — precisely because the cfg is what guarantees the promise it enforces:
// no default build compiles a model. The model stays a read-only observer; it
// only READS the Validator, and nothing in the lexi LIBRARY knows it exists.
#[cfg(feature = "ml")]
#[path = "convo/mod.rs"]
mod convo;

/// Where a memory lives when no path is given.
///
/// Under `memories/` rather than the working directory so several saves can sit
/// together, and named for the format so it is obvious what the file is.
const DEFAULT_STORE: &str = "crates/lexi/memories/lexi_memory.postcard";

fn main() {
    let store = std::env::args().nth(1).unwrap_or_else(|| DEFAULT_STORE.to_string());

    let mut lexicon = Lexicon::new();
    lexicon.load_all();
    init_patterns(&mut lexicon);
    let validator = Validator::new(&lexicon);

    // A missing store starts empty. Never overwrite an unreadable save on exit.
    let mut mind = match Mind::load(&store) {
        Ok(m) => m,
        Err(e) => {
            eprintln!("Could not read {store}: {e}. Choose another memory file to start fresh.");
            std::process::exit(1);
        }
    };
    let mut ctx = Context::new();
    // Missing or unreadable weights are not fatal either: the REPL falls back to
    // the ordinary dialogue pipeline.
    #[cfg(feature = "ml")]
    let understander = match Understander::load(&lexicon, &validator) {
        Some(u) => {
            println!("{}", "(dialogue-act model loaded — I'll show what I take each turn to be)".dimmed());
            Some(u)
        }
        None => {
            println!(
                "{}",
                format!(
                    "(no dialogue-act weights at {}.postcard — train with `cargo run --release --example convo --features ml`)",
                    convo::MODEL_PATH
                )
                .yellow()
            );
            None
        }
    };

    println!("{}", format!(
        "({} facts and {} events remembered. Up to 32 events are saved on exit.)",
        mind.memory().len(), mind.memory().event_count()
    ).dimmed());

    println!();
    println!("Conversation details and plans are saved locally on :save or exit. Say “Clear this conversation” to remove them.");
    if let Some(noun) = mind.memory().lessons().recent() {
        println!("Say “Resume lesson” to continue learning about {noun}.");
    }
    if mind.memory().has_conversation() {
        println!("Welcome back! Type :resume or ask “Where did we leave off?”");
    }
    println!("┌───────────────────────────────────────────────────────┐");
    println!("│  Lexi — I check grammar, remember what you teach me,  │");
    println!("│  reason about it, and plan how I'd find things out    │");
    println!("│  :facts · :sense · :know · :element · :particle       │");
    println!("│  :save · :help  ·  quit to leave                      │");
    println!("└───────────────────────────────────────────────────────┘");
    println!();

    let stdin = io::stdin();
    let mut stdout = io::stdout();

    loop {
        print!("{} ", "you  >".green().bold());
        let _ = stdout.flush();

        let mut line = String::new();
        match stdin.lock().read_line(&mut line) {
            Ok(0) => break, // EOF (Ctrl-D) — still saves, see below.
            Ok(_) => {}
            Err(_) => break,
        }
        let input = line.trim();
        if let Some(_prompt) = input.strip_prefix(":raw-lingua ") {
            #[cfg(feature = "lingua")]
            match lexi::lingua::model() {
                Some(model) => print_reply(
                    model.reply(_prompt).as_deref().unwrap_or("Could you say that another way?"),
                ),
                None => print_reply("Lingua unavailable."),
            }
            #[cfg(not(feature = "lingua"))]
            print_reply("Lingua unavailable.");
            continue;
        }
        if input.is_empty() {
            continue;
        }
        if matches!(input.to_lowercase().as_str(), "quit" | "exit" | ":quit" | ":q") {
            print_reply(if ctx.in_story() {
                "Goodbye. The temporary story will be discarded."
            } else {
                "Goodbye — I'll remember this next time."
            });
            break;
        }

        // ":sense <sentence>" carries an argument, so it is matched by prefix
        // before the bare commands below.
        if let Some(rest) = input.strip_prefix(":sense") {
            let sentence = rest.trim();
            if sentence.is_empty() {
                println!("{}", "  usage: :sense <sentence>".dimmed());
                println!();
            } else {
                report_sense(&validator, sentence);
            }
            continue;
        }

        // ":know <concept>" — the knowledge layer laid bare, the way :sense
        // exposes the semantic stage.
        if let Some(rest) = input.strip_prefix(":know") {
            let concept = rest.trim();
            if concept.is_empty() {
                println!("{}", "  usage: :know <concept>".dimmed());
                println!();
            } else {
                report_knowledge(&mind, concept);
            }
            continue;
        }

        // ":act <utterance>" — inspect the classifier directly, the way :sense
        // exposes the semantic stage. Present only when the model is compiled in.
        #[cfg(feature = "ml")]
        if let Some(rest) = input.strip_prefix(":act") {
            let utterance = rest.trim();
            if utterance.is_empty() {
                println!("{}", "  usage: :act <utterance>".dimmed());
            } else {
                match understander.as_ref() {
                    Some(u) => println!(
                        "  {} {}",
                        "act:".bold(),
                        convo::guard::describe(u.understand(&validator, utterance)).cyan()
                    ),
                    None => println!("{}", "  (no dialogue-act weights loaded)".dimmed()),
                }
            }
            println!();
            continue;
        }

        // Commands are dispatched BEFORE the conversational pipeline: ":facts"
        // is not a sentence, and letting the classifier see it would get it
        // answered as one.
        match input.to_lowercase().as_str() {
            ":facts" => {
                let facts = mind.memory().facts();
                let lessons = mind.memory().lessons();
                for noun in lessons.names() {
                    println!("  Lesson about {noun} (ask “What have you learned about {noun}?”)");
                }
                if facts.is_empty() && lessons.names().next().is_none() {
                    println!("{}", "(nothing remembered yet)".dimmed());
                } else {
                    for f in facts {
                        println!("  {}", phrase_fact(f).cyan());
                    }
                }
                println!();
                continue;
            }
            ":save" => {
                if ctx.in_story() {
                    print_reply("Only your regular profile will be saved. The story stays temporary.");
                }
                report_save(&mind, &store);
                continue;
            }
            ":help" => {
                print_help();
                continue;
            }
            // Structured browsers over the science knowledge base. `answer`
            // already fields science questions in prose ("what is a muon?");
            // these are the list/detail view of the same data, and they came
            // over from the grammar shell when it moved to the engine crate.
            cmd if cmd == ":particle"
                || cmd == ":particles"
                || cmd.starts_with(":particle ")
                || cmd.starts_with(":particles ") =>
            {
                show_particle(&arg_after(input));
                continue;
            }
            cmd if cmd == ":element"
                || cmd == ":elements"
                || cmd.starts_with(":element ")
                || cmd.starts_with(":elements ") =>
            {
                show_element(&arg_after(input));
                continue;
            }
            _ => {}
        }

        let input = input.strip_prefix(":lingua ").unwrap_or(input);
        // The net reads the turn, but the rule-based pipeline still answers it
        // first — see `Understander` for why the neural verdict may only replace
        // a last-resort reply.
        #[cfg(feature = "ml")]
        let understanding = understander.as_ref().map(|u| u.understand(&validator, input));

        #[allow(unused_mut)]
        let mut reply = reply_to_turn(&mut ctx, &mut mind, &lexicon, &validator, input);

        #[cfg(feature = "ml")]
        let mut from_net = false;
        #[cfg(feature = "ml")]
        if let (Some(u), Some(verdict)) = (understander.as_ref(), understanding) {
            if is_grammar_feedback(&reply) {
                if let Some(better) = u.social_reply(verdict) {
                    reply = better.to_string();
                    from_net = true;
                }
            }
        }

        #[cfg(feature = "ml")]
        if let Some(verdict) = understanding {
            let note = convo::guard::describe(verdict);
            let note = if from_net {
                format!("  [convo: {} → reply]", note.trim_end())
            } else {
                format!("  [convo: {}]", note.trim_end())
            };
            println!("{}", note.dimmed());
        }

        print_reply(&reply);

        // A misgiving is an ASIDE, printed after the reply rather than instead
        // of it: `sense_objection` replaces the answer and stops Lexi believing
        // the statement, and a note must do neither. Questions are exempt for
        // the same reason objections are — remarking on the sense of "can a rock
        // sleep?" reads as a non-sequitur.
        if !input.trim_end().ends_with('?') {
            if let Some(aside) = sense_misgiving(&validator.validate(input)) {
                println!("       {}", aside.dimmed());
            }
        }
    }

    // Save on the way out, including on EOF, so a piped session persists too.
    report_save(&mind, &store);
}

// ---------------------------------------------------------------------------
// The dialogue-act model behind Lexi (ml builds only).
// ---------------------------------------------------------------------------

/// The replies the rule-based pipeline produces when NOTHING in it recognised
/// the turn: every knowledge base missed, memory had no cue, no reflection fired,
/// and all that is left to say is a remark about the grammar. They are the
/// complete terminal set of `answer::reply_in_context` (see `acknowledge` and the
/// `ValidationResult::Error` arm) and are fully deterministic.
///
/// This set is the seam the net plugs into. Because a substantive turn — a fact
/// learned, a question answered, a chain of reasoning, a definition, a memory
/// recall, a sense objection — NEVER produces one of these strings, keying the
/// neural override on them means it cannot hijack anything the engine already
/// handles. It only fills the silence.
///
/// One terminal reply is deliberately EXCLUDED: the `Warning` case, "I follow,
/// though some words are unfamiliar." That verdict means the lexicon did not
/// recognise some of the words, which is precisely when the classifier is
/// extrapolating off its vocabulary and its confidence stops meaning anything —
/// "asdf qwerty zxcv" came back `affirm` at 97.7%, comfortably clearing both
/// guards, and overrode a correct reply with "Got it." Leaving the Warning reply
/// in place keeps the engine's own honest answer for such turns. A genuine social
/// formula is built from ordinary words and validates as `Valid` or `Error`, so
/// nothing worth catching is lost.
#[cfg(feature = "ml")]
const GRAMMAR_FEEDBACK: [&str; 5] = [
    "Noted — a valid statement.",
    "That's a well-formed question.",
    "A valid exclamation!",
    "Understood.",
    "Hmm — that doesn't parse as a grammatical sentence. Try rephrasing it?",
];

#[cfg(feature = "ml")]
fn is_grammar_feedback(reply: &str) -> bool {
    GRAMMAR_FEEDBACK.contains(&reply)
}

/// One canonical utterance per SOCIAL act — a turn the hand-written matcher in
/// `answer::conversation` is guaranteed to recognise. Running each through
/// `answer::reply` at start-up gives the net the engine's OWN wording for that
/// act, so the two paths can never drift apart, and no reply text is duplicated
/// here.
///
/// `Question` and `Statement` are deliberately absent: those turns belong to the
/// knowledge/learning pipeline, which does far more with them than an act label
/// could, so the net always defers on them.
#[cfg(feature = "ml")]
const SOCIAL_EXEMPLARS: [(convo::Act, &str); 8] = [
    (convo::Act::Greeting, "hello"),
    (convo::Act::Farewell, "bye"),
    (convo::Act::Thanks, "thanks"),
    (convo::Act::Wellbeing, "how are you"),
    (convo::Act::Identity, "who are you"),
    (convo::Act::Capability, "what can you do"),
    (convo::Act::Affirm, "yes"),
    (convo::Act::Negate, "no"),
];

/// Ask the ENGINE for its own reply to each act's exemplar. Split out from
/// `Understander::load` so the table can be tested without trained weights: if an
/// exemplar ever stops matching the rule-based matcher, the net would start
/// echoing grammar feedback instead of a social reply, and the integration would
/// go quietly useless rather than fail loudly.
#[cfg(feature = "ml")]
fn canonical_replies(lexicon: &Lexicon, validator: &Validator) -> Vec<(convo::Act, String)> {
    SOCIAL_EXEMPLARS
        .iter()
        .map(|(act, exemplar)| {
            (*act, lexi::answer::reply(lexicon, validator, exemplar))
        })
        .collect()
}

/// The trained dialogue-act classifier, plus the canonical reply for each social
/// act it can report.
///
/// What it buys Lexi: `answer::conversation::respond` recognises small talk by
/// fixed keyword sets, so anything phrased outside them ("much obliged", "top of
/// the morning to you") falls through and gets answered with a remark about its
/// grammar. The net generalises past the keyword lists, and `convo::guard`
/// abstains when it is not confident — so a miss costs nothing and returns the
/// turn to the rule-based reply.
#[cfg(feature = "ml")]
struct Understander {
    model: convo::train::InferModel,
    replies: Vec<(convo::Act, String)>,
}

#[cfg(feature = "ml")]
impl Understander {
    /// Load the trained weights, or None when they are absent/unreadable.
    fn load(lexicon: &Lexicon, validator: &Validator) -> Option<Self> {
        let model = convo::train::load(convo::MODEL_PATH, convo::features::FEATURE_DIM)?;
        Some(Self { model, replies: canonical_replies(lexicon, validator) })
    }

    fn understand(&self, validator: &Validator, input: &str) -> convo::guard::Understanding {
        convo::guard::understand(&self.model, validator, input)
    }

    /// The canonical reply for a CONFIDENT social act, or None — which covers an
    /// uncertain/empty verdict and the two content-bearing acts alike.
    fn social_reply(&self, verdict: convo::guard::Understanding) -> Option<&str> {
        let act = verdict.confident_act()?;
        self.replies
            .iter()
            .find(|(a, _)| *a == act)
            .map(|(_, reply)| reply.as_str())
    }
}

fn print_reply(reply: &str) {
    println!("{} {}", "lexi >".magenta().bold(), reply.cyan().bold());
    println!();
}

/// Show both verdicts for a sentence separately: grammar first, then sense.
/// They are independent stages — a sentence can parse perfectly and still be
/// nonsense — and seeing them apart is the point of the command.
fn report_sense(validator: &Validator, sentence: &str) {
    let details = validator.validate(sentence);
    let grammar = match details.result {
        ValidationResult::Valid => "valid".green(),
        ValidationResult::Warning => "valid, with unfamiliar words".yellow(),
        ValidationResult::Error => "doesn't parse".red(),
    };
    println!("  {} {}", "grammar:".bold(), grammar);

    match &details.sense {
        // The checker is precision-first, so "no opinion" is its usual answer
        // and must not be dressed up as approval.
        None => println!("  {} {}", "sense:  ".bold(), "no opinion".dimmed()),
        // Three bands, not two. A note says the sentence is ODD; only a
        // violation says it is wrong, and showing both as "plausible" threw
        // away the distinction the checker exists to draw.
        Some(s) if s.plausible && !s.notes.is_empty() => {
            println!(
                "  {} {} {}",
                "sense:  ".bold(),
                "plausible".green(),
                format!("— but odd ({:.2})", s.plausibility).yellow()
            );
            for n in &s.notes {
                println!("    {} {}", "·".dimmed(), n.yellow());
            }
        }
        Some(s) if s.plausible => println!("  {} {}", "sense:  ".bold(), "plausible".green()),
        Some(s) => {
            println!("  {} {}", "sense:  ".bold(), "implausible".red());
            for v in &s.violations {
                println!("    {} {}", "·".dimmed(), v.yellow());
            }
        }
    }
    println!();
}

fn report_save(mind: &Mind, store: &str) {
    match mind.save(store) {
        Ok(r) => {
            println!(
                "{}",
                format!("(saved {} facts and {} events, {} lessons{} to {store})", r.written, mind.memory().event_count(), mind.memory().lessons().names().count(), if mind.memory().has_conversation() { " plus conversation details" } else { "" }).dimmed()
            );
            // Eviction is never silent. A memory that quietly shrank would look
            // like Lexi forgetting at random, which is the one thing a
            // persistent memory must not do without saying so.
            if r.dropped > 0 {
                println!(
                    "{}",
                    format!(
                        "(memory reached the {} MiB cap — dropped {} least-certain \
                         fact(s) to fit)",
                        lexi::memory::MAX_SAVE_BYTES / (1024 * 1024),
                        r.dropped
                    )
                    .yellow()
                );
            }
        }
        Err(e) => println!("{}", format!("(couldn't save to {store}: {e})").yellow()),
    }
}

/// Everything the knowledge layer holds about one concept, in the shape the
/// reasoner actually stores it.
///
/// This is the counterpart to `:sense`: that exposes the semantic stage, this
/// exposes the taxonomy the reasoner works over — and for the same reason.
/// Reasoning replies carry their derivation, but only for the ONE question asked;
/// when an answer looks wrong, what you need to see is the knowledge behind it.
/// So each property is printed WITH THE ANCESTOR IT COMES FROM, which is usually
/// where the fault is: a property stated too high in the hierarchy is invisible
/// in a reply and obvious here.
///
/// The graph is `mind`'s, not a fresh one, so facts taught this session appear
/// too — the point is to show what Lexi is reasoning from right now.
fn report_knowledge(mind: &Mind, concept: &str) {
    let c = concept.trim().to_lowercase();
    let reasoner = mind.reasoner();
    let graph = mind.graph();

    let ancestors = graph.ancestors(&c);
    if ancestors.is_empty() && reasoner.properties(&c).is_empty() && !graph.knows(&c) {
        println!("  {}", format!("I don't know anything about {c}.").dimmed());
        println!();
        return;
    }

    match reasoner.describe(&c) {
        Some(text) => println!("  {} {}", "is:      ".bold(), text.cyan()),
        None => println!("  {} {}", "is:      ".bold(), "nothing recorded".dimmed()),
    }

    // Each property with its SOURCE — the whole point of the command.
    let props = reasoner.properties(&c);
    if !props.is_empty() {
        println!("  {}", "props:".bold());
        for p in props.iter().take(12) {
            let from = if p.direct {
                "stated directly".to_string()
            } else {
                format!("inherited from {}", p.from)
            };
            println!("    {} {:<20} {}", "·".dimmed(), p.property.cyan(), from.dimmed());
        }
    }

    let parts = reasoner.parts(&c);
    if !parts.is_empty() {
        println!("  {} {}", "parts:   ".bold(), parts.join(", ").cyan());
    }
    let wholes = graph.wholes_of(&c);
    if !wholes.is_empty() {
        println!("  {} {}", "part of: ".bold(), wholes.join(", ").cyan());
    }
    let synonyms = graph.synonyms(&c);
    if !synonyms.is_empty() {
        println!("  {} {}", "same as: ".bold(), synonyms.join(", ").cyan());
    }

    // What it CANNOT be. This is the newest and least obvious part of the
    // knowledge base, and the easiest to get wrong, so it is worth showing.
    let excluded: Vec<String> = ["animal", "plant", "artifact", "vehicle", "substance", "emotion"]
        .iter()
        .filter_map(|cat| graph.disjoint(&c, cat).map(|_| (*cat).to_string()))
        .collect();
    if !excluded.is_empty() {
        println!("  {} {}", "not a:   ".bold(), excluded.join(", ").yellow());
    }
    println!();
}

fn print_help() {
    println!("{}", "  Things I understand:".bold());
    for (example, what) in [
        ("The cat sat on the mat.", "any sentence — I'll check its grammar"),
        ("A gizmo is a dog.", "just tell me — plain statements teach me too"),
        ("Gizmos are friendly.", "plural statements work"),
        ("remember that a gizmo is a dog", "or say it explicitly"),
        ("is a gizmo an animal?", "I'll reason, and show my working"),
        ("are dogs animals?", "plurals work too"),
        ("is a dog a vehicle?", "I can say NO, and why — not just 'don't know'"),
        ("is a dog warm-blooded?", "properties, inherited from what it is"),
        ("is a wheel part of a car?", "part-whole, composed with the hierarchy"),
        ("what kind of thing is a dog?", "where it sits, and what follows"),
        ("what is a car made of?", "its parts"),
        ("what do a dog and a cat have in common?", "I'll generalise"),
        ("how are a wheel and a vehicle related?", "I'll trace the connection"),
        ("how would you find out about a gizmo?", "I'll plan a route"),
        ("what do you know about gizmo?", "I'll recall"),
        ("forget about gizmo", "I'll drop it, and stop inferring from it"),
        (":plans", "list upcoming plans by date"),
        ("I have an interview tomorrow", "add a dated plan to local memory"),
        ("cancel my interview", "remove a plan from my notes"),
        (":resume", "pick up an unfinished conversation"),
        ("clear this conversation", "clear conversation details and events, keeping taught facts"),
        ("my name is Joey", "I'll remember you"),
        (":sense The rock sleeps.", "grammar and sense, judged separately"),
        (":sense The dog ate the theorem.", "odd is a third answer, not a refusal"),
        (":know dog", "everything I hold about a concept, with sources"),
        (":element iron", "browse the periodic table (bare :element summarises)"),
        (":particle muon", "browse the particle ontology (bare :particle lists)"),
    ] {
        println!("    {:<42} {}", example.cyan(), what.dimmed());
    }
    #[cfg(feature = "ml")]
    println!(
        "    {:<42} {}",
        ":act much obliged".cyan(),
        "what I take a turn to BE (dialogue-act model)".dimmed()
    );
    println!();
}

// ---------------------------------------------------------------------------
// Tests for the override POLICY. Everything here is `ml`-only, so they run under
// `cargo test --release --features ml`; a default `cargo test` builds an empty
// harness for this example, exactly as it did before the net was wired in.
// ---------------------------------------------------------------------------
#[cfg(all(test, feature = "ml"))]
mod tests {
    use super::*;

    /// The regression guard for a real over-acceptance bug: "asdf qwerty zxcv"
    /// classified `affirm` at 97.7%, cleared both of `convo::guard`'s thresholds,
    /// and replaced a correct reply with "Got it.". Unknown words mean the model is
    /// off its vocabulary, so the Warning verdict must stay ineligible.
    #[test]
    fn unfamiliar_word_verdict_is_never_overridden() {
        assert!(
            !is_grammar_feedback("I follow, though some words are unfamiliar."),
            "the unfamiliar-words verdict must not be override-eligible — the \
             classifier is unreliable exactly when the lexicon is"
        );
    }

    /// The net must never touch content-bearing turns: those belong to the
    /// knowledge and learning pipeline, which does far more with them.
    #[test]
    fn content_acts_have_no_canned_reply() {
        for act in [convo::Act::Question, convo::Act::Statement] {
            assert!(
                !SOCIAL_EXEMPLARS.iter().any(|(a, _)| *a == act),
                "{} must have no exemplar, so the net always defers on it",
                convo::act_name(act)
            );
        }
    }

    /// An uncertain or empty verdict yields no reply, so a miss costs nothing and
    /// the rule-based answer stands.
    #[test]
    fn abstention_yields_no_reply() {
        let uncertain = convo::guard::Understanding::Uncertain {
            best: convo::Act::Greeting,
            confidence: 0.99,
        };
        assert!(uncertain.confident_act().is_none());
        assert!(convo::guard::Understanding::Empty.confident_act().is_none());
    }

    /// Every exemplar must still reach the rule-based small-talk matcher. A reply
    /// that came back as grammar feedback would mean the exemplar no longer
    /// matches — the failure mode this table is most likely to hit as
    /// `answer::conversation` evolves.
    #[test]
    fn every_exemplar_still_draws_a_social_reply() {
        let mut lexicon = Lexicon::new();
        lexicon.load_all();
        init_patterns(&mut lexicon);
        let validator = Validator::new(&lexicon);

        for (act, reply) in canonical_replies(&lexicon, &validator) {
            assert!(
                !reply.trim().is_empty(),
                "{} produced an empty reply",
                convo::act_name(act)
            );
            assert!(
                !is_grammar_feedback(&reply),
                "the exemplar for {} no longer matches the small-talk matcher \
                 (got grammar feedback: {reply:?})",
                convo::act_name(act)
            );
        }
    }
}

/// The argument after a `:command`, joined back together — `":element  iron"`
/// gives `"iron"`, and a bare command gives `""`.
fn arg_after(input: &str) -> String {
    input.split_whitespace().skip(1).collect::<Vec<_>>().join(" ")
}

// ---------------------------------------------------------------------------
// Structured knowledge-base browsers, moved here from the grammar shell.
//
// The shell is an ENGINE front-end and now lives in the lexicon_grammaticae
// crate, which must not gain a periodic table. These commands are Lexi's:
// `answer::science` already answers science questions in PROSE, and these are
// the same knowledge base's browse/list view.
// ---------------------------------------------------------------------------


/// `:particle` — list the particle knowledge base, or describe one particle.
fn show_particle(arg: &str) {
    use lexi::science::{particles, Family};

    if arg.is_empty() {
        println!("  {}", "Particles in the knowledge base".cyan().bold());
        let groups = [
            (Family::Quark, "Quarks"),
            (Family::Lepton, "Leptons"),
            (Family::GaugeBoson, "Gauge bosons (force carriers)"),
            (Family::ScalarBoson, "Scalar bosons"),
            (Family::Baryon, "Baryons (composite)"),
            (Family::Meson, "Mesons (composite)"),
        ];
        for (family, title) in groups {
            let ps = particles::by_family(family);
            if ps.is_empty() {
                continue;
            }
            println!("  {}", title.yellow());
            for p in ps {
                let flag = if p.is_theoretical() {
                    "  ⚠ theoretical".yellow().to_string()
                } else {
                    String::new()
                };
                println!("    {} {}{}", p.symbol.green(), p.name, flag);
            }
        }
        println!("  {} {}", "→".dimmed(), "':particle <name>' for details".dimmed());
        return;
    }

    match particles::get(arg) {
        Some(p) => {
            let icon = if p.is_theoretical() { "🔭" } else { "🔬" };
            println!("  {} {}", icon, p.describe().replace('\n', "\n  "));
        }
        None => {
            println!("{}", format!("Unknown particle: '{}'", arg).yellow());
            println!("{}", "Type ':particle' to list them.".cyan());
        }
    }
}

/// `:element` — describe a chemical element, or summarise the periodic table.
fn show_element(arg: &str) {
    use lexi::science::chemistry::{elements, Category};

    if arg.is_empty() {
        let all = elements::all();
        println!(
            "  {} ({} elements)",
            "Periodic table".cyan().bold(),
            all.len()
        );
        let categories = [
            (Category::AlkaliMetal, "alkali metals"),
            (Category::AlkalineEarthMetal, "alkaline earth metals"),
            (Category::TransitionMetal, "transition metals"),
            (Category::PostTransitionMetal, "post-transition metals"),
            (Category::Metalloid, "metalloids"),
            (Category::Nonmetal, "reactive nonmetals"),
            (Category::Halogen, "halogens"),
            (Category::NobleGas, "noble gases"),
            (Category::Lanthanide, "lanthanides"),
            (Category::Actinide, "actinides"),
        ];
        for (cat, title) in categories {
            let n = elements::by_category(cat).len();
            println!("    {:>2}  {}", n.to_string().green(), title);
        }
        println!(
            "  {} {}",
            "→".dimmed(),
            "look up by symbol, name, or number:  :element O   :element gold   :element 26".dimmed()
        );
        return;
    }

    match elements::get(arg) {
        Some(e) => {
            let icon = if e.is_radioactive() { "☢" } else { "⚗" };
            println!("  {} {}", icon, e.describe().replace('\n', "\n  "));
        }
        None => {
            println!("{}", format!("Unknown element: '{}'", arg).yellow());
            println!("{}", "Type ':element' for the periodic table summary.".cyan());
        }
    }
}
