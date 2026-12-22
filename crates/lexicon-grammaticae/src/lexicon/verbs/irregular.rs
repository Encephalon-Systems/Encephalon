// lexicon/verbs/irregular.rs - Irregular verb table (expanded comprehensive)

use super::super::{Lexicon, WordType};
use std::collections::{HashMap, HashSet};
use once_cell::sync::Lazy;

// ("base", "third_person_sg", "past"). Lifted to module scope so the past-tense
// forms can also feed `is_simple_past_only` below, which distinguishes a
// simple-past form ("ran") from a true past participle ("run").
const IRREGULARS: &[(&str, &str, &str)] = &[
        // ("base", "third_person_sg", "past")
        
        // A
        ("abide",    "abides",    "abode"),
        ("alight",   "alights",   "alit"),
        ("arise",    "arises",    "arose"),
        ("awake",    "awakes",    "awoke"),
        
        // B
        ("backbite", "backbites", "backbit"),
        ("backslide","backslides","backslid"),
        ("be",       "is",        "was/were"),
        ("bear",     "bears",     "bore"),
        ("beat",     "beats",     "beat"),
        ("become",   "becomes",   "became"),
        ("befall",   "befalls",   "befell"),
        ("beget",    "begets",    "begat"),
        ("begin",    "begins",    "began"),
        ("behold",   "beholds",   "beheld"),
        ("bend",     "bends",     "bent"),
        ("bereave",  "bereaves",  "bereft"),
        ("beseech",  "beseeches", "besought"),
        ("beset",    "besets",    "beset"),
        ("bespeak",  "bespeaks",  "bespoke"),
        ("bet",      "bets",      "bet"),
        ("betake",   "betakes",   "betook"),
        ("bethink",  "bethinks",  "bethought"),
        ("bid",      "bids",      "bid/bade"),
        ("bide",     "bides",     "bode"),
        ("bind",     "binds",     "bound"),
        ("bite",     "bites",     "bit"),
        ("bleed",    "bleeds",    "bled"),
        ("blend",    "blends",    "blent"),
        ("bless",    "blesses",   "blest"),
        ("blow",     "blows",     "blew"),
        ("break",    "breaks",    "broke"),
        ("breed",    "breeds",    "bred"),
        ("bring",    "brings",    "brought"),
        ("broadcast","broadcasts","broadcast"),
        ("browbeat", "browbeats", "browbeat"),
        ("build",    "builds",    "built"),
        ("burn",     "burns",     "burnt"),
        ("burst",    "bursts",    "burst"),
        ("bust",     "busts",     "bust"),
        ("buy",      "buys",      "bought"),
        
        // C
        ("can",      "can",       "could"),
        ("cast",     "casts",     "cast"),
        ("catch",    "catches",   "caught"),
        ("chide",    "chides",    "chid"),
        ("choose",   "chooses",   "chose"),
        ("clap",     "claps",     "clapped/clapt"),
        ("cling",    "clings",    "clung"),
        ("clothe",   "clothes",   "clad"),
        ("come",     "comes",     "came"),
        ("cost",     "costs",     "cost"),
        ("creep",    "creeps",    "crept"),
        ("crossbreed","crossbreeds","crossbred"),
        ("cut",      "cuts",      "cut"),
        
        // D
        ("dare",     "dares",     "dared/durst"),
        ("daydream", "daydreams", "daydreamt"),
        ("deal",     "deals",     "dealt"),
        ("dig",      "digs",      "dug"),
        ("dive",     "dives",     "dove/dived"),
        ("do",       "does",      "did"),
        ("draw",     "draws",     "drew"),
        ("dream",    "dreams",    "dreamt"),
        ("drink",    "drinks",    "drank"),
        ("drive",    "drives",    "drove"),
        ("dwell",    "dwells",    "dwelt"),
        
        // E
        ("eat",      "eats",      "ate"),
        
        // F
        ("fall",     "falls",     "fell"),
        ("feed",     "feeds",     "fed"),
        ("feel",     "feels",     "felt"),
        ("fight",    "fights",    "fought"),
        ("find",     "finds",     "found"),
        ("fit",      "fits",      "fit"),
        ("flee",     "flees",     "fled"),
        ("fling",    "flings",    "flung"),
        ("fly",      "flies",     "flew"),
        ("forbear",  "forbears",  "forbore"),
        ("forbid",   "forbids",   "forbade"),
        ("forecast", "forecasts", "forecast"),
        ("forget",   "forgets",   "forgot"),
        ("forgive",  "forgives",  "forgave"),
        ("forsake",  "forsakes",  "forsook"),
        ("for swear", "forswears", "forswore"),
        ("freeze",   "freezes",   "froze"),
        
        // G
        ("gainsay",  "gainsays",  "gainsaid"),
        ("get",      "gets",      "got"),
        ("gild",     "gilds",     "gilt"),
        ("give",     "gives",     "gave"),
        ("gnaw",     "gnaws",     "gnawn"),
        ("go",       "goes",      "went"),
        ("grind",    "grinds",    "ground"),
        ("grip",     "grips",     "gript"),
        ("grow",     "grows",     "grew"),
        
        // H
        ("hamstring","hamstrings","hamstrung"),
        ("hang",     "hangs",     "hung/hanged"),
        ("have",     "has",       "had"),
        ("hear",     "hears",     "heard"),
        ("heave",    "heaves",    "hove"),
        ("hew",      "hews",      "hewn"),
        ("hide",     "hides",     "hid"),
        ("hit",      "hits",      "hit"),
        ("hold",     "holds",     "held"),
        ("hurt",     "hurts",     "hurt"),
        
        // I
        ("inlay",    "inlays",    "inlaid"),
        ("input",    "inputs",    "input"),
        ("inset",    "insets",    "inset"),
        ("interbreed","interbreeds","interbred"),
        ("interweave","interweaves","interwove"),
        
        // K
        ("keep",     "keeps",     "kept"),
        ("kneel",    "kneels",    "knelt"),
        ("knit",     "knits",     "knit"),
        ("know",     "knows",     "knew"),
        
        // L
        ("lade",     "lades",     "laded"),
        ("lay",      "lays",      "laid"),
        ("lead",     "leads",     "led"),
        ("lean",     "leans",     "leant"),
        ("leap",     "leaps",     "leapt"),
        ("learn",    "learns",    "learnt"),
        ("leave",    "leaves",    "left"),
        ("lend",     "lends",     "lent"),
        ("let",      "lets",      "let"),
        ("lie",      "lies",      "lay"),
        ("light",    "lights",    "lit"),
        ("lose",     "loses",     "lost"),
        
        // M
        ("make",     "makes",     "made"),
        ("may",      "may",       "might"),
        ("mean",     "means",     "meant"),
        ("meet",     "meets",     "met"),
        ("melt",     "melts",     "melted"),
        ("mishear",  "mishears",  "misheard"),
        ("mislay",   "mislays",   "mislaid"),
        ("mislead",  "misleads",  "misled"),
        ("misread",  "misreads",  "misread"),
        ("misspell", "misspells", "misspelt"),
        ("mistake",  "mistakes",  "mistook"),
        ("misunderstand","misunderstands","misunderstood"),
        ("mow",      "mows",      "mowed/mown"),
        
        // O
        ("outbid",   "outbids",   "outbid"),
        ("outdo",    "outdoes",   "outdid"),
        ("outdraw",  "outdraws",  "outdrew"),
        ("outgrow",  "outgrows",  "outgrew"),
        ("outrun",   "outruns",   "outran"),
        ("outsell",  "outsells",  "outsold"),
        ("outshine", "outshines", "outshone"),
        ("outshoot", "outshoots", "outshot"),
        ("outsing",  "outsings",  "outsang"),
        ("outsit",   "outsits",   "outsat"),
        ("outspend", "outspends", "outspent"),
        ("outthink", "outthinks", "outthought"),
        ("outwear",  "outwears",  "outwore"),
        ("outwrite", "outwrites", "outwrote"),
        ("overbid",  "overbids",  "overbid"),
        ("overcome", "overcomes", "overcame"),
        ("overdo",   "overdoes",  "overdid"),
        ("overdraw", "overdraws", "overdrew"),
        ("overeat",  "overeats",  "overate"),
        ("overhang", "overhangs", "overhung"),
        ("overhear", "overhears", "overheard"),
        ("overlay",  "overlays",  "overlaid"),
        ("overpay",  "overpays",  "overpaid"),
        ("override", "overrides", "overrode"),
        ("overrun",  "overruns",  "overran"),
        ("oversee",  "oversees",  "oversaw"),
        ("oversell", "oversells", "oversold"),
        ("overshoot","overshoots","overshot"),
        ("oversleep","oversleeps","overslept"),
        ("overtake", "overtakes", "overtook"),
        ("overthrow","overthrows","overthrew"),
        ("overwind", "overwinds", "overwound"),
        ("overwrite","overwrites","overwrote"),
        
        // P
        ("partake",  "partakes",  "partook"),
        ("pay",      "pays",      "paid"),
        ("plead",    "pleads",    "pled"),
        ("prepay",   "prepays",   "prepaid"),
        ("prove",    "proves",    "proved"),
        ("put",      "puts",      "put"),
        
        // Q
        ("quit",     "quits",     "quit"),
        
        // R
        ("read",     "reads",     "read"),
        ("reave",    "reaves",    "reft"),
        ("rebind",   "rebinds",   "rebound"),
        ("rebuild",  "rebuilds",  "rebuilt"),
        ("recast",   "recasth",   "recast"),
        ("redo",     "redoes",    "redid"),
        ("rehear",   "rehears",   "reheard"),
        ("re-lay",   "re-lays",   "re-laid"),
        ("remake",   "remakes",   "remade"),
        ("rend",     "rends",     "rent"),
        ("repay",    "repays",    "repaid"),
        ("reread",   "rereads",   "reread"),
        ("rerun",    "reruns",    "reran"),
        ("resell",   "resells",   "resold"),
        ("reset",    "resets",    "reset"),
        ("resit",    "resits",    "resat"),
        ("retake",   "retakes",   "retook"),
        ("reteach",  "reteaches", "retaught"),
        ("retell",   "retells",   "retold"),
        ("rethink",  "rethinks",  "rethought"),
        ("rewind",   "rewinds",   "rewound"),
        ("rewrite",  "rewrites",  "rewrote"),
        ("rid",      "rids",      "rid"),
        ("ride",     "rides",     "rode"),
        ("ring",     "rings",     "rang"),
        ("rise",     "rises",     "rose"),
        ("rive",     "rives",     "rived"),
        ("run",      "runs",      "ran"),
        
        // S
        ("saw",      "saws",      "sawed/sawn"),
        ("say",      "says",      "said"),
        ("see",      "sees",      "saw"),
        ("seek",     "seeks",     "sought"),
        ("sell",     "sells",     "sold"),
        ("send",     "sends",     "sent"),
        ("set",      "sets",      "set"),
        ("sew",      "sews",      "sewed/sewn"),
        ("shake",    "shakes",    "shook"),
        ("shall",    "shall",     "should"),
        ("shave",    "shaves",    "shaved/shaven"),
        ("shear",    "shears",    "sheared/shorn"),
        ("shed",     "sheds",     "shed"),
        ("shine",    "shines",    "shone"),
        ("shit",     "shits",     "shit/shat"),
        ("shoe",     "shoes",     "shod"),
        ("shoot",    "shoots",    "shot"),
        ("show",     "shows",     "showed/shown"),
        ("shrink",   "shrinks",   "shrank"),
        ("shut",     "shuts",     "shut"),
        ("sing",     "sings",     "sang"),
        ("sink",     "sinks",     "sank"),
        ("sit",      "sits",      "sat"),
        ("slay",     "slays",     "slew"),
        ("sleep",    "sleeps",    "slept"),
        ("slide",    "slides",    "slid"),
        ("sling",    "slings",    "slung"),
        ("slink",    "slunks",    "slunk"),
        ("smite",    "smites",    "smote"),
        ("sow",      "sows",      "sowed/sown"),
        ("speak",    "speaks",    "spoke"),
        ("speed",    "speeds",    "sped"),
        ("spell",    "spells",    "spelt"),
        ("spend",    "spends",    "spent"),
        ("spill",    "spills",    "spilt"),
        ("spin",     "spins",     "spun"),
        ("spit",     "spits",     "spat"),
        ("split",    "splits",    "split"),
        ("spoil",    "spoils",    "spoilt"),
        ("spread",   "spreads",   "spread"),
        ("spring",   "springs",   "sprang"),
        ("stand",    "stands",    "stood"),
        ("stave",    "staves",    "stove/staved"),
        ("steal",    "steals",    "stole"),
        ("stick",    "sticks",    "stuck"),
        ("sting",    "stings",    "stung"),
        ("stink",    "stinks",    "stank"),
        ("strew",    "strews",    "strewed/strewn"),
        ("stride",   "strides",   "strode"),
        ("strike",   "strikes",   "struck"),
        ("string",   "strings",   "strung"),
        ("strive",   "strives",   "strove"),
        ("sublet",   "sublets",   "sublet"),
        ("sunburn",  "sunburns",  "sunburnt"),
        ("swear",    "swears",    "swore"),
        ("sweat",    "sweats",    "sweat/sweated"),
        ("sweep",    "sweeps",    "swept"),
        ("swell",    "swells",    "swelled/swollen"),
        ("swim",     "swims",     "swam"),
        ("swing",    "swings",    "swung"),
        
        // T
        ("take",     "takes",     "took"),
        ("teach",    "teaches",   "taught"),
        ("tear",     "tears",     "tore"),
        ("telecast", "telecasts", "telecast"),
        ("tell",     "tells",     "told"),
        ("test-drive","test-drives","test-drove"),
        ("test-fly", "test-flies","test-flew"),
        ("think",    "thinks",    "thought"),
        ("thrive",   "thrives",   "throve/thrived"),
        ("throw",    "throws",    "threw"),
        ("thrust",   "thrusts",   "thrust"),
        ("tread",    "treads",    "trod"),
        ("typecast", "typecasts", "typecast"),
        ("typeset",  "typesets",  "typeset"),
        ("typewrite","typewrites","typewrote"),
        
        // U
        ("unbend",   "unbends",   "unbent"),
        ("unbind",   "unbinds",   "unbound"),
        ("unbuild",  "unbuilds",  "unbuilt"),
        ("underbid", "underbids", "underbid"),
        ("undercut", "undercuts", "undercut"),
        ("underfeed","underfeeds","underfed"),
        ("undergo",  "undergoes", "underwent"),
        ("underlay", "underlays", "underlaid"),
        ("underlie", "underlies", "underlay"),
        ("underpay", "underpays", "underpaid"),
        ("underrun", "underruns", "underran"),
        ("undersell","undersells","undersold"),
        ("understand","understands","understood"),
        ("undertake","undertakes","undertook"),
        ("underwrite","underwrites","underwrote"),
        ("undo",     "undoes",    "undid"),
        ("unfreeze", "unfreezes", "unfroze"),
        ("unhang",   "unhangs",   "unhung"),
        ("unhold",   "unholds",   "unheld"),
        ("unknit",   "unknits",   "unknit"),
        ("unlearn",  "unlearns",  "unlearnt"),
        ("unsew",    "unsews",    "unsewed/unsewn"),
        ("unsling",  "unslings",  "unslung"),
        ("unspin",   "unspins",   "unspun"),
        ("unstick",  "unsticks",  "unstuck"),
        ("unstring", "unstrings", "unstrung"),
        ("unswear",  "unswears",  "unswore"),
        ("unteach",  "unteaches", "untaught"),
        ("unthink",  "unthinks",  "unthought"),
        ("unweave",  "unweaves",  "unwove"),
        ("unwind",   "unwinds",   "unwound"),
        ("unwrite",  "unwrites",  "unwrote"),
        ("upbuild",  "upbuilds",  "upbuilt"),
        ("uphold",   "upholds",   "upheld"),
        ("uppercut", "uppercuts", "uppercut"),
        ("uprise",   "up rises",  "uprose"),
        ("upset",    "upsets",    "upset"),
        
        // V
        ("vex",      "vexes",     "vext/vexed"),
        
        // W
        ("wake",     "wakes",     "woke"),
        ("waylay",   "waylays",   "waylaid"),
        ("wear",     "wears",     "wore"),
        ("weave",    "weaves",    "wove"),
        ("wed",      "weds",      "wed"),
        ("weep",     "weeps",     "wept"),
        ("wet",      "wets",      "wet"),
        ("will",     "will",      "would"),
        ("win",      "wins",      "won"),
        ("wind",     "winds",     "wound"),
        ("withdraw", "withdraws", "withdrew"),
        ("withhold", "withholds", "withheld"),
        ("withstand","withstands","withstood"),
        ("work",     "works",     "worked/wrought"),
        ("wring",    "wrings",    "wrung"),
        ("write",    "writes",    "wrote"),
        
        // Z
        ("zigzag",   "zigzags",   "zigzagged"),

        // Prefixed irregulars present in sublexicon.rs but previously conjugated
        // regularly (the prefix inherits the stem's irregular forms, e.g.
        // out+write -> outwrote). Kept in sync with the past-participle table
        // below and the base list in rules.rs.
        ("foreknow", "foreknows", "foreknew"),
        ("foretell", "foretells", "foretold"),
        ("miscast",  "miscasts",  "miscast"),
        ("mischoose","mischooses","mischose"),
        ("misdeal",  "misdeals",  "misdealt"),
        ("misdraw",  "misdraws",  "misdrew"),
        ("misgive",  "misgives",  "misgave"),
        ("mishit",   "mishits",   "mishit"),
        ("misspend", "misspends", "misspent"),
        ("offset",   "offsets",   "offset"),
        ("preset",   "presets",   "preset"),
        ("crosscut", "crosscuts", "crosscut"),
        ("outdrive", "outdrives", "outdrove"),
        ("outeat",   "outeats",   "outate"),
        ("outfly",   "outflies",  "outflew"),
        ("outhit",   "outhits",   "outhit"),
        ("outride",  "outrides",  "outrode"),
        ("overbear", "overbears", "overbore"),
        ("overblow", "overblows", "overblew"),
        ("overbuild","overbuilds","overbuilt"),
        ("overbuy",  "overbuys",  "overbought"),
        ("overcast", "overcasts", "overcast"),
        ("overfly",  "overflies", "overflew"),
        ("overgrow", "overgrows", "overgrew"),
        ("overleap", "overleaps", "overleapt"),
        ("overspend","overspends","overspent"),
        ("overstrike","overstrikes","overstruck"),
        ("overthink","overthinks","overthought"),
        ("rebroadcast","rebroadcasts","rebroadcast"),
        ("recut",    "recuts",    "recut"),
        ("redraw",   "redraws",   "redrew"),
        ("refeed",   "refeeds",   "refed"),
        ("refight",  "refights",  "refought"),
        ("refreeze", "refreezes", "refroze"),
        ("regrind",  "regrinds",  "reground"),
        ("regrow",   "regrows",   "regrew"),
        ("rehang",   "rehangs",   "rehung"),
        ("relight",  "relights",  "relit"),
        ("remeet",   "remeets",   "remet"),
        ("reshoot",  "reshoots",  "reshot"),
        ("restring", "restrings", "restrung"),
        ("reweave",  "reweaves",  "rewove"),
        ("rewed",    "reweds",    "rewed"),
        ("unmake",   "unmakes",   "unmade"),
        ("unshoe",   "unshoes",   "unshod"),
];

