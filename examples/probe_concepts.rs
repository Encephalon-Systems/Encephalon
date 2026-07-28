//! Throwaway probe: what does the shipped taxonomy actually contain, and do
//! learned edges chain through it?
use lexicon_grammaticae::concepts::{ConceptGraph, Edge};
use lexicon_grammaticae::memory::{Fact, LongTermMemory, Relation};

fn main() {
    let g = ConceptGraph::new();
    for c in ["dog", "car", "wheel", "man", "animal", "vehicle", "bird", "cat"] {
        let n = g.neighbors(c);
        println!("{c:>8}: {} edges  anc={:?}", n.len(), g.ancestors(c));
    }
    println!("\nis_a(dog, animal) = {}", g.is_a("dog", "animal"));
    println!("common_ancestor(dog, cat) = {:?}", g.common_ancestor("dog", "cat"));
    println!("path(wheel, vehicle, 4) = {:?}", g.path("wheel", "vehicle", 4).map(|p| p.explain()));
    println!("path(dog, cat, 4) = {:?}", g.path("dog", "cat", 4).map(|p| p.explain()));

    // Learned edges must chain through the shipped taxonomy.
    let mut mem = LongTermMemory::new();
    mem.remember(Fact::new("socrates", Relation::IsA, "man"));
    let mut g2 = ConceptGraph::new();
    let n = g2.absorb(&mem);
    println!("\nabsorbed {n} learned edges");
    println!("ancestors(socrates) = {:?}", g2.ancestors("socrates"));
    println!("is_a(socrates, animal) = {}", g2.is_a("socrates", "animal"));
    g2.learn("gizmo", Edge::IsA, "dog");
    println!("is_a(gizmo, animal) = {}", g2.is_a("gizmo", "animal"));
    println!("path(gizmo, animal, 5) = {:?}", g2.path("gizmo", "animal", 5).map(|p| p.explain()));
}
