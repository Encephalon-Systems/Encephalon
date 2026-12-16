//! Run with --ignored --nocapture. Expectations are generated separately.
use lexi::answer::{Context, Mind, reply_to_turn};
use lexicon_grammaticae::{Lexicon, ValidationResult, Validator, init_patterns};
use std::collections::{BTreeMap, HashSet};

fn matches_answer(reply: &str, expected: &str) -> bool {
    let lower = reply.to_lowercase();
    let expected = expected.to_lowercase();
    let words: Vec<_> = lower.split(|c: char| !c.is_alphanumeric()).collect();
    match expected.as_str() {
        "?unknown" => [
            "don't know",
            "haven't told",
            "doesn't say enough",
            "insufficient",
            "not enough",
            "don't have your name",
        ]
        .iter()
        .any(|s| lower.contains(s)),
        _ if expected.starts_with('^') => lower.split_whitespace().next() == Some(&expected[1..]),
        _ => expected.split('&').all(|part| {
            if part.chars().all(char::is_alphanumeric) {
                words.contains(&part)
            } else {
                lower.contains(part)
            }
        }),
    }
}

#[test]
#[ignore = "explicit scored benchmark"]
fn benchmark() {
    evaluate(include_str!("../../../evaluation/cases.tsv"), 2000);
}

#[test]
#[ignore = "explicit transfer evaluation"]
fn transfer() {
    evaluate(include_str!("../../../evaluation/transfer.tsv"), 16);
}

#[test]
#[ignore = "explicit passage evaluation"]
fn passages() {
    evaluate(include_str!("../../../evaluation/passages.tsv"), 12);
}

fn evaluate(cases: &str, count: usize) {
    let mut lex = Lexicon::new();
    lex.load_all();
    init_patterns(&mut lex);
    let validator = Validator::new(&lex);
    let mut seen = HashSet::new();
    let mut scores = BTreeMap::new();
    let mut families = BTreeMap::new();
    for (index, row) in cases.lines().enumerate() {
        let fields: Vec<_> = row.split('\t').collect();
        let [split, group, family, target, turns @ ..] = fields.as_slice() else {
            panic!("{row}")
        };
        assert!(seen.insert(turns.to_vec()));
        let reply = if *group == "grammar" {
            match validator.validate(turns[0]).result {
                ValidationResult::Valid => "valid",
                ValidationResult::Error => "error",
                _ => "warning",
            }
            .to_string()
        } else {
            let (mut ctx, mut mind) = (Context::new(), Mind::new());
            let mut reply = String::new();
            for turn in turns {
                reply = reply_to_turn(&mut ctx, &mut mind, &lex, &validator, turn);
            }
            reply
        };
        let passed = matches_answer(&reply, target);
        for count in [
            scores.entry((*split, *group)).or_insert((0, 0)),
            families.entry((*split, *group, *family)).or_insert((0, 0)),
        ] {
            count.0 += usize::from(passed);
            count.1 += 1;
        }
        if !passed {
            println!("miss {} {} {} {:?}", index + 1, split, family, reply);
        }
    }
    assert_eq!(seen.len(), count);
    for ((split, group, family), (ok, total)) in families {
        println!("family {split} {group} {family} {ok} {total}");
    }
    for ((split, group), (ok, total)) in scores {
        println!("score {split} {group} {ok} {total}");
    }
}
