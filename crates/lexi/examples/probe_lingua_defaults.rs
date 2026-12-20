//! Throwaway: for turns that get a canned default reply today, what would
//! Lingua choose? Prints Lexi's reply and Lingua's raw choice.
use lexi::answer::{reply_to_turn, Context, Mind};
use lexicon_grammaticae::{init_patterns, Lexicon, Validator};

fn main() {
    let mut lex = Lexicon::new();
    lex.load_all();
    init_patterns(&mut lex);
    let v = Validator::new(&lex);
    let model = lexi::lingua::model();
    println!("lingua loaded: {}", model.is_some());
    for input in [
        "Who won the world cup?",
        "What is the capital of Peru?",
        "Do you have the ability to reason?",
        "Can you help me with my homework?",
        "Why is the sky so pretty tonight?",
        "My cat knocked a glass off the table.",
        "The weather was terrible yesterday.",
        "I finished my exams today!",
        "Thanks for your help.",
        "I am tired.",
        "Bye for now.",
        "I tried rowing with Ada today.",
        "I love painting.",
        "I think it will rain tomorrow.",
        "I feel sad today.",
        "I miss my grandmother.",
        "I want a new bike.",
        "I am happy.",
        "I'm hungry.",
        "What a lovely day!",
        "My sister plays the violin.",
        "My dog chewed my shoes.",
        "Goodbye.",
        "See you later.",
        "I went swimming with Bo yesterday.",
        "I hate rowing.",
        "I need some help.",
        "The cat is sleeping on the sofa.",
    ] {
        let (mut ctx, mut mind) = (Context::new(), Mind::new());
        let lexi = reply_to_turn(&mut ctx, &mut mind, &lex, &v, input);
        let raw = model.and_then(|m| m.reply(input)).unwrap_or_else(|| "-".into());
        let why = reply_to_turn(&mut ctx, &mut mind, &lex, &v, "Why?");
        let by_lingua = why.contains("Lingua");
        println!("{input}\n   lexi:   {lexi}{}\n   lingua: {raw}", if by_lingua { "   [LINGUA]" } else { "" });
    }
}
