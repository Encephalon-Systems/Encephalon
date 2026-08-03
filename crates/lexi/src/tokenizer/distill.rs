//! Distilling a general tokenizer down to English, and expanding it back out
//! with what English actually needs.
//!
//! # Why both halves
//!
//! Measured on TinyLlama's 32,000-token vocabulary against this project's
//! corpus and its own 123k-word lexicon:
//!
//! * **56.9% of the vocabulary never fires on English.** A fifth of it is
//!   Cyrillic, CJK, Hebrew and Arabic. For an English-only model that is dead
//!   weight in the embedding matrix and the softmax.
//! * **Only 1.6% of lexicon words are a single token**; 42.6% cost three. The
//!   splits ignore morphology because a general BPE learns them statistically:
//!   `nations` becomes `nat`+`ions`, `enslaved` becomes `ens`+`lave`+`d`.
//!
//! So distilling alone would give a smaller tokenizer that is just as bad at
//! English. The expansion is where this project has something no general
//! tokenizer does: a hand-built lexicon that already knows where morpheme
//! boundaries fall, and which forms are irregular and therefore atomic.
//!
//! # Renumbering
//!
//! Ids are reassigned densely from zero, specials first. That is only safe
//! because the output is NOT interchangeable with the source model — it is
//! meant for a model trained against it. [`Tokenizer::is_exact`] becomes true
//! for a distilled tokenizer, because greedy longest-match stops being an
//! approximation of someone else's BPE and becomes the specification of ours.

use std::collections::{HashMap, HashSet};

use super::{Encoding, SpecialTokens, Tokenizer};

/// Knobs, all with defensible defaults.
#[derive(Debug, Clone)]
pub struct DistillOptions {
    /// Rough ceiling on the output vocabulary. The floor (specials, single
    /// characters, morphemes) is always kept, so this bounds the WHOLE-WORD
    /// additions rather than the total exactly.
    pub target_size: usize,
    /// Add English morphemes as tokens.
    pub add_morphemes: bool,
    /// Add whole words, chosen by how many tokens they save.
    pub add_whole_words: bool,
    /// How often a token must fire to survive on merit. 1 keeps anything seen
    /// once, which is filtering rather than distilling: a token that appears
    /// a single time across the whole corpus AND a 221k-form lexicon is
    /// occupying a slot a useful word could have. Raising this is what frees
    /// budget for the expansion. The single-character floor is exempt, so
    /// nothing becomes unencodable however aggressive this gets.
    pub min_occurrences: usize,
}

impl Default for DistillOptions {
    fn default() -> Self {
        // ~20k: English-only needs far less than GPT-2's 50k, and the census
        // says only ~13.8k of the source ever fires here. The headroom is for
        // the whole-word additions.
        Self {
            target_size: 20_000,
            add_morphemes: true,
            add_whole_words: true,
            min_occurrences: 3,
        }
    }
}

/// What the distillation did, so the result can be judged rather than trusted.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DistillReport {
    pub source_size: usize,
    pub survived: usize,
    pub dropped: usize,
    pub morphemes_added: usize,
    pub words_added: usize,
    pub final_size: usize,
    /// Mean tokens per corpus sentence, before and after. The number that says
    /// whether any of this was worth doing.
    pub tokens_per_sentence_before: f64,
    pub tokens_per_sentence_after: f64,
}

impl DistillReport {
    /// Fractional reduction in tokens emitted per sentence. Positive is better.
    pub fn compression_gain(&self) -> f64 {
        if self.tokens_per_sentence_before <= 0.0 {
            return 0.0;
        }
        1.0 - self.tokens_per_sentence_after / self.tokens_per_sentence_before
    }
}

/// English morphemes worth their own token.
///
/// Drawn from what the engine's own rules operate on — the inflections
/// `verbs::rules` and `nouns::rules` generate, and the derivational suffixes
/// that dominate English word formation. A general BPE learns some of these
/// and mangles others; stating them makes the boundary land where the
/// morphology actually is.
pub const SUFFIXES: &[&str] = &[
    // inflectional — the engine generates every one of these dynamically
    "s", "es", "ed", "d", "ing", "er", "est", "en",
    // derivational, commonest first
    "ly", "tion", "sion", "ness", "ment", "able", "ible", "ist", "ism",
    "ity", "ful", "less", "ous", "ive", "al", "ic", "ical", "ate", "ize",
    "ise", "ship", "hood", "dom", "ance", "ence", "ant", "ent", "ary",
    "ory", "age", "ure", "ish", "like", "wise", "ward", "wards",
];

