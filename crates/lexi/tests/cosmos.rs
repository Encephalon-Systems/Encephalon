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
    assert!(ask!("Why?").contains("sarah took sarah's purse to the library"));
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

#[test]
fn separate_owners_and_clarify_ambiguous_locations() {
    let mut lex = Lexicon::new();
    lex.load_all();
    init_patterns(&mut lex);
    let v = Validator::new(&lex);
    let (mut ctx, mut mind) = (Context::new(), Mind::new());
    for input in [
        "Sarah put her keys inside her purse.",
        "Sarah took her purse to the library.",
        "Nina put her keys inside her purse.",
        "Nina took her purse to the station.",
    ] {
        let reply = reply_to_turn(&mut ctx, &mut mind, &lex, &v, input);
        println!("{input} => {reply}");
    }
    let path = std::env::temp_dir().join(format!("owners-{}.postcard", std::process::id()));
    mind.save(&path).unwrap();
    mind = Mind::load(&path).unwrap();
    std::fs::remove_file(path).unwrap();
    ctx = Context::new();
    let mut ask = |input: &str, required: &str, excluded: &str| {
        let reply = reply_to_turn(&mut ctx, &mut mind, &lex, &v, input).to_lowercase();
        assert!(
            reply.contains(required) && !reply.contains(excluded),
            "{input} => {reply}"
        );
    };
    ask("Where are the keys?", "which", "station");
    ask("By the way, what is 7 times 9?", "63", "station");
    ask("Sarah's.", "library", "station");
    ask("Why?", "sarah", "nina");
    ask("Where are the keys?", "nina", "library");
    ask("Jules’s.", "whose", "station");
    ask("I meant Nina's keys.", "station", "library");
    ask("Where are Nina’s keys?", "station", "library");
    ask("Tom carried Sarah's purse to the park.", "park", "nina");
    ask("Where are Sarah's keys?", "park", "library");
    ask("Where are Nina's keys?", "station", "park");
    ask("Tom handed Sarah's purse to Luke.", "luke", "nina");
    ask("Who has Sarah's purse?", "luke", "the sarah");
    ask("Where are Sarah's keys?", "purse", "park");
    ask("Where are Nina's keys?", "station", "luke");
}

#[test]
fn descriptions_separate_objects_even_with_the_same_owner() {
    let mut lex = Lexicon::new();
    lex.load_all();
    init_patterns(&mut lex);
    let v = Validator::new(&lex);
    let (mut ctx, mut mind) = (Context::new(), Mind::new());
    let mut ask = |input: &str, wanted: &str, excluded: &str| {
        let reply = reply_to_turn(&mut ctx, &mut mind, &lex, &v, input).to_lowercase();
        assert!(
            reply.contains(wanted) && !reply.contains(excluded),
            "{input} => {reply}"
        );
    };
    ask("Maya put her first key in her red bag.", "red bag", "blue");
    ask(
        "Maya put her second key in her blue bag.",
        "blue bag",
        "red",
    );
    ask("Maya carried her red bag to the school.", "school", "blue");
    ask("Maya took her blue bag to the library.", "library", "red");
    ask("Leo took his blue bag to the station.", "station", "maya");
    ask("Where is Maya's bag?", "which", "leo");
    ask("By the way, what is 7 times 6?", "42", "library");
    ask("The blue one.", "library", "station");
    ask("Where is the bag?", "which", "school");
    ask("Blue.", "which", "red");
    ask("Leo's.", "station", "library");
    ask("Where is Maya's key?", "which", "library");
    ask("The first one.", "school", "library");
    ask("Where is Maya's second key?", "library", "school");
    ask("Maya put it inside her red bag.", "second", "library");
    ask("Where is Maya's second key?", "school", "library");
    ask("Maya handed her red bag to Sam.", "sam", "blue");
    ask("Who has Maya's red bag?", "sam", "leo");
    ask("Where is Maya's first key?", "red bag", "school");
}
