// lexicon/core.rs - Core word database

use super::{Lexicon, WordType};

pub fn load_core(lexicon: &mut Lexicon) {
    // Base verbs (core set) — stored as VerbPl (base = plural form)
    for verb in ["do", "have", "make", "say", "get", "take", "give"] {
        lexicon.add_word(verb, WordType::VerbPl);
    }
    
    // 'be' is special - base form
    lexicon.add_word("be", WordType::VerbPl);

    // Be-verb forms - CRITICAL: Split into singular (VerbBe) and plural (VerbPl)
    // Singular be forms (used with I, he, she, it, singular nouns)
    lexicon.add_word("am", WordType::VerbBe);   // I am
    lexicon.add_word("is", WordType::VerbBe);   // he/she/it is
    lexicon.add_word("was", WordType::VerbBe);  // I/he/she/it was
    
    // Plural be forms (used with you, we, they, plural nouns)
    lexicon.add_word("are", WordType::VerbPl);  // you/we/they are
    lexicon.add_word("were", WordType::VerbPl); // you/we/they were

    // Other irregulars
    for (verb, typ) in [
        ("does",  WordType::VerbSg),  ("did",   WordType::VerbPast),
        ("has",   WordType::VerbSg),  ("had",   WordType::VerbPast),
        ("goes",  WordType::VerbSg),  ("went",  WordType::VerbPast),
        ("sees",  WordType::VerbSg),  ("saw",   WordType::VerbPast),
        ("runs",  WordType::VerbSg),  ("ran",   WordType::VerbPast),
        ("comes", WordType::VerbSg),  ("came",  WordType::VerbPast),
        ("eats",  WordType::VerbSg),  ("ate",   WordType::VerbPast),
        ("drinks",WordType::VerbSg),  ("drank", WordType::VerbPast),
    ] {
        lexicon.add_word(verb, typ);
    }

    // 3rd-person singular pronouns — require VerbSg ("she sings")
    for pronoun in ["he", "she", "it"] {
        lexicon.add_word(pronoun, WordType::PronounSg3);
    }
    
    // Subjective pronouns
    // Note: "I" takes VerbBe (am) or VerbPl (run)
    // "you/we/they" take VerbPl (are, run)
    for pronoun in ["i", "you", "we", "they"] {
        lexicon.add_word(pronoun, WordType::PronounSubj);
    }
    
    // Objective pronouns
    for pronoun in ["me", "us", "them", "him", "her"] {
        lexicon.add_word(pronoun, WordType::PronounObj);
    }
    
    // Possessive determiners (my, your, his, her, its, our, their)
    // These function like determiners in noun phrases
    for possessive in ["my", "your", "his", "her", "its", "our", "their"] {
        lexicon.add_word(possessive, WordType::Determiner);
    }

    // Determiners
    for det in ["the", "a", "an", "this", "that", "these", "those"] {
        lexicon.add_word(det, WordType::Determiner);
    }

    // Modal auxiliaries
    for aux in ["can", "could", "will", "would", "shall", "should", "may", "might", "must"] {
        lexicon.add_word(aux, WordType::Auxiliary);
    }

    println!("✓ Core loaded");
}