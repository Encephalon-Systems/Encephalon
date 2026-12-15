use lexi::answer::{Context, Mind, reply_with_mind};
use lexicon_grammaticae::{Lexicon, Validator, init_patterns};

#[test]
fn follow_ups_keep_the_right_subject() {
    let mut lex = Lexicon::new();
    lex.load_all();
    init_patterns(&mut lex);
    let v = Validator::new(&lex);
    let mut failures = vec![];
    let cases: &[(&[&str], &str, &str)] = &[
        (
            &[
                "Lia put a hat on the table.",
                "Lia placed it in the closet.",
                "Where is the hat?",
            ],
            "closet",
            "table",
        ),
        (
            &[
                "June handed Max a pen. Max gave it back.",
                "Who has the pen now?",
            ],
            "june",
            "max",
        ),
        (&["I went sailing with Bo.", "Yes, we did."], "bo", "noted"),
        (
            &["I'm Iris.", "No, my name is Mina.", "What's my name?"],
            "mina",
            "iris",
        ),
        (
            &[
                "I like pottery.",
                "I also enjoy chess.",
                "I meant puzzles, not chess.",
                "What do I enjoy?",
            ],
            "pottery and puzzles",
            "chess",
        ),
        (
            &[
                "I like chess.",
                "I meant puzzles, not pottery.",
                "What do I enjoy?",
            ],
            "chess",
            "puzzles",
        ),
        (
            &[
                "I like chess.",
                "I don't like chess anymore, but I enjoy pottery.",
                "What do I enjoy?",
            ],
            "pottery",
            "chess",
        ),
        (
            &["Dancing is something I enjoy.", "What do I like?"],
            "dancing",
            "singing",
        ),
        (
            &["Zoe placed the coin under the chair.", "Where is it?"],
            "under the chair",
            "table",
        ),
        (
            &[
                "Ben put a kite in the closet.",
                "Ben put the kite on the table.",
                "Where is the kite now?",
            ],
            "on the table",
            "closet",
        ),
        (
            &[
                "Nia handed Eli a key.",
                "Eli returned it.",
                "Who has the key?",
            ],
            "nia",
            "eli",
        ),
        (
            &[
                "Nia handed Eli a key.",
                "Pia gave it back.",
                "Who has the key?",
            ],
            "eli",
            "pia",
        ),
        (
            &[
                "All whales are mammals.",
                "All mammals are animals.",
                "Finn is a whale.",
                "Is Finn an animal?",
            ],
            "yes",
            "no —",
        ),
        (
            &["Some cats are black.", "Milo is a cat.", "Is Milo black?"],
            "enough",
            "yes",
        ),
        (
            &["I have 5 bags with 3 pears in each bag. How many pears do I have?"],
            "15",
            "16",
        ),
        (
            &[
                "My practice is in two weeks.",
                "Move my practice three days earlier.",
                "How long until my practice?",
            ],
            "11 days",
            "14 days",
        ),
        (
            &[
                "My appointment is in two days.",
                "Move my appointment a week later.",
                "How long until my appointment?",
            ],
            "9 days",
            "2 days",
        ),
        (
            &[
                "My practice is in two days.",
                "Move my practice three days earlier.",
                "How long until my practice?",
            ],
            "2 days",
            "yesterday",
        ),
    ];
    for &(turns, yes, no) in cases {
        let (mut ctx, mut mind) = (Context::new(), Mind::new());
        let replies: Vec<_> = turns
            .iter()
            .map(|s| reply_with_mind(&mut ctx, &mut mind, &lex, &v, s))
            .collect();
        let answer = replies.last().unwrap().to_lowercase();
        if !answer.contains(yes) || answer.contains(no) {
            failures.push((turns, replies));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}
