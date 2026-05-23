// lexicon/verbs/sublexicon.rs - All verb sublexicons

use super::super::{Lexicon, WordType};

pub fn load_sublexicons(lexicon: &mut Lexicon) {
    load_a_verbs(lexicon);
    load_b_verbs(lexicon);
    load_c_verbs(lexicon);
    load_d_verbs(lexicon);
    load_e_verbs(lexicon);
    load_f_verbs(lexicon);
    load_g_verbs(lexicon);
    load_h_verbs(lexicon);
    load_i_verbs(lexicon);
    load_j_verbs(lexicon);
    load_k_verbs(lexicon);
    load_l_verbs(lexicon);
    load_m_verbs(lexicon);
    load_n_verbs(lexicon);
    load_o_verbs(lexicon);
    load_p_verbs(lexicon);
    load_q_verbs(lexicon);
    load_r_verbs(lexicon);
    load_s_verbs(lexicon);
    load_t_verbs(lexicon);
    load_u_verbs(lexicon);
    load_v_verbs(lexicon);
    load_w_verbs(lexicon);
    load_x_verbs(lexicon);
    load_y_verbs(lexicon);
    load_z_verbs(lexicon);
}

// Base verbs only - suffixes handled dynamically
fn add_base_verb(lexicon: &mut Lexicon, base: &str) {
    lexicon.add_word(base, WordType::VerbBase);
    lexicon.add_word(base, WordType::VerbPl);
}

fn load_a_verbs(lexicon: &mut Lexicon) {
    let verbs = vec![
        "abandon", "abide", "abolish", "absorb", "accept", "accuse", "achieve",
        "acknowledge", "acquire", "act", "add", "address", "adjust", "admire",
        "admit", "adopt", "advance", "advise", "affect", "affirm", "afford",
        "agree", "aim", "alert", "allow", "alter", "amaze", "amount", "analyze",
        "announce", "annoy", "answer", "anticipate", "apologize", "appeal",
        "appear", "apply", "appoint", "appreciate", "approach", "approve",
        "argue", "arise", "arrange", "arrive", "ask", "assemble", "assess",
        "assign", "assist", "assume", "assure", "attach", "attack", "attempt",
        "attend", "attract", "audit", "avoid", "award",
    ];
    for verb in verbs {
        add_base_verb(lexicon, verb);
    }
}

fn load_b_verbs(lexicon: &mut Lexicon) {
    let verbs = vec![
        "bake", "balance", "ban", "bang", "bare", "bark", "base", "battle",
        "bear", "beat", "become", "beg", "begin", "behave", "believe", "belong",
        "bend", "benefit", "bet", "bid", "bind", "bite", "blame", "bleed",
        "bless", "blink", "block", "blow", "blush", "board", "boast", "boil",
        "book", "boost", "borrow", "bother", "bounce", "bow", "box", "brake",
        "branch", "breathe", "bribe", "bring", "broadcast", "bruise", "brush",
        "bubble", "buck", "budget", "build", "bump", "bunch", "burn", "burst",
        "bury", "bus", "bust", "buy", "buzz",
    ];
    for verb in verbs {
        add_base_verb(lexicon, verb);
    }
}

fn load_c_verbs(lexicon: &mut Lexicon) {
    let verbs = vec![
        "calculate", "call", "cancel", "care", "carry", "catch", "celebrate",
        "change", "charge", "chase", "chat", "check", "choose", "claim", "clean",
        "clear", "climb", "close", "collect", "come", "compare", "compete",
        "complain", "complete", "concentrate", "concern", "confirm", "connect",
        "consider", "consist", "contain", "continue", "control", "convince",
        "cook", "copy", "correct", "cost", "cough", "count", "cover", "crack",
        "crash", "crawl", "cross", "cry", "cycle",
    ];
    for verb in verbs {
        add_base_verb(lexicon, verb);
    }
}

fn load_d_verbs(lexicon: &mut Lexicon) {
    let verbs = vec![
        "dance", "decide", "decrease", "define", "deliver", "demand", "deny",
        "depend", "describe", "deserve", "design", "destroy", "determine",
        "develop", "die", "differ", "direct", "disappear", "discover", "discuss",
        "divide", "do", "draw", "dream", "dress", "drink", "drive", "drop",
    ];
    for verb in verbs {
        add_base_verb(lexicon, verb);
    }
}

