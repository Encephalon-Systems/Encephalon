//! What did the knowledge/interface split actually decide?
//!
//! The filter is only as good as the line it draws, and the line is invisible
//! from a passing test. This prints both sides so it can be READ: every
//! excluded predicate should be something that DOES something, and every
//! zoological fact predicate should have survived.

fn main() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("knowledge");
    let kb = lexicon_enkyklios::init(&root).expect("knowledge pack should load");

    let all = kb.all_predicates();
    let askable = kb.predicates();
    let excluded: Vec<_> = all.iter().filter(|p| !askable.contains(p)).collect();

    println!("{} predicates scanned; {} askable, {} excluded as interface\n",
        all.len(), askable.len(), excluded.len());

    println!("EXCLUDED (must all be things that DO something):");
    for p in &excluded {
        println!("  {}/{}", p.name, p.arity);
    }

    // The pack's zoological core must have survived intact.
    println!("\nSPOT CHECK of knowledge that must remain askable:");
    for want in [
        "animal", "mammal", "carnivore", "herbivore", "warm_blooded",
        "cold_blooded", "weight_kg", "lifespan_years", "diet_type",
        "conservation_status", "is_species", "wild_animal", "speed_kmh",
    ] {
        let kept = askable.iter().any(|p| p.name == want);
        let known = all.iter().any(|p| p.name == want);
        println!(
            "  {want:<22} {}",
            match (known, kept) {
                (true, true) => "kept",
                (true, false) => "*** WRONGLY EXCLUDED ***",
                (false, _) => "(not in this pack)",
            }
        );
    }
}
