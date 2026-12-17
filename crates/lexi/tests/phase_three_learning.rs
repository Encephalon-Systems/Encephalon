use lexi::answer::{Context, Mind, reply_to_turn};
use lexicon_grammaticae::{Lexicon, Validator, init_patterns};
use lexicon_memoria::lessons::Field;

#[test]
fn examples_are_suggestions_not_saved_facts() {
    let mut lex = Lexicon::new();
    lex.load_all();
    init_patterns(&mut lex);
    let v = Validator::new(&lex);
    let (mut ctx, mut mind) = (Context::new(), Mind::new());
    macro_rules! ask {
        ($s:expr) => {{
            let answer = reply_to_turn(&mut ctx, &mut mind, &lex, &v, $s);
            println!("{} => {answer}", $s);
            answer.to_lowercase()
        }};
    }
    macro_rules! check {
        ($s:expr,$expected:expr) => {
            assert!(ask!($s).contains($expected), "{}", $s)
        };
    }
    check!("What kind of planet is Neptune?", "ice giant");
    check!("And Jupiter?", "gas giant");
    check!("Which country is Machu Picchu in?", "peru");
    check!("Why?", "landmark_country");
    check!("When was the first human spaceflight?", "1961");
    check!(
        "What year did the opening of the Panama Canal happen?",
        "1914"
    );
    check!(
        "Which tool is used for driving nails? (A) wrench (B) hammer",
        "hammer"
    );
    check!("A glim is a fictional bird.", "eat");
    check!("It eats seeds.", "remember");
    check!("It lives in forests.", "remember");
    check!("A zorb is a fictional bird.", "eat");
    check!("I think it eats seeds.", "remember");
    check!("A flen is a fictional bird.", "eat");
    check!("What might it eat?", "need at least two");
    check!("A zorb eats seeds.", "remember");
    check!("A zorb lives in forests.", "remember");
    check!("Which lessons are similar to a flen?", "glim, zorb");
    check!("What might it eat?", "might eat seeds");
    check!("Why?", "glim, zorb");
    check!("What does it eat?", "haven't told");
    check!("Where might a flen live?", "might live in forests");
    assert!(!ask!("Propose Prolog for flen.").contains("seeds"));
    let file = std::env::temp_dir().join(format!(
        "phase-three-lessons-{}.postcard",
        std::process::id()
    ));
    mind.save(&file).unwrap();
    mind = Mind::load(&file).unwrap();
    std::fs::remove_file(file).unwrap();
    ctx = Context::new();
    check!("What might a flen eat?", "guess");
    assert!(
        mind.memory()
            .lessons()
            .get("flen")
            .unwrap()
            .current(Field::Diet)
            .is_none()
    );
    assert!(!mind.memory().lessons().is_dirty());
    check!("Actually, a zorb eats moss.", "remember");
    check!("What might a flen eat?", "disagree");
    check!("Forget the diet of a zorb.", "forgot");
    check!("What might a flen eat?", "need at least two");
    check!("A flen eats fruit.", "remember");
    check!("What might a flen eat?", "fruit");
    check!("A vimp is a fictional tool.", "used for");
    check!("It is used for cutting paper.", "remember");
    check!("A fom is a fictional tool.", "used for");
    check!("It is used for cutting paper.", "remember");
    check!("A lusk is a fictional tool.", "used for");
    check!(
        "What might it be used for?",
        "might be used for cutting paper"
    );
}
