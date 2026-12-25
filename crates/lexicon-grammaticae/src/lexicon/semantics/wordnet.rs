// src/lexicon/semantics/wordnet.rs - WordNet-like relationships

use super::semantic_fields::{SemanticField, get_semantic_field};
use std::collections::HashMap;

pub struct WordNet {
    synonyms: HashMap<String, Vec<String>>,
    antonyms: HashMap<String, Vec<String>>,
    hypernyms: HashMap<String, Vec<String>>,
    /// Part-of relations: meronyms["wheel"] = ["car", "bicycle"] means a wheel is
    /// part of a car/bicycle. Read the other way (holonyms) via `get_parts`.
    meronyms: HashMap<String, Vec<String>>,
    /// Properties stated of a category, for INHERITANCE: properties["mammal"] =
    /// ["warm-blooded", ...] is what lets a reasoner conclude a dog is
    /// warm-blooded without the fact being stored of dogs. Stated of the highest
    /// category it is true of, so it covers everything beneath.
    properties: HashMap<String, Vec<String>>,
}

impl WordNet {
    pub fn new() -> Self {
        let mut wn = Self {
            synonyms: HashMap::new(),
            antonyms: HashMap::new(),
            hypernyms: HashMap::new(),
            meronyms: HashMap::new(),
            properties: HashMap::new(),
        };
        wn.load_basic_relations();
        wn.load_properties();
        wn.symmetrize();
        wn
    }

    /// Close synonymy and antonymy under symmetry.
    ///
    /// Both relations ARE symmetric, but the tables are authored one way — 200
    /// `syn("car", &["automobile", ...])` lines and no reverse entries. The cost
    /// was silent and large: `get_synonyms("automobile")` returned nothing, so
    /// "automobile" had no edges at all in the concept graph and no reasoning
    /// could reach it. Closing the tables at load fixes every consumer at once
    /// (the graph, the thesaurus merge, dictionary lookups) rather than making
    /// each one remember to search backwards.
    fn symmetrize(&mut self) {
        for table in [&mut self.synonyms, &mut self.antonyms] {
            let mut additions: Vec<(String, String)> = Vec::new();
            for (word, related) in table.iter() {
                for r in related {
                    if r != word {
                        additions.push((r.clone(), word.clone()));
                    }
                }
            }
            // The walk above is in HashMap order, which differs per process:
            // sort, or the reverse edges land in a different order each run.
            additions.sort();
            for (from, to) in additions {
                let bucket = table.entry(from).or_default();
                if !bucket.contains(&to) {
                    bucket.push(to);
                }
            }
        }
    }
    
