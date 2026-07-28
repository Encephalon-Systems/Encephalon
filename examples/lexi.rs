// examples/lexi.rs - Grammar-Aware Chatbot with Voice Support

use colored::*;
use lexicon_grammaticae::lexicon::{Lexicon, WordType};
use lexicon_grammaticae::patterns::init_patterns;
use lexicon_grammaticae::patterns::show_patterns;
use lexicon_grammaticae::validator::{Validator, ValidationResult, ValidationDetails};
use std::io::{self, Write};
use std::collections::HashMap;
use std::sync::Mutex;
use std::process::Command;
use once_cell::sync::Lazy;
use rand::Rng;
use std::thread::sleep;
use std::time::Duration;

// Conversation state tracking
#[derive(Debug, Clone)]
struct ConversationState {
    user_mood: Option<String>,
    questions_asked: Vec<String>,
    last_grammar_result: Option<bool>,
    last_wh_question: Option<String>,
}

impl ConversationState {
    fn new() -> Self {
        Self {
            user_mood: None,
            questions_asked: Vec::new(),
            last_grammar_result: None,
            last_wh_question: None,
        }
    }
}

// Conversation memory with persistent storage
struct ConversationMemory {
    user_name: Option<String>,
    context: HashMap<String, String>,
    interaction_count: u32,
    state: ConversationState,
    voice_enabled: bool,
    voice_rate: f32,
    voice_pitch: i32,
    last_word_analyzed: Option<String>,
}

impl ConversationMemory {
    fn new() -> Self {
        Self {
            user_name: None,
            context: HashMap::new(),
            interaction_count: 0,
            state: ConversationState::new(),
            voice_enabled: true,
            voice_rate: 1.0,
            voice_pitch: 40,
            last_word_analyzed: None,
        }
    }
    
    fn update_mood(&mut self, mood: &str) {
        self.state.user_mood = Some(mood.to_string());
        self.context.insert("last_mood".to_string(), mood.to_string());
    }
    
    fn record_grammar_result(&mut self, is_grammatical: bool) {
        self.state.last_grammar_result = Some(is_grammatical);
    }
    
    fn record_wh_question(&mut self, qtype: &str) {
        self.state.last_wh_question = Some(qtype.to_string());
        self.state.questions_asked.push(qtype.to_string());
    }
    
    fn toggle_voice(&mut self) {
        self.voice_enabled = !self.voice_enabled;
    }
    
    fn set_voice_rate(&mut self, rate: f32) {
        self.voice_rate = rate.clamp(0.5, 2.0);
    }
    
    fn set_voice_pitch(&mut self, pitch: i32) {
        self.voice_pitch = pitch.clamp(-50, 50);
    }
    
    fn record_word_analysis(&mut self, word: &str) {
        self.last_word_analyzed = Some(word.to_string());
    }
}

static MEMORY: Lazy<Mutex<ConversationMemory>> = Lazy::new(|| {
    Mutex::new(ConversationMemory::new())
});

// Voice manager using espeak
struct VoiceManager {
    available: bool,
    has_aplay: bool,
}

impl VoiceManager {
    fn new() -> Self {
        let espeak_available = Command::new("which")
            .arg("espeak")
            .output()
            .map(|output| output.status.success())
            .unwrap_or(false);
        
        let aplay_available = Command::new("which")
            .arg("aplay")
            .output()
            .map(|output| output.status.success())
            .unwrap_or(false);
        
        let available = espeak_available;
        
        if available {
            println!("{}", "✓ Voice system ready (espeak)".green());
            if aplay_available {
                println!("{}", "   Using aplay for audio output".dimmed());
            }
        } else {
            println!("{}", "⚠ Voice not available. Install espeak: sudo apt-get install espeak".yellow());
        }
        
        Self { available, has_aplay: aplay_available }
    }
    
    fn speak(&self, text: &str) {
        if !self.available {
            return;
        }
        
        let (rate, pitch, enabled) = {
            if let Ok(memory) = MEMORY.lock() {
                if !memory.voice_enabled {
                    return;
                }
                let espeak_rate = (memory.voice_rate * 100.0 + 75.0) as i32;
                let rate = espeak_rate.clamp(80, 450);
                let pitch = 50 + memory.voice_pitch;
                let pitch_clamped = pitch.clamp(0, 99);
                (rate, pitch_clamped, memory.voice_enabled)
            } else {
                return;
            }
        };
        
        if !enabled {
            return;
        }
        
        if self.has_aplay {
            let _ = Command::new("sh")
                .arg("-c")
                .arg(format!(
                    "espeak -p {} -s {} \"{}\" --stdout | aplay -q 2>/dev/null",
                    pitch, rate, text
                ))
                .output();
        } else {
            let _ = Command::new("espeak")
                .arg("-p")
                .arg(pitch.to_string())
                .arg("-s")
                .arg(rate.to_string())
                .arg(text)
                .output();
        }
    }
    
