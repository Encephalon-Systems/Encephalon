// lexicon/multi_def_speech.rs - Words with multiple parts of speech
//
// Disambiguation strategy:
//   1. After a determiner/possessive/adjective → prefer noun
//   2. After a subject pronoun → prefer verb
//   3. Before a noun → prefer adjective
//   4. Before a verb → prefer pronoun subject or noun subject
//   5. After a preposition → prefer noun or object pronoun
//   6. After "to" → prefer verb base
//   7. Otherwise → use default (first in the types list)
//
// ML Preparation: This file provides feature extraction for future ML integration

use once_cell::sync::Lazy;
use super::{Lexicon, WordType};

#[derive(Debug, Clone)]
pub struct WordSense {
    pub part_of_speech: WordType,
    pub synonyms: Vec<String>,
    pub antonyms: Vec<String>,
    pub definition: Option<String>,
}

#[derive(Debug, Clone)]
pub struct MultiDefWord {
    pub word: &'static str,
    pub types: Vec<WordType>,
    pub default: WordType,
    pub frequency_rank: Option<u32>,      // Frequency in English (1-5000)
    pub ambiguity_score: f32,              // 0-1 (how ambiguous)
    pub semantic_field: Option<SemanticField>,
    pub register: Option<Register>,
    pub senses: Vec<WordSense>,            // NEW: Multiple senses with synonyms/antonyms
}

#[derive(Debug, Clone, PartialEq)]
pub enum SemanticField {
    Medical,
    Legal,
    Technical,
    Academic,
    Business,
    Emotional,
    Spatial,
    Temporal,
    Quantitative,
    Qualitative,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Register {
    Formal,
    Informal,
    Slang,
    Technical,
    Literary,
    Colloquial,
}

impl MultiDefWord {
    pub fn new(word: &'static str, types: Vec<WordType>) -> Self {
        let default = types[0].clone();
        let ambiguity_score = calculate_ambiguity(&types);
        MultiDefWord { 
            word, 
            types, 
            default,
            frequency_rank: None,
            ambiguity_score,
            semantic_field: None,
            register: None,
            senses: Vec::new(),
        }
    }
    
    pub fn with_frequency(mut self, rank: u32) -> Self {
        self.frequency_rank = Some(rank);
        self
    }
    
    pub fn with_semantic_field(mut self, field: SemanticField) -> Self {
        self.semantic_field = Some(field);
        self
    }
    
    pub fn with_register(mut self, reg: Register) -> Self {
        self.register = Some(reg);
        self
    }
    
    /// Add a sense with synonyms and antonyms
    pub fn with_sense(mut self, part_of_speech: WordType, synonyms: Vec<&str>, antonyms: Vec<&str>) -> Self {
        self.senses.push(WordSense {
            part_of_speech,
            synonyms: synonyms.into_iter().map(String::from).collect(),
            antonyms: antonyms.into_iter().map(String::from).collect(),
            definition: None,
        });
        self
    }
    