    fn load_basic_relations(&mut self) {
        // Helper to cut down on `.to_string()` noise.
        let mut syn = |w: &str, list: &[&str]| {
            self.synonyms.insert(w.to_string(), list.iter().map(|s| s.to_string()).collect());
        };
        // Adjectives
        syn("happy", &["joyful", "cheerful", "glad", "content", "delighted"]);
        syn("sad", &["unhappy", "sorrowful", "gloomy", "miserable"]);
        syn("big", &["large", "huge", "enormous", "massive"]);
        syn("small", &["little", "tiny", "miniature", "compact"]);
        syn("good", &["excellent", "great", "fine", "superb"]);
        syn("bad", &["poor", "terrible", "awful", "dreadful"]);
        syn("fast", &["quick", "rapid", "swift", "speedy"]);
        syn("slow", &["sluggish", "leisurely", "unhurried"]);
        syn("hot", &["warm", "scorching", "boiling"]);
        syn("cold", &["chilly", "freezing", "frigid", "icy"]);
        syn("smart", &["clever", "intelligent", "bright", "sharp"]);
        syn("strong", &["powerful", "mighty", "sturdy", "robust"]);
        syn("weak", &["feeble", "frail", "fragile"]);
        syn("beautiful", &["lovely", "gorgeous", "attractive", "stunning"]);
        syn("rich", &["wealthy", "affluent", "prosperous"]);
        syn("easy", &["simple", "effortless", "straightforward"]);
        syn("hard", &["difficult", "tough", "challenging"]);
        syn("angry", &["furious", "irate", "enraged", "livid"]);
        syn("afraid", &["scared", "frightened", "fearful", "terrified"]);
        syn("tired", &["weary", "exhausted", "fatigued", "drained"]);
        syn("brave", &["courageous", "bold", "fearless", "valiant"]);
        syn("quiet", &["silent", "hushed", "still", "noiseless"]);
        syn("loud", &["noisy", "booming", "deafening", "thunderous"]);
        syn("clean", &["spotless", "tidy", "immaculate", "pristine"]);
        syn("dirty", &["filthy", "grimy", "soiled", "unclean"]);
        syn("bright", &["luminous", "radiant", "brilliant", "vivid"]);
        syn("dark", &["dim", "gloomy", "murky", "shadowy"]);
        syn("funny", &["amusing", "humorous", "comical", "hilarious"]);
        syn("important", &["significant", "crucial", "vital", "essential"]);
        syn("honest", &["truthful", "sincere", "frank", "candid"]);
        syn("kind", &["gentle", "caring", "compassionate", "benevolent"]);
        syn("cruel", &["heartless", "brutal", "vicious", "savage"]);
        syn("calm", &["peaceful", "serene", "tranquil", "composed"]);
        syn("new", &["fresh", "modern", "recent", "novel"]);
        syn("old", &["ancient", "aged", "elderly", "antique"]);
        syn("clever", &["smart", "ingenious", "shrewd", "astute"]);
        // Verbs
        syn("run", &["sprint", "dash", "jog", "race"]);
        syn("walk", &["stroll", "amble", "saunter", "wander"]);
        syn("make", &["create", "build", "produce", "construct"]);
        syn("say", &["state", "declare", "utter", "remark"]);
        syn("think", &["believe", "consider", "ponder", "reflect"]);
        syn("see", &["observe", "view", "notice", "spot"]);
        syn("help", &["assist", "aid", "support"]);
        syn("start", &["begin", "commence", "initiate"]);
        syn("stop", &["halt", "cease", "end"]);
        syn("eat", &["consume", "devour", "dine", "ingest"]);
        syn("look", &["gaze", "stare", "glance", "peer"]);
        syn("get", &["obtain", "acquire", "receive", "gain"]);
        syn("give", &["provide", "supply", "donate", "grant"]);
        syn("take", &["grab", "seize", "grasp", "snatch"]);
        syn("ask", &["inquire", "question", "query", "request"]);
        syn("tell", &["inform", "notify", "narrate", "relate"]);
        syn("show", &["display", "reveal", "exhibit", "demonstrate"]);
        syn("find", &["discover", "locate", "uncover", "detect"]);
        syn("keep", &["retain", "hold", "preserve", "maintain"]);
        syn("leave", &["depart", "exit", "quit", "abandon"]);
        syn("want", &["desire", "wish", "crave", "covet"]);
        syn("like", &["enjoy", "fancy", "appreciate", "relish"]);
        syn("hate", &["loathe", "detest", "despise", "abhor"]);
        syn("break", &["shatter", "smash", "fracture", "crack"]);
        syn("fix", &["repair", "mend", "restore", "patch"]);
        syn("end", &["finish", "conclude", "terminate", "complete"]);
        syn("grow", &["expand", "develop", "increase", "flourish"]);
        syn("change", &["alter", "modify", "transform", "adjust"]);
        syn("hide", &["conceal", "cover", "mask", "obscure"]);
        syn("throw", &["toss", "hurl", "fling", "cast"]);
        // Nouns
        syn("house", &["home", "dwelling", "residence"]);
        syn("idea", &["thought", "notion", "concept"]);
        syn("job", &["work", "occupation", "profession"]);
        syn("problem", &["issue", "difficulty", "trouble"]);
        syn("anger", &["rage", "fury", "wrath", "ire"]);
        syn("happiness", &["joy", "delight", "bliss", "contentment"]);
        syn("fear", &["dread", "fright", "terror", "panic"]);
        syn("money", &["cash", "currency", "funds", "wealth"]);
        syn("child", &["kid", "youngster", "youth", "infant"]);
        // person/human are ALSO an is-a pair in the hypernym table. Recording the
        // synonymy matters anyway: it is what stops the reasoner's asymmetry rule
        // (a category is not one of its own kinds) from concluding that a human
        // is not a person.
        syn("person", &["human", "individual", "somebody"]);
        // NOT "vehicle": that is a hypernym of car, not a synonym, and with
        // synonymy symmetrised it would assert "a vehicle means the same as a
        // car" and let explanations walk that backwards. hyp("car") carries it.
        syn("car", &["automobile", "motorcar", "auto"]);
        syn("road", &["street", "route", "path", "avenue"]);
        syn("doctor", &["physician", "medic", "practitioner"]);
        syn("teacher", &["instructor", "educator", "tutor", "mentor"]);
        syn("food", &["nourishment", "sustenance", "fare", "cuisine"]);
        syn("answer", &["reply", "response", "solution", "retort"]);
        syn("noise", &["sound", "din", "racket", "clamor"]);
        syn("trip", &["journey", "voyage", "excursion", "expedition"]);
        syn("aim", &["goal", "objective", "target", "purpose"]);

        let mut ant = |w: &str, list: &[&str]| {
            self.antonyms.insert(w.to_string(), list.iter().map(|s| s.to_string()).collect());
        };
        ant("happy", &["sad", "unhappy", "miserable"]);
        ant("sad", &["happy", "joyful", "cheerful"]);
        ant("big", &["small", "tiny", "little"]);
        ant("small", &["big", "large", "huge"]);
        ant("good", &["bad", "poor", "inferior"]);
        ant("bad", &["good", "excellent", "fine"]);
        ant("fast", &["slow", "sluggish"]);
        ant("slow", &["fast", "quick", "rapid"]);
        ant("hot", &["cold", "cool", "freezing"]);
        ant("cold", &["hot", "warm"]);
        ant("strong", &["weak", "feeble", "frail"]);
        ant("weak", &["strong", "powerful"]);
        ant("rich", &["poor", "destitute"]);
        ant("poor", &["rich", "wealthy"]);
        ant("easy", &["difficult", "hard"]);
        ant("hard", &["easy", "simple"]);
        ant("light", &["dark", "heavy"]);
        ant("up", &["down"]);
        ant("open", &["closed", "shut"]);
        ant("love", &["hate", "loathe"]);
        ant("start", &["stop", "finish", "end"]);
        ant("buy", &["sell"]);
        ant("win", &["lose"]);
        ant("smart", &["stupid", "dull", "foolish"]);
        ant("beautiful", &["ugly", "hideous", "plain"]);
        ant("brave", &["cowardly", "timid", "fearful"]);
        ant("kind", &["cruel", "unkind", "harsh"]);
        ant("cruel", &["kind", "gentle", "compassionate"]);
        ant("clean", &["dirty", "filthy", "messy"]);
        ant("dirty", &["clean", "spotless", "tidy"]);
        ant("loud", &["quiet", "soft", "silent"]);
        ant("quiet", &["loud", "noisy"]);
        ant("bright", &["dark", "dim", "dull"]);
        ant("dark", &["bright", "light"]);
        ant("happy", &["sad", "unhappy", "miserable"]);
        ant("wet", &["dry", "arid"]);
        ant("dry", &["wet", "damp", "moist"]);
        ant("young", &["old", "elderly", "aged"]);
        ant("old", &["young", "new", "modern"]);
        ant("new", &["old", "used", "ancient"]);
        ant("full", &["empty", "vacant"]);
        ant("empty", &["full", "packed"]);
        ant("high", &["low"]);
        ant("low", &["high"]);
        ant("near", &["far", "distant", "remote"]);
        ant("far", &["near", "close", "nearby"]);
        ant("true", &["false", "untrue"]);
        ant("false", &["true", "correct"]);
        ant("right", &["wrong", "left", "incorrect"]);
        ant("wrong", &["right", "correct"]);
        ant("brave", &["cowardly", "timid"]);
        ant("honest", &["dishonest", "deceitful", "lying"]);
        ant("give", &["take", "receive"]);
        ant("take", &["give", "return"]);
        ant("push", &["pull"]);
        ant("rise", &["fall", "sink", "drop"]);
        ant("remember", &["forget"]);
        ant("accept", &["reject", "refuse", "decline"]);
        ant("expand", &["shrink", "contract"]);
        ant("increase", &["decrease", "reduce"]);
        ant("arrive", &["depart", "leave"]);
        ant("create", &["destroy", "demolish"]);
        ant("succeed", &["fail"]);
        ant("agree", &["disagree", "object"]);
        ant("allow", &["forbid", "prohibit", "ban"]);
        ant("appear", &["disappear", "vanish"]);
        ant("answer", &["question", "ask"]);
        // Opposites among the INHERITED properties above. These are what let the
        // reasoner refute rather than shrug: "no, a dog is warm-blooded" is only
        // reachable because warm-blooded and cold-blooded are recorded as
        // opposites. Absence of a property still reports Unknown.
        ant("warm-blooded", &["cold-blooded"]);
        ant("alive", &["dead", "lifeless", "inanimate"]);
        ant("animate", &["inanimate", "lifeless"]);
        ant("mobile", &["immobile", "stationary"]);
        ant("man-made", &["natural", "naturally occurring"]);
        ant("edible", &["inedible", "poisonous"]);
        ant("abstract", &["concrete", "physical", "tangible"]);
        ant("vertebrate", &["invertebrate"]);
        ant("aquatic", &["terrestrial"]);
        ant("solid", &["liquid", "gaseous"]);
        ant("liquid", &["solid", "gaseous"]);
        ant("opaque", &["transparent"]);

        let mut hyp = |w: &str, list: &[&str]| {
            self.hypernyms.insert(w.to_string(), list.iter().map(|s| s.to_string()).collect());
        };
        // Animals → mammal/bird/fish/reptile/insect → animal
        hyp("dog", &["canine", "mammal", "animal"]);
        hyp("cat", &["feline", "mammal", "animal"]);
        hyp("horse", &["equine", "mammal", "animal"]);
        hyp("lion", &["feline", "mammal", "animal"]);
        hyp("tiger", &["feline", "mammal", "animal"]);
        hyp("elephant", &["mammal", "animal"]);
        hyp("wolf", &["canine", "mammal", "animal"]);
        hyp("bear", &["mammal", "animal"]);
        hyp("whale", &["cetacean", "mammal", "animal"]);
        // Dolphins and porpoises are toothed whales: filed under "whale", or
        // the mammal partition made "Is a dolphin a whale?" an earned No.
        hyp("dolphin", &["whale", "cetacean", "mammal", "animal"]);
        hyp("porpoise", &["whale", "cetacean", "mammal", "animal"]);
        hyp("bird", &["vertebrate", "animal"]);
        hyp("eagle", &["bird", "animal"]);
        hyp("owl", &["bird", "animal"]);
        hyp("sparrow", &["bird", "animal"]);
        hyp("penguin", &["bird", "animal"]);
        hyp("duck", &["bird", "animal"]);
        // Shore and wading birds: "Is a seagull a bird?" had no answer.
        hyp("gull", &["bird", "animal"]);
        hyp("seagull", &["gull", "bird", "animal"]);
        hyp("pelican", &["bird", "animal"]);
        hyp("heron", &["bird", "animal"]);
        hyp("stork", &["bird", "animal"]);
        hyp("salmon", &["fish", "animal"]);
        hyp("shark", &["fish", "animal"]);
        hyp("snake", &["reptile", "animal"]);
        hyp("lizard", &["reptile", "animal"]);
        hyp("crocodile", &["reptile", "animal"]);
        hyp("turtle", &["reptile", "animal"]);
        hyp("bee", &["insect", "animal"]);
        hyp("ant", &["insect", "animal"]);
        hyp("butterfly", &["insect", "animal"]);
        hyp("beetle", &["insect", "animal"]);
        // Vehicles
        hyp("car", &["vehicle"]);
        hyp("truck", &["vehicle"]);
        hyp("bus", &["vehicle"]);
        hyp("bicycle", &["vehicle"]);
        hyp("motorcycle", &["vehicle"]);
        hyp("train", &["vehicle"]);
        hyp("plane", &["aircraft", "vehicle"]);
        hyp("helicopter", &["aircraft", "vehicle"]);
        hyp("boat", &["vessel", "vehicle"]);
        hyp("ship", &["vessel", "vehicle"]);
        // Food / plants
        hyp("apple", &["fruit", "food"]);
        hyp("banana", &["fruit", "food"]);
        hyp("orange", &["fruit", "food"]);
        hyp("grape", &["fruit", "food"]);
        hyp("lemon", &["fruit", "food"]);
        hyp("carrot", &["vegetable", "food"]);
        hyp("potato", &["vegetable", "food"]);
        hyp("onion", &["vegetable", "food"]);
        hyp("bread", &["food"]);
        hyp("cheese", &["food"]);
        hyp("rice", &["grain", "food"]);
        hyp("oak", &["tree", "plant"]);
        hyp("pine", &["tree", "plant"]);
        hyp("maple", &["tree", "plant"]);
        hyp("rose", &["flower", "plant"]);
        hyp("tulip", &["flower", "plant"]);
        hyp("daisy", &["flower", "plant"]);
        // People / roles
        hyp("teacher", &["person", "human"]);
        hyp("doctor", &["person", "human"]);
        hyp("nurse", &["person", "human"]);
        hyp("lawyer", &["person", "human"]);
        hyp("farmer", &["person", "human"]);
        hyp("artist", &["person", "human"]);
        hyp("engineer", &["person", "human"]);
        hyp("king", &["ruler", "person", "human"]);
        hyp("queen", &["ruler", "person", "human"]);
        hyp("emperor", &["ruler", "person", "human"]);
        hyp("monarch", &["ruler", "person", "human"]);
        // Artifacts / furniture / tools
        hyp("chair", &["furniture", "artifact"]);
        hyp("table", &["furniture", "artifact"]);
        hyp("desk", &["furniture", "artifact"]);
        hyp("bed", &["furniture", "artifact"]);
        hyp("sofa", &["furniture", "artifact"]);
        hyp("hammer", &["tool", "artifact"]);
        hyp("saw", &["tool", "artifact"]);
        hyp("knife", &["tool", "artifact"]);
        hyp("computer", &["machine", "artifact"]);
        hyp("phone", &["device", "artifact"]);
        // Buildings
        hyp("house", &["building", "structure"]);
        hyp("school", &["building", "structure"]);
        hyp("hospital", &["building", "structure"]);
        hyp("church", &["building", "structure"]);
        // Natural features
        hyp("mountain", &["landform", "nature"]);
        hyp("river", &["waterway", "nature"]);
        hyp("lake", &["body of water", "nature"]);
        hyp("ocean", &["body of water", "nature"]);
        // Verbs
        hyp("run", &["move"]);
        hyp("walk", &["move"]);
        hyp("sprint", &["run", "move"]);
        hyp("jog", &["run", "move"]);
        hyp("swim", &["move"]);
        hyp("fly", &["move"]);
        hyp("whisper", &["speak", "communicate"]);
        hyp("shout", &["speak", "communicate"]);
        hyp("yell", &["shout", "communicate"]);
        hyp("mutter", &["speak", "communicate"]);
        hyp("see", &["perceive"]);
        hyp("hear", &["perceive"]);
        hyp("stare", &["look", "perceive"]);
        hyp("glance", &["look", "perceive"]);

        // ── Expanded hypernyms ───────────────────────────────────────────────
        // More mammals
        hyp("cow", &["bovine", "mammal", "animal"]);
        hyp("pig", &["ungulate", "mammal", "animal"]);
        hyp("sheep", &["ungulate", "mammal", "animal"]);
        hyp("goat", &["ungulate", "mammal", "animal"]);
        hyp("deer", &["ungulate", "mammal", "animal"]);
        hyp("fox", &["canine", "mammal", "animal"]);
        hyp("rabbit", &["mammal", "animal"]);
        hyp("mouse", &["rodent", "mammal", "animal"]);
        hyp("rat", &["rodent", "mammal", "animal"]);
        hyp("squirrel", &["rodent", "mammal", "animal"]);
        hyp("monkey", &["primate", "mammal", "animal"]);
        // The apes, under "ape" as the dictionary defines it ("a large
        // tailless primate such as a gorilla or chimpanzee"). Filed under
        // primate ONLY: listed under mammal or animal it joins those
        // partitions, and "nothing is both a human and an ape" follows,
        // which is false (humans are apes). It is still a mammal and an
        // animal, through primate.
        hyp("ape", &["primate"]);
        hyp("gorilla", &["ape", "primate", "mammal", "animal"]);
        hyp("chimpanzee", &["ape", "primate", "mammal", "animal"]);
        hyp("bonobo", &["ape", "primate", "mammal", "animal"]);
        hyp("orangutan", &["ape", "primate", "mammal", "animal"]);
        hyp("gibbon", &["ape", "primate", "mammal", "animal"]);
        hyp("giraffe", &["ungulate", "mammal", "animal"]);
        hyp("zebra", &["equine", "mammal", "animal"]);
        hyp("kangaroo", &["marsupial", "mammal", "animal"]);
        hyp("hippopotamus", &["mammal", "animal"]);
        hyp("rhinoceros", &["mammal", "animal"]);
        hyp("leopard", &["feline", "mammal", "animal"]);
        hyp("cheetah", &["feline", "mammal", "animal"]);
        hyp("panda", &["mammal", "animal"]);
        hyp("koala", &["marsupial", "mammal", "animal"]);
        hyp("bat", &["mammal", "animal"]);
        hyp("otter", &["mammal", "animal"]);
        hyp("seal", &["mammal", "animal"]);
        hyp("camel", &["ungulate", "mammal", "animal"]);
        hyp("donkey", &["equine", "mammal", "animal"]);
        hyp("bull", &["bovine", "mammal", "animal"]);
        // More birds
        hyp("hawk", &["bird", "animal"]);
        hyp("falcon", &["bird", "animal"]);
        hyp("robin", &["bird", "animal"]);
        hyp("crow", &["bird", "animal"]);
        hyp("raven", &["bird", "animal"]);
        hyp("swan", &["bird", "animal"]);
        hyp("goose", &["bird", "animal"]);
        hyp("chicken", &["bird", "animal"]);
        hyp("rooster", &["bird", "animal"]);
        hyp("turkey", &["bird", "animal"]);
        hyp("parrot", &["bird", "animal"]);
        hyp("peacock", &["bird", "animal"]);
        hyp("pigeon", &["bird", "animal"]);
        hyp("dove", &["bird", "animal"]);
        hyp("woodpecker", &["bird", "animal"]);
        hyp("flamingo", &["bird", "animal"]);
        hyp("ostrich", &["bird", "animal"]);
        // More fish & aquatic
        hyp("trout", &["fish", "animal"]);
        hyp("tuna", &["fish", "animal"]);
        hyp("cod", &["fish", "animal"]);
        hyp("goldfish", &["fish", "animal"]);
        hyp("catfish", &["fish", "animal"]);
        hyp("bass", &["fish", "animal"]);
        hyp("crab", &["crustacean", "animal"]);
        hyp("lobster", &["crustacean", "animal"]);
        hyp("shrimp", &["crustacean", "animal"]);
        hyp("octopus", &["mollusk", "animal"]);
        hyp("snail", &["mollusk", "animal"]);
        hyp("jellyfish", &["animal"]);
        // More reptiles
        hyp("gecko", &["reptile", "animal"]);
        hyp("iguana", &["reptile", "animal"]);
        hyp("chameleon", &["reptile", "animal"]);
        hyp("tortoise", &["reptile", "animal"]);
        hyp("alligator", &["reptile", "animal"]);
        hyp("python", &["snake", "reptile", "animal"]);
        hyp("cobra", &["snake", "reptile", "animal"]);
        hyp("viper", &["snake", "reptile", "animal"]);
        hyp("frog", &["amphibian", "animal"]);
        hyp("toad", &["amphibian", "animal"]);
        // More insects & bugs
        hyp("wasp", &["insect", "animal"]);
        hyp("mosquito", &["insect", "animal"]);
        hyp("grasshopper", &["insect", "animal"]);
        hyp("cricket", &["insect", "animal"]);
        hyp("ladybug", &["insect", "animal"]);
        hyp("dragonfly", &["insect", "animal"]);
        hyp("moth", &["insect", "animal"]);
        hyp("cockroach", &["insect", "animal"]);
        hyp("termite", &["insect", "animal"]);
        hyp("caterpillar", &["insect", "animal"]);
        hyp("spider", &["arachnid", "animal"]);
        hyp("scorpion", &["arachnid", "animal"]);
        hyp("worm", &["animal"]);
        // More vehicles
        hyp("van", &["vehicle"]);
        hyp("jeep", &["vehicle"]);
        hyp("taxi", &["vehicle"]);
        hyp("tractor", &["vehicle"]);
        hyp("scooter", &["vehicle"]);
        hyp("ambulance", &["vehicle"]);
        hyp("submarine", &["vessel", "vehicle"]);
        hyp("canoe", &["vessel", "vehicle"]);
        hyp("kayak", &["vessel", "vehicle"]);
        hyp("yacht", &["vessel", "vehicle"]);
        hyp("ferry", &["vessel", "vehicle"]);
        hyp("jet", &["aircraft", "vehicle"]);
        hyp("glider", &["aircraft", "vehicle"]);
        hyp("rocket", &["spacecraft", "vehicle"]);
        // More fruit
        hyp("pear", &["fruit", "food"]);
        hyp("peach", &["fruit", "food"]);
        hyp("plum", &["fruit", "food"]);
        hyp("cherry", &["fruit", "food"]);
        hyp("strawberry", &["fruit", "food"]);
        hyp("blueberry", &["fruit", "food"]);
        hyp("raspberry", &["fruit", "food"]);
        hyp("mango", &["fruit", "food"]);
        hyp("pineapple", &["fruit", "food"]);
        hyp("watermelon", &["fruit", "food"]);
        hyp("melon", &["fruit", "food"]);
        hyp("kiwi", &["fruit", "food"]);
        hyp("apricot", &["fruit", "food"]);
        hyp("fig", &["fruit", "food"]);
        hyp("coconut", &["fruit", "food"]);
        hyp("lime", &["fruit", "food"]);
        // More vegetables
        // Cooked as a vegetable, botanically a fruit — and the zoology/food
        // pack says fruit — so both. Vegetable first: `describe` names it.
        hyp("tomato", &["vegetable", "fruit", "food"]);
        hyp("cucumber", &["vegetable", "food"]);
        hyp("lettuce", &["vegetable", "food"]);
        hyp("cabbage", &["vegetable", "food"]);
        hyp("broccoli", &["vegetable", "food"]);
        hyp("spinach", &["vegetable", "food"]);
        hyp("pepper", &["vegetable", "food"]);
        hyp("pea", &["vegetable", "food"]);
        hyp("bean", &["vegetable", "food"]);
        hyp("corn", &["vegetable", "grain", "food"]);
        hyp("celery", &["vegetable", "food"]);
        hyp("pumpkin", &["vegetable", "food"]);
        hyp("garlic", &["vegetable", "food"]);
        hyp("mushroom", &["vegetable", "food"]);
        // More prepared food
        hyp("pasta", &["food"]);
        hyp("soup", &["food"]);
        hyp("cake", &["dessert", "food"]);
        hyp("pie", &["dessert", "food"]);
        hyp("cookie", &["dessert", "food"]);
        hyp("butter", &["food"]);
        hyp("egg", &["food"]);
        hyp("meat", &["food"]);
        hyp("sugar", &["food"]);
        // More trees
        hyp("birch", &["tree", "plant"]);
        hyp("willow", &["tree", "plant"]);
        hyp("cedar", &["tree", "plant"]);
        hyp("spruce", &["tree", "plant"]);
        hyp("elm", &["tree", "plant"]);
        hyp("palm", &["tree", "plant"]);
        hyp("redwood", &["tree", "plant"]);
        hyp("beech", &["tree", "plant"]);
        // More flowers
        hyp("lily", &["flower", "plant"]);
        hyp("sunflower", &["flower", "plant"]);
        hyp("orchid", &["flower", "plant"]);
        hyp("daffodil", &["flower", "plant"]);
        hyp("violet", &["flower", "plant"]);
        hyp("poppy", &["flower", "plant"]);
        hyp("marigold", &["flower", "plant"]);
        hyp("lavender", &["flower", "plant"]);
        // More people / roles
        hyp("scientist", &["person", "human"]);
        hyp("writer", &["person", "human"]);
        hyp("painter", &["person", "human"]);
        hyp("musician", &["person", "human"]);
        hyp("singer", &["person", "human"]);
        hyp("dancer", &["person", "human"]);
        hyp("actor", &["person", "human"]);
        hyp("chef", &["person", "human"]);
        hyp("baker", &["person", "human"]);
        hyp("soldier", &["person", "human"]);
        hyp("sailor", &["person", "human"]);
        hyp("pilot", &["person", "human"]);
        hyp("driver", &["person", "human"]);
        hyp("judge", &["person", "human"]);
        hyp("student", &["person", "human"]);
        hyp("professor", &["person", "human"]);
        hyp("plumber", &["person", "human"]);
        hyp("carpenter", &["person", "human"]);
        hyp("mechanic", &["person", "human"]);
        hyp("dentist", &["person", "human"]);
        hyp("priest", &["person", "human"]);
        hyp("president", &["leader", "person", "human"]);
        // More furniture
        hyp("stool", &["furniture", "artifact"]);
        hyp("bench", &["furniture", "artifact"]);
        hyp("shelf", &["furniture", "artifact"]);
        hyp("cabinet", &["furniture", "artifact"]);
        hyp("dresser", &["furniture", "artifact"]);
        hyp("wardrobe", &["furniture", "artifact"]);
        hyp("couch", &["furniture", "artifact"]);
        hyp("bookcase", &["furniture", "artifact"]);
        // More tools
        hyp("screwdriver", &["tool", "artifact"]);
        hyp("wrench", &["tool", "artifact"]);
        hyp("drill", &["tool", "artifact"]);
        hyp("axe", &["tool", "artifact"]);
        hyp("shovel", &["tool", "artifact"]);
        hyp("rake", &["tool", "artifact"]);
        hyp("pliers", &["tool", "artifact"]);
        hyp("chisel", &["tool", "artifact"]);
        hyp("scissors", &["tool", "artifact"]);
        hyp("spade", &["tool", "artifact"]);
        // More devices / machines
        hyp("laptop", &["computer", "machine", "artifact"]);
        hyp("tablet", &["computer", "device", "artifact"]);
        hyp("printer", &["device", "machine", "artifact"]);
        hyp("camera", &["device", "artifact"]);
        hyp("television", &["device", "artifact"]);
        hyp("radio", &["device", "artifact"]);
        hyp("refrigerator", &["appliance", "machine", "artifact"]);
        hyp("microwave", &["appliance", "machine", "artifact"]);
        hyp("oven", &["appliance", "machine", "artifact"]);
        hyp("toaster", &["appliance", "machine", "artifact"]);
        hyp("robot", &["machine", "artifact"]);
        // More buildings
        hyp("library", &["building", "structure"]);
        hyp("museum", &["building", "structure"]);
        hyp("factory", &["building", "structure"]);
        hyp("castle", &["building", "structure"]);
        hyp("barn", &["building", "structure"]);
        hyp("tower", &["building", "structure"]);
        hyp("stadium", &["building", "structure"]);
        hyp("theater", &["building", "structure"]);
        hyp("restaurant", &["building", "structure"]);
        hyp("hotel", &["building", "structure"]);
        hyp("bank", &["building", "structure"]);
        hyp("prison", &["building", "structure"]);
        hyp("cottage", &["building", "structure"]);
        hyp("mansion", &["building", "structure"]);
        hyp("cabin", &["building", "structure"]);
        // More natural features
        hyp("hill", &["landform", "nature"]);
        hyp("valley", &["landform", "nature"]);
        hyp("cliff", &["landform", "nature"]);
        hyp("cave", &["landform", "nature"]);
        hyp("desert", &["landform", "nature"]);
        hyp("forest", &["landform", "nature"]);
        hyp("island", &["landform", "nature"]);
        hyp("beach", &["landform", "nature"]);
        hyp("waterfall", &["waterway", "nature"]);
        hyp("volcano", &["landform", "nature"]);
        hyp("glacier", &["landform", "nature"]);
        hyp("canyon", &["landform", "nature"]);
        hyp("stream", &["waterway", "nature"]);
        hyp("pond", &["body of water", "nature"]);
        hyp("sea", &["body of water", "nature"]);
        hyp("swamp", &["landform", "nature"]);
        hyp("meadow", &["landform", "nature"]);
        // Clothing
        // Nightclothes: what a story's tired person fetches. The node is the
        // thesaurus's own synonym for pajamas, so no new word is introduced.
        hyp("nightclothes", &["clothing"]);
        hyp("pajamas", &["nightclothes", "garment", "clothing"]);
        hyp("nightgown", &["nightclothes", "garment", "clothing"]);
        hyp("toy", &["artifact"]);
        hyp("doll", &["toy", "artifact"]);
        hyp("shirt", &["garment", "clothing"]);
        hyp("pants", &["garment", "clothing"]);
        hyp("dress", &["garment", "clothing"]);
        hyp("skirt", &["garment", "clothing"]);
        hyp("coat", &["garment", "clothing"]);
        hyp("jacket", &["garment", "clothing"]);
        hyp("hat", &["garment", "clothing"]);
        hyp("shoe", &["footwear", "clothing"]);
        hyp("sock", &["garment", "clothing"]);
        hyp("glove", &["garment", "clothing"]);
        hyp("scarf", &["garment", "clothing"]);
        hyp("sweater", &["garment", "clothing"]);
        hyp("suit", &["garment", "clothing"]);
        hyp("boot", &["footwear", "clothing"]);
        hyp("sandal", &["footwear", "clothing"]);
        // Musical instruments
        hyp("guitar", &["instrument", "artifact"]);
        hyp("piano", &["instrument", "artifact"]);
        hyp("violin", &["instrument", "artifact"]);
        hyp("drum", &["instrument", "artifact"]);
        hyp("flute", &["instrument", "artifact"]);
        hyp("trumpet", &["instrument", "artifact"]);
        hyp("saxophone", &["instrument", "artifact"]);
        hyp("cello", &["instrument", "artifact"]);
        hyp("harp", &["instrument", "artifact"]);
        hyp("clarinet", &["instrument", "artifact"]);
        // Weapons
        hyp("sword", &["weapon", "artifact"]);
        hyp("gun", &["weapon", "artifact"]);
        hyp("rifle", &["gun", "weapon", "artifact"]);
        hyp("pistol", &["gun", "weapon", "artifact"]);
        hyp("spear", &["weapon", "artifact"]);
        hyp("dagger", &["weapon", "artifact"]);
        hyp("cannon", &["weapon", "artifact"]);
        // More verbs of motion
        hyp("crawl", &["move"]);
        hyp("climb", &["move"]);
        hyp("leap", &["jump", "move"]);
        hyp("jump", &["move"]);
        hyp("hop", &["jump", "move"]);
        hyp("skip", &["move"]);
        hyp("march", &["walk", "move"]);
        hyp("dash", &["run", "move"]);
        hyp("gallop", &["run", "move"]);
        hyp("slither", &["move"]);
        hyp("stroll", &["walk", "move"]);
        // More verbs of communication
        hyp("murmur", &["speak", "communicate"]);
        hyp("mumble", &["speak", "communicate"]);
        hyp("scream", &["shout", "communicate"]);
        hyp("announce", &["speak", "communicate"]);
        hyp("declare", &["speak", "communicate"]);
        // More verbs of perception
        hyp("watch", &["look", "perceive"]);
        hyp("observe", &["look", "perceive"]);
        hyp("glimpse", &["look", "perceive"]);
        hyp("listen", &["hear", "perceive"]);
        hyp("smell", &["perceive"]);
        hyp("taste", &["perceive"]);
        // More verbs of creation / destruction / impact
        hyp("build", &["create", "make"]);
        hyp("construct", &["create", "make"]);
        hyp("paint", &["create", "make"]);
        hyp("draw", &["create", "make"]);
        hyp("bake", &["cook", "create"]);
        hyp("smash", &["destroy", "break"]);
        hyp("shatter", &["destroy", "break"]);
        hyp("demolish", &["destroy"]);
        hyp("strike", &["hit"]);
        hyp("punch", &["hit"]);
        hyp("slap", &["hit"]);
        hyp("kick", &["hit"]);
        // More verbs of consumption
        hyp("devour", &["eat", "consume"]);
        hyp("nibble", &["eat", "consume"]);
        hyp("chew", &["eat", "consume"]);
        hyp("sip", &["drink", "consume"]);
        hyp("gulp", &["drink", "consume"]);

        // ── Category nodes: give the intermediate tiers their own parents so
        //    every chain reaches a root (organism / artifact / substance). This
        //    is what lets get_all_hypernyms / is_a walk to the top. ───────────
        hyp("mammal", &["vertebrate", "animal"]);
        hyp("fish", &["vertebrate", "animal"]);
        hyp("reptile", &["vertebrate", "animal"]);
        hyp("amphibian", &["vertebrate", "animal"]);
        hyp("vertebrate", &["animal", "organism"]);
        hyp("invertebrate", &["animal", "organism"]);
        hyp("insect", &["invertebrate", "animal"]);
        hyp("arachnid", &["invertebrate", "animal"]);
        hyp("crustacean", &["invertebrate", "animal"]);
        hyp("mollusk", &["invertebrate", "animal"]);
        // Intermediate mammal orders. Without these every mammal was a DIRECT
        // child of "mammal", so the taxonomy could not tell that a dog is more
        // like a wolf than like a whale — `similarity` scored both pairs
        // identically because both shared only "mammal". "rodent" and "primate"
        // below were already doing this job for their branches; these extend the
        // same idea to the rest. See examples/probe_similarity.rs.
        hyp("canine", &["mammal", "animal"]);
        hyp("feline", &["mammal", "animal"]);
        hyp("cetacean", &["mammal", "animal"]);
        // Hoofed grazers share a level above their individual orders, so that
        // a cow reads as nearer a horse than a tiger.
        hyp("ungulate", &["mammal", "animal"]);
        hyp("bovine", &["ungulate", "mammal", "animal"]);
        hyp("equine", &["ungulate", "mammal", "animal"]);
        hyp("marsupial", &["mammal", "animal"]);

        // Young animals, as hyponyms of their adult species. A puppy IS a dog,
        // so it inherits everything a dog has and sits one level deeper — which
        // is what makes it nearer to "dog" than to "whale".
        hyp("puppy", &["dog"]);
        hyp("kitten", &["cat"]);
        hyp("calf", &["cow"]);
        hyp("foal", &["horse"]);
        hyp("lamb", &["sheep"]);
        hyp("piglet", &["pig"]);
        hyp("cub", &["bear"]);

        hyp("rodent", &["mammal", "animal"]);
        hyp("primate", &["mammal", "animal"]);
        hyp("animal", &["organism"]);
        hyp("plant", &["organism"]);
        hyp("tree", &["plant", "organism"]);
        hyp("flower", &["plant", "organism"]);
        hyp("human", &["primate", "mammal", "animal"]);
        hyp("person", &["human"]);
        // The plainest words for a person had NO parents at all, which is the gap
        // src/reasoning's own header complains about ("man is not in it"). Without
        // these, teaching "socrates is a man" chains nowhere and the oldest
        // syllogism in logic comes back Unknown.
        hyp("man", &["person", "human"]);
        hyp("woman", &["person", "human"]);
        hyp("child", &["person", "human"]);
        hyp("boy", &["child", "person", "human"]);
        hyp("girl", &["child", "person", "human"]);
        hyp("baby", &["child", "person", "human"]);
        hyp("adult", &["person", "human"]);
        hyp("people", &["person", "human"]);
        hyp("friend", &["person", "human"]);
        hyp("neighbor", &["person", "human"]);
        hyp("stranger", &["person", "human"]);
        hyp("philosopher", &["person", "human"]);
        hyp("parent", &["adult", "person", "human"]);
        hyp("mother", &["parent", "woman", "person", "human"]);
        hyp("father", &["parent", "man", "person", "human"]);
        hyp("brother", &["sibling", "man", "person", "human"]);
        hyp("sister", &["sibling", "woman", "person", "human"]);
        hyp("sibling", &["person", "human"]);
        // Artifacts
        hyp("vehicle", &["artifact"]);
        hyp("aircraft", &["vehicle", "artifact"]);
        hyp("vessel", &["vehicle", "artifact"]);
        hyp("spacecraft", &["vehicle", "artifact"]);
        hyp("furniture", &["artifact"]);
        hyp("tool", &["artifact"]);
        hyp("device", &["artifact"]);
        hyp("machine", &["device", "artifact"]);
        hyp("appliance", &["machine", "artifact"]);
        hyp("instrument", &["artifact"]);
        hyp("weapon", &["artifact"]);
        hyp("structure", &["artifact"]);
        hyp("building", &["structure", "artifact"]);
        hyp("garment", &["clothing", "artifact"]);
        hyp("footwear", &["clothing", "artifact"]);
        hyp("clothing", &["artifact"]);
        // Substances / food
        hyp("food", &["substance"]);
        hyp("fruit", &["food", "substance"]);
        hyp("vegetable", &["food", "substance"]);
        hyp("grain", &["food", "substance"]);
        hyp("dessert", &["food", "substance"]);
        // Nature
        hyp("landform", &["nature"]);
        hyp("waterway", &["nature"]);
        hyp("body of water", &["nature"]);

        // ── More abstract / domain taxonomies ────────────────────────────────
        // Colors
        for c in ["red", "yellow", "green", "blue", "purple", "pink", "brown",
                  "black", "white", "gray"] {
            hyp(c, &["color"]);
        }
        // Shapes
        for s in ["circle", "square", "triangle", "rectangle", "oval", "sphere",
                  "cube", "cylinder", "cone", "pyramid"] {
            hyp(s, &["shape"]);
        }
        // Metals → metal → material → substance
        hyp("metal", &["material", "substance"]);
        hyp("material", &["substance"]);
        for m in ["gold", "silver", "iron", "copper", "steel", "bronze",
                  "aluminum", "tin", "brass"] {
            hyp(m, &["metal", "material", "substance"]);
        }
        // Other materials
        for m in ["wood", "plastic", "glass", "paper", "cotton", "leather",
                  "rubber", "concrete", "clay"] {
            hyp(m, &["material", "substance"]);
        }
        // Beverages → substance
        hyp("beverage", &["substance"]);
        for d in ["water", "milk", "juice", "coffee", "tea", "wine", "beer",
                  "soda", "lemonade"] {
            hyp(d, &["beverage", "substance"]);
        }
        // Emotions
        for e in ["joy", "anger", "fear", "love", "hate", "sadness", "jealousy",
                  "pride", "hope", "grief", "disgust"] {
            hyp(e, &["emotion", "feeling"]);
        }
        // Seasons / months / days
        for s in ["spring", "summer", "autumn", "winter"] {
            hyp(s, &["season"]);
        }
        // ("march" is intentionally omitted: it already maps to the verb
        //  troponym march→walk, and a flat key map can't hold both senses.)
        for mo in ["january", "february", "april", "may", "june", "july",
                   "august", "september", "october", "november", "december"] {
            hyp(mo, &["month"]);
        }
        for day in ["monday", "tuesday", "wednesday", "thursday", "friday",
                    "saturday", "sunday"] {
            hyp(day, &["day"]);
        }
        // Sports
        for sp in ["soccer", "tennis", "golf", "baseball", "basketball", "hockey",
                   "football", "rugby", "volleyball", "boxing"] {
            hyp(sp, &["sport", "game"]);
        }
        // Celestial bodies
        for c in ["sun", "moon", "star", "comet", "asteroid"] {
            hyp(c, &["celestial body"]);
        }
        hyp("planet", &["celestial body"]);
        for p in ["earth", "mars", "venus", "jupiter", "saturn", "neptune"] {
            hyp(p, &["planet", "celestial body"]);
        }
        // Weather phenomena → nature
        for w in ["rain", "snow", "storm", "wind", "fog", "hail", "thunder",
                  "lightning", "cloud"] {
            hyp(w, &["weather", "nature"]);
        }
        // Containers → artifact
        for c in ["bottle", "cup", "jar", "box", "bucket", "basket", "bowl",
                  "plate", "barrel", "bag"] {
            hyp(c, &["container", "artifact"]);
        }
        hyp("container", &["artifact"]);
        // Publications → document → artifact
        hyp("document", &["artifact"]);
        for pub_ in ["magazine", "newspaper", "journal", "dictionary"] {
            hyp(pub_, &["publication", "document", "artifact"]);
        }
        hyp("publication", &["document", "artifact"]);

        // ── Meronyms: X is a part of [holonyms] ──────────────────────────────
        let mut mer = |w: &str, list: &[&str]| {
            self.meronyms.insert(w.to_string(), list.iter().map(|s| s.to_string()).collect());
        };
        // Body parts → body / organism
        mer("finger", &["hand"]);
        mer("toe", &["foot"]);
        mer("hand", &["arm", "body"]);
        mer("arm", &["body"]);
        mer("leg", &["body"]);
        mer("foot", &["leg", "body"]);
        mer("eye", &["face", "head"]);
        mer("nose", &["face", "head"]);
        mer("ear", &["head"]);
        mer("mouth", &["face", "head"]);
        mer("tooth", &["mouth"]);
        mer("hair", &["head", "body"]);
        mer("heart", &["body"]);
        mer("brain", &["head", "body"]);
        // Vehicle parts
        mer("wheel", &["car", "bicycle", "vehicle"]);
        mer("engine", &["car", "machine", "vehicle"]);
        mer("door", &["car", "house", "room"]);
        mer("window", &["house", "car", "room"]);
        mer("tyre", &["wheel", "car"]);
        mer("pedal", &["bicycle", "car"]);
        mer("handlebar", &["bicycle"]);
        // Plant parts
        mer("leaf", &["tree", "plant", "branch"]);
        mer("branch", &["tree"]);
        mer("root", &["tree", "plant"]);
        mer("trunk", &["tree"]);
        mer("petal", &["flower"]);
        mer("seed", &["fruit", "plant"]);
        // Building parts
        mer("roof", &["house", "building"]);
        mer("wall", &["house", "room", "building"]);
        mer("floor", &["house", "room", "building"]);
        mer("ceiling", &["room", "building"]);
        mer("chimney", &["house", "roof"]);
        mer("room", &["house", "building"]);
        mer("kitchen", &["house"]);
        // Book / object parts
        mer("page", &["book"]);
        mer("cover", &["book"]);
        mer("chapter", &["book"]);
        mer("keyboard", &["computer"]);
        mer("screen", &["computer", "phone"]);
        mer("button", &["machine", "shirt"]);
        mer("blade", &["knife", "saw"]);
        mer("handle", &["door", "knife", "cup"]);

        // ── Expanded meronyms ────────────────────────────────────────────────
        // More body parts
        mer("knee", &["leg", "body"]);
        mer("elbow", &["arm", "body"]);
        mer("shoulder", &["arm", "body"]);
        mer("neck", &["body"]);
        mer("chest", &["body"]);
        mer("back", &["body"]);
        mer("stomach", &["body"]);
        mer("lung", &["chest", "body"]);
        mer("liver", &["body"]);
        mer("kidney", &["body"]);
        mer("bone", &["body"]);
        mer("skin", &["body"]);
        mer("blood", &["body"]);
        mer("muscle", &["body"]);
        mer("lip", &["mouth", "face"]);
        mer("tongue", &["mouth"]);
        mer("jaw", &["face", "head"]);
        mer("cheek", &["face"]);
        mer("chin", &["face"]);
        mer("forehead", &["face", "head"]);
        mer("eyebrow", &["face"]);
        mer("eyelash", &["eye"]);
        mer("nail", &["finger"]);
        mer("thumb", &["hand"]);
        mer("wrist", &["arm"]);
        mer("ankle", &["foot", "leg"]);
        mer("heel", &["foot"]);
        mer("palm", &["hand"]);
        mer("skull", &["head"]);
        mer("rib", &["chest", "body"]);
        mer("spine", &["body"]);
        // Animal parts
        mer("beak", &["bird"]);
        mer("feather", &["bird"]);
        mer("claw", &["bird", "cat"]);
        mer("fin", &["fish"]);
        mer("scale", &["fish", "snake"]);
        mer("shell", &["turtle", "snail"]);
        mer("horn", &["bull", "goat"]);
        mer("hoof", &["horse"]);
        mer("mane", &["lion", "horse"]);
        mer("paw", &["dog", "cat"]);
        mer("whisker", &["cat"]);
        mer("fur", &["animal"]);
        mer("wool", &["sheep"]);
        mer("fang", &["snake"]);
        mer("antler", &["deer"]);
        mer("wing", &["bird", "plane"]);
        mer("tail", &["animal", "plane"]);
        // More plant parts
        mer("stem", &["plant", "flower"]);
        mer("bark", &["tree"]);
        mer("twig", &["branch"]);
        mer("blossom", &["tree"]);
        mer("thorn", &["stem", "rose"]);
        mer("bud", &["plant"]);
        // More vehicle parts
        mer("brake", &["car", "bicycle"]);
        mer("gear", &["car", "bicycle"]);
        mer("mirror", &["car"]);
        mer("bumper", &["car"]);
        mer("hood", &["car"]);
        mer("seat", &["car"]);
        mer("headlight", &["car"]);
        mer("wiper", &["car"]);
        mer("exhaust", &["car"]);
        mer("axle", &["car"]);
        mer("sail", &["ship", "boat"]);
        mer("mast", &["ship"]);
        mer("deck", &["ship"]);
        mer("anchor", &["ship"]);
        mer("propeller", &["plane", "boat"]);
        mer("cockpit", &["plane"]);
        mer("rudder", &["boat", "plane"]);
        // More building parts
        mer("stair", &["house", "building"]);
        mer("attic", &["house"]);
        mer("basement", &["house"]);
        mer("cellar", &["house"]);
        mer("balcony", &["building"]);
        mer("porch", &["house"]);
        mer("garage", &["house"]);
        mer("hallway", &["house"]);
        mer("bathroom", &["house"]);
        mer("bedroom", &["house"]);
        mer("gutter", &["roof"]);
        mer("beam", &["building"]);
        mer("foundation", &["building"]);
        mer("fireplace", &["house"]);
        mer("pillar", &["building"]);
        mer("column", &["building"]);
        // More device / object parts
        mer("monitor", &["computer"]);
        mer("processor", &["computer"]);
        mer("battery", &["phone", "laptop"]);
        mer("charger", &["phone"]);
        mer("speaker", &["computer", "phone"]);
        mer("title", &["book"]);
        mer("index", &["book"]);
        mer("paragraph", &["page"]);
        mer("sentence", &["paragraph"]);
        mer("line", &["page"]);
        // Clothing parts
        mer("sleeve", &["shirt", "coat"]);
        mer("collar", &["shirt"]);
        mer("pocket", &["shirt", "pants"]);
        mer("zipper", &["jacket"]);
        mer("lace", &["shoe"]);
        mer("sole", &["shoe"]);
        mer("cuff", &["shirt"]);
        // Instrument parts
        mer("string", &["guitar", "violin"]);
        mer("fret", &["guitar"]);
        mer("drumstick", &["drum"]);
    }