    fn is_available(&self) -> bool {
        self.available
    }
}

static VOICE: Lazy<VoiceManager> = Lazy::new(|| VoiceManager::new());

// Enhanced intent classification
#[derive(Debug, PartialEq)]
enum Intent {
    Greeting,
    Farewell,
    Help,
    NameQuestion,
    NameProvide(String),
    Feeling(String),
    GrammarQuestion,
    GrammarCheck,
    Joke,
    Compliment,
    ThankYou,
    SynonymQuestion(String),
    AntonymQuestion(String),
    WordMeaningQuestion(String),
    QuestionAboutBot,
    WhatCanYouDo,
    WhatQuestion(String),
    WhereQuestion(String),
    WhenQuestion(String),
    WhyQuestion(String),
    WhoQuestion(String),
    HowQuestion(String),
    WhichQuestion(String),
    EchoQuestion(String),
    Statement(String),
    Unknown,
}

struct Chatbot {
    lexicon: Lexicon,
    responses: HashMap<String, Vec<String>>,
    jokes: Vec<String>,
}

impl Chatbot {
    fn new() -> Self {
        let mut lexicon = Lexicon::new();
        lexicon.load_all();
        init_patterns(&mut lexicon);

        let mut responses = HashMap::new();
        
        // Greeting responses
        responses.insert("greeting".to_string(), vec![
            "Hello! How are you feeling today?".to_string(),
            "Hi there! Great to see you again!".to_string(),
            "Hey! Ready for another great conversation?".to_string(),
        ]);
        
        // Farewell responses
        responses.insert("farewell".to_string(), vec![
            "Goodbye! Come back anytime!".to_string(),
            "Take care! It was wonderful chatting with you!".to_string(),
            "Until next time! Keep smiling!".to_string(),
        ]);
        
        // Name handling
        responses.insert("ask_name".to_string(), vec![
            "I'm Lexi! What's your name?".to_string(),
            "My name is Lexi, your grammar companion! And you are?".to_string(),
        ]);
        
        responses.insert("got_name".to_string(), vec![
            "Nice to meet you, {}! That's a great name!".to_string(),
            "Hello {}, wonderful to have you here!".to_string(),
        ]);
        
        // Grammar-related responses
        responses.insert("grammar_correct".to_string(), vec![
            "✓ Your grammar looks perfect! That sentence follows English rules correctly.".to_string(),
            "✓ Great sentence! Everything is grammatically sound.".to_string(),
        ]);
        
        responses.insert("grammar_incorrect".to_string(), vec![
            "⚠ I noticed something off with the grammar. Want me to explain?".to_string(),
            "⚠ That sentence has some grammar issues. Would you like help fixing it?".to_string(),
        ]);
        
        responses.insert("grammar_question".to_string(), vec![
            "I can validate grammar! Your sentence should follow subject-verb agreement and proper structure. I know {} patterns — want me to check something?".to_string(),
        ]);
        
        // Synonym/Antonym responses
        responses.insert("synonym_response".to_string(), vec![
            "The word '{}' has synonyms like: {}. Want to know more?".to_string(),
        ]);
        
        responses.insert("antonym_response".to_string(), vec![
            "Antonyms for '{}' include: {}. Opposites are fascinating, aren't they?".to_string(),
        ]);
        
        responses.insert("no_synonyms".to_string(), vec![
            "I don't have synonym information for '{}' yet. Try another word like 'happy', 'run', or 'big'!".to_string(),
        ]);
        
        responses.insert("word_meaning".to_string(), vec![
            "The word '{}' is a multi-definition word with {} possible parts of speech.".to_string(),
        ]);
        
        // WH-Question responses
        responses.insert("what_question".to_string(), vec![
            "Great 'what' question! 'What' asks about things, actions, or information.".to_string(),
        ]);
        
        responses.insert("where_question".to_string(), vec![
            "Nice 'where' question! 'Where' asks about location or place.".to_string(),
        ]);
        
        responses.insert("when_question".to_string(), vec![
            "Good 'when' question! 'When' asks about time.".to_string(),
        ]);
        
        responses.insert("why_question".to_string(), vec![
            "Excellent 'why' question! 'Why' asks for reasons or explanations.".to_string(),
        ]);
        
        responses.insert("who_question".to_string(), vec![
            "Great 'who' question! 'Who' asks about people or persons.".to_string(),
        ]);
        
        responses.insert("how_question".to_string(), vec![
            "Nice 'how' question! 'How' asks about manner, condition, or degree.".to_string(),
        ]);
        
        responses.insert("which_question".to_string(), vec![
            "Good 'which' question! 'Which' asks about choices between options.".to_string(),
        ]);
        
        responses.insert("echo_question".to_string(), vec![
            "Nice echo question! That's when you repeat part of what someone said to ask for clarification.".to_string(),
        ]);
        
        responses.insert("how_are_you".to_string(), vec![
            "I'm doing wonderfully, thanks for asking! How about yourself?".to_string(),
            "All systems operational! How are you today?".to_string(),
        ]);
        
        responses.insert("what_can_you_do".to_string(), vec![
            "I can validate grammar, tell jokes, and chat naturally! I understand {} grammar patterns.".to_string(),
        ]);
        
        // Joke responses
        responses.insert("joke_response".to_string(), vec![
            "Here's one for you: {} Want another one?".to_string(),
        ]);
        
        responses.insert("compliment".to_string(), vec![
            "Thank you! That's very kind!".to_string(),
        ]);
        
        responses.insert("thank_you".to_string(), vec![
            "You're very welcome!".to_string(),
        ]);
        
        responses.insert("statement".to_string(), vec![
            "Interesting! Tell me more about that.".to_string(),
            "I see. What else comes to mind on that topic?".to_string(),
        ]);
        
        responses.insert("help".to_string(), vec![
            "I'm here to chat! Try:\n  • Saying hello\n  • Telling me how you feel\n  • Asking for a joke\n  • WH-questions: what, where, when, why, who, which, how\n  • Echo questions: 'You went where?'\n  • Word analysis: 'synonyms for happy', 'antonyms of hot'\n  • Typing :voice to toggle voice\n  • Typing :patterns to see grammar patterns\n  • Typing :quit to exit".to_string(),
        ]);
        
        responses.insert("default".to_string(), vec![
            "That's interesting! Can you tell me more about that?".to_string(),
            "I'm fascinated! What else can you share?".to_string(),
        ]);
        
        // Jokes collection
        let jokes = vec![
            "Why don't scientists trust atoms? Because they make up everything!".to_string(),
            "Why did the scarecrow win an award? He was outstanding in his field!".to_string(),
            "What do you call a fake noodle? An impasta!".to_string(),
            "Why did the grammarian go to jail? He was caught using too many commas!".to_string(),
            "What do you call a bear with no teeth? A gummy bear!".to_string(),
        ];
        
        Self { lexicon, responses, jokes }
    }
    
