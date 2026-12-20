// lexicon/nouns/homograph_nouns.rs - Noun readings for common verb/noun
// homographs the lexicon had registered as VERB-ONLY.
//
// A systematic sweep (examples/prose_scan.rs `nouncheck`) found that ~200 very
// common verb/noun homographs ("attack", "challenge", "experience", "order",
// "search", "share", "measure", …) lacked any noun reading, so "the attack",
// "a challenge", "his experience" mis-tagged the head as a verb and the clause
// failed (resolver rule 1d demotes a post-determiner verb-homograph to a noun
// ONLY when the word already has a noun reading). This is the same verb-list
// pollution the per-file corpus audit chipped at, completed in one pass.
//
// These are POS-tagging completions, not new dictionary entries: every word here
// already carries a thesaurus entry on its VERB side, so it is registered outside
// `nouns/sublexicon/` (which the thesaurus-coverage drift guard scans for nouns
// needing a noun-side gloss). The noun reading is added as a SECONDARY type, so
// the primary verb reading is untouched and only wins where a verb belongs; the
// resolver picks the noun in noun-phrase-head position. All are inanimate.

use super::super::{Lexicon, WordType};

const HOMOGRAPH_NOUNS: &[&str] = &[
    "abuse", "arrest", "disgrace", "escape", "transfer", "neglect", "misuse",
    "attack", "balance", "battle", "beat", "bid", "boost", "burst", "catch",
    "challenge", "clash", "climb", "clutch", "comment", "conduct", "contact",
    "crash", "credit", "cross", "cry", "cure", "decline", "desire", "dispute",
    "divide", "drain", "drift", "drink", "drop", "dump", "echo", "edge",
    "exchange", "exercise", "exit", "experience", "fault", "favor", "fit",
    "float", "focus", "fold", "frown", "glance", "glare", "grant", "grasp",
    "grip", "guess", "harm", "hike", "hint", "hit", "hold", "hunt",
    "hurt", "influence", "join", "joke", "jump", "kick", "kiss", "knock",
    "lack", "laugh", "launch", "leap", "limit", "list", "load", "mark",
    "measure", "mix", "notice", "offer", "order", "pace", "paint",
    "pardon", "pay", "phase", "pick", "plea", "plot", "plunge", "pour",
    "practice", "price", "probe", "progress", "prompt", "pull", "pump",
    "punch", "purchase", "push", "quote", "race", "raid", "rally", "range",
    "rank", "rate", "reach", "record", "refund", "regard", "regret", "reign",
    "relief", "remark", "repair", "respect", "reveal", "reverse", "riot",
    "roar", "rush", "sail", "salute", "scare", "scope", "scratch", "scream",
    "search", "share", "shelter", "shift", "shock", "shout", "sigh", "silence",
    "sin", "slam", "slap", "slide", "slip", "smile", "sob", "sort", "spell",
    "spend", "spin", "split", "spot", "spray", "sprint", "stage", "stain",
    "stake", "stare", "stay", "steam", "stir", "stock", "stop", "strain",
    "stripe", "stroke", "stuff", "stumble", "stunt", "sue", "surge", "surprise",
    "survey", "suspect", "sway", "swear", "sweep", "swim", "swing", "tackle",
    "thank", "thirst", "thrust", "tip", "toast", "tour", "trace", "trap",
    "travel", "treat", "trick", "trigger", "triumph", "try", "tug", "twist",
    "type", "urge", "wail", "wander", "want", "warn", "wash", "waste", "wear",
    "weave", "weep", "whip", "whisper", "whistle", "wreck", "yawn", "yell",
    "yield",
    // Second sweep (full-sentence audit toward 40%).
    "approach", "love", "concern", "doubt", "fear", "hope", "care", "stand",
    // Third sweep (stride-6 audit toward 45%).
    "sacrifice", "answer", "witness", "purchase", "pardon",
];

/// Mass nouns the lexicon had only as ADJECTIVES ("have fun", "for fun",
/// "That sounds like fun." was rejected). Same treatment: a secondary noun
/// reading; the thesaurus entry is on the adjective side.
const ADJECTIVE_HOMOGRAPH_NOUNS: &[&str] = &["fun"];

pub fn load(lexicon: &mut Lexicon) {
    for &w in ADJECTIVE_HOMOGRAPH_NOUNS {
        lexicon.add_word(w, WordType::NounSg);
        super::animacy::tag(w, super::animacy::Animacy::Inanimate);
    }
    for &w in HOMOGRAPH_NOUNS {
        lexicon.add_word(w, WordType::NounSg);
        super::animacy::tag(w, super::animacy::Animacy::Inanimate);
    }
}
