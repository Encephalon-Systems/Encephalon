//! Does lexi_test actually reach Prolog data through Enkyklios?
//! Two halves: DISCOVERY (can it find the pack unaided) and EXTRACTION
//! (does an English question compile to a query that returns a fact).
use lexi_test::enkyklios;
use lexi_test::tools;

fn main() {
    println!("== discovery ==");
    match enkyklios::discover_knowledge_dir() {
        Some(p) => println!("  found: {}", p.display()),
        None => println!("  NONE — lexi_test cannot find the knowledge pack unaided"),
    }

    let zoo = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../lexicon_enkyklios/knowledge/zoology");
    println!("\n== extraction (forced at {}) ==", zoo.display());
    let mut kb = enkyklios::engine(&zoo);
    if kb.is_none() {
        println!("  kb failed to load");
        return;
    }
    let lexicon = lexi_test::engine();

    let questions = [
        "How much does a lion weigh?",
        "What is the weight of a lion?",
        "Is a lion a carnivore?",
        "Is a lion dangerous?",
        "What is the conservation status of a tiger?",
        "What is the lifespan of an elephant?",
        "How fast is a cheetah?",
        "What does a lion eat?",
        "What is the habitat of a python?",
    ];
    let mut hits = 0;
    for q in questions {
        match tools::consult_with_enkyklios(&lexicon, &mut kb, q) {
            Some(c) => {
                let tag = if c.answer.starts_with("Enkyklios") || c.answer.contains(": ") { "" } else { "" };
                println!("  {q:<45} -> [{:?}]{tag} {}", c.kind, c.answer);
                if c.answer.contains(':') { hits += 1; }
            }
            None => println!("  {q:<45} -> (nothing)"),
        }
    }
    println!("\n  {hits}/{} produced an answer of some kind", questions.len());
}
