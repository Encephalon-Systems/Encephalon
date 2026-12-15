//! Run with cargo test -p lexi --test dialogue_benchmark -- --nocapture
use lexi::answer::{Context, Mind, reply_with_mind};
use lexicon_grammaticae::{Lexicon, Validator, init_patterns};
use std::collections::BTreeMap;

#[test]
fn dialogue_benchmark() {
    let mut lex = Lexicon::new();
    lex.load_all();
    init_patterns(&mut lex);
    let v = Validator::new(&lex);
    let mut scores = BTreeMap::new();
    let mut failures = vec![];
    for line in include_str!("dialogue_cases.tsv")
        .lines()
        .filter(|s| !s.starts_with('#') && !s.is_empty())
    {
        let fields: Vec<_> = line.split('\t').collect();
        let [group, expected, turns @ ..] = fields.as_slice() else {
            panic!("{line}")
        };
        assert!(!expected.is_empty() && !turns.is_empty());
        let (mut ctx, mut mind) = (Context::new(), Mind::new());
        let mut answer = String::new();
        for turn in turns {
            answer = reply_with_mind(&mut ctx, &mut mind, &lex, &v, turn);
        }
        let answer = answer.to_lowercase();
        let score = scores.entry(*group).or_insert((0, 0));
        score.1 += 1;
        if expected.split('|').any(|option| {
            option.split('&').all(|term| {
                if let Some(prefix) = term.strip_prefix('^') {
                    answer.starts_with(prefix)
                } else if let Some(exact) = term.strip_prefix('=') {
                    answer == exact
                } else {
                    answer.contains(term)
                }
            })
        }) {
            score.0 += 1;
        } else {
            failures.push(format!("{line} => {answer}"));
        }
    }
    for (group, (passed, total)) in scores {
        println!("{group}: {passed}/{total}");
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
