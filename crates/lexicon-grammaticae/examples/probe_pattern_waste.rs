//! How much of the pattern set is dead weight?
//!
//! 128k patterns are authored by ~40 modules, most of them nested loops over
//! subject × verb × complement tables, and `add_pattern_with_purpose` PUSHES
//! without checking. Two modules that both need `[Det, NounSg, VerbPast]` both
//! get it. Nothing has ever counted the overlap.
//!
//! This measures three kinds of waste, in increasing order of how hard they are
//! to remove safely:
//!
//!   EXACT      — same slot sequence, same purpose, same category. A matcher
//!                keyed on slots can never reach the second one, so deleting it
//!                is provably free. The only thing lost is the NAME, which
//!                appears in `matched_patterns` diagnostics.
//!   SUBSUMED   — a pattern whose slot sequence is also matched by another
//!                pattern with OPTIONAL slots ("[Conj?, Adv?, S, V]" covers
//!                "[S, V]"). Also provably free, and invisible to a duplicate
//!                check because the slot vectors differ.
//!   UNREACHED  — never the FIRST match for anything the corpus generator or a
//!                real corpus produces. Suggestive, not proof: a pattern can be
//!                the only cover for a shape neither source happens to contain.
//!
//! Only the first two are safe to act on without a corpus measurement, and this
//! probe prints them separately for that reason.
//!
//! `cargo probe probe_pattern_waste`

use lexicon_grammaticae::lexicon::{Category, PatternPurpose, Slot, WordType};
use lexicon_grammaticae::{init_patterns, Lexicon};
use std::collections::HashMap;

/// The identity a matcher actually keys on: what has to be true for a pattern
/// to match a token run. The NAME is not part of it.
type Shape = (Vec<(WordType, bool, Option<Category>)>, PatternPurpose, Option<Category>);

fn shape(slots: &[Slot], purpose: &PatternPurpose, category: &Option<Category>) -> Shape {
    (
        slots
            .iter()
            .map(|s| (s.word_type.clone(), s.optional, s.sub.clone()))
            .collect(),
        purpose.clone(),
        category.clone(),
    )
}

/// Every REQUIRED-slot sequence a pattern can match, by choosing each optional
/// slot in or out. Capped, because a pattern with many optional slots would
/// otherwise explode combinatorially — 2^n with n optionals.
fn expansions(slots: &[Slot], cap: usize) -> Vec<Vec<(WordType, Option<Category>)>> {
    let optional_count = slots.iter().filter(|s| s.optional).count();
    if optional_count > 12 || (1usize << optional_count) > cap {
        return Vec::new();
    }
    let mut out = vec![Vec::new()];
    for s in slots {
        if s.optional {
            let without = out.clone();
            for e in out.iter_mut() {
                e.push((s.word_type.clone(), s.sub.clone()));
            }
            out.extend(without);
        } else {
            for e in out.iter_mut() {
                e.push((s.word_type.clone(), s.sub.clone()));
            }
        }
    }
    out
}

fn main() {
    let mut lexicon = Lexicon::new();
    lexicon.load_all();
    init_patterns(&mut lexicon);
    let patterns = &lexicon.patterns;
    println!("{} patterns loaded\n", patterns.len());

    // ---- EXACT duplicates --------------------------------------------------
    let mut seen: HashMap<Shape, Vec<&str>> = HashMap::new();
    for p in patterns {
        seen.entry(shape(&p.slots, &p.purpose, &p.category))
            .or_default()
            .push(&p.name);
    }
    let dup_groups: Vec<_> = seen.values().filter(|v| v.len() > 1).collect();
    let dup_total: usize = dup_groups.iter().map(|v| v.len() - 1).sum();
    println!("=== EXACT duplicates ===");
    println!(
        "  {} distinct shapes, {} redundant pattern(s) ({:.1}% of the set)",
        seen.len(),
        dup_total,
        100.0 * dup_total as f64 / patterns.len() as f64
    );
    let mut worst: Vec<_> = dup_groups.iter().collect();
    worst.sort_by_key(|v| std::cmp::Reverse(v.len()));
    for names in worst.iter().take(8) {
        println!("  {:>4}x  {}", names.len(), names[..names.len().min(4)].join(", "));
    }

    // ---- SUBSUMED by a pattern with optional slots -------------------------
    //
    // Build the set of required-slot sequences reachable from patterns that
    // HAVE optionals, then ask which fully-required patterns land inside it.
    let mut covered: HashMap<(Vec<(WordType, Option<Category>)>, PatternPurpose), &str> =
        HashMap::new();
    for p in patterns {
        if !p.slots.iter().any(|s| s.optional) {
            continue;
        }
        for e in expansions(&p.slots, 4096) {
            covered.entry((e, p.purpose.clone())).or_insert(&p.name);
        }
    }
    let mut subsumed: Vec<(&str, &str)> = Vec::new();
    for p in patterns {
        if p.slots.iter().any(|s| s.optional) || p.category.is_some() {
            continue;
        }
        let key: Vec<(WordType, Option<Category>)> = p
            .slots
            .iter()
            .map(|s| (s.word_type.clone(), s.sub.clone()))
            .collect();
        if let Some(by) = covered.get(&(key, p.purpose.clone())) {
            if *by != p.name {
                subsumed.push((&p.name, by));
            }
        }
    }
    println!("\n=== SUBSUMED by an optional-slot pattern ===");
    println!(
        "  {} pattern(s) ({:.1}%) are covered by a more general one",
        subsumed.len(),
        100.0 * subsumed.len() as f64 / patterns.len() as f64
    );
    for (p, by) in subsumed.iter().take(8) {
        println!("  {p}  <=  {by}");
    }

    // ---- where the mass is, by module prefix -------------------------------
    println!("\n=== patterns by name prefix (top 20) ===");
    let mut by_prefix: HashMap<&str, usize> = HashMap::new();
    for p in patterns {
        let prefix = p.name.split('_').next().unwrap_or(&p.name);
        *by_prefix.entry(prefix).or_default() += 1;
    }
    let mut rows: Vec<_> = by_prefix.into_iter().collect();
    rows.sort_by_key(|(_, n)| std::cmp::Reverse(*n));
    for (prefix, n) in rows.iter().take(20) {
        println!("  {n:>6}  {prefix}");
    }

    let removable = dup_total + subsumed.len();
    println!(
        "\nprovably removable: {removable} of {} ({:.1}%)",
        patterns.len(),
        100.0 * removable as f64 / patterns.len() as f64
    );
}
