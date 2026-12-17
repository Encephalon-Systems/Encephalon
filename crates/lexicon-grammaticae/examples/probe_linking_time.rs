// A time word after a LINKING verb's predicate adjective.
//
//   cargo run --release --example probe_linking_time
//
// Found by talking to Lexi: "I feel sad today." rejected while "I feel sad."
// and "I am sad today." passed. Each case is paired with the control that
// already validates, so a failure isolates the time word after the adjective.
// Prints tags AND verdict, plus the pattern that matched a pass.
use lexicon_grammaticae::patterns::init_patterns;
use lexicon_grammaticae::validator::{ValidationResult, Validator};
use lexicon_grammaticae::{resolve_like_validator, Lexicon};

fn main() {
    let mut lex = Lexicon::new();
    lex.load_all();
    init_patterns(&mut lex);
    let v = Validator::new(&lex);

    // (case, control, should the case validate?)
    let cases: &[(&str, &str, bool)] = &[
        ("I feel sad today.", "I feel sad.", true),
        ("She feels happy today.", "She feels happy.", true),
        ("She seems tired today.", "She seems tired.", true),
        ("He looked happy yesterday.", "He looked happy.", true),
        ("They felt sick yesterday.", "They felt sick.", true),
        ("You look great tonight.", "You look great.", true),
        ("I will feel better tomorrow.", "I will feel better.", true),
        ("The soup tasted good yesterday.", "The soup tasted good.", true),
        ("I feel better now.", "I feel better.", true),
        // Copula controls: these already pass and must keep passing.
        ("I am sad today.", "I am sad.", true),
        ("The meeting is today.", "The meeting is late.", true),
        // Negatives: agreement must still be judged.
        ("She feel happy today.", "She feel happy.", false),
        ("I feels sad today.", "I feels sad.", false),
    ];

    let mut wrong = 0;
    for (case, control, want) in cases {
        let verdict = |s: &str| {
            let d = v.validate(s);
            let ok = !matches!(d.result, ValidationResult::Error);
            (ok, d)
        };
        let (ok, d) = verdict(case);
        let (cok, _) = verdict(control);
        let (_, tags) = resolve_like_validator(&lex, case);
        let mark = if ok == *want { "ok " } else { wrong += 1; "BAD" };
        println!(
            "{mark} {:<36} {:<6} (control {:<6}) {:?}  {:?}",
            case,
            if ok { "valid" } else { "reject" },
            if cok { "valid" } else { "reject" },
            tags,
            d.matched_patterns.first(),
        );
    }
    println!("\n{wrong} wrong of {}", cases.len());
}