    fn classify_intent(&self, input: &str) -> Intent {
        let lower = input.to_lowercase();
        
        // Farewell
        if lower.contains("bye") || lower.contains("goodbye") {
            return Intent::Farewell;
        }
        
        // Help
        if lower == "help" || lower == "what can you do" {
            return Intent::Help;
        }
        
        // Grammar check request
        if lower.contains("check grammar") {
            return Intent::GrammarCheck;
        }
        
        // Word analysis - synonyms
        if lower.starts_with("synonyms for ") {
            let word = lower.replace("synonyms for ", "").trim().to_string();
            if !word.is_empty() {
                return Intent::SynonymQuestion(word);
            }
        }
        
        // Word analysis - antonyms
        if lower.starts_with("antonyms for ") || lower.starts_with("opposite of ") {
            let word = lower.replace("antonyms for ", "").replace("opposite of ", "").trim().to_string();
            if !word.is_empty() {
                return Intent::AntonymQuestion(word);
            }
        }
        
        // Word analysis - define
        if lower.starts_with("define ") {
            let word = lower.replace("define ", "").trim().to_string();
            if !word.is_empty() {
                return Intent::WordMeaningQuestion(word);
            }
        }
        
        // Joke request
        if lower.contains("joke") {
            return Intent::Joke;
        }
        
        // Thank you
        if lower.contains("thank") {
            return Intent::ThankYou;
        }
        
        // Compliments
        if (lower.contains("you are") || lower.contains("you're")) && 
           (lower.contains("smart") || lower.contains("great")) {
            return Intent::Compliment;
        }
        
        // Greetings
        if lower.contains("hello") || lower.contains("hi") || lower.contains("hey") {
            return Intent::Greeting;
        }
        
        // How are you
        if lower.contains("how are you") {
            return Intent::QuestionAboutBot;
        }
        
        // What/who are you
        if lower.contains("what are you") || lower.contains("who are you") {
            return Intent::WhatCanYouDo;
        }
        
        // Name questions
        if lower.contains("what") && lower.contains("name") {
            return Intent::NameQuestion;
        }
        
        // User provides name
        if lower.contains("my name is") {
            let parts: Vec<&str> = lower.split_whitespace().collect();
            if parts.len() > 3 {
                let name = parts[3].trim_end_matches(&[',', '.', '!', '?']);
                return Intent::NameProvide(name.to_string());
            }
        }
        
        // Feeling detection
        if lower.contains("i feel") || lower.contains("i'm feeling") {
            if lower.contains("good") || lower.contains("great") {
                return Intent::Feeling("good".to_string());
            } else if lower.contains("happy") {
                return Intent::Feeling("happy".to_string());
            } else if lower.contains("sad") {
                return Intent::Feeling("sad".to_string());
            } else if lower.contains("tired") {
                return Intent::Feeling("tired".to_string());
            }
        }
        
        if lower.contains("i'm happy") {
            return Intent::Feeling("happy".to_string());
        }
        if lower.contains("i'm sad") {
            return Intent::Feeling("sad".to_string());
        }
        
        // Echo question detection
        if self.is_echo_question(&lower) {
            return Intent::EchoQuestion(lower);
        }
        
        // WH-Question detection
        if lower.starts_with("what ") {
            return Intent::WhatQuestion(lower);
        }
        if lower.starts_with("where ") {
            return Intent::WhereQuestion(lower);
        }
        if lower.starts_with("when ") {
            return Intent::WhenQuestion(lower);
        }
        if lower.starts_with("why ") {
            return Intent::WhyQuestion(lower);
        }
        if lower.starts_with("who ") {
            return Intent::WhoQuestion(lower);
        }
        if lower.starts_with("how ") {
            return Intent::HowQuestion(lower);
        }
        if lower.starts_with("which ") {
            return Intent::WhichQuestion(lower);
        }
        
        // Grammar question
        if lower.contains("grammar") {
            return Intent::GrammarQuestion;
        }
        
        // Default to statement for longer inputs
        if input.len() > 3 {
            return Intent::Statement(input.to_string());
        }
        
        Intent::Unknown
    }
    
