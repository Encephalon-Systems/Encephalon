// Probe: the rejects harvested in logs/2026-31-07_July.md.
//
// Real sentences a user typed at the shell, 17 of which were rejected. Most are
// ordinary English, so most are false rejects. This groups them by HYPOTHESIS
// and pairs each with a control that isolates the one variable — the log itself
// already supplies one such pair ("Girl, you are my angel." rejects while
// "You are my darling angel." passes), which points at the leading vocative
// rather than at anything in the predicate.
//
// A few entries are genuinely not sentences ("Being out here on this highway.")
// and SHOULD reject; they are listed under their own heading so a fix that
// starts waving them through is visible as a regression, not a win.

use lexicon_grammaticae::{init_patterns, resolve_like_validator, Lexicon, ValidationResult, Validator};

/// (label, sentence, expected-valid)
type Case = (&'static str, &'static str, bool);

/// Each group: a name, then cases. Controls carry `true` and are drawn from the
/// log's own VALID rows wherever possible.
const GROUPS: &[(&str, &[Case])] = &[
    (
        "H1 leading vocative",
        &[
            ("control (log: VALID)", "You are my darling angel.", true),
            ("vocative + copula", "Girl, you are my angel.", true),
            ("vocative + contraction", "Girl, you're my angel.", true),
            ("bare, no vocative", "You are my angel.", true),
            ("vocative + wh-question", "Son, what does it take?", true),
            ("other vocative noun", "Doctor, you are late.", true),
        ],
    ),
    (
        "H2 discourse-marker opener",
        &[
            ("control (log: VALID)", "So the legend goes.", true),
            ("comma marker + wh-Q", "So, what does it take to reach out and touch your dreams?", true),
            ("comma marker + declarative", "So, the legend goes.", true),
            ("well-opener", "Well, you are my angel.", true),
        ],
    ),
    (
        "H3 wh-object question with do-support",
        &[
            ("control: overt object", "What does it take now?", true),
            ("gapped object", "What does it take?", true),
            ("control: other verb", "What does it cost?", true),
            ("long infinitival tail", "What does it take to reach out and touch your dreams?", true),
        ],
    ),
    (
        "H4 negative inverted question + infinitive",
        &[
            ("control: positive", "Do you want to see?", true),
            ("negated", "Don't you want to see?", true),
            ("negated, bare be", "Don't you want to be?", true),
            ("control: with object", "Don't you want to see it?", true),
            ("wanna (not a listed contraction)", "Don't you wanna see?", true),
        ],
    ),
    (
        "H5 nominalized / free-relative predicates",
        &[
            ("control: plain NP predicate", "This is the anthem for the poor.", true),
            ("coordinated nominal adjectives", "This is the anthem for the sick and rotten.", true),
            ("free relative predicate", "This is just who we are.", true),
            ("control: no 'just'", "This is who we are.", true),
            ("free-relative subject control", "Whatever it takes is fine.", true),
        ],
    ),
    (
        "H6 passives and be-to",
        &[
            ("control: simple passive", "We are made of stone.", true),
            ("passive + from-PP", "We are made from broken hearts.", true),
            ("be-to + passive infinitive", "I am not to be forgotten.", true),
            ("control: positive be-to", "I am to be forgotten.", true),
        ],
    ),
    (
        "H7 genuinely NOT sentences — these MUST keep rejecting",
        &[
            ("gerund fragment", "Being out here on this highway.", false),
            ("gerund fragment, coordinated", "Being out here on this highway, breathing diesel smoke.", false),
            ("free-relative fragment", "Whatever it takes.", false),
            // NB the log's "Don't you wanna see" (no question mark) is NOT
            // listed as a must-reject. It appeared in the log as INVALID
            // because "wanna" was not an expandable contraction, so the clause
            // lost its verb — not because the "?" was missing. Terminal
            // punctuation is INVARIANT for this engine, which
            // examples/probe_invariance.rs family A pins from the other side;
            // expecting a reject here would contradict that.
        ],
    ),
];

fn main() {
    let mut lx = Lexicon::new();
    lx.load_all();
    init_patterns(&mut lx);
    let v = Validator::new(&lx);

    let (mut wrong, mut total) = (0usize, 0usize);
    for (group, cases) in GROUPS {
        println!("=== {group} ===");
        for (label, sentence, want_valid) in *cases {
            total += 1;
            let d = v.validate(sentence);
            let got = matches!(d.result, ValidationResult::Valid);
            let ok = got == *want_valid;
            if !ok {
                wrong += 1;
            }
            println!(
                "  {} {:<34} {}  {}",
                if ok { "  " } else { "->" },
                label,
                if got { "VALID " } else { "REJECT" },
                if ok { String::new() } else { format!("want {}", if *want_valid { "VALID" } else { "REJECT" }) }
            );
            if !ok {
                let (w, t) = resolve_like_validator(&lx, sentence);
                println!("       {sentence:?}");
                println!("       tags: {:?}", w.iter().zip(t.iter()).collect::<Vec<_>>());
                if !d.grammar_issues.is_empty() {
                    println!("       issues: {:?}", d.grammar_issues);
                }
            }
        }
        println!();
    }
    println!("=== {wrong} of {total} cases disagree with expectation ===");
}
