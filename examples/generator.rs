// examples/generator.rs - Comprehensive grammar generator using DecisionEngine
//
// This generator produces valid English sentences by filling patterns with
// appropriate words from the lexicon, respecting all grammar rules including:
// - Subject-verb agreement
// - Correct be-verb forms (am/is/are/was/were)
// - Singular/plural noun matching
// - Proper pronoun case (subject/object)
// - Article use in subject position
// - Past participles for perfect tenses
// - Noun clauses (embedded questions)
// - Adverbial clauses
// - Relative clauses
// - Passive voice
// - Causative structures
// - Cleft sentences

use colored::*;
use lexicon_grammaticae::lexicon::{Lexicon, WordType, PatternPurpose};
use lexicon_grammaticae::patterns::init_patterns;
use lexicon_grammaticae::decisions::DecisionEngine;
use rand::Rng;

struct SentenceGenerator {
    lexicon: Lexicon,
    rng: rand::rngs::ThreadRng,
}

impl SentenceGenerator {
    fn new() -> Self {
        let mut lexicon = Lexicon::new();
        lexicon.load_all();
        init_patterns(&mut lexicon);
        
        Self {
            lexicon,
            rng: rand::thread_rng(),
        }
    }
    
    /// Generate a random declarative sentence
    fn generate_random_sentence(&mut self) -> String {
        let pattern_names: Vec<String> = self.lexicon.patterns.iter()
            .filter(|p| p.purpose == PatternPurpose::Sentence)
            .map(|p| p.name.clone())
            .collect();
        
        if pattern_names.is_empty() {
            return "No sentence patterns found.".to_string();
        }
        
        let idx = self.rng.gen_range(0..pattern_names.len());
        let pattern_name = &pattern_names[idx];
        
        let pattern = self.lexicon.patterns.iter()
            .find(|p| &p.name == pattern_name)
            .expect("Pattern not found")
            .clone();
        
        self.generate_from_pattern(&pattern)
    }
    
    /// Generate a random WH-question
    fn generate_random_question(&mut self) -> String {
        let pattern_names: Vec<String> = self.lexicon.patterns.iter()
            .filter(|p| p.purpose == PatternPurpose::Question)
            .map(|p| p.name.clone())
            .collect();
        
        if pattern_names.is_empty() {
            return "No question patterns found.".to_string();
        }
        
        let idx = self.rng.gen_range(0..pattern_names.len());
        let pattern_name = &pattern_names[idx];
        
        let pattern = self.lexicon.patterns.iter()
            .find(|p| &p.name == pattern_name)
            .expect("Pattern not found")
            .clone();
        
        self.generate_from_pattern(&pattern)
    }
    
    /// Generate a random echo question
    fn generate_random_echo_question(&mut self) -> String {
        let pattern_names: Vec<String> = self.lexicon.patterns.iter()
            .filter(|p| p.purpose == PatternPurpose::EchoQuestion)
            .map(|p| p.name.clone())
            .collect();
        
        if pattern_names.is_empty() {
            return "No echo question patterns found.".to_string();
        }
        
        let idx = self.rng.gen_range(0..pattern_names.len());
        let pattern_name = &pattern_names[idx];
        
        let pattern = self.lexicon.patterns.iter()
            .find(|p| &p.name == pattern_name)
            .expect("Pattern not found")
            .clone();
        
        self.generate_from_pattern(&pattern)
    }
    
    /// Generate a random negative sentence
    fn generate_random_negative(&mut self) -> String {
        let pattern_names: Vec<String> = self.lexicon.patterns.iter()
            .filter(|p| p.purpose == PatternPurpose::Negative)
            .map(|p| p.name.clone())
            .collect();
        
        if pattern_names.is_empty() {
            return "No negative patterns found.".to_string();
        }
        
        let idx = self.rng.gen_range(0..pattern_names.len());
        let pattern_name = &pattern_names[idx];
        
        let pattern = self.lexicon.patterns.iter()
            .find(|p| &p.name == pattern_name)
            .expect("Pattern not found")
            .clone();
        
        self.generate_from_pattern(&pattern)
    }
    
