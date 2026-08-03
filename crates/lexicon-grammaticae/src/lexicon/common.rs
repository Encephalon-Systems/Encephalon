// lexicon/common.rs - Common words (determiners, conjunctions, basic adjectives/verbs)
// NOTE: Prepositions are now in the prepositions module

use super::{Lexicon, WordType};

pub fn load_common(lexicon: &mut Lexicon) {
    // =====================================================
    // PRONOUNS (CRITICAL for questions and sentences)
    // =====================================================
    
    // Subject pronouns
    for pronoun in ["i", "you", "he", "she", "it", "we", "they"] {
        lexicon.add_word(pronoun, WordType::PronounSubj);
    }
    
    // Object pronouns ("you" serves as both subject and object in English)
    for pronoun in ["me", "him", "her", "us", "them", "you"] {
        lexicon.add_word(pronoun, WordType::PronounObj);
    }
    
    // Third person singular pronouns
    for pronoun in ["he", "she", "it"] {
        lexicon.add_word(pronoun, WordType::PronounSg3);
    }

    // Reflexive/emphatic pronouns. English has no dedicated reflexive WordType;
    // they occupy object position ("hurt herself", "believes in herself", "do it
    // myself"), so they are tagged as object pronouns.
    for pronoun in ["myself", "yourself", "himself", "herself", "itself",
                    "ourselves", "yourselves", "themselves", "oneself"] {
        lexicon.add_word(pronoun, WordType::PronounObj);
    }
    
    // Possessive determiners
    for det in ["my", "your", "his", "her", "its", "our", "their"] {
        lexicon.add_word(det, WordType::Determiner);
    }

    // =====================================================
    // BE-VERBS (ESSENTIAL for questions like "What am I?")
    // =====================================================
    
    // Present tense be-verbs
    lexicon.add_word("am", WordType::VerbBe);
    lexicon.add_word("is", WordType::VerbBe);
    lexicon.add_word("are", WordType::VerbBe);
    lexicon.add_word("be", WordType::VerbBe);
    
    // Past tense be-verbs
    lexicon.add_word("was", WordType::VerbBe);
    lexicon.add_word("were", WordType::VerbBe);
    
    // Participial forms
    lexicon.add_word("being", WordType::VerbIng);
    lexicon.add_word("been", WordType::VerbPast);
    
    // =====================================================
    // DO-VERBS (for do-support in questions)
    // =====================================================
    
    lexicon.add_word("do", WordType::VerbPl);
    lexicon.add_word("does", WordType::VerbSg);
    lexicon.add_word("did", WordType::VerbPast);
    lexicon.add_word("doing", WordType::VerbIng);
    lexicon.add_word("done", WordType::VerbPast);
    
    // =====================================================
    // HAVE-VERBS
    // =====================================================
    
    lexicon.add_word("have", WordType::VerbPl);
    lexicon.add_word("has", WordType::VerbSg);
    lexicon.add_word("had", WordType::VerbPast);
    lexicon.add_word("having", WordType::VerbIng);
    
    // Core nouns registered before the verb sublexicon loads, so NounSg/NounPl
    // is the primary type even for words that also exist as verbs.
    for noun in ["thing", "mind", "back", "light", "hand", "face", "place",
                 "point", "end", "part", "case", "week", "line", "group",
                 "number", "side", "head", "body", "table",
                 "home", "work", "rest", "help", "hope", "love", "care",
                 "change", "use", "move", "turn", "play", "walk", "talk",
                 "look", "act", "call", "need", "plan", "wish", "time"] {
        lexicon.add_word(noun, WordType::NounSg);
    }
    for noun in ["things", "minds", "backs", "lights", "hands", "faces", "places",
                 "points", "ends", "parts", "cases", "weeks", "lines", "groups",
                 "numbers", "sides", "heads", "bodies", "tables",
                 "homes", "works", "hopes", "loves", "cares",
                 "changes", "uses", "moves", "turns", "plays", "walks", "talks",
                 "looks", "acts", "calls", "needs", "plans", "wishes", "times"] {
        lexicon.add_word(noun, WordType::NounPl);
    }

    // Units of measure / currency. Many of these ("dollar", "meter", "pound")
    // also exist as verbs in the verb sublexicon; registering the noun sense first
    // keeps the noun reading primary so "five dollars" / "three meters" parse.
    for noun in ["dollar", "cent", "pound", "euro", "penny", "buck",
                 "meter", "metre", "kilometer", "centimeter", "millimeter",
                 "inch", "yard", "mile", "foot",
                 "gram", "kilogram", "kilo", "ton", "ounce",
                 "liter", "litre", "gallon", "pint", "quart",
                 "degree", "percent", "dozen", "pair"] {
        lexicon.add_word(noun, WordType::NounSg);
    }
    for noun in ["dollars", "cents", "pounds", "euros", "pennies", "bucks",
                 "meters", "metres", "kilometers", "centimeters", "millimeters",
                 "inches", "yards", "miles", "feet",
                 "grams", "kilograms", "kilos", "tons", "ounces",
                 "liters", "litres", "gallons", "pints", "quarts",
                 "degrees", "dozens", "pairs"] {
        lexicon.add_word(noun, WordType::NounPl);
    }

    // Adverbs that are misclassified as prepositions or verbs in some contexts.
    // Excludes words that are primarily VerbPast/Adjective ("left", "right", "straight").
    for adv in ["together", "apart", "aside", "along", "ahead", "around",
                "away", "forward", "onward", "outward", "inward",
                "nearby", "overnight", "upstairs", "downstairs",
                "already", "still", "yet", "soon", "early", "late"] {
        lexicon.add_word(adv, WordType::Adverb);
    }

    // =====================================================
    // DETERMINERS (expanded)
    // =====================================================
    for det in ["the", "a", "an", "this", "that", "these", "those"] {
        lexicon.add_word(det, WordType::Determiner);
    }
    
    // Additional determiners/quantifiers ("no" intentionally omitted — it is primarily Adverb/Adjective)
    for det in ["some", "any", "every", "each", "both", "all", "many", "much", "few", "little", "several"] {
        lexicon.add_word(det, WordType::Determiner);
    }

    // "another" and "other" were absent from the lexicon ENTIRELY — not
    // mis-registered, UNKNOWN — so `get_type_dynamic` fell through to
    // `detect_noun_form` and read both as NounSg. Every "another race" and
    // "the other company" in the corpus therefore resolved with a bare noun
    // where its determiner belongs, and no rule could recover: the noun reading
    // was the only reading there was. Found by examples/probe_log_tagging.rs,
    // whose control ("Another race came by.") failed too — which is what
    // separates a missing WORD from a disambiguation bug.
    lexicon.add_word("another", WordType::Determiner);
    lexicon.add_word("other", WordType::Adjective);
    // "the others left" — the pronominal/nominal use keeps its noun reading.
    lexicon.add_word("other", WordType::NounSg);

    // =====================================================
    // MODAL AUXILIARIES
    // =====================================================
    for aux in [
        "can", "could", "will", "would", "shall", "should",
        "may", "might", "must", "ought", "cannot",
    ] {
        lexicon.add_word(aux, WordType::Auxiliary);
    }

    // =====================================================
    // QUESTION WORDS (WH- WORDS)
    // =====================================================
    for qword in ["what", "where", "when", "why", "who", "whom", "whose", "which", "how"] {
        lexicon.add_word(qword, WordType::QuestionWord);
    }

    // =====================================================
    // ADJECTIVES (core set - expanded)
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
        "painful", "nauseous", "weak", "strong", "tired", "energetic",
        "hot", "cold", "warm", "cool", "freezing", "boiling",
        "soft", "hard", "rough", "smooth", "bumpy", "slippery", "sticky",
        "wet", "dry", "damp", "moist", "empty", "full", "clean", "dirty",
        "important", "necessary", "useful", "helpful", "valuable",
        "different", "same", "similar", "unique", "special", "ordinary",
        "normal", "usual", "strange", "odd", "weird", "familiar",
        "foreign", "local", "global", "free", "open", "closed",
        "complete", "total", "partial", "whole", "entire", "right", "wrong",
        "true", "false", "ready", "hungry", "thirsty", "sleepy", "awake",
        "alive", "dead", "easy", "difficult", "hard", "simple", "complex",
        "glad", "tall", "short", "wide", "narrow", "deep", "shallow", "thick",
        "thin", "heavy", "light", "long", "high", "low", "proud", "sorry",
        "interested", "bored", "tired", "pleased", "surprised", "amazed",
    ];
    
    for adj in adjectives {
        lexicon.add_word(adj, WordType::Adjective);
    }

    // "a KIND of thing". `kind` carried three Adjective registrations and no
    // noun reading at all, so the head of "a kind of X" could not be tagged as
    // one. Registered AFTER the adjective loop deliberately: `get_type_dynamic`
    // returns the FIRST type, so this adds the reading without displacing "a
    // kind person". Resolver rule 0-kind picks it when an "of" follows.
    lexicon.add_word("kind", WordType::NounSg);

    // =====================================================
    // CONJUNCTIONS
    // =====================================================
    let conjunctions = vec![
        "and", "or", "but", "so", "for", "nor", "yet",
        "because", "since", "as", "if", "unless", "although", "though",
        "even", "whereas", "while", "wherever", "whenever",
        "where", "when",
        "both", "either", "neither", "whether",
        "that", "provided", "lest",
    ];
    
    for conj in conjunctions {
        lexicon.add_word(conj, WordType::Conjunction);
    }

    // =====================================================
    // INTERJECTIONS (greetings, responses, exclamations)
    // =====================================================
    for word in ["hi", "hey", "hello", "bye", "goodbye", "oh", "ah", "wow",
                 "oops", "ouch", "hmm", "ugh", "yay", "hurray", "alas",
                 "no", "yes"] {
        lexicon.add_word(word, WordType::Interjection);
    }

    // =====================================================
    // BASIC ADVERBS (core set - extensive list in adverbs module)
    // =====================================================
    let adverbs = vec![
        "very", "quite", "really", "not", "well", "badly", "so", "too",
        "today", "tomorrow", "yesterday", "now", "then", "soon", "later",
        "always", "never", "sometimes", "often", "usually", "rarely", "frequently",
        "here", "there", "everywhere", "anywhere", "nowhere",
        "yes", "no", "maybe", "perhaps", "definitely", "certainly",
    ];
    
    for adv in adverbs {
        lexicon.add_word(adv, WordType::Adverb);
    }

    // =====================================================
    // BASE VERBS (core set - expanded)
    // =====================================================
    let verbs = vec![
        "run", "walk", "talk", "eat", "sing", "fly", "go", "see", "come",
        "dance", "stop", "study", "play", "work", "sleep", "read", "write",
        "present", "deny", "report", "diagnose", "treat", "prescribe", "sign",
        "complain", "suffer", "feel", "experience", "live", "die", "love", "hate",
        "think", "know", "believe", "understand", "remember", "forget",
        "want", "need", "like", "dislike", "prefer", "help", "make", "do",
        "say", "tell", "ask", "answer", "call", "meet", "leave", "arrive",
        "start", "begin", "finish", "end", "change", "improve", "grow",
        "seem", "appear", "depend", "agree", "belong", "consist", "happen",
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
        "thinking", "knowing", "believing", "understanding", "remembering",
        "wanting", "needing", "liking", "helping", "making", "doing",
        "saying", "telling", "asking", "answering", "calling", "meeting",
        "leaving", "arriving", "starting", "beginning", "finishing", "ending",
        "changing", "improving", "growing", "living", "dying", "loving", "haring",
        // Irregular verb -ing forms not generated by apply_regular_rules
        "learning", "going", "seeing", "coming", "stopping", "trying",
        "staying", "moving", "opening", "finding", "using", "watching",
        "waiting", "laughing", "sitting", "standing", "listening", "smiling",
        "hoping", "keeping", "holding", "bringing", "looking", "talking",
        "showing", "taking", "getting", "putting", "having", "giving",
        "fighting", "buying", "paying", "spending", "losing", "winning",
        "building", "driving", "flying", "swimming", "falling", "rising",
        "feeling", "hearing", "speaking", "breaking", "choosing", "riding",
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
        ("thought", WordType::VerbPast), ("bought", WordType::VerbPast),
        ("caught", WordType::VerbPast), ("taught", WordType::VerbPast),
        ("fought", WordType::VerbPast), ("sought", WordType::VerbPast),
        ("left", WordType::VerbPast), ("lost", WordType::VerbPast),
        ("met", WordType::VerbPast), ("read", WordType::VerbPast),
        ("said", WordType::VerbPast), ("told", WordType::VerbPast),
        ("understood", WordType::VerbPast), ("heard", WordType::VerbPast),
        ("found", WordType::VerbPast), ("held", WordType::VerbPast),
        ("kept", WordType::VerbPast), ("slept", WordType::VerbPast),
        ("swept", WordType::VerbPast), ("wept", WordType::VerbPast),
    ];
    
    for (verb, typ) in irregular_past {
        lexicon.add_word(verb, typ);
    }
    
    // =====================================================
    // PAST PARTICIPLES (irregular)
    // =====================================================
    let irregular_past_participles = vec![
        ("gone", WordType::VerbPast), ("come", WordType::VerbPast),
        ("seen", WordType::VerbPast), ("run", WordType::VerbPast),
        ("eaten", WordType::VerbPast), ("drunk", WordType::VerbPast),
        ("sung", WordType::VerbPast), ("flown", WordType::VerbPast),
        ("spoken", WordType::VerbPast), ("broken", WordType::VerbPast),
        ("chosen", WordType::VerbPast), ("driven", WordType::VerbPast),
        ("fallen", WordType::VerbPast), ("forgotten", WordType::VerbPast),
        ("frozen", WordType::VerbPast), ("given", WordType::VerbPast),
        ("grown", WordType::VerbPast), ("known", WordType::VerbPast),
        ("lain", WordType::VerbPast), ("rung", WordType::VerbPast),
        ("risen", WordType::VerbPast), ("shaken", WordType::VerbPast),
        ("shrunk", WordType::VerbPast), ("sunk", WordType::VerbPast),
        ("sat", WordType::VerbPast), ("stood", WordType::VerbPast),
        ("stolen", WordType::VerbPast), ("swum", WordType::VerbPast),
        ("swung", WordType::VerbPast), ("taken", WordType::VerbPast),
        ("thrown", WordType::VerbPast), ("woken", WordType::VerbPast),
        ("worn", WordType::VerbPast), ("written", WordType::VerbPast),
        ("thought", WordType::VerbPast), ("bought", WordType::VerbPast),
        ("caught", WordType::VerbPast), ("taught", WordType::VerbPast),
        ("fought", WordType::VerbPast), ("sought", WordType::VerbPast),
        ("left", WordType::VerbPast), ("lost", WordType::VerbPast),
        ("met", WordType::VerbPast), ("read", WordType::VerbPast),
        ("said", WordType::VerbPast), ("told", WordType::VerbPast),
        ("understood", WordType::VerbPast), ("heard", WordType::VerbPast),
        ("found", WordType::VerbPast), ("held", WordType::VerbPast),
        ("kept", WordType::VerbPast), ("slept", WordType::VerbPast),
        ("swept", WordType::VerbPast), ("wept", WordType::VerbPast),
    ];
    
    for (part, typ) in irregular_past_participles {
        lexicon.add_word(part, typ);
    }

    println!("✓ Common words loaded");
}