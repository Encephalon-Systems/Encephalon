// lexicon/common.rs - Common words (determiners, conjunctions, basic adjectives/verbs)
// NOTE: Prepositions are now in the prepositions module

use super::{Lexicon, WordType};

pub fn load_common(lexicon: &mut Lexicon) {
    // =====================================================
    // DETERMINERS
    // =====================================================
    for det in ["the", "a", "an", "this", "that", "these", "those"] {
        lexicon.add_word(det, WordType::Determiner);
    }

    // =====================================================
    // MODAL AUXILIARIES (additional ones beyond core)
    // =====================================================
    for aux in [
        "shall", "should", "may", "might", "must",
    ] {
        lexicon.add_word(aux, WordType::Auxiliary);
    }

    // =====================================================
    // ADJECTIVES (core set)
    // =====================================================
    let adjectives = vec![
        "good", "bad", "great", "terrible", "excellent", "poor", "perfect",
        "wonderful", "awful", "nice", "mean", "kind", "cruel", "fair",
        "big", "small", "large", "tiny", "huge", "little", "massive",
        "red", "blue", "green", "yellow", "orange", "purple", "pink",
        "brown", "black", "white", "gray", "grey",
        "new", "old", "young", "ancient", "modern", "fresh", "aged",
        "happy", "sad", "angry", "calm", "excited", "bored", "tired",
        "scared", "afraid", "worried", "anxious", "nervous", "confident",
        "sick", "healthy", "chronic", "acute", "severe", "mild", "serious",
        "painful", "nauseous", "weak", "strong",
        "hot", "cold", "warm", "cool", "freezing", "boiling",
        "soft", "hard", "rough", "smooth", "bumpy", "slippery", "sticky",
        "wet", "dry", "damp", "moist",
        "important", "necessary", "useful", "helpful", "valuable",
        "different", "same", "similar", "unique", "special", "ordinary",
        "normal", "usual", "strange", "odd", "weird", "familiar",
        "foreign", "local", "global", "free", "open", "closed", "empty",
        "full", "complete", "total", "partial", "whole", "entire",
    ];
    
    for adj in adjectives {
        lexicon.add_word(adj, WordType::Adjective);
    }

    // =====================================================
    // CONJUNCTIONS
    // =====================================================
    let conjunctions = vec![
        "and", "or", "but", "so", "for", "nor", "yet",
        "because", "since", "as", "if", "unless", "although", "though",
        "even", "whereas", "while", "wherever", "whenever",
        "where", "when", "whereby", "wherein", "whereupon",
        "both", "either", "neither", "whether",
        "that", "provided", "providing", "supposing",
    ];
    
    for conj in conjunctions {
        lexicon.add_word(conj, WordType::Conjunction);
    }

    // =====================================================
    // BASIC ADVERBS (core set - extensive list in adverbs module)
    // =====================================================
    let adverbs = vec![
        "very", "quite", "really", "not", "well", "badly",
        "today", "tomorrow", "yesterday", "now", "then",
        "always", "never", "sometimes", "often",
        "here", "there", "everywhere", "anywhere", "nowhere",
        "yes", "no", "maybe", "perhaps",
    ];
    
    for adv in adverbs {
        lexicon.add_word(adv, WordType::Adverb);
    }

    // =====================================================
    // BASE VERBS (core set)
    // =====================================================
    let verbs = vec![
        "run", "walk", "talk", "eat", "sing", "fly", "go", "see", "come",
        "dance", "stop", "study", "play", "work", "sleep",
        "present", "deny", "report", "diagnose", "treat", "prescribe", "sign",
        "complain", "suffer", "feel", "experience",
    ];
    
    for verb in verbs {
        lexicon.add_word(verb, WordType::VerbPl);
    }

    // =====================================================
    // -ING FORMS
    // =====================================================
    let ing_verbs = vec![
        "running", "barking", "singing", "walking", "eating", "dancing",
        "sleeping", "working", "playing", "studying", "writing", "reading",
    ];
    
    for ing in ing_verbs {
        lexicon.add_word(ing, WordType::VerbIng);
    }

    // =====================================================
    // IRREGULAR PAST FORMS
    // =====================================================
    let irregular_past = vec![
        ("went", WordType::VerbPast), ("came", WordType::VerbPast),
        ("saw",  WordType::VerbPast), ("ran",  WordType::VerbPast),
        ("ate",  WordType::VerbPast), ("drank", WordType::VerbPast),
        ("sang", WordType::VerbPast), ("flew", WordType::VerbPast),
        ("spoke", WordType::VerbPast), ("broke", WordType::VerbPast),
        ("chose", WordType::VerbPast), ("drove", WordType::VerbPast),
        ("fell", WordType::VerbPast), ("forgot", WordType::VerbPast),
        ("froze", WordType::VerbPast), ("gave", WordType::VerbPast),
        ("grew", WordType::VerbPast), ("knew", WordType::VerbPast),
        ("lay", WordType::VerbPast), ("rang", WordType::VerbPast),
        ("rose", WordType::VerbPast), ("shook", WordType::VerbPast),
        ("shrank", WordType::VerbPast), ("sank", WordType::VerbPast),
        ("sat", WordType::VerbPast), ("stood", WordType::VerbPast),
        ("stole", WordType::VerbPast), ("swam", WordType::VerbPast),
        ("swung", WordType::VerbPast), ("took", WordType::VerbPast),
        ("threw", WordType::VerbPast), ("woke", WordType::VerbPast),
        ("wore", WordType::VerbPast), ("wrote", WordType::VerbPast),
    ];
    
    for (verb, typ) in irregular_past {
        lexicon.add_word(verb, typ);
    }

    println!("✓ Common words loaded");
}