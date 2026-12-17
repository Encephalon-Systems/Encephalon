// Negative probe for the Lingua-reply wave: minimal pairs that must still
// REJECT, and the tags the new resolver rules must not disturb.
//   cargo run --release --example probe_lingua_neg
use lexicon_grammaticae::patterns::init_patterns;
use lexicon_grammaticae::validator::ValidationResult;
use lexicon_grammaticae::{resolve_like_validator, Lexicon, Validator};

fn main() {
    let mut lex = Lexicon::new();
    lex.load_all();
    init_patterns(&mut lex);
    let v = Validator::new(&lex);
    let bad = [
        "Does you and Ada like it?", "Do you and Ada likes it?", "Did you and Ada enjoyed it?",
        "What do he enjoy about music?", "What does you like about music?", "How does rowing goes?",
        "What do you likes about music?", "Would you rather stays?", "What are he talking about?",
        "What is you talking about?", "Ada like rowing.", "Rowing are fun.", "Does he likes rowing?",
        "How often does you practice music?", "What would you likes to do?", "What made you went?",
        "Is you excited about it?", "You is nice, Ada.", "Nice to meet he, Ada.",
        "What do you like about, Ada?", "Did Ada and Bo enjoyed it?",
    ];
    let mut leaks = 0;
    for s in bad {
        let d = v.validate(s);
        if matches!(d.result, ValidationResult::Valid) {
            leaks += 1;
            println!("LEAK   {:<38} {:?}", s, d.matched_patterns.first());
        }
    }
    println!("{leaks} leaks of {}", bad.len());
    for s in ["She is rowing.", "He avoids eating the cake.", "Before leaving the house, he ate.",
              "They kept running.", "I look forward to rowing.", "He talked about leaving the city.",
              "Did Ada leave?", "Dido and Aeneas sang."] {
        let (_, tags) = resolve_like_validator(&lex, s);
        let ok = matches!(v.validate(s).result, ValidationResult::Valid);
        println!("{} {:<36} {:?}", if ok { "valid " } else { "REJECT" }, s, tags);
    }
}
