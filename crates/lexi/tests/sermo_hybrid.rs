//! The hybrid: Lexi's rules answer first; Sermo speaks only where they were
//! silent or gave a STOCK reply, and only what its guards and the grammar
//! engine allow. Evaluation: `examples/evaluate_sermo.rs`.

use lexi::answer::{reply_to_turn, Context, Mind};
use lexicon_grammaticae::{init_patterns, Lexicon, Validator};

fn talk(lex: &Lexicon, turns: &[&str]) -> Vec<String> {
    let v = Validator::new(lex);
    let (mut ctx, mut mind) = (Context::new(), Mind::new());
    turns.iter().map(|t| reply_to_turn(&mut ctx, &mut mind, lex, &v, t)).collect()
}

#[test]
fn sermo_hybrid() {
    let mut lex = Lexicon::new();
    lex.load_all();
    init_patterns(&mut lex);

    // RULES FIRST for anything the rules WORKED OUT: a computed answer and an
    // admission of not knowing are never replaced (decided 2026-12-19).
    let r = talk(&lex, &["What is the capital of Peru?"]);
    assert_eq!(r[0], "The capital of Peru is Lima.");
    let r = talk(&lex, &["Who won the world cup?", "Why is the sky so pretty tonight?"]);
    assert!(r[0].starts_with("I don't know") && r[0].contains("arithmetic"), "{}", r[0]);
    assert!(!r[1].contains("arithmetic") && !r[1].contains("parses"), "{}", r[1]);

    // Where the rules were SILENT, Sermo picks the plan that carries the
    // user's own words, and the grammar engine writes it.
    let r = talk(&lex, &["I tried rowing today.", "Why?"]);
    assert_eq!(r[0], "How did rowing go?");
    // ATTRIBUTED: "why?" says the model chose it and what the rules had.
    assert!(r[1].contains("Sermo") && r[1].contains("Tell me more about that."), "{}", r[1]);
    assert!(r[1].contains("chose the reply: to ask how rowing went") && r[1].contains("grammar engine wrote"), "{}", r[1]);
    let r = talk(&lex, &["Today I went rowing with Ada."]);
    assert_eq!(r[0], "Did you and Ada enjoy rowing?");
    let r = talk(&lex, &["Ada and I enjoy rowing."]);
    assert_eq!(r[0], "What do you and Ada like about rowing?");

    // A farewell stays a farewell.
    let r = talk(&lex, &["Bye for now."]);
    assert!(r[0].starts_with("Goodbye"), "{}", r[0]);
    // A feeling question is about the feeling named.
    let r = talk(&lex, &["I feel sad today."]);
    assert!(!r[0].contains("happy"), "{}", r[0]);
    // Weariness is offered a break, and a goal's opening question replaced
    // by Sermo is dropped with it: the user is not held to a question they
    // never saw.
    let r = talk(&lex, &["I am tired.", "Yes."]);
    assert_eq!(r[0], "Would you like to take a break?");
    assert!(!r[1].to_lowercase().contains("pajamas"), "{}", r[1]);

    // GUARDED: free text never answers a question, never replaces what Lexi
    // just learned, and never claims what Lexi cannot know.
    let r = talk(&lex, &["Gizmos are dogs."]);
    assert!(r[0].contains("gizmo is a dog"), "{}", r[0]);
    let r = talk(&lex, &["I'm thirsty."]);
    assert!(!r[0].contains("look"), "{}", r[0]);
}
