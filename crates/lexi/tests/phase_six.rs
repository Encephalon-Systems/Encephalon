use lexi::answer::{Context, Mind, reply_to_turn};
use lexicon_grammaticae::{Lexicon, Validator, init_patterns};

#[test]
fn passage_edges_and_observers() {
    let mut lex = Lexicon::new();
    lex.load_all();
    init_patterns(&mut lex);
    let v = Validator::new(&lex);
    let mut failures = Vec::new();
    for (story, questions) in [
        (
            "Ben put the map in a folder. He placed the folder in a backpack. He carried the backpack to the museum. While Ben looked at a painting, Rosa moved the folder to the desk.",
            &[
                ("Where is the map now?", "desk"),
                ("Why?", "folder to the desk"),
                ("Who moved the folder to the desk?", "rosa"),
                (
                    "Where would Ben look first for the folder if he missed Rosa moving it?",
                    "backpack",
                ),
            ][..],
        ),
        (
            "The token was blue. Mia slid the token into a pouch. She placed the pouch in the suitcase. Leo carried the suitcase to the station.",
            &[
                ("Where is the blue token?", "station"),
                ("Why?", "token was blue"),
            ],
        ),
        (
            "Mia put the note in the envelope. Mia left the room. Leo moved the note to the shelf. Mia returned.",
            &[
                ("Where would Mia look first for the note?", "envelope"),
                ("Where is the note now?", "shelf"),
            ],
        ),
        (
            "Both teams received equal amounts of equipment. The game started.",
            &[("What did both teams receive in equal amounts?", "equipment")],
        ),
    ] {
        let (mut ctx, mut mind) = (Context::new(), Mind::new());
        let _ = reply_to_turn(&mut ctx, &mut mind, &lex, &v, story);
        for &(q, expect) in questions {
            let a = reply_to_turn(&mut ctx, &mut mind, &lex, &v, q);
            println!("{q} => {a}");
            if !a.to_lowercase().contains(expect) {
                failures.push((q, a));
            }
        }
        assert_eq!(mind.memory().event_count(), 0);
    }
    assert!(failures.is_empty(), "{failures:?}");
}

#[test]
fn paragraph_learning_and_thread_reload() {
    let mut lex = Lexicon::new();
    lex.load_all();
    init_patterns(&mut lex);
    let v = Validator::new(&lex);
    let (mut ctx, mut mind) = (Context::new(), Mind::new());
    let path = std::env::temp_dir().join(format!("lexi-six-{}.postcard", std::process::id()));
    let mut failures = vec![];
    macro_rules! check {
        ($q:expr,$want:expr) => {{
            let r = reply_to_turn(&mut ctx, &mut mind, &lex, &v, $q);
            println!("{} => {r}", $q);
            if !r.to_lowercase().contains($want) {
                failures.push(($q, r));
            }
        }};
    }
    check!("What is 15% of 80?", "= 12");
    check!("What is 3/4 of 36?", "27.");
    check!("What does a seedling need to grow?", "water");
    check!(
        "Learn this: A foppet is a fictional bird. It eats fruit. It lives in caves.",
        "fruit"
    );
    check!(
        "Learn this: A foppet is a fictional bird. It eats seeds. It lives in trees.",
        "nothing was changed"
    );
    check!("Where does a foppet live?", "caves");
    check!("Switch to thread fair.", "temporary");
    check!(
        "The club sold 12 posters on Monday and 18 on Friday. Each poster cost three dollars. They spent 17 dollars on paper and donated the rest to the shelter.",
        "passage"
    );
    check!("How much money did the shelter receive?", "73 dollars");
    check!("Why?", "90 - 17");
    check!("How much?", "do you mean");
    check!("Before expenses?", "90 dollars");
    check!("Save thread.", "snapshot");
    check!("Switch to thread main.", "main");
    mind.save(&path).unwrap();
    mind = Mind::load(&path).unwrap();
    ctx = Context::new();
    check!("List saved threads.", "fair");
    check!("Switch to thread fair.", "restored");
    check!("Summarize the sale.", "73 dollars");
    check!("Which day had higher sales?", "friday");
    check!("Switch to thread main.", "main");
    check!("Forget saved thread fair.", "removed");
    check!("List saved threads.", "no saved");
    check!(
        "Nora placed the ring in the box. She put the box in the bag.",
        "passage"
    );
    check!(
        "Continue passage: Sam carried the bag to the theater.",
        "added"
    );
    check!("Where is the ring now?", "theater");
    mind.save(&path).unwrap();
    mind = Mind::load(&path).unwrap();
    std::fs::remove_file(path).unwrap();
    ctx = Context::new();
    check!("List saved threads.", "no saved");
    check!("What does a foppet eat?", "fruit");
    assert!(failures.is_empty(), "{failures:?}");
}