// Past participles that differ from simple past. When a verb is absent here its
// participle equals its simple past ("slept"/"slept"), so that shared form is a
// legitimate participle.
const PAST_PARTICIPLES: &[(&str, &str)] = &[
        ("abide", "abidden"),
        ("arise", "arisen"),
        ("awake", "awoken"),
        ("bear", "borne"),
        ("bear", "born"),
        ("beat", "beaten"),
        ("become", "become"),
        ("begin", "begun"),
        ("behold", "beheld"),
        ("bend", "bent"),
        ("bereave", "bereft"),
        ("beseech", "besought"),
        ("bespeak", "bespoken"),
        ("bet", "bet"),
        ("bid", "bid"),
        ("bide", "bided"),
        ("bind", "bound"),
        ("bite", "bitten"),
        ("bleed", "bled"),
        ("blow", "blown"),
        ("break", "broken"),
        ("breed", "bred"),
        ("bring", "brought"),
        ("broadcast", "broadcast"),
        ("browbeat", "browbeaten"),
        ("build", "built"),
        ("burn", "burnt"),
        ("burst", "burst"),
        ("bust", "bust"),
        ("buy", "bought"),
        ("cast", "cast"),
        ("catch", "caught"),
        ("chide", "chidden"),
        ("choose", "chosen"),
        ("cling", "clung"),
        ("clothe", "clad"),
        ("come", "come"),
        ("cost", "cost"),
        ("creep", "crept"),
        ("cut", "cut"),
        ("deal", "dealt"),
        ("dig", "dug"),
        ("dive", "dived"),
        ("do", "done"),
        ("draw", "drawn"),
        ("dream", "dreamt"),
        ("drink", "drunk"),
        ("drive", "driven"),
        ("dwell", "dwelt"),
        ("eat", "eaten"),
        ("fall", "fallen"),
        ("feed", "fed"),
        ("feel", "felt"),
        ("fight", "fought"),
        ("find", "found"),
        ("fit", "fit"),
        ("flee", "fled"),
        ("fling", "flung"),
        ("fly", "flown"),
        ("forbear", "forborne"),
        ("forbid", "forbidden"),
        ("forget", "forgotten"),
        ("forgive", "forgiven"),
        ("forsake", "forsaken"),
        ("forswear", "forsworn"),
        ("freeze", "frozen"),
        ("get", "gotten"),
        ("give", "given"),
        ("gnaw", "gnawn"),
        ("go", "gone"),
        ("grind", "ground"),
        ("grow", "grown"),
        ("hang", "hung/hanged"),
        ("have", "had"),
        ("hear", "heard"),
        ("hide", "hidden"),
        ("hit", "hit"),
        ("hold", "held"),
        ("hurt", "hurt"),
        ("keep", "kept"),
        ("kneel", "knelt"),
        ("knit", "knit"),
        ("know", "known"),
        ("lay", "laid"),
        ("lead", "led"),
        ("lean", "leant"),
        ("leap", "leapt"),
        ("learn", "learnt"),
        ("leave", "left"),
        ("lend", "lent"),
        ("let", "let"),
        ("lie", "lain"),
        ("light", "lit"),
        ("lose", "lost"),
        ("make", "made"),
        ("mean", "meant"),
        ("meet", "met"),
        ("melt", "melted"),
        ("mishear", "misheard"),
        ("mislay", "mislaid"),
        ("mislead", "misled"),
        ("misread", "misread"),
        ("misspell", "misspelt"),
        ("mistake", "mistaken"),
        ("misunderstand", "misunderstood"),
        ("mow", "mown/mowed"),
        ("outbid", "outbid"),
        ("outdo", "outdone"),
        ("outdraw", "outdrawn"),
        ("outgrow", "outgrown"),
        ("outrun", "outrun"),
        ("outsell", "outsold"),
        ("outshine", "outshone"),
        ("outshoot", "outshot"),
        ("outsing", "outsung"),
        ("outsit", "outsat"),
        ("outspend", "outspent"),
        ("outthink", "outthought"),
        ("outwear", "outworn"),
        ("outwrite", "outwritten"),
        ("overcome", "overcome"),
        ("overdo", "overdone"),
        ("overdraw", "overdrawn"),
        ("overeat", "overeaten"),
        ("overhang", "overhung"),
        ("overhear", "overheard"),
        ("overlay", "overlaid"),
        ("overpay", "overpaid"),
        ("override", "overridden"),
        ("overrun", "overrun"),
        ("oversee", "overseen"),
        ("oversell", "oversold"),
        ("overshoot", "overshot"),
        ("oversleep", "overslept"),
        ("overtake", "overtaken"),
        ("overthrow", "overthrown"),
        ("overwind", "overwound"),
        ("overwrite", "overwritten"),
        ("partake", "partaken"),
        ("pay", "paid"),
        ("plead", "pled"),
        ("prepay", "prepaid"),
        ("prove", "proven/proved"),
        ("put", "put"),
        ("quit", "quit"),
        ("read", "read"),
        ("rebind", "rebound"),
        ("rebuild", "rebuilt"),
        ("recast", "recast"),
        ("redo", "redone"),
        ("rehear", "reheard"),
        ("remake", "remade"),
        ("rend", "rent"),
        ("repay", "repaid"),
        ("rerun", "rerun"),
        ("resell", "resold"),
        ("reset", "reset"),
        ("resit", "resat"),
        ("retake", "retaken"),
        ("reteach", "retaught"),
        ("retell", "retold"),
        ("rethink", "rethought"),
        ("rewind", "rewound"),
        ("rewrite", "rewritten"),
        ("rid", "rid"),
        ("ride", "ridden"),
        ("ring", "rung"),
        ("rise", "risen"),
        ("run", "run"),
        ("saw", "sawn/sawed"),
        ("say", "said"),
        ("see", "seen"),
        ("seek", "sought"),
        ("sell", "sold"),
        ("send", "sent"),
        ("set", "set"),
        ("sew", "sewn/sewed"),
        ("shake", "shaken"),
        ("shave", "shaven/shaved"),
        ("shear", "shorn/sheared"),
        ("shed", "shed"),
        ("shine", "shone"),
        ("shit", "shat"),
        ("shoe", "shod"),
        ("shoot", "shot"),
        ("show", "shown/showed"),
        ("shrink", "shrunk"),
        ("shut", "shut"),
        ("sing", "sung"),
        ("sink", "sunk"),
        ("sit", "sat"),
        ("slay", "slain"),
        ("sleep", "slept"),
        ("slide", "slid"),
        ("sling", "slung"),
        ("slink", "slunk"),
        ("smite", "smitten"),
        ("sow", "sown/sowed"),
        ("speak", "spoken"),
        ("speed", "sped"),
        ("spell", "spelt"),
        ("spend", "spent"),
        ("spill", "spilt"),
        ("spin", "spun"),
        ("spit", "spat"),
        ("split", "split"),
        ("spoil", "spoilt"),
        ("spread", "spread"),
        ("spring", "sprung"),
        ("stand", "stood"),
        ("steal", "stolen"),
        ("stick", "stuck"),
        ("sting", "stung"),
        ("stink", "stunk"),
        ("strew", "strewn/strewed"),
        ("stride", "stridden"),
        ("strike", "struck"),
        ("string", "strung"),
        ("strive", "striven"),
        ("sublet", "sublet"),
        ("sunburn", "sunburnt"),
        ("swear", "sworn"),
        ("sweat", "sweat/sweated"),
        ("sweep", "swept"),
        ("swell", "swollen/swelled"),
        ("swim", "swum"),
        ("swing", "swung"),
        ("take", "taken"),
        ("teach", "taught"),
        ("tear", "torn"),
        ("telecast", "telecast"),
        ("tell", "told"),
        ("think", "thought"),
        ("thrive", "thriven/thrived"),
        ("throw", "thrown"),
        ("thrust", "thrust"),
        ("tread", "trodden"),
        ("typecast", "typecast"),
        ("typeset", "typeset"),
        ("typewrite", "typewritten"),
        ("unbend", "unbent"),
        ("unbind", "unbound"),
        ("unbuild", "unbuilt"),
        ("undercut", "undercut"),
        ("undergo", "undergone"),
        ("underlay", "underlaid"),
        ("underlie", "underlain"),
        ("underpay", "underpaid"),
        ("undersell", "undersold"),
        ("understand", "understood"),
        ("undertake", "undertaken"),
        ("underwrite", "underwritten"),
        ("undo", "undone"),
        ("unfreeze", "unfrozen"),
        ("unhang", "unhung"),
        ("unhold", "unheld"),
        ("unknit", "unknit"),
        ("unlearn", "unlearnt"),
        ("unsew", "unsewn/unsewed"),
        ("unsling", "unslung"),
        ("unspin", "unspun"),
        ("unstick", "unstuck"),
        ("unstring", "unstrung"),
        ("unswear", "unsworn"),
        ("unteach", "untaught"),
        ("unthink", "unthought"),
        ("unweave", "unwoven"),
        ("unwind", "unwound"),
        ("unwrite", "unwritten"),
        ("upbuild", "upbuilt"),
        ("uphold", "upheld"),
        ("uppercut", "uppercut"),
        ("uprise", "uprisen"),
        ("upset", "upset"),
        ("wake", "woken"),
        ("waylay", "waylaid"),
        ("wear", "worn"),
        ("weave", "woven"),
        ("wed", "wed"),
        ("weep", "wept"),
        ("wet", "wet"),
        ("win", "won"),
        ("wind", "wound"),
        ("withdraw", "withdrawn"),
        ("withhold", "withheld"),
        ("withstand", "withstood"),
        ("work", "worked/wrought"),
        ("wring", "wrung"),
        ("write", "written"),

        // Prefixed irregulars (sync with the past-tense table and rules.rs).
        ("foreknow", "foreknown"),
        ("foretell", "foretold"),
        ("miscast",  "miscast"),
        ("mischoose","mischosen"),
        ("misdeal",  "misdealt"),
        ("misdraw",  "misdrawn"),
        ("misgive",  "misgiven"),
        ("mishit",   "mishit"),
        ("misspend", "misspent"),
        ("offset",   "offset"),
        ("preset",   "preset"),
        ("crosscut", "crosscut"),
        ("outdrive", "outdriven"),
        ("outeat",   "outeaten"),
        ("outfly",   "outflown"),
        ("outhit",   "outhit"),
        ("outride",  "outridden"),
        ("overbear", "overborne"),
        ("overblow", "overblown"),
        ("overbuild","overbuilt"),
        ("overbuy",  "overbought"),
        ("overcast", "overcast"),
        ("overfly",  "overflown"),
        ("overgrow", "overgrown"),
        ("overleap", "overleapt"),
        ("overspend","overspent"),
        ("overstrike","overstruck"),
        ("overthink","overthought"),
        ("rebroadcast","rebroadcast"),
        ("recut",    "recut"),
        ("redraw",   "redrawn"),
        ("refeed",   "refed"),
        ("refight",  "refought"),
        ("refreeze", "refrozen"),
        ("regrind",  "reground"),
        ("regrow",   "regrown"),
        ("rehang",   "rehung"),
        ("relight",  "relit"),
        ("remeet",   "remet"),
        ("reshoot",  "reshot"),
        ("restring", "restrung"),
        ("reweave",  "rewoven"),
        ("rewed",    "rewed"),
        ("unmake",   "unmade"),
        ("unshoe",   "unshod"),
];