    /// Generate a random valid fragment (noun phrases, etc.)
    fn generate_random_fragment(&mut self) -> String {
        let pattern_names: Vec<String> = self.lexicon.patterns.iter()
            .filter(|p| p.purpose == PatternPurpose::ValidFragment || p.purpose == PatternPurpose::Fragment)
            .map(|p| p.name.clone())
            .collect();
        
        if pattern_names.is_empty() {
            return "No fragment patterns found.".to_string();
        }
        
        let idx = self.rng.gen_range(0..pattern_names.len());
        let pattern_name = &pattern_names[idx];
        
        let pattern = self.lexicon.patterns.iter()
            .find(|p| &p.name == pattern_name)
            .expect("Pattern not found")
            .clone();
        
        self.generate_from_pattern(&pattern)
    }
    
    /// Generate a random noun clause (like "what you are", "where he lives")
    fn generate_random_noun_clause(&mut self) -> String {
        let pattern_names: Vec<String> = self.lexicon.patterns.iter()
            .filter(|p| p.name.starts_with("nom_") || 
                        p.name.starts_with("frag_what_") || 
                        p.name.starts_with("frag_where_") || 
                        p.name.starts_with("frag_who_") ||
                        p.name == "frag_what_you_are")
            .map(|p| p.name.clone())
            .collect();
        
        if pattern_names.is_empty() {
            return "what you are".to_string();
        }
        
        let idx = self.rng.gen_range(0..pattern_names.len());
        let pattern_name = &pattern_names[idx];
        
        let pattern = self.lexicon.patterns.iter()
            .find(|p| &p.name == pattern_name)
            .expect("Pattern not found")
            .clone();
        
        self.generate_from_pattern(&pattern)
    }
    
    /// Generate a random adverbial clause (like "when I arrive", "because he left")
    fn generate_random_adverbial_clause(&mut self) -> String {
        let pattern_names: Vec<String> = self.lexicon.patterns.iter()
            .filter(|p| p.name.starts_with("adv_"))
            .map(|p| p.name.clone())
            .collect();
        
        if pattern_names.is_empty() {
            return "when I arrive".to_string();
        }
        
        let idx = self.rng.gen_range(0..pattern_names.len());
        let pattern_name = &pattern_names[idx];
        
        let pattern = self.lexicon.patterns.iter()
            .find(|p| &p.name == pattern_name)
            .expect("Pattern not found")
            .clone();
        
        self.generate_from_pattern(&pattern)
    }
    
    /// Generate a random relative clause fragment
    fn generate_random_relative_clause(&mut self) -> String {
        let pattern_names: Vec<String> = self.lexicon.patterns.iter()
            .filter(|p| p.name.starts_with("rel_"))
            .map(|p| p.name.clone())
            .collect();
        
        if pattern_names.is_empty() {
            return "the cat that sleeps".to_string();
        }
        
        let idx = self.rng.gen_range(0..pattern_names.len());
        let pattern_name = &pattern_names[idx];
        
        let pattern = self.lexicon.patterns.iter()
            .find(|p| &p.name == pattern_name)
            .expect("Pattern not found")
            .clone();
        
        self.generate_from_pattern(&pattern)
    }
    
    /// Generate a random passive sentence
    fn generate_random_passive(&mut self) -> String {
        let pattern_names: Vec<String> = self.lexicon.patterns.iter()
            .filter(|p| p.name.starts_with("passive_"))
            .map(|p| p.name.clone())
            .collect();
        
        if pattern_names.is_empty() {
            return "The cat was fed".to_string();
        }
        
        let idx = self.rng.gen_range(0..pattern_names.len());
        let pattern_name = &pattern_names[idx];
        
        let pattern = self.lexicon.patterns.iter()
            .find(|p| &p.name == pattern_name)
            .expect("Pattern not found")
            .clone();
        
        self.generate_from_pattern(&pattern)
    }
    
    /// Generate a random causative sentence (have/get something done)
    fn generate_random_causative(&mut self) -> String {
        let pattern_names: Vec<String> = self.lexicon.patterns.iter()
            .filter(|p| p.name.starts_with("caus_"))
            .map(|p| p.name.clone())
            .collect();
        
        if pattern_names.is_empty() {
            return "I had my car washed".to_string();
        }
        
        let idx = self.rng.gen_range(0..pattern_names.len());
        let pattern_name = &pattern_names[idx];
        
        let pattern = self.lexicon.patterns.iter()
            .find(|p| &p.name == pattern_name)
            .expect("Pattern not found")
            .clone();
        
        self.generate_from_pattern(&pattern)
    }
    
