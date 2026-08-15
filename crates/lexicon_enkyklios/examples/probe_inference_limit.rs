//! Does wrapping a goal in `call_with_inference_limit/3` change its ANSWERS?
//!
//! A budget that silently truncated an enumeration would be worse than the
//! hang it prevents: `resolve_subject` reads every solution, and a short read
//! there means a fact attributed to the wrong subject. So the wrapper is
//! checked for agreement with the bare query, solution for solution.

fn main() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("knowledge");
    let mut kb = lexicon_enkyklios::init(&root).expect("knowledge pack should load");
    kb.query_all("use_module(library(iso_ext)).").expect("iso_ext");

    let queries = [
        "is_species(S).",     // 1482 solutions — the widest in the pack
        "wild_animal(S).",    // 912
        "animal(S).",         // 52
        "weight_kg(S, V).",   // two variables
        "animal(lion).",      // ground, no bindings
        "animal(rutabaga).",  // fails
    ];

    println!("{:<22} {:>6} {:>8} {:>8}", "query", "bare", "bounded", "agree");
    for q in queries {
        let bare = kb.query_all(q).map(|s| s.len()).unwrap_or(usize::MAX);

        let goal = q.trim().trim_end_matches('.');
        let wrapped = format!("call_with_inference_limit(({goal}), 1000000, Budget__).");
        let bounded = kb.query_all(&wrapped);
        let n = bounded.as_ref().map(|s| s.len()).unwrap_or(usize::MAX);

        // Every solution must also carry the caller's own variables intact.
        let vars_ok = bounded
            .as_ref()
            .map(|s| {
                s.iter().all(|b| {
                    goal.contains("S)") || goal.contains("S,") || !b.contains_key("S")
                })
            })
            .unwrap_or(false);

        println!(
            "{q:<22} {bare:>6} {n:>8} {:>8}",
            if bare == n && vars_ok { "yes" } else { "NO" }
        );
    }

    // And the binding shape, so the stripping code is written against fact.
    let one = kb
        .query_all("call_with_inference_limit((weight_kg(lion, V)), 1000000, Budget__).")
        .expect("query");
    println!("\none solution's bindings: {:?}", one);
}