pub fn load_irregular_verbs(lexicon: &mut Lexicon) {
    for &(base, third, past) in IRREGULARS {
        // A slash entry ("was/were", "bid/bade") lists two surface forms.
        lexicon.add_word(base,  WordType::VerbBase);
        lexicon.add_word(base,  WordType::VerbPl);
        lexicon.add_word(third, WordType::VerbSg);
        for p in past.split('/') {
            lexicon.add_word(p, WordType::VerbPast);
        }
    }

    for &(_base, participle) in PAST_PARTICIPLES {
        lexicon.add_word(participle, WordType::VerbPast);
    }
}

/// Every irregular past-participle surface form (the forms that can head a
/// passive / perfect and thus a reduced relative). A verb missing from the
/// participle-differs table shares its simple-past form, so that form is
/// included too.
static PARTICIPLE_FORMS: Lazy<HashSet<String>> = Lazy::new(|| {
    let mut differs: HashSet<&str> = HashSet::new();
    let mut set: HashSet<String> = HashSet::new();
    for &(base, participle) in PAST_PARTICIPLES {
        differs.insert(base);
        for p in participle.split('/') {
            set.insert(p.to_string());
        }
    }
    // For verbs whose participle is NOT separately listed, the simple past IS
    // the participle ("slept", "sold", "kept"), so treat those past forms as
    // participles.
    for &(base, _third, past) in IRREGULARS {
        if !differs.contains(base) {
            for p in past.split('/') {
                set.insert(p.to_string());
            }
        }
    }
    set
});

