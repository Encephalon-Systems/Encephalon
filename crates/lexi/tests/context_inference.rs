use lexi::answer::{Context, Mind, reply_with_mind};
use lexicon_grammaticae::{Lexicon, Validator, init_patterns};

#[test]
fn local_previous_and_learned_clues_support_correctable_readings() {
    let mut lex = Lexicon::new();
    lex.load_all();
    init_patterns(&mut lex);
    let v = Validator::new(&lex);
    let mut ctx = Context::new();
    let mut mind = Mind::new();
    let mut ask = |s: &str| reply_with_mind(&mut ctx, &mut mind, &lex, &v, s);
    ask("We didn't play baseball.");
    assert!(ask("What is a bat?").contains("Which meaning"));
    assert!(ask("What does bat mean in 'A bat flew out of a cave'?").contains("animal sense"));
    ask("We played baseball yesterday.");
    assert!(ask("What is a bat?").contains("sports equipment sense"));
    assert!(ask("Why?").contains("previous turn"));
    assert!(ask("Does it have a handle?").starts_with("Yes"));
    assert!(ask("The other one.").contains("mammal"));
    ask("We played baseball.");
    assert!(ask("What does bat mean in 'The bat had wings'?").contains("animal sense"));
    assert!(
        ask("What does bat mean in 'A mammal held a baseball bat'?")
            .contains("sports equipment sense")
    );
    assert!(ask("Why?").contains("“baseball” modifies “bat”"));
    assert!(ask("What does bat mean in 'A mammal held a bat'?").contains("Which meaning"));
    assert!(ask("What does bat mean in 'A bat saw a baseball player'?").contains("Which meaning"));
    assert!(
        ask("What does bat mean in 'A bat flew over a baseball field'?").contains("animal sense")
    );
    assert!(
        ask("What does bat mean in 'A baseball bat was held by a mammal'?")
            .contains("sports equipment sense")
    );
    assert!(ask("What does bank mean in 'I sat by the river bank'?").contains("riverbank sense"));
    assert!(
        ask("What does spring mean in 'The spring was made of metal'?")
            .contains("mechanical spring sense")
    );
    let both = ask("What does bat mean in 'A flying bat saw a baseball bat'?");
    assert!(
        both.contains("1. animal") && both.contains("2. sports equipment"),
        "{both}"
    );
    let roles = ask("Analyze A mammal held a baseball bat.");
    assert!(
        roles.contains("“mammal” (Agent)") && roles.contains("“bat” (Theme)"),
        "{roles}"
    );
    assert!(ask("What does mouse mean in 'The mouse was warm-blooded'?").contains("animal sense"));
    assert!(ask("What is a baseball bat?").contains("sports equipment sense"));
    ask("Remember that it is varnished.");
    assert!(
        ask("What does bat mean in 'The bat was varnished'?").contains("sports equipment sense")
    );
    ask("We played baseball.");
    ask("Hello.");
    assert!(ask("What is a bat?").contains("Which meaning"));
    assert!(ask("What does can mean in 'I can swim'?").contains("ability sense"));
    assert!(ask("What does can mean in 'Can I leave?'").contains("permission sense"));
    assert!(ask("What does can mean in 'Accidents can happen'?").contains("possibility sense"));
    assert!(ask("What does can mean in 'You can run'?").contains("Did you mean"));
    assert!(ask("Permission").contains("permission sense"));
    ask("We are discussing permission.");
    assert!(ask("What does can mean in 'You can run'?").contains("permission sense"));
    ask("We are discussing permission.");
    assert!(ask("What does can mean in 'I can swim'?").contains("Did you mean"));
}
