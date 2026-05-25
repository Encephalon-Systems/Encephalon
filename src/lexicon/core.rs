// lexicon/core.rs - Core word database with multiple types per word
// Note: Adverbs are now loaded from the adverbs module

use super::{Lexicon, WordType};

pub fn load_core(lexicon: &mut Lexicon) {
    // =====================================================
    // BASE VERBS (core set)
    // =====================================================
    for verb in ["do", "have", "make", "say", "get", "take", "give"] {
        lexicon.add_word(verb, WordType::VerbPl);
    }
    
    // 'be' is special - base form
    lexicon.add_word("be", WordType::VerbPl);
    lexicon.add_word("be", WordType::VerbBase);

    // =====================================================
    // BE-VERB FORMS
    // =====================================================
    // Singular be forms
    lexicon.add_word("am", WordType::VerbBe);
    lexicon.add_word("is", WordType::VerbBe);
    lexicon.add_word("was", WordType::VerbBe);
    lexicon.add_word("been", WordType::VerbPast);
    lexicon.add_word("being", WordType::VerbIng);
    
    // Plural be forms
    lexicon.add_word("are", WordType::VerbPl);
    lexicon.add_word("were", WordType::VerbPl);

    // =====================================================
    // IRREGULAR VERBS
    // =====================================================
    for (verb, typ) in [
        ("does", WordType::VerbSg), ("did", WordType::VerbPast),
        ("has", WordType::VerbSg), ("had", WordType::VerbPast),
        ("goes", WordType::VerbSg), ("went", WordType::VerbPast),
        ("sees", WordType::VerbSg), ("saw", WordType::VerbPast),
        ("runs", WordType::VerbSg), ("ran", WordType::VerbPast),
        ("comes", WordType::VerbSg), ("came", WordType::VerbPast),
        ("eats", WordType::VerbSg), ("ate", WordType::VerbPast),
        ("drinks", WordType::VerbSg), ("drank", WordType::VerbPast),
    ] {
        lexicon.add_word(verb, typ);
    }

    // =====================================================
    // PRONOUNS
    // =====================================================
    // 3rd-person singular pronouns
    for pronoun in ["he", "she", "it"] {
        lexicon.add_word(pronoun, WordType::PronounSg3);
    }
    
    // Subjective pronouns
    for pronoun in ["i", "we", "they"] {
        lexicon.add_word(pronoun, WordType::PronounSubj);
    }
    
    // "you" is both subjective and objective
    lexicon.add_word("you", WordType::PronounSubj);
    lexicon.add_word("you", WordType::PronounObj);
    
    // Objective pronouns
    for pronoun in ["me", "us", "them", "him", "her"] {
        lexicon.add_word(pronoun, WordType::PronounObj);
    }
    
    // Independent possessive pronouns
    for poss in ["mine", "yours", "hers", "ours", "theirs"] {
        lexicon.add_word(poss, WordType::PronounSubj);
    }
    
    // Possessive determiners
    for possessive in ["my", "your", "his", "her", "its", "our", "their"] {
        lexicon.add_word(possessive, WordType::Determiner);
    }

    // =====================================================
    // DETERMINERS
    // =====================================================
    for det in ["the", "a", "an", "this", "that", "these", "those"] {
        lexicon.add_word(det, WordType::Determiner);
    }
    
    // Question words as determiners
    for qword in ["what", "where", "when", "why", "who", "whom", "whose", "which", "how"] {
        lexicon.add_word(qword, WordType::Determiner);
        lexicon.add_word(qword, WordType::QuestionWord);
    }

    // =====================================================
    // MODAL AUXILIARIES (including have/has/had as auxiliaries)
    // =====================================================
    for aux in ["can", "could", "will", "would", "shall", "should", "may", "might", "must"] {
        lexicon.add_word(aux, WordType::Auxiliary);
    }
    
    // Add have/has/had as BOTH auxiliary AND verb
    for aux in ["have", "has", "had"] {
        lexicon.add_word(aux, WordType::Auxiliary);
        // They already have VerbPl/VerbSg/VerbPast from base verbs or irregulars
    }

    // =====================================================
    // COMMON ADJECTIVES
    // =====================================================
    let adjectives = vec![
        // Quality
        "good", "bad", "great", "terrible", "excellent", "poor", "perfect",
        "wonderful", "awful", "nice", "mean", "kind", "cruel", "fair", "red",
        "blue", "green", "yellow", "black", "white", "gray", "brown", "big",
        "small", "large", "tiny", "huge", "little", "short", "tall",
        "happy", "sad", "angry", "excited", "bored", "tired", "scared",
        "sick", "healthy", "chronic", "acute", "severe", "mild", "serious",
        "painful", "nauseous", "weak", "strong", "young", "old", "new",
        "hot", "cold", "warm", "cool", "wet", "dry", "clean", "dirty",
        "hard", "soft", "rough", "smooth", "sharp", "dull", "heavy", "light",
        "fast", "slow", "early", "late", "high", "low", "deep", "wide",
        "important", "necessary", "useful", "helpful", "valuable", "different",
        "same", "similar", "unique", "special", "ordinary", "normal", "usual",
        "strange", "odd", "weird", "familiar", "foreign", "local", "global",
        "free", "open", "closed", "empty", "full", "complete", "total",
        "partial", "whole", "entire", "single", "double", "multiple",
    ];
    
    for adj in &adjectives {
        lexicon.add_word(adj, WordType::Adjective);
    }

    // =====================================================
    // COMMON PREPOSITIONS
    // =====================================================
    let prepositions = vec![
        "in", "on", "at", "for", "with", "without", "by", "to", "from", "of",
        "about", "against", "between", "among", "through", "throughout",
        "during", "before", "after", "since", "until", "within", "without",
        "under", "over", "above", "below", "beneath", "underneath",
        "beside", "besides", "along", "across", "through", "via",
        "near", "far", "off", "down", "up", "around", "about", "round",
        "despite", "except", "including", "excluding", "regarding",
        "concerning", "following", "given", "past", "per", "plus", "minus",
        "versus", "via", "with", "within", "without",
    ];
    
    for prep in &prepositions {
        lexicon.add_word(prep, WordType::Preposition);
    }

    // =====================================================
    // COMMON CONJUNCTIONS
    // =====================================================
    let conjunctions = vec![
        "and", "or", "but", "so", "for", "nor", "yet",
        "because", "since", "as", "if", "unless", "although", "though",
        "even", "whereas", "while", "wherever", "whenever", "wherever",
        "where", "when", "whereby", "wherein", "both", "either", "neither",
        "not", "whether",
    ];
    
    for conj in &conjunctions {
        lexicon.add_word(conj, WordType::Conjunction);
    }

    // =====================================================
    // NEGATION & CONTRACTIONS
    // =====================================================
    let negatives = vec![
        "not", "n't", "don't", "doesn't", "didn't", "won't", "wouldn't",
        "can't", "couldn't", "shouldn't", "mightn't", "mustn't", "isn't",
        "aren't", "wasn't", "weren't", "haven't", "hasn't", "hadn't",
    ];
    
    for neg in &negatives {
        lexicon.add_word(neg, WordType::Adverb);
    }

    // =====================================================
    // APOSTROPHE
    // =====================================================
    lexicon.add_word("'", WordType::Apostrophe);
    lexicon.add_word("'s", WordType::Apostrophe);
    lexicon.add_word("s'", WordType::Apostrophe);

    println!("✓ Core loaded");
}