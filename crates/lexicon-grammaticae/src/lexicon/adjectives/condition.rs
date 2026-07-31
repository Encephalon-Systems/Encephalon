// lexicon/adjectives/condition.rs - Physical condition adjectives

use super::super::{Lexicon, WordType};

fn add(lexicon: &mut Lexicon, words: &[&str]) -> usize {
    for w in words {
        lexicon.add_word(w, WordType::Adjective);
    }
    words.len()
}

pub fn load(lexicon: &mut Lexicon) -> usize {
    let mut count = 0;
    
    // Health conditions
    count += add(lexicon, &[
        "healthy", "sick", "ill", "unwell", "well", "fine", "good",
        "chronic", "acute", "severe", "mild", "serious", "critical",
        "terminal", "curable", "incurable", "contagious", "infectious",
        "painful", "nauseous", "dizzy", "feverish", "congested",
        "allergic", "asthmatic", "diabetic", "hypertensive", "anemic",
        
        // Physical states
        "tired", "fatigued", "exhausted", "energetic", "active", "rested",
        "awake", "asleep", "conscious", "unconscious", "alert", "drowsy",
        "hungry", "thirsty", "full", "satisfied", "starving", "parched",
        "laden", "overladen",
        "hot", "cold", "warm", "cool", "sweaty", "chilly", "freezing",
        
        // Physical qualities
        "strong", "weak", "powerful", "feeble", "frail", "robust",
        "fit", "unfit", "in shape", "out of shape", "athletic", "sedentary",
        "flexible", "stiff", "rigid", "limber", "agile", "clumsy",
        
        // Medical conditions
        "broken", "fractured", "sprained", "strained", "bruised", "swollen",
        "infected", "inflamed", "numb", "tingling", "burning", "itching",
        "pregnant", "expecting", "expectant", "extinct", "laboring", "postpartum", "menopausal",
        
        // Physical condition (general)
        "pristine", "immaculate", "flawless", "untarnished", "unblemished",
        "damaged", "impaired", "compromised", "degraded", "deteriorated",
        "functional", "operational", "working", "running", "serviceable",
        "defective", "faulty", "malfunctioning", "inoperative", "broken",
        
        // Mental/emotional condition
        "stable", "unstable", "balanced", "imbalanced", "grounded",
        "distraught", "hysterical", "unhinged", "deranged", "unraveled",
        
        // Appearance-based condition
        "tidy", "untidy", "neat", "orderly", "well-kept", "well-maintained",
        "messy", "cluttered", "disorganized", "chaotic", "haphazard",
        "spotless", "immaculate", "filthy", "grimy", "soiled", "pristine",
        "shabby", "dilapidated", "run-down", "decrepit", "ramshackle",
    ]);

    // Additional health/condition adjectives (expansion).
    count += add(lexicon, &[
        "bedridden", "comatose", "convalescent", "recovering", "ailing",
        "queasy", "woozy", "groggy", "lethargic", "sluggish", "spry", "hale",
        "hearty", "vigorous", "infirm", "rickety", "gaunt", "emaciated",
        "malnourished", "dehydrated", "bloated", "puffy", "winded", "breathless",
        "wheezy", "limping", "bandaged", "concussed", "scabbed", "blistered",
        "sunburned", "frostbitten", "convulsing", "trembling", "shivering",
        // a-prefixed predicate states harvested from the history_files corpus.
        "ablaze", "aflame", "ajar", "astir", "aglow",
    ]);

    count
}