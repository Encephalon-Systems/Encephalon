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
}

// Base verbs only - suffixes handled dynamically
fn add_base_verb(lexicon: &mut Lexicon, base: &str) {
    lexicon.add_word(base, WordType::VerbBase);
    lexicon.add_word(base, WordType::VerbPl);
}

fn load_a_verbs(lexicon: &mut Lexicon) {
    let verbs = vec![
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
        "augment", "authenticate", "authorize", "avail", "avenge", "avert", "avoid", "avow",
        "await", "award", "awe",
    ];
    for verb in verbs {
        add_base_verb(lexicon, verb);
    }
}

fn load_b_verbs(lexicon: &mut Lexicon) {
    let verbs = vec![
        "babble", "baby", "back", "backfire", "backspace", "backtrack", "baffle", "bag",
        "bail", "bait", "bake", "balance", "balk", "balloon", "ballot", "ban", "band",
        "bandage", "bang", "banish", "bank", "bankrupt", "banter", "bar", "barbecue", "bare",
        "bargain", "barge", "bark", "barrage", "barricade", "barter", "base", "bash", "bask",
        "baste", "bat", "batch", "bathe", "battle", "bawl", "bay", "beacon", "beam", "bean",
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
        "brawl", "brazen", "breach", "breakfast", "breastfeed", "breathe", "breeze", "brew",
        "bribe", "bridge", "bridle", "brief", "brighten", "brim", "bristle", "broadcast",
        "broaden", "broil", "broker", "bronze", "brood", "brown", "browse", "bruise", "brush",
        "brutalize", "bubble", "buck", "bucket", "buckle", "bud", "budge", "budget", "buff",
        "buffer", "buffet", "bug", "bulge", "bulk", "bulldoze", "bully", "bump", "bunch",
        "bundle", "bungle", "bunk", "buoy", "burden", "burgle", "burn", "burp", "burrow",
        "bury", "bus", "bush", "bust", "bustle", "busy", "butcher", "butt", "butter",
        "butterfly", "button", "buzz", "bypass", "byplay",
    ];
    for verb in verbs {
        add_base_verb(lexicon, verb);
    }
}

fn load_c_verbs(lexicon: &mut Lexicon) {
    let verbs = vec![
        "cackle", "cage", "cake", "calculate", "call", "calm", "camouflage", "camp", "cancel",
        "candle", "cane", "cannon", "canoe", "canonize", "canter", "canvas", "cap",
        "capitalize", "capitulate", "capsize", "captain", "captivate", "capture", "caravan",
        "carbonate", "card", "care", "caress", "caricature", "carjack", "carmine", "carnage",
        "carol", "carp", "carpenter", "carry", "cart", "carve", "cascade", "case", "cash",
        "cask", "castigate", "castle", "casualty", "cat", "catalog", "catalyze", "catapult",
        "categorize", "cater", "catnap", "caucus", "caulk", "cause", "caution", "cave", "caw",
        "cease", "cede", "celebrate", "cement", "censor", "censure", "center", "centralize",
        "certify", "chain", "chair", "challenge", "chamber", "champ", "champion", "chance",
        "change", "channel", "chant", "chap", "characterize", "charge", "charm", "chart",
        "charter", "chase", "chat", "chatter", "cheapen", "cheat", "check", "checker", "cheer",
        "cheese", "cheerlead", "cherish", "chew", "chill", "chime", "chin", "chip", "chirp",
        "chisel", "chitchat", "choke", "chop", "chord", "choreograph", "chortle", "christen",
        "chronicle", "chuckle", "chug", "churn", "cinch", "circle", "circulate", "circumcise",
        "circumnavigate", "circumscribe", "cite", "civilize", "clack", "claim", "clamber",
        "clamor", "clamp", "clang", "clank", "clap", "clarify", "clash", "clasp", "class",
        "classify", "clatter", "claw", "clay", "clean", "cleanse", "clear", "cleave", "clench",
        "click", "climb", "clinch", "clink", "clip", "cloak", "clock", "clog", "clone", "close",
        "clothe", "cloud", "clout", "clown", "club", "cluck", "clue", "clump", "clutch", "coach",
        "coagulate", "coal", "coalesce", "coast", "coat", "coax", "cobble", "cock", "coddle",
        "code", "codify", "coerce", "coexist", "coffee", "cogitate", "cohabit", "cohere", "coil",
        "coin", "coincide", "coke", "collaborate", "collapse", "collar", "collect", "collide",
        "collocate", "collude", "color", "comb", "combat", "combine", "combust", "comfort",
        "command", "commemorate", "commence", "commend", "comment", "commercialize", "commingle",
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
        "convulse", "coo", "cook", "cool", "cooperate", "coordinate", "cop", "cope", "copper",
        "copy", "copyright", "coral", "cord", "cordon", "core", "cork", "corner", "coronate",
        "corpse", "correct", "correlate", "correspond", "corrode", "corrupt", "corset", "cosign",
        "cosset", "costume", "cough", "counsel", "count", "counter", "counteract", "counterfeit",
        "countermand", "counterpunch", "countersign", "couple", "course", "court", "covenant",
        "cover", "covet", "cow", "cower", "cozy", "crack", "crackle", "cradle", "craft", "cram",
        "cramp", "crane", "crank", "crap", "crash", "crate", "crave", "crawl", "craze", "creak",
        "cream", "crease", "create", "credit", "cremate", "crescendo", "crest", "crew", "crib",
        "crimp", "cringe", "crinkle", "cripple", "crisp", "criticize", "croak", "crock", "crony",
        "crook", "croon", "crop", "cross", "crossbreed", "crosscheck", "crosscut", "crouch",
        "crow", "crowd", "crown", "crucify", "crud", "cruise", "crumb", "crumble", "crumple",
        "crunch", "crush", "crust", "cry", "crypt", "crystallize", "cub", "cube", "cuckoo",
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
        "deliberate", "delight", "delimit", "delineate", "delinquish", "deliver", "delude",
        "deluge", "delve", "demagnetize", "demand", "demarcate", "demean", "dement", "demilitarize",
        "demineralize", "demist", "demo", "demobilize", "democratize", "demolish", "demonize",
        "demonstrate", "demoralize", "demote", "demystify", "denature", "denigrate", "denominate",
        "denote", "denounce", "dent", "denude", "deny", "depart", "depend", "depict", "depilate",
        "deplete", "deplore", "deploy", "deport", "depose", "deposit", "deprave", "depreciate",
        "depress", "deprive", "depute", "deputize", "derail", "derange", "deregulate", "deride",
        "derive", "derman", "derogate", "descant", "descend", "describe", "descry", "desecrate",
        "desert", "deserve", "design", "designate", "desire", "desist", "deskill", "desolate",
        "despair", "despise", "despite", "despoil", "destabilize", "destroy", "destruct",
        "detach", "detail", "detain", "detect", "deter", "deteriorate", "determine", "detest",
        "detonate", "detour", "detox", "detract", "detrain", "detransition", "devalue", "devastate",
        "develop", "deviate", "devil", "devise", "devoice", "devoid", "devote", "devour",
        "diagnose", "dial", "dialect", "dialog", "dice", "dictate", "diet", "differ",
        "differentiate", "diffract", "diffuse", "digest", "digitalize", "dignify", "digress",
        "dilate", "dilute", "dim", "diminish", "dimple", "din", "dine", "ding", "dip", "diplome",
        "direct", "dirt", "disable", "disabuse", "disadvantage", "disagree", "disallow",
        "disappear", "disappoint", "disapprove", "disarm", "disarrange", "disarray", "disassemble",
        "disavow", "disband", "disbar", "disbelieve", "disburse", "discard", "discern", "discharge",
        "discipline", "disclaim", "disclose", "discolor", "discombobulate", "discomfort",
        "discompose", "disconcert", "disconnect", "disconsolate", "discontent", "discontinue",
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
        "diversify", "divert", "divest", "divide", "divine", "divorce", "divulge", "dizzy", "dock",
        "doctor", "document", "dodge", "doff", "dog", "dogfight", "dogleg", "dogma", "doit", "dole",
        "doll", "dollar", "dolphin", "domesticate", "dominate", "domineer", "don", "donate",
        "dong", "donkey", "donor", "doom", "door", "dope", "dorm", "dose", "doss", "dot", "dote",
        "double", "doubt", "douse", "dovetail", "dow", "dowel", "dower", "down", "downcast",
        "download", "downplay", "downsize", "downturn", "draft", "drag", "dragoon", "drain",
        "dramatize", "drape", "drawl", "dread", "dredge", "drench", "dress", "dribble", "drift",
        "drill", "drip", "drizzle", "droll", "drool", "droop", "drop", "dross", "drought",
        "drown", "drowse", "drudge", "drug", "drum", "dry", "dual", "dub", "dubitate", "duck",
        "duct", "dude", "due", "duel", "duet", "duff", "dug", "dulcify", "dull", "dumb",
        "dumbfound", "dummy", "dump", "dune", "dunk", "dupe", "duplex", "duplicate", "durable",
        "durance", "duration", "dwarf", "dwindle", "dye", "dynamic", "dynamite",
    ];
    for verb in verbs {
        add_base_verb(lexicon, verb);
    }
}

