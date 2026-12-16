use lexi::answer::{Context, Mind, reply_to_turn};
use lexicon_grammaticae::{Lexicon, Validator, init_patterns};

#[test]
fn hypothetical_moves_preserve_nested_contents() {
    let mut lex = Lexicon::new();
    lex.load_all();
    init_patterns(&mut lex);
    let v = Validator::new(&lex);
    let mut mind = Mind::new();
    let mut ctx = Context::new();
    macro_rules! ask {
        ($s:expr) => {{
            let reply = reply_to_turn(&mut ctx, &mut mind, &lex, &v, $s);
            println!("{} => {}", $s, reply);
            reply.to_lowercase()
        }};
    }

    let _ = ask!("Maya put the coin inside the case.");
    let _ = ask!("Maya put the case in the bag.");
    let _ = ask!("Maya left the cap on the bag.");
    let _ = ask!("Maya carried the bag to the park.");
    let count = mind.memory().event_count();
    assert!(ask!("How many objects are in the bag?").contains("2 objects"));
    assert!(ask!("What is inside the bag?").contains("case, coin"));
    assert!(
        ask!("Where would the coin be if I moved the bag to the library?")
            .contains("at the library")
    );
    assert!(ask!("Why?").contains("assumed"));
    assert!(ask!("Where is the coin?").contains("at the park"));
    assert_eq!(mind.memory().event_count(), count);
    let _ = ask!("Maya put the coin in the drawer.");
    assert!(ask!("How many objects are in the bag?").contains("1 object"));
    assert!(!ask!("How many objects are in the vault?").contains("0 objects"));
}
#[test]
fn twelve_domains_and_followups() {
    let mut lex = Lexicon::new();
    lex.load_all();
    init_patterns(&mut lex);
    let v = Validator::new(&lex);
    let mut mind = Mind::new();
    let mut ctx = Context::new();
    macro_rules! ask {
        ($s:expr) => {{
            let reply = reply_to_turn(&mut ctx, &mut mind, &lex, &v, $s);
            println!("{} => {}", $s, reply);
            reply.to_lowercase()
        }};
    }
    for (question, expected) in [
        ("What property does cork have?", "buoyant"),
        ("What room might you find in a museum?", "gallery"),
        ("What is the capital of Nepal?", "kathmandu"),
        ("Which continent is it in?", "asia"),
        ("What lives in a coral reef?", "clownfish"),
        ("Where does a pharmacist work?", "pharmacy"),
        ("What is a kettle made of?", "steel"),
        ("What does linguistics study?", "language"),
        ("What family does a viola belong to?", "string family"),
        ("What can a blizzard cause?", "poor visibility"),
        (
            "Which body system does the patella belong to?",
            "skeletal system",
        ),
        ("What is the function of the patella?", "knee extension"),
        ("What does a scarf cover?", "neck"),
        ("What is it made of?", "wool"),
        ("What is the purpose of an aqueduct?", "carrying water"),
    ] {
        assert!(ask!(question).contains(expected), "{question}");
    }
    assert!(ask!("How do you know?").contains("prolog"));
}
