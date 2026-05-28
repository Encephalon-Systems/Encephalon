// lexicon/core.rs - Core word database with multiple types per word
// NOTE: Prepositions are now in the prepositions module
// NOTE: Adverbs are in the adverbs module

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
        ("gives", WordType::VerbSg), ("gave", WordType::VerbPast),
        ("takes", WordType::VerbSg), ("took", WordType::VerbPast),
        ("makes", WordType::VerbSg), ("made", WordType::VerbPast),
        ("says", WordType::VerbSg), ("said", WordType::VerbPast),
        ("thinks", WordType::VerbSg), ("thought", WordType::VerbPast),
        ("knows", WordType::VerbSg), ("knew", WordType::VerbPast),
        ("buys", WordType::VerbSg), ("bought", WordType::VerbPast),
        ("brings", WordType::VerbSg), ("brought", WordType::VerbPast),
        ("begins", WordType::VerbSg), ("began", WordType::VerbPast),
        ("sings", WordType::VerbSg), ("sang", WordType::VerbPast),
        ("flies", WordType::VerbSg), ("flew", WordType::VerbPast),
        ("swims", WordType::VerbSg), ("swam", WordType::VerbPast),
    ] {
        lexicon.add_word(verb, typ);
    }

    // =====================================================
    // PRONOUNS - CORRECTLY CLASSIFIED
    // =====================================================
    
    // =====================================================
    // SUBJECT PRONOUNS (PronounSubj) - can be subjects of sentences
    // These are the ONLY pronouns that can appear as sentence subjects
    // =====================================================
    lexicon.add_word("i", WordType::PronounSubj);
    lexicon.add_word("you", WordType::PronounSubj);
    lexicon.add_word("he", WordType::PronounSubj);
    lexicon.add_word("she", WordType::PronounSubj);
    lexicon.add_word("it", WordType::PronounSubj);
    lexicon.add_word("we", WordType::PronounSubj);
    lexicon.add_word("they", WordType::PronounSubj);
    
    // Note: "you" can also be objective, but primary is PronounSubj
    lexicon.add_word("you", WordType::PronounObj);
    
    // =====================================================
    // OBJECT PRONOUNS (PronounObj) - CANNOT be subjects
    // These should NEVER appear as sentence subjects
    // =====================================================
    lexicon.add_word("me", WordType::PronounObj);
    lexicon.add_word("us", WordType::PronounObj);
    lexicon.add_word("them", WordType::PronounObj);
    lexicon.add_word("him", WordType::PronounObj);
    lexicon.add_word("her", WordType::PronounObj);
    
    // =====================================================
    // 3RD PERSON SINGULAR PRONOUNS (PronounSg3)
    // Used for subject-verb agreement
    // =====================================================
    lexicon.add_word("he", WordType::PronounSg3);
    lexicon.add_word("she", WordType::PronounSg3);
    lexicon.add_word("it", WordType::PronounSg3);
    
    // =====================================================
    // POSSESSIVE DETERMINERS (Determiner) - NOT subjects
    // These modify nouns, they cannot be subjects themselves
    // =====================================================
    lexicon.add_word("my", WordType::Determiner);
    lexicon.add_word("your", WordType::Determiner);
    lexicon.add_word("his", WordType::Determiner);
    lexicon.add_word("her", WordType::Determiner);  // Possessive, not subject
    lexicon.add_word("its", WordType::Determiner);
    lexicon.add_word("our", WordType::Determiner);
    lexicon.add_word("their", WordType::Determiner);
    
    // =====================================================
    // INDEPENDENT POSSESSIVE PRONOUNS - cannot be subjects
    // These are noun phrases on their own but should be Fragments
    // =====================================================
    lexicon.add_word("mine", WordType::PronounObj);
    lexicon.add_word("yours", WordType::PronounObj);
    lexicon.add_word("hers", WordType::PronounObj);
    lexicon.add_word("ours", WordType::PronounObj);
    lexicon.add_word("theirs", WordType::PronounObj);

    // =====================================================
    // QUESTION WORDS (WH- WORDS)
    // PRIMARY TYPE: QuestionWord for all WH- words
    // Secondary types: Pronoun, Determiner, Adverb, Conjunction as appropriate
    // =====================================================
    
    // "who" - primary QuestionWord, also pronoun subject
    lexicon.add_word("who", WordType::QuestionWord);
    lexicon.add_word("who", WordType::PronounSubj);
    lexicon.add_word("who", WordType::Determiner);

    // "whom" - primary QuestionWord, also pronoun object
    lexicon.add_word("whom", WordType::QuestionWord);
    lexicon.add_word("whom", WordType::PronounObj);
    lexicon.add_word("whom", WordType::Determiner);

    // "whose" - primary QuestionWord, also possessive determiner
    lexicon.add_word("whose", WordType::QuestionWord);
    lexicon.add_word("whose", WordType::Determiner);

    // "what" - primary QuestionWord, also determiner or pronoun
    lexicon.add_word("what", WordType::QuestionWord);
    lexicon.add_word("what", WordType::Determiner);
    lexicon.add_word("what", WordType::PronounSubj);

    // "which" - primary QuestionWord, also determiner or pronoun
    lexicon.add_word("which", WordType::QuestionWord);
    lexicon.add_word("which", WordType::Determiner);
    lexicon.add_word("which", WordType::PronounSubj);

    // "where" - primary QuestionWord (location), also adverb
    lexicon.add_word("where", WordType::QuestionWord);
    lexicon.add_word("where", WordType::Adverb);
    lexicon.add_word("where", WordType::Conjunction);

    // "when" - primary QuestionWord (time), also adverb
    lexicon.add_word("when", WordType::QuestionWord);
    lexicon.add_word("when", WordType::Adverb);
    lexicon.add_word("when", WordType::Conjunction);

    // "why" - primary QuestionWord (reason), also adverb
    lexicon.add_word("why", WordType::QuestionWord);
    lexicon.add_word("why", WordType::Adverb);
    lexicon.add_word("why", WordType::Conjunction);

    // "how" - primary QuestionWord (manner/degree), also adverb
    lexicon.add_word("how", WordType::QuestionWord);
    lexicon.add_word("how", WordType::Adverb);
    lexicon.add_word("how", WordType::Conjunction);

    // =====================================================
    // MODAL AUXILIARIES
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
    // COMMON ADJECTIVES (additional - core set only)
    // =====================================================
    let adjectives = vec![
        "able", "absent", "absolute", "abstract", "absurd", "abundant", "acceptable",
        "accessible", "accurate", "active", "actual", "adequate", "admirable",
        "advanced", "adverse", "advisable", "affectionate", "affirmative",
        "affordable", "afraid", "aged", "aggressive", "agreeable", "alert",
        "alike", "alive", "alleged", "alone", "amazed", "amazing",
        "ambiguous", "ambitious", "ample", "amused", "ancient", "anonymous",
        "anxious", "apparent", "appealing", "appropriate", "apt", "ardent",
        "aromatic", "artificial", "artistic", "assured", "astonished",
        "athletic", "attentive", "attractive", "authentic", "automatic",
        "available", "average", "aware", "awful", "awkward",
    ];
    
    for adj in adjectives {
        lexicon.add_word(adj, WordType::Adjective);
    }

    // =====================================================
    // APOSTROPHE
    // =====================================================
    lexicon.add_word("'", WordType::Apostrophe);
    lexicon.add_word("'s", WordType::Apostrophe);
    lexicon.add_word("s'", WordType::Apostrophe);

    println!("✓ Core loaded");
}

