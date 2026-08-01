// src/lexicon/semantics/semantic_fields.rs - Semantic field classification

use std::collections::HashMap;
use once_cell::sync::Lazy;

use crate::lexicon::thesaurus::{categorized_nouns, NounCategory};

/// Translate a thesaurus taxonomy category into a semantic field.
fn category_field(c: NounCategory) -> SemanticField {
    match c {
        NounCategory::Animal => SemanticField::Animal,
        NounCategory::Plant => SemanticField::Plant,
        NounCategory::Human => SemanticField::Human,
        NounCategory::Tool => SemanticField::Tool,
        NounCategory::Building => SemanticField::Building,
        NounCategory::Artifact => SemanticField::Artifact,
        NounCategory::Clothing => SemanticField::Clothing,
        NounCategory::Body => SemanticField::Body,
        NounCategory::Food => SemanticField::Food,
    }
}

/// Words that live in a single-category thesaurus module but whose dominant
/// real-world sense is animate, abstract, or a verb — so the derived field would
/// be wrong often enough to cause a false sense-check verdict. They are forced
/// back to `Unknown` ("no opinion"). Small and stable by design.
const FIELD_EXCLUDE: &[&str] = &[
    "rocker",     // a person (musician), not just a chair
    "vanity",     // the vice far more often than the dressing table
    "stand",      // overwhelmingly a verb / abstract ("a stand against")
    "level",      // tool sense is rare next to the adjective/abstract senses
    "foundation", // an organization or basis, not only a building's footing
    "column",     // a body of troops or a newspaper column, not only a pillar
    "vault",      // a verb (and the gymnastic move) as often as the room
];

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum SemanticField {
    // Living things
    Animal,
    Human,
    Plant,
    
    // Objects
    Artifact,
    Vehicle,
    Building,
    Food,
    Liquid,
    Clothing,
    Tool,
    Text,
    
    // Abstract
    Emotion,
    Thought,
    Time,
    Space,
    Quantity,
    Quality,
    
    // Actions
    Movement,
    Communication,
    Creation,
    Destruction,
    
    // Natural
    Weather,
    Nature,
    Body,
    
    // Social
    Family,
    Work,
    Education,
    Law,
    Medicine,
    Business,
    Politics,
    Religion,
    
    // Other
    Color,
    Shape,
    Sound,
    
    Unknown,
}