fn load_e_verbs(lexicon: &mut Lexicon) {
    let verbs = vec![
        "ear", "earmark", "earn", "earth", "ease", "east", "eavesdrop", "ebb", "ebulliate",
        "echo", "eclipse", "economize", "eddy", "edge", "edify", "edit", "educate", "eek",
        "eerie", "efface", "effect", "effervesce", "effuse", "egg", "ego", "egress", "eject",
        "eke", "elaborate", "elapse", "elate", "elbow", "elect", "electrify", "elevate", "elicit",
        "eliminate", "elope", "elucidate", "elude", "emaciate", "email", "emanate", "emancipate",
        "embalm", "embargo", "embark", "embarrass", "embattle", "embed", "embellish", "embezzle",
        "embitter", "emblazon", "embody", "embolden", "emboss", "embrace", "embroider", "embroil",
        "emerge", "emigrate", "emit", "emote", "empale", "empanel", "empathize", "emphasize",
        "employ", "empower", "empty", "emulate", "emulsify", "enable", "enact", "enamel",
        "enchant", "encircle", "enclave", "enclose", "encode", "encompass", "encounter",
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
        "expurgate", "exquisite", "extend", "extenuate", "exteriorize", "exterminate", "externalize",
        "extinguish", "extirpate", "extol", "extort", "extract", "extradite", "extrapolate",
        "extricate", "extrude", "exuberate", "exude", "exult", "eye", "eyeball",
    ];
    for verb in verbs {
        add_base_verb(lexicon, verb);
    }
}

fn load_f_verbs(lexicon: &mut Lexicon) {
    let verbs = vec![
        "fable", "fabricate", "face", "facilitate", "factor", "fade", "faff", "fag", "fail",
        "faint", "fair", "fake", "falsify", "falter", "familiarize", "famish", "fan", "fancy",
        "fantasize", "fare", "farm", "fart", "fascinate", "fashion", "fast", "fasten", "fat",
        "fate", "father", "fathom", "fatigue", "fatten", "faucet", "fault", "favor", "fawn",
        "fax", "fear", "feast", "feather", "feature", "federalize", "fee", "feed", "feign",
        "feint", "felicitate", "fell", "felt", "ferment", "ferret", "ferry", "fertilize", "fester",
        "festival", "fetch", "fete", "fetishize", "fetter", "fever", "fiber", "fictionalize",
        "fiddle", "fidget", "field", "figure", "filch", "file", "fill", "film", "filter", "filth",
        "finagle", "finalize", "finance", "fine", "finger", "finish", "fire", "firm", "fish",
        "fissure", "fit", "fix", "fizz", "fizzle", "flag", "flagellate", "flail", "flair", "flak",
        "flake", "flame", "flank", "flap", "flare", "flash", "flatten", "flatter", "flaunt",
        "flavor", "flaw", "flay", "flea", "fleck", "fledge", "fleece", "fleet", "flesh", "flick",
        "flicker", "flight", "flimflam", "flinch", "flip", "flirt", "flit", "float", "flock",
        "flog", "flood", "floor", "flop", "floss", "flounce", "flounder", "flour", "flourish",
        "flout", "flow", "flower", "fluctuate", "fluff", "fluidize", "fluke", "flummox", "flunk",
        "flurry", "flush", "fluster", "flute", "flutter", "foal", "foam", "fob", "focus", "fog",
        "foil", "fold", "foliate", "follow", "foment", "fondle", "food", "fool", "foot", "footnote",
        "forage", "foray", "forbid", "force", "ford", "forecast", "foreclose", "foredoom",
        "foreground", "foreknow", "foretell", "forever", "forfeit", "forfend", "forge", "forget",
        "forgive", "forgo", "fork", "form", "formalize", "format", "formulate", "forsake", "fortify",
        "forward", "fossilize", "foster", "foul", "found", "founder", "fountain", "fox", "fracture",
        "fragment", "fragrance", "frame", "franchise", "frank", "frantic", "frap", "fraternize",
        "fray", "freak", "freckle", "free", "freight", "french", "frenzy", "frequent", "fresco",
        "freshen", "fret", "fright", "frighten", "fringe", "frisk", "frizzle", "frolic", "front",
        "frost", "froth", "frown", "fructify", "frugal", "fruit", "frustrate", "fry", "fuck",
        "fuddle", "fudge", "fuel", "fug", "fulfill", "full", "fumble", "fume", "fumigate",
        "function", "fund", "fungus", "funk", "funnel", "furbish", "furl", "furlough", "furnish",
        "furrow", "further", "fuse", "fuss", "fustigate", "futurize", "fuzz",
    ];
    for verb in verbs {
        add_base_verb(lexicon, verb);
    }
}

fn load_g_verbs(lexicon: &mut Lexicon) {
    let verbs = vec![
        "gab", "gabble", "gad", "gag", "gage", "gain", "gainsay", "gall", "galley", "gallivant",
        "galore", "galvanize", "gamble", "gambol", "game", "gander", "gang", "gape", "garbage",
        "garble", "garden", "gargle", "garland", "garner", "garnish", "garrison", "garter",
        "gas", "gash", "gasp", "gate", "gather", "gauche", "gaudy", "gauge", "gaunt", "gawk",
        "gaze", "gazette", "gear", "gee", "geld", "gel", "gelatinize", "geminate", "generalize",
        "generate", "genericize", "genet", "genuflect", "germinate", "gesticulate", "gesture",
        "ghost", "ghostwrite", "gibber", "gibe", "gift", "gig", "giggle", "gild", "gimp", "gin",
        "gird", "girdle", "girl", "girth", "gist", "gizzard", "glaciate", "glad", "gladden",
        "glamorize", "glance", "gland", "glare", "glass", "glaze", "gleam", "glean", "glide",
        "glimmer", "glimpse", "glint", "glissade", "glitter", "gloat", "globalize", "gloom",
        "glorify", "glory", "gloss", "glower", "glow", "glue", "glum", "glut", "gluttonize",
        "gnarl", "gnash", "gnat", "gnaw", "gnome", "goad", "goal", "gobble", "goggle", "gold",
        "golf", "gong", "goo", "good", "goof", "google", "goop", "goose", "gore", "gorge",
        "gorgeous", "gormandize", "gory", "gosh", "gospel", "gossip", "gouge", "gourd", "gout",
        "govern", "gown", "grab", "grace", "grade", "graduate", "graft", "grain", "grand",
        "grandstand", "grant", "granulate", "graph", "grapple", "grasp", "grass", "grate",
        "gratify", "gratulate", "grave", "gravel", "gravitate", "gravy", "gray", "graze", "grease",
        "great", "greed", "green", "greet", "grieve", "grill", "grim", "grimace", "grin", "grind",
        "grip", "gripe", "grit", "grizzle", "groan", "groat", "grocer", "grog", "groin", "groom",
        "groove", "grope", "gross", "grouch", "ground", "group", "grouse", "grout", "grove",
        "grub", "grudge", "grumble", "grunt", "guarantee", "guard", "guffaw", "guide", "guild",
        "guilt", "guinea", "guitar", "gulf", "gull", "gulp", "gum", "gun", "gurgle", "gush",
        "gust", "gut", "gutter", "guy", "guzzle", "gybe", "gym", "gyrate", "gyre",
    ];
    for verb in verbs {
        add_base_verb(lexicon, verb);
    }
}

fn load_h_verbs(lexicon: &mut Lexicon) {
    let verbs = vec![
        "habilitate", "habit", "habituate", "hack", "hackle", "haggle", "hail", "hair", "halberd",
        "halo", "halt", "halve", "ham", "hammer", "hamper", "hand", "handcuff", "handicap",
        "handle", "handstand", "hang", "hanker", "happen", "harangue", "harass", "harbor",
        "hard", "harden", "hare", "hark", "harken", "harm", "harmonize", "harness", "harp",
        "harpoon", "harridan", "harry", "harsh", "hasten", "hat", "hatch", "hate", "haul",
        "haunt", "haw", "hawk", "hazard", "haze", "head", "heal", "heap", "hearken", "hearten",
        "heat", "heave", "heckle", "hector", "hedge", "heed", "heel", "heft", "heighten", "heist",
        "helix", "hell", "helm", "help", "hem", "hemorrhage", "hen", "herald", "herb", "herd",
        "here", "heritage", "hesitate", "hew", "hex", "hey", "hibernate", "hie", "high", "hike",
        "hilar", "hinder", "hinge", "hint", "hip", "hire", "hiss", "hitch", "hive", "hoard",
        "hoax", "hob", "hobble", "hobby", "hobnob", "hock", "hoe", "hog", "hoist", "hole",
        "holiday", "hollow", "holster", "home", "hone", "honk", "honor", "hood", "hoodwink",
        "hoof", "hook", "hooligan", "hoop", "hoot", "hop", "hope", "horn", "hornswoggle", "horrify",
        "horse", "hose", "hospitalize", "host", "hostage", "hot", "hound", "house", "hover",
        "how", "howl", "huckster", "huddle", "hue", "huff", "hug", "hulk", "hull", "hum",
        "humanize", "humble", "humbug", "humiliate", "humor", "hump", "hunch", "hunger", "hunker",
        "hunt", "hurl", "hurry", "hurt", "hurtle", "husband", "hush", "husk", "hustle", "hut",
        "hybridize", "hydrate", "hydrogenate", "hyena", "hype", "hyphenate", "hypnotize", "hypothecate",
    ];
    for verb in verbs {
        add_base_verb(lexicon, verb);
    }
}