fn load_e_verbs(lexicon: &mut Lexicon) {
    let verbs = vec![
        "earn", "eat", "edit", "educate", "embarrass", "employ", "empty",
        "enable", "encourage", "end", "enjoy", "enter", "entertain", "escape",
        "establish", "estimate", "evaluate", "examine", "exceed", "excite",
        "excuse", "exercise", "exist", "expand", "expect", "explain", "explode",
        "explore", "export", "express", "extend",
    ];
    for verb in verbs {
        add_base_verb(lexicon, verb);
    }
}

fn load_f_verbs(lexicon: &mut Lexicon) {
    let verbs = vec![
        "face", "fail", "fall", "fasten", "fax", "fear", "feed", "feel", "fight",
        "fill", "find", "finish", "fire", "fit", "fix", "fly", "focus", "fold",
        "follow", "fool", "forbid", "force", "forget", "forgive", "form",
        "forward", "freeze", "fry",
    ];
    for verb in verbs {
        add_base_verb(lexicon, verb);
    }
}

fn load_g_verbs(lexicon: &mut Lexicon) {
    let verbs = vec![
        "gain", "gather", "gaze", "generate", "get", "give", "glance", "go",
        "govern", "grab", "graduate", "grant", "greet", "grieve", "grow",
        "guarantee", "guard", "guess", "guide", "gulp",
    ];
    for verb in verbs {
        add_base_verb(lexicon, verb);
    }
}

fn load_h_verbs(lexicon: &mut Lexicon) {
    let verbs = vec![
        "halt", "hammer", "hand", "handle", "hang", "happen", "harass", "harm",
        "hate", "have", "head", "heal", "hear", "heat", "help", "hesitate",
        "hide", "hit", "hold", "hope", "hover", "hug", "hunt", "hurry", "hurt",
    ];
    for verb in verbs {
        add_base_verb(lexicon, verb);
    }
}

fn load_i_verbs(lexicon: &mut Lexicon) {
    let verbs = vec![
        "identify", "ignore", "imagine", "improve", "include", "increase",
        "indicate", "inform", "injure", "insist", "install", "intend",
        "introduce", "invite", "involve", "iron",
    ];
    for verb in verbs {
        add_base_verb(lexicon, verb);
    }
}

fn load_j_verbs(lexicon: &mut Lexicon) {
    let verbs = vec!["jail", "jam", "jog", "join", "joke", "judge", "jump", "justify"];
    for verb in verbs {
        add_base_verb(lexicon, verb);
    }
}

fn load_k_verbs(lexicon: &mut Lexicon) {
    let verbs = vec!["keep", "kick", "kid", "kill", "kiss", "kneel", "knit", "knock", "know"];
    for verb in verbs {
        add_base_verb(lexicon, verb);
    }
}

fn load_l_verbs(lexicon: &mut Lexicon) {
    let verbs = vec![
        "label", "labor", "lack", "land", "last", "laugh", "launch", "lay",
        "lead", "learn", "leave", "lecture", "lend", "let", "level", "license",
        "lick", "lie", "lift", "light", "like", "list", "listen", "live", "load",
        "lock", "long", "look", "lose", "love",
    ];
    for verb in verbs {
        add_base_verb(lexicon, verb);
    }
}

fn load_m_verbs(lexicon: &mut Lexicon) {
    let verbs = vec![
        "make", "manage", "march", "mark", "marry", "match", "matter", "mean",
        "measure", "meet", "melt", "mention", "mess", "mind", "miss", "mix",
        "move", "multiply", "murder",
    ];
    for verb in verbs {
        add_base_verb(lexicon, verb);
    }
}

fn load_n_verbs(lexicon: &mut Lexicon) {
    let verbs = vec![
        "nail", "name", "need", "neglect", "negotiate", "nod", "note", "notice", "number",
    ];
    for verb in verbs {
        add_base_verb(lexicon, verb);
    }
}

fn load_o_verbs(lexicon: &mut Lexicon) {
    let verbs = vec![
        "obey", "object", "oblige", "observe", "obtain", "occur", "offend",
        "offer", "open", "operate", "order", "organize", "overcome", "overlook",
        "owe", "own",
    ];
    for verb in verbs {
        add_base_verb(lexicon, verb);
    }
}