/// Simple-past forms of strong verbs whose participle differs ("ran"→"run",
/// "sang"→"sung", "wrote"→"written"). Built as the past forms that are NOT
/// participle forms.
static SIMPLE_PAST_ONLY: Lazy<HashSet<String>> = Lazy::new(|| {
    let mut set: HashSet<String> = HashSet::new();
    for &(_base, _third, past) in IRREGULARS {
        for p in past.split('/') {
            if !PARTICIPLE_FORMS.contains(p) {
                set.insert(p.to_string());
            }
        }
    }
    set
});

/// True when `word` is an irregular SIMPLE-PAST form that is not also a valid
/// past participle — e.g. "ran", "sang", "wrote", "drank", "began". Such a form
/// cannot head a passive reduced relative ("the dog ran" is not "the dog [that
/// was] ran"), unlike a real participle ("the man hired", "the book written").
pub fn is_simple_past_only(word: &str) -> bool {
    SIMPLE_PAST_ONLY.contains(&word.to_lowercase())
}

/// Participle surface forms of strong verbs whose participle DIFFERS from the
/// simple past AND is not itself a valid simple-past form of any verb — e.g.
/// "seen", "gone", "eaten", "taken", "written", "begun", "done", "been". Such a
/// form cannot stand as a finite past-tense verb on its own ("I seen it" is
/// wrong for "I saw it" / "I have seen it"); it requires a perfect/passive
/// auxiliary. Forms whose participle equals the simple past ("slept", "bent",
/// "bet") are excluded, so they remain legitimate finite pasts.
static PARTICIPLE_ONLY: Lazy<HashSet<String>> = Lazy::new(|| {
    let mut past_forms: HashSet<String> = HashSet::new();
    for &(_base, _third, past) in IRREGULARS {
        for p in past.split('/') {
            past_forms.insert(p.to_string());
        }
    }
    let mut set: HashSet<String> = HashSet::new();
    for &(base, participle) in PAST_PARTICIPLES {
        for p in participle.split('/') {
            // Exclude a participle that is ALSO the base/present form ("become",
            // "come", "run", "overcome"): "we become silent", "they run daily"
            // are valid PRESENT tense, so such a form must never be flagged as a
            // stranded participle even when the resolver tags it VerbPast.
            if !past_forms.contains(p) && p != base {
                set.insert(p.to_string());
            }
        }
    }
    set
});

