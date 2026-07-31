// Bug hunt: do-support must license a noun/verb HOMOGRAPH as its main verb.
//
// `He does not care.` is REJECTED while `He does not walk home.` passes. The
// only difference is that `care` carries a NOUN primary (it is in
// nouns/homograph_nouns.rs) and `walk` does not, so after the do-operator the
// homograph resolves NounSg and check_do_support_main_verb correctly reports
// that the operator has no main verb. The tagger, not the check, is at fault:
// nothing can follow "does not" except a bare-infinitive verb.
//
// Control: `walk`, `sleep`, `run`, `eat` in the identical frame. Every one of
// them is a real English noun too ("a walk", "a sleep", "a run") -- they differ
// only in lacking a lexicon noun entry, which is what isolates the cause.

use lexicon_grammaticae::{init_patterns, resolve_like_validator, Lexicon, ValidationResult, Validator, WordType};

/// Every word registered as a noun in nouns/homograph_nouns.rs.
const HOMOGRAPHS: &[&str] = &[
    "abuse", "arrest", "disgrace", "escape", "transfer", "neglect", "misuse", "attack",
    "balance", "battle", "beat", "bid", "boost", "burst", "catch", "challenge",
    "clash", "climb", "clutch", "comment", "conduct", "contact", "crash", "credit",
    "cross", "cry", "cure", "decline", "desire", "dispute", "divide", "drain",
    "drift", "drink", "drop", "dump", "echo", "edge", "exchange", "exercise",
    "exit", "experience", "fault", "favor", "fit", "float", "focus", "fold",
    "frown", "glance", "glare", "grant", "grasp", "grip", "guess", "harm",
    "hike", "hint", "hit", "hold", "hunt", "hurt", "influence", "join",
    "joke", "jump", "kick", "kiss", "knock", "lack", "laugh", "launch",
    "leap", "limit", "list", "load", "mark", "measure", "mix", "notice",
    "offer", "order", "pace", "paint", "pardon", "pay", "phase", "pick",
    "plea", "plot", "plunge", "pour", "practice", "price", "probe", "progress",
    "prompt", "pull", "pump", "punch", "purchase", "push", "quote", "race",
    "raid", "rally", "range", "rank", "rate", "reach", "record", "refund",
    "regard", "regret", "reign", "relief", "remark", "repair", "respect", "reveal",
    "reverse", "riot", "roar", "rush", "sail", "salute", "scare", "scope",
    "scratch", "scream", "search", "share", "shelter", "shift", "shock", "shout",
    "sigh", "silence", "sin", "slam", "slap", "slide", "slip", "smile",
    "sob", "sort", "spell", "spend", "spin", "split", "spot", "spray",
    "sprint", "stage", "stain", "stake", "stare", "stay", "steam", "stir",
    "stock", "stop", "strain", "stripe", "stroke", "stuff", "stumble", "stunt",
    "sue", "surge", "surprise", "survey", "suspect", "sway", "swear", "sweep",
    "swim", "swing", "tackle", "thank", "thirst", "thrust", "tip", "toast",
    "tour", "trace", "trap", "travel", "treat", "trick", "trigger", "triumph",
    "try", "tug", "twist", "type", "urge", "wail", "wander", "want",
    "warn", "wash", "waste", "wear", "weave", "weep", "whip", "whisper",
    "whistle", "wreck", "yawn", "yell", "yield", "approach", "love", "concern",
    "doubt", "fear", "hope", "care", "stand", "sacrifice", "answer", "witness",
    "purchase", "pardon",
];

const CONTROLS: &[&str] = &["walk", "sleep", "run", "eat", "listen", "think"];

fn main() {
    let mut lx = Lexicon::new();
    lx.load_all();
    init_patterns(&mut lx);
    let v = Validator::new(&lx);

    let probe = |w: &str| -> (WordType, bool) {
        let s = format!("He does not {w}.");
        let (words, tags) = resolve_like_validator(&lx, &s);
        let idx = words.iter().position(|x| x == w).unwrap();
        let ok = matches!(v.validate(&s).result, ValidationResult::Valid);
        (tags[idx].clone(), ok)
    };

    println!("=== controls (no lexicon noun entry) ===");
    for c in CONTROLS {
        let (tag, ok) = probe(c);
        println!("  {:<10} {:<10?} {}", c, tag, if ok { "VALID" } else { "REJECT" });
    }

    println!("\n=== homographs with a noun primary ===");
    let mut broken = Vec::new();
    for w in HOMOGRAPHS {
        let (tag, ok) = probe(w);
        let is_verb = matches!(tag, WordType::VerbBase | WordType::VerbPl | WordType::VerbSg);
        if !is_verb || !ok {
            broken.push((*w, tag, ok));
        }
    }
    println!("  {} of {} reject or mis-tag after \"does not\":", broken.len(), HOMOGRAPHS.len());
    for (w, tag, ok) in &broken {
        println!("    {:<12} {:<10?} {}", w, tag, if *ok { "valid anyway" } else { "REJECTED" });
    }
}
