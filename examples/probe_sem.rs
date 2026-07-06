use lexicon_grammaticae::patterns::init_patterns;
use lexicon_grammaticae::validator::Validator;
use lexicon_grammaticae::Lexicon;

fn main() {
    let mut lexicon = Lexicon::new();
    lexicon.load_all();
    init_patterns(&mut lexicon);
    let validator = Validator::new(&lexicon);
    let cases: &[(&str, bool)] = &[
        // SHOULD be invalid now
        ("they jumped slept", false),
        ("she sang danced", false),
        ("they heightened photoed", false),
        ("they slept in the dog ran", false),
        ("they walked by the cat slept", false),
        ("they walk jumped", false),
        ("they jumped slept the box", false),
        // SHOULD stay valid
        ("they had jumped", true),
        ("they had finished the work", true),
        ("they have jumped", true),
        ("she has jumped", true),
        ("they got married", true),
        ("he gets paid", true),
        ("the window got broken", true),
        ("the man hired quit", true),
        ("they slept after they ran", true),
        ("they slept after the dog ran", true),
        ("they were sleeping after they ran", true),
        ("they slept once they finished", true),
        ("they ran before the storm hit", true),
        ("the cat sleeps", true),
        ("they walked in the park", true),
    ];
    let mut bad = 0;
    for (s, want) in cases {
        let got = validator.is_valid(s);
        let mark = if got == *want { "ok " } else { bad += 1; "BAD" };
        println!("[{}] want={:<5} got={:<5} {}", mark, want, got, s);
    }
    println!("\n{} mismatches", bad);
}
