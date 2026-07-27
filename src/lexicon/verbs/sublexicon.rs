// lexicon/verbs/sublexicon.rs - All verb sublexicons (regular verbs only)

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
    load_extra_verbs(lexicon);
}

// Base verbs only - suffixes handled dynamically
fn add_base_verb(lexicon: &mut Lexicon, base: &str) {
    lexicon.add_word(base, WordType::VerbBase);
    lexicon.add_word(base, WordType::VerbPl);
}

// Vivid traditional verbs plus modern/digital coinages, mirrored from the
// thesaurus expansion in thesaurus/verbs/. Kept in one place (rather than the
// per-letter loaders) since they are a single coherent batch.
fn load_extra_verbs(lexicon: &mut Lexicon) {
    let verbs = vec![
        "blubber", "barrel", "biohack", "benchmark", "catfish", "dally",
        "doomscroll", "deprioritize", "deplatform", "demonetize", "downvote",
        "downcycle", "declutter", "facetime", "gamify", "gaslight", "geofence",
        "greenwash", "gatekeep", "hashtag", "jailbreak", "lifehack", "livetweet",
        "mansplain", "microdose", "moonwalk", "onboard", "offboard", "recoil",
        "retweet", "resubscribe", "snigger", "screencast", "shadowban",
        "subtweet", "sideload", "sportswash", "spitball", "soundcheck",
        "sideline", "unfollow", "upvote", "videocall", "vlog",
        // Vocab-dump harvest (2026-06-24): base verbs whose -ed/-ing forms tagged
        // Unknown in the history_files corpus (the base was absent, so the dynamic
        // suffix handling had nothing to attach to). Adding the base auto-enables
        // -s/-ed/-ing. Some already exist as noun/adjective; the verb reading is
        // additive.
        "represent", "recommend", "undermine", "outweigh", "conflate",
        "foreshadow", "constitute", "culminate", "debate", "distance",
        "engineer", "obscure", "outline", "parallel", "sterilize", "stylize",
        "surveil", "batter", "cable", "headquarter", "interconnect", "germanize",
        "racialize", "apprentice", "firebomb", "deadlock", "sear",
        // Second verb-harvest pass (count-1 -ed/-ing bases).
        "retry", "outgun", "plough", "refound", "barb", "bog", "forest",
    ];
    for verb in verbs {
        add_base_verb(lexicon, verb);
    }
}

fn load_a_verbs(lexicon: &mut Lexicon) {
    let verbs = vec![
        // British spelling of an existing verb (apologize) — the tier lists
        // name it, but it was Unknown to the tagger.
        "apologise",
        "acculturate", "actuate", "adjure", "apostrophize", "appertain",
        "aspirate", "atomize", "attune", "auscultate",
        "accede", "acclimate", "adduce", "adulterate", "adumbrate", "aggrandize",
        "amortize", "apprise", "arrogate", "asphyxiate", "atrophy", "attenuate", "augur",
        "abandon", "abase", "abate", "abbreviate", "abdicate", "abduct", "abet", "abhor",
        "abolish", "abominate", "abort", "abound", "abrade", "abridge", "abrogate", "abscond",
        "absorb", "abstain", "abuse", "accelerate", "accent", "accept", "access", "acclaim",
        "accommodate", "accompany", "accomplish", "accord", "accost", "account", "accredit",
        "accrue", "accumulate", "accuse", "accustom", "achieve", "acknowledge", "acquaint",
        "acquiesce", "acquire", "acquit", "act", "activate", "actualize", "adapt", "add",
        "address", "adhere", "adjourn", "adjudicate", "adjust", "administer", "admire",
        "admit", "admonish", "adopt", "adore", "adorn", "adulate", "advance", "advertise",
        "advise", "advocate", "aerate", "affect", "affiliate", "affirm", "affix", "afflict",
        "afford", "affront", "aggravate", "aggregate", "agitate", "agonize", "agree", "aid",
        "ail", "aim", "air", "alarm", "alert", "alienate", "align", "allay", "allege",
        "alleviate", "allocate", "allot", "allow", "allude", "allure", "ally", "alter",
        "alternate", "amalgamate", "amass", "amaze", "amble", "ambush", "ameliorate", "amend",
        "amplify", "amputate", "amuse", "analyze", "anchor", "anger", "angle", "animate",
        "annex", "annihilate", "annotate", "announce", "annoy", "annul", "anoint", "answer",
        "antagonize", "anticipate", "apologize", "appall", "appeal", "appear", "appease",
        "applaud", "apply", "appoint", "apportion", "appraise", "appreciate", "apprehend",
        "approach", "appropriate", "approve", "approximate", "arbitrate", "argue", "arm",
        "arouse", "arraign", "arrange", "array", "arrest", "arrive", "articulate", "ascend",
        "ascertain", "ascribe", "ask", "aspire", "assail", "assassinate", "assault", "assay",
        "assemble", "assent", "assert", "assess", "assign", "assimilate", "assist", "associate",
        "assuage", "assume", "assure", "astonish", "astound", "attach", "attack", "attain",
        "attempt", "attend", "attest", "attract", "attribute", "auction", "audit", "audition",
        "augment", "authenticate", "author", "authorize", "avail", "avenge", "avert", "avoid", "avow",
        "await", "award", "awe",
    ];
    for verb in verbs {
        add_base_verb(lexicon, verb);
    }
}

fn load_b_verbs(lexicon: &mut Lexicon) {
    let verbs = vec![
        "bellyache", "besot", "bestir", "bloviate",
        "backpedal", "bamboozle", "bandy", "bankroll", "betoken", "bivouac",
        "blandish", "bootstrap", "bushwhack",
        "babble", "baby", "back", "backfire", "backspace", "backtrack", "baffle", "bag",
        "bail", "bait", "bake", "balance", "balk", "balloon", "ballot", "ban", "band",
        "bandage", "bang", "banish", "bank", "bankrupt", "banter", "bar", "barbecue", "bare",
        "bargain", "barge", "bark", "barrage", "barricade", "barter", "base", "bash", "bask",
        "baptize", "baptise", "baste", "bat", "batch", "bathe", "battle", "bawl", "bay", "beam",
        "beautify", "becalm", "bedaub", "bedazzle", "bedevil", "befit", "befriend", "beg",
        "begrudge", "beguile", "behave", "behead", "belabor", "belch", "belie", "believe",
        "belittle", "bellow", "belong", "bemoan", "bemuse", "benefit", "benumb", "bequeath",
        "bereave", "besmirch", "bestow", "betray", "better", "bewail", "beware", "bewilder",
        "bewitch", "bilk", "bill", "binge", "bisect", "blacken", "blacklist", "blackmail",
        "blame", "blank", "blare", "blaspheme", "blast", "blaze", "bleach", "bleat", "blemish",
        "blend", "bless", "blight", "blind", "blink", "blister", "bloat", "block", "blockade",
        "blog", "bloody", "bloom", "blossom", "blot", "bludgeon", "bluff", "blunder", "blunt",
        "blur", "blurt", "blush", "board", "boast", "boat", "bob", "bode", "boggle", "boil",
        "bolster", "bolt", "bomb", "bombard", "bond", "bone", "bonk", "boo", "book", "boom",
        "boomerang", "boost", "boot", "border", "bore", "borrow", "boss", "bother", "bottle",
        "bottom", "bounce", "bound", "bow", "bowdlerize", "bowl", "box", "boycott", "brace",
        "brag", "braid", "brain", "brainstorm", "brake", "branch", "brand", "brandish", "brave",
        "brawl", "bray", "brazen", "breach", "breakfast", "breastfeed", "breathe", "breeze", "brew",
        "bribe", "bridge", "bridle", "brief", "brighten", "brim", "bristle", "broadcast",
        "broaden", "broil", "broker", "bronze", "brood", "brown", "browse", "bruise", "brush",
        "brutalize", "bubble", "buck", "bucket", "buckle", "bud", "budge", "buff",
        "buffer", "buffet", "bug", "bulge", "bulk", "bulldoze", "bully", "bump", "bunch",
        "bundle", "bungle", "bunk", "buoy", "burden", "burgle", "burn", "burp", "burrow",
        "bury", "bus", "bust", "bustle", "busy", "butcher", "butt", "butter",
        "button", "buzz", "bypass", "byplay",
    ];
    for verb in verbs {
        add_base_verb(lexicon, verb);
    }
}

