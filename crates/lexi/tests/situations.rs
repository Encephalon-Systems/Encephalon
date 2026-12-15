use lexi::answer::{Context, Mind, reply_with_mind};
use lexicon_grammaticae::{Lexicon, Validator, init_patterns};

#[test]
fn reasoning_and_conversation() {
    let mut lex = Lexicon::new();
    lex.load_all();
    init_patterns(&mut lex);
    let v = Validator::new(&lex);
    let mut failures = vec![];
    let mut n = 0;
    let mut scenario = |story: &str, turns: &[(&str, &str)]| {
        let mut ctx = Context::new();
        let mut mind = Mind::new();
        let mut ask = |q: &str| reply_with_mind(&mut ctx, &mut mind, &lex, &v, q);
        if !story.is_empty() {
            ask(story);
        }
        for &(q, want) in turns {
            let reply = ask(q);
            n += 1;
            if !reply.contains(want) {
                failures.push(format!("{q} -> {reply} (expected {want})"));
            }
        }
        assert_eq!(mind.memory().event_count(), 0);
        assert!(mind.memory().is_empty());
    };
    scenario(
        "Emily stared at the empty cookie jar. Her little brother quickly wiped some chocolate from his mouth and looked away.",
        &[
            (
                "What probably happened?",
                "Her little brother probably ate the cookies.",
            ),
            ("How do you know?", "chocolate"),
            ("Are you sure?", "No."),
            ("What else could have happened?", "Someone else"),
        ],
    );
    scenario(
        "Jo found an empty juice carton. Tia had juice on her lips.",
        &[(
            "What might have happened?",
            "Tia might have drunk the juice.",
        )],
    );
    scenario(
        "I saw an empty cookie jar. Kai had crumbs on his chin. Kai did not eat the cookies.",
        &[("What happened?", "isn't enough evidence")],
    );
    scenario(
        "I saw an empty cookie jar. Kai had crumbs on his chin. Ana had chocolate on her lips.",
        &[("What happened?", "Several people")],
    );
    scenario(
        "A storm caused a flood. The flood led to a delay. The birds sang.",
        &[
            ("What caused the delay?", "Flood."),
            ("What caused that?", "Storm."),
            ("Did the storm cause the delay?", "Yes"),
            ("What happened because of the storm?", "Flood"),
            (
                "Did the delay cause the birds to sing?",
                "doesn't establish",
            ),
        ],
    );
    scenario(
        "The floor was wet because the pipe broke. The pipe broke because the water froze.",
        &[
            ("Why was the floor wet?", "Pipe broke"),
            ("What ultimately caused the floor was wet?", "water froze"),
        ],
    );
    scenario(
        "Lea entered the room. Noah put a marble in the box. Lea wanted to find the marble. Lea left the room. Noah moved it to the drawer. Lea returned.",
        &[
            ("Where is the marble now?", "The marble is in the drawer."),
            (
                "Where does Lea think the marble is?",
                "Lea thinks the marble is in the box.",
            ),
            (
                "Where will Lea look for it first?",
                "Lea will probably look in the box first.",
            ),
            ("Does Lea know where the marble is?", "Lea does not know"),
            (
                "Where does Noah think it is?",
                "Noah thinks the marble is in the drawer.",
            ),
            ("What did Lea want to do?", "Lea wanted to find the marble."),
        ],
    );
    scenario(
        "Uma put the toy in the bin. Uma left. Jin moved the toy to the closet. Jin told Uma the toy was in the bag.",
        &[
            ("Where does Uma think the toy is?", "in the bag"),
            ("Where is it?", "in the closet"),
        ],
    );
    scenario(
        "",
        &[
            ("What is a towel used for?", "drying"),
            ("What does a cookie jar usually contain?", "cookies"),
            ("I am thirsty.", "Do you already have water?"),
            ("No.", "Are you in the kitchen now?"),
            (
                "No.",
                "go to the kitchen, then get water, then drink the water",
            ),
            ("I am hungry.", "sandwich"),
            ("Yes.", "You could eat the sandwich."),
            ("I want to write.", "pencil"),
            ("Cancel.", "dropped that plan"),
        ],
    );
    scenario(
        "June is tired. June went to the bedroom. June grabbed the pajamas there.",
        &[
            (
                "Why did June get the pajamas?",
                "Probably because June was tired.",
            ),
            ("Why did June get the football?", "doesn't say"),
        ],
    );
    scenario(
        "Lena went to the kitchen. Mark journeyed to the hall. After that he travelled to the library.",
        &[
            ("Where is Mark?", "in the library"),
            ("Is Lena in the hall?", "No."),
            ("Is Mark in the library?", "Yes."),
        ],
    );
    println!("{n} checks");
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
