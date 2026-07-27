// lexicon/adjectives/age.rs - Age adjectives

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
        // Basic age
        "new", "old", "young", "ancient", "modern", "fresh", "aged",
        "elderly", "mature", "immature", "youthful", "childish",
        "teenage", "teenaged", "adult", "middle-aged", "senior", "junior",
        
        // Relative age
        "newer", "older", "younger", "newest", "oldest", "youngest",
        "recent", "current", "previous", "former", "latter",
        
        // Condition-based age
        "antique", "vintage", "classic", "retro", "dated", "outdated",
        "obsolete", "archaic", "primitive", "prehistoric", "contemporary",
        "state-of-the-art", "cutting-edge", "innovative", "novel",
        
        // Age groups
        "infant", "baby", "toddler", "child", "preteen", "teen",
        "adolescent", "young adult", "middle-aged", "elderly", "aged",
    ]);
    
    count
}