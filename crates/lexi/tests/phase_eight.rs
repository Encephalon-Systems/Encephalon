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