    /// Properties of CATEGORIES, so everything beneath them inherits.
    ///
    /// Stated as high in the taxonomy as each property is true, which is the
    /// whole point: "warm-blooded" is recorded once of mammal and answers the
    /// question for all 41 mammals under it, including ones taught at runtime
    /// ("gizmo is a dog" → gizmo is warm-blooded). Stating it of dog instead
    /// would be a fact table, not an inheritance hierarchy.
    ///
    /// Only properties that hold of EVERY member belong here — that is what
    /// makes the inheritance sound. "Can fly" is therefore NOT a property of
    /// bird (penguins), and "has fur" is not one of mammal (whales, humans).
    fn load_properties(&mut self) {
        let mut prop = |w: &str, list: &[&str]| {
            self.properties
                .entry(w.to_string())
                .or_default()
                .extend(list.iter().map(|s| s.to_string()));
        };
        // Life. Every entry is an ADJECTIVE, so that a caller can splice it
        // straight into "a dog is ___" — a mix of adjectives and verb phrases
        // ("bears live young") reads as broken English the moment anything tries
        // to list them. Categories are left out too: a dog being a vertebrate is
        // already in the hypernym table, and asserting it twice, as a property as
        // well, gives explanations two different ways to say the same thing.
        prop("organism", &["alive", "mortal"]);
        prop("animal", &["animate", "mobile", "sentient"]);
        prop("plant", &["rooted", "immobile", "photosynthetic"]);
        prop("mammal", &["warm-blooded", "live-bearing", "air-breathing"]);
        prop("bird", &["warm-blooded", "feathered", "egg-laying"]);
        prop("fish", &["cold-blooded", "aquatic", "gilled"]);
        prop("reptile", &["cold-blooded", "scaly", "egg-laying"]);
        prop("amphibian", &["cold-blooded"]);
        prop("insect", &["cold-blooded", "six-legged"]);
        prop("arachnid", &["cold-blooded", "eight-legged"]);
        prop("human", &["intelligent", "bipedal", "language-using"]);
        // Made things
        prop("artifact", &["man-made", "inanimate", "lifeless"]);
        prop("vehicle", &["mobile", "man-made"]);
        prop("tool", &["man-made", "handheld"]);
        prop("weapon", &["man-made", "dangerous"]);
        prop("building", &["man-made", "immobile"]);
        prop("machine", &["man-made", "powered"]);
        // Stuff
        prop("substance", &["inanimate", "lifeless"]);
        prop("food", &["edible"]);
        prop("metal", &["solid", "conductive", "opaque"]);
        prop("beverage", &["liquid", "drinkable"]);
        // Abstract
        prop("emotion", &["abstract", "felt"]);
        prop("color", &["abstract", "visible"]);
        prop("shape", &["abstract"]);
    }