fn load_i_verbs(lexicon: &mut Lexicon) {
    let verbs = vec![
        "ice", "idealize", "identify", "idle", "idolize", "iff", "ignite", "ignore", "ilk",
        "ill", "illuminate", "illumine", "illustrate", "image", "imagine", "imbibe", "imbrue",
        "imbue", "imitate", "immerse", "immigrate", "immolate", "immortalize", "immunize",
        "imp", "impact", "impair", "impale", "impanel", "impart", "impeach", "impede", "impel",
        "imperil", "impinge", "implant", "implement", "implicate", "implode", "implore", "imply",
        "import", "impose", "impound", "impoverish", "impress", "imprint", "imprison", "improve",
        "improvise", "impugn", "impulse", "impute", "inactivate", "inaugurate", "incapacitate",
        "incarcerate", "incense", "incentivize", "incept", "inch", "incinerate", "incise",
        "incite", "incline", "include", "increment", "incriminate", "incubate", "inculcate",
        "incur", "incuse", "indebt", "indeed", "indemnify", "indent", "index", "indicate",
        "indict", "indigenize", "indite", "individualize", "induce", "induct", "indulge",
        "industrialize", "indwell", "inebriate", "infantilize", "infect", "infer", "infest",
        "infiltrate", "inflame", "inflate", "inflect", "inflict", "influence", "inform",
        "infract", "infringe", "infuriate", "infuse", "ingest", "ingrain", "ingratiate", "inhabit",
        "inhale", "inherit", "inhibit", "inhume", "initial", "initialize", "initiate", "inject",
        "injure", "ink", "inlay", "inlet", "innovate", "inoculate", "input", "inquire", "inquiry",
        "inroad", "inscribe", "inseminate", "insert", "inset", "insinuate", "insist", "inspect",
        "inspire", "inspirit", "install", "instance", "instantiate", "instigate", "instill",
        "institute", "instruct", "insulate", "insult", "insure", "integrate", "intend", "intensify",
        "inter", "interact", "interbreed", "intercede", "intercept", "interchange", "interdict",
        "interest", "interfere", "interject", "interlace", "interleave", "interlink", "interlock",
        "interlope", "interlude", "intermarry", "intermediate", "intermingle", "intermit",
        "intermix", "intern", "internalize", "internationalize", "interpellate", "interpolate",
        "interpose", "interpret", "interrogate", "interrupt", "intersect", "intersperse",
        "intertwine", "intervene", "interview", "interweave", "intimate", "intimidate", "intone",
        "intoxicate", "intrigue", "introduce", "introit", "intrude", "intrust", "intuit",
        "intumesce", "inundate", "inure", "invade", "invalidate", "inveigh", "inveigle", "invent",
        "inventory", "invert", "invest", "investigate", "invigorate", "invite", "invoke", "involve",
        "ionize", "irk", "iron", "irradiate", "irrigate", "irritate", "irrupt", "islamize",
        "isolate", "issue", "itch", "itemize", "iterate", "itinerate", "ivory",
    ];
    for verb in verbs {
        add_base_verb(lexicon, verb);
    }
}

fn load_j_verbs(lexicon: &mut Lexicon) {
    let verbs = vec![
        "jab", "jabber", "jack", "jackknife", "jackpot", "jade", "jag", "jail", "jam", "jamb",
        "jangle", "janitor", "jar", "jargon", "jasmine", "jaunt", "jaw", "jaywalk", "jazz",
        "jeer", "jell", "jelly", "jeopardize", "jerk", "jest", "jet", "jettison", "jewel",
        "jib", "jibe", "jig", "jiggle", "jigsaw", "jilt", "jingle", "jink", "jinx", "jitter",
        "job", "jockey", "jog", "joggle", "join", "joint", "joke", "jollify", "jolly", "jolt",
        "jostle", "jot", "jounce", "journey", "joust", "jovial", "jowl", "joy", "jubilate",
        "judge", "jug", "juggle", "juice", "jumble", "jump", "jumpstart", "junk", "junket",
        "junta", "jurisdiction", "justify", "jut", "jute", "juxtapose",
    ];
    for verb in verbs {
        add_base_verb(lexicon, verb);
    }
}

fn load_k_verbs(lexicon: &mut Lexicon) {
    let verbs = vec![
        "kabob", "kangaroo", "kaput", "karate", "kayak", "kazoo", "keel", "keelhaul", "keen",
        "kennel", "kernel", "kestrel", "ketch", "kettle", "key", "keyboard", "keystone", "khaki",
        "kibitz", "kick", "kid", "kidnap", "kidney", "kill", "kiln", "kilter", "kin", "kindle",
        "king", "kink", "kiosk", "kiss", "kit", "kitchen", "kite", "kitten", "kittle", "kiwi",
        "klutz", "knack", "knap", "knave", "knead", "knee", "knell", "knife", "knight", "knit",
        "knob", "knock", "knoll", "knot", "knuckle", "knurl", "koala", "kook", "kooky", "kraal",
        "kudos", "kumquat", "kung",
    ];
    for verb in verbs {
        add_base_verb(lexicon, verb);
    }
}

fn load_l_verbs(lexicon: &mut Lexicon) {
    let verbs = vec![
        "label", "labor", "lace", "lack", "lacquer", "lactate", "lad", "ladder", "lade", "laden",
        "lag", "lager", "lagoon", "laid", "lair", "lake", "lamb", "lambaste", "lame", "lament",
        "laminate", "lamp", "lance", "land", "landscape", "lane", "language", "languish", "lap",
        "lapse", "lard", "large", "lark", "larrup", "larynx", "lascivious", "lash", "lass",
        "lasso", "last", "latch", "late", "lather", "latitude", "latter", "lattice", "laud",
        "laugh", "launch", "launder", "laurel", "lava", "lavish", "law", "lawn", "lawsuit",
        "lay", "layer", "laze", "lazy", "leach", "leaf", "leaflet", "league", "leak", "lean",
        "leap", "lease", "leash", "least", "leaven", "lecture", "ledge", "leech", "leek", "leer",
        "leeward", "leg", "legacy", "legalize", "legate", "legend", "legislate", "legitimize",
        "leisure", "lemon", "lend", "length", "lenient", "lens", "lent", "leopard", "less",
        "lessen", "lesson", "lethal", "lethargize", "letter", "lettuce", "level", "lever",
        "levitate", "levy", "lewd", "lex", "liaise", "libel", "liberalize", "liberate", "liberty",
        "librate", "license", "lick", "lid", "lieu", "life", "lift", "ligament", "light", "lighten",
        "lignify", "like", "liken", "lilt", "lily", "limb", "limber", "lime", "limit", "limn",
        "limp", "line", "lineage", "lineal", "linger", "link", "lionize", "lip", "liquefy",
        "lisp", "list", "listen", "litigate", "litter", "live", "liven", "lizard", "load",
        "loaf", "loan", "loathe", "lob", "lobby", "lobe", "localize", "locate", "lock", "locker",
        "lodge", "loft", "log", "logicalize", "loiter", "loll", "lollop", "lone", "long", "look",
        "loom", "loop", "loosen", "loot", "lop", "lope", "lord", "loss", "lot", "lotion", "lottery",
        "loud", "lounge", "lour", "louse", "lousy", "love", "low", "lower", "lubricate", "luck",
        "lucrative", "lug", "lull", "lullaby", "lumber", "luminize", "lump", "lunch", "lunge",
        "lurch", "lure", "lurk", "luscious", "lush", "lust", "luster", "luxuriate", "lye",
        "lymph", "lynch", "lyricize",
    ];
    for verb in verbs {
        add_base_verb(lexicon, verb);
    }
}