    fn is_echo_question(&self, text: &str) -> bool {
        let words: Vec<&str> = text.split_whitespace().collect();
        
        // Pattern: "You went where?" - last word is WH-word
        if words.len() >= 3 {
            let last_word = words[words.len() - 1];
            let wh_words = ["what", "where", "when", "why", "who", "how"];
            
            if wh_words.contains(&last_word) {
                let pronouns = ["i", "you", "he", "she", "it", "we", "they"];
                if pronouns.contains(&words[0]) {
                    return true;
                }
            }
        }
        
        false
    }
    
    fn generate_response(&self, intent: Intent, grammar_ok: bool) -> String {
        let mut rng = rand::thread_rng();
        
        match intent {
            Intent::Greeting => {
                if let Ok(mut memory) = MEMORY.lock() {
                    memory.interaction_count += 1;
                    if let Some(name) = memory.user_name.clone() {
                        let responses = vec![
                            format!("Hey {}! Good to see you again!", name),
                            format!("Hello {}! How's everything going?", name),
                        ];
                        let idx = rng.gen_range(0..responses.len());
                        return responses[idx].clone();
                    }
                }
                let responses = self.responses.get("greeting").unwrap();
                let idx = rng.gen_range(0..responses.len());
                responses[idx].clone()
            }
            
            Intent::Farewell => {
                let responses = self.responses.get("farewell").unwrap();
                let idx = rng.gen_range(0..responses.len());
                responses[idx].clone()
            }
            
            Intent::Help => {
                let responses = self.responses.get("help").unwrap();
                responses[0].clone()
            }
            
            Intent::GrammarCheck => {
                if let Ok(mut memory) = MEMORY.lock() {
                    memory.record_grammar_result(grammar_ok);
                }
                let key = if grammar_ok { "grammar_correct" } else { "grammar_incorrect" };
                let responses = self.responses.get(key).unwrap();
                let idx = rng.gen_range(0..responses.len());
                responses[idx].clone()
            }
            
            Intent::SynonymQuestion(word) => {
                let synonyms = self.lexicon.synonyms(&word);
                if let Ok(mut memory) = MEMORY.lock() {
                    memory.record_word_analysis(&word);
                }
                if !synonyms.is_empty() {
                    let responses = self.responses.get("synonym_response").unwrap();
                    let idx = rng.gen_range(0..responses.len());
                    responses[idx]
                        .replacen("{}", &word, 1)
                        .replacen("{}", &synonyms.join(", "), 1)
                } else {
                    let responses = self.responses.get("no_synonyms").unwrap();
                    let idx = rng.gen_range(0..responses.len());
                    responses[idx].replace("{}", &word)
                }
            }
            
            Intent::AntonymQuestion(word) => {
                let antonyms = self.lexicon.antonyms(&word);
                if let Ok(mut memory) = MEMORY.lock() {
                    memory.record_word_analysis(&word);
                }
                if !antonyms.is_empty() {
                    let responses = self.responses.get("antonym_response").unwrap();
                    let idx = rng.gen_range(0..responses.len());
                    responses[idx]
                        .replacen("{}", &word, 1)
                        .replacen("{}", &antonyms.join(", "), 1)
                } else {
                    let responses = self.responses.get("no_synonyms").unwrap();
                    let idx = rng.gen_range(0..responses.len());
                    responses[idx].replace("{}", &word)
                }
            }
            
            Intent::WordMeaningQuestion(word) => {
                if let Ok(mut memory) = MEMORY.lock() {
                    memory.record_word_analysis(&word);
                }
                self.describe_word(&word)
            }
            
            Intent::WhatQuestion(_) => {
                if let Ok(mut memory) = MEMORY.lock() {
                    memory.record_wh_question("what");
                }
                let responses = self.responses.get("what_question").unwrap();
                let idx = rng.gen_range(0..responses.len());
                responses[idx].clone()
            }
            
            Intent::WhereQuestion(_) => {
                if let Ok(mut memory) = MEMORY.lock() {
                    memory.record_wh_question("where");
                }
                let responses = self.responses.get("where_question").unwrap();
                let idx = rng.gen_range(0..responses.len());
                responses[idx].clone()
            }
            
            Intent::WhenQuestion(_) => {
                if let Ok(mut memory) = MEMORY.lock() {
                    memory.record_wh_question("when");
                }
                let responses = self.responses.get("when_question").unwrap();
                let idx = rng.gen_range(0..responses.len());
                responses[idx].clone()
            }
            
            Intent::WhyQuestion(_) => {
                if let Ok(mut memory) = MEMORY.lock() {
                    memory.record_wh_question("why");
                }
                let responses = self.responses.get("why_question").unwrap();
                let idx = rng.gen_range(0..responses.len());
                responses[idx].clone()
            }
            
            Intent::WhoQuestion(_) => {
                if let Ok(mut memory) = MEMORY.lock() {
                    memory.record_wh_question("who");
                }
                let responses = self.responses.get("who_question").unwrap();
                let idx = rng.gen_range(0..responses.len());
                responses[idx].clone()
            }
            
            Intent::HowQuestion(_) => {
                if let Ok(mut memory) = MEMORY.lock() {
                    memory.record_wh_question("how");
                }
                let responses = self.responses.get("how_question").unwrap();
                let idx = rng.gen_range(0..responses.len());
                responses[idx].clone()
            }
            
            Intent::WhichQuestion(_) => {
                if let Ok(mut memory) = MEMORY.lock() {
                    memory.record_wh_question("which");
                }
                let responses = self.responses.get("which_question").unwrap();
                let idx = rng.gen_range(0..responses.len());
                responses[idx].clone()
            }
            
            Intent::EchoQuestion(_) => {
                let responses = self.responses.get("echo_question").unwrap();
                let idx = rng.gen_range(0..responses.len());
                responses[idx].clone()
            }
            
            Intent::NameQuestion => {
                let responses = self.responses.get("ask_name").unwrap();
                let idx = rng.gen_range(0..responses.len());
                responses[idx].clone()
            }
            
            Intent::NameProvide(name) => {
                if let Ok(mut memory) = MEMORY.lock() {
                    memory.user_name = Some(name.clone());
                    memory.interaction_count += 1;
                }
                let responses = self.responses.get("got_name").unwrap();
                let idx = rng.gen_range(0..responses.len());
                responses[idx].replace("{}", &name)
            }
            
            Intent::Feeling(state) => {
                if let Ok(mut memory) = MEMORY.lock() {
                    memory.update_mood(&state);
                }
                format!("I hope you continue to feel {}! Anything you want to talk about?", state)
            }
            
            Intent::QuestionAboutBot => {
                let responses = self.responses.get("how_are_you").unwrap();
                let idx = rng.gen_range(0..responses.len());
                responses[idx].clone()
            }
            
            Intent::WhatCanYouDo => {
                let count = self.lexicon.patterns.len();
                let responses = self.responses.get("what_can_you_do").unwrap();
                let idx = rng.gen_range(0..responses.len());
                responses[idx].replace("{}", &count.to_string())
            }
            
            Intent::GrammarQuestion => {
                let count = self.lexicon.patterns.len();
                let responses = self.responses.get("grammar_question").unwrap();
                let idx = rng.gen_range(0..responses.len());
                responses[idx].replace("{}", &count.to_string())
            }
            
            Intent::Compliment => {
                let responses = self.responses.get("compliment").unwrap();
                let idx = rng.gen_range(0..responses.len());
                responses[idx].clone()
            }
            
            Intent::ThankYou => {
                let responses = self.responses.get("thank_you").unwrap();
                let idx = rng.gen_range(0..responses.len());
                responses[idx].clone()
            }
            
            Intent::Joke => {
                let idx = rng.gen_range(0..self.jokes.len());
                let joke = self.jokes[idx].clone();
                let responses = self.responses.get("joke_response").unwrap();
                let idx = rng.gen_range(0..responses.len());
                responses[idx].replace("{}", &joke)
            }
            
            Intent::Statement(_) => {
                let responses = self.responses.get("statement").unwrap();
                let idx = rng.gen_range(0..responses.len());
                responses[idx].clone()
            }
            
            Intent::Unknown => {
                let responses = self.responses.get("default").unwrap();
                let idx = rng.gen_range(0..responses.len());
                responses[idx].clone()
            }
        }
    }

