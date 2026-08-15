//! Which source answers, and could Prolog have answered instead?
//!
//! Distinguishes a PRECEDENCE fault (dictionary consulted before the KB) from
//! a PARSE gap (the KB was asked first, could not read the question, and the
//! dictionary picked up a question the KB holds facts for).
use lexi_test::{enkyklios, tools};

fn main() {
    let zoo = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../lexicon_enkyklios/knowledge");
    let mut kb = Some(enkyklios::engine(&zoo).expect("kb"));
    let lexicon = lexi_test::engine();

    let questions = [
        "What is a lion?",
        "Define lion.",
        "Tell me about a lion.",
        "What is a tiger?",
        "How much does a lion weigh?",
        "What is the lifespan of a lion?",
        "Is a lion a carnivore?",
        "What is a theorem?",
    ];

    println!("{:<34} {:<26} {}", "question", "answered by", "does Prolog know the subject?");
    for q in questions {
        let answered = tools::consult_with_enkyklios(&lexicon, &mut kb, q);
        let by = match &answered {
            Some(c) => c.source.screen_label(),
            None => "(nothing)",
        };
        // Independently: does the KB hold ANY fact about the last content word?
        let subject = q.trim_end_matches(['?', '.'])
            .split_whitespace().last().unwrap_or("").to_lowercase();
        let kb_knows = kb
            .as_mut()
            .map(|k| k.query_succeeds(&format!("animal({subject}).")).unwrap_or(false))
            .unwrap_or(false);
        println!("{q:<34} {by:<26} {}", if kb_knows { "YES" } else { "no" });
    }
}