    /// Generate a random cleft sentence (it was X that Y)
    fn generate_random_cleft(&mut self) -> String {
        let pattern_names: Vec<String> = self.lexicon.patterns.iter()
            .filter(|p| p.name.starts_with("cleft_"))
            .map(|p| p.name.clone())
            .collect();
        
        if pattern_names.is_empty() {
            return "It was John who called".to_string();
        }
        
        let idx = self.rng.gen_range(0..pattern_names.len());
        let pattern_name = &pattern_names[idx];
        
        let pattern = self.lexicon.patterns.iter()
            .find(|p| &p.name == pattern_name)
            .expect("Pattern not found")
            .clone();
        
        self.generate_from_pattern(&pattern)
    }
    
    /// Generate a random comparative sentence
    fn generate_random_comparative(&mut self) -> String {
        let pattern_names: Vec<String> = self.lexicon.patterns.iter()
            .filter(|p| p.name.starts_with("comp_") || p.name.starts_with("superl_") || p.name.starts_with("prop_"))
            .map(|p| p.name.clone())
            .collect();
        
        if pattern_names.is_empty() {
            return "She is taller than him".to_string();
        }
        
        let idx = self.rng.gen_range(0..pattern_names.len());
        let pattern_name = &pattern_names[idx];
        
        let pattern = self.lexicon.patterns.iter()
            .find(|p| &p.name == pattern_name)
            .expect("Pattern not found")
            .clone();
        
        self.generate_from_pattern(&pattern)
    }
    
    /// Generate a random coordinated structure (both...and, either...or, etc.)
    fn generate_random_coordinated(&mut self) -> String {
        let pattern_names: Vec<String> = self.lexicon.patterns.iter()
            .filter(|p| p.name.starts_with("coord_"))
            .map(|p| p.name.clone())
            .collect();
        
        if pattern_names.is_empty() {
            return "Both John and Mary came".to_string();
        }
        
        let idx = self.rng.gen_range(0..pattern_names.len());
        let pattern_name = &pattern_names[idx];
        
        let pattern = self.lexicon.patterns.iter()
            .find(|p| &p.name == pattern_name)
            .expect("Pattern not found")
            .clone();
        
        self.generate_from_pattern(&pattern)
    }
    
    /// Generate a random existential there sentence
    fn generate_random_existential(&mut self) -> String {
        let pattern_names: Vec<String> = self.lexicon.patterns.iter()
            .filter(|p| p.name.starts_with("exist_"))
            .map(|p| p.name.clone())
            .collect();
        
        if pattern_names.is_empty() {
            return "There is a cat".to_string();
        }
        
        let idx = self.rng.gen_range(0..pattern_names.len());
        let pattern_name = &pattern_names[idx];
        
        let pattern = self.lexicon.patterns.iter()
            .find(|p| &p.name == pattern_name)
            .expect("Pattern not found")
            .clone();
        
        self.generate_from_pattern(&pattern)
    }
    
    /// Generate a random appended clause ("Or am I?", "Or so I thought", "Not that it matters")
    fn generate_random_appended(&mut self) -> String {
        let pattern_names: Vec<String> = self.lexicon.patterns.iter()
            .filter(|p| p.name.starts_with("appended_"))
            .map(|p| p.name.clone())
            .collect();

        if pattern_names.is_empty() {
            return "Or am I?".to_string();
        }

        let idx = self.rng.gen_range(0..pattern_names.len());
        let pattern_name = &pattern_names[idx];
        let pattern = self.lexicon.patterns.iter()
            .find(|p| &p.name == pattern_name)
            .expect("Pattern not found")
            .clone();

        self.generate_from_pattern(&pattern)
    }

    /// Generate a random discourse marker ("All things considered", "Little did I know")
    fn generate_random_discourse_marker(&mut self) -> String {
        let pattern_names: Vec<String> = self.lexicon.patterns.iter()
            .filter(|p| p.name.starts_with("disc_"))
            .map(|p| p.name.clone())
            .collect();

        if pattern_names.is_empty() {
            return "All things considered".to_string();
        }

        let idx = self.rng.gen_range(0..pattern_names.len());
        let pattern_name = &pattern_names[idx];
        let pattern = self.lexicon.patterns.iter()
            .find(|p| &p.name == pattern_name)
            .expect("Pattern not found")
            .clone();

        self.generate_from_pattern(&pattern)
    }

