use lexi::answer::{Context, Mind, reply_to_turn};
use lexicon_grammaticae::{Lexicon, Validator, init_patterns};

#[test]
fn revisit_topics_and_compare_revised_lessons() {
    let mut lex = Lexicon::new();
    lex.load_all();
    init_patterns(&mut lex);
    let v = Validator::new(&lex);
    let (mut ctx, mut mind) = (Context::new(), Mind::new());
    let mut ask = |input: &str| {
        let reply = reply_to_turn(&mut ctx, &mut mind, &lex, &v, input);
        println!("{input} => {reply}");
        reply.to_lowercase()
    };
    assert!(ask("What can I use a microscope for?").contains("magnifying tiny objects"));
    assert!(ask("What is a library card used for?").contains("borrowing books"));
    assert!(ask("What can I use a ladle for?").contains("serving soup"));
    assert!(ask("What topics have we discussed?").contains("2. library card"));
    assert!(ask("Back to topic 9.").contains("which earlier"));
    assert!(ask("Back to topic 2.").contains("back to library card"));
    assert!(ask("What can I use it for?").contains("borrowing books"));
    assert!(ask("Why?").contains("everyday_use"));
    ask("New topic.");
    assert!(!ask("List recent topics.").contains("library card"));
    ask("A glim is a fictional animal.");
    ask("It eats berries.");
    ask("I think it lives in forests.");
    ask("A zorb is a fictional animal.");
    ask("It eats berries.");
    assert!(ask("Which ones eat berries?").contains("glim, zorb"));
    assert!(ask("Which ones live in forests?").contains("glim (uncertain)"));
    let comparison = ask("Compare a glim and a zorb.");
    assert!(comparison.contains("diet for both") && comparison.contains("possibly forests"));
    assert!(comparison.contains("unknown for zorb"));
    ask("Actually, a zorb eats moss.");
    assert!(!ask("Which ones eat berries?").contains("zorb"));
    assert!(ask("Which ones eat moss?").contains("zorb"));
    let revised = ask("Compare glims with zorbs.");
    assert!(revised.contains("berries for glim") && revised.contains("moss for zorb"));
    ask("Forget the diet of a zorb.");
    assert!(!ask("Compare glim and zorb.").contains("moss"));
    assert!(ask("Which ones eat moss?").contains("no exact match"));
    let dates = ask("When are the next three Thursdays after 2024-02-22?");
    assert!(
        dates.contains("2024-02-29")
            && dates.contains("2024-03-07")
            && dates.ends_with("2024-03-14.")
    );
    let year = ask("What are the next 2 Mondays after 2024-12-30?");
    assert!(year.contains("2025-01-06") && year.ends_with("2025-01-13."));
    assert!(!ask(":plans").contains("2025-01-06"));
}
