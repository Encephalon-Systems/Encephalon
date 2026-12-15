//! Whole TURNS, as typed — the failures found by holding a conversation with
//! the `lexi` binary, each paired with a control. `reply_to_turn` is what the
//! binary calls; `reply_with_mind` answers one move.
use lexi::answer::{reply_to_turn, Context, Mind};
use lexicon_grammaticae::{init_patterns, Lexicon, Validator};

#[test]
fn turns() {
    let mut lex = Lexicon::new();
    lex.load_all();
    init_patterns(&mut lex);
    let cases: &[(&str, fn(&Lexicon))] = &[
        ("a_passage_and_its_question_in_one_turn", a_passage_and_its_question_in_one_turn),
        ("a_greeting_is_its_own_move", a_greeting_is_its_own_move),
        ("a_name_ends_at_the_next_clause", a_name_ends_at_the_next_clause),
        ("is_called_names_a_possession", is_called_names_a_possession),
        ("a_names_gender_yields_to_the_pronoun", a_names_gender_yields_to_the_pronoun),
        ("a_reject_says_why", a_reject_says_why),
    ];
    let failed: Vec<&str> = cases
        .iter()
        .filter(|(_, case)| std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| case(&lex))).is_err())
        .map(|(name, _)| *name)
        .collect();
    assert!(failed.is_empty(), "failed: {failed:?}");
}

/// Play `turns` against a fresh mind; the replies, lowercased.
fn talk(lex: &Lexicon, turns: &[&str]) -> Vec<String> {
    let v = Validator::new(lex);
    let (mut ctx, mut mind) = (Context::new(), Mind::new());
    turns
        .iter()
        .map(|t| reply_to_turn(&mut ctx, &mut mind, lex, &v, t).to_lowercase())
        .collect()
}

fn a_passage_and_its_question_in_one_turn(lex: &Lexicon) {
    let r = talk(lex, &["Mary went to the kitchen. John went to the garden. Mary picked up the apple. Where is the apple?"]);
    assert!(r[0].contains("kitchen"), "{}", r[0]);
    let r = talk(lex, &["Sara had 12 stickers. She gave 5 stickers to her friend. How many stickers does Sara have now?"]);
    assert_eq!(r[0], "7.");
    let r = talk(lex, &["Jupiter is bigger than Earth. Earth is bigger than Mars. Is Jupiter bigger than Mars?"]);
    assert!(r[0].starts_with("yes"), "{}", r[0]);
    // Control: a passage alone is still read, not split.
    let r = talk(lex, &["Mary went to the kitchen. Mary picked up the apple.", "Where is the apple?"]);
    assert!(r[0].contains("read the passage"), "{}", r[0]);
    assert!(r[1].contains("kitchen"), "{}", r[1]);
    // Control: one sentence is never touched.
    let r = talk(lex, &["What is 17 times 23?"]);
    assert!(r[0].contains("391"), "{}", r[0]);
}

fn a_greeting_is_its_own_move(lex: &Lexicon) {
    let r = talk(lex, &["Hello! My name is Sam.", "What is my name?"]);
    assert!(r[0].starts_with("hello!") && r[0].contains("nice to meet you, sam"), "{}", r[0]);
    assert_eq!(r[1], "you're sam.");
}

fn a_name_ends_at_the_next_clause(lex: &Lexicon) {
    let r = talk(lex, &["My name is Sam and I love astronomy.", "What is my name?"]);
    assert!(r[0].contains("nice to meet you, sam.") && r[0].contains("astronomy"), "{}", r[0]);
    assert_eq!(r[1], "you're sam.");
    // Restating the same name is not a correction.
    let r = talk(lex, &["My name is Sam.", "My name is Sam."]);
    assert!(!r[1].contains("i had you as"), "{}", r[1]);
}

fn is_called_names_a_possession(lex: &Lexicon) {
    let r = talk(lex, &["My cat is called Luna.", "What is my cat called?", "What is my cat's name?"]);
    assert!(r[1].contains("luna") && r[2].contains("luna"), "{r:?}");
    // Control: a CLASS is not a name.
    let r = talk(lex, &["A fern is called a plant.", "What is a fern called?"]);
    assert!(!r[0].contains("named"), "{}", r[0]);
}

fn a_names_gender_yields_to_the_pronoun(lex: &Lexicon) {
    let r = talk(lex, &["Sam is happy. She smiled at her friend.", "Who smiled?"]);
    assert_eq!(r[1], "sam.");
    // Controls: strict agreement still decides, and a LEXICAL gender never yields.
    let r = talk(lex, &["Sam met Mary. She smiled at him.", "Who smiled?"]);
    assert_eq!(r[1], "mary.");
    let r = talk(lex, &["The man was happy. She smiled at her friend.", "Who smiled?"]);
    assert!(!r[1].contains("man"), "{}", r[1]);
}

fn a_reject_says_why(lex: &Lexicon) {
    let r = talk(lex, &["Him went to the store."]);
    assert!(r[0].contains("object pronoun") && r[0].contains("he went to the store"), "{}", r[0]);
    let r = talk(lex, &["Sam is happy. Him went to the store."]);
    assert!(r[0].contains("him went to the store") && r[0].contains("object pronoun"), "{}", r[0]);
    let r = talk(lex, &["Colorless green ideas sleep furiously."]);
    assert!(!r[0].contains("unfamiliar"), "{}", r[0]);
}
