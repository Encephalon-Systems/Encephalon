use lexi::answer::{Context, Mind, reply_to_turn};
use lexicon_grammaticae::{Lexicon, Validator, init_patterns};
#[test]
fn dialogue_across_engines() {
    let mut lex = Lexicon::new();
    lex.load_all();
    init_patterns(&mut lex);
    let v = Validator::new(&lex);
    let (mut ctx, mut mind) = (Context::new(), Mind::new());
    let mut check = |input: &str, want: &str| {
        let reply = reply_to_turn(&mut ctx, &mut mind, &lex, &v, input);
        assert!(
            reply.to_lowercase().contains(want),
            "{input} => {reply}, expected {want}"
        );
    };
    check(
        "Could you tell me what a barometer measures?",
        "air pressure",
    );
    check("What is a petal part of?", "flower");
    check("Where does a beaver shelter?", "lodge");
    check("Back to the petal.", "petal");
    check("What is the role of it?", "pollinators");
    check("Let's go back to the barometer.", "barometer");
    check("What does it measure?", "air pressure");
    check("The book was handed to Jane by Rose.", "jane");
    check("By the way, what is 6 times 7?", "42");
    check("Do you know who has it?", "jane");
    check("New topic.", "discuss");
    check(
        "If Alice is ready and Beth is calm, then Carl is happy.",
        "premise",
    );
    check("Alice is ready.", "premise");
    check("Is Carl happy?", "not enough");
    check("Beth is calm.", "premise");
    check("Is Carl happy?", "yes");
    check("How do you know?", "beth is calm");
    check("Carl is not happy.", "premise");
    check("Is Carl happy?", "conflict");
    check("Change the subject.", "discuss");
    check("Suppose if Mia is happy, then Anna is not sad.", "story");
    check("Mia is happy.", "premise");
    check("Is Anna sad?", "no —");
    check("End story.", "discarded");
    assert_eq!(mind.memory().len(), 0);
    assert_eq!(mind.memory().event_count(), 1);
}