fn load_c_verbs(lexicon: &mut Lexicon) {
    let verbs = vec![
        "calcify", "caparison", "careen", "castrate", "catechize", "cavort",
        "chamfer", "channelize", "chivvy", "coarsen", "consort", "coruscate",
        "cozen", "crenellate",
        "cauterize", "cavil", "concatenate", "conciliate", "countenance",
        "cackle", "cage", "cake", "calculate", "call", "calm", "camouflage", "camp", "campaign", "cancel",
        "candle", "cane", "cannon", "canoe", "canonize", "canter", "cap",
        "capitalize", "capitulate", "capsize", "captain", "captivate", "capture", "caravan",
        "carbonate", "card", "care", "caress", "caricature", "carjack", "carmine", "carnage",
        "carol", "carp", "carry", "cart", "carve", "cascade", "case", "cash",
        "cask", "castigate", "castle", "casualty", "catalog", "catalyze", "catapult",
        "categorize", "cater", "catnap", "caucus", "caulk", "cause", "caution", "cave", "caw",
        "cease", "cede", "celebrate", "cement", "censor", "censure", "center", "centralize",
        "certify", "chain", "chair", "challenge", "champ", "champion", "chance",
        "change", "channel", "chant", "chap", "characterize", "charge", "charm", "chart",
        "charter", "chase", "chat", "chatter", "cheapen", "cheat", "check", "checker", "cheer",
        "cheese", "cheerlead", "cherish", "chew", "chomp", "chill", "chime", "chip", "chirp",
        "chisel", "chitchat", "choke", "chop", "choreograph", "chortle", "christen",
        "chronicle", "chuckle", "chug", "churn", "cinch", "circle", "circulate", "circumcise",
        "circumnavigate", "circumscribe", "cite", "civilize", "clack", "claim", "clamber",
        "clamor", "clamp", "clang", "clank", "clap", "clarify", "clash", "clasp",
        "classify", "clatter", "claw", "clean", "cleanse", "clear", "cleave", "clench",
        "click", "climb", "clinch", "clink", "clip", "cloak", "clock", "clog", "clone", "close",
        "clothe", "cloud", "clout", "clown", "club", "cluck", "clue", "clump", "clutch", "coach",
        "coagulate", "coalesce", "coast", "coat", "coax", "cobble", "cock", "coddle",
        "code", "codify", "coerce", "coexist", "cogitate", "cohabit", "cohere", "coil",
        "coin", "coincide", "collaborate", "collapse", "collar", "collect", "collide",
        "collocate", "collude", "color", "comb", "combat", "combine", "combust", "comfort",
        "command", "commemorate", "commence", "commend", "comment", "commercialize", "commission", "commingle",
        "commiserate", "commit", "commune", "communicate", "commute", "compact", "compare",
        "compel", "compensate", "compete", "compile", "complain", "complement", "complete",
        "complicate", "compliment", "comply", "compose", "compound", "comprehend", "compress",
        "comprise", "compromise", "compute", "conceal", "concede", "conceive", "concentrate",
        "concern", "concert", "conclude", "concoct", "concrete", "concur", "condemn", "condense",
        "condescend", "condition", "condone", "conduct", "confer", "confess", "confide",
        "configure", "confine", "confirm", "confiscate", "conflict", "conform", "confound",
        "confront", "confuse", "congeal", "congest", "congratulate", "congregate", "conjecture",
        "conjoin", "conjugate", "connect", "connive", "conquer", "conscript", "consecrate",
        "consent", "conserve", "consider", "consign", "consist", "console", "consolidate",
        "conspire", "constrain", "construct", "construe", "consult", "consume", "contact",
        "contain", "contaminate", "contemplate", "contend", "content", "contest", "continue",
        "contort", "contract", "contradict", "contrast", "contribute", "control", "contuse",
        "convene", "converge", "converse", "convert", "convey", "convict", "convince", "convoke",
        "convulse", "coo", "cook", "cool", "cooperate", "coordinate", "cop", "cope",
        "copy", "copyright", "cord", "cordon", "core", "cork", "corner", "coronate",
        "corpse", "correct", "correlate", "correspond", "corrode", "corrupt", "corset", "cosign",
        "cosset", "costume", "cough", "counsel", "count", "counter", "counteract", "counterfeit",
        "countermand", "counterpunch", "countersign", "couple", "course", "court", "covenant",
        "cover", "covet", "cower", "cozy", "crack", "crackle", "cradle", "craft", "cram",
        "cramp", "crane", "crank", "crap", "crash", "crate", "crave", "crawl", "craze", "creak",
        "cream", "crease", "create", "credit", "cremate", "crescendo", "crest", "crew", "crib",
        "criminalize", "crimp", "cringe", "crinkle", "cripple", "crisp", "criticize", "croak", "crock", "crook", "croon", "crop", "cross", "crossbreed", "crosscheck", "crosscut", "crouch",
        "crow", "crowd", "crown", "crucify", "crud", "cruise", "crumb", "crumble", "crumple",
        "crunch", "crush", "crust", "cry", "crypt", "crystallize", "cube", 
        "cuddle", "cue", "cuff", "cull", "cultivate", "cup", "curb", "curdle", "cure", "curl",
        "curry", "curse", "curtail", "curtain", "curve", "cushion", "cuss", "customize", "cycle",
        "cypher",
    ];
    for verb in verbs {
        add_base_verb(lexicon, verb);
    }
}

fn load_d_verbs(lexicon: &mut Lexicon) {
    let verbs = vec![
        "debauch", "debouch", "deliquesce", "demob", "depopulate",
        "desiccate", "dewater", "disaggregate",
        "disencumber", "drub",
        "dab", "dabble", "dam", "damage", "damn", "damp", "dampen", "dance", "dangle", "dare",
        "darken", "darn", "dart", "dash", "date", "daub", "daunt", "dawdle", "dawn", "daydream",
        "daze", "dazzle", "deactivate", "deadhead", "deadlift", "deaden", "debrief", "debug",
        "debunk", "debut", "decamp", "decant", "decapitate", "decay", "deceive", "decelerate",
        "decide", "decimalize", "decimate", "decipher", "deck", "declaim", "declare", "declassify",
        "decline", "deconstruct", "decontaminate", "decorate", "decouple", "decoy", "decrease",
        "decree", "dedicate", "deduce", "deduct", "deem", "deepen", "deface", "defame", "default",
        "defeat", "defecate", "defect", "defend", "defer", "defile", "define", "deflate",
        "deflect", "deflower", "defog", "defoliate", "deforest", "deform", "defraud", "defray",
        "defrost", "defuse", "defy", "degenerate", "deglaze", "degrade", "degrease", "dehydrate",
        "deice", "deify", "deign", "deindustrialize", "deject", "delay", "delegate", "delete",
        "deliberate", "delight", "delimit", "delineate", "deliver", "delude",
        "deluge", "delve", "demagnetize", "demand", "demarcate", "demean", "dement", "demilitarize",
        "demineralize", "demist", "demo", "demobilize", "democratize", "demolish", "demonize",
        "demonstrate", "demoralize", "demote", "demystify", "denature", "denigrate", "denominate",
        "denote", "denounce", "dent", "denude", "deny", "depart", "depend", "depict", "depilate",
        "deplete", "deplore", "deploy", "deport", "depose", "deposit", "deprave", "depreciate",
        "depress", "deprive", "depute", "deputize", "derail", "derange", "deregulate", "deride",
        "derive", "derogate", "descant", "descend", "describe", "descry", "desecrate",
        "desert", "deserve", "design", "designate", "desire", "desist", "deskill", "desolate",
        "despair", "despise", "despoil", "destabilize", "destroy", "destruct",
        "detach", "detail", "detain", "detect", "deter", "deteriorate", "determine", "detest",
        "detonate", "detour", "detox", "detract", "detrain", "detransition", "devalue", "devastate",
        "develop", "deviate", "devil", "devise", "devoice", "devote", "devour",
        "diagnose", "dial", "dialog", "dice", "dictate", "diet", "differ",
        "differentiate", "diffract", "diffuse", "digest", "digitalize", "dignify", "digress",
        "dilate", "dilute", "dim", "diminish", "dimple", "din", "dine", "ding", "dip", "diplome",
        "direct", "disable", "disabuse", "disagree", "disallow",
        "disappear", "disappoint", "disapprove", "disarm", "disarrange", "disarray", "disassemble",
        "disavow", "disband", "disbar", "disbelieve", "disburse", "discard", "discern", "discharge",
        "discipline", "disclaim", "disclose", "discolor", "discombobulate", "discomfort",
        "discompose", "disconcert", "disconnect", "discontent", "discontinue",
        "discount", "discourage", "discourse", "discover", "discredit", "discriminate", "discuss",
        "disdain", "disembark", "disembody", "disembowel", "disenchant", "disengage", "disentangle",
        "disestablish", "disfavor", "disfigure", "disfranchise", "disgorge", "disgrace", "disguise",
        "disgust", "dish", "dishearten", "dismantle", "dismay", "dismiss", "disobey", "disorder",
        "disown", "disparage", "dispatch", "dispense", "disperse", "displace", "display",
        "displease", "disport", "dispose", "dispossess", "disprove", "dispute", "disqualify",
        "disquiet", "disregard", "disrespect", "disrobe", "disrupt", "dissect", "dissemble",
        "disseminate", "dissent", "dissipate", "dissociate", "dissolve", "dissonate", "dissuade",
        "distain", "distend", "distill", "distinguish", "distort", "distract", "distress",
        "distribute", "distrust", "disturb", "disunite", "ditch", "ditto", "dive", "diverge",
        "diversify", "divert", "divest", "divide", "divine", "divorce", "divulge", "dock",
        "doctor", "document", "dodge", "doze", "doff", "dole",
        "doll", "domesticate", "dominate", "domineer", "don", "donate",
        "dong", "doom", "dope", "dose", "doss", "dot", "dote",
        "double", "doubt", "douse", "dovetail", "dow", "dowel", "dower", "down",
        "download", "downplay", "downsize", "draft", "drag", "dragoon", "drain",
        "dramatize", "drape", "drawl", "dread", "dredge", "drench", "dress", "dribble", "drift",
        "drill", "drip", "drizzle", "drool", "droop", "drop", "dross",
        "drown", "drowse", "drudge", "drug", "drum", "dry", "dub", "dubitate", "duck",
        "duct", "dude", "due", "duel", "duet", "duff", "dug", "dulcify", "dull", "dumb",
        "dumbfound", "dummy", "dump", "dunk", "dupe", "duplicate", "durance", "duration", "dwarf", "dwindle", "dye", "dynamite",
    ];
    for verb in verbs {
        add_base_verb(lexicon, verb);
    }
}

