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

#[test]
fn choices_use_the_current_problem_and_exact_units() {
    let mut lex = Lexicon::new();
    lex.load_all();
    init_patterns(&mut lex);
    let v = Validator::new(&lex);
    let mut mind = Mind::new();
    let mut ctx = Context::new();
    let mut ask = |s: &str| reply_to_turn(&mut ctx, &mut mind, &lex, &v, s);
    assert_eq!(
        ask("Which tool is used for draining pasta? (A) ladle (B) colander"),
        "colander"
    );
    let text = "The Atlas Museum was founded by Nina Bell in 1984. The Harbor Museum was founded by Theo Moss in 1991.";
    ask(text);
    assert_eq!(ask("Who founded the Atlas Museum?"), "Nina Bell");
    assert_eq!(ask("When was it founded?"), "1984");
    assert!(ask("Why?").contains("Nina Bell"));
    assert_eq!(
        ask(&format!(
            "{text} Who founded the Harbor Museum? (A) Nina Bell (B) Theo Moss"
        )),
        "Theo Moss"
    );
    assert_eq!(
        ask(
            "The bridge was designed by Rosa Green in 1927. Who designed the bridge? (A) Rosa Green (B) Theo Moss"
        ),
        "Rosa Green"
    );
    ask("The park was opened by Sam West in 1930. The park was opened by Jo North in 1931.");
    assert!(ask("Who opened the park?").contains("conflicting"));
    let setup = "Lena has 4 boxes of 6 pencils each. She used 3 pencils.";
    assert_eq!(
        ask(&format!("{setup} How many pencils does Lena have left?")),
        "21"
    );
    let sharing = format!(
        "{setup} She shared the rest equally among 3 friends. How many pencils did each friend get?"
    );
    assert_eq!(ask(&sharing), "7");
    let proof = ask("Why?");
    assert!(
        proof.contains("4 × 6 = 24")
            && proof.contains("24 − 3 = 21")
            && proof.contains("21 ÷ 3 = 7"),
        "{proof}"
    );
    assert_eq!(
        ask(&format!(
            "{sharing} (A) 7 pens (B) 7 pencils (C) 21 pencils"
        )),
        "7 pencils"
    );
    for invalid in ["0 friends", "4 friends", "3 teams"]
        .map(|r| sharing.replace("3 friends", r))
        .into_iter()
        .chain([
            sharing.replace("She used", "Owen used"),
            sharing.replace("3 pencils", "3 apples"),
            sharing.replace("3 pencils", "25 pencils"),
        ])
    {
        assert!(
            ask(&format!("{invalid} (A) 7 (B) 21")).contains("couldn't verify"),
            "{invalid}"
        );
    }
    assert_eq!(mind.memory().event_count(), 0);
}
