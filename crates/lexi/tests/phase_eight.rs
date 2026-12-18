use lexi::answer::{Context, Mind, reply_to_turn};
use lexicon_grammaticae::{Lexicon, Validator, init_patterns};

fn dialogue(turns: &[(&str, &str)]) {
    let mut lex = Lexicon::new();
    lex.load_all();
    init_patterns(&mut lex);
    let validator = Validator::new(&lex);
    let (mut ctx, mut mind) = (Context::default(), Mind::new());
    for &(q, expected) in turns {
        let reply = reply_to_turn(&mut ctx, &mut mind, &lex, &validator, q);
        let lower = reply.to_lowercase();
        for part in expected.split('|') {
            let ok = match part.strip_prefix('!') {
                Some(exclude) => !lower.contains(exclude),
                None => lower.contains(part),
            };
            assert!(ok, "{q} => {reply} (expected {expected})");
        }
    }
}

#[test]
fn interrupted_plans() {
    dialogue(&[
        (
            "I was going to ride my bike, but it started pouring.",
            "cycling|raining|?",
        ),
        ("Yeah, so I watched a movie instead.", "what movie"),
        ("What did I do instead?", "watched a movie"),
        ("Why didn't I go cycling?", "because it was raining"),
        (
            "Because I missed the bus, I couldn't visit my sister.",
            "visit your sister|you missed",
        ),
        ("What is 2 + 2?", "4"),
        ("Why couldn't I do that?", "missed the bus"),
        ("Why didn't I do the earlier one?", "raining"),
        ("Why didn't I ride my bicycle?", "raining"),
        ("Could you tell me why I didn't go biking?", "raining"),
        ("What stopped me from cycling?", "raining"),
        ("Why didn't I go swimming?", "!raining|!missed the bus"),
        ("Clear this conversation.", "!raining"),
        ("Why didn't I go cycling?", "!raining"),
    ]);
}

#[test]
fn uncertain_or_denied() {
    dialogue(&[
        (
            "I had planned to go for a hike but it began to rain.",
            "hiking|?",
        ),
        ("Why didn't I go hiking?", "possibly|rain"),
        ("Yes.", "!instead"),
        ("Why didn't I go hiking?", "possibly"),
        ("I was hoping to play soccer, but it started raining.", "?"),
        ("No.", "correcting"),
        ("Why didn't I play soccer?", "!rain"),
        ("I wanted to bake bread but it was raining.", "!because"),
        ("Why didn't I bake bread?", "!rain"),
        ("I intended to go for a run but it was pouring.", "?"),
        ("Yes.", "instead"),
        ("I read a book instead.", "how"),
        ("What did I do instead?", "read a book"),
    ]);
}

#[test]
fn unfamiliar_nouns() {
    dialogue(&[
        ("I saw a glimlet, a kind of bird.", "remember|bird|?"),
        ("No.", "won't save"),
        ("What is a glimlet?", "!bird"),
        ("I found a glimlet, a type of bird.", "remember|bird"),
        ("Yes.", "remember"),
        ("What is a glimlet?", "bird"),
        ("I used a trelpin to mend a sail.", "what kind"),
        ("It's a tool.", "remember|tool|?"),
        ("Yes.", "remember"),
        ("What is a trelpin?", "tool"),
        ("I saw a dog, a type of fish.", "!should i remember"),
        ("I saw a flimbet, a bird or fish.", "!should i remember"),
    ]);
}

#[test]
fn people_across_turns() {
    dialogue(&[
        ("Elena likes jazz.", "jazz"),
        ("Ben likes soccer.", "soccer"),
        ("What is 4 + 2?", "6"),
        ("What does she like?", "jazz|!soccer"),
        ("What does he like?", "soccer|!jazz"),
        ("Mia likes chess.", "chess"),
        ("What does she like?", "elena|mia|?"),
        ("Mia.", "chess"),
    ]);
}

