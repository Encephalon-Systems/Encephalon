//! Regressions from a review of the causal and mystery readers. Each case
//! failed before its fix; the controls next to them pin the behaviour the
//! fix must keep.
use lexi::answer::{Context, Mind, reply_with_mind};
use lexicon_grammaticae::{Lexicon, Validator, init_patterns};

#[test]
fn causal_reading_regressions() {
    let mut lex = Lexicon::new();
    lex.load_all();
    init_patterns(&mut lex);
    let v = Validator::new(&lex);
    let mut failures = vec![];
    let mut scenario = |story: &str, turns: &[(&str, &str, bool)]| {
        let mut ctx = Context::new();
        let mut mind = Mind::new();
        let mut ask = |q: &str| reply_with_mind(&mut ctx, &mut mind, &lex, &v, q);
        ask(story);
        for &(q, text, want) in turns {
            let reply = ask(q);
            if reply.to_lowercase().contains(&text.to_lowercase()) != want {
                let how = if want { "expected" } else { "unexpected" };
                failures.push(format!("{story} | {q} -> {reply} ({how} {text:?})"));
            }
        }
    };

    // A sentence-initial "Because of" keeps no stray "of" in the cause.
    scenario(
        "Read passage: Because of the storm, Tom stayed home. Ben visited the library.",
        &[
            ("Why did Tom stay home?", "“the storm”", true),
            ("Why did Tom stay home?", "of the storm", false),
        ],
    );
    // Every lead-in reaches the stated cause, not just "based on the passage".
    scenario(
        "Read passage: Tom stayed home because he was sick. Ben visited the library.",
        &[
            ("According to the passage, why did Tom stay home?", "he was sick", true),
            ("Based on the story, why did Tom stay home?", "he was sick", true),
        ],
    );
    // A prefixed "why" with no stated cause gets the refusal, not a guess.
    scenario(
        "Read passage: It was a sunny day. The river flooded.",
        &[
            ("Based on the passage, why did the river flood?", "couldn't establish", true),
            ("Based on the passage, why did the river flood?", "probably", false),
        ],
    );
    // A contracted negator denies the link; the plain link still counts.
    scenario(
        "The rain caused flooding. The dam hasn't caused flooding. The flooding led to delays.",
        &[
            ("What caused flooding?", "rain", true),
            ("What caused flooding?", "dam", false),
        ],
    );
    // "X caused Y, so Z" is two links.
    scenario(
        "A storm caused a flood, so the road closed. The flood led to a delay.",
        &[
            ("What caused the road closed?", "flood", true),
            ("What did the storm cause?", "so the road", false),
        ],
    );
    // A subject of several words in "why was …".
    scenario(
        "The front window was broken because a ball hit it. The ball caused a mess.",
        &[("Why was the front window broken?", "ball hit it", true)],
    );
    // Control: a one-word subject still works.
    scenario(
        "The floor was wet because the pipe broke. The pipe broke because the water froze.",
        &[("Why was the floor wet?", "pipe broke", true)],
    );
    // A "His …" line without a family word is skipped, not fatal.
    scenario(
        "Mom found an empty cookie jar. Tom had crumbs on his shirt. His face had crumbs on it.",
        &[("What probably happened?", "Tom", true)],
    );
    // One person in two clue lines is one suspect.
    scenario(
        "Mom found an empty cookie jar. Tom had crumbs on his shirt. Tom had crumbs on his face.",
        &[
            ("What probably happened?", "Tom", true),
            ("What probably happened?", "Several people", false),
        ],
    );
    // A sentence-initial negator rules a line out as a clue.
    scenario(
        "Mom found an empty cookie jar. No crumbs were on Mia's shirt. Tom had crumbs on his shirt.",
        &[
            ("What probably happened?", "Tom", true),
            ("What probably happened?", "No ", false),
        ],
    );
    // The event's own "after" phrase beats the passage's first sentence.
    scenario(
        "It was a quiet town. The river flooded after a week of heavy rain.",
        &[
            ("Why did the river flood?", "heavy rain", true),
            ("Why did the river flood?", "quiet town", false),
        ],
    );
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
