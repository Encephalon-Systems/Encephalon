// The grammar engine's verdict on each of Lingua's 16 trained replies, per
// sentence, with a control that swaps the copied slots for ordinary words.
// Every reply is ordinary English, so a reject here is an ENGINE false reject.
//
//   cargo run --release --example probe_lingua_replies
use lexicon_grammaticae::patterns::init_patterns;
use lexicon_grammaticae::utils::split_sentences;
use lexicon_grammaticae::{resolve_like_validator, Lexicon, Validator};

fn main() {
    let mut lex = Lexicon::new();
    lex.load_all();
    init_patterns(&mut lex);
    let v = Validator::new(&lex);
    let replies = [
        "What do you like about rowing, Ada?",
        "Nice to meet you, Ada. How often do you practice rowing?",
        "Ada likes rowing.",
        "Did you and Ada enjoy rowing?",
        "What do you enjoy about rowing?",
        "How did rowing go?",
        "What made you want to try rowing?",
        "Nice to meet you, Ada. How are you?",
        "What happened?",
        "What are you excited about?",
        "Would you like to take a break?",
        "Hello! How are you?",
        "You're welcome!",
        "Goodbye! See you soon.",
        "What would you rather do?",
        "What do you and Ada like about rowing?",
        // Controls: the same frames with a plain noun and a common name.
        "How did the game go?",
        "What do you like about music, John?",
        "Did you and John enjoy the game?",
    ];
    for r in replies {
        for s in split_sentences(r) {
            let s = s.trim();
            let d = v.validate(s);
            let (_, tags) = resolve_like_validator(&lex, s);
            println!("{:<9} {:<42} {:?}", format!("{:?}", d.result), s, tags);
        }
    }
}