    /// Build a dictionary + thesaurus entry for a word: definitions (with part of
    /// speech), synonyms, antonyms and loosely-related words, drawn from the
    /// lexicon's thesaurus layer.
    fn describe_word(&self, word: &str) -> String {
        let entry = match self.lexicon.thesaurus(word) {
            Some(e) => e,
            None => return format!(
                "I don't have '{}' in my dictionary yet. Try a common word like 'happy', 'run', or 'light'.",
                word
            ),
        };

        let mut out = String::new();
        let defs = entry.definitions();
        if defs.is_empty() {
            out.push_str(&format!("'{}' — I know the word but have no definition on file.", word));
        } else {
            out.push_str(&format!("'{}':", word));
            for (pos, def) in defs.iter().take(4) {
                out.push_str(&format!("\n   ({}) {}", pos_label(pos), def));
            }
        }

        let preview = |items: Vec<String>| items.into_iter().take(6).collect::<Vec<_>>().join(", ");
        let syns = entry.synonyms();
        if !syns.is_empty() {
            out.push_str(&format!("\n   synonyms: {}", preview(syns)));
        }
        let ants = entry.antonyms();
        if !ants.is_empty() {
            out.push_str(&format!("\n   antonyms: {}", preview(ants)));
        }
        if !entry.related.is_empty() {
            out.push_str(&format!("\n   related: {}", preview(entry.related)));
        }
        out
    }