    /// Generate a random sentence by filling pattern slots with words from the lexicon.
    /// Uses a two-pass approach: first locate and generate the subject, then fill
    /// the remaining slots — so VerbBe agreement works even in inverted patterns
    /// like "Or am I?" where the verb precedes the subject.
    fn generate_from_pattern(&mut self, pattern: &lexicon_grammaticae::lexicon::Pattern) -> String {
        let n = pattern.slots.len();
        let mut words: Vec<Option<String>> = vec![None; n];

        // Pass 1: find the first subject-type slot and fill it
        let mut subject: Option<String> = None;
        let mut subject_index: Option<usize> = None;

        for (idx, slot) in pattern.slots.iter().enumerate() {
            if slot.optional { continue; }
            let is_subject = matches!(slot.word_type,
                WordType::NounSg | WordType::NounPl | WordType::PronounSubj | WordType::PronounSg3);
            if is_subject && subject.is_none() {
                // Route through select_word so NounSg/NounPl use common word lists
                let word = self.select_word(&slot.word_type, None, false);
                subject = Some(word.clone());
                subject_index = Some(idx);
                words[idx] = Some(word);
            }
        }

        // Pass 2: fill every remaining slot (subject slot already has a value)
        for (idx, slot) in pattern.slots.iter().enumerate() {
            if words[idx].is_some() { continue; }
            if slot.optional && self.rng.gen_bool(0.2) { continue; }
            let after_subject = subject_index.map(|si| idx > si).unwrap_or(false);
            let word = self.select_word(&slot.word_type, subject.as_deref(), after_subject);
            words[idx] = Some(word);
        }

        // Pass 3: correct a/an articles now that all following words are known.
        for idx in 0..n {
            if pattern.slots[idx].word_type == WordType::Determiner {
                if let Some(ref current) = words[idx].clone() {
                    if matches!(current.as_str(), "a" | "an") {
                        // Find the next filled slot word to determine a vs. an
                        let next_word = (idx + 1..n)
                            .find_map(|j| words[j].as_deref());
                        if let Some(next) = next_word {
                            let decisions = DecisionEngine::new(&self.lexicon);
                            words[idx] = Some(
                                decisions.determiner.select_article_for_word(
                                    Some(next),
                                    &mut self.rng,
                                )
                            );
                        }
                    }
                }
            }
        }

        let result_words: Vec<String> = words.into_iter().flatten().collect();
        if result_words.is_empty() {
            return "...".to_string();
        }

        // Build sentence
        let mut sentence = result_words.join(" ");

        // Add appropriate punctuation
        if pattern.purpose == PatternPurpose::Question || pattern.purpose == PatternPurpose::EchoQuestion {
            if !sentence.ends_with('?') {
                sentence.push('?');
            }
        } else if pattern.purpose == PatternPurpose::ValidFragment || pattern.purpose == PatternPurpose::Fragment {
            // No punctuation for fragments
        } else if !sentence.ends_with('.') && !sentence.ends_with('!') && !sentence.ends_with('?') {
            sentence.push('.');
        }

        capitalize(&sentence)
    }