    /// Add a sense with definition, synonyms, and antonyms
    pub fn with_sense_full(mut self, part_of_speech: WordType, definition: &str, synonyms: Vec<&str>, antonyms: Vec<&str>) -> Self {
        self.senses.push(WordSense {
            part_of_speech,
            synonyms: synonyms.into_iter().map(String::from).collect(),
            antonyms: antonyms.into_iter().map(String::from).collect(),
            definition: Some(definition.to_string()),
        });
        self
    }
}

fn calculate_ambiguity(types: &[WordType]) -> f32 {
    match types.len() {
        1 => 0.0,
        2 => 0.33,
        3 => 0.66,
        _ => 1.0,
    }
}

pub static MULTI_DEF_WORDS: Lazy<Vec<MultiDefWord>> = Lazy::new(|| vec![
    // =====================================================
    // QUESTION WORDS (WH- WORDS)
    // =====================================================
    
    MultiDefWord::new("where", vec![
        WordType::QuestionWord, WordType::Adverb, WordType::Conjunction,
    ]).with_frequency(120).with_semantic_field(SemanticField::Spatial),

    MultiDefWord::new("when", vec![
        WordType::QuestionWord, WordType::Adverb, WordType::Conjunction,
    ]).with_frequency(95).with_semantic_field(SemanticField::Temporal),

    MultiDefWord::new("why", vec![
        WordType::QuestionWord, WordType::Adverb, WordType::Conjunction,
    ]).with_frequency(88).with_semantic_field(SemanticField::Qualitative),

    MultiDefWord::new("how", vec![
        WordType::QuestionWord, WordType::Adverb, WordType::Conjunction,
    ]).with_frequency(150).with_semantic_field(SemanticField::Qualitative),

    MultiDefWord::new("what", vec![
        WordType::QuestionWord, WordType::Determiner, WordType::PronounSubj,
    ]).with_frequency(200).with_semantic_field(SemanticField::Quantitative),

    MultiDefWord::new("which", vec![
        WordType::QuestionWord, WordType::Determiner, WordType::PronounSubj,
    ]).with_frequency(75),

    MultiDefWord::new("who", vec![
        WordType::QuestionWord, WordType::PronounSubj, WordType::Determiner,
    ]).with_frequency(130),

    MultiDefWord::new("whom", vec![
        WordType::QuestionWord, WordType::PronounObj, WordType::Determiner,
    ]).with_frequency(25).with_register(Register::Formal),

    MultiDefWord::new("whose", vec![
        WordType::QuestionWord, WordType::Determiner,
    ]).with_frequency(30),

    // =====================================================
    // POSSESSIVE DETERMINERS / PRONOUNS
    // =====================================================
    MultiDefWord::new("my", vec![WordType::Determiner, WordType::PronounSubj]).with_frequency(500),
    MultiDefWord::new("your", vec![WordType::Determiner, WordType::PronounSubj]).with_frequency(450),
    MultiDefWord::new("his", vec![WordType::Determiner, WordType::PronounSubj, WordType::PronounSg3]).with_frequency(400),
    MultiDefWord::new("her", vec![WordType::Determiner, WordType::PronounObj, WordType::PronounSg3]).with_frequency(380),
    MultiDefWord::new("its", vec![WordType::Determiner, WordType::PronounSg3]).with_frequency(200),
    MultiDefWord::new("our", vec![WordType::Determiner, WordType::PronounSubj]).with_frequency(180),
    MultiDefWord::new("their", vec![WordType::Determiner, WordType::PronounSubj]).with_frequency(220),

    // =====================================================
    // DEMONSTRATIVES / RELATIVE PRONOUNS
    // =====================================================
    MultiDefWord::new("that", vec![
        WordType::Determiner, WordType::PronounSubj, WordType::Conjunction, WordType::PronounObj,
    ]).with_frequency(800),

    MultiDefWord::new("this", vec![WordType::Determiner, WordType::PronounSubj]).with_frequency(600),
    MultiDefWord::new("these", vec![WordType::Determiner, WordType::PronounSubj]).with_frequency(150),
    MultiDefWord::new("those", vec![WordType::Determiner, WordType::PronounSubj]).with_frequency(160),

    // =====================================================
    // NOUN / VERB pairs (with synonyms/antonyms)
    // =====================================================
    MultiDefWord::new("run", vec![WordType::VerbPl, WordType::NounSg])
        .with_frequency(300)
        .with_sense_full(WordType::VerbPl, "move quickly on foot", 
            vec!["sprint", "dash", "jog", "race", "hurry"], 
            vec!["walk", "stroll", "amble", "saunter"]),

    MultiDefWord::new("walk", vec![WordType::VerbPl, WordType::NounSg])
        .with_frequency(250)
        .with_sense_full(WordType::VerbPl, "move at a regular pace", 
            vec!["stroll", "amble", "saunter", "hike", "march"], 
            vec!["run", "sprint", "dash", "stand"]),

    MultiDefWord::new("talk", vec![WordType::VerbPl, WordType::NounSg])
        .with_frequency(280)
        .with_sense_full(WordType::VerbPl, "speak to someone", 
            vec!["speak", "chat", "converse", "discuss", "communicate"], 
            vec!["listen", "silence", "mum"]),

    MultiDefWord::new("work", vec![WordType::VerbPl, WordType::NounSg])
        .with_frequency(500)
        .with_semantic_field(SemanticField::Business)
        .with_sense_full(WordType::VerbPl, "engage in physical or mental activity", 
            vec!["labor", "toil", "operate", "function", "perform"], 
            vec!["rest", "relax", "idle", "loaf"]),

    MultiDefWord::new("help", vec![WordType::VerbPl, WordType::NounSg])
        .with_frequency(310)
        .with_sense_full(WordType::VerbPl, "assist someone", 
            vec!["assist", "aid", "support", "serve", "facilitate"], 
            vec!["hinder", "obstruct", "impede", "hamper"]),

    MultiDefWord::new("study", vec![WordType::VerbPl, WordType::NounSg])
        .with_frequency(160)
        .with_semantic_field(SemanticField::Academic)
        .with_sense_full(WordType::VerbPl, "apply oneself to learning", 
            vec!["learn", "examine", "analyze", "review", "research"], 
            vec!["ignore", "neglect", "overlook"]),

    // =====================================================
    // ADJECTIVE / NOUN pairs (with synonyms/antonyms)
    // =====================================================
    MultiDefWord::new("light", vec![WordType::NounSg, WordType::Adjective, WordType::VerbPl])
        .with_frequency(250)
        .with_sense_full(WordType::Adjective, "of little weight", 
            vec!["weightless", "feathery", "airy", "fluffy"], 
            vec!["heavy", "weighty", "massive", "ponderous"]),

    MultiDefWord::new("dark", vec![WordType::Adjective, WordType::NounSg])
        .with_frequency(120)
        .with_sense_full(WordType::Adjective, "with little or no light", 
            vec!["dim", "gloomy", "shadowy", "murky", "black"], 
            vec!["bright", "light", "illuminated", "sunny"]),

    MultiDefWord::new("cold", vec![WordType::Adjective, WordType::NounSg])
        .with_frequency(130)
        .with_sense_full(WordType::Adjective, "of low temperature", 
            vec!["chilly", "freezing", "icy", "frigid", "cool"], 
            vec!["hot", "warm", "heated", "boiling"]),

    MultiDefWord::new("hot", vec![WordType::Adjective, WordType::NounSg])
        .with_frequency(140)
        .with_sense_full(WordType::Adjective, "of high temperature", 
            vec!["warm", "heated", "boiling", "scorching", "burning"], 
            vec!["cold", "cool", "freezing", "icy"]),

    MultiDefWord::new("right", vec![WordType::Adjective, WordType::NounSg, WordType::Adverb])
        .with_frequency(350)
        .with_sense_full(WordType::Adjective, "correct or morally good", 
            vec!["correct", "proper", "accurate", "just", "fair"], 
            vec!["wrong", "incorrect", "improper", "unjust"]),

    MultiDefWord::new("wrong", vec![WordType::Adjective, WordType::NounSg])
        .with_frequency(150)
        .with_sense_full(WordType::Adjective, "not correct or true", 
            vec!["incorrect", "false", "erroneous", "mistaken", "untrue"], 
            vec!["right", "correct", "true", "accurate"]),

    MultiDefWord::new("good", vec![WordType::Adjective, WordType::NounSg])
        .with_frequency(500)
        .with_sense_full(WordType::Adjective, "of high quality or virtue", 
            vec!["excellent", "superior", "virtuous", "fine", "great"], 
            vec!["bad", "poor", "evil", "terrible", "awful"]),

    MultiDefWord::new("bad", vec![WordType::Adjective, WordType::NounSg])
        .with_frequency(450)
        .with_sense_full(WordType::Adjective, "of poor quality or evil", 
            vec!["poor", "terrible", "awful", "evil", "wicked"], 
            vec!["good", "excellent", "virtuous", "fine"]),

    MultiDefWord::new("happy", vec![WordType::Adjective])
        .with_frequency(200)
        .with_sense_full(WordType::Adjective, "feeling pleasure or joy", 
            vec!["joyful", "cheerful", "delighted", "pleased", "content"], 
            vec!["sad", "unhappy", "depressed", "miserable", "sorrowful"]),

    MultiDefWord::new("sad", vec![WordType::Adjective])
        .with_frequency(180)
        .with_sense_full(WordType::Adjective, "feeling sorrow or unhappiness", 
            vec!["unhappy", "sorrowful", "depressed", "gloomy", "miserable"], 
            vec!["happy", "joyful", "cheerful", "delighted"]),

    MultiDefWord::new("big", vec![WordType::Adjective])
        .with_frequency(220)
        .with_sense_full(WordType::Adjective, "of large size", 
            vec!["large", "huge", "enormous", "massive", "giant"], 
            vec!["small", "tiny", "little", "miniature"]),

    MultiDefWord::new("small", vec![WordType::Adjective])
        .with_frequency(210)
        .with_sense_full(WordType::Adjective, "of little size", 
            vec!["little", "tiny", "miniature", "petite", "compact"], 
            vec!["big", "large", "huge", "enormous", "massive"]),

    MultiDefWord::new("fast", vec![WordType::Adjective, WordType::Adverb])
        .with_frequency(140)
        .with_sense_full(WordType::Adjective, "moving quickly", 
            vec!["quick", "rapid", "swift", "speedy", "brisk"], 
            vec!["slow", "sluggish", "leisurely", "unhurried"]),

    MultiDefWord::new("slow", vec![WordType::Adjective, WordType::Adverb])
        .with_frequency(90)
        .with_sense_full(WordType::Adjective, "moving at low speed", 
            vec!["sluggish", "leisurely", "unhurried", "gradual", "gentle"], 
            vec!["fast", "quick", "rapid", "swift", "speedy"]),

    MultiDefWord::new("hard", vec![WordType::Adjective, WordType::Adverb])
        .with_frequency(200)
        .with_sense_full(WordType::Adjective, "difficult or firm", 
            vec!["difficult", "tough", "challenging", "firm", "solid"], 
            vec!["easy", "soft", "simple", "gentle"]),

    MultiDefWord::new("easy", vec![WordType::Adjective])
        .with_frequency(170)
        .with_sense_full(WordType::Adjective, "not difficult", 
            vec!["simple", "effortless", "facile", "straightforward"], 
            vec!["hard", "difficult", "challenging", "complex"]),

    // =====================================================
    // ADJECTIVE / ADVERB pairs (with synonyms)
    // =====================================================
    MultiDefWord::new("well", vec![WordType::Adverb, WordType::Adjective, WordType::NounSg])
        .with_frequency(400)
        .with_sense_full(WordType::Adverb, "in a good or satisfactory manner", 
            vec!["satisfactorily", "properly", "correctly", "adequately"], 
            vec!["badly", "poorly", "inadequately"]),

    MultiDefWord::new("quickly", vec![WordType::Adverb])
        .with_frequency(100)
        .with_sense_full(WordType::Adverb, "at a fast speed", 
            vec!["rapidly", "swiftly", "hastily", "speedily", "fast"], 
            vec!["slowly", "leisurely", "unhurriedly"]),

    MultiDefWord::new("slowly", vec![WordType::Adverb])
        .with_frequency(80)
        .with_sense_full(WordType::Adverb, "at a low speed", 
            vec!["sluggishly", "leisurely", "gradually", "unhurriedly"], 
            vec!["quickly", "rapidly", "swiftly", "fast"]),

    // =====================================================
    // MEDICAL DOMAIN (with synonyms)
    // =====================================================
    MultiDefWord::new("chronic", vec![WordType::Adjective, WordType::NounSg])
        .with_frequency(40)
        .with_semantic_field(SemanticField::Medical)
        .with_sense_full(WordType::Adjective, "persisting for a long time", 
            vec!["persistent", "long-term", "continuing", "lingering"], 
            vec!["acute", "temporary", "brief", "short-term"]),

    MultiDefWord::new("acute", vec![WordType::Adjective, WordType::NounSg])
        .with_frequency(35)
        .with_semantic_field(SemanticField::Medical)
        .with_sense_full(WordType::Adjective, "severe and sudden onset", 
            vec!["severe", "intense", "sharp", "sudden", "critical"], 
            vec!["chronic", "mild", "gradual", "lingering"]),

    // =====================================================
    // PREPOSITION / CONJUNCTION / ADVERB
    // =====================================================
    MultiDefWord::new("before", vec![WordType::Preposition, WordType::Conjunction, WordType::Adverb])
        .with_frequency(200)
        .with_sense_full(WordType::Preposition, "earlier in time", 
            vec!["prior to", "preceding", "earlier than"], 
            vec!["after", "following", "later than"]),

    MultiDefWord::new("after", vec![WordType::Preposition, WordType::Conjunction, WordType::Adverb])
        .with_frequency(180)
        .with_sense_full(WordType::Preposition, "later in time", 
            vec!["following", "subsequent to", "later than"], 
            vec!["before", "prior to", "earlier than"]),

    // =====================================================
    // COMMON SHORT WORDS (highly ambiguous)
    // =====================================================
    // No VerbPl sense: "to up the ante" is real but vanishingly rare, and the
    // verb reading mis-tagged the particle in "Wake up" (wake:NounSg up:VerbPl).
    MultiDefWord::new("up", vec![WordType::Adverb, WordType::Preposition, WordType::Adjective])
        .with_frequency(300),

    MultiDefWord::new("down", vec![WordType::Adverb, WordType::Preposition, WordType::Adjective, WordType::VerbPl])
        .with_frequency(250),

    MultiDefWord::new("in", vec![WordType::Preposition, WordType::Adverb, WordType::Adjective])
        .with_frequency(800),

    MultiDefWord::new("out", vec![WordType::Adverb, WordType::Preposition, WordType::Adjective])
        .with_frequency(400),

    MultiDefWord::new("on", vec![WordType::Preposition, WordType::Adverb, WordType::Adjective])
        .with_frequency(700),

    MultiDefWord::new("off", vec![WordType::Adverb, WordType::Preposition, WordType::Adjective])
        .with_frequency(250),

    // =====================================================
    // NOUN / VERB pairs — natural-world / social
    // =====================================================
    MultiDefWord::new("mother", vec![WordType::NounSg, WordType::VerbPl])
        .with_frequency(180)
        .with_sense_full(WordType::NounSg, "a female parent",
            vec!["parent", "mom", "mum", "matriarch"],
            vec!["father", "child"]),

    MultiDefWord::new("bark", vec![WordType::NounSg, WordType::VerbPl])
        .with_frequency(60)
        .with_sense_full(WordType::VerbPl, "make a short loud sound (dog) or strip outer layer",
            vec!["yelp", "yap", "cry", "shout"],
            vec!["whisper", "silence"]),

    // =====================================================
    // ADJECTIVE / NOUN pairs — social / legal
    // =====================================================
    MultiDefWord::new("criminal", vec![WordType::Adjective, WordType::NounSg])
        .with_frequency(70)
        .with_semantic_field(SemanticField::Legal)
        .with_sense_full(WordType::Adjective, "relating to crime",
            vec!["illegal", "unlawful", "felonious", "illicit"],
            vec!["lawful", "legal", "innocent"]),

    MultiDefWord::new("close", vec![WordType::Adjective, WordType::VerbPl, WordType::Adverb])
        .with_frequency(300)
        .with_sense_full(WordType::Adjective, "near in distance or relation",
            vec!["near", "nearby", "adjacent", "intimate"],
            vec!["far", "distant", "remote"]),

    MultiDefWord::new("best", vec![WordType::Adjective, WordType::NounSg, WordType::Adverb])
        .with_frequency(350)
        .with_sense_full(WordType::Adjective, "of the highest quality",
            vec!["finest", "greatest", "top", "optimal", "superior"],
            vec!["worst", "poorest", "inferior"]),

    MultiDefWord::new("enough", vec![WordType::Determiner, WordType::Adjective, WordType::Adverb])
        .with_frequency(200)
        .with_sense_full(WordType::Adverb, "to a sufficient degree",
            vec!["sufficiently", "adequately", "satisfactorily"],
            vec!["insufficiently", "inadequately"]),

    // =====================================================
    // MEDICAL DOMAIN — adjective with enriched entry
    // =====================================================
    MultiDefWord::new("medical", vec![WordType::Adjective, WordType::NounSg])
        .with_frequency(80)
        .with_semantic_field(SemanticField::Medical)
        .with_sense_full(WordType::Adjective, "relating to medicine or health",
            vec!["clinical", "therapeutic", "health", "pharmaceutical"],
            vec!["non-medical", "surgical"]),
]);

/// Word → entry index over `MULTI_DEF_WORDS`. The tagger consults the multi-def
/// table once per word (via `is_multi_def` + `disambiguate`), so the previous
/// `MULTI_DEF_WORDS.iter().find(...)` linear scans cost O(entries) per word.
/// Building this map once turns every lookup into O(1).
static MULTI_DEF_INDEX: Lazy<std::collections::HashMap<&'static str, &'static MultiDefWord>> =
    Lazy::new(|| MULTI_DEF_WORDS.iter().map(|e| (e.word, e)).collect());

/// O(1) lookup of a multi-def entry by word, replacing the linear scans.
fn lookup_multi_def(word: &str) -> Option<&'static MultiDefWord> {
    MULTI_DEF_INDEX.get(word).copied()
}