/// Verbs whose SIMPLE PAST is spelled exactly like the base form: read, put,
/// cut, set, hit, cost, quit, let, shut, spread, hurt, burst, cast. For these
/// the same surface form is both present and past, so a 3sg subject ("he read",
/// "she cut") forces the past reading — nothing else is coherent.
///
/// Deliberately built from the simple-past column, NOT from "does this word have
/// any VerbPast reading". That looser test also catches verbs whose PARTICIPLE
/// equals the base (run/ran/run, come/came/come, become, overcome), and for
/// those the simple past differs — so "She run quickly." is a genuine agreement
/// error and must stay rejected. That exact regression is guarded by
/// `regression_known_verdicts` in tests/new_patterns.rs.
static BASE_EQUALS_PAST: Lazy<HashSet<String>> = Lazy::new(|| {
    let mut set = HashSet::new();
    for &(base, _third, past) in IRREGULARS {
        for p in past.split('/') {
            if p == base {
                set.insert(base.to_string());
            }
        }
    }
    set
});

/// True when `word`'s simple past is identical to its base form (see
/// [`BASE_EQUALS_PAST`]).
pub fn base_equals_past(word: &str) -> bool {
    BASE_EQUALS_PAST.contains(&word.to_lowercase())
}

/// True when `word` is a participle-only form (see `PARTICIPLE_ONLY`): a past
/// participle that is never a valid simple past NOR a base/present form, so it
/// needs an auxiliary.
pub fn is_participle_only(word: &str) -> bool {
    PARTICIPLE_ONLY.contains(&word.to_lowercase())
}

