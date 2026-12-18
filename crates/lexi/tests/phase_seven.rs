use lexi::answer::{Context, Mind, reply_to_turn};
use lexicon_grammaticae::{Lexicon, Validator, init_patterns};

#[test]
fn movement_and_daily_sales() {
    let mut lex = Lexicon::new();
    lex.load_all();
    init_patterns(&mut lex);
    let v = Validator::new(&lex);
    let mut failures = Vec::new();
    for (story, questions) in [
        (
            "Sara put the card in the envelope. She slipped the envelope into the book. Leo carried the book to the library. Sara went home.",
            &[
                ("Where is the card now?", "library"),
                ("Who took the book to the library?", "leo"),
            ] as &[(_, _)],
        ),
        (
            "Mia tucked the key into a pouch. Ben brought the pouch to the park.",
            &[
                ("Who carried the pouch to the park?", "ben"),
                ("Where is the key now?", "park"),
            ],
        ),
        (
            "The students sold 16 paintings on Tuesday and 20 on Wednesday. Each painting cost four dollars. They spent 24 dollars on paint and donated the rest to the clinic.",
            &[
                (
                    "How much more money did they earn on Wednesday than Tuesday?",
                    "16 dollars",
                ),
                ("Why?", "80 - 64"),
                (
                    "How many more paintings did they sell on Wednesday than on Tuesday?",
                    "4 paintings",
                ),
            ],
        ),
        (
            "The club sold 8 tickets on Monday and 5 on Friday. Each ticket cost three dollars.",
            &[
                ("How much did they make on Monday?", "24 dollars"),
                (
                    "How much more did they earn on Friday than Monday?",
                    "9 dollars less",
                ),
                (
                    "How many fewer tickets did the club sell on Friday than Monday?",
                    "3 tickets",
                ),
            ],
        ),
        (
            "The students sold 7 books on Monday and 7 on Tuesday. Each book cost two dollars.",
            &[(
                "How much more did they raise on Monday than Tuesday?",
                "equal",
            )],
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
fn reading_retest() {
    let mut lex = Lexicon::new();
    lex.load_all();
    init_patterns(&mut lex);
    let v = Validator::new(&lex);
    for row in include_str!("../../../evaluation/phase7_reading.tsv")
        .lines()
        .chain(include_str!("../../../evaluation/phase7_observations.tsv").lines())
        .chain(include_str!("../../../evaluation/phase7_transfer.tsv").lines())
        .chain(include_str!("../../../evaluation/phase7_followup.tsv").lines())
        .chain(include_str!("../../../evaluation/phase7_planting.tsv").lines())
        .chain(include_str!("../../../evaluation/phase7_pairs.tsv").lines())
        .chain(include_str!("../../../evaluation/phase6_reading.tsv").lines())
    {
        let fields: Vec<_> = row.split('\t').collect();
        let [_, story, question, expected] = fields.as_slice() else {
            panic!("Invalid test case {row}");
        };
        let (mut ctx, mut mind) = (Context::new(), Mind::new());
        reply_to_turn(&mut ctx, &mut mind, &lex, &v, story);
        let reply = reply_to_turn(&mut ctx, &mut mind, &lex, &v, question);
        assert!(
            reply.to_lowercase().contains(&expected.to_lowercase()),
            "{question} => {reply}"
        );
    }
}
