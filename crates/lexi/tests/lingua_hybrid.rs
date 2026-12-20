//! The hybrid: Lexi's rules answer first, Lingua phrases only the turns they
//! were silent on, and Lingua's content checks decide whether its sentence is
//! used. Battery: `examples/probe_lingua_hybrid.rs`.

use lexi::answer::{reply_to_turn, Context, Mind};
use lexicon_grammaticae::{init_patterns, Lexicon, Validator};

fn talk(lex: &Lexicon, turns: &[&str]) -> Vec<String> {
    let v = Validator::new(lex);
    let (mut ctx, mut mind) = (Context::new(), Mind::new());
    turns.iter().map(|t| reply_to_turn(&mut ctx, &mut mind, lex, &v, t)).collect()
}

#[test]
fn lingua_hybrid() {
    let mut lex = Lexicon::new();
    lex.load_all();
    init_patterns(&mut lex);

    // RULES FIRST: a turn the rules answer keeps the rules' answer, even
    // where Lingua was trained on a different reply ("What happened?").
    let r = talk(&lex, &["I'm sad."]);
    assert_eq!(r[0], "Why are you sad?");

    // GUARDED: an activity Lingua does not know is refused by its checks, and
    // the rules' fallback stands. So does a phrasing Lingua cannot read.
    let r = talk(&lex, &["I tried pottery today."]);
    assert_eq!(r[0], "Tell me more about that.");
    let r = talk(&lex, &["Ada and I really like rowing."]);
    assert_eq!(r[0], "Noted — a valid statement.");

    #[cfg(feature = "lingua")]
    {
        // Where the rules were SILENT, Lingua phrases the reply, keeping the
        // user's name and activity.
        let r = talk(&lex, &["I tried rowing today.", "Why?"]);
        assert_eq!(r[0], "How did rowing go?");
        // ATTRIBUTED: "why?" says a model wrote it and what the rules had.
        assert!(r[1].contains("Lingua") && r[1].contains("Tell me more about that."), "{}", r[1]);
        // Lingua CHOSE the reply; the grammar engine WROTE it.
        assert!(r[1].contains("chose the reply: to ask how rowing went") && r[1].contains("grammar engine wrote"), "{}", r[1]);
        let r = talk(&lex, &["Today I went rowing with Ada."]);
        assert_eq!(r[0], "Did you and Ada enjoy rowing?");
        let r = talk(&lex, &["Ada and I enjoy rowing."]);
        assert_eq!(r[0], "What do you and Ada like about rowing?");
    }
    #[cfg(not(feature = "lingua"))]
    {
        // Without the model the hybrid is a no-op: the rules' reply stands.
        let r = talk(&lex, &["I tried rowing today."]);
        assert_eq!(r[0], "Tell me more about that.");
    }
}