fn load_e_verbs(lexicon: &mut Lexicon) {
    let verbs = vec![
        "effloresce", "enervate", "enfeeble", "engorge", "enrobe",
        "equilibrate", "espouse", "etiolate", "expostulate",
        "educe", "elide", "enamor", "encapsulate", "encumber", "enshrine",
        "eschew", "eviscerate", "exculpate",
        "earmark", "earn", "earth", "ease", "eavesdrop", "ebb", "ebulliate",
        "echo", "eclipse", "economize", "eddy", "edge", "edify", "edit", "educate", "eek",
        "efface", "effect", "effervesce", "effuse", "egg", "egress", "eject",
        "eke", "elaborate", "elapse", "elate", "elbow", "elect", "electrify", "elevate", "elicit",
        "eliminate", "elope", "elucidate", "elude", "emaciate", "email", "emanate", "emancipate",
        "embalm", "embargo", "embark", "embarrass", "embattle", "embed", "embellish", "embezzle",
        "embitter", "emblazon", "embody", "embolden", "emboss", "embrace", "embroider", "embroil",
        "emerge", "emigrate", "emit", "emote", "empale", "empanel", "empathize", "emphasize",
        "employ", "empower", "empty", "emulate", "emulsify", "enable", "enact", "enamel",
        "enchant", "encircle", "enclose", "encode", "encompass", "encounter",
        "encourage", "encroach", "encrust", "encrypt", "end", "endanger", "endear", "endeavor",
        "endorse", "endow", "endure", "energize", "enfold", "enforce", "engage", "engender",
        "engrave", "engross", "engulf", "enhance", "enjoy", "enlarge", "enlighten", "enlist",
        "enliven", "enmesh", "ennoble", "enrage", "enrapture", "enrich", "enroll", "ensconce",
        "enslave", "ensnare", "ensue", "ensure", "entail", "entangle", "enter", "entertain",
        "enthrall", "enthuse", "entice", "entitle", "entomb", "entrain", "entrance", "entrap",
        "entreat", "entrench", "entrust", "entry", "entwine", "enumerate", "enunciate", "envelop",
        "envisage", "envision", "envy", "epitomize", "equal", "equalize", "equate", "equip",
        "equivocate", "erase", "erect", "erode", "err", "erupt", "escalate", "escape", "escort",
        "espy", "essay", "establish", "esteem", "estimate", "estivate", "estrange", "etch",
        "eternalize", "etherealize", "eulogize", "euphemize", "evacuate", "evade", "evaluate",
        "evanesce", "evaporate", "even", "event", "evert", "evict", "evince", "evoke", "evolve",
        "exacerbate", "exact", "exaggerate", "exalt", "examine", "excavate", "exceed", "excel",
        "except", "exchange", "excise", "excite", "exclude", "excoriate", "excrete", "excruciate",
        "excuse", "execrate", "execute", "exemplify", "exempt", "exercise", "exert", "exfiltrate",
        "exhale", "exhaust", "exhibit", "exhilarate", "exhort", "exhume", "exile", "exist",
        "exit", "exonerate", "exorcise", "expand", "expatiate", "expatriate", "expect", "expedite",
        "expel", "expend", "expense", "experience", "experiment", "expire", "explain", "explicate",
        "explode", "exploit", "explore", "export", "expose", "expound", "express", "expunge",
        "expurgate", "extend", "extenuate", "exteriorize", "exterminate", "externalize",
        "extinguish", "extirpate", "extol", "extort", "extract", "extradite", "extrapolate",
        "extricate", "extrude", "exuberate", "exude", "exult", "eye", "eyeball",
    ];
    for verb in verbs {
        add_base_verb(lexicon, verb);
    }
}

fn load_f_verbs(lexicon: &mut Lexicon) {
    let verbs = vec![
        "factorize", "finesse", "flense", "flocculate", "foxtrot", "fulminate",
        "filibuster", "flabbergast", "fritter",
        "fable", "fabricate", "face", "facilitate", "factor", "fade", "faff", "fag", "fail",
        "faint", "fake", "falsify", "falter", "familiarize", "famish", "fan", "fancy",
        "fantasize", "fare", "farm", "fart", "fascinate", "fashion", "fast", "fasten", "fat",
        "father", "fathom", "fatigue", "fatten", "faucet", "fault", "favor", "fawn",
        "fax", "fear", "feast", "feather", "feature", "federalize", "fee", "feed", "feign",
        "feint", "felicitate", "fell", "felt", "ferment", "ferret", "ferry", "fertilize", "fester",
        "festival", "fetch", "fete", "fetishize", "fetter", "fictionalize",
        "fiddle", "fidget", "field", "figure", "filch", "file", "fill", "film", "filter", "filth",
        "finagle", "finalize", "finance", "fine", "finger", "finish", "fire", "firm", "fish",
        "fissure", "fit", "fix", "fizz", "fizzle", "flag", "flagellate", "flail", "flair", "flak",
        "flake", "flame", "flank", "flap", "flare", "flash", "flatten", "flatter", "flaunt",
        "flavor", "flay", "flea", "fleck", "fledge", "fleece", "fleet", "flesh", "flick",
        "flicker", "flimflam", "flinch", "flip", "flirt", "flit", "float", "flock",
        "flog", "flood", "floor", "flop", "floss", "flounce", "flounder", "flour", "flourish",
        "flout", "flow", "flower", "fluctuate", "fluff", "fluidize", "fluke", "flummox", "flunk",
        "flush", "fluster", "flute", "flutter", "foam", "fob", "focus", "fog",
        "foil", "fold", "foliate", "follow", "foment", "fondle", "fool", "foot", "footnote",
        "forage", "foray", "forbid", "force", "ford", "forecast", "foreclose", "foredoom",
        "foreground", "foreknow", "foretell", "forfeit", "forfend", "forge", "forget",
        "forgive", "forgo", "fork", "form", "formalize", "format", "formulate", "forsake", "fortify",
        "forward", "fossilize", "foster", "foul", "found", "founder", "fountain", "fox", "fracture",
        "fragment", "fragrance", "frame", "franchise", "frank", "frap", "fraternize",
        "fray", "freak", "freckle", "free", "freight", "french", "frenzy", "frequent", "fresco",
        "freshen", "fret", "fright", "frighten", "fringe", "frisk", "frizzle", "frolic", "front",
        "frost", "froth", "frown", "fructify", "fruit", "frustrate", "fry", "fuck",
        "fuddle", "fudge", "fuel", "fug", "fulfill", "fumble", "fume", "fumigate",
        "function", "fund", "fungus", "funk", "funnel", "furbish", "furl", "furlough", "furnish",
        "furrow", "fuse", "fuss", "fustigate", "futurize", "fuzz",
    ];
    for verb in verbs {
        add_base_verb(lexicon, verb);
    }
}

fn load_g_verbs(lexicon: &mut Lexicon) {
    let verbs = vec![
        // Real verbs that were registered as nouns ONLY, so "she guesses the
        // answer" / "the horse gallops" failed GRAMMAR. The noun senses ("a
        // guess", "at a gallop") are registered separately and still resolve.
        "guess", "gallop",
        "gourmandize", "garrote",
        "gab", "gabble", "gad", "gag", "gage", "gain", "gainsay", "gall", "galley", "gallivant",
        "galore", "galvanize", "gamble", "gambol", "game", "gang", "gape", "garbage",
        "garble", "garden", "gargle", "garland", "garner", "garnish", "garrison", "garter",
        "gas", "gash", "gasp", "gate", "gather", "gauge", "gawk",
        "gaze", "gazette", "gear", "gee", "geld", "gel", "gelatinize", "geminate", "generalize",
        "generate", "genericize", "genuflect", "germinate", "gesticulate", "gesture",
        "ghost", "ghostwrite", "gibber", "gibe", "gift", "gig", "giggle", "gild", "gimp", "gin",
        "gird", "girdle", "girl", "glaciate", "gladden",
        "glamorize", "glance", "gland", "glare", "glaze", "gleam", "glean", "glide",
        "glimmer", "glimpse", "glint", "glissade", "glitter", "gloat", "globalize",
        "glorify", "glory", "gloss", "glower", "glow", "glue", "glut", "gluttonize",
        "gnarl", "gnash", "gnaw", "goad", "gobble", "goggle",
        "golf", "gong", "goo", "goof", "google", "goop", "goose", "gore", "gorge",
        "gormandize", "gory", "gosh", "gospel", "gossip", "gouge", "gourd", "gout",
        "govern", "gown", "grab", "grace", "grade", "graduate", "graft", "grandstand", "grant", "granulate", "graph", "grapple", "grasp", "grate",
        "gratify", "gratulate", "grave", "gravitate", "gray", "graze", "grease",
        "greet", "grieve", "grill", "grimace", "grin", "grind",
        "grip", "gripe", "grit", "grizzle", "groan", "groom",
        "groove", "grope", "gross", "grouch", "ground", "group", "grouse", "grout", "growl",
        "grub", "grudge", "grumble", "grunt", "guarantee", "guard", "guffaw", "guide", "guilt", "guinea", "gulf", "gull", "gulp", "gum", "gun", "gurgle", "gush",
        "gust", "gut", "gutter", "guy", "guzzle", "gybe", "gyrate", "gyre",
    ];
    for verb in verbs {
        add_base_verb(lexicon, verb);
    }
}

fn load_h_verbs(lexicon: &mut Lexicon) {
    let verbs = vec![
        "hallow", "hypothesize", "hotfoot", "hypostatize",
        "habilitate", "habit", "habituate", "hack", "hackle", "haggle", "hail", "hair", "halberd",
        "halo", "halt", "halve", "ham", "hammer", "hamper", "hand", "handcuff", "handicap",
        "handle", "handstand", "hang", "hanker", "happen", "harangue", "harass", "harbor",
        "harden", "hark", "harken", "harm", "harmonize", "harness", "harp",
        "harpoon", "harridan", "harry", "harsh", "hasten", "hat", "hatch", "hate", "haul",
        "haunt", "haw", "hawk", "hazard", "haze", "head", "heal", "heap", "hearken", "hearten",
        "heat", "heave", "heckle", "hector", "hedge", "heed", "heel", "heft", "heighten", "heist",
        "helix", "hell", "helm", "help", "hem", "hemorrhage", "herald", "herd",
        "hesitate", "hew", "hex", "hibernate", "hie", "hike",
        "hilar", "hinder", "hinge", "hint", "hire", "hiss", "hitch", "hive", "hoard",
        "hoax", "hob", "hobble", "hobby", "hobnob", "hock", "hoe", "hog", "hoist", "hole",
        "holiday", "hollow", "holster", "home", "hone", "honk", "honor", "hood", "hoodwink",
        "hoof", "hook", "hoop", "hoot", "hop", "hope", "horn", "hornswoggle", "horrify",
        "horse", "hose", "hospitalize", "host", "hostage", "hound", "house", "hover",
        "howl", "huckster", "huddle", "hue", "huff", "hug", "hulk", "hull", "hum",
        "humanize", "humble", "humbug", "humiliate", "humor", "hump", "hunch", "hunger", "hunker",
        "hunt", "hurl", "hurry", "hurt", "hurtle", "husband", "hush", "husk", "hustle", 
        "hybridize", "hydrate", "hydrogenate", "hype", "hyphenate", "hypnotize", "hypothecate",
    ];
    for verb in verbs {
        add_base_verb(lexicon, verb);
    }
}

