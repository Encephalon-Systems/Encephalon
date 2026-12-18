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
        .chain(include_str!("../../../evaluation/phase7_clauses.tsv").lines())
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

#[test]
fn connected_clauses_and_handoffs() {
    let mut lex = Lexicon::new();
    lex.load_all();
    init_patterns(&mut lex);
    let v = Validator::new(&lex);
    let cases: &[(&str, &[(&str, &str)])] = &[
        (
            "Rain caused flooding and flooding led to delays. This caused cancellations.",
            &[
                ("Did rain cause cancellations?", "yes"),
                ("What ultimately caused cancellations?", "rain"),
            ],
        ),
        (
            "Snow caused ice and ice caused crashes.",
            &[
                ("Did snow cause crashes?", "yes"),
                ("Did crashes cause snow?", "doesn't establish"),
            ],
        ),
        (
            "Yesterday, Sarah gave Tom the book that her brother had bought because he knew Tom enjoyed reading.",
            &[
                ("Who bought the book?", "sarah's brother"),
                ("Who received it?", "tom."),
                ("Why was it purchased?", "tom enjoyed reading"),
                ("When was it given away?", "yesterday"),
                ("Who does “he” refer to?", "most likely sarah's brother"),
            ],
        ),
        (
            "Nora found a key. She gave it to Ben. He handed it to Rosa. Rosa passed it to Sam.",
            &[
                ("Who has the key now?", "sam."),
                ("Why?", "he handed it to rosa"),
                ("Who received it first?", "ben."),
                ("Who does she refer to?", "nora."),
                ("Who does he refer to?", "ben."),
                ("Who gave the key to Sam?", "rosa."),
            ],
        ),
        (
            "Ben gave the scarf which his sister had made to Mia.",
            &[
                ("Who made the scarf?", "ben's sister"),
                ("Who received it?", "mia."),
            ],
        ),
        (
            "Mia purchased a map because she liked hiking and then handed it to Alan.",
            &[
                ("Why was the map bought?", "liked hiking"),
                ("Who ended up with it?", "alan."),
            ],
        ),
        (
            "Sarah gave Mia the ring. She handed it to Ben.",
            &[("Who has the ring now?", "who does")],
        ),
        (
            "Nora gave Ben the map. Alan handed it to Sam.",
            &[("Who has the map now?", "gap")],
        ),
    ];
    for (story, questions) in cases {
        let (mut ctx, mut mind) = (Context::new(), Mind::new());
        let mut ask = |line: &str| reply_to_turn(&mut ctx, &mut mind, &lex, &v, line);
        let setup = ask(story);
        for &(q, expected) in *questions {
            let reply = ask(q);
            assert!(
                reply.to_lowercase().contains(expected),
                "{story} => {setup}, {q} => {reply}"
            );
        }
        assert_eq!(mind.memory().event_count(), 0);
    }
}

#[test]
fn dated_handoffs_and_clarification() {
    let mut lex = Lexicon::new();
    lex.load_all();
    init_patterns(&mut lex);
    let v = Validator::new(&lex);
    let cases: &[&[(&str, &str)]] = &[
        &[
            (
                "On Monday, Tom gave Sam the badge. After two days, Sam gave it to Eva.",
                "passage",
            ),
            ("When did Eva get it?", "wednesday"),
        ],
        &[
            (
                "On Saturday, Nora gave Ben the key. Two days later, Ben handed it to Rosa. The next day, Rosa gave it to Leo.",
                "passage",
            ),
            ("When did Rosa receive the key?", "monday"),
            ("When did Leo get it?", "tuesday"),
            ("Why?", "two days later"),
            ("Who received it before Leo?", "rosa"),
            ("Who received it after Ben?", "rosa"),
        ],
        &[
            (
                "On Friday, Sarah gave Mia the ring. The next day, she handed it to Ben.",
                "passage",
            ),
            ("Who has the ring now?", "who does"),
            ("Anna.", "matching person"),
            ("I meant Mia.", "ben."),
            ("Who gave it to Ben?", "mia."),
            ("When did Ben receive it?", "saturday"),
            ("Who does she refer to?", "mia."),
        ],
        &[
            ("Sarah gave Mia the ring. She handed it to Ben.", "passage"),
            ("Who has the ring now?", "who does"),
            ("Mia.", "ben."),
        ],
        &[
            ("What is a stapler used for?", "fastening papers"),
            ("What is a compass used for?", "finding direction"),
            ("What is a sleeping bag used for?", "warmth during sleep"),
            ("What is an eraser used for?", "pencil marks"),
        ],
    ];
    for case in cases {
        let (mut ctx, mut mind) = (Context::new(), Mind::new());
        for &(input, expected) in *case {
            let answer = reply_to_turn(&mut ctx, &mut mind, &lex, &v, input);
            assert!(
                answer.to_lowercase().contains(expected),
                "{input} => {answer}"
            );
        }
        assert_eq!(mind.memory().event_count(), 0);
    }
}

#[test]
fn lesson_and_pending_question_survive_restarts() {
    let mut lex = Lexicon::new();
    lex.load_all();
    init_patterns(&mut lex);
    let v = Validator::new(&lex);
    let path = std::env::temp_dir().join(format!("lexi-phase7-{}.postcard", std::process::id()));
    let mut ctx = Context::new();
    let mut mind = Mind::new();
    macro_rules! ask {
        ($input:expr,$expected:expr) => {{
            let reply = reply_to_turn(&mut ctx, &mut mind, &lex, &v, $input);
            assert!(
                reply.to_lowercase().contains($expected),
                "{} => {reply}",
                $input
            );
        }};
    }
    ask!(
        "Learn this: A divlet is a fictional bird that eats berries and lives in forests.",
        "berries"
    );
    ask!("Tell me about a divlet.", "forests");
    ask!("Say that another way.", "diet is berries");
    ask!("What is the diet of it?", "berries");
    ask!(
        "Learn this: A divlet is a fictional bird that eats seeds and lives in caves.",
        "nothing was changed"
    );
    ask!("What is the habitat of a divlet?", "forests");
    ask!("Switch to thread parcel.", "parcel");
    ask!("Sarah gave Mia the ring. She handed it to Ben.", "passage");
    ask!("Who has the ring now?", "who does");
    ask!("Save thread.", "saved");
    mind.save(&path).unwrap();
    mind = Mind::load(&path).unwrap();
    ctx = Context::new();
    ask!("Switch to thread parcel.", "who does");
    ask!("Mia.", "ben.");
    ask!("Who gave it to Ben?", "mia.");
    ask!("Save thread.", "saved");
    mind.save(&path).unwrap();
    mind = Mind::load(&path).unwrap();
    ctx = Context::new();
    std::fs::remove_file(path).unwrap();
    ask!("Switch to thread parcel.", "restored");
    ask!("Who gave it to Ben?", "mia.");
    ask!("Switch to thread main.", "main");
    ask!("Describe a divlet.", "berries");
    ask!("Where does it live?", "forests");
}
