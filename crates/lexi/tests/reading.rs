use lexi::answer::{Context, Mind, reply_with_mind};
use lexicon_grammaticae::{Lexicon, Validator, init_patterns};

// Original development passages. Check key evidence, leaving room for phrasing.
#[test]
fn short_passages() {
    let mut lex = Lexicon::new();
    lex.load_all();
    init_patterns(&mut lex);
    let v = Validator::new(&lex);
    let mut failures = vec![];
    let mut total = 0;
    let mut passage = |story: &str, questions: &[(&str, &[&str])]| {
        let (mut ctx, mut mind) = (Context::new(), Mind::new());
        let mut ask = |s: &str| reply_with_mind(&mut ctx, &mut mind, &lex, &v, s);
        println!("{}", ask(story));
        for (question, keys) in questions {
            total += 1;
            let answer = ask(question);
            if !keys.iter().all(|k| answer.to_lowercase().contains(k)) {
                failures.push(format!("{question} -> {answer}"));
            }
        }
        assert_eq!(
            mind.memory().event_count(),
            0,
            "reading should not teach personal events"
        );
    };
    passage(
        "Sarah wanted to ride her bicycle to school. When she looked outside, she noticed that it was raining heavily. She grabbed her umbrella and walked instead.",
        &[
            ("Who wanted to ride a bicycle?", &["sarah"]),
            ("Where was she going?", &["school"]),
            ("Why did she walk instead?", &["probably", "rain"]),
            ("Who does “she” refer to?", &["sarah"]),
            ("Did Sarah ride her bicycle?", &["no,", "walk"]),
            (
                "Why did she take an umbrella?",
                &["probably", "rain", "dry"],
            ),
            (
                "What was the main idea?",
                &["sarah", "school", "walk", "ride"],
            ),
        ],
    );
    passage(
        "Mateo planned to walk to the library. He took the bus instead because his ankle hurt.",
        &[
            ("Where was Mateo going?", &["library"]),
            ("Why did he take the bus?", &["because", "ankle hurt"]),
            ("Did he walk?", &["no,", "bus"]),
            ("Who does he refer to?", &["mateo"]),
            ("Did Mateo take the bus?", &["yes,", "bus"]),
        ],
    );
    passage(
        "Mira wanted to swim at the lake. She read a book instead.",
        &[
            ("Why did Mira read a book?", &["doesn't say"]),
            ("Did she swim?", &["no,", "book"]),
            ("What did she do instead?", &["read a book"]),
        ],
    );
    passage(
        "Alice gave Bob a red book yesterday. Then Bob gave it to Carol today.",
        &[
            ("Who received the book first?", &["bob"]),
            ("What happened next?", &["bob", "carol", "red book"]),
            ("Who received it?", &["carol"]),
            ("What colour was it?", &["red"]),
            ("Who got the book?", &["which event"]),
            ("The first one.", &["bob"]),
        ],
    );
    println!("{} / {total} passed", total - failures.len());
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn reading_does_not_borrow_evidence_or_overwrite_saved_events() {
    let mut lex = Lexicon::new();
    lex.load_all();
    init_patterns(&mut lex);
    let v = Validator::new(&lex);
    let (mut ctx, mut mind) = (Context::new(), Mind::new());
    let mut ask = |s: &str| reply_with_mind(&mut ctx, &mut mind, &lex, &v, s);
    ask("Alice gave Bob a book.");
    ask("Lena planned to bake a cake. It was raining. She read a book instead.");
    assert!(ask("Why did she read a book?").contains("doesn't say"));
    assert!(ask("Did she buy a cake?").contains("doesn't say"));
    assert!(ask("What did she do instead?").contains("read a book"));
    assert!(ask("How do you know?").contains("She read a book instead"));
    ask("Alice gave Carol a book. Then Carol gave it to David.");
    assert_eq!(ask("Who received the book first?"), "Carol.");
    ask("Hello!");
    assert_eq!(ask("Who received the book?"), "Bob.");
    assert_eq!(mind.memory().event_count(), 1);
}

#[test]
fn comparisons_across_sentences() {
    let mut lex = Lexicon::new();
    lex.load_all();
    init_patterns(&mut lex);
    let v = Validator::new(&lex);
    let mut failures = Vec::new();
    let mut total = 0;
    let mut check = |story: &str, cases: &[(&str, &str)]| {
        let (mut ctx, mut mind) = (Context::new(), Mind::new());
        let mut ask = |s: &str| reply_with_mind(&mut ctx, &mut mind, &lex, &v, s);
        ask(story);
        for &(question, expected) in cases {
            total += 1;
            let reply = ask(question);
            if !reply.starts_with(expected) {
                failures.push(format!("{question} -> {reply}"));
            }
        }
        assert!(mind.memory().is_empty());
        assert_eq!(mind.memory().event_count(), 0);
    };
    check(
        "Mae is taller than Ben. Zoe is shorter than Ben. Leo is taller than Mae.",
        &[
            ("Who is the tallest?", "Leo."),
            ("Who is shortest?", "Zoe."),
            ("Is Leo taller than Zoe?", "Yes, Leo is taller than Zoe."),
            (
                "How do you know?",
                "Leo is taller than Mae. Mae is taller than Ben. Zoe is shorter than Ben.",
            ),
            ("Is Mae shorter than Zoe?", "No, Mae is taller than Zoe."),
            ("Who is taller, Zoe or Mae?", "Mae."),
        ],
    );
    check(
        "Emil is older than Jo. Ana is older than Jo. Jo is faster than Ana.",
        &[
            ("Who is the oldest?", "The passage doesn't say"),
            ("Is Emil older than Ana?", "The passage doesn't say"),
            ("Who is youngest?", "Jo."),
            ("Is Ana faster than Jo?", "No, Ana is slower than Jo."),
            ("Is Emil faster than Jo?", "The passage doesn't say"),
        ],
    );
    check(
        "Rae is heavier than Max. Max is heavier than Kai. Kai is heavier than Rae.",
        &[
            ("Who is heaviest?", "The comparisons conflict"),
            ("Is Rae lighter than Kai?", "The comparisons conflict"),
        ],
    );
    println!(
        "{} / {total} comparison questions passed",
        total - failures.len()
    );
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn tracking_objects_through_a_story() {
    let mut lex = Lexicon::new();
    lex.load_all();
    init_patterns(&mut lex);
    let v = Validator::new(&lex);
    let mut misses = Vec::new();
    let mut total = 0;
    let mut check = |story: &str, questions: &[(&str, &str)]| {
        let (mut ctx, mut mind) = (Context::new(), Mind::new());
        let mut ask = |s: &str| reply_with_mind(&mut ctx, &mut mind, &lex, &v, s);
        ask(story);
        for &(question, expected) in questions {
            let reply = ask(question);
            total += 1;
            if reply != expected {
                misses.push(format!("{question} -> {reply}"));
            }
        }
        assert!(mind.memory().is_empty());
        assert_eq!(mind.memory().event_count(), 0);
    };
    check(
        "Nora picked up a key in the kitchen. She walked to the hall. Nora gave the key to Omar. Omar went to the garden.",
        &[
            ("Where is the key?", "The key is in the garden."),
            (
                "How do you know?",
                "Nora picked up a key in the kitchen. She walked to the hall. Nora gave the key to Omar. Omar went to the garden.",
            ),
            ("Who has it?", "Omar has the key."),
            (
                "Where was the key before the garden?",
                "The key was in the hall.",
            ),
            ("Where is Nora?", "Nora is in the hall."),
            ("Does Nora have the key?", "No, Omar has the key."),
        ],
    );
    check(
        "Sam picked up a red ball in the yard. Sam went to the kitchen. He dropped it. Sam went to the bedroom.",
        &[
            ("Where is the ball?", "The red ball is in the kitchen."),
            ("Who has the red ball?", "Nobody is carrying the red ball."),
            ("Where is Sam?", "Sam is in the bedroom."),
            (
                "Where was Sam before the bedroom?",
                "Sam was in the kitchen.",
            ),
            ("Where is the blue ball?", "The passage doesn't say."),
        ],
    );
    check(
        "Ada picked up a map in the office. Ben picked up a coin in the cellar. Ada moved to the library. Ben walked to the hall.",
        &[
            ("Where is the coin?", "The coin is in the hall."),
            ("Where is the map?", "The map is in the library."),
            ("Who has the map?", "Ada has the map."),
            ("What is Ben carrying?", "Ben is carrying the coin."),
        ],
    );
    check(
        "Jade picked up a blue notebook in the classroom. Ravi picked up a red notebook in the gym. Jade walked to the office.",
        &[
            (
                "Where is the notebook?",
                "Do you mean the blue notebook or the red notebook?",
            ),
            ("The blue one.", "The blue notebook is in the office."),
            ("Who has it?", "Jade has the blue notebook."),
            (
                "Who has the notebook?",
                "Do you mean the blue notebook or the red notebook?",
            ),
            ("Red.", "Ravi has the red notebook."),
            ("Where is it?", "The red notebook is in the gym."),
        ],
    );
    println!(
        "{} / {total} location questions passed",
        total - misses.len()
    );
    assert!(misses.is_empty(), "{}", misses.join("\n"));
}

#[test]
fn vocabulary_in_context() {
    let mut lex = Lexicon::new();
    lex.load_all();
    init_patterns(&mut lex);
    let v = Validator::new(&lex);
    let mut misses = Vec::new();
    let mut total: usize = 0;
    let mut check = |story: &str, questions: &[(&str, &str)]| {
        let (mut ctx, mut mind) = (Context::new(), Mind::new());
        let mut ask = |s: &str| reply_with_mind(&mut ctx, &mut mind, &lex, &v, s);
        ask(story);
        for &(q, expected) in questions {
            total += 1;
            let reply = ask(q);
            if reply != expected {
                misses.push(format!("{q} -> {reply}"));
            }
        }
        assert!(mind.memory().is_empty());
        assert_eq!(mind.memory().event_count(), 0);
    };
    check(
        "A glippet is a small wooden scoop. Mara used the glippet to move grain. A vorn is a woven basket.",
        &[
            (
                "What is a glippet?",
                "In this passage, a glippet is a small wooden scoop.",
            ),
            (
                "What is it used for?",
                "Mara used the glippet to move grain.",
            ),
            ("Why did Mara use the glippet?", "To move grain."),
            ("How do you know?", "Mara used the glippet to move grain."),
            ("Which word means a woven basket?", "Vorn."),
            (
                "What is it used for?",
                "The passage doesn't say what the vorn is used for.",
            ),
            (
                "What does glippet mean here?",
                "In this passage, a glippet is a small wooden scoop.",
            ),
        ],
    );
    check(
        "The hikers crossed a fenwick, a narrow bridge over water, before sunset. The trail ended at a farm.",
        &[
            (
                "What does “fenwick” mean?",
                "In this passage, a fenwick is a narrow bridge over water.",
            ),
            (
                "How do you know?",
                "The hikers crossed a fenwick, a narrow bridge over water, before sunset.",
            ),
            ("Which word means a narrow bridge over water?", "Fenwick."),
        ],
    );
    check(
        "Tom used a pelter to measure rainfall. He wrote down the result.",
        &[
            (
                "What might a pelter be?",
                "It might be something used to measure rainfall.",
            ),
            (
                "What is the pelter used for?",
                "Tom used a pelter to measure rainfall.",
            ),
            ("Why did Tom use it?", "To measure rainfall."),
            ("Why did Ava use the pelter?", "The passage doesn't say."),
        ],
    );
    println!(
        "{} / {total} vocabulary checks passed",
        total.saturating_sub(misses.len())
    );
    assert!(misses.is_empty(), "{}", misses.join("\n"));
}
