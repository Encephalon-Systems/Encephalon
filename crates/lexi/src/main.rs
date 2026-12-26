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
//!   cargo run --release -p lexi -- --plain   # the line REPL on a terminal
//!
//! TWO FRONT ENDS over one `ui::Session`. On a terminal Lexi opens a
//! full-screen TUI (`ui::tui`); when stdin or stdout is not a terminal — a
//! pipe, a test harness — or with `--plain`, it is the line REPL (`ui::plain`),
//! whose `lexi > ` reply lines `tests/hybrid.rs` reads.

use std::io::IsTerminal;

use lexi::answer::Mind;
use lexicon_grammaticae::patterns::init_patterns;
use lexicon_grammaticae::validator::Validator;
use lexicon_grammaticae::Lexicon;

mod ui;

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
    // The safeguards: Lexi acts in the user's space only, never as root.
    if lexi::safeguards::as_root() {
        eprintln!("Lexi does not run as root.");
        std::process::exit(1);
    }
    // First of all, while there is one thread: the network goes.
    if let Err(e) = lexi::safeguards::wall_off() {
        eprintln!("Warning: this system would not wall Lexi off from the network ({e}). Lexi still has no network code.");
    }
    let mut plain = false;
    let mut store = None;
    for arg in std::env::args().skip(1) {
        match arg.as_str() {
            "--plain" => plain = true,
            _ if store.is_none() => store = Some(arg),
            _ => {}
        }
    }
    let store = store.unwrap_or_else(|| DEFAULT_STORE.to_string());

    if !plain && std::io::stdin().is_terminal() && std::io::stdout().is_terminal() {
        ui::tui::run(store);
        return;
    }

    let mut lexicon = Lexicon::new();
    lexicon.load_all();
    init_patterns(&mut lexicon);
    let validator = Validator::new(&lexicon);

    // A missing store starts empty. Never overwrite an unreadable save on exit.
    let mind = match Mind::load(&store) {
        Ok(m) => m,
        Err(e) => {
            eprintln!("Could not read {store}: {e}. Choose another memory file to start fresh.");
            std::process::exit(1);
        }
    };
    let mut session = ui::session::Session::new(&lexicon, &validator, mind, store);
    ui::plain::run(&mut session);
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
