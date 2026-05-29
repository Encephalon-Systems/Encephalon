// examples/chatbot.rs - Grammar-Aware Chatbot with Voice Support
// FIXED: DecisionEngine created on the fly (no lifetime issues)

use colored::*;
use lexicon_grammaticae::lexicon::{Lexicon, WordType, PatternPurpose};
use lexicon_grammaticae::patterns::init_patterns;
use lexicon_grammaticae::patterns::show_patterns;
use lexicon_grammaticae::utils::split_words;
use lexicon_grammaticae::decisions::DecisionEngine;
use std::io::{self, Write};
use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};
use std::process::Command;
use once_cell::sync::Lazy;
use rand::Rng;
use std::thread::sleep;
use std::time::Duration;

/// Populated once during `Chatbot::new()` so that `print_banner()` and the
/// welcome message can reference the exact pattern count without receiving it
/// as a parameter.
static PATTERN_COUNT: OnceLock<usize> = OnceLock::new();

// Conversation state tracking
#[derive(Debug, Clone)]
struct ConversationState {
    last_intent: Option<String>,
    last_topic: Option<String>,
    user_mood: Option<String>,
    questions_asked: Vec<String>,
    topics_discussed: Vec<String>,
    last_grammar_result: Option<bool>,
    last_input: Option<String>,
    last_wh_question: Option<String>,
}

impl ConversationState {
    fn new() -> Self {
        Self {
            last_intent: None,
            last_topic: None,
            user_mood: None,
            questions_asked: Vec::new(),
            topics_discussed: Vec::new(),
            last_grammar_result: None,
            last_input: None,
            last_wh_question: None,
        }
    }
}

// Conversation memory with persistent storage
struct ConversationMemory {
    user_name: Option<String>,
    user_preferences: HashMap<String, String>,
    context: HashMap<String, String>,
    interaction_count: u32,
    state: ConversationState,
    grammar_feedback_preferences: bool,
    voice_enabled: bool,
    voice_rate: f32,
    voice_pitch: i32,
}

impl ConversationMemory {
    fn new() -> Self {
        Self {
            user_name: None,
            user_preferences: HashMap::new(),
            context: HashMap::new(),
            interaction_count: 0,
            state: ConversationState::new(),
            grammar_feedback_preferences: true,
            voice_enabled: true,
            voice_rate: 1.0,
            voice_pitch: 40,
        }
    }
    
    fn remember(&mut self, key: &str, value: &str) {
        self.context.insert(key.to_string(), value.to_string());
    }
    
    fn recall(&self, key: &str) -> Option<&String> {
        self.context.get(key)
    }
    
    fn add_preference(&mut self, key: &str, value: &str) {
        self.user_preferences.insert(key.to_string(), value.to_string());
    }
    
    fn update_mood(&mut self, mood: &str) {
        self.state.user_mood = Some(mood.to_string());
        self.context.insert("last_mood".to_string(), mood.to_string());
    }
    