// =====================================================
// HELPER FUNCTIONS
// =====================================================

/// Returns true if the word is a WH-question word
pub fn is_wh_word(word: &str) -> bool {
    match word.to_lowercase().as_str() {
        "what" | "where" | "when" | "why" | "who" | "whom" | "whose" | "which" | "how" => true,
        _ => false,
    }
}

/// Get the WH-word category
pub fn wh_word_category(word: &str) -> &'static str {
    match word.to_lowercase().as_str() {
        "what" => "thing/action",
        "where" => "location",
        "when" => "time",
        "why" => "reason",
        "who" | "whom" | "whose" => "person",
        "which" => "choice",
        "how" => "manner/degree",
        _ => "unknown",
    }
}

/// Returns true if the word is a subject pronoun (I, you, he, she, it, we, they)
pub fn is_subject_pronoun(word: &str) -> bool {
    match word.to_lowercase().as_str() {
        "i" | "you" | "he" | "she" | "it" | "we" | "they" => true,
        _ => false,
    }
}

/// Returns true if the word is an object pronoun (me, us, him, her, them)
pub fn is_object_pronoun(word: &str) -> bool {
    match word.to_lowercase().as_str() {
        "me" | "us" | "him" | "her" | "them" => true,
        _ => false,
    }
}

/// Returns true if the word is a possessive determiner (my, your, his, her, its, our, their)
pub fn is_possessive_determiner(word: &str) -> bool {
    match word.to_lowercase().as_str() {
        "my" | "your" | "his" | "her" | "its" | "our" | "their" => true,
        _ => false,
    }
}