//! Fit Sermo's routing and evidence heads; write experiments/sermo/heads.bin.
//!
//!     cargo run --release -p lexi_test --example sermo_heads
//!
//! Run after every new sermo.bin (the heads read its features). The data are
//! Lingua's own (experiments/lingua/engines.py GROUPS and EXTRA,
//! evidence.py CASES) with the SAME held-out splits, so the scores printed
//! here compare directly with Lingua's: routing 8/8 held and 8/8 additional
//! held, evidence 10/10 held.

use lexi::sermo::heads::{evidence_features, route_features, Heads, ENGINES};

const GROUPS: [&[&str]; 4] = [
    &["summarize the passage", "summarize this story", "give me a summary",
      "what is the main idea", "what is the passage about", "sum up the passage",
      "which sentences mention trees", "show evidence for rain", "what evidence supports the harvest",
      "show me evidence for floods", "which sentences mention the tower",
      "give me a summary of the story", "show evidence for volcanoes"],
    &["why didn't i walk", "why couldn't i play tennis", "what stopped me from running",
      "why did i not visit the shop", "why didn't i do it", "why did i skip the trip",
      "why couldn't i do that", "why didn't i go cycling", "why didn't i ride my bicycle",
      "what stopped me from hiking", "why couldn't i go swimming", "why didn't i do the earlier one"],
    &["resume the question", "resume the definition", "resume my plan", "back to my plan",
      "return to the definition", "continue the question", "resume the plan",
      "what were you asking", "back to the question", "resume my definition",
      "continue my plan", "return to the question"],
    &["hello", "i feel tired", "what is a volcano", "what is two plus two", "what is my name",
      "why is the sky blue", "i like reading", "where are my keys", "what time is it",
      "i read about volcanoes", "who are you", "thanks", "i like swimming", "where is london"],
];

const EXTRA: [&[&str]; 4] = [
    &["please summarize this passage", "show evidence for the river",
      "which sentences mention gold", "what is the main idea of the story",
      "could you please summarize this story", "show evidence for bread"],
    &["why did i miss practice", "why couldn't i leave", "what stopped me from sailing",
      "why didn't i finish the walk", "why did i miss the lesson", "what stopped me from skating"],
    &["please resume my plan", "return to my question", "back to the definition",
      "continue the definition", "please continue the question", "resume my question"],
    &["what is gold", "how old are you", "i like sailing", "why is snow white",
      "how are you today", "what is a river"],
];

const CASES: [(&str, &str, &str, &str); 10] = [
    ("Mira", "carried", "basket", "garden"),
    ("Jon", "opened", "door", "hall"),
    ("Rita", "painted", "wall", "school"),
    ("Tara", "bought", "book", "shop"),
    ("David", "repaired", "boat", "harbor"),
    ("Emma", "washed", "cup", "kitchen"),
    ("Noah", "built", "bridge", "valley"),
    ("Lina", "found", "key", "park"),
    ("Sana", "drew", "picture", "studio"),
    ("Omar", "fixed", "clock", "tower"),
];

fn split<'a>(groups: &[&[&'a str]; 4], held: bool) -> Vec<(&'a str, usize)> {
    groups
        .iter()
        .enumerate()
        .flat_map(|(i, g)| {
            let cut = g.len() - 2;
            let part = if held { &g[cut..] } else { &g[..cut] };
            part.iter().map(move |q| (*q, i))
        })
        .collect()
}