fn load_i_verbs(lexicon: &mut Lexicon) {
    let verbs = vec![
        "immure", "importune", "imprecate", "incandesce", "incommode",
        "indurate", "inhere", "insufflate",
        "ice", "idealize", "identify", "idle", "idolize", "iff", "ignite", "ignore", "illuminate", "illumine", "illustrate", "image", "imagine", "imbibe", "imbrue",
        "imbue", "imitate", "immerse", "immigrate", "immolate", "immortalize", "immunize",
        "imp", "impact", "impair", "impale", "impanel", "impart", "impeach", "impede", "impel",
        "imperil", "impinge", "implant", "implement", "implicate", "implode", "implore", "imply",
        "import", "impose", "impound", "impoverish", "impress", "imprint", "imprison", "improve",
        "improvise", "impugn", "impulse", "impute", "inactivate", "inaugurate", "incapacitate",
        "incarcerate", "incense", "incentivize", "incept", "inch", "incinerate", "incise",
        "incite", "incline", "include", "increase", "increment", "incriminate", "incubate", "inculcate",
        "incur", "incuse", "indebt", "indemnify", "indent", "index", "indicate",
        "indict", "indigenize", "indite", "individualize", "induce", "induct", "indulge",
        "industrialize", "indwell", "inebriate", "infantilize", "infect", "infer", "infest",
        "infiltrate", "inflame", "inflate", "inflect", "inflict", "influence", "inform",
        "infract", "infringe", "infuriate", "infuse", "ingest", "ingrain", "ingratiate", "inhabit",
        "inhale", "inherit", "inhibit", "inhume", "initial", "initialize", "initiate", "inject",
        "injure", "ink", "inlay", "inlet", "innovate", "inoculate", "input", "inquire", "inquiry",
        "inroad", "inscribe", "inseminate", "insert", "inset", "insinuate", "insist", "inspect",
        "inspire", "inspirit", "install", "instance", "instantiate", "instigate", "instill",
        "institute", "institutionalize", "instruct", "insulate", "insult", "insure", "integrate", "intend", "intensify",
        "inter", "interact", "interbreed", "intercede", "intercept", "interdict",
        "interest", "interfere", "interject", "interlace", "interleave", "interlink", "interlock",
        "interlope", "interlude", "intermarry", "intermingle", "intermit",
        "intermix", "intern", "internalize", "internationalize", "interpellate", "interpolate",
        "interpose", "interpret", "interrogate", "interrupt", "intersect", "intersperse",
        "intertwine", "intervene", "interview", "interweave", "intimate", "intimidate", "intone",
        "intoxicate", "intrigue", "introduce", "introit", "intrude", "intrust", "intuit",
        "intumesce", "inundate", "inure", "invade", "invalidate", "inveigh", "inveigle", "invent",
        "inventory", "invert", "invest", "investigate", "invigorate", "invite", "invoke", "involve",
        "ionize", "irk", "iron", "irradiate", "irrigate", "irritate", "irrupt", "islamize",
        "isolate", "issue", "itch", "itemize", "iterate", "itinerate", ];
    for verb in verbs {
        add_base_verb(lexicon, verb);
    }
}

fn load_j_verbs(lexicon: &mut Lexicon) {
    let verbs = vec![
        "jab", "jabber", "jack", "jackknife", "jackpot", "jag", "jail", "jam", "jamb",
        "jangle", "jar", "jaunt", "jaywalk", "jazz",
        "jeer", "jell", "jelly", "jeopardize", "jerk", "jest", "jet", "jettison",
        "jib", "jibe", "jig", "jiggle", "jigsaw", "jilt", "jingle", "jink", "jinx", "jitter",
        "job", "jockey", "jog", "joggle", "join", "joint", "joke", "jollify", "jolly", "jolt",
        "jostle", "jot", "jounce", "joust", "jowl", "jubilate",
        "judge", "jug", "juggle", "juice", "jumble", "jump", "jumpstart", "junk", "junket",
        "junta", "jurisdiction", "justify", "jut", "jute", "juxtapose",
    ];
    for verb in verbs {
        add_base_verb(lexicon, verb);
    }
}

fn load_k_verbs(lexicon: &mut Lexicon) {
    let verbs = vec![
        "kabob", "kaput", "kayak", "kazoo", "keel", "keelhaul", "keen",
        "kennel", "ketch", "key", "keyboard", "keystone", "kibitz", "kick", "kid", "kidnap", "kill", "kiln", "kilter", "kin", "kindle",
        "king", "kink", "kiss", "kit", "kite", "kittle",
        "klutz", "knack", "knap", "knave", "knead", "knee", "knell", "knife", "knight", "knit",
        "knob", "knock", "knot", "knuckle", "knurl", "kook", "kraal",
        "kudos", "kung",
    ];
    for verb in verbs {
        add_base_verb(lexicon, verb);
    }
}

fn load_l_verbs(lexicon: &mut Lexicon) {
    let verbs = vec![
        "laicize", "lattice",
        "label", "labor", "lace", "lack", "lacquer", "lactate", "lad", "ladder", "lade", "laden",
        "lag", "laid", "lair", "lambaste", "lame", "lament",
        "laminate", "lamp", "lance", "land", "landscape", "languish", "lap",
        "lapse", "lard", "lark", "larrup", "lash", "lass",
        "lasso", "last", "latch", "lather", "laud",
        "laugh", "launch", "launder", "laurel", "lava", "lavish", "lawn", 
        "lay", "layer", "laze", "leach", "leaf", "leaflet", "league", "leak", "lean",
        "leap", "lease", "leash", "leaven", "lecture", "leech", "leer",
        // Removed noun pollution: leg, legacy, legend, leisure, length, lens
        // ("legacy:VerbBase" broke every "X and Legacy" heading).
        "legalize", "legate", "legislate", "legitimize",
        "lend", "lent",
        "lessen", "lethargize", "letter", "level", "lever",
        "levitate", "levy", "lex", "liaise", "libel", "liberalize", "liberate", "liberty",
        "librate", "license", "lick", "lid", "lieu", "lift", "light", "lighten",
        "lignify", "like", "liken", "lilt", "limb", "limber", "lime", "limit", "limn",
        "limp", "line", "lineage", "lineal", "linger", "link", "lionize", "liquefy",
        "lisp", "list", "listen", "litigate", "litter", "live", "liven", "load",
        "loaf", "loan", "loathe", "lob", "lobby", "lobe", "localize", "locate", "lock", 
        "lodge", "log", "logicalize", "loiter", "loll", "lollop", "lone", "long", "look",
        "loom", "loop", "loosen", "loot", "lop", "lope", "lord", "loss", "lot", "lotion", "lottery",
        "lounge", "lour", "louse", "lousy", "love", "low", "lower", "lubricate", "luck",
        "lucrative", "lug", "lull", "lumber", "luminize", "lump", "lunch", "lunge",
        "lurch", "lure", "lurk", "lust", "luster", "luxuriate", "lye",
        "lymph", "lynch", "lyricize",
    ];
    for verb in verbs {
        add_base_verb(lexicon, verb);
    }
}

fn load_m_verbs(lexicon: &mut Lexicon) {
    let verbs = vec![
        "moult",  // British spelling of molt
        "maunder", "meliorate", "mulct", "mystify", "misprize",
        "macadamize", "mace", "macerate", "machinate", "machine", "mack", "madden",
        "magic", "magnetize", "magnify", "mail", "maim", "mainline", "maintain", "major",
        "malign", "malinger", "malleate", "malt", "maltreat", "man", "manage", "manacle",
        "mandate", "maneuver", "mangle", "manifest", "manipulate", "manque",
        "mantle", "manufacture", "manumit", "manure", "map", "mar", "march",
        "marginalize", "marinate", "mark", "market", "marry", "marshal", "marvel", "mash",
        "mask", "masquerade", "mass", "massacre", "massage", "mast", "master", "masticate",
        "masturbate", "mat", "match", "mate", "materialize", "maternalize", "matriculate",
        "matter", "mature", "maul", "mauve", "maximize", "maze", "meander", "measure", "mechanize", "medal", "meddle", "mediate", "medicate", 
        "meditate", "mellow", "melt", "memorialize", "memorize", "menace", "mend", "menstruate",
        "mention", "mentor", "meow", "merchandise", "merge", "merit", "mesh", "mesmerize", "mess",
        "metabolize", "metamorphose", "mete", "meter", "methodize", "mew", "mewl",
        "micturate", "midwife", "miff", "migrate", "mildew", "milk", "mill", "mime",
        "mimic", "mince", "mind", "mine", "mineralize", "mingle", "minimize", "minister", "minor",
        "mint", "mire", "mirror", "misaddress", "misadvise", "misalign", "misapply", "misapprehend",
        "misappropriate", "misbehave", "misbelieve", "miscalculate", "miscall", "miscarry",
        "miscast", "miscegenate", "mischoose", "miscite", "misclaim", "misclassify", "miscommunicate",
        "misconceive", "misconduct", "misconfigure", "misconstrue", "miscopy", "miscount",
        "miscreate", "misdate", "misdeal", "misdeem", "misdeliver", "misdemean", "misdirect",
        "misdo", "misdraw", "misevaluate", "misfile", "misfire", "misfit", "misform", "misgender",
        "misgive", "misgovern", "misguide", "mishandle", "mishear", "mishit", "misinform",
        "misinterpret", "misjudge", "mislay", "mislead", "mismanage", "mismatch", "misname",
        "misnumber", "misplace", "misplay", "misprint", "mispronounce", "misquote", "misread",
        "misremember", "misreport", "misrepresent", "miss", "misshape", "misspell", "misspend",
        "misstate", "misstep", "mist", "mistake", "mistime", "mistitle", "mistranslate", "mistreat",
        "mistrust", "misunderstand", "misuse", "mitigate", "mix", "moan", "mob", "mobilize",
        "mock", "model", "moderate", "modernize", "modify", "modulate", "moisturize", "mold",
        "molder", "molt", "molten", "molest", "mollify", "mollycoddle", "moment", "monitor",
        "monkey", "monologue", "monopolize", "monster", "montage", "month", "monumentalize",
        "moo", "moon", "moonlight", "moor", "moot", "mop", "mope", "moralize", "morph",
        "morrow", "mortar", "mortgage", "mortify", "mosey", "mothball", "mother",
        "motion", "motivate", "motor", "mottle", "mould", "mound", "mount", "mourn", "mouse",
        "mouth", "move", "movie", "mow", "muck", "muddle", "muff", "muffle", "mulch",
        "mull", "multiply", "mumble", "mummify", "mump", "munch", "murder", "murmur",
        "muscle", "muse", "mush", "mushroom", "muss", "must", "muster", "mutate", "mute",
        "mutilate", "mutiny", "mutter", "muzzle", "myelinate", "mythologize",
    ];
    for verb in verbs {
        add_base_verb(lexicon, verb);
    }
}

