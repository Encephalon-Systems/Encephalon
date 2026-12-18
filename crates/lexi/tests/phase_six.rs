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