static SEMANTIC_MAP: Lazy<HashMap<&'static str, SemanticField>> = Lazy::new(|| {
    let mut m = HashMap::new();

    // ── Derived from the thesaurus taxonomy ──────────────────────────────────
    // Single-category domain modules (occupations, tools, buildings, household,
    // furniture, clothing, body, animals, plants) classify themselves here, so a
    // noun added to any of them is covered automatically. Hand-curated entries
    // below run afterwards and override these where a word needs a finer field;
    // FIELD_EXCLUDE (applied last) forces troublesome homographs back to Unknown.
    for (word, cat) in categorized_nouns() {
        m.insert(word, category_field(cat));
    }

    // Animals
    for animal in ["dog", "cat", "bird", "fish", "horse", "cow", "pig", "sheep", "lion", "tiger", "elephant", "mouse", "rat", "rabbit", "fox", "wolf", "bear", "deer", "whale", "dolphin", "shark", "snake", "frog"] {
        m.insert(animal, SemanticField::Animal);
    }
    
    // Humans/People
    for human in ["person", "man", "woman", "child", "baby", "adult", "parent", "mother", "father", "son", "daughter", "brother", "sister", "friend", "teacher", "student", "doctor", "nurse", "lawyer", "police", "soldier"] {
        m.insert(human, SemanticField::Human);
    }
    
    // Emotions
    for emotion in ["happy", "sad", "angry", "afraid", "scared", "anxious", "nervous", "worried", "excited", "joyful", "content", "calm", "relaxed", "tired", "bored", "frustrated", "proud", "confident", "lonely", "loved"] {
        m.insert(emotion, SemanticField::Emotion);
    }
    
    // Movement verbs
    for movement in ["run", "walk", "jump", "skip", "crawl", "climb", "swim", "fly", "drive", "ride", "sail", "travel", "move", "go", "come", "arrive", "leave", "follow", "chase", "flee"] {
        m.insert(movement, SemanticField::Movement);
    }
    
    // Communication verbs
    for comm in ["speak", "talk", "say", "tell", "ask", "answer", "reply", "shout", "yell", "whisper", "sing", "read", "write", "type", "call", "discuss", "argue", "agree", "disagree"] {
        m.insert(comm, SemanticField::Communication);
    }
    
    // Food
    for food in ["apple", "banana", "orange", "grape", "fruit", "vegetable", "meat", "fish", "bread", "rice", "pasta", "soup", "salad", "pizza", "cake", "water", "milk", "juice", "coffee", "tea"] {
        m.insert(food, SemanticField::Food);
    }
    
    // Vehicles
    for vehicle in ["car", "truck", "bus", "train", "plane", "boat", "ship", "bicycle", "motorcycle"] {
        m.insert(vehicle, SemanticField::Vehicle);
    }
    
    // Buildings/Places
    for building in ["house", "home", "building", "office", "school", "hospital", "store", "shop", "restaurant", "hotel", "church", "library", "museum", "park", "farm"] {
        m.insert(building, SemanticField::Building);
    }
    
    // Work
    for work in ["work", "job", "career", "business", "company", "office", "meeting", "project", "task", "client", "boss", "manager", "employee"] {
        m.insert(work, SemanticField::Work);
    }

    // Plants
    for plant in ["tree", "flower", "grass", "bush", "shrub", "vine", "weed", "fern", "moss", "rose", "tulip", "daisy", "oak", "pine", "maple", "leaf", "root", "branch", "seed", "stem"] {
        m.insert(plant, SemanticField::Plant);
    }

    // Clothing
    for clothing in ["shirt", "pants", "trousers", "dress", "skirt", "coat", "jacket", "sweater", "hat", "cap", "shoe", "boot", "sock", "glove", "scarf", "tie", "belt", "suit", "uniform", "jeans"] {
        m.insert(clothing, SemanticField::Clothing);
    }

    // Tools
    for tool in ["hammer", "screwdriver", "wrench", "saw", "drill", "knife", "axe", "shovel", "rake", "pliers", "chisel", "ladder", "needle", "scissors", "brush", "spanner"] {
        m.insert(tool, SemanticField::Tool);
    }

    // Body parts
    for body in ["head", "face", "eye", "ear", "nose", "mouth", "hand", "arm", "leg", "foot", "finger", "toe", "shoulder", "knee", "elbow", "chest", "back", "neck", "hair", "skin", "heart", "brain", "bone", "muscle", "tooth"] {
        m.insert(body, SemanticField::Body);
    }

    // Family
    for family in ["family", "mother", "father", "parent", "son", "daughter", "brother", "sister", "grandmother", "grandfather", "aunt", "uncle", "cousin", "nephew", "niece", "husband", "wife", "spouse", "sibling", "relative"] {
        m.insert(family, SemanticField::Family);
    }

    // Weather
    for weather in ["rain", "snow", "wind", "storm", "thunder", "lightning", "cloud", "sunshine", "fog", "frost", "hail", "drizzle", "breeze", "hurricane", "tornado", "blizzard"] {
        m.insert(weather, SemanticField::Weather);
    }

    // Nature
    for nature in ["mountain", "river", "lake", "ocean", "sea", "forest", "desert", "valley", "hill", "beach", "island", "cave", "cliff", "field", "meadow", "stream", "waterfall", "canyon", "rock", "stone"] {
        m.insert(nature, SemanticField::Nature);
    }

    // Time
    for time in ["day", "night", "morning", "afternoon", "evening", "hour", "minute", "second", "week", "month", "year", "decade", "century", "moment", "season", "spring", "summer", "autumn", "winter", "today", "tomorrow", "yesterday"] {
        m.insert(time, SemanticField::Time);
    }

    // Color
    for color in ["red", "orange", "yellow", "green", "blue", "purple", "pink", "brown", "black", "white", "gray", "grey", "violet", "indigo", "crimson", "scarlet", "turquoise", "magenta", "beige", "maroon"] {
        m.insert(color, SemanticField::Color);
    }

    // Shape
    for shape in ["circle", "square", "triangle", "rectangle", "oval", "sphere", "cube", "cylinder", "cone", "pyramid", "diamond", "hexagon", "octagon", "ellipse", "arc", "curve"] {
        m.insert(shape, SemanticField::Shape);
    }

    // Sound
    for sound in ["noise", "music", "melody", "rhythm", "tune", "beat", "echo", "whisper", "shout", "scream", "bang", "crash", "hum", "buzz", "ring", "chime", "roar", "rumble"] {
        m.insert(sound, SemanticField::Sound);
    }

    // Thought / mental
    // Objects of thought. The graded sense note keys on POSITIVE abstractness
    // (see coherence::is_abstract), so a missing entry here does not read as
    // "concrete" — it reads as "no opinion", which is why "the dog ate the
    // theorem" drew no misgiving until `theorem` was listed.
    for thought in ["idea", "thought", "concept", "notion", "belief", "opinion", "memory", "dream", "plan", "theory", "knowledge", "wisdom", "reason", "logic", "imagination", "doubt", "guess", "decision",
                    "theorem", "axiom", "hypothesis", "premise", "argument", "proof", "principle", "doctrine", "assumption", "conclusion", "inference", "insight", "intuition", "rationale"] {
        m.insert(thought, SemanticField::Thought);
    }

    // Education
    for education in ["school", "college", "university", "class", "lesson", "course", "exam", "test", "homework", "lecture", "study", "degree", "diploma", "textbook", "grade", "semester"] {
        m.insert(education, SemanticField::Education);
    }

    // Medicine
    for medicine in ["medicine", "doctor", "nurse", "hospital", "patient", "disease", "illness", "symptom", "treatment", "surgery", "drug", "pill", "vaccine", "clinic", "diagnosis", "therapy", "wound", "fever"] {
        m.insert(medicine, SemanticField::Medicine);
    }

    // Law
    for law in ["law", "court", "judge", "jury", "lawyer", "trial", "crime", "justice", "verdict", "evidence", "witness", "contract", "rights", "sentence", "appeal", "statute"] {
        m.insert(law, SemanticField::Law);
    }

    // Creation verbs
    for creation in ["make", "create", "build", "construct", "produce", "form", "design", "invent", "develop", "assemble", "generate", "compose", "craft", "manufacture"] {
        m.insert(creation, SemanticField::Creation);
    }

    // Destruction verbs
    for destruction in ["destroy", "break", "smash", "crush", "demolish", "wreck", "ruin", "shatter", "burn", "tear", "damage", "ransack", "obliterate", "raze"] {
        m.insert(destruction, SemanticField::Destruction);
    }

    // Artifacts / human-made objects (previously empty — these are the bulk of
    // inanimate everyday nouns the coherence checker reasons about).
    for artifact in ["table", "chair", "desk", "bed", "sofa", "couch", "bench",
        "shelf", "cabinet", "drawer", "lamp", "clock", "mirror", "bottle", "cup",
        "mug", "glass", "plate", "bowl", "spoon", "fork", "pot", "pan", "kettle",
        "box", "bag", "basket", "bucket", "jar", "can", "key", "lock", "pen",
        "pencil", "paper", "notebook", "book", "page", "map", "computer",
        "laptop", "keyboard", "screen", "monitor", "phone", "camera", "radio",
        "television", "machine", "engine", "motor", "wheel", "gear", "button",
        "switch", "wire", "cable", "battery", "brick", "rope", "chain", "nail",
        "candle", "lantern", "torch", "picture", "painting", "vase", "blanket",
        "pillow", "cushion", "carpet", "curtain", "towel", "soap", "comb",
        "broom", "mop", "toy", "ball", "doll", "kite", "drum", "flag", "coin",
        "card", "ticket", "stamp", "ring", "necklace", "bracelet", "umbrella",
        "wallet", "purse", "spectacles"] {
        m.insert(artifact, SemanticField::Artifact);
    }

    // More animals.
    for animal in ["duck", "goose", "hen", "rooster", "chick", "owl", "eagle",
        "hawk", "sparrow", "robin", "parrot", "penguin", "swan", "bee", "ant",
        "spider", "moth", "butterfly", "beetle", "worm", "snail", "crab",
        "lobster", "octopus", "monkey", "gorilla", "ape", "kangaroo", "koala",
        "camel", "donkey", "goat", "squirrel", "hedgehog", "otter", "seal",
        "turtle", "lizard", "crocodile", "alligator", "leopard", "cheetah",
        "panda", "zebra", "giraffe", "hippo", "rhino"] {
        m.insert(animal, SemanticField::Animal);
    }

    // More people / roles.
    for human in ["boy", "girl", "king", "queen", "prince", "princess",
        "farmer", "worker", "artist", "writer", "author", "painter", "singer",
        "dancer", "actor", "actress", "driver", "pilot", "sailor", "captain",
        "chef", "cook", "baker", "builder", "scientist", "engineer", "hunter",
        "guard", "priest", "neighbor", "stranger", "guest", "hero",
        "leader", "boss", "citizen", "passenger", "customer"] {
        m.insert(human, SemanticField::Human);
    }

    // More food.
    for food in ["egg", "cheese", "butter", "sugar", "salt", "pepper", "honey",
        "jam", "chocolate", "candy", "cookie", "biscuit", "sandwich", "burger",
        "steak", "bacon", "sausage", "potato", "tomato", "carrot", "onion",
        "bean", "pea", "corn", "lettuce", "cabbage", "mushroom", "lemon",
        "cherry", "peach", "pear", "plum", "melon", "berry", "nut", "noodle",
        "cereal", "porridge", "stew", "pie", "wine", "beer"] {
        m.insert(food, SemanticField::Food);
    }

    // More vehicles.
    for vehicle in ["van", "jeep", "taxi", "tractor", "helicopter", "jet",
        "rocket", "submarine", "canoe", "kayak", "scooter", "wagon", "sled",
        "carriage", "ferry", "yacht", "ambulance"] {
        m.insert(vehicle, SemanticField::Vehicle);
    }

    // Quantity (previously empty).
    for quantity in ["amount", "number", "total", "sum", "quantity", "dozen",
        "pair", "half", "quarter", "majority", "minority", "bunch", "pile",
        "heap", "stack", "portion", "fraction", "average", "count"] {
        m.insert(quantity, SemanticField::Quantity);
    }

    // Quality / abstract property (previously empty).
    for quality in ["beauty", "strength", "weakness", "speed", "honesty",
        "courage", "kindness", "patience", "wisdom", "talent", "skill",
        "ability", "quality", "value", "worth", "importance", "danger",
        "safety", "comfort", "freedom", "truth", "justice", "peace"] {
        m.insert(quality, SemanticField::Quality);
    }

    // Space / place (previously empty).
    for space in ["space", "area", "region", "zone", "spot", "location",
        "distance", "gap", "edge", "corner", "center", "middle", "surface",
        "boundary", "border", "direction", "position", "height", "width",
        "depth", "length"] {
        m.insert(space, SemanticField::Space);
    }

    // Business (previously empty).
    for business in ["company", "market", "profit", "loss", "trade", "deal",
        "sale", "product", "price", "cost", "brand", "industry", "economy",
        "finance", "investment", "budget", "debt", "income", "revenue", "bank",
        "wage", "salary", "fee", "tax", "stock", "shop"] {
        m.insert(business, SemanticField::Business);
    }

    // Politics (previously empty).
    for politics in ["government", "election", "vote", "party", "policy",
        "president", "senator", "congress", "democracy", "republic",
        "parliament", "minister", "campaign", "treaty", "diplomacy", "nation",
        "state", "council", "mayor", "governor"] {
        m.insert(politics, SemanticField::Politics);
    }

    // Religion (previously empty).
    for religion in ["god", "faith", "prayer", "soul", "spirit", "heaven",
        "hell", "temple", "mosque", "bible", "sin", "worship", "ritual",
        "angel", "saint", "miracle", "blessing", "gospel", "shrine"] {
        m.insert(religion, SemanticField::Religion);
    }

    // ── Vocabulary top-up ────────────────────────────────────────────────────

    // More emotions (adjectives the sentiment/coherence layers reason about).
    for emotion in ["furious", "irritated", "delighted", "miserable", "cheerful",
        "gloomy", "hopeful", "hopeless", "jealous", "envious", "grateful",
        "ashamed", "guilty", "embarrassed", "surprised", "shocked", "amazed",
        "curious", "eager", "reluctant", "depressed", "ecstatic", "terrified",
        "annoyed", "pleased", "disappointed", "satisfied"] {
        m.insert(emotion, SemanticField::Emotion);
    }

    // More movement verbs.
    for movement in ["dash", "sprint", "jog", "stroll", "march", "race", "rush",
        "wander", "roam", "dart", "glide", "slide", "stagger", "limp", "hop",
        "leap", "bounce", "tiptoe", "trudge", "scramble", "soar", "dive",
        "plunge", "descend", "ascend", "approach", "retreat", "depart"] {
        m.insert(movement, SemanticField::Movement);
    }

    // More communication verbs.
    for comm in ["announce", "declare", "mention", "explain", "describe",
        "report", "state", "claim", "insist", "suggest", "propose", "remind",
        "warn", "promise", "threaten", "complain", "apologize", "greet",
        "mutter", "murmur", "exclaim", "narrate", "recite", "lecture", "preach",
        "gossip", "chat", "converse"] {
        m.insert(comm, SemanticField::Communication);
    }

    // More thought / cognition.
    for thought in ["understanding", "insight", "intuition", "judgment",
        "assumption", "conclusion", "hypothesis", "perception", "awareness",
        "consciousness", "intent", "purpose", "motive", "principle", "concept"] {
        m.insert(thought, SemanticField::Thought);
    }

    // Sports & games (folded into Work/leisure adjacency via Artifact/Quality is
    // wrong; give them their own pragmatic home under Movement-adjacent Sound? No
    // — keep them as Artifact-free Quality-neutral nouns under Education-adjacent
    // Unknown is unhelpful). Treat well-known equipment as Artifact.
    for equipment in ["bat", "racket", "racquet", "club", "puck", "net",
        "goal", "helmet", "glove", "skate", "ski", "paddle", "dumbbell"] {
        m.insert(equipment, SemanticField::Artifact);
    }

    // Materials / substances (concrete, inanimate).
    for material in ["wood", "metal", "iron", "steel", "gold", "silver",
        "copper", "bronze", "plastic", "rubber", "glass", "stone", "clay",
        "concrete", "cement", "leather", "cotton", "wool", "silk", "paper",
        "cardboard", "sand", "mud", "dust", "ash", "coal", "oil", "fuel"] {
        m.insert(material, SemanticField::Artifact);
    }

    // More body parts.
    for body in ["throat", "chin", "cheek", "forehead", "jaw", "lip", "tongue",
        "thumb", "wrist", "ankle", "hip", "thigh", "calf", "spine", "rib",
        "lung", "liver", "kidney", "stomach", "nerve", "vein", "nail"] {
        m.insert(body, SemanticField::Body);
    }

    // More tools.
    for tool in ["spade", "trowel", "wheelbarrow", "clamp", "vice", "file",
        "mallet", "crowbar", "tongs", "tweezers", "stapler", "scalpel",
        "pickaxe", "sickle", "scythe"] {
        m.insert(tool, SemanticField::Tool);
    }

    // Liquids / drinkable substances. Split out of Food (last-insert-wins) so the
    // sense checker can require a *drinkable* object for "drink" while still
    // treating these as ingestible by "eat". Soup/stew stay in Food (eaten).
    for liquid in ["water", "milk", "juice", "coffee", "tea", "wine", "beer",
        "lemonade", "soda", "cola", "cider", "whiskey", "vodka", "rum", "brandy",
        "cocktail", "broth", "syrup", "nectar", "cream", "champagne",
        "ale", "liquor", "punch", "smoothie",
        // Beverages from the derived food.rs domain: reclassified Food → Liquid
        // so "drink" accepts them and "eat" still does (Liquid is edible too).
        // Soups (bisque, chowder) and sauces (gravy) stay Food — they are eaten.
        "americano", "cappuccino", "latte", "espresso", "mocha", "lager",
        "stout", "pilsner", "chai", "oolong", "frappe", "milkshake", "shake",
        "slushie", "seltzer", "tonic", "mocktail", "pop"] {
        m.insert(liquid, SemanticField::Liquid);
    }

    // Text / readable things. Split out of Artifact (last-insert-wins) so the
    // sense checker can require a *readable* object for "read"/"write".
    // "paper" is intentionally left as a material (Artifact) — it is ambiguous.
    for text in ["book", "page", "map", "notebook", "letter", "novel", "poem",
        "article", "report", "manual", "dictionary", "magazine", "newspaper",
        "journal", "diary", "essay", "story", "message", "note", "sign", "label",
        "document", "recipe", "menu", "script", "leaflet", "pamphlet",
        "brochure", "memo", "headline", "paragraph", "chapter", "verse"] {
        m.insert(text, SemanticField::Text);
    }

    // ── Vocabulary-expansion mirror ──────────────────────────────────────────
    // The fields below mirror the ~330 nouns/adjectives added to the POS
    // lexicon so the sense checker (animacy + object selection) and the
    // thesaurus's related-words can reason about them. Ambiguous homographs that
    // would risk a false animacy flag (calf, swallow, coral, noble, ...) are
    // deliberately omitted — they stay Unknown ("no opinion").

    // More animals (birds, sea life, mammals).
    for animal in ["pelican", "ostrich", "emu", "toucan", "puffin", "albatross",
        "wren", "finch", "starling", "nightingale", "seahorse", "stingray",
        "barnacle", "krill", "armadillo", "platypus", "anteater", "sloth",
        "lemur", "aardvark", "weasel", "stoat", "ferret", "wolverine",
        "pangolin", "tapir"] {
        m.insert(animal, SemanticField::Animal);
    }

    // More food (fish, baked goods, dishes, condiments, grains).
    for food in ["haddock", "mackerel", "herring", "pollock", "tilapia",
        "catfish", "beetroot", "pretzel", "flatbread", "cornbread", "focaccia",
        "ciabatta", "baguette", "custard", "pudding", "trifle", "parfait",
        "mousse", "sherbet", "marinade", "salsa", "pesto", "guacamole",
        "horseradish", "wasabi", "yeast", "bran", "semolina", "couscous",
        "quinoa", "millet"] {
        m.insert(food, SemanticField::Food);
    }

    // More body parts / landmarks.
    for body in ["eyelash", "earlobe", "kneecap", "forearm", "navel", "torso",
        "knuckle", "thigh", "shin", "scalp", "artery", "tendon", "ligament",
        "tonsil"] {
        m.insert(body, SemanticField::Body);
    }

    // More people (medical specialists, performers, trades, roles).
    for human in ["psychiatrist", "psychologist", "pediatrician", "dermatologist",
        "cardiologist", "neurologist", "radiologist", "optometrist", "physician",
        "paramedic", "midwife", "violinist", "pianist", "guitarist", "drummer",
        "cellist", "flutist", "composer", "conductor", "vocalist", "soloist",
        "performer", "comedian", "sculptor", "novelist", "playwright",
        "illustrator", "animator", "curator", "welder", "mason", "roofer",
        "locksmith", "machinist", "blacksmith", "surveyor", "contractor",
        "landscaper", "widow", "widower", "orphan", "knight", "squire",
        "peasant", "monk", "nun", "warrior"] {
        m.insert(human, SemanticField::Human);
    }

    // More artifacts (kitchen utensils, accessories, digital, instruments).
    for artifact in ["fridge", "colander", "strainer", "grater", "peeler",
        "whisk", "ladle", "spatula", "corkscrew", "sunglasses", "earring",
        "handbag", "briefcase", "keychain", "lanyard", "cufflink", "brooch",
        "anklet", "headband", "software", "hardware", "browser", "database",
        "spreadsheet", "firewall", "microscope", "telescope", "binoculars",
        "barometer", "compass", "thermometer", "satellite", "magnifier",
        "periscope"] {
        m.insert(artifact, SemanticField::Artifact);
    }

    // More buildings / shops.
    for building in ["bakery", "grocery", "pharmacy", "deli", "kiosk",
        "newsstand", "bookstore", "warehouse"] {
        m.insert(building, SemanticField::Building);
    }

    // More weather events.
    for weather in ["hailstorm", "thunderstorm", "rainstorm", "snowstorm",
        "windstorm", "sandstorm", "heatwave"] {
        m.insert(weather, SemanticField::Weather);
    }

    // More natural events / features.
    for nature in ["landslide", "mudslide", "sinkhole"] {
        m.insert(nature, SemanticField::Nature);
    }

    // More ailments.
    for medicine in ["asthma", "arthritis", "flu", "pneumonia", "sprain",
        "concussion", "tumor", "migraine", "cramp"] {
        m.insert(medicine, SemanticField::Medicine);
    }

    // More political systems / events.
    for politics in ["monarchy", "dictatorship", "oligarchy", "anarchy",
        "capitalism", "socialism", "communism", "fascism", "federalism",
        "populism", "campaign", "referendum"] {
        m.insert(politics, SemanticField::Politics);
    }

    // More economic / business terms.
    for business in ["inflation", "deflation", "recession", "surplus", "deficit",
        "taxation", "unemployment", "globalization"] {
        m.insert(business, SemanticField::Business);
    }

    // Character virtues & vices (abstract qualities).
    for quality in ["honesty", "loyalty", "generosity", "humility", "kindness",
        "compassion", "integrity", "diligence", "modesty", "sincerity",
        "arrogance", "jealousy", "envy", "greed", "vanity", "cowardice",
        "cruelty", "laziness", "stubbornness", "selfishness", "deceit"] {
        m.insert(quality, SemanticField::Quality);
    }

    // Academic disciplines.
    for education in ["economics", "linguistics", "anthropology", "archaeology",
        "botany", "zoology", "ecology", "genetics", "neuroscience", "meteorology",
        "algebra", "geometry", "calculus", "trigonometry", "arithmetic",
        "statistics"] {
        m.insert(education, SemanticField::Education);
    }

    // More emotion adjectives.
    for emotion in ["astonished", "puzzled", "bewildered", "baffled",
        "perplexed", "dismayed", "thrilled", "elated", "overjoyed", "petrified",
        "distraught", "flustered"] {
        m.insert(emotion, SemanticField::Emotion);
    }

    // ── Hand-curated fields for heterogeneous thesaurus modules ──────────────
    // Occupations, tools, buildings, household, furniture, clothing, body, and
    // the animal/plant trees are now *derived* from the thesaurus taxonomy at
    // the top of this map, so they are no longer listed by hand. What remains
    // below are the modules whose entries mix fields (music, technology, sports,
    // commerce, law, politics, education) — those still need explicit fields.

    // Artifacts from mixed modules — instruments, devices, sports gear.
    for artifact in [
        // musical instruments (music module also holds Sound terms)
        "accordion", "banjo", "bagpipes", "cello", "clarinet", "cymbal",
        "flute", "guitar", "harmonica", "harp", "oboe", "piano", "saxophone",
        "tambourine", "trombone", "trumpet", "tuba", "ukulele", "viola",
        "violin", "xylophone",
        // technology / devices (technology module also holds abstract terms)
        "antenna", "circuit", "cursor", "disk", "gadget", "microchip", "modem",
        "printer", "processor", "robot", "router", "transistor", "firmware",
        "internet",
        // sports equipment (sports module also holds activities and people)
        "javelin", "hurdle", "treadmill", "trophy",
    ] {
        m.insert(artifact, SemanticField::Artifact);
    }

    // Musical terms → Sound.
    for sound in ["anthem", "ballad", "chord", "chorus", "harmony", "hymn",
        "lullaby", "octave", "symphony", "tempo"] {
        m.insert(sound, SemanticField::Sound);
    }

    // A computing concept → Thought; a website is readable → Text.
    m.insert("algorithm", SemanticField::Thought);
    m.insert("website", SemanticField::Text);
    m.insert("byte", SemanticField::Quantity);

    // More commerce / finance terms → Business.
    for business in ["capital", "cash", "currency", "dividend", "interest",
        "loan", "mortgage", "savings", "wealth", "bargain", "commerce",
        "commodity", "discount", "enterprise", "export", "import", "invoice",
        "merchandise", "receipt", "refund", "retail", "transaction", "warranty",
        "wholesale", "fortune", "supply"] {
        m.insert(business, SemanticField::Business);
    }

    // More law terms → Law.
    for law in ["alibi", "bail", "defendant", "felony", "lawsuit", "offense",
        "penalty", "plaintiff", "testimony", "warrant"] {
        m.insert(law, SemanticField::Law);
    }

    // More government / politics terms → Politics.
    for politics in ["ballot", "constitution", "empire", "policy", "regime",
        "senate"] {
        m.insert(politics, SemanticField::Politics);
    }

    // More education terms → Education.
    for education in ["alphabet", "assignment", "curriculum", "scholarship",
        "seminar", "syllabus", "tuition"] {
        m.insert(education, SemanticField::Education);
    }

    // Force homograph exclusions back to "no opinion". Applied last so it wins
    // over both the derived and the hand-curated layers.
    for w in FIELD_EXCLUDE {
        m.remove(w);
    }

    m
});

