//! Validation cost must stay bounded however long the input is.
//!
//! Several sentences handed to `validate` as ONE input (split_words strips the
//! periods) used to cost exponentially many distinct clause analyses — 24 s for
//! twelve short sentences, doubling with each one more. `CLAUSE_BUDGET` caps it,
//! and running out must be REPORTED (`budget_exhausted`), never passed off as an
//! ordinary verdict. Battery: examples/probe_long_validate.rs.

use lexicon_grammaticae::{init_patterns, Lexicon, Validator};

const STORY: &str = "Mary got the milk there. John moved to the bedroom. Sandra went back to \
    the kitchen. Mary travelled to the hallway. John got the football there. John went to the \
    hallway. John put down the football. Mary went to the garden. John went to the kitchen. \
    Sandra travelled to the hallway. Daniel went to the hallway. Mary discarded the milk.";

#[test]
fn a_run_of_sentences_is_bounded_and_says_so() {
    let mut lex = Lexicon::new();
    lex.load_all();
    init_patterns(&mut lex);
    let v = Validator::new(&lex);

    let t = std::time::Instant::now();
    let r = v.validate(STORY);
    let secs = t.elapsed().as_secs_f64();
    // Generous for a loaded CI box; unbounded this took ~24 s.
    assert!(secs < 8.0, "twelve sentences took {secs:.1}s");
    assert!(r.budget_exhausted, "the cut-off must be reported: {:?}", r.result);

    // Ordinary long prose never comes near the budget (the worst sentence
    // measured needed 184 of 4,000), so the flag stays false and the verdict
    // is a real one.
    for s in [
        "John moved to the bedroom.",
        "Isabella experienced a religious awakening, joined the church and began to preach \
         against slavery in the towns of the north.",
    ] {
        let r = v.validate(s);
        assert!(!r.budget_exhausted, "{s:?} exhausted the budget");
    }
    assert!(v.is_valid("John moved to the bedroom."));
}