fn load_p_verbs(lexicon: &mut Lexicon) {
    let verbs = vec![
        "pack", "paint", "park", "participate", "pass", "pay", "perform",
        "permit", "persuade", "phone", "pick", "place", "plan", "plant", "play",
        "please", "plug", "point", "post", "pour", "practice", "pray", "prefer",
        "prepare", "present", "press", "prevent", "promise", "protect", "prove",
        "pull", "pump", "punch", "punish", "purchase", "push", "put",
    ];
    for verb in verbs {
        add_base_verb(lexicon, verb);
    }
}

fn load_q_verbs(lexicon: &mut Lexicon) {
    let verbs = vec!["qualify", "question", "queue", "quit"];
    for verb in verbs {
        add_base_verb(lexicon, verb);
    }
}

fn load_r_verbs(lexicon: &mut Lexicon) {
    let verbs = vec![
        "race", "rain", "raise", "reach", "read", "realize", "receive",
        "recognize", "record", "reduce", "refer", "reflect", "refuse", "regret",
        "relate", "relax", "release", "remember", "remove", "rent", "repeat",
        "replace", "reply", "report", "request", "rescue", "rest", "return",
        "reveal", "ring", "rise", "risk", "roll", "rub", "ruin", "rule", "run", "rush",
    ];
    for verb in verbs {
        add_base_verb(lexicon, verb);
    }
}

fn load_s_verbs(lexicon: &mut Lexicon) {
    let verbs = vec![
        "sail", "save", "say", "see", "seek", "sell", "send", "serve", "set",
        "settle", "shake", "share", "shelter", "shine", "shoot", "shop", "show",
        "sign", "sing", "sink", "sit", "sleep", "slide", "slip", "smell", "smile",
        "smoke", "sort", "sound", "speak", "spell", "spend", "spill", "split",
        "spoil", "spread", "stand", "start", "stay", "steal", "stick", "stir",
        "stop", "study", "succeed", "suffer", "suggest", "summon", "supply",
        "support", "suppose", "surprise", "surround", "swear", "sweep", "swim", "swing",
    ];
    for verb in verbs {
        add_base_verb(lexicon, verb);
    }
}

fn load_t_verbs(lexicon: &mut Lexicon) {
    let verbs = vec![
        "take", "talk", "taste", "teach", "tear", "tell", "test", "thank",
        "think", "throw", "tie", "tip", "tire", "touch", "tour", "trade",
        "train", "transfer", "travel", "treat", "trust", "try", "turn", "type",
    ];
    for verb in verbs {
        add_base_verb(lexicon, verb);
    }
}

fn load_u_verbs(lexicon: &mut Lexicon) {
    let verbs = vec![
        "understand", "undo", "unite", "unlock", "unpack", "unwind", "update", "use",
    ];
    for verb in verbs {
        add_base_verb(lexicon, verb);
    }
}

fn load_v_verbs(lexicon: &mut Lexicon) {
    let verbs = vec!["value", "verify", "visit", "voice", "vote"];
    for verb in verbs {
        add_base_verb(lexicon, verb);
    }
}

fn load_w_verbs(lexicon: &mut Lexicon) {
    let verbs = vec![
        "wait", "wake", "walk", "want", "warm", "warn", "wash", "waste", "watch",
        "wave", "weigh", "welcome", "wet", "whisper", "win", "wind", "wink",
        "wish", "withdraw", "wonder", "work", "worry", "wrap", "write",
    ];
    for verb in verbs {
        add_base_verb(lexicon, verb);
    }
}

fn load_x_verbs(lexicon: &mut Lexicon) {
    let verbs = vec!["xerox", "xray"];
    for verb in verbs {
        add_base_verb(lexicon, verb);
    }
}

fn load_y_verbs(lexicon: &mut Lexicon) {
    let verbs = vec!["yawn", "yell", "yield"];
    for verb in verbs {
        add_base_verb(lexicon, verb);
    }
}

fn load_z_verbs(lexicon: &mut Lexicon) {
    let verbs = vec!["zigzag", "zip", "zoom"];
    for verb in verbs {
        add_base_verb(lexicon, verb);
    }
}