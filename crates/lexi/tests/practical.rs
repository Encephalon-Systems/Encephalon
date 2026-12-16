use lexi::answer::{Context, Mind, reply_to_turn};
use lexicon_grammaticae::{Lexicon, Validator, init_patterns};

#[test]
fn everyday_suggestions_and_material_inference() {
    let mut lex = Lexicon::new();
    lex.load_all();
    init_patterns(&mut lex);
    let v = Validator::new(&lex);
    let mut mind = Mind::new();
    let mut ctx = Context::new();
    let mut ask = |input| {
        let reply = reply_to_turn(&mut ctx, &mut mind, &lex, &v, input);
        println!("{input} => {reply}");
        reply.to_lowercase()
    };
    assert!(ask("What can I use to dry my hands?").contains("towel"));
    assert!(ask("Where might you find it?").contains("bathroom"));
    let proof = ask("Why can it absorb water?");
    assert!(proof.contains("cotton") && proof.contains("absorbent") && proof.contains("fibers"));
    assert_eq!(
        ask("Which object can conduct electricity? (A) a towel (B) a wire (C) a rubber band"),
        "a wire"
    );
    let why = ask("Why?");
    assert!(why.contains("copper") && why.contains("conductive") && why.contains("electrons"));
    assert!(ask("Can it conduct heat?").contains("thermally conductive"));
    assert_eq!(
        ask("Which material can float on water? (A) copper (B) cork"),
        "cork"
    );
    assert_eq!(
        ask("What would you use to sweep the floor? (A) soap (B) a broom"),
        "a broom"
    );
    assert_eq!(
        ask("Where would you most likely find a pillow? (A) bedroom (B) library"),
        "bedroom"
    );
    assert!(
        ask("Which of these can conduct electricity? (A) copper (B) silver")
            .contains("more than one")
    );
    assert!(ask("Which item can absorb water? (A) a lens (B) a wire").contains("couldn't verify"));
    assert!(
        ask("Which item cannot absorb water? (A) a lens (B) a towel").contains("couldn't verify")
    );
    for (question, expected) in [
        ("Can a rubber band spring back after stretching?", "elastic"),
        ("Can a lens let light through?", "transparent"),
        ("Can a vase break if dropped?", "brittle"),
        ("Can a scarf retain heat?", "insulating"),
        ("Can a nail be attracted to a magnet?", "magnetic"),
        ("Can a rain boot resist water?", "waterproof"),
        ("Where might you find soap?", "find soap in a bathroom"),
    ] {
        assert!(ask(question).contains(expected), "{question}");
    }
    assert_eq!(mind.memory().event_count(), 0);
}
