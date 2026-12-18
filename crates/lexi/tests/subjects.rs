use lexi::answer::{Context, Mind, reply_to_turn};
use lexicon_grammaticae::{Lexicon, Validator, init_patterns};

#[test]
fn follow_topics_across_activities_and_wordings() {
    let mut lex = Lexicon::new();
    lex.load_all();
    init_patterns(&mut lex);
    let v = Validator::new(&lex);
    let (mut ctx, mut mind) = (Context::default(), Mind::new());
    let mut say = |input: &str| reply_to_turn(&mut ctx, &mut mind, &lex, &v, input);
    for (input, subject) in [
        ("I read about black holes today.", "black holes"),
        ("I learned about sea turtles.", "sea turtles"),
        ("I've been studying ancient Egypt.", "ancient Egypt"),
        ("What was I studying?", "ancient Egypt"),
        ("What did I read about?", "black holes"),
        ("What did I learn about?", "sea turtles"),
        ("Today, I read about coral reefs.", "coral reefs"),
        ("What was I reading about?", "coral reefs"),
        ("I’m learning about train engines.", "train engines"),
        ("What was I learning about?", "train engines"),
    ] {
        let reply = say(input);
        assert!(reply.contains(subject), "{input} => {reply}");
        assert_eq!(
            reply.ends_with('?'),
            !input.ends_with('?'),
            "{input} => {reply}"
        );
    }
    say("I read about volcanoes today.");
    say("I studied marine biology.");
    assert!(say("What did I read about?").contains("volcanoes"));
    let more = say("Tell me more about them.");
    assert!(
        more.to_lowercase().contains("volcano") && more.contains("rock"),
        "{more}"
    );
    say("Clear this conversation.");
    assert!(!say("What did I read about?").contains("volcanoes"));
}
