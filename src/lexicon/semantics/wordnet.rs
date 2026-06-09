// src/lexicon/semantics/wordnet.rs - WordNet-like relationships

use super::semantic_fields::{SemanticField, get_semantic_field};
use std::collections::HashMap;

pub struct WordNet {
    synonyms: HashMap<String, Vec<String>>,
    antonyms: HashMap<String, Vec<String>>,
    hypernyms: HashMap<String, Vec<String>>,
}

impl WordNet {
    pub fn new() -> Self {
        let mut wn = Self {
            synonyms: HashMap::new(),
            antonyms: HashMap::new(),
            hypernyms: HashMap::new(),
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
        // Nouns
        syn("house", &["home", "dwelling", "residence"]);
        syn("idea", &["thought", "notion", "concept"]);
        syn("job", &["work", "occupation", "profession"]);
        syn("problem", &["issue", "difficulty", "trouble"]);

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

        let mut hyp = |w: &str, list: &[&str]| {
            self.hypernyms.insert(w.to_string(), list.iter().map(|s| s.to_string()).collect());
        };
        // Animals → mammal/bird/fish/reptile → animal
        hyp("dog", &["mammal", "animal"]);
        hyp("cat", &["mammal", "animal"]);
        hyp("horse", &["mammal", "animal"]);
        hyp("lion", &["mammal", "animal"]);
        hyp("bird", &["animal"]);
        hyp("eagle", &["bird", "animal"]);
        hyp("salmon", &["fish", "animal"]);
        hyp("snake", &["reptile", "animal"]);
        // Vehicles
        hyp("car", &["vehicle"]);
        hyp("truck", &["vehicle"]);
        hyp("bus", &["vehicle"]);
        hyp("bicycle", &["vehicle"]);
        // Food / plants
        hyp("apple", &["fruit", "food"]);
        hyp("banana", &["fruit", "food"]);
        hyp("carrot", &["vegetable", "food"]);
        hyp("oak", &["tree", "plant"]);
        hyp("rose", &["flower", "plant"]);
        // People
        hyp("teacher", &["person", "human"]);
        hyp("doctor", &["person", "human"]);
        // Verbs
        hyp("run", &["move"]);
        hyp("walk", &["move"]);
        hyp("sprint", &["run", "move"]);
        hyp("whisper", &["speak", "communicate"]);
        hyp("shout", &["speak", "communicate"]);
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
    
    pub fn get_semantic_field(&self, word: &str) -> Option<SemanticField> {
        let field = get_semantic_field(word);
        if matches!(field, SemanticField::Unknown) {
            None
        } else {
            Some(field)
        }
    }
}