fn load_m_verbs(lexicon: &mut Lexicon) {
    let verbs = vec![
        "macadamize", "mace", "macerate", "machinate", "machine", "mack", "mad", "madden",
        "magic", "magnetize", "magnify", "mail", "maim", "mainline", "maintain", "major",
        "malign", "malinger", "malleate", "malt", "maltreat", "man", "manage", "manacle",
        "mandate", "maneuver", "mangle", "manifest", "manifold", "manipulate", "manque",
        "mansion", "mantle", "manufacture", "manumit", "manure", "map", "mar", "march", "mare",
        "marginalize", "marinate", "mark", "market", "marry", "marshal", "marvel", "mash",
        "mask", "masquerade", "mass", "massacre", "massage", "mast", "master", "masticate",
        "masturbate", "mat", "match", "mate", "materialize", "maternalize", "matriculate",
        "matter", "mature", "maul", "mauve", "maximize", "maze", "meadow", "meager", "meal",
        "meander", "measure", "mechanize", "medal", "meddle", "mediate", "medicate", "medicine",
        "meditate", "mellow", "melt", "memorialize", "memorize", "menace", "mend", "menstruate",
        "mention", "mentor", "merchandise", "merge", "merit", "mesh", "mesmerize", "mess",
        "metabolize", "metal", "metamorphose", "mete", "meter", "methodize", "mew", "mewl",
        "micturate", "middle", "midwife", "miff", "migrate", "mildew", "milk", "mill", "mime",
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
        "moo", "mood", "moon", "moonlight", "moor", "moot", "mop", "mope", "moralize", "morph",
        "morrow", "mortar", "mortgage", "mortify", "mosaic", "mosey", "mothball", "mother",
        "motion", "motivate", "motor", "mottle", "mould", "mound", "mount", "mourn", "mouse",
        "mouth", "move", "movie", "mow", "muck", "mud", "muddle", "muff", "muffle", "mulch",
        "mule", "mull", "multiply", "mumble", "mummify", "mump", "munch", "murder", "murmur",
        "muscle", "muse", "mush", "mushroom", "muss", "must", "muster", "mutate", "mute",
        "mutilate", "mutiny", "mutter", "muzzle", "myelinate", "mythologize",
    ];
    for verb in verbs {
        add_base_verb(lexicon, verb);
    }
}

fn load_n_verbs(lexicon: &mut Lexicon) {
    let verbs = vec![
        "nab", "nadir", "nag", "nail", "name", "nap", "narrate", "narrow", "nasalize", "nasty",
        "nationalize", "natter", "naturalize", "naught", "nauseate", "navigate", "near", "neat",
        "neaten", "necessitate", "neck", "necklace", "need", "needle", "negate", "negative",
        "neglect", "negligee", "negotiate", "neighbor", "neon", "nerve", "nest", "nestle", "net",
        "nettle", "network", "neuter", "neutralize", "nibble", "nice", "nick", "nickel", "nickname",
        "niggle", "nip", "nitpick", "nitrate", "nitrify", "nitrogenize", "nix", "no", "nobble",
        "nock", "nod", "noise", "nomadize", "nominate", "nonplus", "noodle", "nook", "noose",
        "normalize", "nose", "nosebleed", "notch", "note", "notice", "notify", "notion", "nourish",
        "novel", "novelize", "nub", "nudge", "nuke", "null", "nullify", "numb", "number", "numerate",
        "nurse", "nurture", "nut", "nutate", "nutrient", "nutrify", "nuzzle",
    ];
    for verb in verbs {
        add_base_verb(lexicon, verb);
    }
}

fn load_o_verbs(lexicon: &mut Lexicon) {
    let verbs = vec![
        "oaf", "oak", "oar", "oasis", "oat", "oath", "obdurate", "obeah", "obey", "obfuscate",
        "object", "objurgate", "oblate", "oblige", "oblique", "obliterate", "obliviate", "oblong",
        "obnoxiate", "observe", "obsess", "obsolete", "obstacle", "obstinate", "obstruct",
        "obtain", "obtrude", "obtund", "obturate", "obviate", "occident", "occlude", "occult",
        "occupy", "occur", "ocean", "ochre", "octagon", "octave", "octopus", "odd", "ode",
        "odor", "off", "offend", "offer", "offload", "offset", "offshoot", "offspring", "ogle",
        "oil", "oink", "ointment", "okay", "old", "olive", "omen", "omit", "onboard", "oncoming",
        "one", "onerous", "onion", "onlook", "onscreen", "onslaught", "ooze", "opacity", "opal",
        "opalesce", "open", "operate", "opine", "oppose", "oppress", "opt", "optimize", "option",
        "opulent", "oracle", "oral", "orange", "orate", "orbit", "orchard", "orchestrate", "order",
        "ordinate", "organize", "orient", "origami", "originate", "ornament", "ornate", "orphan",
        "oscillate", "osculate", "ossify", "ostracize", "oust", "out", "outargue", "outbalance",
        "outbid", "outbluff", "outbound", "outbreak", "outburst", "outcast", "outclass",
        "outcome", "outcrop", "outcry", "outdate", "outdistance", "outdo", "outdraw", "outdress",
        "outdrive", "outeat", "outface", "outfall", "outfit", "outflank", "outfly", "outfox",
        "outgeneral", "outgo", "outgrow", "outguess", "outhit", "outhouse", "outing", "outjump",
        "outlast", "outlaw", "outlay", "outlearn", "outlive", "outlook", "outmaneuver", "outmatch",
        "outmeasure", "outmuscle", "outnumber", "outpace", "outperform", "outplay", "outpoint",
        "outpoll", "outpour", "outprice", "outrace", "outrank", "outreach", "outride", "outrival",
        "outrun", "outsail", "outscore", "outsell", "outset", "outshine", "outshoot", "outsider",
        "outsit", "outsize", "outsmart", "outsource", "outspan", "outspend", "outstay", "outstretch",
        "outstrip", "outtalk", "outthink", "outvote", "outwait", "outwalk", "outward", "outwear",
        "outwit", "outwork", "outwrite", "outyell", "outzen", "oval", "ovate", "oven", "over",
        "overachieve", "overact", "overanalyze", "overawe", "overbalance", "overbear", "overbid",
        "overblow", "overboard", "overbook", "overbuild", "overburden", "overbuy", "overcame",
        "overcast", "overcharge", "overcoat", "overcome", "overcook", "overcount", "overcover",
        "overcrowd", "overdo", "overdose", "overdraw", "overdress", "overdrive", "overdue",
        "overeager", "overeat", "overemphasize", "overestimate", "overexert", "overexpose",
        "overextend", "overfill", "overfish", "overflow", "overfly", "overfulfill", "overgraze",
        "overgrow", "overhang", "overharden", "overhaul", "overhead", "overhear", "overheat",
        "overindulge", "overissue", "overjump", "overkill", "overladen", "overland", "overlap",
        "overlay", "overleap", "overlie", "overload", "overlook", "overlord", "overly", "overmaster",
        "overmatch", "overmeasure", "overmedicate", "overmine", "overmix", "overmuch", "overnight",
        "overpass", "overpay", "overplay", "overpower", "overprint", "overproduce", "overprotect",
        "overrate", "overreach", "overreact", "override", "overrule", "overrun", "oversee",
        "oversell", "overshadow", "overshoot", "oversight", "oversimplify", "oversleep",
        "overspend", "overstate", "overstay", "overstep", "overstock", "overstretch", "overstrike",
        "overstuff", "overt", "overtake", "overtalk", "overtax", "overthink", "overthrow",
        "overtime", "overtone", "overtop", "overtrain", "overturn", "overuse", "overvalue",
        "overview", "overwhelm", "overwind", "overwork", "overworry", "overwrite", "ovulate",
        "owe", "own", "oxidize", "oxygenate", "oyster",
    ];
    for verb in verbs {
        add_base_verb(lexicon, verb);
    }
}

