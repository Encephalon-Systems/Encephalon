//! Throwaway probe: replay small conversations against a FRESH mind and print
//! each reply, so a failure found by talking to Lexi can be paired with a
//! control that differs in one thing.
//!
//!   cargo run --release -p lexi --example probe_turns
//!
//! Each conversation is a list of turns separated by `|`.

use lexi::answer::{reply_to_turn, sense_misgiving, Context, Mind};
use lexicon_grammaticae::patterns::init_patterns;
use lexicon_grammaticae::validator::Validator;
use lexicon_grammaticae::Lexicon;

const CONVERSATIONS: &[&str] = &[
    // --- second conversation (2026-12-15) -------------------------------
    // 1. introduction with an occupation
    "Hi there! I'm Priya and I work as a nurse.|What is my name?|What do I do for work?",
    "I'm Priya and I like painting.|What is my name?",
    "I am a nurse.|What do I do?",
    // 2. a taught name is answered from memory before the dictionary
    "My brother is called Arjun.|Who is Arjun?",
    "Who is Arjun?",
    // 3. an exclamation is not a question
    "What a beautiful day it is!",
    "What a mess!",
    "What is a day?",
    // 5. reminders with a name
    "Remind me to call John tomorrow.|What do I need to do tomorrow?",
    "Remind me to call my mom tomorrow.",
    // 6/7 lexicon
    "The data are inconclusive.",
    "My mom is a teacher.",
    // 8/9/10 over-accepts
    "Me and him went to the park.",
    "He and I went to the park.",
    "Each of the students have a book.",
    "Each of the students has a book.",
    "The informations are wrong.",
    "The information is wrong.",
    // 11. prose
    "Lily planted seeds in the spring. She watered them every day. By summer, tall sunflowers grew in her garden.|What did Lily plant?|What happened first?|What did Lily do after she planted the seeds?",
    // 12. arithmetic
    "Ben has 3 red balls and 4 blue balls. How many balls does Ben have?",
    "Ben has 3 red balls and 4 blue balls. How many red balls does Ben have?",
    "What is 15% of 80?",
    "What is 50 percent of 30?",
    "If x + 5 = 12, what is x?",
    "What is x if x + 5 = 12?",
    // 13. quantifiers and sense
    "Some students are tall. Are all students tall?",
    "All students are tall. Are all students tall?",
    "My dog drank the music.",
    "My dog drank the water.",
    "She composed the music.",
    "He wrote a song.",
    "They heard the music.",
    "Ben has 3 red balls and 4 blue balls. How many blue balls does Ben have?",
    "Sara had 12 stickers. She gave 5 stickers to her friend. How many stickers does Sara have now?",
    "There are 4 boxes. Each box holds 6 crayons. How many crayons are there in all?",
];

fn main() {
    let only = std::env::var("PROBE_ONLY").ok();
    let mut lexicon = Lexicon::new();
    lexicon.load_all();
    init_patterns(&mut lexicon);
    let validator = Validator::new(&lexicon);
    let scratch = std::env::temp_dir().join("lexi_probe_turns_nonexistent.postcard");

    for convo in CONVERSATIONS.iter().filter(|c| only.as_deref().is_none_or(|o| c.contains(o))) {
        let mut mind = Mind::load(scratch.to_str().unwrap()).expect("fresh mind");
        let mut ctx = Context::new();
        println!("──────────");
        for turn in convo.split('|') {
            let reply = reply_to_turn(&mut ctx, &mut mind, &lexicon, &validator, turn);
            println!("you  > {turn}\nlexi > {}", reply.replace('\n', "\n       "));
            if !turn.trim_end().ends_with('?') {
                if let Some(aside) = sense_misgiving(&validator.validate(turn)) {
                    println!("       ({aside})");
                }
            }
        }
    }
}
