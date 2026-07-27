// Probe: which candidate STATIVE verbs actually appear in the progressive in
// real prose?
//
// English blocks the progressive for stative verbs — *"He is knowing the
// answer", *"She is owning a car" — but the class is riddled with verbs that
// have a second, DYNAMIC sense where the progressive is perfectly fine:
//
//   "I'm having lunch"        (have = experience, not possess)
//   "I'm seeing her"          (see = meet)
//   "I'm tasting the soup"    (taste = sample actively)
//   "I'm thinking about it"   (think = consider)
//   "she's appearing on stage"(appear = perform)
//   "he's weighing the options"
//
// A tier that includes those is worse than no tier. This sweep counts every
// "be + <candidate>ing" in the corpus so the cost of each candidate is known
// before the check is written — same method that kept the manner-adverb rule at
// zero corpus cost.

#[path = "../src/markdown/mod.rs"]
#[allow(dead_code)]
mod markdown;

use std::collections::BTreeMap;
use std::path::Path;

use lexicon_grammaticae::lexicon::{caps_mask, CapsHintGuard, Lexicon, WordType};
use lexicon_grammaticae::patterns::init_patterns;
use lexicon_grammaticae::utils::{expand_contractions, split_words};

/// (verb base, tier) — tier "core" is the low-risk set, "risky" the ones with a
/// well-known dynamic sense that this probe is meant to price.
const CANDIDATES: &[(&str, &str)] = &[
    ("know", "core"), ("believe", "core"), ("understand", "core"),
    ("own", "core"), ("possess", "core"), ("belong", "core"),
    ("consist", "core"), ("contain", "core"), ("resemble", "core"),
    ("deserve", "core"), ("comprise", "core"), ("entail", "core"),
    ("prefer", "core"), ("love", "risky"), ("hate", "risky"),
    ("like", "risky"), ("want", "risky"), ("need", "risky"),
    ("have", "risky"), ("see", "risky"), ("think", "risky"),
    ("feel", "risky"), ("taste", "risky"), ("smell", "risky"),
    ("appear", "risky"), ("look", "risky"), ("weigh", "risky"),
    ("seem", "risky"), ("matter", "risky"), ("remember", "risky"),
    ("forget", "risky"), ("realize", "risky"), ("doubt", "risky"),
    ("suppose", "risky"), ("recognize", "risky"), ("mean", "risky"),
];

fn ing_of(base: &str) -> String {
    if let Some(stem) = base.strip_suffix('e') {
        if !base.ends_with("ee") {
            return format!("{stem}ing");
        }
    }
    format!("{base}ing")
}

fn resolve_like_validator(lex: &Lexicon, sentence: &str) -> (Vec<String>, Vec<WordType>) {
    let words = expand_contractions(split_words(&sentence.to_lowercase()));
    let _caps = CapsHintGuard::install(caps_mask(sentence));
    let tags = lex.resolve_sentence(&words);
    (words, tags)
}

fn main() {
    let path = std::env::args().nth(1).unwrap_or_else(|| "history_files".into());

    let mut lex = Lexicon::new();
    lex.load_all();
    init_patterns(&mut lex);

    let mut files = markdown::read_dir(Path::new(&path)).expect("read corpus");
    files.sort_by(|a, b| a.0.cmp(&b.0));

    let forms: Vec<(String, &str, &str)> = CANDIDATES
        .iter()
        .map(|(b, t)| (ing_of(b), *b, *t))
        .collect();

    // base -> (count, example)
    let mut hits: BTreeMap<&str, (usize, String)> = BTreeMap::new();

    for (_p, doc) in &files {
        for s in &doc.sentences {
            let (words, tags) = resolve_like_validator(&lex, s);
            for i in 1..words.len() {
                // Only a genuine progressive: a be-form (possibly with an adverb
                // between) immediately governing the -ing form.
                let mut k = i;
                while k > 0 && matches!(tags[k - 1], WordType::Adverb) {
                    k -= 1;
                }
                if k == 0 {
                    continue;
                }
                let prev = words[k - 1].as_str();
                let is_be = matches!(
                    prev,
                    "is" | "am" | "are" | "was" | "were" | "be" | "been" | "being"
                );
                if !is_be {
                    continue;
                }
                if let Some((_, base, _)) = forms.iter().find(|(f, _, _)| *f == words[i]) {
                    let e = hits.entry(base).or_insert((0, s.clone()));
                    e.0 += 1;
                }
            }
        }
    }

    println!("=== corpus progressives of candidate stative verbs ===\n");
    for tier in ["core", "risky"] {
        println!("-- {tier} tier --");
        let mut any = false;
        for (_, base, t) in &forms {
            if *t != tier {
                continue;
            }
            if let Some((n, ex)) = hits.get(base) {
                any = true;
                println!("   {base:<12} x{n}   e.g. {ex:?}");
            }
        }
        if !any {
            println!("   (no corpus progressives at all)");
        }
        println!();
    }
}
