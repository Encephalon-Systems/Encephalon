//! How does Enkyklios handle two packs?
//!
//! The shipped `knowledge/` root holds `anatomy` beside `zoology`. Everything
//! about multi-pack support was written before a second pack existed, so this
//! probe checks the claims rather than trusting them:
//!
//!   1. DISCOVERY  — are both packs found, from the root, with no Rust change?
//!   2. ISOLATION  — do the two share a predicate space, and does that lose
//!                   facts? (See also `probe_pack_isolation.rs`, which answers
//!                   the same question against synthetic packs.)
//!   3. ANSWERING  — can a fact be pulled from EACH pack, from one machine?
//!   4. INTERFACE  — is the second pack's REPL withheld, by a filter that was
//!                   written and tested against the first pack's?
//!   5. MEREOLOGY  — does anatomy's transitive `within/2` terminate and answer?
//!
//! Every section prints a control alongside the case, because most of these
//! can pass for the wrong reason: a filter that withheld everything would pass
//! section 4, and a discovery that found one pack twice would pass section 1.

use lexicon_enkyklios::KnowledgeBase;

fn main() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("knowledge");
    let mut kb = match KnowledgeBase::from_directory(&root) {
        Ok(kb) => kb,
        Err(e) => {
            println!("FAILED TO LOAD {}: {e}", root.display());
            std::process::exit(1);
        }
    };

    let mut failures = 0;

    // ---------------------------------------------------------------
    println!("== 1. DISCOVERY ==");
    println!("root: {}", root.display());
    for pack in kb.packs() {
        println!(
            "  pack {:<12} {:>4} predicates   {}",
            pack.name,
            pack.predicate_count,
            pack.dir.display()
        );
    }
    let pack_names: Vec<&str> = kb.packs().iter().map(|p| p.name.as_str()).collect();
    check(&mut failures, pack_names.len() >= 2, "two or more packs are found");
    check(&mut failures, pack_names.contains(&"anatomy"), "anatomy is one of them");
    check(&mut failures, pack_names.contains(&"zoology"), "zoology is one of them");
    println!("  total askable predicates: {}", kb.predicates().len());

    // ---------------------------------------------------------------
    println!("\n== 2. ISOLATION (shared predicate space) ==");
    let shared = kb.shared_predicates().to_vec();
    if shared.is_empty() {
        println!("  no predicate is defined by more than one pack");
    }
    for s in &shared {
        println!(
            "  {:<20} defined by {:<24} {}",
            format!("{}/{}", s.signature.name, s.signature.arity),
            s.packs.join(" + "),
            if s.guarded { "guarded (multifile on both sides)" } else { "*** UNGUARDED — FACTS LOST ***" }
        );
    }
    let unguarded = kb.unguarded_collisions().len();
    check(
        &mut failures,
        unguarded == 0,
        "no shared predicate is left unguarded (an unguarded one silently discards a pack's clauses)",
    );

    // The shared name is supposed to be ADDITIVE, not merely present. Asking
    // for one clause from each side is what tells those two apart.
    println!("\n  -- common_name/2 is shared on purpose; does it answer for BOTH? --");
    row(&mut kb, &mut failures, "common_name(lion, 'Lion').", true, "zoology's clause");
    row(&mut kb, &mut failures, "common_name(heart, 'Heart').", true, "anatomy's clause");

    // ---------------------------------------------------------------
    println!("\n== 3. ANSWERING, one machine, both domains ==");
    // zoology
    value(&mut kb, &mut failures, "weight_kg(lion, V).", Some("190"), "zoology: lion weight");
    value(&mut kb, &mut failures, "lifespan_years(lion, V).", Some("15"), "zoology: lion lifespan");
    // anatomy
    value(&mut kb, &mut failures, "mass_g(heart, V).", Some("300"), "anatomy: heart mass");
    value(&mut kb, &mut failures, "chamber_count(heart, V).", Some("4"), "anatomy: heart chambers");
    value(&mut kb, &mut failures, "length_cm(femur, V).", Some("48"), "anatomy: femur length");
    value(
        &mut kb,
        &mut failures,
        "primary_function(brain, V).",
        Some("information_processing"),
        "anatomy: brain function",
    );
    value(
        &mut kb,
        &mut failures,
        "innervation(diaphragm, V).",
        Some("phrenic_nerve"),
        "anatomy: diaphragm innervation",
    );
    // The control that proves the two are not one pack wearing two names:
    // a subject from one domain must NOT resolve in the other's predicates.
    row(&mut kb, &mut failures, "mass_g(lion, _).", false, "control: lion has no anatomy mass_g");
    row(&mut kb, &mut failures, "weight_kg(heart, _).", false, "control: heart has no zoology weight");

    // ---------------------------------------------------------------
    println!("\n== 4. INTERFACE FILTER, applied to a pack it never saw ==");
    let askable: Vec<&str> = kb.predicates().iter().map(|p| p.name.as_str()).collect();
    let all: Vec<&str> = kb.all_predicates().iter().map(|p| p.name.as_str()).collect();
    // Both packs ship a REPL of the same shape. The filter reads Prolog's I/O
    // builtins and no domain word, so it should catch the new one unaided.
    for repl in [
        // zoology's front end...
        "handle_command",
        "command_loop",
        "print_list",
        // ...and anatomy's, which is pack-prefixed so the two cannot collide,
        // and which the filter has never been shown.
        "anatomy_handle_command",
        "anatomy_command_loop",
        "anatomy_display_profile",
        "anatomy_list_systems",
    ] {
        let withheld = !askable.contains(&repl);
        check(&mut failures, withheld, &format!("{repl} is withheld as interface"));
        check(
            &mut failures,
            all.contains(&repl),
            &format!("{repl} is still visible for introspection"),
        );
    }
    // ...and the anatomy KNOWLEDGE survives. A filter that ate the facts would
    // pass every assertion above.
    for fact in ["organ", "bone", "muscle", "vital_organ", "mass_g", "part_of", "within"] {
        check(&mut failures, askable.contains(&fact), &format!("{fact} remains askable"));
    }

    // ---------------------------------------------------------------
    println!("\n== 5. MEREOLOGY (the relation zoology does not have) ==");
    // Direct containment, then two levels of it. The transitive rule is the
    // one thing here that could run away; the inference budget would report
    // Budget rather than hanging, so a pass also means it terminates.
    row(&mut kb, &mut failures, "subpart_of(frontal_lobe, cerebrum).", true, "stated directly");
    row(&mut kb, &mut failures, "within(frontal_lobe, cerebrum).", true, "one hop");
    row(&mut kb, &mut failures, "within(frontal_lobe, brain).", true, "TWO hops — no direct fact");
    row(&mut kb, &mut failures, "within(brain, frontal_lobe).", false, "control: not symmetric");
    row(
        &mut kb,
        &mut failures,
        "belongs_to_system(mitral_valve, cardiovascular_system).",
        true,
        "subpart reaches its system",
    );
    row(&mut kb, &mut failures, "within(femur, brain).", false, "control: unrelated structures");

    println!("\n{}", "-".repeat(60));
    if failures == 0 {
        println!("ALL CHECKS PASSED");
    } else {
        println!("{failures} CHECK(S) FAILED");
        std::process::exit(1);
    }
}