fn load_p_verbs(lexicon: &mut Lexicon) {
    let verbs = vec![
        "pace", "pacify", "pack", "package", "paddle", "pad", "padlock", "page", "pail", "pain",
        "paint", "pair", "pal", "palace", "pale", "pall", "palm", "palpate", "palpitate", "pamper",
        "pan", "panel", "panic", "pant", "paper", "par", "parade", "paralyze", "paramecium",
        "paraphrase", "parasite", "parboil", "parcel", "parch", "pardon", "pare", "parent",
        "park", "parley", "parody", "parole", "parrot", "parse", "part", "participate", "partition",
        "partner", "party", "pass", "paste", "pastel", "pasteurize", "pasture", "pat", "patch",
        "patent", "patrol", "patronize", "patter", "pattern", "pause", "pave", "paw", "pawn",
        "pay", "peace", "peach", "peak", "peal", "peck", "peculate", "pedal", "peddle", "pedestal",
        "peek", "peel", "peep", "peer", "peg", "pellet", "pelt", "pen", "penalize", "pencil",
        "penetrate", "penny", "people", "pepper", "perambulate", "perceive", "perch", "percolate",
        "perfect", "perform", "perfume", "perish", "perk", "perm", "permeate", "permit", "perpetrate",
        "perpetuate", "perplex", "persecute", "persevere", "persist", "personify", "perspire",
        "persuade", "perturb", "pervade", "pervert", "pester", "pestle", "pet", "petition",
        "petrify", "pettifog", "petty", "phase", "phone", "photo", "photocopy", "photograph",
        "phrase", "pick", "pickle", "picnic", "picture", "piece", "pierce", "pig", "pigeonhole",
        "piggyback", "pike", "pile", "pilfer", "pill", "pillage", "pillory", "pilot", "pin",
        "pincher", "pine", "ping", "pinion", "pink", "pinnacle", "pioneer", "pipe", "pirate",
        "piss", "pit", "pitch", "pith", "pity", "pivot", "placate", "place", "plague", "plain",
        "plan", "plane", "plant", "plaster", "plate", "platitude", "play", "plead", "please",
        "pledge", "plenty", "plight", "plod", "plop", "plot", "plow", "pluck", "plug", "plumb",
        "plume", "plump", "plunder", "plunge", "plunk", "pocket", "poem", "poetize", "point",
        "poise", "poison", "poke", "polarize", "pole", "police", "polish", "politicize", "poll",
        "pollute", "pommel", "pond", "ponder", "pony", "pool", "poop", "poor", "pop", "pope",
        "popularize", "pore", "porn", "port", "portend", "portrait", "pose", "position", "possess",
        "post", "postdate", "postpone", "posture", "pot", "pound", "pour", "pout", "poverty",
        "powder", "power", "practice", "praise", "prance", "prank", "prate", "prattle", "pray",
        "preach", "precede", "precipitate", "precis", "preclude", "predate", "predecease",
        "predetermine", "predicate", "predict", "predominate", "preen", "preface", "prefer",
        "prefix", "pregnancy", "preheat", "prejudge", "prejudice", "prelude", "premeditate",
        "premier", "premiere", "premise", "preoccupy", "prep", "prepare", "prepay", "preponderate",
        "preposition", "prepossess", "preposterous", "prerecord", "presage", "prescribe",
        "present", "preserve", "preset", "preside", "press", "pressure", "presume", "presuppose",
        "pretend", "pretest", "pretext", "pretty", "prevail", "prevent", "preview", "prey",
        "price", "prick", "prickle", "pride", "prim", "prime", "primrose", "print", "prioritize",
        "prise", "prison", "pristine", "privacy", "privateer", "privatize", "privilege", "privity",
        "privy", "prize", "probate", "probe", "problem", "proceed", "process", "proclaim",
        "procreate", "procure", "prod", "produce", "profane", "profess", "professionalize",
        "professor", "proffer", "profit", "profound", "profuse", "program", "progress", "prohibit",
        "project", "proliferate", "prolong", "promenade", "promise", "promote", "prompt", "prone",
        "pronounce", "proof", "proofread", "prop", "propagate", "propel", "proper", "prophesy",
        "propose", "proposition", "propound", "proscribe", "prosecute", "proselytize", "prospect",
        "prosper", "protect", "protest", "protract", "proud", "prove", "proverb", "provide",
        "province", "provoke", "prowl", "prune", "pry", "psych", "psychoanalyze", "publicize",
        "publish", "puck", "pucker", "puff", "puke", "pull", "pulp", "pulse", "pump", "pun",
        "punch", "puncture", "punish", "punt", "pupate", "purchase", "puree", "purge", "purify",
        "purl", "purple", "purport", "purpose", "purr", "purse", "pursue", "purvey", "push",
        "pussyfoot", "put", "putrefy", "putt", "putter", "puzzle", "pyramid", "pyre",
    ];
    for verb in verbs {
        add_base_verb(lexicon, verb);
    }
}

fn load_q_verbs(lexicon: &mut Lexicon) {
    let verbs = vec![
        "quack", "quadruple", "quaff", "quail", "quaint", "quake", "qualify", "qualm", "quandary",
        "quantify", "quarantine", "quarrel", "quarry", "quarter", "quarterback", "quash", "quasi",
        "quaver", "queen", "queer", "quell", "quench", "querry", "query", "quest", "question",
        "queue", "quibble", "quick", "quicken", "quiddle", "quiesce", "quiet", "quieten", "quill",
        "quilt", "quintuple", "quip", "quirk", "quit", "quiver", "quiz", "quod", "quorum",
        "quote", "quotient",
    ];
    for verb in verbs {
        add_base_verb(lexicon, verb);
    }
}

fn load_r_verbs(lexicon: &mut Lexicon) {
    let verbs = vec![
        "rabbi", "rabbit", "rabble", "race", "rack", "racket", "radiate", "radio", "radish",
        "raffle", "raft", "rag", "rage", "raid", "rail", "rain", "raise", "rake", "rally",
        "ram", "ramble", "ramp", "rampage", "rampant", "rampike", "ranch", "range", "rank",
        "rankle", "ransack", "ransom", "rant", "rap", "rape", "rarefy", "rasp", "rat", "ratchet",
        "rate", "rather", "ratify", "ratio", "ration", "rationalize", "rattle", "ravage", "rave",
        "ravel", "raven", "ravish", "raw", "ray", "raze", "razor", "reabsorb", "reaccept",
        "reaccess", "reacquaint", "reacquire", "react", "readapt", "readdress", "readjust",
        "readmit", "readopt", "readorn", "readvance", "readvertise", "readvise", "ready", "reaffirm",
        "reafforest", "reagent", "reagin", "realize", "reallocate", "reallow", "reanalyze",
        "reanimate", "reanswer", "reappear", "reapply", "reappoint", "reapportion", "reappraise",
        "reappropriate", "reapprove", "reargue", "rearm", "rearrange", "rearrest", "reascend",
        "reascertain", "reask", "reassemble", "reassert", "reassess", "reassign", "reassimilate",
        "reassist", "reassociate", "reassume", "reassure", "reattach", "reattack", "reattain",
        "reattempt", "reattend", "reaudit", "reave", "reawake", "rebalance", "reban", "rebarb",
        "rebate", "rebathe", "rebecome", "rebegin", "rebehold", "rebel", "rebind", "rebirth",
        "rebloom", "reboot", "rebore", "rebound", "rebreed", "rebridge", "rebrief", "rebroadcast",
        "rebuild", "rebuke", "rebury", "rebus", "rebut", "recalculate", "recall", "recant",
        "recap", "recapitalize", "recapitulate", "recapture", "recast", "recede", "receive",
        "recenter", "recess", "rechannel", "recharge", "recheck", "rechristen", "recirculate",
        "recite", "reck", "reckon", "reclaim", "reclassify", "recline", "reclose", "reclothe",
        "recode", "recoin", "recollect", "recolor", "recombine", "recommit", "recompense",
        "recompile", "recompose", "recompute", "reconceive", "reconcentrate", "reconcile",
        "recondense", "recondition", "reconduct", "reconfirm", "reconnect", "reconquer",
        "reconsecrate", "reconsider", "reconsign", "reconsolidate", "reconstitute", "reconstruct",
        "reconvene", "reconvert", "reconvince", "recook", "recopy", "record", "recount",
        "recouple", "recoup", "recover", "recreate", "recross", "recruit", "rectify", "recut",
        "recycle", "redact", "redate", "redden", "redecorate", "rededicate", "redeem", "redefine",
        "redefy", "redeploy", "redesign", "redetermine", "redevelop", "redirect", "rediscover",
        "redistribute", "redivide", "redline", "redo", "redouble", "redound", "redraft", "redraw",
        "redress", "reduce", "reduplicate", "redye", "reecho", "reedify", "reedit", "reeducate",
        "reef", "reek", "reel", "reemploy", "reenact", "reenforce", "reengage", "reenjoy",
        "reenlarge", "reenlist", "reenslave", "reenter", "reenthrone", "reentitle", "reentrust",
        "reentry", "reenvelop", "reenvision", "reequip", "reerect", "reescalate", "reestablish",
        "reevaluate", "reexamine", "reexchange", "reexcite", "reexecute", "reexert", "reexhibit",
        "reexist", "reexplain", "reexplode", "reexplore", "reexport", "reexpose", "reexpress",
        "reextend", "ref", "reface", "refashion", "refasten", "refeature", "refeed", "refeel",
        "refence", "refer", "referee", "reference", "refight", "refill", "refilm", "refilter",
        "refinance", "refine", "refinish", "refire", "refit", "reflag", "reflate", "reflect",
        "refloat", "reflood", "refloor", "reflux", "refly", "refocus", "refold", "refollow",
        "reforest", "reforge", "reforget", "reforgive", "reform", "reformat", "refortify",
        "refract", "refrain", "reframe", "refreeze", "refriend", "refront", "refuel", "refuge",
        "refund", "refurbish", "refurnish", "refuse", "refute", "regain", "regal", "regale",
        "regard", "regather", "regear", "regenerate", "regift", "regild", "regime", "region",
        "register", "regive", "reglaze", "reglet", "regloss", "reglove", "reglow", "reglue",
        "regorge", "regrade", "regrant", "regraph", "regrasp", "regress", "regret", "regrind",
        "regrip", "regroove", "regroup", "regrow", "reguard", "regulate", "regurgitate", "rehab",
        "rehandle", "rehang", "reharden", "rehash", "rehear", "reheat", "reheel", "rehide",
        "rehire", "rehome", "rehouse", "reign", "reignite", "reimburse", "reimplant", "reimport",
        "reimpose", "reimpress", "reimprint", "reimprison", "reimprove", "reinaugurate", "reincarnate",
        "reincense", "reincorporate", "reincrease", "reincur", "reindict", "reinduct", "reindulge",
        "reinfect", "reinflame", "reinflate", "reinflict", "reinforce", "reinform", "reinfuse",
        "reingest", "reinhabit", "reinhale", "reinhibit", "reinitialize", "reinject", "reinjure",
        "reink", "reinnovate", "reinoculate", "reinscribe", "reinsert", "reinsist", "reinspect",
        "reinspire", "reinstall", "reinstate", "reinstruct", "reinsulate", "reinsure", "reintegrate",
        "reintend", "reinter", "reinterrupt", "reinterview", "reintroduce", "reinvent", "reinvert",
        "reinvest", "reinvestigate", "reinvigorate", "reinvite", "reinvolve", "reissue", "reit",
        "reiterate", "reject", "rejig", "rejoice", "rejoin", "rejudge", "rejuvenate", "rekindle",
        "reknit", "reknow", "relabel", "relace", "relate", "relax", "relay", "relearn", "release",
        "relegate", "relend", "relent", "relet", "relevel", "relicense", "relight", "relike",
        "reline", "relink", "relish", "relist", "relisten", "relit", "relive", "reload", "reloan",
        "relocate", "relock", "relodge", "relook", "relose", "relove", "relower", "relubricate",
        "reluct", "relume", "rely", "remain", "remake", "remand", "remark", "remarry", "remask",
        "remaster", "rematch", "remake", "remeet", "remelt", "remend", "remerge", "remesure",
        "remigrate", "remind", "reminisce", "remint", "remiss", "remit", "remix", "remodel",
        "remold", "remonetize", "remortgage", "remount", "remove", "rename", "rend", "render",
        "renege", "renew", "renominate", "renounce", "renovate", "rent", "reopen", "reorder",
        "reorganize", "reorient", "repackage", "repaint", "repair", "repaper", "reparse", "repart",
        "repartition", "repass", "repaste", "repat", "repatriate", "repay", "repeal", "repeat",
        "repel", "repent", "repeople", "repercussion", "reperform", "rephrase", "repine", "repique",
        "replace", "replant", "replay", "replenish", "replete", "replica", "replicate", "reply",
        "report", "repose", "repossess", "repot", "repound", "repour", "repower", "repractice",
        "repraise", "repreach", "repredict", "reprehend", "reprent", "repress", "reprieve",
        "reprimand", "reprint", "reprise", "reprocess", "reproduce", "reproof", "reprove", "repulse",
        "repurchase", "repurpose", "repute", "request", "requiem", "require", "requite", "rerack",
        "rerail", "reraise", "reran", "reread", "rerecord", "reroute", "rerun", "resaddle", "resail",
        "resalute", "resample", "resaw", "resay", "reschedule", "rescind", "rescore", "rescript",
        "rescue", "reseal", "research", "resect", "resell", "resemble", "resent", "reserve",
        "reset", "resettle", "reshape", "reshoot", "reshuffle", "reside", "resign", "resile",
        "resin", "resist", "resize", "resod", "resole", "resolve", "resonant", "resonate", "resorb",
        "resort", "resound", "respect", "respire", "respite", "respond", "rest", "restart",
        "restate", "restock", "restore", "restrain", "restrict", "restring", "restructure",
        "result", "resume", "resupply", "resurface", "resurge", "resurrect", "resuscitate", "retail",
        "retain", "retake", "retaliate", "retard", "retch", "reteach", "retell", "retest", "retie",
        "retighten", "retile", "retime", "retire", "retitle", "retool", "retort", "retouch",
        "retrace", "retract", "retrain", "retread", "retreat", "retrench", "retribute", "retrieve",
        "retrofit", "retrogress", "retrospect", "return", "retype", "reunite", "reuse", "rev",
        "revamp", "reveal", "revel", "revenge", "revere", "reverse", "revert", "review", "revile",
        "revise", "revitalize", "revive", "revoke", "revolt", "revolutionize", "revolve", "revue",
        "revulse", "reward", "rewarm", "rewash", "rewatch", "rewater", "rewax", "reweave", "rewed",
        "reweigh", "reweld", "rewind", "rewire", "reword", "rework", "rewrap", "rewrite", "rhyme",
        "rib", "ribbon", "rice", "rich", "rick", "ricochet", "rid", "riddle", "ridge", "ridicule",
        "riff", "riffle", "rifle", "rift", "rig", "right", "rigidify", "rill", "rim", "rinse",
        "riot", "rip", "ripe", "ripen", "ripple", "risk", "rite", "ritualize", "rival", "rive",
        "river", "rivet", "roach", "roam", "roar", "roast", "rob", "robe", "robotize", "rock",
        "rocket", "rod", "rodeo", "roil", "role", "roll", "romance", "romp", "roof", "rook",
        "room", "roost", "root", "rope", "rose", "rosin", "rot", "rotate", "rote", "rotor",
        "rouge", "rough", "roughen", "round", "rouse", "rout", "route", "rove", "row", "rowel",
        "royal", "rub", "rubber", "rubbish", "rubble", "rubric", "ruck", "ruckus", "rudder", "rue",
        "ruff", "ruffle", "rug", "ruin", "rule", "rumble", "ruminate", "rummage", "rumor", "rump",
        "rune", "rung", "runnel", "runner", "rupture", "rural", "ruse", "rush", "rust", "rustle",
        "rut",
    ];
    for verb in verbs {
        add_base_verb(lexicon, verb);
    }
}

