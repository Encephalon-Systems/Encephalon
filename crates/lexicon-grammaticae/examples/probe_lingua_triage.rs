// Triage of the engine's rejects of Lingua's replies (probe_lingua_replies.rs).
//
//   cargo run --release --example probe_lingua_triage
//
// Each group is one rejected reply followed by controls that change ONE thing,
// so a group reads as a diagnosis: if swapping the gerund for a plain noun
// passes, the gerund is the fault; if every variant fails, the construction
// is missing. Prints verdict, tags and the pattern a pass rode.
use lexicon_grammaticae::patterns::init_patterns;
use lexicon_grammaticae::validator::ValidationResult;
use lexicon_grammaticae::{resolve_like_validator, Lexicon, Validator};

fn main() {
    let mut lex = Lexicon::new();
    lex.load_all();
    init_patterns(&mut lex);
    let v = Validator::new(&lex);
    let groups: &[&[&str]] = &[
        &["Ada likes rowing.", "Ada likes music.", "Ada likes swimming.", "She likes rowing.", "She likes to row."],
        &["How did rowing go?", "How did it go?", "How did the game go?", "Rowing is fun.", "Swimming is fun."],
        &["What do you enjoy about rowing?", "What do you enjoy about music?", "What do you enjoy about it?", "What do you enjoy?"],
        &["What do you like about rowing, Ada?", "What do you like about music?", "What do you like, Ada?", "What do you like?"],
        &["How often do you practice rowing?", "How often do you practice music?", "How often do you practice?", "Do you practice music?", "How often do you swim?"],
        &["Did you and Ada enjoy rowing?", "Did you and Ada enjoy it?", "Did you enjoy it?", "Did they enjoy it?", "Did Ada and Bo enjoy it?"],
        &["What do you and Ada like about rowing?", "What do you and Ada like?", "What do they like?"],
        &["What made you want to try rowing?", "What made you want to try it?", "What made you happy?", "What made you leave?", "What made you want it?"],
        &["What are you excited about?", "What are you talking about?", "Are you excited?", "What are you afraid of?", "You are excited about it."],
        &["Would you like to take a break?", "Would you like a break?", "Do you want to take a break?", "Would you take a break?", "Would you like to go?"],
        &["What would you rather do?", "What would you do?", "Would you rather stay?", "What would you like to do?"],
        &["Nice to meet you, Ada.", "Nice to meet you.", "Nice to see you.", "It is nice to meet you."],
    ];
    for group in groups {
        for (i, s) in group.iter().enumerate() {
            let d = v.validate(s);
            let ok = matches!(d.result, ValidationResult::Valid);
            let (_, tags) = resolve_like_validator(&lex, s);
            println!(
                "{} {:<7} {:<40} {:?} {}",
                if i == 0 { "*" } else { " " },
                if ok { "valid" } else { "REJECT" },
                s,
                tags,
                d.matched_patterns.first().map(String::as_str).unwrap_or(""),
            );
        }
        println!();
    }
}