fn main() {
    let model = lexi::sermo::model().expect("experiments/sermo/sermo.bin");
    // Terms: every word of the training prompts, as Lingua's selector used.
    let train: Vec<(&str, usize)> = split(&GROUPS, false).into_iter().chain(split(&EXTRA, false)).collect();
    let mut terms: Vec<String> = Vec::new();
    for (q, _) in &train {
        for w in q.split_whitespace() {
            if !terms.iter().any(|t| t == w) {
                terms.push(w.to_string());
            }
        }
    }
    let features = |q: &str| route_features(model, q, &terms).expect("features");
    let xs: Vec<Vec<f32>> = train.iter().map(|(q, _)| features(q)).collect();
    let dim = xs[0].len();
    // Multinomial logistic regression, full batch, L2.
    let mut w = vec![0f32; dim * 4];
    for _ in 0..3000 {
        let mut grad = vec![0f32; dim * 4];
        for (x, (_, y)) in xs.iter().zip(&train) {
            let mut s = [0f32; 4];
            for (xi, row) in x.iter().zip(w.chunks_exact(4)) {
                for (sk, wk) in s.iter_mut().zip(row) {
                    *sk += xi * wk;
                }
            }
            let max = s.iter().copied().fold(f32::NEG_INFINITY, f32::max);
            let z: f32 = s.iter().map(|v| (v - max).exp()).sum();
            for k in 0..4 {
                let p = (s[k] - max).exp() / z - f32::from(k == *y);
                for (i, xi) in x.iter().enumerate() {
                    grad[i * 4 + k] += p * xi;
                }
            }
        }
        for (wi, g) in w.iter_mut().zip(&grad) {
            *wi -= 0.05 * (g / xs.len() as f32 + 0.01 * *wi);
        }
    }
    let score = |set: &[(&str, usize)]| {
        set.iter()
            .filter(|(q, y)| {
                let x = features(q);
                let mut s = [0f32; 4];
                for (xi, row) in x.iter().zip(w.chunks_exact(4)) {
                    for (sk, wk) in s.iter_mut().zip(row) {
                        *sk += xi * wk;
                    }
                }
                let best = (0..4).max_by(|&a, &b| s[a].total_cmp(&s[b])).unwrap();
                if best != *y {
                    println!("  miss: {q:?} -> {} (want {})", ENGINES[best], ENGINES[*y]);
                }
                best == *y
            })
            .count()
    };
    let (held, extra) = (split(&GROUPS, true), split(&EXTRA, true));
    println!("routing: train {}/{}, held {}/{}, additional held {}/{}", score(&train), train.len(), score(&held), held.len(), score(&extra), extra.len());

    // Evidence: pairwise logistic, a supporting sentence over five alterations.
    let pairs = |cases: &[(&str, &str, &str, &str)]| -> Vec<Vec<f32>> {
        let mut out = Vec::new();
        for (actor, verb, obj, place) in cases {
            let q = format!("{actor} {verb} what?");
            let pos = format!("{actor} {verb} the {obj} in the {place}.");
            for neg in [
                format!("The {obj} {verb} {actor}."),
                format!("Someone {verb} the {obj}."),
                format!("{actor} saw the {obj}."),
                format!("{actor} {verb} the box."),
                format!("{actor} never {verb} the {obj}."),
            ] {
                let (a, b) = (evidence_features(model, &q, obj, &pos), evidence_features(model, &q, obj, &neg));
                out.push(a.iter().zip(&b).map(|(x, y)| x - y).collect());
            }
        }
        out
    };
    let (tx, hx) = (pairs(&CASES[..8]), pairs(&CASES[8..]));
    let mut head = vec![0f32; tx[0].len()];
    for _ in 0..600 {
        let mut g = vec![0f32; head.len()];
        for x in &tx {
            let m: f32 = x.iter().zip(&head).map(|(a, b)| a * b).sum();
            let p = 1.0 / (1.0 + m.exp());
            for (gi, xi) in g.iter_mut().zip(x) {
                *gi += p * xi;
            }
        }
        for (h, gi) in head.iter_mut().zip(&g) {
            *h += 0.3 * (gi / tx.len() as f32 - 0.003 * *h);
        }
    }
    let wins = |xs: &[Vec<f32>]| xs.iter().filter(|x| x.iter().zip(&head).map(|(a, b)| a * b).sum::<f32>() > 0.0).count();
    println!("evidence: train {}/{}, held {}/{}", wins(&tx), tx.len(), wins(&hx), hx.len());

    let heads = Heads { terms, route: w, evidence: head };
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../experiments/sermo/heads.bin");
    std::fs::write(path, heads.to_bytes()).expect("write heads.bin");
    println!("wrote {path} ({} bytes)", heads.to_bytes().len());
}
