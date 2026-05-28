// lexicon/verbs/irregular.rs - Irregular verb table (expanded)

use super::super::{Lexicon, WordType};

pub fn load_irregular_verbs(lexicon: &mut Lexicon) {
    let irregulars: Vec<(&str, &str, &str)> = vec![
        // ("base", "third_person_sg", "past")
        ("do",    "does",   "did"),
        ("have",  "has",    "had"),
        ("go",    "goes",   "went"),
        ("see",   "sees",   "saw"),
        ("run",   "runs",   "ran"),
        ("eat",   "eats",   "ate"),
        ("drink", "drinks", "drank"),
        ("buy",   "buys",   "bought"),
        ("bring", "brings", "brought"),
        ("begin", "begins", "began"),
        ("come",  "comes",  "came"),
        ("give",  "gives",  "gave"),
        ("take",  "takes",  "took"),
        ("get",   "gets",   "got"),
        ("make",  "makes",  "made"),
        ("say",   "says",   "said"),
        ("think", "thinks", "thought"),
        ("know",  "knows",  "knew"),
        ("sing",  "sings",  "sang"),
        ("fly",   "flies",  "flew"),
        ("swim",  "swims",  "swam"),
        ("write", "writes", "wrote"),
        ("read",  "reads",  "read"),
        ("speak", "speaks", "spoke"),
        ("break", "breaks", "broke"),
        ("choose", "chooses", "chose"),
        ("drive", "drives", "drove"),
        ("fall",  "falls",  "fell"),
        ("forget", "forgets", "forgot"),
        ("freeze", "freezes", "froze"),
        ("grow",  "grows",  "grew"),
        ("hide",  "hides",  "hid"),
        ("ride",  "rides",  "rode"),
        ("ring",  "rings",  "rang"),
        ("rise",  "rises",  "rose"),
        ("shake", "shakes", "shook"),
        ("shoot", "shoots", "shot"),
        ("shrink", "shrinks", "shrank"),
        ("sink",  "sinks",  "sank"),
        ("sit",   "sits",   "sat"),
        ("sleep", "sleeps", "slept"),
        ("steal", "steals", "stole"),
        ("stick", "sticks", "stuck"),
        ("strike", "strikes", "struck"),
        ("sweep", "sweeps", "swept"),
        ("swing", "swings", "swung"),
        ("teach", "teaches", "taught"),
        ("tear",  "tears",  "tore"),
        ("tell",  "tells",  "told"),
        ("throw", "throws", "threw"),
        ("understand", "understands", "understood"),
        ("wake",  "wakes",  "woke"),
        ("wear",  "wears",  "wore"),
        ("win",   "wins",   "won"),
        ("wind",  "winds",  "wound"),
        ("withdraw", "withdraws", "withdrew"),
    ];

    for (base, third, past) in irregulars {
        lexicon.add_word(base,  WordType::VerbBase);
        lexicon.add_word(base,  WordType::VerbPl);
        lexicon.add_word(third, WordType::VerbSg);
        lexicon.add_word(past,  WordType::VerbPast);
    }
    
    // Also add past participles (same as past for most, but some differ)
    let past_participles: Vec<(&str, &str)> = vec![
        ("go", "gone"),
        ("see", "seen"),
        ("eat", "eaten"),
        ("drink", "drunk"),
        ("sing", "sung"),
        ("fly", "flown"),
        ("swim", "swum"),
        ("write", "written"),
        ("speak", "spoken"),
        ("break", "broken"),
        ("choose", "chosen"),
        ("drive", "driven"),
        ("fall", "fallen"),
        ("forget", "forgotten"),
        ("freeze", "frozen"),
        ("grow", "grown"),
        ("hide", "hidden"),
        ("ride", "ridden"),
        ("ring", "rung"),
        ("rise", "risen"),
        ("shake", "shaken"),
        ("shoot", "shot"),
        ("shrink", "shrunk"),
        ("sink", "sunk"),
        ("steal", "stolen"),
        ("tear", "torn"),
        ("throw", "thrown"),
        ("wake", "woken"),
        ("wear", "worn"),
        ("withdraw", "withdrawn"),
    ];
    
    for (base, participle) in past_participles {
        lexicon.add_word(participle, WordType::VerbPast);
    }
}