    /// Properties stated directly of this concept (no inheritance; walking the
    /// hierarchy is the reasoner's job — see `reasoning::Reasoner::properties`).
    pub fn get_properties(&self, word: &str) -> Vec<String> {
        self.properties.get(word).cloned().unwrap_or_default()
    }

    /// Groups whose members are MUTUALLY EXCLUSIVE: nothing is two of them.
    ///
    /// This is the only way the reasoner can ever answer No to a taxonomic
    /// question, and it is DECLARED rather than derived, because deriving it
    /// from graph shape is unsound here. A probe of the taxonomy's own shape
    /// settled that: the 41 children of `mammal` are exclusive (nothing is both
    /// a dog and a cat), but the 31 children of `person` are ROLES and are not
    /// (an actor may well be a baker). Both look identical to any rule phrased
    /// over siblings, so sibling exclusivity would manufacture confident false
    /// answers about people. See `partition_parents` for the sibling-level
    /// declaration and `tests/reasoning.rs` for the consistency check that keeps
    /// these lists honest.
    pub fn exclusive_groups(&self) -> &'static [&'static [&'static str]] {
        &[
            // A living thing is not a made thing.
            &["organism", "artifact"],
            &["animal", "plant"],
            // The vertebrate classes.
            &["mammal", "bird", "fish", "reptile", "amphibian"],
            &["vertebrate", "invertebrate"],
            &["insect", "arachnid", "crustacean", "mollusk"],
            // Concrete vs abstract.
            &["artifact", "emotion"],
            &["organism", "emotion"],
            // Not derivable from the hierarchy: both are filed under person, and
            // person's children are otherwise roles, which are NOT exclusive.
            &["man", "woman"],
        ]
    }