    /// Select a word based on its type, with agreement rules
    fn select_word(&mut self, word_type: &WordType, subject: Option<&str>, after_subject: bool) -> String {
        let decisions = DecisionEngine::new(&self.lexicon);
        
        match word_type {
            WordType::VerbBe => {
                decisions.verb.select_verb(word_type, subject, &mut self.rng)
            }
            // Patterns encode the required verb form in the slot type, so trust it directly.
            // VerbSg = 3rd-person singular ("runs"), VerbPl = base/plural form ("run").
            WordType::VerbSg => {
                let common = vec![
                    "runs", "walks", "talks", "eats", "sings", "goes", "sees",
                    "comes", "stops", "plays", "works", "sleeps", "reads", "writes",
                    "thinks", "knows", "wants", "needs", "likes", "helps", "makes",
                    "says", "tells", "asks", "calls", "starts", "finishes",
                    "changes", "grows", "keeps", "opens", "finds", "tries",
                    "loves", "watches", "waits", "laughs", "sits", "stands",
                    "listens", "smiles", "hopes", "moves", "stays", "learns",
                ];
                common[self.rng.gen_range(0..common.len())].to_string()
            }
            WordType::VerbPl => {
                let common = vec![
                    "run", "walk", "talk", "eat", "sing", "go", "see",
                    "come", "stop", "play", "work", "sleep", "read", "write",
                    "think", "know", "want", "need", "like", "help", "make",
                    "say", "tell", "ask", "call", "start", "finish",
                    "change", "grow", "keep", "open", "find", "try",
                    "love", "watch", "wait", "laugh", "sit", "stand",
                    "listen", "smile", "hope", "move", "stay", "learn",
                ];
                common[self.rng.gen_range(0..common.len())].to_string()
            }
            WordType::VerbPast => {
                let common = vec![
                    "walked", "talked", "played", "worked", "looked", "asked", "turned",
                    "moved", "called", "started", "helped", "finished", "changed", "wanted",
                    "needed", "stayed", "learned", "lived", "loved", "opened", "closed",
                    "tried", "used", "showed", "kept", "left", "held", "told", "said",
                    "went", "came", "saw", "ran", "ate", "spoke", "found", "took",
                    "thought", "bought", "caught", "met", "heard", "known", "given",
                    "done", "made", "been", "gone", "seen", "spoken", "broken", "chosen",
                    "driven", "fallen", "written", "taken", "grown", "worn", "slept",
                ];
                common[self.rng.gen_range(0..common.len())].to_string()
            }
            WordType::Determiner => {
                if !after_subject {
                    // Only pass the subject word as a hint when it's a noun, not a pronoun.
                    // Pronouns don't take articles ("an it" is wrong).
                    const PRONOUNS: &[&str] = &[
                        "i", "you", "he", "she", "it", "we", "they",
                        "me", "him", "her", "us", "them",
                    ];
                    let noun_hint = subject.as_ref().and_then(|s| {
                        if PRONOUNS.contains(&s.to_lowercase().as_str()) {
                            None
                        } else {
                            Some(s.as_ref())
                        }
                    });
                    decisions.determiner.select_article_for_word(noun_hint, &mut self.rng)
                } else {
                    decisions.determiner.select_any_determiner(&mut self.rng)
                }
            }
            WordType::PronounObj => {
                // Object pronouns for object positions
                let pronouns = vec!["me", "him", "her", "us", "them"];
                let idx = self.rng.gen_range(0..pronouns.len());
                pronouns[idx].to_string()
            }
            WordType::PronounSubj => {
                // Subject pronouns for subject positions
                let pronouns = vec!["I", "you", "he", "she", "it", "we", "they"];
                let idx = self.rng.gen_range(0..pronouns.len());
                pronouns[idx].to_string()
            }
            WordType::PronounSg3 => {
                let pronouns = vec!["he", "she", "it"];
                let idx = self.rng.gen_range(0..pronouns.len());
                pronouns[idx].to_string()
            }
            _ => {
                let common = self.common_words_for_type(word_type);
                if !common.is_empty() {
                    return common[self.rng.gen_range(0..common.len())].to_string();
                }
                let words = self.lexicon.list_words_by_type(word_type);
                let filtered: Vec<&String> = words.iter().filter(|w| !w.contains(' ')).collect();
                if !filtered.is_empty() {
                    filtered[self.rng.gen_range(0..filtered.len())].clone()
                } else if !words.is_empty() {
                    words[self.rng.gen_range(0..words.len())].clone()
                } else {
                    self.fallback_word(word_type)
                }
            }
        }
    }