    fn get_pattern_count(&self) -> usize {
        self.lexicon.patterns.len()
    }
}

/// Short, human-friendly part-of-speech label for dictionary output.
fn pos_label(t: &WordType) -> &'static str {
    match t {
        WordType::Adjective => "adj",
        WordType::Adverb => "adv",
        WordType::VerbBase | WordType::VerbSg | WordType::VerbPl
        | WordType::VerbPast | WordType::VerbIng | WordType::VerbBe => "verb",
        WordType::NounSg | WordType::NounPl => "noun",
        WordType::Preposition => "prep",
        WordType::Conjunction => "conj",
        WordType::PronounSubj | WordType::PronounObj | WordType::PronounSg3 => "pron",
        _ => "word",
    }
}

/// Live, color-coded grammar feedback shown for every message: a compact pulse
/// line plus any specific issues the validator found (article, agreement,
/// transitivity, semantic plausibility).
fn print_grammar_pulse(details: &ValidationDetails) {
    match details.result {
        ValidationResult::Valid => {
            println!(
                "{}",
                format!(
                    "   ✓ grammar ok · {} pattern(s) · {}ms",
                    details.matched_patterns.len(),
                    details.duration_ms
                )
                .green()
                .dimmed()
            );
        }
        ValidationResult::Warning => {
            println!(
                "{}",
                "   ~ grammar: some words are unfamiliar, but the structure reads".yellow().dimmed()
            );
        }
        ValidationResult::Error => {
            println!("{}", "   ✗ grammar: needs work".red());
        }
    }

    for issue in &details.grammar_issues {
        println!("{}", format!("      • {}", issue).red());
    }

    // Truth check — gated behind grammar validation. Fires only on a statement
    // already accepted as arithmetic, so "2 + 2 = 5" reads grammatically yet is
    // reported false.
    if details.matched_patterns.iter().any(|p| p == "arithmetic_statement") {
        if let Some(t) = lexicon_grammaticae::math::check_arithmetic_truth(&details.words) {
            use lexicon_grammaticae::math::calc::fmt_num;
            if t.holds {
                println!("{}", format!("   🧮 truth: ✓ true ({} = {})", fmt_num(t.lhs), fmt_num(t.rhs)).green());
            } else {
                println!("{}", format!("   🧮 truth: ✗ false (left {} ≠ right {})", fmt_num(t.lhs), fmt_num(t.rhs)).red());
            }
        }
    }

    // Sense check — the tag-aware semantic stage, present only for grammatically
    // valid sentences with a subject + action verb to judge.
    if let Some(sense) = &details.sense {
        if sense.plausible {
            println!("{}", "   🧠 sense: ✓ plausible".green().dimmed());
        } else {
            println!("{}", "   🧠 sense: ⚠ implausible".yellow());
            for violation in &sense.violations {
                println!("{}", format!("      • {}", violation).yellow());
            }
        }
    }
}