fn load_n_verbs(lexicon: &mut Lexicon) {
    let verbs = vec![
        "nictitate", "nucleate",
        "nab", "nadir", "nag", "nail", "name", "nap", "narrate", "narrow", "nasalize",
        "nationalize", "natter", "naturalize", "naught", "nauseate", "navigate", "near",
        "neaten", "necessitate", "neck", "necklace", "need", "needle", "negate",
        "neglect", "negotiate", "neigh", "nest", "nestle", "net",
        "nettle", "network", "neuter", "neutralize", "nibble", "nick", "nickname",
        "niggle", "nip", "nitpick", "nitrate", "nitrify", "nitrogenize", "nix", "nobble",
        "nock", "nod", "noise", "nomadize", "nominate", "nonplus", "nook", "noose",
        "normalize", "nose", "nosebleed", "notch", "note", "notice", "notify", "notion", "nourish",
        "novelize", "nub", "nudge", "nuke", "null", "nullify", "numb", "number", "numerate",
        "nurse", "nurture", "nut", "nutate", "nutrient", "nutrify", "nuzzle",
    ];
    for verb in verbs {
        add_base_verb(lexicon, verb);
    }
}

fn load_o_verbs(lexicon: &mut Lexicon) {
    let verbs = vec![
        "objectify",
        "oar", "oath", "obeah", "obey", "obfuscate",
        "object", "objurgate", "oblate", "oblige", "obliterate", "obliviate", "oblong",
        "obnoxiate", "observe", "obsess", "obstruct",
        "obtain", "obtrude", "obtund", "obturate", "obviate", "occident", "occlude", "occult",
        "occupy", "occur", "ochre", "octagon", "ode",
        "odor", "offend", "offer", "offload", "offset", "offshoot", "offspring", "ogle",
        "oil", "oink", "okay", "omit", "oncoming",
        "onlook", "onscreen", "ooze", "opacity", "opalesce", "open", "operate", "opine", "oppose", "oppress", "opt", "optimize", "option",
        "orate", "orbit", "orchestrate", "order",
        "ordinate", "organize", "orient", "originate", "ornament", "orphan",
        "oscillate", "osculate", "ossify", "ostracize", "oust", "out", "outargue", "outbalance",
        "outbid", "outbluff", "outclass",
        "outdate", "outdistance", "outdo", "outdraw", "outdress",
        "outdrive", "outeat", "outface", "outfit", "outflank", "outfly", "outfox",
        "outgeneral", "outgrow", "outguess", "outhit", "outjump",
        "outlast", "outlaw", "outlearn", "outlive", "outmaneuver", "outmatch",
        "outmeasure", "outmuscle", "outnumber", "outpace", "outperform", "outplay", "outpoint",
        "outpoll", "outpour", "outprice", "outrace", "outrank", "outreach", "outride", "outrival",
        "outrun", "outsail", "outscore", "outsell", "outshine", "outshoot",
        "outsit", "outsmart", "outsource", "outspan", "outspend", "outstay", "outstretch",
        "outstrip", "outtalk", "outthink", "outvote", "outwait", "outwalk", "outwear",
        "outwit", "outwork", "outwrite", "outyell",
        "overachieve", "overact", "overanalyze", "overawe", "overbalance", "overbear", "overbid",
        "overblow", "overbook", "overbuild", "overburden", "overbuy", "overcast", "overcharge", "overcome", "overcook", "overcount", "overcover",
        "overcrowd", "overdo", "overdose", "overdraw", "overdress", "overdrive", "overeat", "overemphasize", "overestimate", "overexert", "overexpose",
        "overextend", "overfill", "overfish", "overflow", "overfly", "overfulfill", "overgraze",
        "overgrow", "overhang", "overharden", "overhaul", "overhear", "overheat",
        "overindulge", "overissue", "overjump", "overlap",
        "overlay", "overleap", "overlie", "overload", "overlook", "overmaster",
        "overmatch", "overmeasure", "overmedicate", "overmine", "overmix", "overpay", "overplay", "overpower", "overprint", "overproduce", "overprotect",
        "overrate", "overreach", "overreact", "override", "overrule", "overrun", "oversee",
        "oversell", "overshadow", "overshoot", "oversimplify", "oversleep",
        "overspend", "overstate", "overstay", "overstep", "overstock", "overstretch", "overstrike",
        "overstuff", "overtake", "overtalk", "overtax", "overthink", "overthrow",
        "overtop", "overtrain", "overturn", "overuse", "overvalue",
        "overwhelm", "overwind", "overwork", "overworry", "overwrite", "ovulate",
        "owe", "own", "oxidize", "oxygenate",
    ];
    for verb in verbs {
        add_base_verb(lexicon, verb);
    }
}

fn load_p_verbs(lexicon: &mut Lexicon) {
    let verbs = vec![
        "patinate", "pauperize", "perorate", "philander", "pixelate",
        "plasticize", "prorogue", "pullulate",
        "palliate", "pander", "parry", "peeve", "peregrinate", "pinpoint",
        "prefigure", "prevaricate", "procrastinate", "prognosticate",
        "promulgate", "propitiate", "punctuate", "purloin",
        "pace", "pacify", "pack", "package", "paddle", "pad", "padlock", "page", "pail", "pain",
        "paint", "pair", "pal", "pale", "pall", "palm", "palpate", "palpitate", "pamper",
        "pan", "panel", "panic", "pant", "paper", "par", "parachute", "parade", "paralyze", "paraphrase", "parasite", "parboil", "parcel", "parch", "pardon", "pare", "parent",
        "park", "parley", "parody", "parole", "parrot", "parse", "part", "participate", "partition",
        "partner", "party", "pass", "paste", "pasteurize", "pasture", "pat", "patch",
        "patent", "patrol", "patronize", "patter", "pattern", "pause", "pave", "paw", "pawn",
        "pay", "peak", "peal", "peck", "peculate", "pedal", "peddle", "peek", "peel", "peep", "peer", "peg", "pellet", "pelt", "pen", "penalize", "pencil",
        "penetrate", "penny", "pepper", "perambulate", "perceive", "perch", "percolate",
        "perfect", "perform", "perfume", "perish", "perk", "perm", "permeate", "permit", "perpetrate",
        "perpetuate", "perplex", "persecute", "persevere", "persist", "personify", "perspire",
        "persuade", "perturb", "pervade", "pervert", "pester", "pestle", "pet", "petition",
        "petrify", "pettifog", "phase", "phone", "photo", "photocopy", "photograph",
        "phrase", "pick", "pickle", "picnic", "picture", "piece", "pierce", "pig", "pigeonhole",
        "piggyback", "pike", "pile", "pilfer", "pill", "pillage", "pillory", "pilot", "pin",
        "pincher", "pine", "ping", "pinion", "pioneer", "pipe", "pirate",
        "piss", "pit", "pitch", "pith", "pity", "pivot", "placate", "place", "plague",
        "plan", "plane", "plant", "plaster", "plate", "platitude", "play", "plead", "please",
        "pledge", "plight", "plod", "plop", "plot", "plow", "pluck", "plug", "plumb",
        "plume", "plump", "plunder", "plunge", "plunk", "poach", "pocket", "poetize", "point",
        "poise", "poison", "poke", "polarize", "pole", "police", "polish", "politicize", "poll",
        "pollute", "pommel", "ponder", "pool", "poop", "pop", "pope",
        "popularize", "pore", "porn", "port", "portend", "pose", "position", "possess",
        "post", "postdate", "postpone", "posture", "pot", "pound", "pour", "pout",
        "powder", "power", "practice", "praise", "prance", "prank", "prate", "prattle", "pray",
        "preach", "precede", "precipitate", "preclude", "predate", "predecease",
        "predetermine", "predicate", "predict", "predominate", "preen", "preface", "prefer",
        "prefix", "preheat", "prejudge", "prejudice", "prelude", "premeditate",
        "premiere", "premise", "preoccupy", "prep", "prepare", "prepay", "preponderate",
        "prepossess", "prerecord", "presage", "prescribe",
        "present", "preserve", "preset", "preside", "press", "pressure", "presume", "presuppose",
        "pretend", "pretest", "prevail", "prevent", "preview", "prey",
        "price", "prick", "prickle", "prime", "print", "prioritize",
        "prise", "privateer", "privatize", "privilege",
        "privy", "probate", "probe", "proceed", "process", "proclaim",
        "procreate", "procure", "prod", "produce", "profane", "profess", "professionalize",
        "proffer", "profit", "program", "progress", "prohibit",
        "project", "proliferate", "prolong", "promenade", "promise", "promote", "prompt",
        "pronounce", "proof", "proofread", "prop", "propagate", "propel", "prophesy",
        "propose", "proposition", "propound", "proscribe", "prosecute", "proselytize", "prospect",
        "prosper", "protect", "protest", "protract", "prove", "provide",
        "provoke", "prowl", "prune", "pry", "psych", "psychoanalyze", "publicize",
        "publish", "puck", "pucker", "puff", "puke", "pull", "pulp", "pulse", "pump", "pun",
        "punch", "puncture", "punish", "punt", "pupate", "purchase", "puree", "purge", "purify",
        "purl", "purport", "purpose", "purr", "purse", "pursue", "purvey", "push",
        "pussyfoot", "put", "putrefy", "putt", "putter", "puzzle", "pyramid",
    ];
    for verb in verbs {
        add_base_verb(lexicon, verb);
    }
}

