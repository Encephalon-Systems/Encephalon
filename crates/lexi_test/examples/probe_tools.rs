//! Which questions can the ENGINE answer on its own?
//!
//! lexi_test currently uses the engine only as a judge: the model speaks and
//! the validator grades. But the engine also KNOWS things — arithmetic through
//! `math::calc`, elements and particles through `science`, definitions and
//! synonyms through the thesaurus. Anything on that list is a question a 1.5B
//! model should not be burning 400 tokens of chain-of-thought on.
//!
//! This probe measures the boundary: which shapes reach an answer, and which
//! fall through. Each question is paired with a CONTROL — a phrasing that
//! should behave the same way — because a router that works for "2 + 2" and
//! fails for "what is 2 + 2?" is worse than no router at all.
//!
//! `cargo run --release -p lexi_test --example probe_tools`

use lexi::answer;
use lexi_test::tools;

fn main() {
    let lexicon = lexi_test::engine();

    // (question, control phrasing of the same question)
    let pairs = [
        ("2 + 2", "What is 2 + 2?"),
        ("2+2", "what's 2+2?"),
        ("12 * 12", "What is 12 times 12?"),
        ("What is 100 / 4?", "100 / 4"),
        ("sqrt(16)", "What is the square root of 16?"),
        ("derivative of x^2", "What is the derivative of x^2?"),
        ("solve x + 3 = 7", "What is x if x + 3 = 7?"),
        ("helium", "What is helium?"),
        ("What is a dog?", "define dog"),
        ("a synonym for happy", "What is a synonym for happy?"),
        ("the opposite of bold", "What is the opposite of bold?"),
        ("What is a photon?", "photon"),
    ];

    let mut both = 0;
    let mut one = 0;
    let mut neither = 0;
    for (q, control) in pairs {
        let a = answer::answer(&lexicon, q);
        let b = answer::answer(&lexicon, control);
        let mark = match (a.is_some(), b.is_some()) {
            (true, true) => {
                both += 1;
                "both"
            }
            (false, false) => {
                neither += 1;
                "NEITHER"
            }
            _ => {
                one += 1;
                "ASYMMETRIC"
            }
        };
        println!("{mark:>11}  {q:<28} | {control}");
        if let Some(a) = &a {
            println!("              -> {}", first_line(a));
        }
        if a.is_none() {
            if let Some(b) = &b {
                println!("              -> (control only) {}", first_line(b));
            }
        }
    }
    println!("\nboth {both} · asymmetric {one} · neither {neither}");

    // The second half of the boundary: of the questions the engine CAN answer,
    // which end the turn and which merely ground the model? A router that sends
    // definitions down the exact path would replace a reply with a template;
    // one that sends arithmetic down the grounding path leaves the model free
    // to think about 2 + 2, which is the complaint that prompted all of this.
    println!("\n{:>11}  {:<28} | {}", "route", "question", "what happens to the turn");
    for (q, control) in pairs {
        for text in [q, control] {
            let (route, detail) = match tools::consult(&lexicon, text) {
                Some(c) if c.is_final() => ("COMPUTED", first_line(&c.answer)),
                Some(c) => ("grounded", first_line(c.as_prompt_block().trim())),
                None => ("model", "(the model answers unaided)".to_string()),
            };
            println!("{route:>11}  {text:<28} | {detail}");
        }
    }
}

fn first_line(s: &str) -> String {
    let line = s.lines().next().unwrap_or_default();
    if line.chars().count() > 90 {
        format!("{}…", line.chars().take(90).collect::<String>())
    } else {
        line.to_string()
    }
}