/// Get a feature vector for ML training for a specific word in context
pub fn get_feature_vector(
    word: &str,
    prev_word: Option<&str>,
    next_word: Option<&str>,
    lexicon: &Lexicon,
) -> Vec<f32> {
    let mut features = Vec::new();
    
    if let Some(entry) = lookup_multi_def(word) {
        // Feature 1: Ambiguity score (0-1)
        features.push(entry.ambiguity_score);
        
        // Feature 2: Frequency rank (normalized 0-1)
        features.push(entry.frequency_rank.map(|r| 1.0 - (r as f32 / 5000.0)).unwrap_or(0.5));
        
        // Feature 3: Number of possible types (normalized)
        features.push((entry.types.len() as f32) / 6.0);
        
        // Feature 4-13: One-hot for semantic field (if available)
        let field_features = match &entry.semantic_field {
            Some(SemanticField::Medical) => vec![1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0],
            Some(SemanticField::Legal) => vec![0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0],
            Some(SemanticField::Technical) => vec![0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0],
            Some(SemanticField::Academic) => vec![0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0],
            Some(SemanticField::Business) => vec![0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0],
            Some(SemanticField::Emotional) => vec![0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0],
            Some(SemanticField::Spatial) => vec![0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0],
            Some(SemanticField::Temporal) => vec![0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0],
            Some(SemanticField::Quantitative) => vec![0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0],
            Some(SemanticField::Qualitative) => vec![0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0],
            _ => vec![0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0],
        };
        features.extend(field_features);
        
        // Feature 14-16: Context indicators
        features.push(if let Some(prev) = prev_word {
            if lexicon.has_type(prev, &WordType::Determiner) { 1.0 } else { 0.0 }
        } else { 0.0 });
        
        features.push(if let Some(prev) = prev_word {
            if lexicon.has_type(prev, &WordType::PronounSubj) { 1.0 } else { 0.0 }
        } else { 0.0 });
        
        features.push(if let Some(next) = next_word {
            if lexicon.has_type(next, &WordType::NounSg) { 1.0 } else { 0.0 }
        } else { 0.0 });
    }
    
    features
}