// base -> simple past (first slash variant), from the IRREGULARS table.
static BASE_TO_PAST: Lazy<HashMap<&'static str, &'static str>> = Lazy::new(|| {
    let mut m = HashMap::new();
    for &(base, _third, past) in IRREGULARS {
        let first = past.split('/').next().unwrap_or(past);
        m.entry(base).or_insert(first);
    }
    m
});

/// The past participle a mis-used simple past should have become in a perfect:
/// "saw" -> "seen", "went" -> "gone", "ate" -> "eaten". None when unknown.
pub fn participle_of_past(word: &str) -> Option<&'static str> {
    let w = word.to_lowercase();
    for &(base, participle) in PAST_PARTICIPLES {
        if let Some(past) = BASE_TO_PAST.get(base) {
            if past.split('/').any(|p| p == w) {
                return participle.split('/').next();
            }
        }
    }
    None
}

// Irregular past / participle surface form -> base. First writer wins, so a
// form that is also another verb's base ("lay") keeps its first mapping.
static FORM_TO_BASE: Lazy<HashMap<&'static str, &'static str>> = Lazy::new(|| {
    let mut m = HashMap::new();
    for &(base, _third, past) in IRREGULARS {
        for p in past.split('/') {
            m.entry(p).or_insert(base);
        }
    }
    for &(base, participle) in PAST_PARTICIPLES {
        for p in participle.split('/') {
            m.entry(p).or_insert(base);
        }
    }
    m
});

