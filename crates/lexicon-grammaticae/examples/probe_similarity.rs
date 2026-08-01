// Probe: graded taxonomic similarity — "a puppy is closer to a dog than to a whale".
//
// The engine's verdicts were three-valued (yes / no / unknown). This measures
// the DEGREE of relatedness instead, over the same taxonomy, so it can rank
// rather than only classify.
//
// Each row is a TRIPLE (target, near, far): an ordering the metric must
// reproduce. A triple is the right shape because absolute scores are hard to
// argue about, while "puppy is nearer dog than whale" is not.
//
// Ties are reported separately and are the interesting failures: they almost
// always mean the taxonomy is FLAT at that point, not that the concepts are
// equally alike. Every mammal is a direct child of "mammal", so dog/wolf and
// dog/whale are indistinguishable until an intermediate level exists.

use lexicon_grammaticae::WordNet;

/// (target, expected-nearer, expected-further)
const TRIPLES: &[(&str, &str, &str)] = &[
    // The motivating case.
    ("puppy", "dog", "whale"),
    ("kitten", "cat", "salmon"),
    // Across branches of the animal kingdom — these work on today's shape.
    ("dog", "cat", "salmon"),
    ("dog", "cat", "eagle"),
    ("eagle", "sparrow", "dog"),
    ("salmon", "shark", "dog"),
    ("dog", "whale", "oak"),
    // Artifacts vs organisms.
    ("car", "truck", "dog"),
    ("car", "bicycle", "hammer"),
    ("rose", "oak", "car"),
    ("rose", "flower", "hammer"),
    // Within mammals — the flatness cases.
    ("dog", "wolf", "whale"),
    ("cow", "horse", "tiger"),
];

fn main() {
    let wn = WordNet::new();

    let mut right = 0;
    let mut wrong = 0;
    let mut ties = Vec::new();
    let mut missing = Vec::new();

    println!("=== triples: is `near` really nearer to `target` than `far`? ===");
    for (target, near, far) in TRIPLES {
        let sn = wn.similarity(target, near);
        let sf = wn.similarity(target, far);
        let (Some((sn, lca_n)), Some((sf, lca_f))) = (sn, sf) else {
            missing.push((*target, *near, *far));
            println!("  ??  {target:<8} {near:<8} {far:<8}  (not in the taxonomy)");
            continue;
        };
        let verdict = if (sn - sf).abs() < 1e-9 {
            ties.push((*target, *near, *far, lca_n.clone().unwrap_or_else(|| "-".into())));
            "TIE "
        } else if sn > sf {
            right += 1;
            "ok  "
        } else {
            wrong += 1;
            "WRONG"
        };
        println!(
            "  {verdict} {target:<8} {near:<8} {sn:.3} (via {:<10})   {far:<8} {sf:.3} (via {})",
            lca_n.clone().unwrap_or_else(|| "-".into()),
            lca_f.clone().unwrap_or_else(|| "-".into())
        );
    }

    println!("\n=== summary ===");
    println!("  {right} correct, {wrong} wrong, {} tied, {} unjudgeable", ties.len(), missing.len());

    if !missing.is_empty() {
        println!("\n  NOT IN THE TAXONOMY — no metric can rank these:");
        for (t, n, f) in &missing {
            for w in [t, n, f] {
                if wn.depth(w).is_none() {
                    println!("    {w}");
                }
            }
        }
    }
    if !ties.is_empty() {
        println!("\n  TIED — the taxonomy is flat here; both share the same ancestor:");
        for (t, n, f, lca) in &ties {
            println!("    {t} / {n} vs {f}   both via {lca}");
        }
    }

    println!("\n=== depths (a flat branch shows up as everything at one depth) ===");
    for w in ["organism", "animal", "vertebrate", "mammal", "bird", "fish",
              "dog", "whale", "eagle", "salmon", "artifact", "vehicle", "car"] {
        match wn.depth(w) {
            Some(d) => println!("  {w:<12} {d}"),
            None => println!("  {w:<12} (absent)"),
        }
    }
}