fn print_banner() {
    println!("{}", "╔══════════════════════════════════════════════════════════════╗".cyan());
    println!("{}", "║                    🤖 LEΧΙ CHATBOT 🤖                        ║".cyan().bold());
    println!("{}", "║         Grammar-Aware Conversational Assistant               ║".cyan());
    println!("{}", "╠══════════════════════════════════════════════════════════════╣".cyan());
    println!("{}", "║  • Chat naturally — I understand real English grammar!       ║".cyan());
    println!("{}", "║  • WH-Questions: what, where, when, why, who, which, how     ║".cyan());
    println!("{}", "║  • Word Analysis: 'synonyms for happy', ':define light'      ║".cyan());
    println!("{}", "║  • Math: ':calc integrate x*sin(x)', or just '2 + 2 = 5'     ║".cyan());
    println!("{}", "║  • I check grammar, truth, and meaning of every message      ║".cyan());
    println!("{}", "║  • Type :patterns to see grammar patterns                    ║".cyan());
    if VOICE.is_available() {
        println!("{}", "║  • 🎀 Voice enabled — type :voice to toggle                   ║".cyan());
    }
    println!("{}", "║  • Type :quit to exit, :help for commands                    ║".cyan());
    println!("{}", "╚══════════════════════════════════════════════════════════════╝".cyan());
    println!();
}

fn print_help() {
    println!();
    println!("{}", "═══════════════════════════════════════════════════════════════".cyan());
    println!("{}", "                        CHATBOT COMMANDS".cyan().bold());
    println!("{}", "═══════════════════════════════════════════════════════════════".cyan());
    println!();
    println!("  {} - Exit the chatbot", ":quit".yellow());
    println!("  {} - Show this help message", ":help".yellow());
    if VOICE.is_available() {
        println!("  {} - Toggle voice on/off", ":voice".yellow());
        println!("  {} - Set speaking speed (0.5 to 2.0)", ":rate <0.5-2>".yellow());
        println!("  {} - Set voice pitch (0 to 99)", ":pitch <0-99>".yellow());
    }
    println!("  {} - Show available grammar patterns", ":patterns".yellow());
    println!("  {} - Show pattern count", ":count".yellow());
    println!("  {} - Define a word (definitions, synonyms, antonyms, related; alias :lookup)", ":define <word>".yellow());
    println!("  {} - Algebra & calculus (diff, integrate, solve, lim, taylor)", ":calc <expr>".yellow());
    println!();
    println!("{}", "💡 THINGS TO TRY".bold().green());
    println!("  • WH-Questions: \"What is your name?\", \"Where are you from?\"");
    println!("  • Word Analysis: \"synonyms for happy\", \"antonyms of hot\", \"define light\"");
    println!("  • Math: \":calc integrate x*sin(x)\", \":calc solve 2x + 3 = 7\"");
    println!("  • Truth: type \"2 + 2 = 4\" or \"two plus two equals five\"");
    println!("  • Sense: try \"the cat sleeps\" vs \"the rock sleeps\"");
    println!("  • Feelings: \"I'm happy\" or \"I feel tired\"");
    println!("  • Tell me your name: \"My name is Alex\"");
    println!("  • Ask for a joke: \"Tell me a joke\"");
    println!("  • Grammar: I check every message — try \"A man smiles a cat\"");
    println!();
    println!("{}", "═══════════════════════════════════════════════════════════════".cyan());
    println!();
}

