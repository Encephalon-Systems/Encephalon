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
}

impl WordNet {
    pub fn new() -> Self {
        let mut wn = Self {
            synonyms: HashMap::new(),
            antonyms: HashMap::new(),
            hypernyms: HashMap::new(),
            meronyms: HashMap::new(),
        };
        wn.load_basic_relations();
        wn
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
        syn("car", &["automobile", "vehicle", "motorcar", "auto"]);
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

        let mut hyp = |w: &str, list: &[&str]| {
            self.hypernyms.insert(w.to_string(), list.iter().map(|s| s.to_string()).collect());
        };
        // Animals → mammal/bird/fish/reptile/insect → animal
        hyp("dog", &["mammal", "animal"]);
        hyp("cat", &["mammal", "animal"]);
        hyp("horse", &["mammal", "animal"]);
        hyp("lion", &["mammal", "animal"]);
        hyp("tiger", &["mammal", "animal"]);
        hyp("elephant", &["mammal", "animal"]);
        hyp("wolf", &["mammal", "animal"]);
        hyp("bear", &["mammal", "animal"]);
        hyp("whale", &["mammal", "animal"]);
        hyp("dolphin", &["mammal", "animal"]);
        hyp("bird", &["animal"]);
        hyp("eagle", &["bird", "animal"]);
        hyp("owl", &["bird", "animal"]);
        hyp("sparrow", &["bird", "animal"]);
        hyp("penguin", &["bird", "animal"]);
        hyp("duck", &["bird", "animal"]);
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
}