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
    
    m
});

pub fn get_semantic_field(word: &str) -> SemanticField {
    let lower = word.to_lowercase();
    SEMANTIC_MAP.get(lower.as_str()).cloned().unwrap_or(SemanticField::Unknown)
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