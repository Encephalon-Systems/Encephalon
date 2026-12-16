use lexi::answer::{Context, Mind, reply_to_turn};
use lexicon_grammaticae::{Lexicon, Validator, init_patterns};

#[test]
fn quoted_evidence_survives_a_miss_and_stays_out_of_memory() {
    let mut lex = Lexicon::new();
    lex.load_all();
    init_patterns(&mut lex);
    let v = Validator::new(&lex);
    let mut mind = Mind::new();
    let mut ctx = Context::new();
    let mut ask = |input| reply_to_turn(&mut ctx, &mut mind, &lex, &v, input);
    let passage = "The coastal observatory collected samples from the nearby hills as part of a larger survey of the surrounding countryside. The lighthouse opened in 1876. The museum was built in New York in 1950. The original harbor charts were drawn in 1811 and updated in 1902. Near the beach, a mineral, called Zircon, was discovered beside the pier. Every summer the staff would invite local students to examine the collections and record their observations in the visitors' journal.";
    assert!(ask(passage).contains("read the passage"));
    let _ = ask("Who invented the telescope?");
    assert_eq!(ask("When did the lighthouse open?"), "1876");
    assert!(ask("Why?").contains("The lighthouse opened in 1876"));
    assert_eq!(
        ask("What mineral was discovered beside the pier?"),
        "Zircon"
    );
    assert!(ask("When were the harbor charts drawn?").contains("closest sentence"));
    assert_eq!(ask("Where was the museum built?"), "New York");
    assert_eq!(ask("When was it built?"), "1950");
    assert!(ask("Why?").contains("museum was built"));
    assert_eq!(
        ask("Where was it built? (A) London (B) New York"),
        "New York"
    );
    assert_eq!(mind.memory().event_count(), 0);
}

#[test]
fn word_problem_explains_conversion() {
    let mut lex = Lexicon::new();
    lex.load_all();
    init_patterns(&mut lex);
    let v = Validator::new(&lex);
    let mut mind = Mind::new();
    let mut ctx = Context::new();
    let mut ask = |input| reply_to_turn(&mut ctx, &mut mind, &lex, &v, input);
    assert_eq!(
        ask(
            "Nora used 1/3 of a roll of paper. Sam used 1/6 of a roll of paper. There are 90 meters in a roll of paper. How many meters of paper did they use in total?"
        ),
        "45"
    );
    assert!(ask("Why?").contains("(1/3 + 1/6) × 90 = 45"));
}