/// Load all multi-definition words into the lexicon using each word's default type.
/// Call this LAST in load_all() so it doesn't get overwritten by other loaders.
pub fn load_multi_def_words(lexicon: &mut Lexicon) {
    for entry in MULTI_DEF_WORDS.iter() {
        lexicon.add_word_types(entry.word, entry.types.clone());
    }
    println!("✓ Loaded {} multi-definition words", MULTI_DEF_WORDS.len());
}

/// Get the full enriched entry for ML training
pub fn get_enriched_entry(word: &str) -> Option<&'static MultiDefWord> {
    lookup_multi_def(word)
}

/// Get synonyms for a word in a specific part of speech
pub fn get_synonyms(word: &str, part_of_speech: Option<&WordType>) -> Vec<String> {
    if let Some(entry) = lookup_multi_def(word) {
        for sense in &entry.senses {
            if let Some(pos) = part_of_speech {
                if &sense.part_of_speech == pos {
                    return sense.synonyms.clone();
                }
            } else {
                // Return first sense's synonyms
                if !sense.synonyms.is_empty() {
                    return sense.synonyms.clone();
                }
            }
        }
    }
    Vec::new()
}

/// Get antonyms for a word in a specific part of speech
pub fn get_antonyms(word: &str, part_of_speech: Option<&WordType>) -> Vec<String> {
    if let Some(entry) = lookup_multi_def(word) {
        for sense in &entry.senses {
            if let Some(pos) = part_of_speech {
                if &sense.part_of_speech == pos {
                    return sense.antonyms.clone();
                }
            } else {
                // Return first sense's antonyms
                if !sense.antonyms.is_empty() {
                    return sense.antonyms.clone();
                }
            }
        }
    }
    Vec::new()
}

