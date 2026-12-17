use lexi::answer::{Context, Mind, reply_to_turn};
use lexicon_grammaticae::{Lexicon, Validator, init_patterns};

#[test]
fn phase_two_conversations() {
    let mut lex = Lexicon::new();
    lex.load_all();
    init_patterns(&mut lex);
    let v = Validator::new(&lex);
    let (mut ctx, mut mind) = (Context::new(), Mind::new());
    macro_rules! check {
        ($input:expr,$expected:expr) => {{
            let reply = reply_to_turn(&mut ctx, &mut mind, &lex, &v, $input);
            println!("{} => {}", $input, reply);
            assert!(
                reply.to_lowercase().contains($expected),
                "{} => {}",
                $input,
                reply
            );
        }};
    }
    check!("If Lina is ready and calm, then Maya is happy.", "premise");
    check!("Jo is cheerful provided that Maya is happy.", "premise");
    check!("Lina is ready.", "premise");
    check!("Is Jo cheerful?", "lina is calm");
    check!("Lina is calm because Ben is safe.", "premise");
    check!("Could you tell me whether Jo is cheerful?", "yes");
    check!("Why?", "ben is safe");
    check!("Ben is not safe.", "premise");
    check!("Is Jo cheerful?", "conflict");
    check!("Actually, Ben is safe.", "corrected");
    check!("Is Jo cheerful?", "yes");
    check!("What if Lina is not ready?", "not enough");
    check!("Is Jo cheerful?", "yes");
    check!("New topic.", "discuss");
    check!(
        "Whenever Ava is under the weather, Max is worried.",
        "premise"
    );
    check!("Ava is ill.", "premise");
    check!("Why is Max worried?", "ava is ill");
    check!("New topic.", "discuss");

    check!(
        "The kitchen connects to the hall. The hall connects to the garden.",
        "garden"
    );
    check!(
        "Maya saw that the door between the kitchen and the garden was open.",
        "open"
    );
    check!("How can I get from the garden to the kitchen?", "1 step");
    check!(
        "The door between the kitchen and the garden is closed.",
        "closed"
    );
    check!(
        "Is the door between the garden and the kitchen open?",
        "no."
    );
    check!(
        "Does Maya think the door between the kitchen and the garden is open?",
        "yes."
    );
    check!(
        "Does Max think the door between the kitchen and the garden is open?",
        "don't know"
    );
    check!(
        "How do I get from the kitchen to the garden?",
        "kitchen → hall → garden"
    );
    check!("Why?", "hall connects");
    check!("Suppose the kitchen connects to the garden.", "story");
    check!("How do I get from the kitchen to the garden?", "1 step");
    check!("End story.", "discarded");
    check!("How do I get from the kitchen to the garden?", "2 steps");
    check!(
        "The door between the hall and the garden is shut.",
        "closed"
    );
    check!("Can I get from the kitchen to the garden?", "don't know");
    assert_eq!(mind.memory().event_count(), 0);
    assert_eq!(mind.memory().len(), 0);
    check!("Maya put a key in the box.", "box");
    check!("She put another key in the bag.", "second key");
    check!("Where is the key?", "which");
    check!("The first one.", "box");
    check!("Maya put the key in the drawer.", "which");
    assert_eq!(mind.memory().event_count(), 2);
    check!("Maya put the first key in the drawer.", "drawer");
    let file = std::env::temp_dir().join(format!("lexi-two-{}.postcard", std::process::id()));
    mind.save(&file).unwrap();
    mind = Mind::load(&file).unwrap();
    std::fs::remove_file(file).unwrap();
    ctx = Context::new();
    check!("Where is the second key?", "bag");
    check!("Where is the first key?", "drawer");
    check!("Maya put a bag in the closet.", "closet");
    check!("Maya put a coin in the bag.", "bag");
    check!("Maya put another bag in the hall.", "second bag");
    check!("Where is the coin?", "first bag, in the closet");
}