/// The base form behind an irregular past or participle: "sent" -> "send",
/// "taught" -> "teach", "given" -> "give". None for regular or unknown forms.
///
/// This is the single source of truth for backwards lemmatization. The semantic
/// selectional tiers key on base forms, so before this existed each tier
/// silently did nothing in the past tense unless its verb happened to appear in
/// a hand-copied table over in `semantics/coherence.rs` — which is how the whole
/// recipient tier came to be dead for "sent", "gave" and "taught".
/// Irregular verbs that ALSO take a perfectly good regular "-ed" past.
///
/// The table above records one past per verb, so it says `dream -> dreamt` and
/// nothing else — but "dreamed" is ordinary English, as are "learned",
/// "burned", "spelled", "leaped", "kneeled". Without this list a guard keyed on
/// "the stem is irregular" would reject all of them.
///
/// Several here differ in MEANING rather than register and must never be
/// flagged: "hanged" (executed) vs "hung", "lighted" vs "lit", "shined" (polished)
/// vs "shone", "wetted"/"fitted"/"knitted". When in doubt a verb belongs on this
/// list — a false reject on real prose costs far more than a missed non-word.
const DUAL_PAST: &[&str] = &[
    "dream", "learn", "burn", "spell", "leap", "kneel", "smell", "spill",
    "spoil", "lean", "dwell", "hang", "wake", "shine", "speed", "plead",
    "light", "prove", "thrive", "strive", "knit", "wed", "sweat", "bet",
    "quit", "fit", "wet", "dive", "dare", "weave", "hew", "sew", "saw",
    "bid", "broadcast", "forecast", "input", "output", "misspell", "spoilt",
    // HOMOGRAPH verbs: two senses, two pasts, and the table records only one.
    // "lie" is lay when you recline and LIED when you deceive; "wind" is wound
    // when you coil and WINDED when you knock the breath out; "ring" is rang
    // when a bell does it and RINGED when you encircle. Missing these rejected
    // "The fact that he lied matters." — caught by the pattern-coverage report,
    // which is exactly what CLAUDE.md says to re-check after a tagging change.
    "lie", "wind", "ring", "cost", "cast", "grind", "string", "wound",
    "abide", "chide", "cleave", "clothe", "geld", "gird", "shear", "slay",
    "smite", "speed", "stave", "sweep", "swell", "thrust", "wont",
];