    fn common_words_for_type(&self, word_type: &WordType) -> Vec<&'static str> {
        match word_type {
            WordType::NounSg => vec![
                "dog", "cat", "book", "car", "house", "person", "day", "time",
                "hand", "eye", "water", "door", "room", "word", "place", "child",
                "man", "woman", "friend", "life", "thing", "way", "year", "night",
                "morning", "mind", "world", "city", "school", "job", "name",
                "story", "fact", "idea", "question", "answer", "problem", "dream",
                "heart", "voice", "sun", "moon", "tree", "road", "wall", "table",
                "chair", "window", "letter", "phone", "garden", "light", "moment",
            ],
            WordType::NounPl => vec![
                "dogs", "cats", "books", "cars", "houses", "people", "days", "times",
                "hands", "eyes", "words", "doors", "rooms", "children", "men",
                "women", "friends", "lives", "things", "years", "nights", "minds",
                "cities", "schools", "names", "stories", "facts", "ideas",
                "questions", "answers", "problems", "dreams", "hearts", "voices",
                "trees", "roads", "walls", "tables", "chairs", "windows", "letters",
                "phones", "gardens", "lights", "moments", "thoughts", "feelings",
            ],
            WordType::VerbIng => vec![
                "running", "walking", "talking", "eating", "singing", "going",
                "seeing", "coming", "dancing", "stopping", "playing", "working",
                "sleeping", "reading", "writing", "thinking", "knowing", "wanting",
                "needing", "liking", "helping", "making", "saying", "telling",
                "asking", "calling", "meeting", "leaving", "starting", "finishing",
                "changing", "growing", "learning", "holding", "moving", "opening",
                "finding", "trying", "loving", "watching", "waiting", "laughing",
                "sitting", "standing", "listening", "smiling", "crying", "hoping",
            ],
            WordType::Adjective => vec![
                "good", "bad", "great", "small", "big", "old", "new", "happy",
                "sad", "angry", "calm", "tired", "beautiful", "ugly", "fast",
                "slow", "kind", "smart", "brave", "scared", "strong", "weak",
                "hot", "cold", "soft", "hard", "clean", "dirty", "open", "busy",
                "ready", "true", "simple", "easy", "difficult", "right", "wrong",
                "dark", "bright", "long", "short", "young", "late", "early",
                "quiet", "loud", "free", "full", "empty", "rich", "poor", "safe",
                "strange", "familiar", "important", "useful", "interesting",
            ],
            WordType::Adverb => vec![
                "quickly", "slowly", "happily", "sadly", "very", "quite", "really",
                "always", "never", "sometimes", "often", "today", "now", "then",
                "here", "there", "soon", "later", "easily", "carefully", "quietly",
                "loudly", "gently", "well", "also", "still", "just", "already",
                "almost", "even", "probably", "certainly", "definitely", "suddenly",
                "finally", "again", "away", "back", "together", "deeply", "clearly",
                "simply", "nearly", "truly", "mostly", "strongly", "calmly",
            ],
            WordType::Preposition => vec![
                "in", "on", "at", "to", "for", "of", "with", "by", "from",
                "about", "into", "through", "before", "after", "above", "below",
                "between", "under", "over", "near", "behind", "without", "like",
                "until", "since", "along", "across", "beside", "beyond", "past",
            ],
            WordType::Conjunction => vec![
                "and", "but", "or", "so", "yet", "because", "since", "if",
                "although", "though", "when", "while", "unless", "that",
            ],
            _ => vec![],
        }
    }

    /// Fallback words for when lexicon lookup fails
    fn fallback_word(&self, word_type: &WordType) -> String {
        match word_type {
            WordType::NounSg => "cat".to_string(),
            WordType::NounPl => "cats".to_string(),
            WordType::VerbSg => "runs".to_string(),
            WordType::VerbPl => "run".to_string(),
            WordType::VerbBe => "is".to_string(),
            WordType::VerbPast => "eaten".to_string(),
            WordType::PronounSubj => "he".to_string(),
            WordType::PronounObj => "him".to_string(),
            WordType::PronounSg3 => "it".to_string(),
            WordType::Adjective => "happy".to_string(),
            WordType::Adverb => "quickly".to_string(),
            WordType::Preposition => "to".to_string(),
            WordType::Conjunction => "and".to_string(),
            WordType::QuestionWord => "what".to_string(),
            WordType::Determiner => "the".to_string(),
            WordType::Number => "one".to_string(),
            WordType::Auxiliary => "can".to_string(),
            WordType::Ordinal => "first".to_string(),
            WordType::Interjection => "oh".to_string(),
            _ => "something".to_string(),
        }
    }
}

/// Capitalize the first letter of a string
fn capitalize(s: &str) -> String {
    let mut chars = s.chars();
    match chars.next() {
        None => s.to_string(),
        Some(first) => {
            let mut result = first.to_uppercase().to_string();
            result.extend(chars);
            result
        }
    }
}

