use lexi::answer::{Context, Mind, reply_to_turn};
use lexicon_grammaticae::{Lexicon, Validator, init_patterns};
use lexicon_memoria::lessons::Field;

#[test]
fn teach_interrupt_resume_correct_and_forget() {
    let mut lex = Lexicon::new();
    lex.load_all();
    init_patterns(&mut lex);
    let v = Validator::new(&lex);
    let (mut ctx, mut mind) = (Context::new(), Mind::new());
    let path = std::env::temp_dir().join(format!("disciplina-{}.postcard", std::process::id()));
    macro_rules! check {
        ($s:expr,$want:expr) => {{
            let reply = reply_to_turn(&mut ctx, &mut mind, &lex, &v, $s);
            assert!(reply.to_lowercase().contains($want), "{} => {reply}", $s);
            reply
        }};
    }
    macro_rules! restart {
        () => {{
            mind.save(&path).unwrap();
            mind = Mind::load(&path).unwrap();
            ctx = Context::new();
            assert!(!mind.memory().is_dirty());
        }};
    }
    check!("My name is Alice.", "alice");
    let count = mind.memory().len();
    check!(
        "A glim is a small fictional animal.",
        "what does a glim eat"
    );
    check!("By the way, what is 4 times 6?", "24");
    check!("It eats berries.", "where does it live");
    check!("Where does it live?", "haven't told");
    assert!(mind.memory().lessons().get("glim").unwrap().fictional());
    assert_eq!(count, mind.memory().len());
    restart!();
    check!("Resume lesson.", "where does it live");
    check!("I think it lives in forests.", "remember");
    check!("Where does it live?", "possibly");
    check!("Does a glim live in forests?", "weren't sure");
    check!("Does a glim eat berries?", "yes");
    check!("Does a glim eat leaves?", "doesn't establish");
    assert!(!check!("Propose Prolog for glim.", "eats(glim, berries)").contains("forests"));
    check!("It lives in forests.", "remember");
    check!("It eats moss.", "replace");
    check!("What does it eat?", "berries");
    check!("Actually, it eats moss.", "remember");
    assert!(mind.memory().is_dirty());
    restart!();
    check!("What does a glim eat?", "moss");
    check!("How do you know?", "actually, it eats moss");
    check!("What changed?", "berries → moss");
    check!("Is a glim an animal?", "yes");
    let reply = check!("What have you learned about glims?", "forests");
    assert!(reply.contains("moss") && !reply.contains("berries"));
    check!("Suppose if Mia is ready, then Leo is calm.", "story");
    let _ = reply_to_turn(
        &mut ctx,
        &mut mind,
        &lex,
        &v,
        "A blorp is a fictional animal.",
    );
    check!("End story.", "discarded");
    assert!(mind.memory().lessons().get("blorp").is_none());
    check!("Forget the diet of a glim.", "forgot");
    restart!();
    let l = mind.memory().lessons().get("glim").unwrap();
    assert!(l.history(Field::Diet).is_empty());
    check!("Where does a glim live?", "forests");
    check!("Forget about glim.", "forgot");
    restart!();
    assert!(mind.memory().lessons().get("glim").is_none());
    check!("What is my name?", "alice");
    check!("A zorbex is a fictional tool.", "used for");
    check!("It is used for sorting stones.", "remember");
    check!("What is a zorbex used for?", "sorting stones");
    check!(
        "Propose Prolog for zorbex.",
        "used_for(zorbex, sorting_stones)"
    );
    std::fs::remove_file(path).unwrap();
}