fn load_s_verbs(lexicon: &mut Lexicon) {
    let verbs = vec![
        "sabotage", "sack", "sacrifice", "sadden", "saddle", "sag", "sail", "saint", "sake",
        "salivate", "sallow", "salt", "salute", "salvage", "salve", "sample", "sanction",
        "sanctify", "sand", "sandbag", "sandwich", "sang", "sap", "sashay", "sass", "sate",
        "satiate", "satirize", "satisfy", "saturate", "saunter", "sauté", "savage", "save",
        "savor", "saw", "scab", "scaffold", "scald", "scale", "scalp", "scam", "scamp",
        "scamper", "scan", "scandalize", "scant", "scar", "scare", "scarify", "scarp", "scat",
        "scatter", "scavenge", "scent", "schedule", "schematize", "scheme", "schlep", "schmooze",
        "school", "schuss", "sciatic", "science", "scintillate", "scissor", "scoff", "scold",
        "scoop", "scoot", "scope", "scorch", "score", "scorn", "scotch", "scour", "scout",
        "scowl", "scrabble", "scrag", "scram", "scramble", "scrap", "scrape", "scratch", "scrawl",
        "scream", "screech", "screen", "screw", "scribble", "scribe", "scrimp", "script", "scroll",
        "scrub", "scrutinize", "scuff", "scuffle", "sculpt", "scurry", "scuttle", "scythe",
        "seal", "seam", "search", "season", "seat", "secede", "seclude", "second", "secrete",
        "section", "secularize", "secure", "sedate", "seduce", "seed", "seethe", "segregate",
        "seine", "seize", "select", "semblance", "senesce", "senior", "sense", "sentence",
        "sentiment", "sentinel", "separate", "sequence", "serenade", "serialize", "sermon",
        "serrate", "serve", "service", "set", "settle", "sever", "sew", "sex", "shack", "shackle",
        "shade", "shadow", "shaft", "shag", "sham", "shamble", "shame", "shampoo", "shank",
        "shape", "share", "shark", "sharpen", "shatter", "shave", "shawl", "shear", "sheathe",
        "shed", "sheer", "sheet", "shelter", "shelve", "shepherd", "shield", "shift", "shill",
        "shimmer", "shimmy", "shin", "shingle", "shinny", "ship", "shirk", "shiver", "shock",
        "shoe", "shoo", "shop", "shore", "short", "shorten", "shout", "shove", "shovel", "show",
        "showboat", "shower", "shred", "shriek", "shrill", "shrimp", "shrine", "shrive", "shroud",
        "shrug", "shuck", "shudder", "shuffle", "shun", "shunt", "shush", "shut", "shuttle",
        "shy", "sibilate", "sick", "sicken", "side", "sidestep", "sidetrack", "sidewind",
        "sieve", "sift", "sigh", "sight", "sign", "signal", "signify", "silence", "silhouette",
        "silk", "sill", "silt", "silver", "simmer", "simper", "simplify", "simulate", "sin",
        "singe", "single", "sip", "sire", "sister", "site", "situate", "size", "sizzle", "skate",
        "skedaddle", "skein", "sketch", "skew", "ski", "skid", "skiff", "skill", "skim", "skimp",
        "skin", "skip", "skirmish", "skirt", "skit", "skitter", "skulk", "skull", "skunk", "sky",
        "skylark", "skydive", "skylight", "skype", "slab", "slack", "slacken", "slag", "slake",
        "slam", "slander", "slang", "slant", "slap", "slash", "slat", "slate", "slather", "slaughter",
        "slave", "sled", "sledge", "sleet", "sleeve", "slender", "sleuth", "slice", "slick",
        "slight", "slim", "slime", "slink", "slip", "slit", "slither", "sliver", "slob", "slobber",
        "slog", "slogan", "slop", "slope", "sloppy", "slot", "sloth", "slouch", "slough", "slow",
        "sludge", "slug", "sluice", "slum", "slumber", "slump", "slur", "slurp", "slush", "sly",
        "smack", "small", "smart", "smash", "smear", "smelt", "smile", "smirk", "smock", "smog",
        "smoke", "smooth", "smother", "smudge", "smuggle", "snack", "snaffle", "snag", "snail",
        "snake", "snap", "snare", "snark", "snarl", "snatch", "sneak", "sneer", "sneeze", "snicker",
        "sniff", "sniffle", "snip", "snipe", "snitch", "snivel", "snob", "snog", "snood", "snook",
        "snoop", "snooze", "snore", "snort", "snot", "snout", "snow", "snub", "snuck", "snuff",
        "snuffle", "snug", "snuggle", "soak", "soap", "soar", "sob", "sober", "socialize", "sock",
        "socket", "sod", "sodomize", "sofa", "soften", "soil", "solace", "solarize", "solder",
        "soldier", "sole", "solemnize", "solicit", "solidify", "soliloquize", "solo", "solve",
        "somber", "some", "son", "song", "sonic", "soothe", "sop", "sophisticate", "soprano",
        "sorb", "sore", "sorrow", "sort", "sough", "soul", "sound", "soup", "sour", "source",
        "souse", "south", "souvenir", "sow", "space", "spade", "spam", "span", "spangle", "spank",
        "spar", "spare", "spark", "sparkle", "sparrow", "sparse", "spasm", "spat", "spatchcock",
        "spate", "spatter", "spawn", "spear", "specialize", "specify", "speck", "speckle",
        "spectate", "spectrum", "speculate", "speech", "speed", "spell", "spew", "sphere", "spice",
        "spider", "spike", "spill", "spin", "spine", "spiral", "spirit", "spit", "spite", "spittle",
        "splash", "splay", "spleen", "splendor", "splice", "splint", "splinter", "split", "splosh",
        "splurge", "splutter", "spoil", "spoke", "sponge", "sponsor", "spoof", "spook", "spool",
        "spoon", "spoor", "spore", "sport", "spot", "spout", "sprain", "sprat", "sprawl", "spray",
        "spread", "spree", "sprig", "sprinkle", "sprint", "sprite", "sprout", "spruce", "spry",
        "spud", "spume", "spur", "spurn", "spurt", "sputter", "spy", "squabble", "squad", "squall",
        "squander", "square", "squash", "squat", "squawk", "squeak", "squeal", "squeeze", "squelch",
        "squid", "squint", "squire", "squirm", "squirt", "stab", "stabilize", "stable", "stack",
        "staff", "stag", "stage", "stagger", "stagnate", "stain", "stair", "stake", "stale",
        "stalk", "stall", "stamp", "stance", "stanch", "standardize", "stank", "staple", "star",
        "starch", "stare", "stark", "start", "startle", "starve", "state", "station", "statue",
        "status", "stave", "stay", "stead", "steam", "steed", "steel", "steep", "steer", "stem",
        "stench", "step", "stereotype", "stew", "stiff", "stiffen", "stifle", "stigmatize", "still",
        "stilt", "stimulate", "sting", "stink", "stint", "stipulate", "stir", "stitch", "stock",
        "stoke", "stole", "stomach", "stomp", "stone", "stoop", "stop", "store", "storm", "story",
        "stow", "straddle", "strafe", "straggle", "straighten", "strain", "strand", "stray",
        "streak", "stream", "strengthen", "stress", "stretch", "strew", "strip", "stripe",
        "strive", "stroke", "stroll", "structure", "struggle", "strum", "strut", "stub", "stuck",
        "stud", "study", "stuff", "stumble", "stump", "stun", "stunt", "stupefy", "sturdy",
        "stutter", "style", "stymie", "suave", "sub", "subcontract", "subdivide", "subdue",
        "subject", "subjugate", "sublime", "submerge", "submit", "subordinate", "subscribe",
        "subside", "subsidize", "subsist", "substantiate", "substitute", "subtend", "subtitle",
        "subtract", "subvert", "succeed", "succor", "succumb", "suck", "suckle", "sue", "suffer",
        "suffice", "suffocate", "sugar", "suggest", "suit", "sulk", "sully", "sultan", "sultry",
        "sum", "summarize", "summer", "summit", "summon", "sun", "sunbathe", "sunder", "sunk",
        "sunny", "sunset", "super", "supercharge", "superimpose", "superintend", "supervise",
        "supine", "supper", "supplant", "supple", "supply", "support", "suppose", "suppress",
        "surcharge", "sure", "surf", "surface", "surge", "surmise", "surmount", "surpass",
        "surprise", "surrender", "surround", "survey", "survive", "suspect", "suspend", "suspire",
        "sustain", "suture", "swab", "swaddle", "swagger", "swallow", "swamp", "swan", "swap",
        "swarm", "swash", "swat", "swath", "swathe", "sway", "sweat", "sweep", "sweet", "sweeten",
        "swell", "swerve", "swift", "swig", "swill", "swindle", "swipe", "swirl", "switch",
        "swivel", "swizzle", "swoon", "swoop", "swoosh", "swop", "sword", "swore", "sworn",
        "swum", "swung", "syllabify", "symbolize", "sympathize", "symphonize", "symptom", "sync",
        "synchronize", "syndicate", "syringe", "systematize",
    ];
    for verb in verbs {
        add_base_verb(lexicon, verb);
    }
}

