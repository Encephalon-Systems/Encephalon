// src/lexicon/semantics/semantic_fields.rs - Semantic field classification

use std::collections::HashMap;
use once_cell::sync::Lazy;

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
    Clothing,
    Tool,
    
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
    for thought in ["idea", "thought", "concept", "notion", "belief", "opinion", "memory", "dream", "plan", "theory", "knowledge", "wisdom", "reason", "logic", "imagination", "doubt", "guess", "decision"] {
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
    
    match (field1, field2) {
        (Animal, Movement) | (Movement, Animal) => true,
        (Human, Movement) | (Movement, Human) => true,
        (Human, Communication) | (Communication, Human) => true,
        (Human, Emotion) | (Emotion, Human) => true,
        (Vehicle, Movement) | (Movement, Vehicle) => true,
        (Food, Creation) | (Creation, Food) => true,
        _ if field1 == field2 => true,
        _ => false,
    }
}