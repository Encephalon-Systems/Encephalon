//! The context-clue reader (src/answer/reading/clues.rs) on INVENTED words,
//! so no dictionary can know them and nothing here is a benchmark item.
//! One case per clue kind, each with a control for the way it could
//! over-fire: a word with no clue, a word the dictionary does know, a sign
//! that belongs to someone else, a negated contrast.
use lexi::answer::{Context, Mind, reply_with_mind};
use lexicon_grammaticae::{Lexicon, Validator, init_patterns};

#[test]
fn context_clues() {
    let mut lex = Lexicon::new();
    lex.load_all();
    init_patterns(&mut lex);
    let cases: &[(&str, fn(&Lexicon))] = &[
        ("a_stated_meaning_is_said_plainly", a_stated_meaning_is_said_plainly),
        ("an_inferred_meaning_is_hedged", an_inferred_meaning_is_hedged),
        ("no_clue_no_meaning", no_clue_no_meaning),
        ("the_dictionary_outranks_the_context", the_dictionary_outranks_the_context),
    ];
    let failed: Vec<&str> = cases
        .iter()
        .filter(|(_, case)| std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| case(&lex))).is_err())
        .map(|(name, _)| *name)
        .collect();
    assert!(failed.is_empty(), "failed: {failed:?}");
}

fn ask(lex: &Lexicon, text: &str, q: &str) -> String {
    let v = Validator::new(lex);
    let (mut ctx, mut mind) = (Context::new(), Mind::new());
    reply_with_mind(&mut ctx, &mut mind, lex, &v, text);
    reply_with_mind(&mut ctx, &mut mind, lex, &v, q).to_lowercase()
}

/// Definition, brackets and synonym: the passage SAYS it, and the reply
/// carries only the meaning, never the passage's other words.
fn a_stated_meaning_is_said_plainly(lex: &Lexicon) {
    let a = ask(lex, "Nana keeps her yarn in a glimmet, a small basket that sits by her chair.", "What does glimmet mean?");
    assert_eq!(a, "it means \"a small basket\".");
    let a = ask(lex, "The sailors pulled on the vorrel (a thick rope) to raise the sail.", "What does vorrel mean?");
    assert_eq!(a, "it means \"a thick rope\".");
    let a = ask(lex, "After the ice storm the path was plinky, or slippery, so we walked slowly.", "What does plinky mean?");
    assert_eq!(a, "it means \"slippery\".");
}

/// Restatement, consequence (adjective and noun) and contrast: inferred,
/// so "probably".
fn an_inferred_meaning_is_hedged(lex: &Lexicon) {
    let a = ask(lex, "The baby was snoofy. She was so cranky that nothing made her smile.", "What does snoofy mean?");
    assert_eq!(a, "probably \"cranky\".");
    let a = ask(lex, "Mia was so flobbed that she yawned all through dinner.", "What does flobbed mean?");
    assert_eq!(a, "probably \"tired\".");
    let a = ask(lex, "The children made a rumbustle at the party, yelling and banging pots.", "What does rumbustle mean?");
    assert_eq!(a, "probably \"noise\".");
    let a = ask(lex, "Leo expected the movie to be boring, but it was zandy.", "What does zandy mean?");
    assert!(a.starts_with("probably") && (a.contains("interesting") || a.contains("exciting")) && !a.contains("boring"), "{a}");
}

/// Silence where the passage gives nothing to read — including a sign
/// about SOMEONE ELSE ("Grandma laughed" says nothing of a trinkelo) and a
/// contrast with a negated side ("not calm" does not make quizzy agitated).
fn no_clue_no_meaning(lex: &Lexicon) {
    for (text, q) in [
        ("Sam ate a vorpish for lunch.", "What does vorpish mean?"),
        ("Grandma laughed and gave the boy a trinkelo.", "What does trinkelo mean?"),
        ("Ben was not calm, but Ann was quizzy.", "What does quizzy mean?"),
    ] {
        let a = ask(lex, text, q);
        assert!(!a.starts_with("it means") && !a.starts_with("probably"), "{q} -> {a}");
    }
}

/// A word the dictionary defines is answered from the dictionary, even
/// when the passage around it points elsewhere.
fn the_dictionary_outranks_the_context(lex: &Lexicon) {
    let a = ask(lex, "The dog was famished, or very sleepy.", "What does famished mean?");
    assert!(a.contains("hungry") && !a.starts_with("it means"), "{a}");
}
