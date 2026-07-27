// Probe: how far does the bare-object-NP gap reach?
//
// "They saw very big dogs." rejects, while "They saw big dogs." and "They saw
// the very big dogs." both pass — so a DETERMINER-less object NP loses its
// premodifier coverage. This maps the gap across the grid that matters: which
// premodifier shapes work bare, which only work with a determiner, and whether
// the same hole exists in SUBJECT position.
//
// Printing a grid rather than a verdict list, because the useful output here is
// the shape of the hole, not a pass/fail count.

use lexicon_grammaticae::{init_patterns, Lexicon, Validator};

fn main() {
    let mut lexicon = Lexicon::new();
    lexicon.load_all();
    init_patterns(&mut lexicon);
    let v = Validator::new(&lexicon);

    let mark = |s: &str| if v.is_valid(s) { "ok  " } else { "FAIL" };

    // NOTE every object row uses the SAME verb ("saw"). An earlier version mixed
    // "read" into the participle rows, and since "read" tags VerbPl while "saw"
    // tags VerbPast, those rows were failing for an unrelated reason (a missing
    // present-plural transitive frame) and the grid blamed the participle.
    println!("=== OBJECT position: bare vs determined, by premodifier shape ===");
    let obj_shapes: &[(&str, &str, &str)] = &[
        // (label, bare object, determined object)
        ("plain          ", "They saw dogs.", "They saw the dogs."),
        ("adj            ", "They saw big dogs.", "They saw the big dogs."),
        ("adv+adj        ", "They saw very big dogs.", "They saw the very big dogs."),
        ("adj+adj        ", "They saw big red dogs.", "They saw the big red dogs."),
        ("participle     ", "They saw written books.", "They saw the written books."),
        ("adv+participle ", "They saw carefully written books.", "They saw the carefully written books."),
        ("number+adj     ", "They saw three big dogs.", "They saw the three big dogs."),
        ("sg mass        ", "They ate fresh bread.", "They ate the fresh bread."),
        ("sg mass adv+adj", "They ate very fresh bread.", "They ate the very fresh bread."),
    ];
    println!("   {:<16} {:<6} {:<6}", "shape", "bare", "det");
    for (label, bare, det) in obj_shapes {
        println!("   {label} {:<6} {:<6}   {bare:?}", mark(bare), mark(det));
    }

    println!("\n=== SUBJECT position: same grid ===");
    let subj_shapes: &[(&str, &str, &str)] = &[
        ("plain          ", "Dogs barked.", "The dogs barked."),
        ("adj            ", "Big dogs barked.", "The big dogs barked."),
        ("adv+adj        ", "Very big dogs barked.", "The very big dogs barked."),
        ("adj+adj        ", "Big red dogs barked.", "The big red dogs barked."),
        ("adv+participle ", "Carefully written books sold.", "The carefully written books sold."),
    ];
    println!("   {:<16} {:<6} {:<6}", "shape", "bare", "det");
    for (label, bare, det) in subj_shapes {
        println!("   {label} {:<6} {:<6}   {bare:?}", mark(bare), mark(det));
    }

    println!("\n=== tags for the failing object cases ===");
    for s in [
        "They saw very big dogs.",
        "They saw carefully written books.",
        "They saw big red dogs.",
        "They ate very fresh bread.",
    ] {
        println!("   {:<44} {:?}", s, v.validate(s).tags);
    }
}