fn load_q_verbs(lexicon: &mut Lexicon) {
    let verbs = vec![
        "quadrate", "quantize",
        "quack", "quadruple", "quaff", "quail", "quake", "qualify", "qualm", "quandary",
        "quantify", "quarantine", "quarrel", "quarry", "quarter", "quarterback", "quash", "quasi",
        "quaver", "queen", "queer", "quell", "quench", "querry", "query", "quest", "question",
        "queue", "quibble", "quicken", "quiddle", "quiesce", "quiet", "quieten", "quilt", "quintuple", "quip", "quirk", "quit", "quiver", "quiz", "quod", "quote", "quotient",
    ];
    for verb in verbs {
        add_base_verb(lexicon, verb);
    }
}

fn load_r_verbs(lexicon: &mut Lexicon) {
    let verbs = vec![
        "realise",  // British spelling of realize
        "regiment", "remediate", "reprobate", "reticulate", "rusticate",
        "rebuff", "reciprocate", "recuperate", "remonstrate",
        "rabble", "race", "rack", "radicalize", "radiate", "radio",
        "raffle", "raft", "rag", "rage", "raid", "rail", "rain", "raise", "rake", "rally",
        "ram", "ramble", "ramp", "rampage", "rampike", "ranch", "range", "rank",
        "rankle", "ransack", "ransom", "rant", "rap", "rape", "rarefy", "rasp", "rat", "ratchet",
        "rate", "ratify", "ratio", "ration", "rationalize", "rattle", "ravage", "rave",
        "reach", "turn", "seem",
        "ravel", "ravish", "ray", "raze", "razor", "reabsorb", "reacquaint", "reacquire", "react", "readapt", "readdress", "readjust",
        "readmit", "readopt", "readvance", "readvise", "ready", "reaffirm",
        "reafforest", "realize", "reallocate", "reanalyze",
        "reanimate", "reappear", "reapply", "reappoint", "reapportion", "reappraise",
        "reappropriate", "reapprove", "rearm", "rearrange", "rearrest", "reascend",
        "reassemble", "reassert", "reassess", "reassign", "reassume", "reassure", "reattach", "reattain",
        "reattempt", "rebalance", "rebate", "rebathe", "rebel", "rebind", "rebloom", "reboot", "rebound", "rebridge", "rebrief", "rebroadcast",
        "rebuild", "rebuke", "rebury", "rebut", "recalculate", "recall", "recant",
        "recap", "recapitalize", "recapitulate", "recapture", "recast", "recede", "receive",
        "recenter", "recess", "rechannel", "recharge", "recheck", "rechristen", "recirculate",
        "recite", "reckon", "reclaim", "reclassify", "recline", "reclose", "reclothe",
        "recognize", "recognise", "organise", "criticize", "criticise", "mobilize",
        "recode", "recoin", "recollect", "recolor", "recombine", "recommit", "recompense",
        "recompile", "recompose", "recompute", "reconceive", "reconcentrate", "reconcile",
        "recondense", "recondition", "reconduct", "reconfirm", "reconnect", "reconquer",
        "reconsecrate", "reconsider", "reconsign", "reconsolidate", "reconstitute", "reconstruct",
        "reconvene", "reconvert", "reconvince", "recook", "recopy", "record", "recount",
        "recouple", "recoup", "recover", "recreate", "recross", "recruit", "rectify", "recut",
        "recycle", "redact", "redate", "redden", "redecorate", "rededicate", "redeem", "redefine",
        "redeploy", "redesign", "redetermine", "redevelop", "redirect", "rediscover",
        "redistribute", "redivide", "redline", "redo", "redouble", "redound", "redraft", "redraw",
        "redress", "reduce", "reduplicate", "redye", "reecho", "reedit", "reeducate",
        "reef", "reek", "reel", "reemploy", "reenact", "reenforce", "reengage", "reenlarge", "reenlist", "reenter", "reenvision", "reequip", "reerect", "reescalate", "reestablish",
        "reevaluate", "reexamine", "reexchange", "reexecute", "reexert", "reexhibit",
        "reexplain", "reexplode", "reexplore", "reexport", "reexpose", "reexpress",
        "reextend", "ref", "reface", "refashion", "refasten", "refeature", "refeed", "refence", "refer", "referee", "reference", "refight", "refill", "refilm", "refilter",
        "refinance", "refine", "refinish", "refire", "refit", "reflag", "reflate", "reflect",
        "refloat", "reflood", "refloor", "refly", "refocus", "refold", "reforest", "reforge", "reforget", "reforgive", "reform", "reformat", "refortify",
        "refract", "refrain", "reframe", "refreeze", "refriend", "refuel", "refund", "refurbish", "refurnish", "refuse", "refute", "regain", "regale",
        "regard", "regather", "regenerate", "regift", "regild", "register", "regive", "reglaze", "reglue",
        "regrade", "regrant", "regrasp", "regress", "regret", "regrind",
        "regrip", "regroove", "regroup", "regrow", "regulate", "regurgitate", "rehab",
        "rehandle", "rehang", "reharden", "rehash", "rehear", "reheat", "reheel", "rehire", "rehome", "rehouse", "reign", "reignite", "reimburse", "reimplant", "reimport",
        "reimpose", "reimpress", "reimprint", "reimprison", "reimprove", "reinaugurate", "reincarnate",
        "reincense", "reincorporate", "reincrease", "reincur", "reindict", "reinduct", "reindulge",
        "reinfect", "reinflame", "reinflate", "reinflict", "reinforce", "reinform", "reinfuse",
        "reingest", "reinhabit", "reinhale", "reinhibit", "reinitialize", "reinject", "reinjure",
        "reink", "reinnovate", "reinoculate", "reinscribe", "reinsert", "reinsist", "reinspect",
        "reinspire", "reinstall", "reinstate", "reinstruct", "reinsulate", "reinsure", "reintegrate",
        "reintend", "reinter", "reinterrupt", "reinterview", "reintroduce", "reinvent", "reinvert",
        "reinvest", "reinvestigate", "reinvigorate", "reinvite", "reinvolve", "reissue", "reiterate", "reject", "rejig", "rejoice", "rejoin", "rejudge", "rejuvenate", "rekindle",
        "reknit", "relabel", "relate", "relax", "relay", "relearn", "release",
        "relegate", "relend", "relent", "relet", "relicense", "relight", "reline", "relink", "relish", "relist", "relisten", "relit", "relive", "reload", "reloan",
        "relocate", "relock", "relubricate",
        "rely", "remain", "remake", "remand", "remark", "remarry", "remaster", "rematch", "remake", "remeet", "remelt", "remerge", "remigrate", "remind", "reminisce", "remint", "remit", "remix", "remodel",
        "remold", "remonetize", "remortgage", "remount", "remove", "rename", "rend", "render",
        "renege", "renew", "renominate", "renounce", "renovate", "rent", "reopen", "reorder",
        "reorganize", "reorient", "repackage", "repaint", "repair", "repaper", "reparse", "repartition", "repaste", "repatriate", "repay", "repeal", "repeat",
        "repel", "repent", "repeople", "reperform", "rephrase", "repine", "replace", "replant", "replay", "replenish", "replicate", "reply",
        "report", "repose", "repossess", "repot", "repower", "repractice",
        "reprehend", "repress", "reprieve",
        "reprimand", "reprint", "reprise", "reprocess", "reproduce", "reprove", "repulse",
        "repurchase", "repurpose", "repute", "request", "require", "requite", "reraise", "reread", "rerecord", "reroute", "rerun", "resaddle", "resample", "reschedule", "rescind", "rescore", "rescript",
        "rescue", "reseal", "research", "resect", "resell", "resemble", "resent", "reserve",
        "reset", "resettle", "reshape", "reshoot", "reshuffle", "reside", "resign", "resile",
        "resist", "resize", "resod", "resole", "resolve", "resonate", "resorb",
        "resort", "resound", "respect", "respire", "respond", "rest", "restart",
        "restate", "restock", "restore", "restrain", "restrict", "restring", "restructure",
        "result", "resume", "resupply", "resurface", "resurge", "resurrect", "resuscitate", "retail",
        "retain", "retake", "retaliate", "retard", "retch", "reteach", "retell", "retest", "retie",
        "retighten", "retile", "retime", "retire", "retitle", "retool", "retort", "retouch",
        "retrace", "retract", "retrain", "retread", "retreat", "retrench", "retrieve",
        "retrofit", "retrogress", "return", "retype", "reunite", "reuse", "rev",
        "revamp", "reveal", "revel", "revenge", "revere", "reverse", "revert", "review", "revile",
        "revise", "revitalize", "revive", "revoke", "revolt", "revolutionize", "revolve", "reward", "rewarm", "rewash", "rewatch", "rewax", "reweave", "rewed",
        "reweigh", "reweld", "rewind", "rewire", "reword", "rework", "rewrap", "rewrite", "rhyme",
        "rib", "ribbon", "rick", "ricochet", "rid", "riddle", "ridicule",
        "riff", "riffle", "rifle", "rift", "rig", "right", "rigidify", "rill", "rim", "rinse",
        "riot", "rip", "ripen", "ripple", "risk", "rite", "ritualize", "rival", "rive",
        "rivet", "roach", "roam", "roar", "roast", "rob", "robe", "robotize", "rock",
        "rocket", "rod", "rodeo", "roil", "roll", "romance", "romp", "roof", "rook",
        "room", "roost", "root", "rope", "rosin", "rot", "rotate", "rote", "rotor",
        "rouge", "rough", "roughen", "round", "rouse", "rout", "route", "rove", "row", "rowel",
        "rub", "rubbish", "rubric", "ruck", "ruckus", "rue",
        "ruff", "ruffle", "ruin", "rule", "rumble", "ruminate", "rummage", "rumor", "rump",
        "rupture", "rush", "rust", "rustle",
        "rut",
    ];
    for verb in verbs {
        add_base_verb(lexicon, verb);
    }
}

