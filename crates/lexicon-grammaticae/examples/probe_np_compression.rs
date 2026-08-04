//! How much of the pattern set is ENUMERATION rather than grammar?
//!
//! The engine holds 104k patterns, and most of them come from modules written
//! as nested loops over subject × verb × complement tables. That is a flat
//! enumeration of strings: `[Det, NounSg, VerbPast, Det, NounSg]` and
//! `[Det, Adj, NounSg, VerbPast, ProperNoun]` are listed as unrelated facts,
//! when a grammar would say one thing — NP V NP — and describe NP once.
//!
//! This measures the gap. Every maximal noun-phrase run in a pattern is
//! replaced by a single `NP` constituent, and the distinct results are counted.
//! The ratio is how much of the size is the cross product rather than the
//! grammar, and therefore how much `Slot::sub(Category::NounPhrase)` — the
//! composition machinery already in the engine, with the migration still
//! pending — could collapse without losing a single construction.
//!
//! Deleting the enumerations loses coverage; FACTORING them does not. That
//! distinction is the whole point of running this instead of a deletion
//! experiment.
//!
//! `cargo probe probe_np_compression`

use lexicon_grammaticae::lexicon::{Slot, WordType};
use lexicon_grammaticae::{init_patterns, Lexicon};
use std::collections::{HashMap, HashSet};

/// The noun-phrase shapes this engine's pattern modules actually enumerate,
/// longest first so the greedy scan takes the maximal run.
fn np_shapes() -> Vec<Vec<WordType>> {
    use WordType::*;
    let mut v = vec![
        vec![Determiner, Adjective, Adjective, NounSg],
        vec![Determiner, Adjective, Adjective, NounPl],
        vec![Determiner, Number, NounPl],
        vec![Determiner, Adjective, NounSg],
        vec![Determiner, Adjective, NounPl],
        vec![ProperNoun, ProperNoun, ProperNoun],
        vec![Adjective, Adjective, NounPl],
        vec![Determiner, NounSg, NounSg],
        vec![ProperNoun, ProperNoun],
        vec![Determiner, NounSg],
        vec![Determiner, NounPl],
        vec![Adjective, NounSg],
        vec![Adjective, NounPl],
        vec![Number, NounPl],
        vec![ProperNoun],
        vec![PronounSubj],
        vec![PronounObj],
        vec![NounSg],
        vec![NounPl],
    ];
    v.sort_by_key(|s| std::cmp::Reverse(s.len()));
    v
}

/// A pattern's slot sequence with every maximal NP run collapsed to one token.
/// Optional slots and composition slots are left alone — they are already
/// factored, and abstracting them would flatter the result.
fn abstracted(slots: &[Slot], shapes: &[Vec<WordType>]) -> Vec<String> {
    let mut out = Vec::new();
    let mut i = 0;
    'outer: while i < slots.len() {
        if slots[i].optional || slots[i].sub.is_some() {
            out.push(format!("{:?}?", slots[i].word_type));
            i += 1;
            continue;
        }
        for shape in shapes {
            if i + shape.len() > slots.len() {
                continue;
            }
            let fits = shape.iter().enumerate().all(|(k, t)| {
                let s = &slots[i + k];
                !s.optional && s.sub.is_none() && s.word_type == *t
            });
            if fits {
                out.push("NP".to_string());
                i += shape.len();
                continue 'outer;
            }
        }
        out.push(format!("{:?}", slots[i].word_type));
        i += 1;
    }
    out
}

fn main() {
    let mut lexicon = Lexicon::new();
    lexicon.load_all();
    init_patterns(&mut lexicon);
    let shapes = np_shapes();
    let total = lexicon.patterns.len();
    println!("{total} patterns\n");

    // Per module, and overall: how many distinct shapes survive NP abstraction?
    let mut per_module: HashMap<&str, (usize, HashSet<String>)> = HashMap::new();
    let mut overall: HashSet<String> = HashSet::new();
    for p in &lexicon.patterns {
        let key = format!(
            "{}|{:?}",
            abstracted(&p.slots, &shapes).join(" "),
            p.purpose
        );
        overall.insert(key.clone());
        let m = p.name.split('_').next().unwrap_or(&p.name);
        let e = per_module.entry(m).or_insert((0, HashSet::new()));
        e.0 += 1;
        e.1.insert(key);
    }

    let mut rows: Vec<(&str, usize, usize)> = per_module
        .iter()
        .map(|(m, (n, set))| (*m, *n, set.len()))
        .collect();
    rows.sort_by_key(|(_, n, _)| std::cmp::Reverse(*n));

    println!("{:<14} {:>9} {:>9} {:>8}", "module", "patterns", "NP-shapes", "ratio");
    for (m, n, distinct) in rows.iter().take(16) {
        println!("{m:<14} {n:>9} {distinct:>9} {:>7.0}x", *n as f64 / *distinct as f64);
    }

    println!(
        "\noverall: {total} patterns -> {} distinct shapes once noun phrases are \
         ONE constituent ({:.0}x)",
        overall.len(),
        total as f64 / overall.len() as f64
    );
    println!(
        "\nThat factor is what `Slot::sub(Category::NounPhrase)` could collapse\n\
         WITHOUT losing a construction — every one of those shapes is still\n\
         described. Deleting the enumerations, by contrast, was measured at 7\n\
         corpus sentences and 2 pinned tests for a 25% cut."
    );
}
