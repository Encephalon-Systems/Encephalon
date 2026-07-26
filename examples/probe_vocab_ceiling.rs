// Probe: filter a frequency-ordered lemma list down to words the lexicon does
// not already know (directly or morphologically), preserving frequency order.
// This is the harvester for a bulk-vocabulary wave — the candidate list it emits
// is what gets pasted into bulk_vocab::WORDS.
//
//   cargo run --release --example probe_vocab_ceiling -- <lemmas> <out> [count]
//
// IMPORTANT: run it against the lexicon WITHOUT the wave you are building, or
// every candidate comes back "known" and the output is empty. Stash first.
//
// The input must already be filtered to lemmas of >= 4 letters; see the header of
// src/lexicon/bulk_vocab.rs for why both filters matter.
use lexicon_grammaticae::lexicon::{Lexicon, WordType};

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let src_path = &args[1];
    let out_path = &args[2];
    let want: usize = args.get(3).map(|s| s.parse().unwrap()).unwrap_or(30_000);

    let mut lex = Lexicon::new();
    lex.load_all();
    println!("lexicon keys: {}", lex.words.len());

    let src = std::fs::read_to_string(src_path).unwrap();
    let mut unknown: Vec<&str> = Vec::new();
    for w in src.lines().map(str::trim).filter(|w| !w.is_empty()) {
        if lex.get_type_dynamic(w) == WordType::Unknown {
            unknown.push(w);
        }
    }
    println!("candidates: {}, unknown to lexicon: {}", src.lines().count(), unknown.len());
    for (label, i) in [("first", 0usize), ("10k", 10_000), ("20k", 20_000), ("30k", 30_000)] {
        if i + 8 < unknown.len() {
            println!("  @{label}: {:?}", &unknown[i..i + 8]);
        }
    }

    let take = want.min(unknown.len());
    std::fs::write(out_path, unknown[..take].join("\n") + "\n").unwrap();
    println!("wrote {take} words to {out_path}");
}