fn load_s_verbs(lexicon: &mut Lexicon) {
    let verbs = vec![
        "sensitize", "sequestrate", "shellac", "sidle", "sojourn",
        "somersault", "spelunk", "suborn", "syncopate",
        "smatter", "sublimate", "subsume", "supplicate",
        "sabotage", "sack", "sacrifice", "sadden", "saddle", "sag", "sail", "saint", "sake",
        "salivate", "salt", "salute", "salvage", "salve", "sample", "sanction",
        "sanctify", "sand", "sandbag", "sandwich", "sang", "sap", "sashay", "sass", "sate",
        "satiate", "satirize", "satisfy", "saturate", "saunter", "sauté", "saute", "savage", "save",
        "savor", "saw", "scab", "scaffold", "scald", "scale", "scalp", "scam", "scamp",
        "scamper", "scan", "scandalize", "scant", "scar", "scare", "scarify", "scat",
        "scatter", "scavenge", "scent", "schedule", "schematize", "scheme", "schlep", "schmooze",
        "school", "schuss", "sciatic", "scintillate", "scissor", "scoff", "scold",
        "scoop", "scoot", "scope", "scorch", "score", "scorn", "scotch", "scour", "scout",
        "scowl", "scrabble", "scrag", "scram", "scramble", "scrap", "scrape", "scratch", "scrawl",
        "scream", "screech", "screen", "screw", "scribble", "scribe", "scrimp", "script", "scroll",
        "scrub", "scrutinize", "scuff", "scuffle", "sculpt", "scurry", "scuttle", "scythe",
        "seal", "seam", "search", "season", "seat", "secede", "seclude", "second", "secrete",
        "section", "secularize", "secure", "sedate", "seduce", "seed", "seethe", "segregate",
        "seine", "seize", "select", "semblance", "senesce", "sense", "sentence",
        "sentiment", "separate", "sequence", "serenade", "serialize", "sermon",
        "serrate", "serve", "service", "set", "settle", "sever", "sew", "sex", "shack", "shackle",
        "shade", "shadow", "shaft", "shag", "sham", "shamble", "shame", "shampoo", "shank",
        "shape", "share", "sharpen", "shatter", "shave", "shear", "sheathe",
        "shed", "sheer", "sheet", "shelter", "shelve", "shepherd", "shield", "shift", "shill",
        "shimmer", "shimmy", "shin", "shingle", "shinny", "ship", "shirk", "shiver", "shock",
        "shoe", "shoo", "shop", "shore", "short", "shorten", "shout", "shove", "shovel", "show",
        "showboat", "shower", "shred", "shriek", "shrimp", "shrive", "shroud",
        "shrug", "shuck", "shudder", "shuffle", "shun", "shunt", "shush", "shut", "shuttle",
        "shy", "sibilate", "sicken", "side", "sidestep", "sidetrack", "sidewind",
        "sieve", "sift", "sigh", "sight", "sign", "signal", "signify", "silence", "silhouette",
        "sill", "silt", "silver", "simmer", "simper", "simplify", "simulate", "sin",
        "singe", "single", "sip", "sire", "sister", "site", "situate", "size", "sizzle", "skate",
        "skedaddle", "skein", "sketch", "skew", "ski", "skid", "skiff", "skim", "skimp",
        "skin", "skip", "skirmish", "skirt", "skit", "skitter", "skulk", "skull", "skunk",
        "skylark", "skydive", "skylight", "skype", "slab", "slack", "slacken", "slag", "slake",
        "slam", "slander", "slang", "slant", "slap", "slash", "slat", "slate", "slather", "slaughter",
        "slave", "sled", "sledge", "sleet", "sleeve", "sleuth", "slice", "slick",
        "slight", "slim", "slime", "slink", "slip", "slit", "slither", "sliver", "slob", "slobber",
        "slog", "slogan", "slop", "slope", "slot", "slouch", "slough", "slow",
        "sludge", "slug", "sluice", "slum", "slumber", "slump", "slur", "slurp", "smack", "smart", "smash", "smear", "smelt", "smile", "smirk", "smock",
        "smoke", "smooth", "smother", "smudge", "smuggle", "snack", "snaffle", "snag",
        "snake", "snap", "snare", "snark", "snarl", "snatch", "sneak", "sneer", "sneeze", "snicker",
        "sniff", "sniffle", "snip", "snipe", "snitch", "snivel", "snob", "snog", "snood", "snook",
        "snoop", "snooze", "snore", "snort", "snot", "snout", "snow", "snub", "snuck", "snuff",
        "snuffle", "snuggle", "soak", "soap", "soar", "sob", "sober", "socialize", "sock",
        "socket", "sod", "sodomize", "soften", "soil", "solace", "solarize", "solder",
        "soldier", "sole", "solemnize", "solicit", "solidify", "soliloquize", "solo", "solve",
        // Removed noun/adjective pollution: "son", "song", "sonic", "soul"
        // (mistagged verbs let "…play songs" validate as noun-compound +
        // "songs:VerbSg", hiding a real agreement violation).
        "soothe", "sop", "sophisticate", "sorb", "sort", "sough", "sound", "sour", "source",
        "souse", "souvenir", "sow", "space", "spade", "spam", "span", "spangle", "spank",
        "spar", "spare", "spark", "sparkle", "spasm", "spat", "spatchcock",
        "spate", "spatter", "spawn", "spear", "specialize", "specify", "speck", "speckle",
        "spectate", "speculate", "speech", "speed", "spell", "spew", "sphere", "spice",
        "spike", "spill", "spin", "spiral", "spirit", "spit", "spite", "spittle",
        "splash", "splay", "spleen", "splendor", "splice", "splint", "splinter", "split", "splosh",
        "splurge", "splutter", "spoil", "sponge", "sponsor", "spoof", "spook", "spool",
        "spoon", "spoor", "spore", "sport", "spot", "spout", "sprain", "sprat", "sprawl", "spray",
        "spread", "spree", "sprig", "sprinkle", "sprint", "sprite", "sprout", "spruce", "spry",
        "spud", "spume", "spur", "spurn", "spurt", "sputter", "spy", "squabble", "squad", "squall",
        "squander", "square", "squash", "squat", "squawk", "squeak", "squeal", "squeeze", "squelch",
        "squint", "squire", "squirm", "squirt", "stab", "stabilize", "stable", "stack",
        "staff", "stage", "stagger", "stagnate", "stain", "stair", "stake",
        "stalk", "stall", "stamp", "stance", "stanch", "standardize", "stank", "staple", "star",
        "starch", "stare", "start", "startle", "starve", "state", "station",
        "status", "stave", "stay", "stead", "steam", "steed", "steel", "steep", "steer", "stem",
        "stench", "step", "stereotype", "stew", "stiff", "stiffen", "stifle", "stigmatize", "still",
        "stilt", "stimulate", "sting", "stink", "stint", "stipulate", "stir", "stitch", "stock",
        "stoke", "stole", "stomach", "stomp", "stone", "stoop", "stop", "store", "storm", 
        "stow", "straddle", "strafe", "straggle", "straighten", "strain", "strand", "stray",
        "streak", "stream", "strengthen", "stress", "stretch", "strew", "strip", "stripe",
        "strive", "stroke", "stroll", "structure", "struggle", "strum", "strut", "stub", "stuck",
        "stud", "study", "stuff", "stumble", "stump", "stun", "stunt", "stupefy",
        "stutter", "style", "stymie", "sub", "subcontract", "subdivide", "subdue",
        "subject", "subjugate", "sublime", "submerge", "submit", "subordinate", "subscribe",
        "subside", "subsidize", "subsist", "substantiate", "substitute", "subtend", "subtitle",
        "subtract", "subvert", "succeed", "succor", "succumb", "suck", "suckle", "sue", "suffer",
        "suffice", "suffocate", "sugar", "suggest", "suit", "sulk", "sully", "sultan", "sum", "summarize", "summer", "summon", "sun", "sunbathe", "sunder", "sunk",
        "super", "supercharge", "superimpose", "superintend", "supervise",
        "supplant", "supple", "supply", "support", "suppose", "suppress",
        "surcharge", "surf", "surface", "surge", "surmise", "surmount", "surpass",
        "surprise", "surrender", "surround", "survey", "survive", "suspect", "suspend", "suspire",
        "sustain", "suture", "swab", "swaddle", "swagger", "swallow", "swamp", "swap",
        "swarm", "swash", "swat", "swath", "swathe", "sway", "sweat", "sweep", "sweeten",
        "swell", "swerve", "swig", "swill", "swindle", "swipe", "swirl", "switch",
        "swivel", "swizzle", "swoon", "swoop", "swoosh", "swop", "sword", "swore", "sworn",
        "swum", "swung", "syllabify", "symbolize", "sympathize", "symphonize", "sync",
        "synchronize", "syndicate", "syringe", "systematize",
    ];
    for verb in verbs {
        add_base_verb(lexicon, verb);
    }
}

