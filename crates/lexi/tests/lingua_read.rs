//! The engine as Lingua's reader (answer/lingua_read.rs). Lingua is never
//! retrained; these pin what the engine may rewrite for it, and — as much —
//! what it must not.
#![cfg(feature = "lingua")]

use lexi::answer::lingua_read::read;
use lexi::answer::{activity_kind, reply_to_turn, Context, Mind};
use lexicon_grammaticae::{init_patterns, Lexicon, Validator};

fn lexicon() -> Lexicon {
    let mut lex = Lexicon::new();
    lex.load_all();
    init_patterns(&mut lex);
    lex
}

#[test]
fn the_reader() {
    let lex = lexicon();
    let model = lexi::lingua::model().expect("Lingua weights");
    let vocab = model.vocabulary();
    let mind = Mind::new();
    let kind = |w: &str| activity_kind(mind.graph(), w);
    let ok = |p: &str| read(p, vocab, &lex, &kind).unwrap_or_else(|e| panic!("{p}: {e}"));

    // Synonyms, re-inflected to the word's own form.
    assert_eq!(ok("I'm exhausted.").text, "i am tired.");
    assert_eq!(ok("I attempted surfing today.").text, "i tried surfing today.");
    // Two hops, and the hop is recorded.
    let r = ok("I hate skiing.");
    assert_eq!(r.text, "i dislike skiing.");
    assert!(r.steps.iter().any(|s| s.contains("by way of")), "{:?}", r.steps);
    // Trimming: a trailing prepositional phrase.
    let r = ok("I like knitting on weekends.");
    assert_eq!(r.text, "i like knitting.");
    // Slots: an -ing verb after an interest verb, and a sport by the graph.
    assert_eq!(ok("I like jogging.").activities, ["jogging"]);
    assert_eq!(ok("I enjoy tennis.").activities, ["tennis"]);
    // A name keeps its capital (that is how Lingua finds its person).
    assert!(ok("I went kayaking with Ana.").text.contains("Ana"));

    // Controls: never past a negation, and never past content it cannot read.
    for p in ["I'm not tired.", "I never liked skiing.", "My grandmother passed away.", "I don't like it when it rains."] {
        assert!(read(p, vocab, &lex, &kind).is_err(), "{p}");
    }
    // "-ing" alone is not an activity: only after an interest verb.
    assert!(read("Running is hard.", vocab, &lex, &kind).is_err());
}

#[test]
fn widened_slots_reach_lingua() {
    let model = lexi::lingua::model().expect("Lingua weights");
    assert!(model.reply("I went kayaking with Ana.").is_none(), "kayaking is not in Lingua's own list");
    let reply = model.reply_with("I went kayaking with Ana.", &|w| w == "kayaking");
    assert_eq!(reply.as_deref(), Some("Did you and Ana enjoy kayaking?"));
}

#[test]
fn the_hybrid_says_what_it_read() {
    let lex = lexicon();
    let v = Validator::new(&lex);
    let (mut ctx, mut mind) = (Context::new(), Mind::new());
    let r = reply_to_turn(&mut ctx, &mut mind, &lex, &v, "I went kayaking with Ana.");
    assert_eq!(r, "Did you and Ana enjoy kayaking?");
    let why = reply_to_turn(&mut ctx, &mut mind, &lex, &v, "why?");
    assert!(why.contains("kayaking") && why.contains("is an activity"), "{why}");
    // Control: a prompt Lingua reads as typed is phrased by Lingua but
    // NOT rewritten. (The rules answer "I went rowing with Ana." themselves,
    // so that would test nothing.)
    let (mut ctx, mut mind) = (Context::new(), Mind::new());
    let r = reply_to_turn(&mut ctx, &mut mind, &lex, &v, "I tried rowing today.");
    assert_eq!(r, "How did rowing go?");
    let why = reply_to_turn(&mut ctx, &mut mind, &lex, &v, "why?");
    assert!(why.contains("Lingua") && !why.contains("cannot read"), "{why}");
}