    /// Are `a` and `b` mutually exclusive — is nothing both? Returns the
    /// WITNESSING pair, so a caller can say why rather than just refusing.
    ///
    /// `up` supplies each concept's ancestors INCLUDING ITSELF, and is a parameter
    /// rather than a method because there are two ancestor sources: this table
    /// alone, and `concepts::ConceptGraph`, whose ancestors also include facts
    /// taught at runtime. The RULE has to be identical either way — it is what
    /// licenses a rejection, and this repo has already been bitten by two copies
    /// of one rule drifting apart (see the note on resolve_like_validator in
    /// prose_scan.rs) — so it lives here once and both callers pass their own
    /// ancestors in.
    ///
    /// Recorded subsumption and synonymy always win: if one IS the other, or they
    /// mean the same thing, no declaration may overrule it. Witness pairs are
    /// likewise filtered so neither side subsumes the other, which is what stops
    /// "a dog is not a vertebrate" falling out of dog being filed under both
    /// mammal and animal.
    pub fn exclusive_witness<F>(&self, a: &str, b: &str, up: F) -> Option<(String, String)>
    where
        F: Fn(&str) -> Vec<String>,
    {
        let (a, b) = (a.trim().to_lowercase(), b.trim().to_lowercase());
        let (up_a, up_b) = (up(&a), up(&b));
        if a == b || up_a.contains(&b) || up_b.contains(&a) {
            return None;
        }
        if self.get_synonyms(&a).contains(&b) || self.get_synonyms(&b).contains(&a) {
            return None;
        }
        let subsumes = |x: &str, y: &str| x == y || up(x).contains(&y.to_string());

        let mut groups: Vec<Vec<String>> = self
            .exclusive_groups()
            .iter()
            .map(|g| g.iter().map(|s| s.to_lowercase()).collect())
            .collect();
        for parent in self.partition_parents() {
            let kids = self.get_hyponyms(parent);
            if kids.len() > 1 {
                groups.push(kids);
            }
        }

        for group in &groups {
            let mine: Vec<&String> = group.iter().filter(|m| up_a.contains(m)).collect();
            let theirs: Vec<&String> = group.iter().filter(|m| up_b.contains(m)).collect();
            for x in &mine {
                for y in &theirs {
                    if x != y && !subsumes(x, y) && !subsumes(y, x) {
                        return Some(((*x).clone(), (*y).clone()));
                    }
                }
            }
        }
        None
    }