fn check(failures: &mut usize, ok: bool, label: &str) {
    if !ok {
        *failures += 1;
    }
    println!("  {}  {label}", if ok { " ok " } else { "FAIL" });
}

/// Assert a goal's success or failure, printing the outcome either way.
fn row(kb: &mut KnowledgeBase, failures: &mut usize, query: &str, want: bool, label: &str) {
    let got = match kb.query_succeeds(query) {
        Ok(v) => v,
        Err(e) => {
            *failures += 1;
            println!("  FAIL  {query:<52} {label}  [error: {e}]");
            return;
        }
    };
    if got != want {
        *failures += 1;
    }
    println!(
        "  {}  {query:<52} {label}",
        if got == want { " ok " } else { "FAIL" }
    );
}

/// Assert a bound value, which is what separates "the predicate exists" from
/// "the pack knows the right thing".
fn value(
    kb: &mut KnowledgeBase,
    failures: &mut usize,
    query: &str,
    want: Option<&str>,
    label: &str,
) {
    let got = kb
        .query_all(query)
        .ok()
        .and_then(|rows| rows.first().and_then(|r| r.get("V")).map(lexicon_enkyklios::term_to_display));
    let ok = got.as_deref() == want;
    if !ok {
        *failures += 1;
    }
    println!(
        "  {}  {:<40} {label:<32} {}",
        if ok { " ok " } else { "FAIL" },
        query,
        match &got {
            Some(v) => format!("= {v}"),
            None => "(no answer)".to_string(),
        }
    );
}
