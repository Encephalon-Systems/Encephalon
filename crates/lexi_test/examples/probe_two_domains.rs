//! Does the question bridge still pick the right fact once there are TWO packs?
//!
//! `consult_dynamic_kb` ranks a question's relation against the predicate list
//! the knowledge base offers. With one pack that list was zoology's 399. With
//! anatomy beside it the list is 436 from two domains, ranked together — so a
//! zoology question can now land on an anatomy predicate and vice versa, and
//! nothing in the ranking knows a pack boundary exists.
//!
//! Three sections, and the middle one is the point:
//!
//!   A. ANATOMY   — does the new pack answer at all?
//!   B. REGRESSION— do zoology's answers survive the merge? Run against BOTH
//!                  roots, so each row shows zoology-alone vs zoology+anatomy.
//!                  A row that differs is a fact the second pack stole.
//!   C. CROSSTALK — questions whose subject is in one domain and whose relation
//!                  exists in the other. These are the shapes that can only go
//!                  wrong with two packs loaded.
//!
//! Section B is a PROPERTY check, not a battery of opinions: adding a pack
//! cannot change what zoology knows, so any difference is a bug by
//! construction — the same trick `probe_invariance.rs` uses in the engine.

use lexi_test::enkyklios;
use lexi_test::tools;

fn main() {
    let base = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../lexicon_enkyklios/knowledge");
    let both_root = base.clone();
    let zoo_only = base.join("zoology");

    let lexicon = lexi_test::engine();

    // Kept as `Option`, because that is the shape the consult bridge takes —
    // a probe that unwrapped it would be exercising a different call.
    let mut both = enkyklios::engine(&both_root);
    let Some(loaded) = both.as_ref() else {
        println!("both-pack root failed to load");
        std::process::exit(1);
    };
    println!(
        "packs loaded: {}",
        loaded.packs().iter().map(|p| p.name.as_str()).collect::<Vec<_>>().join(", ")
    );
    println!("predicates offered: {}", loaded.predicates().len());
    let unguarded = loaded.unguarded_collisions().len();
    println!(
        "unguarded collisions: {unguarded}{}",
        if unguarded == 0 { "" } else { "  <-- a pack's facts are already lost" }
    );

    // ---------------------------------------------------------------
    println!("\n== A. ANATOMY — the new pack ==");
    let anatomy_questions = [
        // Both ask the heart's mass. `weight` has `mass` in its synonym set and
        // `weigh` does not, so these two rows measure the thesaurus edge, not
        // the pack — the pack records `mass_g` either way.
        "How much does a heart weigh?",
        "What is the weight of a heart?",
        "What is the mass of a brain?",
        "How long is a femur?",
        "How heavy is the liver?",
        "What is the function of the liver?",
        "What is a heart?",
        "What is a femur?",
        "What is the innervation of the diaphragm?",
        "What is the blood supply of the kidney?",
        "What is the tissue type of the stomach?",
        "How long is the small intestine?",
        "What is the latin name of the lung?",
        "What does the pancreas secrete?",
    ];
    let mut answered = 0;
    for q in anatomy_questions {
        if ask(&lexicon, &mut both, q) {
            answered += 1;
        }
    }
    println!("\n  {answered}/{} answered", anatomy_questions.len());

    // ---------------------------------------------------------------
    println!("\n== B. REGRESSION — zoology alone vs zoology + anatomy ==");
    let mut zoo = enkyklios::engine(&zoo_only);
    if zoo.is_none() {
        println!("zoology-only root failed to load");
        std::process::exit(1);
    }
    let zoology_questions = [
        "How much does a lion weigh?",
        "What is the weight of a lion?",
        "Is a lion a carnivore?",
        "Is a lion dangerous?",
        "What is the conservation status of a tiger?",
        "What is the lifespan of an elephant?",
        "How fast is a cheetah?",
        "What is the habitat of a python?",
        "What is a lion?",
        "What is a gray wolf?",
    ];
    let mut drifted = 0;
    for q in zoology_questions {
        let alone = answer_of(&lexicon, &mut zoo, q);
        let merged = answer_of(&lexicon, &mut both, q);
        let same = alone == merged;
        if !same {
            drifted += 1;
        }
        println!("  {}  {q}", if same { "same" } else { "DRIFT" });
        if !same {
            println!("        zoology alone : {}", show(&alone));
            println!("        with anatomy  : {}", show(&merged));
        }
    }
    println!(
        "\n  {drifted}/{} zoology answers changed when a second pack was added",
        zoology_questions.len()
    );

    // ---------------------------------------------------------------
    println!("\n== C. CROSSTALK — subject in one domain, relation in the other ==");
    // Each of these names a relation the OTHER pack also has, or a subject only
    // one pack holds. A confident answer from the wrong domain is the failure
    // this section is looking for; silence is a correct outcome here.
    let crosstalk = [
        // `length_cm` exists in BOTH packs (anatomy bones, zoology spiders).
        "How long is a goliath birdeater?",
        // `common_name` is shared and multifile — both packs must stay reachable.
        "What is the common name of the femur?",
        // A zoology subject asked an anatomy relation, and the reverse.
        "What is the mass of a lion?",
        "How much does a femur weigh?",
        // A subject neither pack holds. Silence, or the dictionary, is right.
        "What is the weight of a bicycle?",
    ];
    for q in crosstalk {
        ask(&lexicon, &mut both, q);
    }

    println!("\n{}", "-".repeat(64));
    println!("A: {answered}/{} anatomy answered", anatomy_questions.len());
    println!("B: {drifted} zoology answers drifted (0 is the requirement)");
    if drifted > 0 || unguarded > 0 {
        std::process::exit(1);
    }
}

fn answer_of(
    lexicon: &lexicon_grammaticae::Lexicon,
    kb: &mut Option<enkyklios::KnowledgeBase>,
    question: &str,
) -> Option<String> {
    tools::consult_with_enkyklios(lexicon, kb, question).map(|c| c.answer)
}

fn ask(
    lexicon: &lexicon_grammaticae::Lexicon,
    kb: &mut Option<enkyklios::KnowledgeBase>,
    question: &str,
) -> bool {
    match tools::consult_with_enkyklios(lexicon, kb, question) {
        Some(c) => {
            println!("  {question:<44} -> [{:?}] {}", c.kind, c.answer);
            true
        }
        None => {
            println!("  {question:<44} -> (nothing)");
            false
        }
    }
}

fn show(answer: &Option<String>) -> String {
    answer.clone().unwrap_or_else(|| "(nothing)".to_string())
}