pub fn get_semantic_field(word: &str) -> SemanticField {
    let lower = word.to_lowercase();
    SEMANTIC_MAP.get(lower.as_str()).cloned().unwrap_or(SemanticField::Unknown)
}

/// Other words sharing this word's semantic field (e.g. for "dog": other
/// animals). Returns an empty list for words with no known field. Used by the
/// thesaurus to surface loosely-related words.
pub fn related_words(word: &str) -> Vec<String> {
    let field = get_semantic_field(word);
    if field == SemanticField::Unknown {
        return Vec::new();
    }
    let lower = word.to_lowercase();
    let mut related: Vec<String> = SEMANTIC_MAP
        .iter()
        .filter(|(w, f)| **f == field && **w != lower.as_str())
        .map(|(w, _)| w.to_string())
        .collect();
    related.sort();
    related
}

pub fn are_compatible(field1: &SemanticField, field2: &SemanticField) -> bool {
    use SemanticField::*;

    // Unknown carries no information, so never call a pairing incompatible on its
    // account — treat it as compatible with anything.
    if matches!(field1, Unknown) || matches!(field2, Unknown) {
        return true;
    }

    // Order-independent: normalise to a canonical pair before matching.
    let pair = (field1.clone(), field2.clone());
    let symmetric = |a: &SemanticField, b: &SemanticField| {
        (pair.0 == *a && pair.1 == *b) || (pair.0 == *b && pair.1 == *a)
    };

    // Agents (animate / self-propelled) paired with the actions they can perform.
    let agent_action =
        symmetric(&Animal, &Movement)
        || symmetric(&Human, &Movement)
        || symmetric(&Human, &Communication)
        || symmetric(&Human, &Creation)
        || symmetric(&Human, &Destruction)
        || symmetric(&Animal, &Communication) // animals vocalise
        || symmetric(&Vehicle, &Movement);

    // Emotions/thoughts are properties of sentient beings.
    let mental =
        symmetric(&Human, &Emotion)
        || symmetric(&Human, &Thought)
        || symmetric(&Animal, &Emotion);

    // Creation/destruction act on physical, makeable things.
    let made = matches!(field2, Creation | Destruction)
        && matches!(field1, Food | Liquid | Artifact | Building | Tool | Clothing | Vehicle | Text)
        || matches!(field1, Creation | Destruction)
        && matches!(field2, Food | Liquid | Artifact | Building | Tool | Clothing | Vehicle | Text);

    // Descriptive properties that apply broadly to concrete nouns.
    let concrete = matches!(
        field1,
        Animal | Human | Plant | Artifact | Vehicle | Building | Food | Liquid
            | Clothing | Tool | Body | Nature | Text
    ) && matches!(field2, Color | Shape | Quality | Quantity)
        || matches!(
            field2,
            Animal | Human | Plant | Artifact | Vehicle | Building | Food | Liquid
                | Clothing | Tool | Body | Nature | Text
        ) && matches!(field1, Color | Shape | Quality | Quantity);

    agent_action || mental || made || concrete || field1 == field2
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn derived_fields_come_from_the_thesaurus() {
        // Words from each single-category domain module resolve to the right
        // field purely by derivation — none of these are hand-listed any more.
        assert_eq!(get_semantic_field("plumber"), SemanticField::Human);
        assert_eq!(get_semantic_field("anvil"), SemanticField::Tool);
        assert_eq!(get_semantic_field("monastery"), SemanticField::Building);
        assert_eq!(get_semantic_field("ottoman"), SemanticField::Artifact); // furniture
        assert_eq!(get_semantic_field("teapot"), SemanticField::Artifact);  // household
        assert_eq!(get_semantic_field("sandal"), SemanticField::Clothing);
        assert_eq!(get_semantic_field("knuckle"), SemanticField::Body);
    }

    #[test]
    fn self_sync_every_categorized_noun_is_classified() {
        // The drift guard: every noun the thesaurus places in a single-category
        // module must resolve to a non-Unknown field, unless it is a documented
        // homograph exclusion. A new thesaurus noun therefore can't silently fall
        // through to "no opinion" — this test fails until it is handled.
        for (word, _cat) in categorized_nouns() {
            if FIELD_EXCLUDE.contains(&word) {
                assert_eq!(get_semantic_field(word), SemanticField::Unknown,
                    "excluded word '{}' should stay Unknown", word);
            } else {
                assert_ne!(get_semantic_field(word), SemanticField::Unknown,
                    "thesaurus noun '{}' has no semantic field (drift!)", word);
            }
        }
    }

    #[test]
    fn homograph_exclusions_stay_unknown() {
        // These live in single-category modules but must not be classified, or
        // the sense checker would mis-flag their dominant (animate/abstract/verb)
        // sense.
        for w in ["rocker", "vanity", "stand", "level", "foundation", "column", "vault"] {
            assert_eq!(get_semantic_field(w), SemanticField::Unknown,
                "'{}' should be excluded from the field map", w);
        }
    }
}