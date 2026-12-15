//! Each row starts with an empty profile. Check the last answer and, where
//! specified, the number of durable facts and events after all turns.
use lexi::answer::{Context, Mind, reply_to_turn};
use lexicon_grammaticae::{Lexicon, Validator, init_patterns};

fn run(data: &str) {
    let mut lex = Lexicon::new();
    lex.load_all();
    init_patterns(&mut lex);
    let v = Validator::new(&lex);
    let mut failed = 0;
    let mut total = 0;
    for line in data
        .lines()
        .filter(|s| !s.starts_with('#') && !s.is_empty())
    {
        let fields: Vec<_> = line.split('|').collect();
        let [id, expected, counts, turns @ ..] = fields.as_slice() else {
            panic!("{line}")
        };
        let (mut ctx, mut mind) = (Context::new(), Mind::new());
        let mut reply = String::new();
        for turn in turns {
            reply = reply_to_turn(&mut ctx, &mut mind, &lex, &v, turn);
        }
        let actual = format!("{},{}", mind.memory().len(), mind.memory().event_count());
        let answer = reply.to_lowercase();
        let pass = (*counts == "-" || actual == *counts)
            && expected.split('&').all(|s| {
                if let Some(prefix) = s.strip_prefix('^') {
                    answer.starts_with(prefix)
                } else {
                    answer.contains(s)
                }
            });
        total += 1;
        if !pass {
            failed += 1;
        }
        println!("{id} {pass} {actual} {reply}");
    }
    println!("score {}/{total}", total - failed);
    assert!(total > 0);
    assert_eq!(failed, 0);
}
#[test]
fn development() {
    run(include_str!("transfer_dev.txt"));
}
#[test]
// The first evaluation is now part of the regression suite.
fn evaluation() {
    run(include_str!("transfer_eval.txt"));
}

#[test]
fn clarification_and_session_boundaries() {
    let mut lex = Lexicon::new();
    lex.load_all();
    init_patterns(&mut lex);
    let v = Validator::new(&lex);
    let mut ctx = Context::new();
    let mut mind = Mind::new();
    let mut ask = |q| reply_to_turn(&mut ctx, &mut mind, &lex, &v, q);
    ask("All nurses wear hats.");
    ask("Ava is a nurse.");
    ask("Mia is a nurse.");
    assert!(ask("Does she wear a hat?").contains("Ava or Mia"));
    assert!(ask("Mia.").starts_with("Yes — Mia"));
    ask("Alice gave Beth a ball.");
    assert!(ask("She put it in the box.").contains("Alice or Beth"));
    assert!(ask("Beth.").contains("Beth put"));
    assert!(ask("Where is the ball?").contains("box"));
    ask("Imagine Alice put a ball on the bed.");
    ask("She placed it in the closet.");
    assert!(ask("Where is the ball?").contains("closet"));
    assert_eq!(mind.memory().event_count(), 2);
    let file = std::env::temp_dir().join(format!("lexi-story-{}.postcard", std::process::id()));
    mind.save(&file).unwrap();
    let mut mind = Mind::load(&file).unwrap();
    std::fs::remove_file(file).unwrap();
    let answer = reply_to_turn(
        &mut Context::new(),
        &mut mind,
        &lex,
        &v,
        "Where is the ball?",
    );
    assert!(answer.contains("box"), "{answer}");
}

#[test]
fn history_and_clarification_follow_the_object() {
    let mut lex = Lexicon::new();
    lex.load_all();
    init_patterns(&mut lex);
    let v = Validator::new(&lex);
    let (mut ctx, mut mind) = (Context::new(), Mind::new());
    let mut ask = |q| reply_to_turn(&mut ctx, &mut mind, &lex, &v, q);
    ask("Rita placed a ring on the desk.");
    assert!(ask("Where was it before that?").contains("don't know"));
    ask("Rita put a map in the drawer.");
    ask("Rita placed the ring in the bag.");
    assert!(ask("Where was the ring before that?").contains("desk"));
    let proof = ask("How do you know?");
    assert!(
        proof.contains("desk") && proof.contains("bag") && !proof.contains("map"),
        "{proof}"
    );
    assert!(ask("Where is it?").contains("bag"));
    ask("For this story, Dana handed Bea a coin.");
    let clarify = ask("She gave it to Kai.");
    assert!(clarify.contains("Dana or Bea"), "{clarify}");
    ask("Bea.");
    assert!(ask("Who has it?").contains("Kai"));
    assert!(ask("Who had it before that?").contains("Bea"));
    ask("End story.");
    assert!(ask("Where is it?").contains("bag"));
    let answer =
        ask("Imagine Eve placed a coin on the desk. She gave it to Mark. Who has the coin?");
    assert!(answer.contains("Mark has the coin."), "{answer}");
    let answer = ask("He returned it. Who has it now?");
    assert!(answer.contains("Eve has the coin."), "{answer}");
    ask("Eve put the coin in the box. This sentence is unrelated.");
    assert!(ask("Who has it?").contains("Eve"));
    ask("End story.");
    assert_eq!(mind.memory().event_count(), 3);
}