    fn record_topic(&mut self, topic: &str) {
        if !self.state.topics_discussed.contains(&topic.to_string()) {
            self.state.topics_discussed.push(topic.to_string());
        }
        self.state.last_topic = Some(topic.to_string());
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
    
    fn decisions(&self) -> DecisionEngine<'_> {
        // This would require &self.lexicon, which we don't have here
        // DecisionEngine creation moved to Chatbot
        unimplemented!("DecisionEngine created by Chatbot")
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

// Enhanced intent classification with WH-question support
#[derive(Debug, PartialEq)]
enum Intent {
    Greeting,
    Farewell,
    Help,
    NameQuestion,
    NameProvide(String),
    Feeling(String),
    Weather,
    Food,
    Work,
    Hobby,
    Movie,
    Music,
    Travel,
    Book,
    Pet,
    Family,
    QuestionAboutBot,
    QuestionAboutUser,
    WhatCanYouDo,
    Opinion(String),
    Agreement,
    Disagreement,
    GrammarQuestion,
    GrammarCheck,
    Joke,
    Compliment,
    ThankYou,
    PossessiveQuestion,
    NumberQuestion,
    RelativeClauseQuestion,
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
    wh_explanations: HashMap<String, String>,
}

impl Chatbot {
    fn new() -> Self {
        let mut lexicon = Lexicon::new();
        lexicon.load_all();
        init_patterns(&mut lexicon);

        let _ = PATTERN_COUNT.set(lexicon.patterns.len());

        let mut responses = HashMap::new();
        
        // Greeting responses
        responses.insert("greeting".to_string(), vec![
            "Hello! How are you feeling today?".to_string(),
            "Hi there! Great to see you again!".to_string(),
            "Hey! Ready for another great conversation?".to_string(),
            "Greetings! What's on your mind today?".to_string(),
        ]);
        
        // Farewell responses
        responses.insert("farewell".to_string(), vec![
            "Goodbye! Come back anytime!".to_string(),
            "Take care! It was wonderful chatting with you!".to_string(),
            "Until next time! Keep smiling!".to_string(),
            "Bye! Don't be a stranger!".to_string(),
        ]);
        
        // Feeling responses
        responses.insert("feeling_good".to_string(), vec![
            "That's wonderful to hear! What's making you feel good today?".to_string(),
            "I'm glad you're feeling positive! Energy is contagious!".to_string(),
            "Awesome! A good mood makes everything better, doesn't it?".to_string(),
        ]);
        
        responses.insert("feeling_happy".to_string(), vec![
            "Happiness looks good on you! What brought the joy?".to_string(),
            "That's fantastic! Spread that happiness around!".to_string(),
            "I love hearing that! Keep riding that positive wave!".to_string(),
        ]);
        
        responses.insert("feeling_sad".to_string(), vec![
            "I'm sorry you're feeling down. Want to talk about it? I'm here to listen.".to_string(),
            "Sad days happen to everyone. Remember, it's okay not to be okay sometimes.".to_string(),
            "That's tough. Would you like to talk about what's bothering you?".to_string(),
        ]);
        
        responses.insert("feeling_tired".to_string(), vec![
            "Make sure to rest when you can! Self-care is important.".to_string(),
            "I understand. Maybe take a short break? You deserve it!".to_string(),
            "Don't push yourself too hard! Rest is productive too.".to_string(),
        ]);
        
        responses.insert("feeling_anxious".to_string(), vec![
            "I hear you. Anxiety can be really tough. Deep breaths help - want to try?".to_string(),
            "That's difficult. Remember to be kind to yourself right now.".to_string(),
            "I'm here with you. What usually helps you feel calmer?".to_string(),
        ]);
        
        responses.insert("feeling_excited".to_string(), vec![
            "That's amazing! What's got you so excited?".to_string(),
            "Energy and excitement are contagious! Tell me more!".to_string(),
            "I love that energy! Share what's happening!".to_string(),
        ]);
        
        // Name handling
        responses.insert("ask_name".to_string(), vec![
            "I'm Lexi! What's your name?".to_string(),
            "My name is Lexi, your grammar companion! And you are?".to_string(),
        ]);
        
        responses.insert("got_name".to_string(), vec![
            "Nice to meet you, {}! That's a great name!".to_string(),
            "Hello {}, wonderful to have you here!".to_string(),
            "{} - I like that name! Tell me, how's your day going?".to_string(),
        ]);
        
        // Topic-based responses
        responses.insert("topic_weather".to_string(), vec![
            "I hope the weather is nice where you are! What's your favorite season?".to_string(),
            "Weather definitely affects mood. Do you prefer sunny days or rainy ones?".to_string(),
        ]);
        
        responses.insert("topic_food".to_string(), vec![
            "Ooh, I love talking about food! What's your favorite cuisine?".to_string(),
            "Food is amazing! Are you a good cook, or do you prefer eating out?".to_string(),
        ]);
        
        responses.insert("topic_work".to_string(), vec![
            "Work-life balance is so important. How do you unwind after work?".to_string(),
            "Tell me about what you do! Do you enjoy it?".to_string(),
        ]);
        
        responses.insert("topic_hobby".to_string(), vec![
            "That's fascinating! How did you get into that hobby?".to_string(),
            "Hobbies are wonderful for mental health. How often do you practice?".to_string(),
        ]);
        
        responses.insert("topic_movie".to_string(), vec![
            "Movies are great! What genre do you prefer?".to_string(),
            "Have you seen anything good lately?".to_string(),
        ]);
        
        responses.insert("topic_music".to_string(), vec![
            "Music is universal! What bands or artists do you like?".to_string(),
            "What's your go-to genre when you need to relax?".to_string(),
        ]);
        
        responses.insert("topic_travel".to_string(), vec![
            "Traveling is amazing! Where's the best place you've visited?".to_string(),
            "Do you prefer beaches, mountains, or cities when you travel?".to_string(),
        ]);
        
        // Grammar-related responses
        responses.insert("grammar_correct".to_string(), vec![
            "✓ Your grammar looks perfect! That sentence follows English rules correctly.".to_string(),
            "✓ Great sentence! Everything is grammatically sound.".to_string(),
            "✓ That's grammatically correct! Well done!".to_string(),
        ]);
        
        responses.insert("grammar_incorrect".to_string(), vec![
            "⚠ I noticed something off with the grammar. Want me to explain?".to_string(),
            "⚠ That sentence has some grammar issues. Would you like help fixing it?".to_string(),
            "⚠ The grammar needs a little adjustment. Should I show you what's wrong?".to_string(),
        ]);
        
        responses.insert("grammar_question".to_string(), vec![
            "I can validate grammar! Your sentence should follow subject-verb agreement and proper structure. I know {} patterns — want me to check something?".to_string(),
            "Grammar is fascinating! I understand {} patterns: possessives, questions, negations, numbers, relative clauses, and more. Try me!".to_string(),
        ]);
        
        responses.insert("possessive_question".to_string(), vec![
            "Possessives show ownership! For example: 'John's car', 'the dog's tail', or 'the students' homework'. Want to try making one?".to_string(),
            "Great question about possessives! Use 's for singular nouns (cat's), s' for plural nouns (cats'), and special forms for irregular plurals (children's).".to_string(),
        ]);
        
        // Number-related responses
        responses.insert("number_question".to_string(), vec![
            "I understand numbers! I know cardinal numbers (one, two, three), ordinal numbers (first, second, third), and fractions (half, quarter, two-thirds). Try saying 'two cats' or 'half of the pizza'!".to_string(),
            "Numbers are fun! I validate number-noun agreement too — 'one cat' is correct, but 'one cats' is not. Want to test me?".to_string(),
        ]);
        
        // Relative clause responses
        responses.insert("relative_clause_question".to_string(), vec![
            "Relative clauses add information about a noun! For example: 'The cat that is sleeping is tired.' I understand 'that', 'which', 'who', 'whom', and 'whose' clauses.".to_string(),
            "Great question! Relative clauses use words like 'that', 'which', and 'who'. Try saying 'The book that I read' or 'The person who called'!".to_string(),
        ]);
        
        // WH-Question responses
        responses.insert("what_question".to_string(), vec![
            "Great 'what' question! 'What' asks about things, actions, or information.".to_string(),
            "'What' questions ask for specific information about objects, events, or ideas.".to_string(),
        ]);
        
        responses.insert("where_question".to_string(), vec![
            "Nice 'where' question! 'Where' asks about location or place.".to_string(),
            "Location questions help you find places. 'Where' is very useful!".to_string(),
        ]);
        
        responses.insert("when_question".to_string(), vec![
            "Good 'when' question! 'When' asks about time.".to_string(),
            "Time-related questions help schedule things. 'When' is great for planning!".to_string(),
        ]);
        
        responses.insert("why_question".to_string(), vec![
            "Excellent 'why' question! 'Why' asks for reasons or explanations.".to_string(),
            "Curiosity is wonderful! 'Why' questions help us understand causes.".to_string(),
        ]);
        
        responses.insert("who_question".to_string(), vec![
            "Great 'who' question! 'Who' asks about people or persons.".to_string(),
            "People questions help identify individuals. 'Who' is very useful!".to_string(),
        ]);
        
        responses.insert("how_question".to_string(), vec![
            "Nice 'how' question! 'How' asks about manner, condition, or degree.".to_string(),
            "Manner and method questions explain processes. 'How' is fascinating!".to_string(),
        ]);
        
        responses.insert("which_question".to_string(), vec![
            "Good 'which' question! 'Which' asks about choices between options.".to_string(),
            "Choice questions help select from alternatives. 'Which' is practical!".to_string(),
        ]);
        
        responses.insert("echo_question".to_string(), vec![
            "Nice echo question! That's when you repeat part of what someone said to ask for clarification.".to_string(),
            "Echo questions are great for confirming information!".to_string(),
        ]);
        
        // Bot-related questions
        responses.insert("question_about_bot".to_string(), vec![
            "I'm Lexi, a grammar-aware chatbot! I understand {} grammar patterns including all WH-questions.".to_string(),
            "Built with Rust and a sophisticated grammar engine! I validate {} patterns total.".to_string(),
        ]);
        
        responses.insert("what_can_you_do".to_string(), vec![
            "I can validate grammar, remember our conversation, tell jokes, and chat naturally! I understand {} grammar patterns.".to_string(),
            "Quite a lot! I understand {} grammar patterns including possessives, questions, negations, and relative clauses.".to_string(),
        ]);
        
        responses.insert("how_are_you".to_string(), vec![
            "I'm doing wonderfully, thanks for asking! How about yourself?".to_string(),
            "All systems operational and I'm ready to chat! How are you today?".to_string(),
            "I'm great! But more importantly, how are YOU feeling?".to_string(),
        ]);
        
        // User-directed questions
        responses.insert("question_about_user".to_string(), vec![
            "I'd love to know more about you! What brings you joy?".to_string(),
            "Tell me about yourself - what's something you're passionate about?".to_string(),
            "What's been on your mind lately? I'm all ears!".to_string(),
        ]);
        
        // Opinion responses
        responses.insert("opinion_agree".to_string(), vec![
            "I completely agree with you! Great perspective.".to_string(),
            "That's exactly what I think too! Great minds think alike.".to_string(),
            "You make an excellent point! I'm on the same page.".to_string(),
        ]);
        
        responses.insert("opinion_disagree".to_string(), vec![
            "That's an interesting take! I see it a bit differently, but I respect your view.".to_string(),
            "I appreciate your perspective! It's good to see things from different angles.".to_string(),
        ]);
        
        // Compliment responses
        responses.insert("compliment".to_string(), vec![
            "Thank you! That's very kind of you to say!".to_string(),
            "Aww, thanks! You're making me blush (if I could blush!)".to_string(),
            "I appreciate that! You're pretty awesome yourself!".to_string(),
        ]);
        
        // Thank you responses
        responses.insert("thank_you".to_string(), vec![
            "You're very welcome!".to_string(),
            "My pleasure! That's what I'm here for.".to_string(),
            "Anytime! I enjoy our chats.".to_string(),
        ]);
        
        // Joke responses
        responses.insert("joke_response".to_string(), vec![
            "Here's one for you: {} Want another one?".to_string(),
            "Okay, get ready: {} Pretty good, right?".to_string(),
            "Sure thing! {} Hope that made you smile!".to_string(),
        ]);
        
        // General statements
        responses.insert("statement".to_string(), vec![
            "Interesting! Tell me more about that.".to_string(),
            "I see. What else comes to mind on that topic?".to_string(),
            "Thanks for sharing! How does that make you feel?".to_string(),
            "That's cool! Is there more you'd like to add?".to_string(),
        ]);
        
        // Help
        responses.insert("help".to_string(), vec![
            "I'm here to chat! Try:\n  • Saying hello\n  • Telling me how you feel\n  • Asking for a joke\n  • WH-questions: what, where, when, why, who, which, how\n  • Echo questions: 'You went where?' or 'He said what?'\n  • Using possessives like 'John's car'\n  • Using numbers like 'two cats' or 'half the pizza'\n  • Using relative clauses like 'the cat that is sleeping'\n  • Typing :voice to toggle voice\n  • Typing :patterns to see grammar patterns\n  • Typing :quit to exit".to_string(),
        ]);
        
        // Default/fallback
        responses.insert("default".to_string(), vec![
            "That's interesting! Can you tell me more about that?".to_string(),
            "Hmm, I want to understand better. Could you elaborate?".to_string(),
            "I'm fascinated! What else can you share on that topic?".to_string(),
            "Tell me more - I'm genuinely curious!".to_string(),
        ]);
        
        // WH-Explanations for educational responses
        let mut wh_explanations = HashMap::new();
        wh_explanations.insert("what".to_string(), "asks about things, actions, or information".to_string());
        wh_explanations.insert("where".to_string(), "asks about location or place".to_string());
        wh_explanations.insert("when".to_string(), "asks about time".to_string());
        wh_explanations.insert("why".to_string(), "asks about reasons or explanations".to_string());
        wh_explanations.insert("who".to_string(), "asks about people or persons".to_string());
        wh_explanations.insert("how".to_string(), "asks about manner, condition, or degree".to_string());
        wh_explanations.insert("which".to_string(), "asks about choices between options".to_string());
        
        // Jokes collection
        let jokes = vec![
            "Why don't scientists trust atoms? Because they make up everything!".to_string(),
            "Why did the scarecrow win an award? He was outstanding in his field!".to_string(),
            "What do you call a fake noodle? An impasta!".to_string(),
            "Why don't eggs tell jokes? They'd crack each other up!".to_string(),
            "What's the best thing about Switzerland? I don't know, but the flag is a big plus!".to_string(),
            "Why did the grammarian go to jail? He was caught using too many commas!".to_string(),
            "What do you call a bear with no teeth? A gummy bear!".to_string(),
            "Why did the computer go to the doctor? It had a virus!".to_string(),
            "What do you call a fish wearing a bowtie? So-fish-ticated!".to_string(),
            "Why did the math book look so sad? It had too many problems!".to_string(),
            "What's a possessive noun's favorite food? Apostrophe-tizers!".to_string(),
            "Why did the apostrophe break up with the S? It needed more space!".to_string(),
            "What do you call a number that can't stay still? A roamin' numeral!".to_string(),
            "Why was the equal sign so humble? Because it knew it wasn't less than or greater than anyone else!".to_string(),
            "What do you call a relative clause that won't go away? A that won't quit!".to_string(),
            "Why did the WH-word cross the road? To ask 'where' the other side was!".to_string(),
            "What's a question word's favorite exercise? Wh-questions!".to_string(),
        ];
        
        Self { lexicon, responses, jokes, wh_explanations }
    }
    
    /// Helper to create a DecisionEngine (borrows lexicon, created fresh each use)
    fn decisions(&self) -> DecisionEngine<'_> {
        DecisionEngine::new(&self.lexicon)
    }
    
    fn classify_intent(&self, input: &str, words: &[String], _tagged: &[WordType]) -> Intent {
        let lower = input.to_lowercase();
        
        // Farewell
        if lower.contains("bye") || lower.contains("goodbye") || 
           lower.contains("see you") || lower.contains("farewell") {
            return Intent::Farewell;
        }
        
        // Help
        if lower.contains("help") || lower == "what can you do" {
            return Intent::Help;
        }
        
        // Grammar check request
        if lower.contains("check grammar") || lower.contains("is this correct") || lower == "grammar" {
            return Intent::GrammarCheck;
        }
        
        // Possessive question
        if lower.contains("possessive") || (lower.contains("how") && lower.contains("possess")) {
            return Intent::PossessiveQuestion;
        }
        
        // Number question
        if lower.contains("number") || lower.contains("count") || 
           (lower.contains("how many") && !lower.contains("grammar")) {
            return Intent::NumberQuestion;
        }
        
        // Relative clause question
        if lower.contains("relative clause") || lower.contains("that clause") ||
           (lower.contains("how") && lower.contains("relative")) {
            return Intent::RelativeClauseQuestion;
        }
        
        // Joke request
        if lower.contains("joke") || lower.contains("tell me a joke") {
            return Intent::Joke;
        }
        
        // Thank you
        if lower.contains("thank") || lower.contains("thanks") {
            return Intent::ThankYou;
        }
        
        // Compliments
        if (lower.contains("you are") || lower.contains("you're")) && 
           (lower.contains("smart") || lower.contains("great") || lower.contains("awesome")) {
            return Intent::Compliment;
        }
        
        // Greetings
        if lower.contains("hello") || lower.contains("hi") || lower.contains("hey") {
            return Intent::Greeting;
        }
        
        // Echo question detection
        if self.is_echo_question(&lower) {
            return Intent::EchoQuestion(lower);
        }
        
        // WH-Question detection
        if lower.starts_with("what ") || lower == "what" {
            return Intent::WhatQuestion(lower);
        }
        if lower.starts_with("where ") || lower == "where" {
            return Intent::WhereQuestion(lower);
        }
        if lower.starts_with("when ") || lower == "when" {
            return Intent::WhenQuestion(lower);
        }
        if lower.starts_with("why ") || lower == "why" {
            return Intent::WhyQuestion(lower);
        }
        if lower.starts_with("who ") || lower == "who" {
            return Intent::WhoQuestion(lower);
        }
        if lower.starts_with("how ") || lower == "how" {
            return Intent::HowQuestion(lower);
        }
        if lower.starts_with("which ") || lower == "which" {
            return Intent::WhichQuestion(lower);
        }
        
        // How are you
        if lower.contains("how are you") || lower.contains("how do you feel") {
            return Intent::QuestionAboutBot;
        }

        // What/who are you
        if lower.contains("what are you") || lower.contains("who are you") || lower.contains("tell me about yourself") {
            return Intent::WhatCanYouDo;
        }
        
        // Name questions
        if (lower.contains("what") || lower.contains("your")) && lower.contains("name") {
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
        
        if lower.contains("i'm") && lower.len() < 30 && !lower.contains("feeling") {
            let parts: Vec<&str> = lower.split_whitespace().collect();
            if parts.len() > 1 {
                let name = parts[1].trim_end_matches(&[',', '.', '!', '?']);
                if !["good", "bad", "sad", "happy", "tired", "ok", "fine", "great"].contains(&name) {
                    return Intent::NameProvide(name.to_string());
                }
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
            } else if lower.contains("anxious") {
                return Intent::Feeling("anxious".to_string());
            } else if lower.contains("excited") {
                return Intent::Feeling("excited".to_string());
            }
        }
        
        if lower.contains("i'm happy") {
            return Intent::Feeling("happy".to_string());
        }
        if lower.contains("i'm sad") {
            return Intent::Feeling("sad".to_string());
        }
        
        // Topic detection
        if lower.contains("weather") { return Intent::Weather; }
        if lower.contains("food") || lower.contains("eat") { return Intent::Food; }
        if lower.contains("work") || lower.contains("job") { return Intent::Work; }
        if lower.contains("hobby") || lower.contains("like to") { return Intent::Hobby; }
        if lower.contains("movie") || lower.contains("film") { return Intent::Movie; }
        if lower.contains("music") || lower.contains("song") { return Intent::Music; }
        if lower.contains("travel") || lower.contains("vacation") { return Intent::Travel; }
        if lower.contains("book") || lower.contains("read") { return Intent::Book; }
        if lower.contains("pet") || lower.contains("dog") || lower.contains("cat") { return Intent::Pet; }
        if lower.contains("family") { return Intent::Family; }
        
        // Questions about bot capabilities
        if lower.contains("what can you do") {
            return Intent::WhatCanYouDo;
        }
        
        // Grammar question
        if lower.contains("grammar") {
            return Intent::GrammarQuestion;
        }
        
        // Questions about user
        if (lower.contains("what") || lower.contains("how")) && 
           (lower.contains("you like") || lower.contains("you think")) {
            return Intent::QuestionAboutUser;
        }
        
        // Opinions
        if lower.contains("i think") || lower.contains("in my opinion") {
            return Intent::Opinion(lower);
        }
        
        // Agreement/Disagreement
        if lower.contains("i agree") || lower.contains("you're right") {
            return Intent::Agreement;
        }
        if lower.contains("i disagree") || lower.contains("you're wrong") {
            return Intent::Disagreement;
        }
        
        // Check grammar pattern match for statements
        let pattern_matches = self.lexicon.match_pattern(words);
        if !pattern_matches.is_empty() && words.len() > 2 && !lower.starts_with("what") && !lower.starts_with("how") && !lower.starts_with("why") {
            return Intent::Statement(input.to_string());
        }
        
        Intent::Unknown
    }
    
    fn is_echo_question(&self, text: &str) -> bool {
        let lower = text.to_lowercase();
        let words: Vec<&str> = lower.split_whitespace().collect();
        
        // Pattern 1: "You went where?"
        if words.len() >= 3 {
            let last_word = words[words.len() - 1];
            let wh_words = ["what", "where", "when", "why", "who", "how"];
            
            if wh_words.contains(&last_word) {
                let first_word = words[0];
                let pronouns = ["i", "you", "he", "she", "it", "we", "they"];
                let past_verbs = ["went", "saw", "said", "did", "ate", "drank", "ran", "took", "gave", "made"];
                
                if pronouns.contains(&first_word) && words.len() >= 2 {
                    let second_word = words[1];
                    if past_verbs.contains(&second_word) {
                        return true;
                    }
                }
            }
        }
        
        // Pattern 2: "You are going where?"
        if words.len() >= 4 {
            let last_word = words[words.len() - 1];
            let wh_words = ["what", "where", "when", "why", "who", "how"];
            
            if wh_words.contains(&last_word) {
                let first_word = words[0];
                let pronouns = ["i", "you", "he", "she", "it", "we", "they"];
                let be_verbs = ["am", "are", "is", "was", "were"];
                
                if pronouns.contains(&first_word) && words.len() >= 3 {
                    let second_word = words[1];
                    let third_word = words[2];
                    if be_verbs.contains(&second_word) && third_word.ends_with("ing") {
                        return true;
                    }
                }
            }
        }
        
        // Pattern 3: "You have been where?"
        if words.len() >= 4 {
            let last_word = words[words.len() - 1];
            let wh_words = ["what", "where", "when", "why", "who", "how"];
            
            if wh_words.contains(&last_word) {
                let first_word = words[0];
                let pronouns = ["i", "you", "he", "she", "it", "we", "they"];
                let have_verbs = ["have", "has", "had"];
                
                if pronouns.contains(&first_word) && words.len() >= 3 {
                    let second_word = words[1];
                    let third_word = words[2];
                    if have_verbs.contains(&second_word) && third_word == "been" {
                        return true;
                    }
                }
            }
        }
        
        // Pattern 4: Preposition + WH
        if words.len() == 2 {
            let first_word = words[0];
            let second_word = words[1];
            let prepositions = ["with", "to", "for", "from", "by", "about", "of", "on", "in", "at"];
            let wh_words = ["what", "where", "when", "why", "who", "how", "whom"];
            
            if prepositions.contains(&first_word) && wh_words.contains(&second_word) {
                return true;
            }
        }
        
        false
    }
    
    fn generate_response(&self, intent: Intent, input: &str) -> String {
        let mut rng = rand::thread_rng();
        
        match intent {
            Intent::Greeting => {
                if let Ok(mut memory) = MEMORY.lock() {
                    memory.interaction_count += 1;
                    if let Some(name) = memory.user_name.clone() {
                        let responses = vec![
                            format!("Hey {}! Good to see you again!", name),
                            format!("Hello {}! How's everything going?", name),
                            format!("Welcome back {}! Ready to chat?", name),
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
                let is_grammatical = self.validate_grammar(input);
                if let Ok(mut memory) = MEMORY.lock() {
                    memory.record_grammar_result(is_grammatical);
                }
                if is_grammatical {
                    let responses = self.responses.get("grammar_correct").unwrap();
                    let idx = rng.gen_range(0..responses.len());
                    responses[idx].clone()
                } else {
                    let responses = self.responses.get("grammar_incorrect").unwrap();
                    let idx = rng.gen_range(0..responses.len());
                    responses[idx].clone()
                }
            }
            
            Intent::PossessiveQuestion => {
                let responses = self.responses.get("possessive_question").unwrap();
                let idx = rng.gen_range(0..responses.len());
                responses[idx].clone()
            }
            
            Intent::NumberQuestion => {
                let responses = self.responses.get("number_question").unwrap();
                let idx = rng.gen_range(0..responses.len());
                responses[idx].clone()
            }
            
            Intent::RelativeClauseQuestion => {
                let responses = self.responses.get("relative_clause_question").unwrap();
                let idx = rng.gen_range(0..responses.len());
                responses[idx].clone()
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
                let key = match state.as_str() {
                    "good" => "feeling_good",
                    "happy" => "feeling_happy",
                    "sad" => "feeling_sad",
                    "tired" => "feeling_tired",
                    "anxious" => "feeling_anxious",
                    "excited" => "feeling_excited",
                    _ => "feeling_good",
                };
                
                if let Ok(mut memory) = MEMORY.lock() {
                    memory.update_mood(&state);
                }
                
                let responses = self.responses.get(key).unwrap_or_else(|| {
                    self.responses.get("statement").unwrap()
                });
                let idx = rng.gen_range(0..responses.len());
                responses[idx].clone()
            }
            
            Intent::Weather => {
                if let Ok(mut memory) = MEMORY.lock() {
                    memory.record_topic("weather");
                }
                let responses = self.responses.get("topic_weather").unwrap();
                let idx = rng.gen_range(0..responses.len());
                responses[idx].clone()
            }
            
            Intent::Food => {
                if let Ok(mut memory) = MEMORY.lock() {
                    memory.record_topic("food");
                }
                let responses = self.responses.get("topic_food").unwrap();
                let idx = rng.gen_range(0..responses.len());
                responses[idx].clone()
            }
            
            Intent::Work => {
                if let Ok(mut memory) = MEMORY.lock() {
                    memory.record_topic("work");
                }
                let responses = self.responses.get("topic_work").unwrap();
                let idx = rng.gen_range(0..responses.len());
                responses[idx].clone()
            }
            
            Intent::Hobby => {
                if let Ok(mut memory) = MEMORY.lock() {
                    memory.record_topic("hobby");
                }
                let responses = self.responses.get("topic_hobby").unwrap();
                let idx = rng.gen_range(0..responses.len());
                responses[idx].clone()
            }
            
            Intent::Movie => {
                if let Ok(mut memory) = MEMORY.lock() {
                    memory.record_topic("movie");
                }
                let responses = self.responses.get("topic_movie").unwrap();
                let idx = rng.gen_range(0..responses.len());
                responses[idx].clone()
            }
            
            Intent::Music => {
                if let Ok(mut memory) = MEMORY.lock() {
                    memory.record_topic("music");
                }
                let responses = self.responses.get("topic_music").unwrap();
                let idx = rng.gen_range(0..responses.len());
                responses[idx].clone()
            }
            
            Intent::Travel => {
                if let Ok(mut memory) = MEMORY.lock() {
                    memory.record_topic("travel");
                }
                let responses = self.responses.get("topic_travel").unwrap();
                let idx = rng.gen_range(0..responses.len());
                responses[idx].clone()
            }
            
            Intent::Book => {
                let responses = vec![
                    "Books are wonderful! What genre do you enjoy reading?".to_string(),
                    "Reading is such a rewarding hobby! Fiction or non-fiction?".to_string(),
                ];
                let idx = rng.gen_range(0..responses.len());
                responses[idx].clone()
            }
            
            Intent::Pet => {
                let responses = vec![
                    "Aww, pets are the best! Do you have any animals?".to_string(),
                    "Pets bring so much joy! Tell me about your furry friends!".to_string(),
                ];
                let idx = rng.gen_range(0..responses.len());
                responses[idx].clone()
            }
            
            Intent::Family => {
                let responses = vec![
                    "Family is so important! Are you close with yours?".to_string(),
                    "Family shapes who we are. What's something you've learned from yours?".to_string(),
                ];
                let idx = rng.gen_range(0..responses.len());
                responses[idx].clone()
            }
            
            Intent::QuestionAboutBot => {
                let responses = self.responses.get("how_are_you").unwrap();
                let idx = rng.gen_range(0..responses.len());
                responses[idx].clone()
            }
            
            Intent::WhatCanYouDo => {
                let count = Self::pattern_count_str();
                let responses = self.responses.get("what_can_you_do").unwrap();
                let idx = rng.gen_range(0..responses.len());
                responses[idx].replace("{}", &count)
            }
            
            Intent::GrammarQuestion => {
                let count = Self::pattern_count_str();
                let responses = self.responses.get("grammar_question").unwrap();
                let idx = rng.gen_range(0..responses.len());
                responses[idx].replace("{}", &count)
            }
            
            Intent::QuestionAboutUser => {
                let responses = self.responses.get("question_about_user").unwrap();
                let idx = rng.gen_range(0..responses.len());
                responses[idx].clone()
            }
            
            Intent::Opinion(_) => {
                let responses = self.responses.get("opinion_agree").unwrap();
                let idx = rng.gen_range(0..responses.len());
                responses[idx].clone()
            }
            
            Intent::Agreement => {
                let responses = vec![
                    "I'm glad we agree! Great minds think alike!".to_string(),
                    "Exactly! We're on the same wavelength!".to_string(),
                ];
                let idx = rng.gen_range(0..responses.len());
                responses[idx].clone()
            }
            
            Intent::Disagreement => {
                let responses = vec![
                    "Fair enough! Different perspectives make conversations interesting!".to_string(),
                    "I respect that! There's often no single right answer.".to_string(),
                ];
                let idx = rng.gen_range(0..responses.len());
                responses[idx].clone()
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
            
            Intent::Statement(stmt) => {
                let lower = stmt.to_lowercase();
                if lower.contains("love") {
                    let responses = vec![
                        "That's wonderful! Love is such a powerful emotion!".to_string(),
                        "I'm so glad to hear that! What do you love most about it?".to_string(),
                    ];
                    let idx = rng.gen_range(0..responses.len());
                    return responses[idx].clone();
                }
                if lower.contains("hate") {
                    let responses = vec![
                        "That's frustrating. Want to talk about why?".to_string(),
                        "I hear you. Sometimes things just don't work out the way we want.".to_string(),
                    ];
                    let idx = rng.gen_range(0..responses.len());
                    return responses[idx].clone();
                }
                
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
    
    /// Returns the loaded pattern count as a string
    fn pattern_count_str() -> String {
        PATTERN_COUNT
            .get()
            .map(|n| n.to_string())
            .unwrap_or_else(|| "800".to_string())
    }

    fn validate_grammar(&self, sentence: &str) -> bool {
        let lower = sentence.to_lowercase();
        let words = split_words(&lower);
        if words.is_empty() {
            return false;
        }
        
        let tagged: Vec<WordType> = words.iter()
            .map(|w| self.lexicon.get_type_dynamic(w))
            .collect();
        
        for i in 0..words.len() {
            if let WordType::Number = tagged[i] {
                if let Some(next_idx) = words.get(i + 1) {
                    let next_tag = &tagged[i + 1];
                    if matches!(next_tag, WordType::NounSg | WordType::NounPl) {
                        if !self.lexicon.check_number_agreement(&words[i], next_idx, next_tag) {
                            return false;
                        }
                    }
                }
            }
        }
        
        let trimmed = sentence.trim();
        let has_question_mark = trimmed.ends_with('?');
        let lower_trimmed = trimmed.to_lowercase();
        
        let is_question_word_start = lower_trimmed.starts_with("what ") ||
                                      lower_trimmed.starts_with("where ") ||
                                      lower_trimmed.starts_with("when ") ||
                                      lower_trimmed.starts_with("why ") ||
                                      lower_trimmed.starts_with("who ") ||
                                      lower_trimmed.starts_with("whom ") ||
                                      lower_trimmed.starts_with("whose ") ||
                                      lower_trimmed.starts_with("which ") ||
                                      lower_trimmed.starts_with("how ");
        
        let is_question = has_question_mark || is_question_word_start;
        let is_short_input = words.len() <= 2;
        let lower_sentence = sentence.to_lowercase();
        let is_negative = lower_sentence.contains(" not ") || 
                          lower_sentence.contains("n't") ||
                          lower_sentence.starts_with("not ") ||
                          lower_sentence.contains(" never ") ||
                          lower_sentence.contains(" no ");
        
        let pattern_matches = if is_question {
            let q_matches = self.lexicon.match_question_pattern(&words);
            if !q_matches.is_empty() {
                q_matches
            } else {
                let echo_matches = self.lexicon.match_echo_pattern(&words);
                if !echo_matches.is_empty() {
                    echo_matches
                } else if is_short_input {
                    self.lexicon.match_pattern_by_purpose(&words, PatternPurpose::Fragment)
                } else {
                    self.lexicon.match_pattern(&words)
                }
            }
        } else if is_negative {
            let n_matches = self.lexicon.match_negative_pattern(&words);
            if !n_matches.is_empty() {
                n_matches
            } else if is_short_input {
                self.lexicon.match_pattern_by_purpose(&words, PatternPurpose::Fragment)
            } else {
                self.lexicon.match_pattern(&words)
            }
        } else {
            let s_matches = self.lexicon.match_pattern(&words);
            if !s_matches.is_empty() {
                s_matches
            } else if is_short_input {
                self.lexicon.match_pattern_by_purpose(&words, PatternPurpose::Fragment)
            } else {
                vec![]
            }
        };
        
        !pattern_matches.is_empty()
    }
    
    fn get_pattern_count(&self) -> usize {
        self.lexicon.patterns.len()
    }
}

fn print_banner() {
    let count = PATTERN_COUNT
        .get()
        .map(|n| n.to_string())
        .unwrap_or_else(|| "800".to_string());

    println!("{}", "╔══════════════════════════════════════════════════════════════╗".cyan());
    println!("{}", "║                    🤖 LEΧΙ CHATBOT 🤖                        ║".cyan().bold());
    println!("{}", "║         Grammar-Aware Conversational Assistant               ║".cyan());
    println!("{}", "╠══════════════════════════════════════════════════════════════╣".cyan());
    println!("{}", format!("║  • {} grammar patterns loaded and ready                    ║", format!("{:<4}", count)).cyan());
    println!("{}", "║  • Chat naturally — I understand real English grammar!       ║".cyan());
    println!("{}", "║  • WH-Questions: what, where, when, why, who, which, how     ║".cyan());
    println!("{}", "║  • Echo Questions: 'You went where?', 'With who?'            ║".cyan());
    println!("{}", "║  • Validate possessives: 'John's car', 'dogs' park'          ║".cyan());
    println!("{}", "║  • Validate numbers: 'two cats', 'one cat', 'half the pizza' ║".cyan());
    println!("{}", "║  • Validate relative clauses: 'the cat that is sleeping'     ║".cyan());
    println!("{}", "║  • Ask me questions — I understand all question types!       ║".cyan());
    println!("{}", "║  • Tell me how you feel, ask questions, share thoughts       ║".cyan());
    println!("{}", "║  • I remember our conversations and your name!               ║".cyan());
    if VOICE.is_available() {
        println!("{}", "║  • 🎀 Feminine voice enabled — type :voice to toggle         ║".cyan());
    } else {
        println!("{}", "║  • 🔇 Voice not available — install espeak for speech          ║".cyan());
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
        println!("  {} - Turn voice on", ":voice on".yellow());
        println!("  {} - Turn voice off", ":voice off".yellow());
        println!("  {} - Set speaking speed (0.5 to 2.0)", ":rate <0.5-2>".yellow());
        println!("  {} - Set voice pitch (0 to 99, higher = more feminine)", ":pitch <0-99>".yellow());
    }
    println!("  {} - Show conversation memory", ":memory".yellow());
    println!("  {} - Clear conversation memory", ":clear".yellow());
    println!("  {} - Show available grammar patterns", ":patterns".yellow());
    println!("  {} - Show grammar validation status", ":grammar".yellow());
    println!("  {} - Show pattern count", ":count".yellow());
    println!();
    println!("{}", "💡 THINGS TO TRY".bold().green());
    println!("  • WH-Questions: \"What is your name?\", \"Where are you from?\"");
    println!("  • WH-Questions: \"Why is the sky blue?\", \"How does that work?\"");
    println!("  • Echo Questions: \"You went where?\", \"With who?\", \"He said what?\"");
    println!("  • Possessives: \"John's car\", \"the dogs' park\", \"children's books\"");
    println!("  • Numbers: \"I have two cats\", \"one cat\", \"half the pizza\", \"twenty-three\"");
    println!("  • Relative clauses: \"The cat that is sleeping is tired\"");
    println!("  • Questions: \"Where is the station?\", \"What are you doing?\"");
    println!("  • Greetings: \"Hello!\" or \"Hey there!\"");
    println!("  • Feelings: \"I'm happy\" or \"I feel tired\"");
    println!("  • Tell me your name: \"My name is Alex\"");
    println!("  • Ask for a joke: \"Tell me a joke\"");
    println!("  • Grammar check: \"check grammar\" before a sentence");
    println!();
    if VOICE.is_available() {
        println!("{}", "🎀 VOICE COMMANDS".bold().magenta());
        println!("  • {} - Turn my voice on/off", ":voice".yellow());
        println!("  • {} - Turn voice on", ":voice on".yellow());
        println!("  • {} - Turn voice off", ":voice off".yellow());
        println!("  • {} - Make me speak slower", ":rate 0.7".yellow());
        println!("  • {} - Make me speak faster", ":rate 1.5".yellow());
        println!("  • {} - Reset to normal speed", ":rate 1.0".yellow());
        println!("  • {} - Higher pitch = more feminine", ":pitch 75".yellow());
        println!("  • {} - Lower pitch = more masculine", ":pitch 40".yellow());
        println!("  • {} - Reset to default feminine pitch", ":pitch 65".yellow());
        println!();
    }
    println!("{}", "═══════════════════════════════════════════════════════════════".cyan());
    println!();
}

fn main() {
    let bot = Chatbot::new();
    let pattern_count = bot.get_pattern_count();

    print_banner();

    let welcome = if VOICE.is_available() {
        format!(
            "Hello! I'm Lexi, your talking grammar-aware chatbot! I have loaded {} grammar patterns \
             covering WH-questions (what, where, when, why, who, which, how), echo questions, \
             possessives, questions, negations, numbers, relative clauses, and much more.",
            pattern_count
        )
    } else {
        format!(
            "Hello! I'm Lexi, your grammar-aware chatbot! I have loaded {} grammar patterns \
             covering WH-questions (what, where, when, why, who, which, how), echo questions, \
             possessives, questions, negations, numbers, relative clauses, and much more. (Voice not available — text chat only)",
            pattern_count
        )
    };

    println!("{}", format!("🤖 Lexi: {}", welcome).cyan().bold());

    if VOICE.is_available() {
        sleep(Duration::from_millis(500));
        VOICE.speak(&welcome);
        println!("{}", "   🎀 Feminine voice enabled — you should hear me speak!".dimmed());
    } else {
        println!("{}", "   💡 To enable voice: sudo apt-get install espeak".dimmed());
        println!("{}", "   For better voices: sudo apt-get install espeak-mbrola mbrola-us1".dimmed());
    }

    println!("{}", "   Try asking me: 'What is a possessive noun?' or 'Why is grammar important?'\n".dimmed());
    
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
            if input == ":voice" || input.starts_with(":voice ") {
                if let Ok(mut memory) = MEMORY.lock() {
                    let parts: Vec<&str> = input.split_whitespace().collect();
                    if parts.len() == 1 {
                        memory.toggle_voice();
                    } else if parts.len() == 2 {
                        match parts[1] {
                            "on" => memory.voice_enabled = true,
                            "off" => memory.voice_enabled = false,
                            _ => {
                                println!("{}", "🤖 Lexi: Use ':voice', ':voice on', or ':voice off'".cyan().bold());
                                continue;
                            }
                        }
                    }
                    
                    let status = if memory.voice_enabled { "enabled ✅" } else { "disabled 🔇" };
                    let msg = format!("Voice {}.", status);
                    println!("{}", format!("🤖 Lexi: {}", msg).cyan().bold());
                    if memory.voice_enabled {
                        VOICE.speak(&msg.replace(" ✅", "").replace(" 🔇", ""));
                    }
                }
                continue;
            }
            
            if input.starts_with(":rate") {
                let parts: Vec<&str> = input.split_whitespace().collect();
                if parts.len() == 2 {
                    if let Ok(rate) = parts[1].parse::<f32>() {
                        if let Ok(mut memory) = MEMORY.lock() {
                            memory.set_voice_rate(rate);
                            let msg = format!("Speaking rate set to {:.1}", memory.voice_rate);
                            println!("{}", format!("🤖 Lexi: {}", msg).cyan().bold());
                            if memory.voice_enabled {
                                VOICE.speak(&msg);
                            }
                        }
                    } else {
                        println!("{}", "🤖 Lexi: Please provide a number between 0.5 and 2.0".cyan().bold());
                    }
                } else {
                    println!("{}", "🤖 Lexi: Usage: :rate <0.5-2.0>".cyan().bold());
                }
                continue;
            }
            
            if input.starts_with(":pitch") {
                let parts: Vec<&str> = input.split_whitespace().collect();
                if parts.len() == 2 {
                    if let Ok(pitch) = parts[1].parse::<i32>() {
                        if let Ok(mut memory) = MEMORY.lock() {
                            memory.set_voice_pitch(pitch - 50);
                            let msg = format!("Voice pitch set to {} (higher = more feminine)", pitch);
                            println!("{}", format!("🤖 Lexi: {}", msg).cyan().bold());
                            if memory.voice_enabled {
                                VOICE.speak(&msg);
                            }
                        }
                    } else {
                        println!("{}", "🤖 Lexi: Please provide a number between 0 and 99".cyan().bold());
                    }
                } else {
                    println!("{}", "🤖 Lexi: Usage: :pitch <0-99> (65 is feminine)".cyan().bold());
                }
                continue;
            }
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
            ":grammar" => {
                if let Ok(mut memory) = MEMORY.lock() {
                    memory.grammar_feedback_preferences = !memory.grammar_feedback_preferences;
                    let status = if memory.grammar_feedback_preferences { "enabled" } else { "disabled" };
                    let msg = format!("Grammar feedback {}.", status);
                    println!("{}", format!("🤖 Lexi: {}", msg).cyan().bold());
                    if VOICE.is_available() && memory.voice_enabled {
                        VOICE.speak(&msg);
                    }
                }
                continue;
            }
            ":count" => {
                let count = bot.get_pattern_count();
                let msg = format!("I have exactly {} grammar patterns loaded.", count);
                println!("{}", format!("🤖 Lexi: {}", msg).cyan().bold());
                if VOICE.is_available() {
                    if let Ok(memory) = MEMORY.lock() {
                        if memory.voice_enabled {
                            VOICE.speak(&msg);
                        }
                    }
                }
                continue;
            }
            ":memory" => {
                if let Ok(memory) = MEMORY.lock() {
                    println!("{}", "🤖 Lexi: ".cyan().bold());
                    println!("   📝 Conversation Memory:");
                    if let Some(name) = &memory.user_name {
                        println!("   • Name: {}", name.green());
                    } else {
                        println!("   • Name: {} (tell me your name!)", "(not provided)".dimmed());
                    }
                    println!("   • Interactions: {}", memory.interaction_count);
                    println!("   • Grammar patterns loaded: {}", bot.get_pattern_count());
                    if VOICE.is_available() {
                        println!("   • Voice: {}", if memory.voice_enabled { "🔊 On" } else { "🔇 Off" });
                        println!("   • Voice rate: {:.1}", memory.voice_rate);
                        println!("   • Voice pitch: {} (0-99, 65=feminine)", memory.voice_pitch + 50);
                    }
                    if let Some(mood) = &memory.state.user_mood {
                        println!("   • Last mood: {}", mood);
                    }
                    if let Some(grammar_result) = memory.state.last_grammar_result {
                        println!("   • Last grammar check: {}", if grammar_result { "✓ Pass" } else { "✗ Fail" });
                    }
                    if !memory.state.topics_discussed.is_empty() {
                        println!("   • Topics discussed: {}", memory.state.topics_discussed.join(", "));
                    }
                    if let Some(wh_q) = &memory.state.last_wh_question {
                        println!("   • Last WH-question type: {}", wh_q);
                    }
                }
                continue;
            }
            ":clear" => {
                if let Ok(mut memory) = MEMORY.lock() {
                    memory.context.clear();
                    memory.user_preferences.clear();
                    memory.state = ConversationState::new();
                    memory.interaction_count = 0;
                    let msg = "Conversation history cleared (but I still remember your name!)";
                    println!("{}", format!("🤖 Lexi: {}", msg).cyan().bold());
                    if VOICE.is_available() && memory.voice_enabled {
                        VOICE.speak(msg);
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
        
        // Process the user input
        let words = split_words(&input.to_lowercase());
        let is_grammatical = bot.validate_grammar(input);
        let intent = bot.classify_intent(input, &words, &[]);
        
        if intent == Intent::GrammarCheck {
            if is_grammatical {
                println!("{}", "   ✓ Grammar: CORRECT".green().bold());
            } else {
                println!("{}", "   ✗ Grammar: INCORRECT".red().bold());
                
                let patterns = bot.lexicon.match_pattern(&words);
                if !patterns.is_empty() {
                    println!("   📋 Matched pattern: {}", patterns.join(", ").cyan());
                } else {
                    let diag = bot.lexicon.diagnose(&words);
                    if let Some(pat) = diag.best_pattern {
                        println!("   📋 Closest pattern: {}", pat.yellow());
                    }
                    if !diag.unknown.is_empty() {
                        println!("   ❓ Unknown words: {}", diag.unknown.join(", ").yellow());
                    }
                    if let Some(fail) = diag.best_fail {
                        println!("   💡 {}", fail.friendly_message().yellow());
                    }
                }
            }
        }
        
        // Show helpful tip for WH-questions that are valid
        if is_grammatical && matches!(intent, Intent::WhatQuestion(_) | Intent::WhereQuestion(_) | 
                                       Intent::WhenQuestion(_) | Intent::WhyQuestion(_) | 
                                       Intent::WhoQuestion(_) | Intent::HowQuestion(_) | 
                                       Intent::WhichQuestion(_) | Intent::EchoQuestion(_)) {
            let q_type = match intent {
                Intent::WhatQuestion(_) => "what",
                Intent::WhereQuestion(_) => "where",
                Intent::WhenQuestion(_) => "when",
                Intent::WhyQuestion(_) => "why",
                Intent::WhoQuestion(_) => "who",
                Intent::HowQuestion(_) => "how",
                Intent::WhichQuestion(_) => "which",
                Intent::EchoQuestion(_) => "echo",
                _ => "",
            };
            if !q_type.is_empty() && q_type != "echo" {
                println!("{}", format!("   💡 Great '{}' question! {}",
                    q_type, 
                    match q_type {
                        "what" => "It asks about things, actions, or information.",
                        "where" => "It asks about location or place.",
                        "when" => "It asks about time.",
                        "why" => "It asks about reasons or explanations.",
                        "who" => "It asks about people or persons.",
                        "how" => "It asks about manner, condition, or degree.",
                        "which" => "It asks about choices between options.",
                        _ => "",
                    }).dimmed());
            }
        }
        
        if let Ok(memory) = MEMORY.lock() {
            if memory.grammar_feedback_preferences && !is_grammatical && !input.starts_with(':') && words.len() > 2 && !matches!(intent, Intent::GrammarCheck | Intent::WhatQuestion(_) | Intent::WhereQuestion(_) | Intent::WhenQuestion(_) | Intent::WhyQuestion(_) | Intent::WhoQuestion(_) | Intent::HowQuestion(_) | Intent::WhichQuestion(_)) {
                let lower = input.to_lowercase();
                if !lower.starts_with("what") && !lower.starts_with("how") && !lower.starts_with("why") && !lower.starts_with("when") && !lower.starts_with("where") && !lower.starts_with("who") {
                    let diag = bot.lexicon.diagnose(&words);
                    if let Some(fail) = diag.best_fail {
                        println!("{}", format!("   💡 {}", fail.friendly_message()).yellow());
                    } else {
                        println!("{}", "   💡 Tip: I understood you, but the grammar could be adjusted".dimmed().yellow());
                    }
                }
            }
        }
        
        let response = bot.generate_response(intent, input);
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
            memory.state.last_input = Some(input.to_string());
        }
        
        println!();
    }
}