#[test]
fn across_paragraphs() {
    dialogue(&[
        (
            "Read passage: A drought hit the valley. Many flowers dried up. Farmers built a reservoir in the valley.",
            "read the passage",
        ),
        (
            "Continue passage: The reservoir supplied water to the farms. The farmers planted more flowers.",
            "added",
        ),
        ("Please summarize the passage.", "reservoir|water|!flowers"),
        ("Why?", "3, 4"),
        ("Show evidence for snow.", "couldn't find|look for"),
        ("Look for reservoir.", "built|water"),
        ("Which sentences mention flowers?", "dried|planted"),
        (
            "read passage: A rocket launched. Birds sang. The bridge collapsed.",
            "read the passage",
        ),
        ("Give me a summary.", "shared topic"),
        ("Focus on birds.", "birds sang|!rocket"),
    ]);
}

#[test]
fn paused_questions_require_deliberate_resumption() {
    dialogue(&[
        ("I found a glimlet, a type of bird.", "remember"),
        ("What is 3 + 4?", "7"),
        ("Yes.", "!remember"),
        ("What is a glimlet?", "!bird"),
        ("I planned to go hiking but it started raining.", "hiking|?"),
        ("What is 2 + 2?", "4"),
        ("What were you asking?", "definition|plan"),
        ("Resume my plan.", "rain|hiking|?"),
        ("Yes.", "instead"),
        ("I read a book instead.", "how"),
        ("Resume the definition.", "glimlet|bird|?"),
        ("Yes.", "remember"),
        ("What is a glimlet?", "bird"),
        (
            "I couldn't visit my sister because I missed the bus.",
            "bus",
        ),
        ("Why did I change my plans?", "hiking|sister|?"),
        ("The earlier one.", "rain|!bus"),
        ("What got in the way?", "hiking|sister|?"),
        ("The latter.", "bus|!rain"),
    ]);
}

#[test]
fn cancel_and_clear_suspended_goals() {
    dialogue(&[
        ("I used a trelpin to mend a sail.", "what kind"),
        ("What is 3 + 4?", "7"),
        ("Resume the question.", "trelpin|what kind"),
        ("It's a tool.", "remember"),
        ("Cancel the definition.", "without saving"),
        ("Yes.", "!remember"),
        ("What is a trelpin?", "!tool"),
        ("I wanted to walk but it started raining.", "rain|?"),
        ("What is 2 + 3?", "5"),
        ("Clear this conversation.", "clear"),
        ("Resume my plan.", "!rain"),
    ]);
}

#[test]
fn review_requires_an_explicit_choice_and_survives_reload() {
    use lexi::memory::Relation;
    let mut lex = Lexicon::new();
    lex.load_all();
    init_patterns(&mut lex);
    let validator = Validator::new(&lex);
    let (mut ctx, mut mind) = (Context::default(), Mind::new());
    let mut say = |q| reply_to_turn(&mut ctx, &mut mind, &lex, &validator, q);
    say("Elena likes jazz.");
    say("Elena likes chess.");
    say("Elena dislikes jazz.");
    let prompt = say("Review memory.");
    assert!(
        prompt.contains("likes jazz") && prompt.contains("dislikes jazz"),
        "{prompt}"
    );
    say("Yes.");
    say("Keep the first.");
    assert!(say("Review memory.").contains("conflict between"));
    assert!(say("Keep both.").contains("unchanged"));
    assert!(say("Consolidate memory.").contains("conflict between"));
    assert!(say("Keep the second.").contains("Kept"));
    assert!(say("Review memory.").contains("no direct conflicts"));
    let path = std::env::temp_dir().join(format!("lexi-reviewed-{}.postcard", std::process::id()));
    mind.save(&path).unwrap();
    let loaded = Mind::load(&path).unwrap();
    std::fs::remove_file(path).unwrap();
    let likes = loaded.memory().recall_relation("elena", &Relation::Likes);
    assert_eq!(likes.len(), 1);
    assert_eq!(likes[0].object, "chess");
    assert_eq!(
        loaded
            .memory()
            .recall_one("elena", &Relation::Dislikes)
            .unwrap()
            .object,
        "jazz"
    );
}
