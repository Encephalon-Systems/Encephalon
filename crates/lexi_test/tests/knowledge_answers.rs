//! Questions answered from the SHIPPED knowledge packs, end to end: English in,
//! a pulled fact out. The examples `probe_enkyklios.rs` / `probe_two_domains.rs`
//! print the full batteries; this pins the rows that once failed.
//!
//! ONE test, ONE knowledge base, on purpose: `KnowledgeBase::from_directory`
//! moves the process working directory while it loads, so two tests loading
//! in parallel would race each other's relative paths.

use lexi_test::{enkyklios, tools};
use lexicon_grammaticae::Lexicon;

fn ask(kb: &mut Option<enkyklios::KnowledgeBase>, q: &str) -> String {
    tools::consult_with_enkyklios(&Lexicon::new(), kb, q)
        .unwrap_or_else(|| panic!("{q:?} got no answer"))
        .answer
}

#[test]
fn questions_reach_the_fact_that_answers_them() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../lexicon_enkyklios/knowledge");
    let mut kb = enkyklios::engine(&root);
    assert!(kb.is_some(), "the shipped knowledge root must load");

    // eat -> diet: the thesaurus noun-form edge. Before it, `eat` reached no
    // predicate at all (diet_item / diet_type are named by the noun).
    let eat = ask(&mut kb, "What does a lion eat?");
    assert!(eat.contains("diet_"), "{eat}");

    // ...and a multi-valued relation reports the WHOLE set. Naming the first
    // solution alone ("diet_item = zebra") tells the model that is all it eats.
    if eat.contains("diet_item") {
        for prey in ["zebra", "wildebeest", "buffalo"] {
            assert!(eat.contains(prey), "{prey} missing from {eat}");
        }
    }
    let habitat = ask(&mut kb, "What is the habitat of a python?");
    for h in ["Savanna", "Grassland"] {
        assert!(habitat.contains(h), "{h} missing from {habitat}");
    }

    // weigh -> mass: anatomy measures organs in grams of MASS, and `weigh` had
    // no route there. Its control, "the weight of a heart", already worked via
    // weight's own synonym set.
    let heart = ask(&mut kb, "How much does a heart weigh?");
    assert!(heart.contains("mass_g = 300"), "{heart}");
    let control = ask(&mut kb, "What is the weight of a heart?");
    assert!(control.contains("mass_g = 300"), "{control}");

    // A single-valued fact is unchanged — no stray list punctuation, and the
    // new edge did not divert `weigh` away from the predicate it already found.
    let lion = ask(&mut kb, "How much does a lion weigh?");
    assert!(lion.ends_with("weight_kg = 190"), "{lion}");
}