    /// `exclusive_witness` using this table's own hierarchy — for callers that
    /// have no concept graph to hand.
    pub fn disjoint(&self, a: &str, b: &str) -> Option<(String, String)> {
        self.exclusive_witness(a, b, |c| {
            let mut up = vec![c.to_string()];
            up.extend(self.get_all_hypernyms(c));
            up
        })
    }

    /// Categories whose recorded children are mutually exclusive KINDS, so that
    /// two different ones settle a question in the negative ("a whale is not a
    /// fish"). Deliberately excludes `person`/`human`, whose children are roles.
    pub fn partition_parents(&self) -> &'static [&'static str] {
        &[
            "animal", "mammal", "bird", "fish", "reptile", "insect",
            "vehicle", "furniture", "tool", "instrument", "weapon",
            "fruit", "vegetable", "tree", "flower", "color", "shape",
            "metal", "season", "month", "day",
        ]
    }

    pub fn get_synonyms(&self, word: &str) -> Vec<String> {
        self.synonyms.get(word).cloned().unwrap_or_default()
    }
    
    pub fn get_antonyms(&self, word: &str) -> Vec<String> {
        self.antonyms.get(word).cloned().unwrap_or_default()
    }
    
    pub fn get_hypernyms(&self, word: &str) -> Vec<String> {
        self.hypernyms.get(word).cloned().unwrap_or_default()
    }

    /// Every concept the taxonomy mentions: each word with a hypernym, plus
    /// every category named as one. Sorted, so callers that census the taxonomy
    /// (see concepts::ConceptGraph) get a stable order.
    pub fn concepts(&self) -> Vec<String> {
        let mut out: std::collections::BTreeSet<String> = Default::default();
        for (w, parents) in &self.hypernyms {
            out.insert(w.clone());
            out.extend(parents.iter().cloned());
        }
        out.into_iter().collect()
    }

    /// Hyponyms: the more specific terms under `word` (e.g. "animal" → dog, cat).
    /// Derived by reversing the hypernym table, so it stays consistent with it.
    pub fn get_hyponyms(&self, word: &str) -> Vec<String> {
        let mut out: Vec<String> = self
            .hypernyms
            .iter()
            .filter(|(_, parents)| parents.iter().any(|p| p == word))
            .map(|(w, _)| w.clone())
            .collect();
        out.sort();
        out
    }

    /// All ancestors of `word`, following hypernym links transitively
    /// (breadth-first, de-duplicated, nearest-first). E.g. "monkey" → primate,
    /// mammal, animal, organism. This is the transitive closure the single-level
    /// `get_hypernyms` can't give you, and the basis for `is_a`.
    pub fn get_all_hypernyms(&self, word: &str) -> Vec<String> {
        use std::collections::VecDeque;
        let mut out: Vec<String> = Vec::new();
        let mut queue: VecDeque<String> = self
            .hypernyms
            .get(word)
            .into_iter()
            .flatten()
            .cloned()
            .collect();
        while let Some(w) = queue.pop_front() {
            if out.iter().any(|x| x == &w) {
                continue; // already recorded; also breaks any accidental cycle
            }
            out.push(w.clone());
            if let Some(parents) = self.hypernyms.get(&w) {
                queue.extend(parents.iter().cloned());
            }
        }
        out
    }

    /// Taxonomic "is-a": true if `category` is `word` itself or any of its
    /// (transitive) hypernyms. So `is_a("sparrow", "animal")` is true.
    pub fn is_a(&self, word: &str, category: &str) -> bool {
        word == category || self.get_all_hypernyms(word).iter().any(|a| a == category)
    }

    /// The lowest (most specific) hypernym shared by `a` and `b`, or None if they
    /// have no common ancestor. A cheap semantic-relatedness signal: "dog"/"cat"
    /// → "mammal", "dog"/"eagle" → "animal", "dog"/"car" → None.
    pub fn lowest_common_hypernym(&self, a: &str, b: &str) -> Option<String> {
        let mut chain_a = vec![a.to_string()];
        chain_a.extend(self.get_all_hypernyms(a));
        let mut anc_b = vec![b.to_string()];
        anc_b.extend(self.get_all_hypernyms(b));
        chain_a.into_iter().find(|x| anc_b.contains(x))
    }

    /// Every ancestor of `word` (and `word` itself) with the number of hops to
    /// reach it, by SHORTEST path. The taxonomy is a DAG — "dog" has both
    /// "mammal" and "animal" as direct parents — so a node can be reachable by
    /// several routes and only the shortest is meaningful.
    fn ancestor_hops(&self, word: &str) -> std::collections::HashMap<String, usize> {
        use std::collections::{HashMap, VecDeque};
        let mut hops: HashMap<String, usize> = HashMap::new();
        let mut queue: VecDeque<(String, usize)> = VecDeque::new();
        hops.insert(word.to_string(), 0);
        queue.push_back((word.to_string(), 0));
        while let Some((w, d)) = queue.pop_front() {
            if let Some(parents) = self.hypernyms.get(&w) {
                for p in parents {
                    if !hops.contains_key(p) {
                        hops.insert(p.clone(), d + 1);
                        queue.push_back((p.clone(), d + 1));
                    }
                }
            }
        }
        hops
    }

    /// How far `word` sits below the top of the taxonomy: the LONGEST chain of
    /// hypernyms above it. Used as the "specificity" term in [`similarity`] —
    /// a deep concept says more than a shallow one.
    ///
    /// Longest, not shortest, because the taxonomy carries redundant edges:
    /// "dog" lists both "mammal" AND "animal" as direct parents, so a
    /// shortest-path walk takes the shortcut and reports dog at the same depth
    /// as mammal — collapsing exactly the information Wu-Palmer needs.
    ///
    /// `None` when the word is not in the taxonomy at all, which callers must
    /// distinguish from "depth 0": an unknown word is not a root concept, it is
    /// simply unjudgeable.
    pub fn depth(&self, word: &str) -> Option<usize> {
        if !self.hypernyms.contains_key(word) && self.get_hyponyms(word).is_empty() {
            return None;
        }
        Some(self.longest_depth(word, &mut Vec::new()))
    }

    /// Longest hypernym chain above `word`. `seen` breaks the cycles the data
    /// is not supposed to contain but must not hang on.
    fn longest_depth(&self, word: &str, seen: &mut Vec<String>) -> usize {
        if seen.iter().any(|w| w == word) {
            return 0;
        }
        let Some(parents) = self.hypernyms.get(word) else {
            return 0;
        };
        if parents.is_empty() {
            return 0;
        }
        seen.push(word.to_string());
        let d = parents
            .iter()
            .map(|p| 1 + self.longest_depth(p, seen))
            .max()
            .unwrap_or(0);
        seen.pop();
        d
    }

    /// Hops from `a` up to their lowest common ancestor and back down to `b`.
    /// 0 means the same concept; `None` means no shared ancestor, so they are
    /// not comparable rather than infinitely far apart.
    ///
    /// "dog"/"cat" -> 2 (both via mammal); "dog"/"salmon" -> 2 (both via
    /// animal, which sits one level higher); note that EQUAL distances here do
    /// not mean equal similarity — see [`similarity`], which weights by how
    /// specific the shared ancestor is.
    pub fn taxonomic_distance(&self, a: &str, b: &str) -> Option<usize> {
        let ha = self.ancestor_hops(a);
        let hb = self.ancestor_hops(b);
        ha.iter()
            .filter_map(|(anc, da)| hb.get(anc).map(|db| da + db))
            .min()
    }

    /// Graded taxonomic similarity in `0.0..=1.0`, with the shared ancestor that
    /// justifies it — the reasoning layer never states a conclusion it cannot
    /// derive, and a bare number is not a derivation.
    ///
    /// This is Wu-Palmer: `2 * depth(LCA) / (depth(a) + depth(b))`. Distance
    /// alone is not enough, because two concepts can be equally far apart while
    /// sharing an ancestor of very different specificity — sharing "dog" says
    /// far more than sharing "organism". Weighting by the ancestor's depth is
    /// what makes a puppy nearer a dog than a whale.
    ///
    /// The outer `None` means at least one word is OUTSIDE the taxonomy —
    /// unjudgeable. The inner `None` means both are known but share no ancestor
    /// at all ("car" and "dog" sit under different roots), which scores 0.0.
    /// The two are different answers and callers must not conflate them.
    pub fn similarity(&self, a: &str, b: &str) -> Option<(f64, Option<String>)> {
        let (da, db) = (self.depth(a)?, self.depth(b)?);
        if a == b {
            return Some((1.0, Some(a.to_string())));
        }
        let ha = self.ancestor_hops(a);
        let hb = self.ancestor_hops(b);
        // Among the shared ancestors take the DEEPEST — the most specific thing
        // that can be said about both.
        let lca = ha
            .keys()
            .filter(|anc| hb.contains_key(*anc))
            .filter_map(|anc| self.depth(anc).map(|d| (d, anc.clone())))
            .max_by_key(|(d, _)| *d);
        let Some((dl, lca)) = lca else {
            return Some((0.0, None)); // known, but nothing in common
        };
        let denom = (da + db) as f64;
        if denom == 0.0 {
            return Some((1.0, Some(lca)));
        }
        Some(((2.0 * dl as f64) / denom, Some(lca)))
    }

    /// Of `b` and `c`, which is taxonomically nearer to `a`? Returns the nearer
    /// word with both scores, or `None` when they tie or cannot be compared —
    /// a tie is a real answer here and must not be reported as a preference.
    ///
    /// Ties are common and usually mean the taxonomy is too FLAT at that point
    /// rather than that the concepts are equally alike: every mammal is a direct
    /// child of "mammal", so dog/wolf and dog/whale score identically until an
    /// intermediate level exists to separate them.
    pub fn closer_of(&self, a: &str, b: &str, c: &str) -> Option<(String, f64, f64)> {
        let (sb, _) = self.similarity(a, b)?;
        let (sc, _) = self.similarity(a, c)?;
        if (sb - sc).abs() < f64::EPSILON {
            return None;
        }
        Some(if sb > sc {
            (b.to_string(), sb, sc)
        } else {
            (c.to_string(), sc, sb)
        })
    }

    /// Meronyms read as "what `word` is a part of" (its holonyms), e.g.
    /// "wheel" → car, bicycle. Empty when the word has no recorded part relation.
    pub fn get_parts_of(&self, word: &str) -> Vec<String> {
        self.meronyms.get(word).cloned().unwrap_or_default()
    }

    /// The reverse: the constituent parts of `word` (e.g. "car" → wheel, engine,
    /// door). Derived by reversing the meronym table.
    pub fn get_parts(&self, word: &str) -> Vec<String> {
        let mut out: Vec<String> = self
            .meronyms
            .iter()
            .filter(|(_, wholes)| wholes.iter().any(|h| h == word))
            .map(|(w, _)| w.clone())
            .collect();
        out.sort();
        out
    }

    pub fn get_semantic_field(&self, word: &str) -> Option<SemanticField> {
        let field = get_semantic_field(word);
        if matches!(field, SemanticField::Unknown) {
            None
        } else {
            Some(field)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The reverse edges `symmetrize` adds were appended in HashMap order, so
    /// a word's synonym list changed from run to run ("dark, sad" one run,
    /// "sad, dark" the next), and with it every definition Lexi exports.
    /// Two tables built in one process are seeded differently.
    #[test]
    fn symmetrized_lists_do_not_depend_on_hash_order() {
        let (a, b) = (WordNet::new(), WordNet::new());
        let mut words: Vec<&String> = a.synonyms.keys().chain(a.antonyms.keys()).collect();
        words.sort();
        for w in words {
            assert_eq!(a.get_synonyms(w), b.get_synonyms(w), "synonyms of {w}");
            assert_eq!(a.get_antonyms(w), b.get_antonyms(w), "antonyms of {w}");
        }
    }

    #[test]
    fn synonyms_and_antonyms_resolve() {
        let wn = WordNet::new();
        assert!(wn.get_synonyms("angry").contains(&"furious".to_string()));
        assert!(wn.get_antonyms("clean").contains(&"dirty".to_string()));
    }

    #[test]
    fn hyponyms_reverse_hypernyms() {
        let wn = WordNet::new();
        // "animal" is a hypernym of dog, cat, ... so they appear as hyponyms.
        let kinds = wn.get_hyponyms("animal");
        assert!(kinds.contains(&"dog".to_string()));
        assert!(kinds.contains(&"eagle".to_string()));
    }

    #[test]
    fn meronyms_run_both_directions() {
        let wn = WordNet::new();
        // A wheel is part of a car...
        assert!(wn.get_parts_of("wheel").contains(&"car".to_string()));
        // ...and a car has a wheel and an engine among its parts.
        let parts = wn.get_parts("car");
        assert!(parts.contains(&"wheel".to_string()));
        assert!(parts.contains(&"engine".to_string()));
    }

    #[test]
    fn expanded_hypernyms_and_chains() {
        let wn = WordNet::new();
        // Intermediate categories chain up to the top level.
        assert_eq!(wn.get_hypernyms("monkey"), vec!["primate", "mammal", "animal"]);
        assert_eq!(wn.get_hypernyms("spider"), vec!["arachnid", "animal"]);
        // New members surface as hyponyms of their (new) intermediate categories.
        assert!(wn.get_hyponyms("primate").contains(&"gorilla".to_string()));
        assert!(wn.get_hyponyms("instrument").contains(&"violin".to_string()));
        assert!(wn.get_hyponyms("clothing").contains(&"jacket".to_string()));
    }

    #[test]
    fn expanded_meronyms_both_directions() {
        let wn = WordNet::new();
        assert!(wn.get_parts_of("feather").contains(&"bird".to_string()));
        // A bird's recorded parts include the new ones.
        let bird_parts = wn.get_parts("bird");
        assert!(bird_parts.contains(&"beak".to_string()));
        assert!(bird_parts.contains(&"wing".to_string()));
    }

    #[test]
    fn transitive_hypernyms_reach_root() {
        let wn = WordNet::new();
        let anc = wn.get_all_hypernyms("monkey");
        // primate (direct) all the way up to organism (root).
        assert!(anc.contains(&"primate".to_string()));
        assert!(anc.contains(&"mammal".to_string()));
        assert!(anc.contains(&"animal".to_string()));
        assert!(anc.contains(&"organism".to_string()));
        // Nearest-first ordering: primate precedes organism.
        let i_primate = anc.iter().position(|x| x == "primate").unwrap();
        let i_org = anc.iter().position(|x| x == "organism").unwrap();
        assert!(i_primate < i_org);
    }

    #[test]
    fn is_a_walks_the_taxonomy() {
        let wn = WordNet::new();
        assert!(wn.is_a("sparrow", "animal"));
        assert!(wn.is_a("sparrow", "organism"));
        assert!(wn.is_a("sparrow", "bird"));
        assert!(wn.is_a("sparrow", "sparrow")); // reflexive
        assert!(!wn.is_a("sparrow", "plant"));
        assert!(wn.is_a("guitar", "artifact"));
    }

    #[test]
    fn lowest_common_hypernym_signals_relatedness() {
        let wn = WordNet::new();
        assert_eq!(wn.lowest_common_hypernym("dog", "cat"), Some("mammal".to_string()));
        assert_eq!(wn.lowest_common_hypernym("dog", "eagle"), Some("animal".to_string()));
        assert_eq!(wn.lowest_common_hypernym("dog", "car"), None);
    }

    #[test]
    fn abstract_domain_taxonomies() {
        let wn = WordNet::new();
        assert!(wn.is_a("gold", "metal"));
        assert!(wn.is_a("gold", "substance"));
        assert!(wn.is_a("soccer", "sport"));
        assert!(wn.is_a("joy", "emotion"));
        assert!(wn.get_hyponyms("color").contains(&"red".to_string()));
        // The march homograph kept its verb sense, not a month sense.
        assert!(wn.get_hypernyms("march").contains(&"walk".to_string()));
        assert!(wn.get_hypernyms("march").iter().all(|h| h != "month"));
    }
}