/// Get all senses for a word
pub fn get_senses(word: &str) -> Vec<WordSense> {
    MULTI_DEF_WORDS
        .iter()
        .find(|e| e.word == word)
        .map(|e| e.senses.clone())
        .unwrap_or_default()
}

/// Context-sensitive disambiguation for a word known to be multi-definition.
/// Returns the most likely WordType given the surrounding words.
pub fn disambiguate(
    lexicon: &Lexicon,
    word: &str,
    prev_word: Option<&str>,
    next_word: Option<&str>,
) -> Option<WordType> {
    let entry = lookup_multi_def(word)?;

    // Special handling for "that" as a conjunction/relative pronoun
    if word == "that" {
        // If followed by a determiner + noun or pronoun + verb, likely a conjunction
        if let Some(next) = next_word {
            if lexicon.has_type(next, &WordType::Determiner) {
                return Some(WordType::Conjunction);
            }
            if lexicon.has_type(next, &WordType::PronounSubj) || 
               lexicon.has_type(next, &WordType::PronounSg3) {
                return Some(WordType::Conjunction);
            }
        }
        // Default for "that" as determiner when followed by a noun
        if let Some(next) = next_word {
            if lexicon.has_type(next, &WordType::NounSg) || 
               lexicon.has_type(next, &WordType::NounPl) {
                return Some(WordType::Determiner);
            }
        }
    }

    // Possessive/object homographs ("her", "his"): a possessive determiner is
    // always followed by a noun phrase, so it can never directly precede another
    // determiner. "I told her the truth" / "give her a book" → object pronoun.
    if entry.types.contains(&WordType::Determiner)
        && entry.types.contains(&WordType::PronounObj)
    {
        if let Some(next) = next_word {
            if lexicon.has_type(next, &WordType::Determiner) {
                return Some(WordType::PronounObj);
            }
        }
    }

    // =====================================================
    // SPECIAL HANDLING FOR WH- WORDS IN QUESTIONS
    // If the word is a QuestionWord and appears at the start of input,
    // or after nothing, prefer QuestionWord
    // =====================================================
    if entry.types.contains(&WordType::QuestionWord) {
        // At the beginning of a sentence (no previous word)
        if prev_word.is_none() {
            return Some(WordType::QuestionWord);
        }
        // After a preposition (for echo questions like "with who?")
        if let Some(prev) = prev_word {
            if lexicon.has_type(prev, &WordType::Preposition) {
                return Some(WordType::QuestionWord);
            }
        }
    }

    // Sentence-initial verb before a determiner/object pronoun → imperative.
    // "Close the door." / "Light the candle." A sentence-initial adjective or
    // noun is never directly followed by a determiner/object pronoun in a valid
    // clause, so the verb reading is unambiguous (cf. "Close friends are nice.").
    if prev_word.is_none() {
        if let Some(next) = next_word {
            if lexicon.has_type(next, &WordType::Determiner)
                || lexicon.has_type(next, &WordType::PronounObj)
            {
                if entry.types.contains(&WordType::VerbPl) {
                    return Some(WordType::VerbPl);
                }
                if entry.types.contains(&WordType::VerbBase) {
                    return Some(WordType::VerbBase);
                }
            }
        }
    }

    // Rule 0: After Auxiliary or VerbBase → prefer verb (base/plural form after modals).
    // e.g. "can run", "will go", "should stay" — the word is a verb, not a noun.
    if let Some(prev) = prev_word {
        if lexicon.has_type(prev, &WordType::Auxiliary)
            || lexicon.has_type(prev, &WordType::VerbBase)
        {
            if entry.types.contains(&WordType::VerbPl) {
                return Some(WordType::VerbPl);
            }
            if entry.types.contains(&WordType::VerbBase) {
                return Some(WordType::VerbBase);
            }
        }
    }

    // Rule 0b: After a copula → predicate adjective.
    // "the lamp is light", "the box is short": a word with an adjective sense
    // directly after a copular be-form is a predicate adjective, even when it
    // also has noun/verb senses (a predicate *nominal* carries a determiner, so
    // its noun head is never bare against the copula). VerbPast forms are
    // excluded so passives ("the cup is broken") keep their participle reading.
    // Only a word whose *primary* type is a content type (noun/adjective/verb)
    // qualifies — this excludes function words with a marginal adjective sense
    // ("no", "on": primarily adverb/preposition) that after a copula still head a
    // PP/NP ("is on the table", "is no use crying"). The following-noun-phrase
    // guard catches the remaining modifier cases; VerbPast is excluded so
    // passives keep their participle reading.
    if let Some(prev) = prev_word {
        let content_primary = entry.types.first().map(|t| matches!(t,
            WordType::NounSg | WordType::NounPl | WordType::Adjective
            | WordType::VerbBase | WordType::VerbPl | WordType::VerbSg)).unwrap_or(false);
        let next_starts_np = next_word.map_or(false, |nw| {
            lexicon.has_type(nw, &WordType::Determiner)
                || lexicon.has_type(nw, &WordType::NounSg)
                || lexicon.has_type(nw, &WordType::NounPl)
                || matches!(lexicon.get_type_dynamic(nw), WordType::NounSg | WordType::NounPl)
        });
        if matches!(lexicon.get_type_dynamic(prev), WordType::VerbBe)
            && content_primary
            && entry.types.contains(&WordType::Adjective)
            && !entry.types.contains(&WordType::VerbPast)
            && !next_starts_np
        {
            return Some(WordType::Adjective);
        }
    }

    // Rule 1: After a determiner → noun.
    // Guard: if the next word is itself a noun, this word is a pre-nominal adjective
    // ("a good teacher" — "good" is Adjective not NounSg; "a run" — "run" is NounSg).
    if let Some(prev) = prev_word {
        if lexicon.has_type(prev, &WordType::Determiner)
            && entry.types.contains(&WordType::NounSg)
        {
            if let Some(next) = next_word {
                let next_is_noun = matches!(
                    lexicon.get_type_dynamic(next),
                    WordType::NounSg | WordType::NounPl
                );
                if next_is_noun && entry.types.contains(&WordType::Adjective) {
                    return Some(WordType::Adjective);
                }
            }
            return Some(WordType::NounSg);
        }
    }

    // Rule 2: After a possessive → noun
    const POSSESSIVES: &[&str] = &["my", "your", "his", "her", "its", "our", "their"];
    if let Some(prev) = prev_word {
        if POSSESSIVES.contains(&prev) && entry.types.contains(&WordType::NounSg) {
            return Some(WordType::NounSg);
        }
    }

    // Rule 3: After an adjective → noun
    if let Some(prev) = prev_word {
        if lexicon.has_type(prev, &WordType::Adjective)
            && entry.types.contains(&WordType::NounSg)
        {
            return Some(WordType::NounSg);
        }
    }

    // Rule 4: After a subject or Sg3 pronoun → verb
    if let Some(prev) = prev_word {
        if lexicon.has_type(prev, &WordType::PronounSubj) || lexicon.has_type(prev, &WordType::PronounSg3) {
            if entry.types.contains(&WordType::VerbPl) {
                return Some(WordType::VerbPl);
            }
            if entry.types.contains(&WordType::VerbSg) {
                return Some(WordType::VerbSg);
            }
        }
    }

    // Rule 5: Before a singular noun → adjective
    // (skip if the word's primary type is Preposition — "in the room" stays Prep)
    if let Some(next) = next_word {
        let is_primarily_preposition = entry.types.first()
            .map(|t| matches!(t, WordType::Preposition))
            .unwrap_or(false);
        if !is_primarily_preposition
            && lexicon.has_type(next, &WordType::NounSg)
            && entry.types.contains(&WordType::Adjective)
        {
            return Some(WordType::Adjective);
        }
    }

    // Rule 6: Before a verb → pronoun subject, then noun subject.
    // Guard: skip when prev is an adverb ("not", "never") — the word is then a verb
    // in the negated/modified main clause, not a noun subject ("does not run fast").
    let prev_is_adverb = prev_word.map(|p| lexicon.has_type(p, &WordType::Adverb)).unwrap_or(false);
    if !prev_is_adverb {
        if let Some(next) = next_word {
            if lexicon.has_type(next, &WordType::VerbSg) ||
               lexicon.has_type(next, &WordType::VerbPl) ||
               lexicon.has_type(next, &WordType::VerbBe) ||
               lexicon.has_type(next, &WordType::VerbIng) {
                if entry.types.contains(&WordType::PronounSubj) {
                    return Some(WordType::PronounSubj);
                }
                if entry.types.contains(&WordType::NounSg) {
                    return Some(WordType::NounSg);
                }
            }
        }
    }

    // Rule 7: After a preposition → noun, then object pronoun
    if let Some(prev) = prev_word {
        if lexicon.has_type(prev, &WordType::Preposition) {
            if entry.types.contains(&WordType::NounSg) {
                return Some(WordType::NounSg);
            }
            if entry.types.contains(&WordType::PronounObj) {
                return Some(WordType::PronounObj);
            }
        }
    }

    // Rule 8: After "to" → verb base form (infinitive)
    if prev_word == Some("to") && entry.types.contains(&WordType::VerbPl) {
        return Some(WordType::VerbPl);
    }

    // Default: first type in the list
    Some(entry.default.clone())
}

