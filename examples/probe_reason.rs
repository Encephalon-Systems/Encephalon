//! Throwaway probe: what does the reasoner get WRONG?
//!
//! Each row pairs a question with the verdict a competent reasoner should give.
//! Control rows (marked ok) pin down behaviour that already works, so a fix
//! that trades one error for another is visible.
use lexicon_grammaticae::concepts::{ConceptGraph, Edge};
use lexicon_grammaticae::reasoning::{Reasoner, Verdict};

fn tag(v: &Verdict) -> &'static str {
    match v {
        Verdict::Yes(_) => "YES",
        Verdict::No(_) => "NO ",
        Verdict::Unknown => "UNK",
    }
}

fn main() {
    let g = ConceptGraph::new();
    let r = Reasoner::new(&g);

    println!("== is_a ==");
    let cases: &[(&str, &str, &str)] = &[
        // Controls: these already hold.
        ("dog", "animal", "YES"),
        ("cat", "mammal", "YES"),
        // Asymmetry: a category is not one of its own kinds.
        ("animal", "dog", "NO "),
        ("vehicle", "car", "NO "),
        // Sibling exclusion.
        ("dog", "cat", "NO "),
        ("dog", "bird", "NO "),
        // Cross-branch exclusion: an organism is not an artifact.
        ("dog", "vehicle", "NO "),
        ("car", "animal", "NO "),
        // Synonym-mediated is_a.
        ("automobile", "vehicle", "YES"),
        ("auto", "vehicle", "YES"),
        // Genuinely unknown.
        ("socrates", "animal", "UNK"),
    ];
    let mut wrong = 0;
    for (a, b, want) in cases {
        let v = r.is_a(a, b);
        let got = tag(&v);
        let mark = if got == *want { "  " } else { wrong += 1; "!!" };
        println!("{mark} is_a({a}, {b}) = {got} want {want}   {}", v.explain());
    }

    println!("\n== has_property ==");
    for (c, p) in [("dog", "warm-blooded"), ("dog", "cold-blooded"), ("automobile", "fast")] {
        let v = r.has_property(c, p);
        println!("   has_property({c}, {p}) = {} {}", tag(&v), v.explain());
    }
    println!("   properties(dog) = {:?}", r.properties("dog").iter().map(|p| (&p.property, &p.from)).collect::<Vec<_>>());
    println!("   properties(cat) = {:?}", r.properties("cat").iter().map(|p| (&p.property, &p.from)).collect::<Vec<_>>());

    println!("\n== part/whole ==");
    for (p, w, want) in [
        ("wheel", "car", "YES"),
        ("wheel", "vehicle", "YES"),
        ("tyre", "vehicle", "YES"),   // tyre → wheel → car → vehicle
        ("wheel", "dog", "NO "),      // only ever part of artifacts
        ("wheel", "house", "UNK"),    // a house IS an artifact: don't guess
        ("engine", "machine", "YES"),
    ] {
        let v = r.part_of(p, w);
        let got = tag(&v);
        let mark = if got == want { "  " } else { "!!" };
        println!("{mark} part_of({p}, {w}) = {got} want {want}   {}", v.explain());
    }

    println!("\n== describe ==");
    for c in ["dog", "car", "penguin", "blorptangle"] {
        println!("   {c}: {:?}", r.describe(c));
    }

    println!("\n== the oldest syllogism ==");
    let mut g3 = ConceptGraph::new();
    g3.learn("socrates", Edge::IsA, "man");
    let r3 = Reasoner::new(&g3);
    println!("   is_a(socrates, man)     = {}", r3.is_a("socrates", "man").explain());
    println!("   is_a(socrates, human)   = {}", r3.is_a("socrates", "human").explain());
    println!("   is_a(socrates, animal)  = {}", r3.is_a("socrates", "animal").explain());
    println!("   has_property(socrates, mortal) = {}", r3.has_property("socrates", "mortal").explain());
    println!("   syllogism(socrates, man, animal) = {}", r3.syllogism("socrates", "man", "animal").explain());

    println!("\n== must stay UNKNOWN (roles are not exclusive) ==");
    for (a, b) in [("actor", "baker"), ("teacher", "doctor"), ("dog", "pet"), ("chicken", "food")] {
        let v = r.is_a(a, b);
        let mark = if v.is_unknown() { "  " } else { "!!" };
        println!("{mark} is_a({a}, {b}) = {} {}", tag(&v), v.explain());
    }

    println!("\n== learned-fact contradiction ==");
    let mut g2 = ConceptGraph::new();
    g2.learn("gizmo", Edge::IsA, "dog");
    let r2 = Reasoner::new(&g2);
    println!("   is_a(gizmo, cat) = {} (want NO)", tag(&r2.is_a("gizmo", "cat")));
    println!("   is_a(gizmo, animal) = {} (want YES)", tag(&r2.is_a("gizmo", "animal")));
    println!("   has_property(gizmo, warm-blooded) = {} (want YES)", tag(&r2.has_property("gizmo", "warm-blooded")));

    println!("\n{wrong} wrong of {} is_a cases", cases.len());
}
