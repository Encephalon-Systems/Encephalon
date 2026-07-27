// Probe: which adverbs actually premodify an adjective in the real corpus?
//
// "My editor is gently bad" is over-accepted, and the tempting rule is "only
// degree adverbs may premodify a predicate adjective". Before writing that rule,
// measure it: manner.rs mixes true manner adverbs ("gently", "savagely") with
// VIEWPOINT adverbs ("politically", "morally", "economically") that premodify
// adjectives perfectly well. If the corpus is full of the latter, the rule as
// stated would cost real recall.
//
// Reports every Adverb+Adjective bigram in the corpus, bucketed by the adverb's
// registered category, so the cost of any candidate rule is countable up front.

#[path = "../src/markdown/mod.rs"]
#[allow(dead_code)]
mod markdown;

use std::collections::BTreeMap;
use std::path::Path;

use lexicon_grammaticae::lexicon::adverbs::category::{self, AdvCategory};
use lexicon_grammaticae::lexicon::{caps_mask, CapsHintGuard, Lexicon, WordType};
use lexicon_grammaticae::patterns::init_patterns;
use lexicon_grammaticae::utils::{expand_contractions, split_words};

fn resolve_like_validator(lex: &Lexicon, sentence: &str) -> (Vec<String>, Vec<WordType>) {
    let words = expand_contractions(split_words(&sentence.to_lowercase()));
    let _caps = CapsHintGuard::install(caps_mask(sentence));
    let tags = lex.resolve_sentence(&words);
    (words, tags)
}

fn label(c: AdvCategory) -> String {
    if c.is_empty() {
        return "UNTAGGED".into();
    }
    let mut parts = Vec::new();
    for (bit, name) in [
        (AdvCategory::MANNER, "manner"),
        (AdvCategory::TIME, "time"),
        (AdvCategory::PLACE, "place"),
        (AdvCategory::DEGREE, "degree"),
        (AdvCategory::FREQUENCY, "freq"),
        (AdvCategory::CONNECTIVE, "conn"),
        (AdvCategory::AFFIRMATION, "affirm"),
    ] {
        if c.has(bit) {
            parts.push(name);
        }
    }
    parts.join("+")
}

fn main() {
    let path = std::env::args().nth(1).unwrap_or_else(|| "history_files".into());

    let mut lex = Lexicon::new();
    lex.load_all();
    init_patterns(&mut lex);
    println!("registry holds {} categorised adverbs\n", category::tagged_count());

    let mut files = markdown::read_dir(Path::new(&path)).expect("read corpus");
    files.sort_by(|a, b| a.0.cmp(&b.0));

    // adverb -> (count, one example sentence)
    let mut premod: BTreeMap<String, (usize, String)> = BTreeMap::new();
    // adverbs sitting immediately after a copula + nominal predicate
    let mut post_np: BTreeMap<String, (usize, String)> = BTreeMap::new();

    for (_p, doc) in &files {
        for s in &doc.sentences {
            let (words, tags) = resolve_like_validator(&lex, s);
            for i in 0..tags.len() {
                if !matches!(tags[i], WordType::Adverb) {
                    continue;
                }
                // Adverb + Adjective bigram.
                if matches!(tags.get(i + 1), Some(WordType::Adjective)) {
                    let e = premod.entry(words[i].clone()).or_insert((0, s.clone()));
                    e.0 += 1;
                }
                // VerbBe ... Noun + Adverb (adverb trailing a nominal predicate).
                if i >= 2
                    && matches!(tags[i - 1], WordType::NounSg | WordType::NounPl)
                    && tags[..i]
                        .iter()
                        .any(|t| matches!(t, WordType::VerbBe))
                {
                    let e = post_np.entry(words[i].clone()).or_insert((0, s.clone()));
                    e.0 += 1;
                }
            }
        }
    }

    let mut by_cat: BTreeMap<String, Vec<(String, usize)>> = BTreeMap::new();
    for (w, (n, _)) in &premod {
        by_cat
            .entry(label(category::category_of(w)))
            .or_default()
            .push((w.clone(), *n));
    }

    println!("=== ADVERB + ADJECTIVE bigrams, by adverb category ===");
    for (cat, mut ws) in by_cat {
        ws.sort_by(|a, b| b.1.cmp(&a.1));
        let total: usize = ws.iter().map(|(_, n)| n).sum();
        println!("\n-- {cat}: {} distinct, {total} occurrences", ws.len());
        for chunk in ws.chunks(6) {
            let line: Vec<String> =
                chunk.iter().map(|(w, n)| format!("{w}({n})")).collect();
            println!("     {}", line.join("  "));
        }
    }

    println!("\n=== would-be REJECTS under 'manner-only cannot premodify adjective' ===");
    let mut cost = 0;
    for (w, (n, ex)) in &premod {
        if category::is_manner_only(w) {
            cost += n;
            println!("  {w} x{n}   e.g. {ex:?}");
        }
    }
    println!("  => {cost} corpus occurrences would be affected");

    println!("\n=== manner adverbs trailing a nominal predicate ===");
    let mut cost2 = 0;
    for (w, (n, ex)) in &post_np {
        if category::is_manner_only(w) {
            cost2 += n;
            println!("  {w} x{n}   e.g. {ex:?}");
        }
    }
    println!("  => {cost2} corpus occurrences would be affected");
}