fn main() {
    let bot = Chatbot::new();
    let pattern_count = bot.get_pattern_count();

    // Built once and reused for every message: constructing a validator clones the
    // lexicon for its semantic analyzer, so we avoid paying that cost per turn.
    let validator = Validator::new(&bot.lexicon);

    print_banner();

    let welcome = format!(
        "Hello! I'm Lexi, your grammar-aware chatbot! I have loaded {} grammar patterns. \
         Try asking me a question or say 'help'!",
        pattern_count
    );

    println!("{}", format!("🤖 Lexi: {}", welcome).cyan().bold());

    if VOICE.is_available() {
        sleep(Duration::from_millis(500));
        VOICE.speak(&welcome);
        println!("{}", "   🎀 Voice enabled — you should hear me speak!".dimmed());
        println!("{}", "   Type :voice to toggle, :rate 1.5 for faster speech".dimmed());
    }

    println!();
    
    loop {
        print!("{} ", "you >".green().bold());
        io::stdout().flush().unwrap();
        
        let mut input = String::new();
        io::stdin().read_line(&mut input).unwrap();
        let input = input.trim();
        
        if input.is_empty() {
            continue;
        }
        
        // Handle voice commands
        if VOICE.is_available() {
            if input == ":voice" {
                // Compute the message under the lock, then release it: speak()
                // locks MEMORY itself to read the rate/pitch, and the mutex is
                // not reentrant, so speaking with the guard alive self-deadlocks.
                let spoken = MEMORY.lock().ok().map(|mut memory| {
                    memory.toggle_voice();
                    let status = if memory.voice_enabled { "enabled" } else { "disabled" };
                    (format!("Voice {}.", status), memory.voice_enabled)
                });
                if let Some((msg, enabled)) = spoken {
                    println!("{}", format!("🤖 Lexi: {}", msg).cyan().bold());
                    if enabled {
                        VOICE.speak(&msg);
                    }
                }
                continue;
            }
            
            if input.starts_with(":rate") {
                let parts: Vec<&str> = input.split_whitespace().collect();
                if parts.len() == 2 {
                    if let Ok(rate) = parts[1].parse::<f32>() {
                        // Release the lock before speaking — see :voice above.
                        let spoken = MEMORY.lock().ok().map(|mut memory| {
                            memory.set_voice_rate(rate);
                            let msg = format!("Speaking rate set to {:.1}", memory.voice_rate);
                            (msg, memory.voice_enabled)
                        });
                        if let Some((msg, enabled)) = spoken {
                            println!("{}", format!("🤖 Lexi: {}", msg).cyan().bold());
                            if enabled {
                                VOICE.speak(&msg);
                            }
                        }
                    }
                }
                continue;
            }
            
            if input.starts_with(":pitch") {
                let parts: Vec<&str> = input.split_whitespace().collect();
                if parts.len() == 2 {
                    if let Ok(pitch) = parts[1].parse::<i32>() {
                        // Release the lock before speaking — see :voice above.
                        let spoken = MEMORY.lock().ok().map(|mut memory| {
                            memory.set_voice_pitch(pitch - 50);
                            (format!("Voice pitch set to {}", pitch), memory.voice_enabled)
                        });
                        if let Some((msg, enabled)) = spoken {
                            println!("{}", format!("🤖 Lexi: {}", msg).cyan().bold());
                            if enabled {
                                VOICE.speak(&msg);
                            }
                        }
                    }
                }
                continue;
            }
        }
        
        // Calculator / CAS command: ":calc <expression>"
        if input == ":calc" || input.starts_with(":calc ") {
            let expr = input[":calc".len()..].trim();
            if expr.is_empty() {
                println!("{}", "🤖 Lexi: Usage: :calc <expression>  (e.g. :calc integrate x*sin(x))".cyan().bold());
            } else {
                match lexicon_grammaticae::math::calc::evaluate(expr) {
                    Ok(out) => println!("{}", format!("🤖 Lexi: = {}", out).cyan().bold()),
                    Err(e) => println!("{}", format!("🤖 Lexi: calc error: {}", e).red()),
                }
            }
            continue;
        }

        // Dictionary / thesaurus lookup command: ":define <word>"
        if input.starts_with(":define") || input.starts_with(":lookup") {
            match input.split_whitespace().nth(1) {
                Some(word) => {
                    let msg = bot.describe_word(word);
                    println!("{}", format!("🤖 Lexi: {}", msg).cyan().bold());
                }
                None => {
                    println!("{}", "🤖 Lexi: Usage: :define <word>".cyan().bold());
                }
            }
            continue;
        }

        match input {
            ":quit" | ":exit" => {
                let goodbye = "Goodbye! It was nice chatting with you!";
                println!("{}", format!("🤖 Lexi: {}", goodbye).cyan().bold());
                if VOICE.is_available() {
                    VOICE.speak(goodbye);
                }
                break;
            }
            ":help" => {
                print_help();
                continue;
            }
            ":count" => {
                let count = bot.get_pattern_count();
                let msg = format!("I have exactly {} grammar patterns loaded.", count);
                println!("{}", format!("🤖 Lexi: {}", msg).cyan().bold());
                if VOICE.is_available() {
                    // Release the lock before speaking — see :voice above.
                    let should_speak = MEMORY.lock()
                        .map(|m| m.voice_enabled)
                        .unwrap_or(false);
                    if should_speak {
                        VOICE.speak(&msg);
                    }
                }
                continue;
            }
            ":patterns" => {
                println!("{}", "🤖 Lexi: Here are the grammar patterns I understand:".cyan().bold());
                show_patterns(&bot.lexicon);
                continue;
            }
            _ => {}
        }
        
        let intent = bot.classify_intent(input);

        // Auto-validate every message and show live, color-coded grammar feedback.
        let details = validator.validate(input);
        let grammar_ok = details.result == ValidationResult::Valid;
        print_grammar_pulse(&details);

        let response = bot.generate_response(intent, grammar_ok);
        println!("{}", format!("🤖 Lexi: {}", response).cyan().bold());
        
        if VOICE.is_available() {
            let should_speak = MEMORY.lock()
                .map(|m| m.voice_enabled)
                .unwrap_or(false);
            if should_speak {
                sleep(Duration::from_millis(100));
                VOICE.speak(&response);
            }
        }
        
        if let Ok(mut memory) = MEMORY.lock() {
            memory.interaction_count += 1;
        }
        
        println!();
    }
}