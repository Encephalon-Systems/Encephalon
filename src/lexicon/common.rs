// lexicon/common.rs - Common words

use super::{Lexicon, WordType};

pub fn load_common(lexicon: &mut Lexicon) {
    // Determiners
    for det in ["the", "a", "an", "this", "that", "these", "those"] {
        lexicon.add_word(det, WordType::Determiner);
    }

    // Modal auxiliaries (additional ones beyond core)
    for aux in [
        "shall", "should", "may", "might", "must",
    ] {
        lexicon.add_word(aux, WordType::Auxiliary);
    }

    // Adjectives
    for adj in [
        "good", "bad", "big", "small", "happy", "sad", "red", "blue", "green",
        "sick", "healthy", "chronic", "acute", "severe", "mild", "serious",
        "painful", "nauseous", "tired", "weak", "strong", "young", "old",
    ] {
        lexicon.add_word(adj, WordType::Adjective);
    }

    // Prepositions
    for prep in [
        "in", "on", "at", "for", "with", "without", "by", "to", "from", "of",
        "about", "during", "through", "between", "among", "under", "over",
        "before", "after", "since", "until", "within",
    ] {
        lexicon.add_word(prep, WordType::Preposition);
    }

    // Adverbs
    for adv in [
        "quickly", "slowly", "happily", "sadly", "well", "badly", "very",
        "quite", "really", "extremely", "often", "never", "always", "sometimes",
        "yesterday", "today", "tomorrow", "now", "then",
        "not",  // Negation adverb
        "loudly", "quietly", "softly", "carefully", "carelessly", "easily",
        "hard", "fast", "early", "late", "together", "alone", "suddenly",
        "gently", "roughly", "smoothly", "clearly", "deeply", "directly",
        "firmly", "freely", "fully", "greatly", "highly", "mostly", "nearly",
        "nicely", "openly", "partly", "poorly", "purely", "sharply", "shortly",
        "simply", "slightly", "strongly", "surely", "tightly", "truly", "widely",
        "daily", "weekly", "monthly", "yearly", "regularly", "rarely", "barely",
        "almost", "already", "also", "enough", "even", "just", "only", "still",
        "too", "yet", "much", "more", "less", "least", "most",
    ] {
        lexicon.add_word(adv, WordType::Adverb);
    }

    // Conjunctions
    for conj in [
        "and", "or", "but", "so", "for", "nor", "yet", "because", "if", "then",
        "when", "while", "although", "however",
    ] {
        lexicon.add_word(conj, WordType::Conjunction);
    }

    // Base verbs - stored as VerbPl (base = plural form)
    for verb in [
        "run", "walk", "talk", "eat", "sing", "fly", "go", "see", "come",
        "dance", "stop", "study", "play", "work", "sleep",
        "present", "deny", "report", "diagnose", "treat", "prescribe", "sign",
        "complain", "suffer", "feel", "experience",
    ] {
        lexicon.add_word(verb, WordType::VerbPl);
    }

    // -ing forms that are primarily verbs
    for ing_verb in ["running", "barking", "singing", "walking", "eating", "dancing"] {
        lexicon.add_word(ing_verb, WordType::VerbIng);
    }

    // Irregular past forms
    for (verb, typ) in [
        ("went", WordType::VerbPast), ("came", WordType::VerbPast),
        ("saw",  WordType::VerbPast), ("ran",  WordType::VerbPast),
        ("ate",  WordType::VerbPast), ("drank",WordType::VerbPast),
        ("sang", WordType::VerbPast), ("flew", WordType::VerbPast),
    ] {
        lexicon.add_word(verb, typ);
    }

    println!("✓ Common words loaded");
}