fn load_t_verbs(lexicon: &mut Lexicon) {
    let verbs = vec![
        "tiptoe",  // was Unknown to the tagger entirely
        "tergiversate", "traduce", "tessellate", "titrate", "transmogrify",
        "trephine", "truckle",
        "tab", "taboo", "tabulate", "tack", "tackle", "tag", "tail", "tailgate", "tailor",
        "taint", "tale", "talk", "tally", "tame", "tamp", "tamper", "tan", "tangle", "tank",
        "tap", "tape", "taper", "tar", "target", "tarnish", "tarpaulin", "tarry",
        "task", "tassel", "taste", "tat", "tattle", "tattoo", "taunt", "tauten", "tax",
        "taxi", "team", "tease", "tee", "teem", "teeter", "teethe", "telecast", "telecommand",
        "telecommute", "teleconference", "telegraph", "telephone", "teleport", "telescope",
        "televise", "temper", "temporize", "tempt", "tend", "tender", "terminate",
        "tenon", "tenor", "tension", "tent", "tenure", "terrify", "territory",
        "terrorize", "test", "testify", "testimonial", "tether", "text", "texture", "thank",
        "thaw", "theft", "theme", "theorize", "thicken",
        "thieve", "thin", "thirst", "thorn",
        "thrash", "thread", "threaten", "thresh", "thrift", "thrill", "throb",
        "throng", "throttle", "thrum", "thrust", "thud", "thug", "thumb", "thump",
        "thunder", "thwart", "tick", "ticket", "tickle", "tide", "tidy", "tie", "tier",
        "tighten", "tile", "till", "tilt", "time", "tin", "ting", "tinge", "tinkle",
        "tinsel", "tint", "tip", "tipple", "tipsy", "tire", "tit", "tithe", "title",
        "titter", "tittle", "toady", "toast", "toboggan", "toe", "toil",
        "token", "tolerate", "toll", "tom", "tomb", "tone", "tong", "tongue", "tool",
        "toot", "top", "torch", "tore", "torment", "torn", "torpedo", "torque", "tort", "torture", "toss", "total", "tote", "totter", "touch", "tough", "toughen", "tour",
        "tout", "tow", "towel", "tower", "town", "toy", "trace", "track",
        "tract", "trade", "traffic", "tragic", "trail", "train", "traipse", "trait",
        "trammel", "tramp", "trample", "trance", "transact", "transcend", "transcribe",
        "transfer", "transfigure", "transform", "transfuse", "transgress", "transit", "translate",
        "transliterate", "transmigrate", "transmit", "transmute", "transpire", "transplant",
        "transport", "transpose", "trap", "trash", "travel", "traverse", "tread", "treasure",
        "treat", "treble", "trek", "tremble", "tremor", "trench", "trend",
        "trepan", "trespass", "tress", "trial", "tribe", "tribulate", "tribute", "trice", "trick",
        "trickle", "trifle", "trig", "trigger", "trim", "trinity", "trip", "triple",
        "triplet", "tripod", "triumph", "trivialize", "troll", "troop", "trot", "trouble", "trounce", "troupe", "trow", "truck", "trudge", "trump", "trumpet", "truncate", "truss", "trust",
        "try", "tub", "tube", "tuck", "tuft", "tug", "tumble", "tune", "tunnel", "turbinate", "turf", "turpentine", "turpitude", "turtle", "tussle", "tutor", 
        "twang", "tweak", "tweet", "tweeze", "twiddle", "twin",
        "twine", "twinkle", "twirl", "twist", "twit", "twitch", "twitter", "tying", "type",
        "typify", "tyrannize", "tyro",
    ];
    for verb in verbs {
        add_base_verb(lexicon, verb);
    }
}

fn load_u_verbs(lexicon: &mut Lexicon) {
    let verbs = vec![
        "unburden", "ulcerate",
        "ululate", "umpire",
        // Real un- verbs only (the bulk of the previous list was over-generated:
        // "unaccept", "unannoy", "unarrive" and the like are not English words).
        "unbalance", "unban", "unbend", "unbind", "unblock", "unbox", "unbuckle",
        "unbutton", "unbury", "unchain", "unclasp", "uncork", "uncover", "uncross",
        "uncurl", "undo", "undress", "unearth", "unfasten", "unfold", "unfreeze",
        "unfurl", "unglue", "unhand", "unhinge", "unhook", "unify", "unite", "unlace",
        "unlatch", "unleash", "unlearn", "unload", "unlock", "unloosen", "unmake",
        "unman", "unmask", "unpack", "unpick", "unpin", "unplug", "unravel", "unroll",
        "unsaddle", "unscrew", "unseal", "unseat", "unsettle", "unshackle", "unshoe",
        "unsnap", "unsnarl", "unstop", "unstrap", "unsubscribe", "untangle", "untie",
        "untighten", "untuck", "untwist", "unveil", "unwind", "unwrap", "unzip", "unyoke",
        // Removed "up" (adverb/particle; its VerbPl reading broke "Wake up").
        "upbraid", "update", "upend", "upgrade", "upheave", "uphold", "uplift", "upload",
        "upraise", "uproot", "upset", "upshift", "upskill", "upstage", "upturn", "urbanize",
        "urge", "urinate", "use", "usher", "usurp", "utilize", "utter",
    ];
    for verb in verbs {
        add_base_verb(lexicon, verb);
    }
}

fn load_v_verbs(lexicon: &mut Lexicon) {
    let verbs = vec![
        "vociferate", "ventriloquize", "vivisect",
        "vacate", "vaccinate", "vacillate", "vacuum", "vail",
        "valet", "validate", "value", "vamoose",
        "vamp", "vandalize", "vane", "vanish", "vanquish", "vantage", "vaporize",
        "vary", "vat", "vault", "vaunt", "veer", "vegetate", "vehemence", "vehicle",
        "veil", "veldt", "vellum", "vend", "venerate", "vent", "ventilate", "venture", "venue", "verb", "verbalize", "verdure", "verge",
        "verify", "verily", "vermin", "versify", "vert", "vertigo", "verve", "vest", "vestige", "vetch", "veto",
        "vex", "vibrate", "victim", "victimize", "victual", "video", "vie", "view",
        "vilify", "vindicate", "violate", "virtualize",
        "visage", "viscount", "visibility", "visit", "visor",
        "visualize", "vitalize", "vitiate", "vitrify", "vitriol", "vituperate", "viva",
        "vivify", "vocalize", "voice", "void", "volley", "volunteer",
        "vomit", "vote", "vouch", "vouchsafe", "vow", "vowel", "voyage", "vulcanize", "vulgarize",
        "vulnerate",
    ];
    for verb in verbs {
        add_base_verb(lexicon, verb);
    }
}

fn load_w_verbs(lexicon: &mut Lexicon) {
    let verbs = vec![
        "welter", "winkle",
        "wabble", "wack", "wad", "waddle", "wade", "waft", "wag", "wage", "wager",
        "wail", "wait", "waive", "wake", "waken", "walk", "wall", "wallop",
        "wallow", "waltz", "wand", "wander", "wane", "wangle", "want", "war", "ward", "ware",
        "warm", "warn", "warp", "warrant", "warren", "wash", "waste",
        "watch", "water", "waterproof", "watershed", "watermark", "waver", "wax", "way", "waylay",
        "weaken", "weal", "wean", "weaponize", "weary", "weasel", "weather", "weave",
        "web", "wed", "wedge", "wee", "weed", "weep", "weigh", "weight", "welcome",
        "weld", "welfare", "well", "welt", "wen", "wend", "were", "wet",
        "whack", "whale", "wham", "whap", "wheedle", "wheel", "wheeze",
        "whelp", "whet", "whey", "whiff", "while", "whimper", "whine", "whinny", "whip",
        "whippet", "whirl", "whisk", "whisper", "whistle", "whiten", "whittle", "whiz",
        "whodunit", "whomp", "whoop", "whop", "whore", "whorl", "wick", "widen", "widow",
        // Removed noun pollution: width, wife
        "wield", "wig", "wiggle", "wildcat", "wile", "will",
        "willing", "wilt", "wimple", "win", "wince", "winch", "wind", "window", "wine", "wing",
        "wink", "winnow", "winter", "wipe", "wire", "wise", "wish", "wisp", "wist", "wit", "witch",
        "withdraw", "wither", "withhold", "withstand", "witness", "wive", "wobble", "woe",
        "wolf", "wonder", "woo", "woof", "wool", "word", "work", "worm", "worry",
        "worsen", "worship", "worst", "wound", "wrangle", "wrap", "wreak",
        "wreathe", "wreck", "wrench", "wrest", "wrestle", "wretch", "wriggle", "wring", "wrinkle",
        "writhe", "wrong", "wrought", ];
    for verb in verbs {
        add_base_verb(lexicon, verb);
    }
}

fn load_x_verbs(lexicon: &mut Lexicon) {
    let verbs = vec![
        "xenograft", "xeriscape", "xerocopy", "xerograph", "xerox", "xiphoid", "xray", "xylograph",
        
    ];
    for verb in verbs {
        add_base_verb(lexicon, verb);
    }
}

fn load_y_verbs(lexicon: &mut Lexicon) {
    let verbs = vec![
        "yack", "yaff", "yage", "yah", "yak", "yank", "yap", "yard", "yarn", "yaw", "yawn",
        "yawp", "yclept", "yeah", "yearn", "yell", "yelp", "yen", "yep", "yest",
        "yield", "yip", "yodel", "yoga", "yoke", "yokel", "yonder",
        "yowl", "yuck", "yuk", "yule",
    ];
    for verb in verbs {
        add_base_verb(lexicon, verb);
    }
}

fn load_z_verbs(lexicon: &mut Lexicon) {
    let verbs = vec![
        "zap", "zeitgeist", "zero", "zest", "zigzag", "zing", "zip",
        "zipper", "zither", "zombify", "zone", "zoom", "zygote",
    ];
    for verb in verbs {
        add_base_verb(lexicon, verb);
    }
}