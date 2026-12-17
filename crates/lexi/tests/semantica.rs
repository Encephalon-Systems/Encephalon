use lexi::answer::{Context, Mind, reply_to_turn};
use lexicon_grammaticae::{Lexicon, Validator, init_patterns};

#[test]
fn shared_transfer_roles_survive_replay_and_do_not_invent_balances() {
    let mut lex = Lexicon::new();
    lex.load_all();
    init_patterns(&mut lex);
    let v = Validator::new(&lex);
    let (mut ctx, mut mind) = (Context::new(), Mind::new());
    macro_rules! ask {
        ($input:expr) => {{
            let r = reply_to_turn(&mut ctx, &mut mind, &lex, &v, $input);
            println!("{} => {r}", $input);
            r.to_lowercase()
        }};
    }
    assert!(ask!("Sarah gave Tom three apples because he was hungry.").contains("3 apples"));
    assert_eq!(ask!("How many apples did Tom receive?"), "3.");
    assert!(ask!("Why?").contains("sarah gave tom 3 apples"));
    assert!(ask!("Why did Sarah give Tom apples?").contains("tom was hungry"));
    assert_eq!(ask!("Who was hungry?"), "tom.");
    assert!(!ask!("How many apples does Tom have?").starts_with('3'));
    assert!(!ask!("How many apples did Tom give Sarah?").starts_with('3'));
    let path = std::env::temp_dir().join(format!("semantica-{}.postcard", std::process::id()));
    mind.save(&path).unwrap();
    mind = Mind::load(&path).unwrap();
    std::fs::remove_file(path).unwrap();
    ctx = Context::new();
    assert_eq!(ask!("How many apples did Sarah give to Tom?"), "3.");
    assert!(ask!("Five apples were given to Tom by Nora.").contains("5 apples"));
    assert!(ask!("How many apples did Tom receive?").contains("which event"));
    assert_eq!(ask!("The second one."), "5.");
    assert_eq!(ask!("How many apples did Tom receive from Sarah?"), "3.");
    assert_eq!(mind.memory().event_count(), 2);
    for transfer in [
        "Sarah gave Tom three apples because he was hungry",
        "Sarah gave 3 apples to Tom",
        "Tom was given three apples by Sarah",
        "Three apples were given to Tom by Sarah",
    ] {
        let story = format!("Tom had 2 apples. Sarah had 10 apples. {transfer}.");
        for (question, expected) in [
            ("How many apples does Tom have?", "5."),
            ("How many apples does Sarah have?", "7."),
            ("How many apples did Tom receive?", "3."),
        ] {
            assert_eq!(ask!(&format!("{story} {question}")), expected);
        }
    }
    assert_eq!(mind.memory().event_count(), 2);
    let first = "Maya gave Eli four pears at the park yesterday.";
    let second = "Six pears were given to Eli by Maya at the library today.";
    let _ = ask!(first);
    let _ = ask!(second);
    assert_eq!(ask!("How many pears did Eli receive at the park?"), "4.");
    assert_eq!(ask!("How many pears did Eli receive today?"), "6.");
    assert!(ask!("Why?").contains("library"));
    assert!(ask!("How many pears did Eli receive?").contains("which event"));
    let story = format!("{first} {second} How many pears did Eli receive at the park yesterday?");
    assert_eq!(ask!(&story), "4.");
    let proof = ask!("Why?");
    assert!(proof.contains("park") && !proof.contains("library"));
    let _ = ask!("New topic.");
    assert!(
        ask!("Because he needed them, Tom borrowed three books from Sarah.")
            .contains("sarah lent tom")
    );
    assert!(ask!("Why did Sarah lend Tom books?").contains("tom needed them"));
    let _ = ask!("Sarah gifted Tom five books.");
    assert_eq!(
        ask!("Any idea how many books Tom borrowed from Sarah?"),
        "3."
    );
    assert_eq!(
        ask!("Do you happen to know how many books Sarah gave Tom?"),
        "5."
    );
    assert_eq!(ask!("How many books did Sarah lend Tom?"), "3.");
    assert_eq!(ask!("How many books did Tom borrow?"), "3.");
    assert!(ask!("How many books did Tom receive?").contains("which event"));
    assert_eq!(
        ask!("Tom had 2 books. Tom borrowed three books from Sarah. How many books does Tom have?"),
        "5."
    );
    for story in [
        "Maya put the coin in the bag before she gave Eli the bag.",
        "Maya gave Eli the bag after Maya put the coin in the bag.",
    ] {
        let _ = ask!("New topic.");
        let _ = ask!(story);
        assert!(ask!("Who has the coin?").contains("eli"));
    }
}
