// lexicon/adjectives/quality.rs - Quality adjectives

use super::super::{Lexicon, WordType};

fn add(lexicon: &mut Lexicon, words: &[&str]) -> usize {
    for w in words {
        lexicon.add_word(w, WordType::Adjective);
    }
    words.len()
}

pub fn load(lexicon: &mut Lexicon) -> usize {
    let mut count = 0;
    
    count += add(lexicon, &[
        // Previously mis-filed as verbs; these are adjectives only.
        "preposterous", "profound", "profuse", "prone", "ugly",

        // Basic qualities
        "good", "bad", "great", "terrible", "excellent", "poor", "perfect",
        "wonderful", "awful", "nice", "mean", "kind", "cruel", "fair",
        "beautiful", "difficult", "dangerous", "easy", "hard",
        "superior", "inferior", "superb", "mediocre", "average", "decent", "premier",
        "splendid", "magnificent", "marvelous", "fantastic", "fabulous", "regal",
        "horrible", "dreadful", "appalling", "atrocious", "abysmal",
        
        // Quality level
        "high", "low", "superior", "inferior", "supreme", "ultimate",
        "prime", "premium", "standard", "basic", "advanced", "elementary",
        "intermediate", "beginner", "expert", "professional", "amateur",
        
        // Authenticity
        "real", "fake", "genuine", "authentic", "false", "true", "actual",
        "bogus", "counterfeit", "legitimate", "valid", "invalid",
        
        // Completeness
        "complete", "partial", "total", "whole", "entire", "full", "empty", "replete", "devoid",
        "overt", "covert",
        "half", "quarter", "minor", "major", "significant", "insignificant",
        
        // Excellence/Rarity
        "exceptional", "extraordinary", "phenomenal", "remarkable", "notable",
        "distinguished", "prestigious", "renowned", "celebrated", "acclaimed",
        "unprecedented", "unparalleled", "unmatched", "incomparable", "peerless",
        
        // Deficiency/Flaws
        "deficient", "flawed", "imperfect", "substandard", "unsatisfactory",
        "inferior", "second-rate", "mediocre", "middling", "unremarkable",
        
        // Appropriateness
        "appropriate", "inappropriate", "suitable", "unsuitable", "fitting",
        "proper", "improper", "correct", "incorrect", "right", "wrong",
        
        // Novelty/Uniqueness
        "unique", "distinctive", "distinct", "unusual", "uncommon",
        "rare", "scarce", "plentiful", "abundant", "commonplace",
    ]);
    
    count
}