use lexicon_grammaticae::lexicon::Lexicon;
use lexicon_grammaticae::patterns;
use lexicon_grammaticae::validator::Validator;

fn main() {
    let mut lex = Lexicon::new();
    lex.load_all();
    patterns::init_patterns(&mut lex);
    let v = Validator::new(&lex);
    for s in [
        // the five logged sentences
        "What can you do?",
        "What could you do?",
        "What will you do?",
        "What shall we do?",
        "What are we going to do?",
        // siblings of the new pattern
        "What is she going to do?",
        "When are we going to see the doctor?",
        "What is the dog going to do?",
        // regression guards for the resolver changes
        "She called you",
        "I depend on you",
        "Can you swim?",
        "the can is empty",
        "he opened the can",
        "She called you",
        "Did you sleep?",
        "They saw you",
        "Had you seen it?",
    ] {
        let pats = v.get_matched_patterns(s);
        println!("{} {:?} tags: {:?}", if pats.is_empty() { "✗" } else { "✓" }, s, v.get_tags(s));
    }
}
