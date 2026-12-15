use lexi::answer::{Context, Mind, reply_with_mind};
use lexicon_grammaticae::{Lexicon, Validator, init_patterns};

#[test]
fn plans_scenarios_and_learning() {
    let mut lex = Lexicon::new();
    lex.load_all();
    init_patterns(&mut lex);
    let v = Validator::new(&lex);
    let path = std::env::temp_dir().join(format!("lexi-chronos-{}.postcard", std::process::id()));
    // v3 header, empty facts/events, empty goal, introduction, interests,
    // pending follow-up and event bookmark.
    let old = postcard::to_allocvec(&(
        "lexi-memory",
        3u32,
        Vec::<u8>::new(),
        Vec::<u8>::new(),
        [0u8; 5],
    ))
    .unwrap();
    std::fs::write(&path, old).unwrap();
    let run = |questions: &[(&str, &str)]| {
        let mut mind = Mind::load(&path).unwrap();
        let mut ctx = Context::new();
        for (q, want) in questions {
            let reply = reply_with_mind(&mut ctx, &mut mind, &lex, &v, q);
            assert!(
                reply.to_lowercase().contains(want),
                "{q} => {reply} (wanted {want})"
            );
        }
        mind.save(&path).unwrap();
        mind
    };
    let mind = run(&[
        ("What if I dropped a vase on the floor?", "might break"),
        ("What if it landed on a pillow instead?", "cushion"),
        ("What if I hadn't dropped it?", "avoided"),
        ("I have a meeting on 2027-02-29.", "isn't valid"),
        ("I'm taking my driving test in 5 days.", "remember"),
        ("How many days until my driving test?", "5 days"),
    ]);
    assert_eq!(mind.memory().event_count(), 0);
    assert!(mind.memory().is_empty());
    run(&[
        (":plans", "driving test"),
        ("Move my driving test to tomorrow.", "remember"),
        ("When is my driving test?", "tomorrow"),
        ("Cancel my driving test.", "removed"),
    ]);
    run(&[
        (":plans", "no upcoming"),
        ("I bought a flinder.", "what kind"),
        ("It's a musical instrument.", "should i"),
        ("No.", "won't save"),
    ]);
    assert!(Mind::load(&path).unwrap().memory().is_empty());
    run(&[
        ("I bought a flinder.", "what kind"),
        ("It's a musical instrument.", "should i"),
        ("Yes.", "remember"),
    ]);
    run(&[
        ("Is a flinder a musical instrument?", "yes"),
        ("I have an exam tomorrow.", "remember"),
        ("Clear this conversation.", "cleared"),
    ]);
    run(&[
        (":plans", "no upcoming"),
        ("Is a flinder a musical instrument?", "yes"),
    ]);
    std::fs::remove_file(path).unwrap();
}
