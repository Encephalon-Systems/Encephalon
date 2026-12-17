use lexi::answer::{Context, Mind, reply_to_turn};
use lexicon_grammaticae::{Lexicon, Validator, init_patterns};

#[test]
fn ordered_actions_elimination_and_nested_custody() {
    let mut lex = Lexicon::new();
    lex.load_all();
    init_patterns(&mut lex);
    let v = Validator::new(&lex);
    let (mut ctx, mut mind) = (Context::new(), Mind::new());
    macro_rules! ask {
        ($s:expr) => {{
            let answer = reply_to_turn(&mut ctx, &mut mind, &lex, &v, $s);
            println!("{} => {answer}", $s);
            answer.to_lowercase()
        }};
    }
    for text in [
        "After Maya put the coin in the bag, she gave the bag to Eli.",
        "Before Maya gave Eli the bag, Maya put the coin in the bag.",
        "After the coin was placed in the bag by Maya, she gave the bag to Eli.",
    ] {
        let _ = ask!("New topic.");
        let _ = ask!(text);
        assert!(ask!("Who has the coin?").contains("eli"));
        let evidence = ask!("Why?");
        assert!(evidence.contains("bag") && evidence.contains("coin") && evidence.contains("eli"));
    }
    let _ = ask!("New topic.");
    let _ = ask!("Before Maya carried the bag to the park, she put the coin in the bag.");
    assert!(ask!("Where is the coin?").contains("park"));
    assert_eq!(mind.memory().event_count(), 0);
    let _ = ask!("New topic.");
    let _ = ask!("Either Mia is ready or Ben is ready.");
    let _ = ask!("Mia is ready.");
    assert!(ask!("Is Ben ready?").contains("not enough"));
    let _ = ask!("If Ben is ready, then Jo is happy.");
    let _ = ask!("Actually, Mia is not ready.");
    assert!(ask!("Is Jo happy?").starts_with("yes"));
    let proof = ask!("Why?");
    assert!(
        proof.contains("either") && proof.contains("mia is not ready") && proof.contains("if ben")
    );
    let _ = ask!("Ben is not ready.");
    assert!(ask!("Is Jo happy?").contains("conflict"));
    let _ = ask!("New topic.");
    let _ = ask!("Either the key is blue or red, but not both.");
    let _ = ask!("The key is red.");
    assert!(ask!("Is the key blue?").starts_with("no"));
    assert_eq!(mind.memory().len(), 0);
    let _ = ask!("New topic.");
    let _ = ask!("Maya put the coin in the case.");
    let _ = ask!("She put the case in the bag.");
    let _ = ask!("Maya gave Eli the bag.");
    assert!(ask!("Who has the coin?").contains("eli"));
    let _ = ask!("Eli gave Rosa the bag.");
    assert!(ask!("Who has the coin?").contains("rosa"));
    let why = ask!("Why?");
    assert!(why.contains("case") && why.contains("bag") && why.contains("rosa"));
    let _ = ask!("Rosa put the coin in the drawer.");
    let unknown = ask!("Who has the coin?");
    assert!(unknown.contains("don't know who") && unknown.contains("drawer"));
    assert!(ask!("Where is the coin?").contains("drawer"));
    assert!(ask!("Who has the case?").contains("rosa"));
}
