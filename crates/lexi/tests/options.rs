use lexi::answer::{Context, Mind, reply_to_turn};
use lexicon_grammaticae::{Lexicon, Validator, init_patterns};

#[test]
fn select_only_supported_choices() {
    let mut lex = Lexicon::new();
    lex.load_all();
    init_patterns(&mut lex);
    let v = Validator::new(&lex);
    let mut mind = Mind::new();
    let mut ctx = Context::new();
    let mut ask = |input| reply_to_turn(&mut ctx, &mut mind, &lex, &v, input);
    assert_eq!(
        ask("What is the capital of Nepal? (A) Berlin (B) Kathmandu (C) Oslo"),
        "Kathmandu"
    );
    assert!(ask("Why?").contains("Enkyklios"));
    assert_eq!(ask("Which continent is it in? (A) Asia (B) Europe"), "Asia");
    assert_eq!(ask("Which material is buoyant? (A) glass (B) cork"), "cork");
    assert!(ask("Which of these is a material? (A) steel (B) cork").contains("More than one"));
    assert!(ask("What is the capital of Nepal? (A) Lisbon (B) Hanoi").contains("couldn't verify"));
    assert_eq!(ask("What is 7 * 6? (A) 41 (B) 42 (C) 43"), "42");
    let problem = "I have 4 bags with 6 apples in each bag. I sold 8 apples. I bought 3 apples. How many apples do I have?";
    assert_eq!(ask(problem), "19");
    let proof = ask("Why?");
    assert!(
        proof.contains("24 − 8 = 16") && proof.contains("16 + 3 = 19"),
        "{proof}"
    );
    let choices = format!("{problem} (A) 24 (B) 16 (C) 19");
    assert_eq!(ask(&choices), "19");
    assert_eq!(
        ask("Which of these is an animal? (A) a dog (B) a stone"),
        "a dog"
    );
    assert!(ask("Why?").contains("animal"));
    for invalid in [
        problem.replace("8 apples", "8 pears"),
        problem.replace("8 apples", "30 apples"),
        problem.replace("4 bags", "9223372036854775807 bags"),
    ] {
        let input = format!("{invalid} (A) 19 (B) 24");
        let reply = reply_to_turn(&mut ctx, &mut mind, &lex, &v, &input);
        assert!(reply.contains("couldn't verify"), "{reply}");
    }
    assert_eq!(mind.memory().event_count(), 0);
}
