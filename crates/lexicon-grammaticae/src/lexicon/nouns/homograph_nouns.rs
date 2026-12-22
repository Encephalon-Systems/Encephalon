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
    // Fourth sweep (2026-12-22). Every verb-only base word counted in Sermo's
    // open dialogue data (127M words): kept when it follows an article or a
    // possessive at least 30 times and in at least a tenth of its uses (an
    // article before a bare verb form means a noun: "the hole", "a crack"),
    // then reviewed by hand. Dropped in review: adjectives (own, close,
    // single, grave), function words (while, must, may), names (harry, trump),
    // colours (tan, brown) and the crude words. The corpus failure that found
    // it: "two of its supports", "a stream of bubbles" could not be nouns at
    // all, and nor could summer, project, corner, station, habit or hole.
    "accent", "advance", "angle", "apprentice", "auction", "audit", "audition", "bait",
    "balloon", "ban", "batch", "bay", "benefit", "bind", "bite", "blink", "blog",
    "blur", "bottom", "breed", "bribe", "bubble", "bud", "bug", "bully", "bump",
    "bunch", "burden", "butt", "buzz", "cage", "cart", "center", "champ", "chat",
    "claim", "clone", "clown", "clue", "combat", "commission", "commute", "compromise",
    "consent", "contrast", "cop", "copyright", "core", "corner", "counter", "crack",
    "craft", "creep", "crop", "crown", "crush", "cue", "curse", "cycle", "damage",
    "daze", "debut", "decay", "dent", "deposit", "detour", "devil", "dip", "discipline",
    "discomfort", "disconnect", "disguise", "ditch", "dive", "divorce", "drag", "drug",
    "duel", "duet", "dunk", "email", "entrance", "estimate", "excuse", "exhibit",
    "expertise", "factor", "fan", "fashion", "fee", "fiddle", "filter", "flea", "flesh",
    "fling", "flip", "flock", "flop", "fluke", "forecast", "format", "franchise",
    "freak", "front", "fuel", "function", "fund", "fuse", "fuss", "gamble", "gang",
    "garbage", "gaze", "gear", "gesture", "gin", "glimpse", "glue", "gong", "gossip",
    "grind", "groove", "grudge", "gun", "gust", "gut", "habit", "halo", "handicap",
    "handstand", "hang", "harness", "heist", "hell", "helm", "herd", "hitch", "hoax",
    "hobby", "hole", "horn", "huddle", "hug", "hulk", "hull", "humor", "hunch",
    "hunger", "hurry", "hustle", "hype", "impulse", "ink", "input", "interview",
    "inventory", "itch", "jackpot", "jet", "jog", "joint", "junk", "klutz", "knack",
    "knot", "labor", "lace", "lap", "lawn", "layer", "league", "leak", "lease", "leash",
    "leech", "license", "litter", "loop", "lot", "lottery", "lumber", "lump", "mantle",
    "massage", "master", "mate", "maze", "mess", "mob", "mold", "monster", "moonwalk",
    "motor", "murder", "muse", "nag", "nap", "nosebleed", "oath", "outfit", "parade",
    "paradise", "parole", "pat", "patch", "patent", "patrol", "pattern", "paw", "pawn",
    "peg", "perfume", "perk", "permit", "pet", "petition", "photograph", "piece",
    "piggyback", "pile", "pirate", "pit", "pity", "pocket", "poison", "pole", "poll",
    "poop", "pose", "position", "posture", "prank", "privilege", "project",
    "proposition", "puck", "quarterback", "quest", "quiz", "rack", "raffle", "rag",
    "rage", "raise", "ramp", "ranch", "reef", "reference", "refill", "register",
    "remake", "rematch", "rent", "reset", "resume", "revenge", "rifle", "rim", "rip",
    "rod", "romance", "route", "row", "rut", "saddle", "saint", "sake", "sample",
    "scam", "schedule", "scoop", "scrape", "season", "section", "sentiment", "sermon",
    "shuffle", "sight", "sip", "ski", "skit", "slack", "slob", "slope", "slot", "slump",
    "snob", "snooze", "solo", "souvenir", "speck", "spill", "spiral", "splash",
    "splinter", "sponsor", "spur", "stack", "stall", "stance", "staple", "station",
    "stench", "stitch", "stride", "strip", "stroll", "stutter", "style", "substitute",
    "summer", "sunburn", "support", "surrogate", "sweat", "tail", "tape", "task",
    "tattoo", "tee", "telephone", "temper", "tension", "tent", "theft", "theme",
    "thorn", "thrift", "thrill", "tick", "tickle", "tile", "toll", "tomb", "tow",
    "trance", "transplant", "trash", "treasure", "trek", "trend", "tribe", "tribute",
    "trim", "tumble", "turf", "tweet", "upgrade", "vacuum", "vehicle", "venture",
    "venue", "verb", "void", "vow", "wad", "waltz", "wand", "wig", "wing", "winter",
    "witch", "wool", "yarn", "yoga",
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
