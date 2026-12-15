//! Throwaway probe: replay small conversations against a FRESH mind and print
//! each reply, so a failure found by talking to Lexi can be paired with a
//! control that differs in one thing.
//!
//!   cargo run --release -p lexi --example probe_turns
//!
//! Each conversation is a list of turns separated by `|`.

use lexi::answer::{reply_to_turn, Context, Mind};
use lexicon_grammaticae::patterns::init_patterns;
use lexicon_grammaticae::validator::Validator;
use lexicon_grammaticae::Lexicon;

const CONVERSATIONS: &[&str] = &[
    // word problems: the benchmark shape, then a common-noun-name twin
    "Sara had 12 stickers. She gave 5 stickers to her friend.|How many stickers does Sara have now?",
    "Tom had 5 apples. He gave 2 apples to Ann.|How many apples does Tom have?",
    "Sara had 5 apples. She gave 2 apples to Ann.|How many apples does Sara have?",
    // passage + question in ONE turn
    "Mary went to the kitchen. John went to the garden. Mary picked up the apple. Where is the apple?",
    "Sara had 12 stickers. She gave 5 stickers to her friend. How many stickers does Sara have now?",
    "All birds have feathers. A penguin is a bird. Does a penguin have feathers?",
    // greeting glued to a statement
    "Hello! My name is Sam.|What is my name?",
    // a name followed by a coordinated clause
    "My name is Sam and I love astronomy.|What is my name?",
    "My name is Sam.|What is my name?",
    // "is called"
    "My cat is called Luna.|What is my cat called?|What is my cat's name?",
    // Mars
    "Jupiter is bigger than Earth.|Earth is bigger than Mars.|Is Jupiter bigger than Mars?",
    // relative clauses: the corpus shape and its controls
    "The book that I read yesterday was interesting.",
    "The book that I read was interesting.",
    "The book that I read yesterday was good.",
    "I read the book yesterday.",
    "The film was interesting.",
    // Mars in one turn
    "Jupiter is bigger than Earth. Earth is bigger than Mars. Is Jupiter bigger than Mars?",
    // pronoun prose
    "Sam is happy. She smiled at her friend.|Who smiled?",
    // rejects should say why when the validator knows
    "Him went to the store.",
    "I have went home.",
    "The cats is sleeping.",
    "Colorless green ideas sleep furiously.",
    "Sam is happy. Him went to the store.",
    // controls: strict agreement still wins, and a LEXICAL gender never yields
    "Sam met Mary. She smiled at him.|Who smiled?",
    "The man was happy. She smiled at her friend.|Who smiled?",
];

fn main() {
    let mut lexicon = Lexicon::new();
    lexicon.load_all();
    init_patterns(&mut lexicon);
    let validator = Validator::new(&lexicon);
    let scratch = std::env::temp_dir().join("lexi_probe_turns_nonexistent.postcard");

    for convo in CONVERSATIONS {
        let mut mind = Mind::load(scratch.to_str().unwrap()).expect("fresh mind");
        let mut ctx = Context::new();
        println!("──────────");
        for turn in convo.split('|') {
            let reply = reply_to_turn(&mut ctx, &mut mind, &lexicon, &validator, turn);
            println!("you  > {turn}\nlexi > {}", reply.replace('\n', "\n       "));
        }
    }
}
