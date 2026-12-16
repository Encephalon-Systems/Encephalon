use lexi::answer::{Context, Mind, reply_to_turn};
use lexicon_grammaticae::{Lexicon, Validator, init_patterns};

#[test]
fn uninterrupted_session() {
    let mut lex = Lexicon::new();
    lex.load_all();
    init_patterns(&mut lex);
    let validator = Validator::new(&lex);
    let (mut ctx, mut mind) = (Context::new(), Mind::new());
    let mut misses = Vec::new();
    let script = include_str!("../../../evaluation/long_dialogue.tsv");
    assert_eq!(script.lines().count(), 50);
    for (index, row) in script.lines().enumerate() {
        let (input, expected) = row.split_once('\t').unwrap();
        let reply = reply_to_turn(&mut ctx, &mut mind, &lex, &validator, input);
        // Through turn 39 all events and assertions belong to exercises.
        // The personal preference is stored separately in the checkpoint.
        if index < 39 {
            assert_eq!(mind.memory().len(), 0, "{input}");
            assert_eq!(mind.memory().event_count(), 0, "{input}");
        }
        let lower = reply.to_lowercase();
        if !expected.split('&').all(|part| match part {
            "*" => !lower.trim().is_empty(),
            _ if part.starts_with('^') => lower.split_whitespace().next() == Some(&part[1..]),
            _ => lower.contains(part),
        }) {
            misses.push(format!("{} {input} => {reply}", index + 1));
        }
    }
    assert!(misses.is_empty(), "{}", misses.join("\n"));
}