/// True when `word` is an INVENTED regular past — "runned", "goed", "eated",
/// "hitted". Its stem is an irregular verb whose recorded past is something
/// else entirely, so the "-ed" form is a non-word.
///
/// The mirror of `nouns::is_invalid_s_plural`, and for the same reason: the
/// dynamic "-ed" detector will happily manufacture a past for any base, so
/// something has to say which bases do not take one.
///
/// Conservative by construction. It only fires when the stem is in the
/// irregular table AND the table's own past forms do not include this word AND
/// the stem is not a known dual-past verb. Anything it cannot place is left
/// alone, because the "-ed" detector also produces every REGULAR past in the
/// language and a false reject there is far more expensive than a missed
/// non-word.
pub fn is_invalid_ed_past(word: &str) -> bool {
    let w = word.to_lowercase();
    if !w.ends_with("ed") || w.len() < 4 {
        return false;
    }
    let stem = &w[..w.len() - 2];
    // The ways a regular past is built, run backwards.
    let mut candidates = vec![stem.to_string(), format!("{stem}e")];
    // doubled consonant: "hitted" -> "hitt" -> "hit"
    if stem.len() > 1 && stem.chars().last() == stem.chars().rev().nth(1) {
        candidates.push(stem[..stem.len() - 1].to_string());
    }
    // "-ied": "tried" -> "tri" -> "try"
    if let Some(front) = stem.strip_suffix('i') {
        candidates.push(format!("{front}y"));
    }

    for base in candidates {
        if DUAL_PAST.contains(&base.as_str()) {
            return false;
        }
        if let Some(&(_, _, pasts)) = IRREGULARS.iter().find(|(b, _, _)| *b == base) {
            // The table stores alternatives slash-separated ("dared/durst").
            let recorded_ok = pasts.split('/').any(|p| p.trim() == w);
            if !recorded_ok {
                return true;
            }
        }
    }
    false
}

/// For an invented regular past ("goed", "runned", "eated"): the verb it was
/// built on and that verb's real past — ("go", "went"). None for any word
/// `is_invalid_ed_past` does not reject. Lets a caller SAY what is wrong
/// rather than only that the word is unknown.
pub fn correct_invented_past(word: &str) -> Option<(&'static str, &'static str)> {
    if !is_invalid_ed_past(word) {
        return None;
    }
    let w = word.to_lowercase();
    let stem = &w[..w.len() - 2];
    let mut candidates = vec![stem.to_string(), format!("{stem}e")];
    if stem.len() > 1 && stem.chars().last() == stem.chars().rev().nth(1) {
        candidates.push(stem[..stem.len() - 1].to_string());
    }
    if let Some(front) = stem.strip_suffix('i') {
        candidates.push(format!("{front}y"));
    }
    candidates.iter().find_map(|c| {
        IRREGULARS.iter().find(|(b, _, _)| b == c).map(|&(b, _, pasts)| {
            (b, pasts.split('/').next().unwrap_or(pasts).trim())
        })
    })
}

/// True when `word` is an irregular PAST PARTICIPLE ("gone", "eaten", and the
/// ones identical to their base: "come", "run", "put"). Regular -ed forms are
/// the caller's to recognise.
pub fn is_irregular_participle(word: &str) -> bool {
    let w = word.to_lowercase();
    PAST_PARTICIPLES.iter().any(|&(_, p)| p.split('/').any(|x| x == w))
}

/// The irregular past participle of `base` ("go" -> "gone"), or None.
/// The third-singular and past forms of an irregular verb, from the same
/// table that registers them. None for a regular verb.
pub fn forms_of(base: &str) -> Option<(&'static str, &'static str)> {
    IRREGULARS.iter().find(|&&(b, _, _)| b == base).map(|&(_, t, p)| (t, p))
}

pub fn participle_of_base(base: &str) -> Option<&'static str> {
    let b = base.to_lowercase();
    PAST_PARTICIPLES.iter().find(|&&(x, _)| x == b).and_then(|&(_, p)| p.split('/').next())
}

pub fn base_of_irregular(word: &str) -> Option<&'static str> {
    FORM_TO_BASE.get(word.to_lowercase().as_str()).copied()
}

/// The simple past a bare participle should have been: "seen" -> "saw",
/// "gone" -> "went", "eaten" -> "ate". None when unknown.
pub fn past_of_participle(word: &str) -> Option<&'static str> {
    let w = word.to_lowercase();
    for &(base, participle) in PAST_PARTICIPLES {
        if participle.split('/').any(|p| p == w) {
            if let Some(past) = BASE_TO_PAST.get(base) {
                return Some(past);
            }
        }
    }
    None
}
#[cfg(test)]
mod tests {
    use super::*;

    /// A verb listed with a regular "-ed" past ("worked/wrought", "showed")
    /// also takes it as a participle: "had worked", "has showed". The
    /// participle table once listed only the strong form, so the perfect check
    /// rejected "She had worked hard." and suggested "wrought".
    #[test]
    fn a_regular_past_is_also_a_participle() {
        for &(base, _third, past) in IRREGULARS {
            let Some(&(_, participles)) = PAST_PARTICIPLES.iter().find(|&&(b, _)| b == base) else {
                continue;
            };
            for p in past.split('/').filter(|p| p.ends_with("ed")) {
                assert!(
                    participles.split('/').any(|q| q == p),
                    "{base}: the past '{p}' is missing from its participles '{participles}'"
                );
            }
        }
        assert_eq!(participle_of_base("work"), Some("worked"));
    }
}