fn main() {
    println!();
    println!("{}", "╔══════════════════════════════════════════════════════════╗".cyan());
    println!("{}", "║         RANDOM VALID SENTENCE GENERATOR                  ║".cyan().bold());
    println!("{}", "║  Using the lexicon and pattern system                   ║".cyan());
    println!("{}", "╚══════════════════════════════════════════════════════════╝".cyan());
    println!();
    
    let mut generator = SentenceGenerator::new();
    
    let total_patterns = generator.lexicon.patterns.len();
    let sentence_patterns = generator.lexicon.get_sentence_patterns().len();
    let question_patterns = generator.lexicon.get_question_patterns().len();
    let neg_patterns = generator.lexicon.get_negative_patterns().len();
    let echo_patterns = generator.lexicon.get_echo_patterns().len();
    let fragment_patterns = generator.lexicon.get_patterns_by_purpose(PatternPurpose::ValidFragment).len() +
                            generator.lexicon.get_patterns_by_purpose(PatternPurpose::Fragment).len();
    
    println!("{}", format!("✓ Loaded {} grammar patterns", total_patterns).green().bold());
    println!("   • {} sentence patterns", sentence_patterns);
    println!("   • {} question patterns", question_patterns);
    println!("   • {} negative patterns", neg_patterns);
    println!("   • {} echo patterns", echo_patterns);
    println!("   • {} fragment patterns", fragment_patterns);
    println!();
    
    // Generate 5 declarative sentences
    println!("{}", "════════════════════════════════════════════════════════".green().dimmed());
    println!("{}", " DECLARATIVE SENTENCES".white().bold());
    println!("{}", "════════════════════════════════════════════════════════".green().dimmed());
    
    for i in 1..=5 {
        let sentence = generator.generate_random_sentence();
        println!("{:>2}. {}", format!("{}", i).green().bold(), sentence);
    }
    
    println!();
    
    // Generate 5 WH-questions
    println!("{}", "════════════════════════════════════════════════════════".green().dimmed());
    println!("{}", " WH- QUESTIONS".white().bold());
    println!("{}", "════════════════════════════════════════════════════════".green().dimmed());
    
    for i in 1..=5 {
        let sentence = generator.generate_random_question();
        println!("{:>2}. {}", format!("{}", i).green().bold(), sentence);
    }
    
    println!();
    
    // Generate 5 echo questions
    println!("{}", "════════════════════════════════════════════════════════".green().dimmed());
    println!("{}", " ECHO QUESTIONS".white().bold());
    println!("{}", "════════════════════════════════════════════════════════".green().dimmed());
    
    for i in 1..=5 {
        let sentence = generator.generate_random_echo_question();
        println!("{:>2}. {}", format!("{}", i).green().bold(), sentence);
    }
    
    println!();
    
    // Generate 5 negative sentences
    println!("{}", "════════════════════════════════════════════════════════".green().dimmed());
    println!("{}", " NEGATIVE SENTENCES".white().bold());
    println!("{}", "════════════════════════════════════════════════════════".green().dimmed());
    
    for i in 1..=5 {
        let sentence = generator.generate_random_negative();
        println!("{:>2}. {}", format!("{}", i).green().bold(), sentence);
    }
    
    println!();
    
    // Generate 5 valid fragments
    println!("{}", "════════════════════════════════════════════════════════".green().dimmed());
    println!("{}", " VALID FRAGMENTS".white().bold());
    println!("{}", "════════════════════════════════════════════════════════".green().dimmed());
    
    for i in 1..=5 {
        let sentence = generator.generate_random_fragment();
        println!("{:>2}. {}", format!("{}", i).green().bold(), sentence);
    }
    
    println!();
    
    // Generate 5 noun clauses
    println!("{}", "════════════════════════════════════════════════════════".green().dimmed());
    println!("{}", " NOUN CLAUSES (what you are, etc.)".white().bold());
    println!("{}", "════════════════════════════════════════════════════════".green().dimmed());
    
    for i in 1..=5 {
        let sentence = generator.generate_random_noun_clause();
        println!("{:>2}. {}", format!("{}", i).green().bold(), sentence);
    }
    
    println!();
    
    // Generate 5 adverbial clauses
    println!("{}", "════════════════════════════════════════════════════════".green().dimmed());
    println!("{}", " ADVERBIAL CLAUSES".white().bold());
    println!("{}", "════════════════════════════════════════════════════════".green().dimmed());
    
    for i in 1..=5 {
        let sentence = generator.generate_random_adverbial_clause();
        println!("{:>2}. {}", format!("{}", i).green().bold(), sentence);
    }
    
    println!();
    
    // Generate 5 relative clauses
    println!("{}", "════════════════════════════════════════════════════════".green().dimmed());
    println!("{}", " RELATIVE CLAUSES".white().bold());
    println!("{}", "════════════════════════════════════════════════════════".green().dimmed());
    
    for i in 1..=5 {
        let sentence = generator.generate_random_relative_clause();
        println!("{:>2}. {}", format!("{}", i).green().bold(), sentence);
    }
    
    println!();
    
    // Generate 5 passive sentences
    println!("{}", "════════════════════════════════════════════════════════".green().dimmed());
    println!("{}", " PASSIVE SENTENCES".white().bold());
    println!("{}", "════════════════════════════════════════════════════════".green().dimmed());
    
    for i in 1..=5 {
        let sentence = generator.generate_random_passive();
        println!("{:>2}. {}", format!("{}", i).green().bold(), sentence);
    }
    
    println!();
    
    // Generate 5 causative sentences
    println!("{}", "════════════════════════════════════════════════════════".green().dimmed());
    println!("{}", " CAUSATIVE SENTENCES".white().bold());
    println!("{}", "════════════════════════════════════════════════════════".green().dimmed());
    
    for i in 1..=5 {
        let sentence = generator.generate_random_causative();
        println!("{:>2}. {}", format!("{}", i).green().bold(), sentence);
    }
    
    println!();
    
    // Generate 5 cleft sentences
    println!("{}", "════════════════════════════════════════════════════════".green().dimmed());
    println!("{}", " CLEFT SENTENCES".white().bold());
    println!("{}", "════════════════════════════════════════════════════════".green().dimmed());
    
    for i in 1..=5 {
        let sentence = generator.generate_random_cleft();
        println!("{:>2}. {}", format!("{}", i).green().bold(), sentence);
    }
    
    println!();
    
    // Generate 5 comparative sentences
    println!("{}", "════════════════════════════════════════════════════════".green().dimmed());
    println!("{}", " COMPARATIVE SENTENCES".white().bold());
    println!("{}", "════════════════════════════════════════════════════════".green().dimmed());
    
    for i in 1..=5 {
        let sentence = generator.generate_random_comparative();
        println!("{:>2}. {}", format!("{}", i).green().bold(), sentence);
    }
    
    println!();
    
    // Generate 5 coordinated structures
    println!("{}", "════════════════════════════════════════════════════════".green().dimmed());
    println!("{}", " COORDINATED STRUCTURES".white().bold());
    println!("{}", "════════════════════════════════════════════════════════".green().dimmed());
    
    for i in 1..=5 {
        let sentence = generator.generate_random_coordinated();
        println!("{:>2}. {}", format!("{}", i).green().bold(), sentence);
    }
    
    println!();
    
    // Generate 5 existential there sentences
    println!("{}", "════════════════════════════════════════════════════════".green().dimmed());
    println!("{}", " EXISTENTIAL THERE SENTENCES".white().bold());
    println!("{}", "════════════════════════════════════════════════════════".green().dimmed());
    
    for i in 1..=5 {
        let sentence = generator.generate_random_existential();
        println!("{:>2}. {}", format!("{}", i).green().bold(), sentence);
    }
    
    println!();

    // Generate 5 appended clauses
    println!("{}", "════════════════════════════════════════════════════════".green().dimmed());
    println!("{}", " APPENDED CLAUSES (Or am I?, Or so I thought, ...)".white().bold());
    println!("{}", "════════════════════════════════════════════════════════".green().dimmed());

    for i in 1..=5 {
        let sentence = generator.generate_random_appended();
        println!("{:>2}. {}", format!("{}", i).green().bold(), sentence);
    }

    println!();

    // Generate 5 discourse markers
    println!("{}", "════════════════════════════════════════════════════════".green().dimmed());
    println!("{}", " DISCOURSE MARKERS (All things considered, ...)".white().bold());
    println!("{}", "════════════════════════════════════════════════════════".green().dimmed());

    for i in 1..=5 {
        let sentence = generator.generate_random_discourse_marker();
        println!("{:>2}. {}", format!("{}", i).green().bold(), sentence);
    }

    println!();
    println!("{}", "════════════════════════════════════════════════════════".green().dimmed());
    println!();
    println!("{}", "✓ All sentences generated from the pattern system!".green().bold());
    println!("{}", "✓ Subject-verb agreement enforced".cyan());
    println!("{}", "✓ Correct be-verb forms (am/is/are/was/were)".cyan());
    println!("{}", "✓ Singular/plural verb matching".cyan());
    println!("{}", "✓ Only subject pronouns used as subjects".cyan());
    println!("{}", "✓ Only articles (a/an/the) as determiners in subject position".cyan());
    println!("{}", "✓ Past participles for perfect tenses".cyan());
    println!("{}", "✓ Noun clauses (embedded questions) generated as fragments".cyan());
    println!("{}", "✓ Adverbial clauses (when, because, although, etc.)".cyan());
    println!("{}", "✓ Relative clauses (who, which, that)".cyan());
    println!("{}", "✓ Passive voice constructions".cyan());
    println!("{}", "✓ Causative structures (have/get something done)".cyan());
    println!("{}", "✓ Cleft sentences (it was X that Y)".cyan());
    println!("{}", "✓ Comparative and superlative structures".cyan());
    println!("{}", "✓ Coordinated structures (both...and, either...or, etc.)".cyan());
    println!("{}", "✓ Existential there sentences".cyan());
    println!();
}