fn load_t_verbs(lexicon: &mut Lexicon) {
    let verbs = vec![
        "tab", "taboo", "tabulate", "tack", "tackle", "taco", "tag", "tail", "tailgate", "tailor",
        "taint", "tale", "talk", "tally", "tame", "tamp", "tamper", "tan", "tangle", "tank",
        "tap", "tape", "taper", "tar", "target", "tarnish", "tarpaulin", "tarry", "tart",
        "task", "tassel", "taste", "tat", "tattle", "tattoo", "taunt", "taut", "tauten", "tax",
        "taxi", "team", "tease", "tee", "teem", "teen", "teeter", "teethe", "telecast", "telecommand",
        "telecommute", "teleconference", "telegraph", "telephone", "teleport", "telescope",
        "televise", "temper", "tempest", "temple", "temporize", "tempt", "ten", "tend", "tender",
        "tenon", "tenor", "tension", "tent", "tenure", "terrace", "terrain", "terrify", "territory",
        "terrorize", "test", "testify", "testimonial", "tether", "text", "texture", "thank",
        "thaw", "theater", "theft", "theme", "then", "theorize", "therapy", "there", "thicken",
        "thieve", "thin", "thing", "thirst", "thong", "thorn", "thorough", "thou", "though",
        "thrash", "thread", "threaten", "thresh", "thrice", "thrift", "thrill", "throat", "throb",
        "throne", "throng", "throttle", "thrum", "thrust", "thud", "thug", "thumb", "thump",
        "thunder", "thwart", "tick", "ticket", "tickle", "tide", "tidily", "tidy", "tie", "tier",
        "tighten", "tile", "till", "tilt", "timber", "time", "tin", "ting", "tinge", "tinkle",
        "tinsel", "tint", "tip", "tipple", "tipsy", "tire", "tissue", "tit", "tithe", "title",
        "titter", "tittle", "toady", "toast", "toboggan", "today", "toe", "toil", "toilet",
        "token", "tolerate", "toll", "tom", "tomb", "tone", "tong", "tongue", "tonic", "tool",
        "toot", "tooth", "top", "torch", "tore", "torment", "torn", "torpedo", "torque", "torrent",
        "tort", "torture", "toss", "total", "tote", "totter", "touch", "tough", "toughen", "tour",
        "tournament", "tout", "tow", "towel", "tower", "town", "toxic", "toy", "trace", "track",
        "tract", "trade", "traffic", "tragic", "trail", "train", "traipse", "trait", "tram",
        "trammel", "tramp", "trample", "trance", "tranquil", "transact", "transcend", "transcribe",
        "transfer", "transfigure", "transform", "transfuse", "transgress", "transit", "translate",
        "transliterate", "transmigrate", "transmit", "transmute", "transpire", "transplant",
        "transport", "transpose", "trap", "trash", "travel", "traverse", "tread", "treasure",
        "treat", "treaty", "treble", "tree", "trek", "tremble", "tremor", "trench", "trend",
        "trepan", "trespass", "tress", "trial", "tribe", "tribulate", "tribute", "trice", "trick",
        "trickle", "trifle", "trig", "trigger", "trim", "trinity", "trinket", "trip", "triple",
        "triplet", "tripod", "trite", "triumph", "trivialize", "troll", "trolley", "trombone",
        "troop", "trot", "trouble", "trough", "trounce", "troupe", "trout", "trow", "truce",
        "truck", "trudge", "true", "trump", "trumpet", "truncate", "trunk", "truss", "trust",
        "truth", "try", "tub", "tube", "tuck", "tuft", "tug", "tuition", "tumble", "tumor",
        "tuna", "tune", "tunnel", "turban", "turbinate", "turbine", "turf", "turkey", "turmoil",
        "turnip", "turpentine", "turpitude", "turtle", "tusk", "tussle", "tutor", "tuxedo",
        "twang", "tweak", "tweed", "tweet", "tweeze", "twiddle", "twig", "twilight", "twin",
        "twine", "twinkle", "twirl", "twist", "twit", "twitch", "twitter", "two", "tying", "type",
        "typhoon", "typify", "tyrannize", "tyro",
    ];
    for verb in verbs {
        add_base_verb(lexicon, verb);
    }
}

