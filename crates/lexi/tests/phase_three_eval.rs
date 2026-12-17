use lexi::answer::{Context, Mind, reply_to_turn};
use lexicon_grammaticae::{Lexicon, Validator, init_patterns};

#[test]
fn transfer_context_and_evidence() {
    let mut lex = Lexicon::new();
    lex.load_all();
    init_patterns(&mut lex);
    let v = Validator::new(&lex);
    let mut failures = Vec::new();
    let mut count = 0;
    for (past, passive, base) in [
        ("gave", "given", "give"),
        ("sent", "sent", "send"),
        ("lent", "lent", "lend"),
    ] {
        let a = format!("Nora {past} Sam seven books near the bridge on Friday.");
        let b = format!("Two books were {passive} to Sam by Nora at the museum on Monday.");
        for passage in [false, true] {
            for (suffix, expected, source, other) in [
                ("near the bridge", "7.", "bridge", "museum"),
                ("on Monday", "2.", "museum", "bridge"),
                ("near the bridge on Friday", "7.", "bridge", "museum"),
                ("at the museum on Monday", "2.", "museum", "bridge"),
                ("at the museum on Friday", "", "", ""),
                ("at the bridge", "", "", ""),
                ("", "which", "", ""),
            ] {
                let mut ctx = Context::new();
                let mut mind = Mind::new();
                let mut ask =
                    |s: &str| reply_to_turn(&mut ctx, &mut mind, &lex, &v, s).to_lowercase();
                let q = format!("How many books did Nora {base} Sam {suffix}")
                    .trim_end()
                    .to_owned()
                    + "?";
                let answer = if passage {
                    ask(&format!("{a} {b} {q}"))
                } else {
                    ask(&a);
                    ask(&b);
                    ask(&q)
                };
                let ok = match expected {
                    "" => answer.contains("doesn't say enough to decide"),
                    "which" => answer.contains("which"),
                    _ => answer == expected,
                };
                count += 1;
                if !ok {
                    failures.push(format!("{passage} {q} => {answer}"));
                }
                if !source.is_empty() {
                    let why = ask("Why?");
                    count += 1;
                    if !why.contains(source) || why.contains(other) {
                        failures.push(format!("{passage} {q} why => {why}"));
                    }
                }
            }
        }
    }
    println!("{} of {count} passed", count - failures.len());
    assert!(failures.is_empty(), "{failures:#?}");
}