/// Get all possible types for a multi-definition word.
pub fn get_possible_types(word: &str) -> Vec<WordType> {
    MULTI_DEF_WORDS
        .iter()
        .find(|e| e.word == word)
        .map(|e| e.types.clone())
        .unwrap_or_default()
}

/// Check if a word has multiple possible parts of speech.
pub fn is_multi_def(word: &str) -> bool {
    lookup_multi_def(word).is_some()
}

/// Export all multi-def words with their features for ML training (JSON format)
pub fn export_for_ml() -> String {
    let mut output = String::new();
    output.push_str("[\n");
    for (i, entry) in MULTI_DEF_WORDS.iter().enumerate() {
        output.push_str(&format!(r#"  {{
    "word": "{}",
    "ambiguity_score": {},
    "frequency_rank": {},
    "num_types": {},
    "types": {:?},
    "semantic_field": {:?},
    "register": {:?},
    "senses": {:?}
  }}"#, 
            entry.word, 
            entry.ambiguity_score,
            entry.frequency_rank.unwrap_or(0),
            entry.types.len(),
            entry.types.iter().map(|t| format!("{:?}", t)).collect::<Vec<_>>(),
            entry.semantic_field,
            entry.register,
            entry.senses.iter().map(|s| format!("{:?}", s)).collect::<Vec<_>>()
        ));
        if i < MULTI_DEF_WORDS.len() - 1 {
            output.push_str(",\n");
        } else {
            output.push_str("\n");
        }
    }
    output.push_str("]\n");
    output
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lexicon::Lexicon;

    #[test]
    fn test_wh_words_have_questionword() {
        let wh_words = vec!["where", "when", "why", "how", "what", "which", "who", "whom", "whose"];
        
        for word in wh_words {
            let types = get_possible_types(word);
            assert!(types.contains(&WordType::QuestionWord), 
                "Word '{}' should have QuestionWord type but has {:?}", word, types);
        }
    }

    #[test]
    fn test_multi_def_lookup() {
        assert!(is_multi_def("run"));
        assert!(is_multi_def("fast"));
        assert!(is_multi_def("my"));
        assert!(is_multi_def("that"));
        assert!(is_multi_def("mother"));
        assert!(is_multi_def("where"));
        assert!(is_multi_def("why"));
        assert!(!is_multi_def("definitely_not_ambiguous"));
    }

    #[test]
    fn test_possible_types() {
        let types = get_possible_types("that");
        assert!(types.contains(&WordType::Determiner));
        assert!(types.contains(&WordType::PronounSubj));
        assert!(types.contains(&WordType::Conjunction));
        assert!(types.contains(&WordType::PronounObj));
    }
    
    #[test]
    fn test_new_multi_def_words() {
        assert!(is_multi_def("bark"));
        assert!(is_multi_def("criminal"));
        assert!(is_multi_def("close"));
        assert!(is_multi_def("best"));
        assert!(is_multi_def("enough"));
        
        let types = get_possible_types("best");
        assert!(types.contains(&WordType::Adjective));
        assert!(types.contains(&WordType::NounSg));
        assert!(types.contains(&WordType::Adverb));
    }
    
    #[test]
    fn test_feature_vector() {
        let lexicon = Lexicon::new();
        let features = get_feature_vector("run", Some("I"), None, &lexicon);
        assert!(!features.is_empty());
        assert!(features[0] >= 0.0 && features[0] <= 1.0); // ambiguity score
    }
    
    #[test]
    fn test_enriched_entry() {
        let entry = get_enriched_entry("medical");
        assert!(entry.is_some());
        assert_eq!(entry.unwrap().semantic_field, Some(SemanticField::Medical));
    }
    
    #[test]
    fn test_export_format() {
        let export = export_for_ml();
        assert!(export.contains("word"));
        assert!(export.contains("ambiguity_score"));
        assert!(export.contains("frequency_rank"));
        assert!(export.starts_with('['));
        assert!(export.ends_with("]\n"));
    }
    
    #[test]
    fn test_get_synonyms() {
        let synonyms = get_synonyms("run", Some(&WordType::VerbPl));
        assert!(!synonyms.is_empty());
        assert!(synonyms.contains(&"sprint".to_string()));
        
        let synonyms = get_synonyms("happy", None);
        assert!(!synonyms.is_empty());
        assert!(synonyms.contains(&"joyful".to_string()));
    }
    
    #[test]
    fn test_get_antonyms() {
        let antonyms = get_antonyms("hot", Some(&WordType::Adjective));
        assert!(!antonyms.is_empty());
        assert!(antonyms.contains(&"cold".to_string()));
        
        let antonyms = get_antonyms("fast", None);
        assert!(!antonyms.is_empty());
        assert!(antonyms.contains(&"slow".to_string()));
    }
    
    #[test]
    fn test_get_senses() {
        let senses = get_senses("run");
        assert!(!senses.is_empty());
        assert_eq!(senses[0].part_of_speech, WordType::VerbPl);
        assert!(!senses[0].synonyms.is_empty());
    }
}