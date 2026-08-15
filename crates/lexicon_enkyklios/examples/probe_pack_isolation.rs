//! Do two packs in one Machine share a namespace?
//!
//! `from_directory` consults each pack under its own module name, which LOOKS
//! like isolation. But the shipped zoology pack's entrypoint pulls its facts in
//! with `use_module/1`, and a caller queries at the top level with a bare goal
//! (`weight_kg(lion, W).`) that names no module at all. So the question this
//! probe answers is not "does Scryer have modules" — it is what a BARE query
//! sees once two packs are loaded, which is the only thing the bridge ever
//! does.
//!
//! Three cases, each with a control:
//!   A. disjoint predicates — can each pack still be reached?
//!   B. a SHARED predicate name with different subjects — do both answer, or
//!      does the second overwrite the first?
//!   C. a shared name reached through the pack's own `use_module/1`, which is
//!      how the real zoology facts arrive.

use lexicon_enkyklios::KnowledgeBase;

fn main() {
    let root = tempfile::tempdir().expect("tempdir");

    // --- Pack one: zoology-shaped, facts in a SEPARATE file it use_modules.
    let zoo = root.path().join("zoology");
    std::fs::create_dir(&zoo).expect("dir");
    std::fs::write(
        zoo.join("main.pl"),
        ":- use_module('facts.pl').\n\
         zoo_only(present).\n",
    )
    .expect("write");
    std::fs::write(
        zoo.join("facts.pl"),
        ":- multifile(common_name/2).\n\
         common_name(lion, 'Lion').\n\
         weight_kg(lion, 190).\n\
         % Shared with pack two, and NEITHER declares it multifile.\n\
         undeclared(lion, mammal).\n",
    )
    .expect("write");

    // --- Pack two: anatomy-shaped. Shares `common_name/2` on purpose.
    let anat = root.path().join("anatomy");
    std::fs::create_dir(&anat).expect("dir");
    std::fs::write(
        anat.join("main.pl"),
        ":- use_module('facts.pl').\n\
         anatomy_only(present).\n",
    )
    .expect("write");
    std::fs::write(
        anat.join("facts.pl"),
        ":- multifile(common_name/2).\n\
         common_name(heart, 'Heart').\n\
         weight_g(heart, 300).\n\
         undeclared(heart, organ).\n",
    )
    .expect("write");

    let mut kb = match KnowledgeBase::from_directory(root.path()) {
        Ok(kb) => kb,
        Err(e) => {
            println!("BOTH PACKS FAILED TO LOAD: {e}");
            return;
        }
    };

    println!("== discovery ==");
    println!("predicates offered: {}", kb.predicates().len());
    for p in kb.predicates() {
        println!("   {}/{}", p.name, p.arity);
    }

    println!("\n== A. disjoint predicates, one per pack ==");
    row(&mut kb, "zoo_only(present).", "pack 1's own predicate");
    row(&mut kb, "anatomy_only(present).", "pack 2's own predicate");

    println!("\n== B. facts arriving through each pack's use_module ==");
    row(&mut kb, "weight_kg(lion, 190).", "pack 1 fact (unique name)");
    row(&mut kb, "weight_g(heart, 300).", "pack 2 fact (unique name)");

    println!("\n== C. the SHARED predicate name ==");
    row(&mut kb, "common_name(lion, 'Lion').", "pack 1's clause");
    row(&mut kb, "common_name(heart, 'Heart').", "pack 2's clause");

    println!("\n-- enumerated --");
    match kb.query_all("common_name(S, N).") {
        Ok(rows) => {
            println!("common_name/2 has {} solution(s):", rows.len());
            for r in &rows {
                let s = r.get("S").map(lexicon_enkyklios::term_to_display).unwrap_or_default();
                let n = r.get("N").map(lexicon_enkyklios::term_to_display).unwrap_or_default();
                println!("   {s} -> {n}");
            }
            println!(
                "\nVERDICT: {}",
                match rows.len() {
                    2 => "BOTH packs' clauses survive — one flat namespace, additive.",
                    1 => "ONE clause survives — the second pack OVERWROTE the first. DATA LOSS.",
                    0 => "NEITHER survives — the shared name is unreachable from a bare query.",
                    _ => "unexpected",
                }
            );
        }
        Err(e) => println!("enumeration failed: {e}"),
    }

    // The control that decides what a NEW pack is obliged to declare. Zoology
    // carries ~300 multifile directives because without them Scryer silently
    // REPLACES a predicate's clauses as each file loads. If that hazard crosses
    // a pack boundary, every shared name in the anatomy pack must be declared
    // multifile too — and any name it shares by accident is data loss.
    println!("\n== D. a shared name NEITHER pack declares multifile ==");
    row(&mut kb, "undeclared(lion, mammal).", "pack 1's clause");
    row(&mut kb, "undeclared(heart, organ).", "pack 2's clause");
    match kb.query_all("undeclared(S, V).") {
        Ok(rows) => {
            println!("undeclared/2 has {} solution(s):", rows.len());
            for r in &rows {
                let s = r.get("S").map(lexicon_enkyklios::term_to_display).unwrap_or_default();
                let v = r.get("V").map(lexicon_enkyklios::term_to_display).unwrap_or_default();
                println!("   {s} -> {v}");
            }
            println!(
                "\nVERDICT: {}",
                match rows.len() {
                    2 => "additive even undeclared — multifile is not load-bearing ACROSS packs.",
                    1 => "OVERWRITTEN. A shared name without multifile silently LOSES a pack's facts.",
                    _ => "unexpected",
                }
            );
        }
        Err(e) => println!("enumeration failed: {e}"),
    }
}

fn row(kb: &mut KnowledgeBase, query: &str, label: &str) {
    let outcome = match kb.query_succeeds(query) {
        Ok(true) => "yes".to_string(),
        Ok(false) => "NO".to_string(),
        Err(e) => format!("ERR {e}"),
    };
    println!("  {outcome:>4}  {query:<34} {label}");
}
