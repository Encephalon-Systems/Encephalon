//! The hybrid: Lexi's rules answer first, Lingua phrases the turns they were
//! silent on or gave only a STOCK reply to, and Lingua's content checks decide
//! whether its sentence is used. Battery: `examples/probe_lingua_hybrid.rs`.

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

    // RULES FIRST for anything the rules WORKED OUT: a computed answer and an
    // admission of not knowing are never replaced. Only STOCK replies — a
    // template reflection, an echo, a farewell, a goal's opening question —
    // may be reworded by Lingua (decided 2026-12-19).
    let r = talk(&lex, &["What is the capital of Peru?"]);
    assert_eq!(r[0], "The capital of Peru is Lima.");
    // Not knowing is said plainly; what Lexi CAN do is said once, not on
    // every miss.
    let r = talk(&lex, &["Who won the world cup?", "Why is the sky so pretty tonight?"]);
    assert!(r[0].starts_with("I don't know") && r[0].contains("arithmetic"), "{}", r[0]);
    assert!(!r[1].contains("arithmetic") && !r[1].contains("parses"), "{}", r[1]);
    // An echo speaks to the user: their "my" comes back as "your".
    let r = talk(&lex, &["I finished my exams today!"]);
    assert_eq!(r[0], "Noted: you finished your exams today.");

    // GUARDED: an activity Lingua does not know is refused by its checks, and
    // the rules' fallback stands. So does a phrasing Lingua cannot read.
    let r = talk(&lex, &["I tried pottery today."]);
    assert_eq!(r[0], "Tell me more about that.");
    let r = talk(&lex, &["Ada and I really like rowing."]);
    assert_eq!(r[0], "Noted — a valid statement.");

    #[cfg(feature = "lingua")]
    {
        // A STOCK reflection ("Why are you sad?") may be Lingua's instead.
        let r = talk(&lex, &["I'm sad.", "Why?"]);
        assert_eq!(r[0], "What happened?");
        assert!(r[1].contains("only a stock reply") && r[1].contains("Why are you sad?"), "{}", r[1]);
        // A feeling question must be about the feeling named: "sad" is never
        // asked about as "happy".
        let r = talk(&lex, &["I feel sad today."]);
        assert!(!r[0].contains("happy"), "{}", r[0]);
        // A farewell stays a farewell ("Bye for now." once became "What did
        // you see?" through the reading path).
        let r = talk(&lex, &["Bye for now."]);
        assert!(r[0].starts_with("Goodbye"), "{}", r[0]);
        // A goal dialogue's opening question replaced by Lingua is dropped
        // with it: the user is not held to a question they never saw.
        let r = talk(&lex, &["I am tired.", "Yes."]);
        assert_eq!(r[0], "Would you like to take a break?");
        assert!(!r[1].to_lowercase().contains("pajamas"), "{}", r[1]);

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
        let r = talk(&lex, &["I'm sad."]);
        assert_eq!(r[0], "Why are you sad?");
    }
}