/// Prefixes, same argument.
pub const PREFIXES: &[&str] = &[
    "un", "re", "in", "im", "il", "ir", "dis", "en", "em", "non", "pre",
    "post", "anti", "de", "over", "under", "sub", "super", "inter", "trans",
    "semi", "mis", "mid", "out", "up", "co", "counter", "self",
];

/// Build a distilled, English-tailored tokenizer.
///
/// `sentences` and `words` are the evidence: a token survives if it fires on
/// them. Passing neither keeps only the floor, which is a legitimate way to
/// ask for the smallest possible tokenizer.
pub fn distill(
    source: &Tokenizer,
    sentences: &[String],
    words: &[String],
    opts: &DistillOptions,
) -> (Tokenizer, DistillReport) {
    let mut report = DistillReport { source_size: source.len(), ..Default::default() };

    // ---- 1. what fires, and how often --------------------------------------
    // Counts, not presence: "did this ever appear" and "does this earn a slot"
    // are different questions, and only the second is distillation.
    let mut used: HashMap<u32, usize> = HashMap::new();
    let mut emitted = 0usize;
    for s in sentences {
        let ids = source.encode(s);
        emitted += ids.len();
        for id in ids {
            *used.entry(id).or_default() += 1;
        }
    }
    if !sentences.is_empty() {
        report.tokens_per_sentence_before = emitted as f64 / sentences.len() as f64;
    }
    for w in words {
        for id in source.encode(w) {
            *used.entry(id).or_default() += 1;
        }
    }

    // ---- 2. the floor ------------------------------------------------------
    // Every single character in the source, kept unconditionally. Without this
    // a rare character becomes unencodable and every word containing it turns
    // into UNK — a failure that would only show up in production text.
    let mut keep: HashSet<String> = HashSet::new();
    for (tok, id) in &source.vocab {
        let is_single_char = tok
            .trim_start_matches('\u{2581}')
            .chars()
            .count()
            == 1;
        let earned = used.get(id).copied().unwrap_or(0) >= opts.min_occurrences.max(1);
        if is_single_char || earned {
            keep.insert(tok.clone());
        }
    }
    // Under a word-START convention ("▁"), a single character is only a usable
    // fallback in its MARKED form too — otherwise a dropped word cannot even be
    // spelled out and turns into UNK. The source may not contain "▁a", so
    // synthesize it: renumbering means adding entries costs nothing.
    if let Some(mk) = &source.continuation_prefix {
        if mk == "\u{2581}" {
            let singles: Vec<String> = keep
                .iter()
                .filter(|t| !t.starts_with(mk.as_str()) && t.chars().count() == 1)
                .cloned()
                .collect();
            for c in singles {
                keep.insert(format!("{mk}{c}"));
            }
        }
    }

    // Specials always survive, whether or not they fired.
    for s in [&source.special.bos, &source.special.eos, &source.special.unk, &source.special.pad] {
        if let Some(t) = s {
            keep.insert(t.clone());
        }
    }
    // Counted against the SOURCE vocabulary, not by subtracting sizes: the
    // floor synthesizes marked single characters the source never had, so
    // `keep.len()` can exceed `source.len()` and size arithmetic would report
    // "dropped: 0" while tokens were plainly being dropped.
    report.survived = source.vocab.keys().filter(|t| keep.contains(*t)).count();
    report.dropped = source.len().saturating_sub(report.survived);

    // ---- 3. expand: morphemes ---------------------------------------------
    let marker = source.continuation_prefix.clone();
    if opts.add_morphemes {
        let before = keep.len();
        for m in SUFFIXES {
            keep.insert((*m).to_string());
        }
        for p in PREFIXES {
            // A prefix starts a word, so under the Llama convention it carries
            // the word-start marker; under BERT's it does not.
            match &marker {
                Some(mk) if mk == "\u{2581}" => {
                    keep.insert(format!("{mk}{p}"));
                }
                _ => {
                    keep.insert((*p).to_string());
                }
            }
        }
        report.morphemes_added = keep.len() - before;
    }

    // ---- 4. expand: whole words, by tokens SAVED ---------------------------
    // A word earns its slot by how much it shortens real text: how often it
    // occurs times how many tokens it currently costs. Ranking by frequency
    // alone would buy cheap words that were already one token.
    if opts.add_whole_words {
        let mut freq: HashMap<String, usize> = HashMap::new();
        for s in sentences {
            for w in s.split_whitespace() {
                let w = w.trim_matches(|c: char| !c.is_alphanumeric()).to_lowercase();
                if w.len() > 2 {
                    *freq.entry(w).or_default() += 1;
                }
            }
        }
        // Lexicon words with no corpus occurrence still count once: the
        // tokenizer serves the engine, and a word the engine knows should not
        // be expensive just because this corpus lacked it.
        for w in words {
            freq.entry(w.to_lowercase()).or_insert(1);
        }

        let mut scored: Vec<(usize, String)> = freq
            .into_iter()
            .filter_map(|(w, n)| {
                let cost = source.encode(&w).len();
                (cost > 1).then(|| (n * (cost - 1), w))
            })
            .collect();
        scored.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.cmp(&b.1)));

        let budget = opts.target_size.saturating_sub(keep.len());
        let before = keep.len();
        for (_, w) in scored.into_iter().take(budget) {
            match &marker {
                Some(mk) if mk == "\u{2581}" => {
                    keep.insert(format!("{mk}{w}"));
                }
                _ => {
                    keep.insert(w);
                }
            }
        }
        report.words_added = keep.len() - before;
    }

    // ---- 5. renumber densely, specials first ------------------------------
    let mut ordered: Vec<String> = Vec::with_capacity(keep.len());
    let mut seen: HashSet<&str> = HashSet::new();
    for s in [&source.special.unk, &source.special.bos, &source.special.eos, &source.special.pad] {
        if let Some(t) = s {
            if keep.contains(t) && seen.insert(t.as_str()) {
                ordered.push(t.clone());
            }
        }
    }
    let mut rest: Vec<String> = keep
        .iter()
        .filter(|t| !seen.contains(t.as_str()))
        .cloned()
        .collect();
    // Sorted, so the same inputs always give the same ids — a tokenizer whose
    // numbering shifts between runs cannot be trained against.
    rest.sort();
    ordered.extend(rest);

    let vocab: HashMap<String, u32> = ordered
        .into_iter()
        .enumerate()
        .map(|(i, t)| (t, i as u32))
        .collect();

    let out = Tokenizer {
        vocab,
        merges: Vec::new(),
        special: SpecialTokens { ..source.special.clone() },
        continuation_prefix: marker,
        // Greedy longest-match is now the SPECIFICATION, not an approximation
        // of someone else's BPE: this vocabulary exists to be trained against.
        encoding: Encoding::GreedyLongestMatch,
    };
    report.final_size = out.len();

    if !sentences.is_empty() {
        let after: usize = sentences.iter().map(|s| out.encode(s).len()).sum();
        report.tokens_per_sentence_after = after as f64 / sentences.len() as f64;
    }
    (out, report)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn source() -> Tokenizer {
        // A miniature stand-in with the same SHAPE as the real thing: English
        // pieces, a non-Latin block that English never touches, and specials.
        let mut vocab = HashMap::new();
        let mut id = 0u32;
        for t in [
            "<unk>", "<s>", "</s>", "\u{2581}the", "\u{2581}dog", "\u{2581}walk", "ed", "s",
            "\u{2581}cat", "a", "b", "c", "d", "e", "g", "h", "k", "l", "o", "t", "w",
            "\u{2581}абв", "\u{2581}中文", "\u{2581}שלום",
        ] {
            vocab.insert(t.to_string(), id);
            id += 1;
        }
        Tokenizer {
            vocab,
            merges: vec![],
            special: SpecialTokens {
                unk: Some("<unk>".into()),
                bos: Some("<s>".into()),
                eos: Some("</s>".into()),
                pad: None,
            },
            continuation_prefix: Some("\u{2581}".into()),
            // The fixture stands in for a BORROWED vocabulary, so it declares
            // itself an approximation — which is what distill() then flips.
            encoding: Encoding::ApproximatesBpe,
        }
    }

    fn sentences() -> Vec<String> {
        ["the dog walked", "the cat walks"].iter().map(|s| s.to_string()).collect()
    }

    /// The fixture has two sentences, so a survival threshold of 3 would drop
    /// everything and prove nothing. Threshold behaviour has its own test.
    fn opts() -> DistillOptions {
        DistillOptions { min_occurrences: 1, ..Default::default() }
    }

    #[test]
    fn tokens_english_never_touches_are_dropped() {
        let (out, report) = distill(&source(), &sentences(), &[], &opts());
        for dead in ["\u{2581}абв", "\u{2581}中文", "\u{2581}שלום"] {
            assert!(out.id(dead).is_none(), "{dead} should not survive distillation");
        }
        assert!(report.dropped >= 3, "report must account for the drops: {report:?}");
    }

    #[test]
    fn specials_survive_and_take_the_lowest_ids() {
        let (out, _) = distill(&source(), &sentences(), &[], &opts());
        assert_eq!(out.id("<unk>"), Some(0), "UNK must be id 0 for a model trained on this");
        assert!(out.id("<s>").unwrap() < 4);
        assert!(out.id("</s>").unwrap() < 4);
    }

    #[test]
    fn every_single_character_survives_so_nothing_is_unencodable() {
        let (out, _) = distill(&source(), &[], &[], &opts());
        for ch in ["a", "b", "c", "d", "e"] {
            assert!(out.id(ch).is_some(), "single char {ch:?} must always survive");
        }
    }

    #[test]
    fn morphemes_are_added_and_land_on_boundaries() {
        let (out, report) = distill(&source(), &sentences(), &[], &opts());
        assert!(report.morphemes_added > 0);
        for m in ["ing", "ly", "ness", "tion"] {
            assert!(out.id(m).is_some(), "suffix {m:?} should be a token");
        }
        assert!(out.id("\u{2581}un").is_some(), "prefixes carry the word-start marker");
    }

    #[test]
    fn ids_are_dense_and_deterministic() {
        let (a, _) = distill(&source(), &sentences(), &[], &opts());
        let (b, _) = distill(&source(), &sentences(), &[], &opts());
        assert_eq!(a.vocab, b.vocab, "the same input must give the same ids every time");

        let mut ids: Vec<u32> = a.vocab.values().copied().collect();
        ids.sort_unstable();
        assert_eq!(ids, (0..a.len() as u32).collect::<Vec<_>>(), "ids must be dense from 0");
    }

    #[test]
    fn a_rare_token_does_not_earn_its_slot() {
        // The point of a threshold: appearing once is not evidence. "▁cat"
        // occurs in one sentence, "▁the" in both.
        let strict = DistillOptions { min_occurrences: 2, ..Default::default() };
        let (out, report) = distill(&source(), &sentences(), &[], &strict);
        assert!(out.id("\u{2581}the").is_some(), "a token seen twice survives");
        assert!(out.id("\u{2581}cat").is_none(), "a token seen once does not");
        assert!(report.dropped > 0, "the report must show the drop: {report:?}");
    }

    #[test]
    fn anything_can_still_be_spelled_out_after_an_aggressive_cut() {
        // Whatever the threshold drops, encoding must never fail: the floor
        // keeps single characters in BOTH bare and word-start forms.
        let brutal = DistillOptions {
            min_occurrences: 999,
            add_whole_words: false,
            add_morphemes: false,
            ..Default::default()
        };
        let (out, _) = distill(&source(), &sentences(), &[], &brutal);
        let unk = out.special.unk.as_ref().and_then(|u| out.id(u));
        let ids = out.encode("the dog");
        assert!(!ids.is_empty());
        assert!(
            !ids.iter().any(|i| Some(*i) == unk),
            "every character must remain encodable, got UNK in {ids:?}"
        );
    }

    #[test]
    fn a_distilled_tokenizer_calls_its_encoding_exact() {
        // The source approximates someone else's BPE. Ours IS the spec.
        assert!(!source().is_exact());
        let (out, _) = distill(&source(), &sentences(), &[], &opts());
        assert!(out.is_exact());
    }

    #[test]
    fn the_corpus_still_round_trips_after_distillation() {
        let (out, report) = distill(&source(), &sentences(), &[], &opts());
        for s in sentences() {
            let back = out.decode(&out.encode(&s));
            assert_eq!(back, s, "distillation must not break round-tripping");
        }
        // And it should not have made things WORSE.
        assert!(
            report.tokens_per_sentence_after <= report.tokens_per_sentence_before,
            "compression regressed: {report:?}"
        );
    }
}