fn load_u_verbs(lexicon: &mut Lexicon) {
    let verbs = vec![
        "ubiquitous", "udder", "ugly", "ulcer", "ululate", "umbilical", "umbrage", "umpire",
        "unabridge", "unaccept", "unaccount", "unaccuse", "unacquaint", "unadapt", "unadjust",
        "unadmire", "unadmit", "unadopt", "unadorn", "unadvance", "unadvise", "unaffect", "unafford",
        "unagree", "unalign", "unallow", "unally", "unalter", "unamaze", "unamount", "unanalyze",
        "unannounce", "unannoy", "unanswer", "unanticipate", "unapologize", "unappeal", "unappear",
        "unapply", "unappoint", "unappreciate", "unapproach", "unapprove", "unargue", "unarm",
        "unarrange", "unarray", "unarrest", "unarrive", "unask", "unassemble", "unassess", "unassign",
        "unassist", "unassume", "unassure", "unattach", "unattack", "unattempt", "unattend",
        "unattract", "unaudit", "unavail", "unavoid", "unaward", "unawake", "unbalance", "unban",
        "unbare", "unbase", "unbear", "unbeat", "unbecome", "unbefit", "unbeget", "unbegin",
        "unbehave", "unbelieve", "unbelong", "unbend", "unbenefit", "unbet", "unbid", "unbind",
        "unbite", "unblame", "unbleed", "unbless", "unblind", "unblink", "unblock", "unblow",
        "unblush", "unboard", "unboast", "unboil", "unbook", "unboost", "unborrow", "unbother",
        "unbox", "unbrake", "unbranch", "unbreathe", "unbribe", "unbring", "unbroadcast", "unbruise",
        "unbrush", "unbuckle", "unbudget", "unbuild", "unbump", "unbunch", "unburn", "unburst",
        "unbury", "unbus", "unbust", "unbuy", "unbuzz", "uncalculate", "uncall", "uncancel",
        "uncare", "uncarry", "uncatch", "uncelebrate", "unchange", "uncharge", "unchase", "unchat",
        "uncheck", "unchoose", "unclaim", "unclean", "unclear", "unclimb", "unclose", "uncollect",
        "uncome", "uncompare", "uncompete", "uncomplain", "uncomplete", "unconcentrate", "unconcern",
        "unconfirm", "unconnect", "unconsider", "unconsist", "uncontain", "uncontinue", "uncontrol",
        "unconvince", "uncook", "uncopy", "uncorrect", "uncost", "uncough", "uncount", "uncover",
        "uncrack", "uncrash", "uncrawl", "uncross", "uncry", "uncycle", "undress", "unearth", "unfold",
        "unfasten", "unfit", "unfold", "unfreeze", "unglue", "unhand", "unhinge", "unhook", "unite",
        "unlace", "unlatch", "unlearn", "unleash", "unlock", "unloosen", "unmake", "unman", "unmask",
        "unpack", "unpick", "unpin", "unplug", "unravel", "unroll", "unsaddle", "unscrew", "unseal",
        "unseat", "unsettle", "unshackle", "unshod", "unshoe", "unsnap", "unsnarl", "unstop",
        "unstrap", "unstuck", "unsubscribe", "untangle", "unthank", "untie", "untighten", "untouch",
        "untrained", "untuck", "untune", "untwist", "unuse", "unveil", "unwind", "unwrap", "unyoke",
        "up", "upbraid", "update", "upend", "upgrade", "upheave", "uphold", "uplift", "upload",
        "upraise", "uproot", "upscale", "upset", "upshift", "upskill", "upstage", "upstart",
        "upstream", "upsurge", "upswing", "uptake", "uptick", "upturn", "upward", "urbanize",
        "urge", "urinate", "us", "use", "usher", "usurp", "utilize", "utter",
    ];
    for verb in verbs {
        add_base_verb(lexicon, verb);
    }
}

fn load_v_verbs(lexicon: &mut Lexicon) {
    let verbs = vec![
        "vacate", "vaccinate", "vacillate", "vacuum", "vagabond", "vagrant", "vague", "vail",
        "vain", "vainglorious", "valentine", "valet", "validate", "value", "valve", "vamoose",
        "vamp", "van", "vandalize", "vane", "vanish", "vanquish", "vantage", "vapid", "vaporize",
        "vary", "vase", "vast", "vat", "vault", "vaunt", "veer", "vegetate", "vehemence", "vehicle",
        "veil", "vein", "veldt", "vellum", "velocity", "velvet", "vend", "venerate", "venom",
        "vent", "ventilate", "venture", "venue", "verb", "verbalize", "verdict", "verdure", "verge",
        "verify", "verily", "vermin", "vernacular", "versify", "version", "vert", "vertical",
        "vertigo", "verve", "very", "vessel", "vest", "vestige", "vetch", "veteran", "veto",
        "vex", "vibrate", "vice", "victim", "victimize", "victual", "video", "vie", "view",
        "vilify", "village", "villain", "vindicate", "vine", "violate", "violin", "virtualize",
        "virtue", "virus", "visa", "visage", "viscount", "vise", "visibility", "visit", "visor",
        "vista", "visualize", "vitalize", "vitiate", "vitrify", "vitriol", "vituperate", "viva",
        "vivify", "vocalize", "voice", "void", "volatile", "volcano", "volley", "volunteer",
        "vomit", "vote", "vouch", "vouchsafe", "vow", "vowel", "voyage", "vulcanize", "vulgarize",
        "vulnerate", "vulture",
    ];
    for verb in verbs {
        add_base_verb(lexicon, verb);
    }
}

fn load_w_verbs(lexicon: &mut Lexicon) {
    let verbs = vec![
        "wabble", "wack", "wad", "waddle", "wade", "wafer", "waft", "wag", "wage", "wager",
        "wagon", "waif", "wail", "wait", "waive", "wake", "waken", "walk", "wall", "wallop",
        "wallow", "waltz", "wand", "wander", "wane", "wangle", "want", "war", "ward", "ware",
        "warm", "warn", "warp", "warrant", "warren", "warrior", "wary", "wash", "wasp", "waste",
        "watch", "water", "waterproof", "watershed", "watermark", "waver", "wax", "way", "waylay",
        "weaken", "weal", "wealth", "wean", "weapon", "weary", "weasel", "weather", "weave",
        "web", "wed", "wedge", "wee", "weed", "week", "weep", "weigh", "weight", "weird", "welcome",
        "weld", "welfare", "well", "wellness", "welt", "wen", "wend", "were", "west", "wet",
        "whack", "whale", "wham", "whap", "wharf", "what", "wheat", "wheedle", "wheel", "wheeze",
        "whelp", "whet", "whey", "which", "whiff", "while", "whimper", "whine", "whinny", "whip",
        "whippet", "whirl", "whisk", "whisper", "whistle", "white", "whiten", "whittle", "whiz",
        "whodunit", "whole", "whomp", "whoop", "whop", "whore", "whorl", "wick", "widen", "widow",
        "width", "wield", "wife", "wig", "wiggle", "wild", "wildcat", "wildfire", "wile", "will",
        "willing", "wilt", "wimple", "win", "wince", "winch", "wind", "window", "wine", "wing",
        "wink", "winnow", "winter", "wipe", "wire", "wise", "wish", "wisp", "wist", "wit", "witch",
        "withdraw", "wither", "withhold", "withstand", "witness", "wive", "wizard", "wobble", "woe",
        "wolf", "wonder", "woo", "wood", "woof", "wool", "word", "work", "world", "worm", "worry",
        "worse", "worsen", "worship", "worst", "worth", "wound", "wrangle", "wrap", "wrath", "wreak",
        "wreathe", "wreck", "wrench", "wrest", "wrestle", "wretch", "wriggle", "wring", "wrinkle",
        "wrist", "writhe", "wrong", "wrought", "wry",
    ];
    for verb in verbs {
        add_base_verb(lexicon, verb);
    }
}

fn load_x_verbs(lexicon: &mut Lexicon) {
    let verbs = vec![
        "xenograft", "xeriscape", "xerocopy", "xerograph", "xerox", "xiphoid", "xray", "xylograph",
        "xylophone",
    ];
    for verb in verbs {
        add_base_verb(lexicon, verb);
    }
}

fn load_y_verbs(lexicon: &mut Lexicon) {
    let verbs = vec![
        "yack", "yaff", "yage", "yah", "yak", "yam", "yank", "yap", "yard", "yarn", "yaw", "yawn",
        "yawp", "yclept", "yeah", "yearn", "yell", "yellow", "yelp", "yen", "yep", "yes", "yest",
        "yield", "yip", "yodel", "yoga", "yogurt", "yoke", "yokel", "yolk", "yonder", "young",
        "yowl", "yuck", "yuk", "yule",
    ];
    for verb in verbs {
        add_base_verb(lexicon, verb);
    }
}

fn load_z_verbs(lexicon: &mut Lexicon) {
    let verbs = vec![
        "zap", "zeal", "zealot", "zebra", "zeitgeist", "zero", "zest", "zigzag", "zing", "zip",
        "zipper", "zither", "zombify", "zone", "zoo", "zoom", "zucchini", "zygote",
    ];
    for verb in verbs {
        add_base_verb(lexicon, verb);
    }
}