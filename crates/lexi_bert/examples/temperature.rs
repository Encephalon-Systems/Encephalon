// Does temperature change how much TinyLlama makes up?
//
//   cargo run --release -p lexi_bert --example temperature
//
// Two measures, neither needing a human to grade answers:
//
//   CONSISTENCY  ask the same question several times; measure how much the
//                answers agree. A model repeating a fact it holds is
//                consistent; a model inventing one is not. This is the
//                standard self-consistency proxy for confabulation.
//
//   CONTRADICTION  check the reply's factual claims against the engine's
//                taxonomy, which actually knows the answer. "the canine family
//                includes bears" is checkable, and false.
//
// Neither is a complete hallucination metric. Both are objective, and together
// they say whether a lever is worth pulling.

use std::collections::HashSet;

use lexi_bert::tinyllama::TinyLlama;
use lexicon_grammaticae::WordNet;

/// (question, the category it is about) — the category is what lets the
/// taxonomy check the answer.
const QUESTIONS: &[(&str, &str)] = &[
    ("What is a dog?", "canine"),
    ("What is a whale?", "cetacean"),
    ("What kind of animal is a salmon?", "fish"),
];

/// Content words shared between two answers, over the union — a crude but
/// symmetric agreement score.
fn overlap(a: &str, b: &str) -> f64 {
    let words = |s: &str| -> HashSet<String> {
        s.to_lowercase()
            .split_whitespace()
            .map(|w| w.trim_matches(|c: char| !c.is_alphanumeric()).to_string())
            .filter(|w| w.len() > 3)
            .collect()
    };
    let (x, y) = (words(a), words(b));
    if x.is_empty() && y.is_empty() {
        return 1.0;
    }
    let inter = x.intersection(&y).count() as f64;
    let union = x.union(&y).count() as f64;
    if union == 0.0 { 0.0 } else { inter / union }
}

/// Words the reply CLAIMS are in `category`, that the taxonomy says are not.
///
/// The first version of this counted every taxonomy-known word that was not a
/// member — which flagged "animal", "family" and "member" in a reply that was
/// entirely correct, and reported 15 contradictions for a sentence with none.
/// A word is only a claim of membership if the sentence makes it one, so this
/// reads only the LIST after an enumerating phrase ("includes X, Y and Z").
///
/// Unknown words stay unjudged: outside the taxonomy is no opinion, not a lie.
fn contradictions(wn: &WordNet, reply: &str, category: &str) -> Vec<String> {
    const ENUMERATORS: [&str; 4] = ["includes", "including", "such as", "like"];
    let lower = reply.to_lowercase();

    let Some(start) = ENUMERATORS
        .iter()
        .filter_map(|e| lower.find(e).map(|i| i + e.len()))
        .min()
    else {
        return Vec::new(); // no enumeration: no membership claim to check
    };
    // The claim ends at the sentence boundary.
    let span = &lower[start..];
    let span = span.split(['.', ';']).next().unwrap_or(span);

    let mut out = Vec::new();
    for raw in span.split([',', ' ']) {
        let w = raw.trim_matches(|c: char| !c.is_alphanumeric());
        if w.len() < 3 || matches!(w, "and" | "the" | "many" | "more" | "various" | "other") {
            continue;
        }
        // Try the word and a de-pluralised form.
        for cand in [w.to_string(), w.trim_end_matches('s').to_string()] {
            if wn.depth(&cand).is_none() {
                continue; // unjudgeable
            }
            if wn.is_a(&cand, category) {
                break; // the claim is true
            }
            if !out.contains(&cand) {
                out.push(cand);
            }
            break;
        }
    }
    out
}

fn main() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("weights/tinyllama");
    let Ok(model) = TinyLlama::load(&dir) else {
        eprintln!("no TinyLlama weights at {}", dir.display());
        return;
    };
    let wn = WordNet::new();
    const SAMPLES: usize = 3;

    println!("{:<8} {:>12} {:>16}", "temp", "consistency", "contradictions");
    for temp in [0.0f64, 0.3, 0.7] {
        let mut consistency_sum = 0.0;
        let mut consistency_n = 0usize;
        let mut contra_total = 0usize;

        for (q, category) in QUESTIONS {
            let mut replies = Vec::new();
            for s in 0..SAMPLES {
                match model.reply_at(&[], q, "", 1000 + s as u64, temp) {
                    Ok(r) if !r.trim().is_empty() => replies.push(r),
                    _ => {}
                }
            }
            for i in 0..replies.len() {
                for j in (i + 1)..replies.len() {
                    consistency_sum += overlap(&replies[i], &replies[j]);
                    consistency_n += 1;
                }
            }
            for r in &replies {
                contra_total += contradictions(&wn, r, category).len();
            }
        }

        let consistency =
            if consistency_n > 0 { consistency_sum / consistency_n as f64 } else { 0.0 };
        println!("{:<8.1} {:>12.3} {:>16}", temp, consistency, contra_total);
    }

    // Show one answer per temperature so the numbers have a face.
    println!("\n--- \"What is a dog?\" at each temperature ---");
    for temp in [0.0f64, 0.7] {
        if let Ok(r) = model.reply_at(&[], "What is a dog?", "", 7, temp) {
            println!("  {temp:.1}: {r}");
        }
    }
}
