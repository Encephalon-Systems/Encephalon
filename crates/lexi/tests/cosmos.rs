use lexi::answer::{Context, Mind, reply_to_turn};
use lexicon_grammaticae::{Lexicon, Validator, init_patterns};

#[test]
fn nested_locations_survive_profile_upgrade_and_restart() {
    let mut lex = Lexicon::new();
    lex.load_all();
    init_patterns(&mut lex);
    let v = Validator::new(&lex);
    // Written by the CLI before the Memoria extraction (aefe48e).
    let mut mind = Mind::load(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/pre_memoria.bin"
    ))
    .unwrap();
    let mut ctx = Context::new();
    macro_rules! ask {
        ($s:expr) => {{
            let reply = reply_to_turn(&mut ctx, &mut mind, &lex, &v, $s);
            println!("{} => {}", $s, reply);
            reply.to_lowercase()
        }};
    }
    assert!(ask!("What is my name?").contains("nina"));
    assert!(ask!("Why do I like baking?").contains("relax"));
    assert!(ask!("Where is the ring?").contains("box"));
    assert!(ask!("Vera put the box inside the bag.").contains("bag"));
    assert!(ask!("She carried the bag to the museum.").contains("to the museum"));
    let path = std::env::temp_dir().join(format!("cosmos-{}.postcard", std::process::id()));
    mind.save(&path).unwrap();
    mind = Mind::load(&path).unwrap();
    std::fs::remove_file(path).unwrap();
    ctx = Context::new();
    let reply = ask!("Where is the ring?");
    assert!(["box", "bag", "museum"].iter().all(|w| reply.contains(w)));
    let proof = ask!("How do you know?");
    assert!(proof.contains("ring") && proof.contains("museum"));
    assert!(ask!("Vera moved the ring to the shelf.").contains("shelf"));
    assert!(ask!("Vera took the bag to the park.").contains("to the park"));
    let reply = ask!("Where is the ring?");
    assert!(reply.contains("shelf") && !reply.contains("park"));
    let count = mind.memory().event_count();
    let keys = ask!(
        "Sarah put her keys inside her purse. She took her purse to the library. Where are her keys?"
    );
    assert!(keys.contains("purse") && keys.contains("library"));
    assert!(ask!("Why?").contains("sarah took the purse to the library"));
    assert_eq!(count, mind.memory().event_count());
    let bowl = ask!(
        "Dana put the bowl on the table. She moved the bowl to the cupboard. Where is the bowl now?"
    );
    assert!(bowl.contains("cupboard") && !bowl.contains("table"));
    let cause = ask!("The picnic was canceled because of heavy rain. Why was the picnic canceled?");
    assert!(cause.contains("heavy rain"));
    let total = ask!(
        "There are 4 boxes. Each box holds 7 pencils. Two pencils broke. How many pencils are left?"
    );
    assert_eq!(total, "26.");
    assert!(ask!("Why?").contains("4 × 7 - 2 = 26"));
}
