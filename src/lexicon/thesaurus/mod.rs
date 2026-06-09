// src/lexicon/thesaurus/mod.rs - Dictionary + thesaurus layer over the lexicon
//
// The lexicon tags words by part of speech for grammar checking. This module
// turns the same word list into a second resource: a dictionary (definitions)
// and a thesaurus (synonyms / antonyms / related words).
//
// Data comes from three places, consolidated by `lookup`:
//   1. The authored datasets in the sibling files (adjectives/verbs/nouns/adverbs)
//      — definition + synonyms + antonyms per sense. This is the bulk of coverage.
//   2. The per-sense data already attached to multi-definition homographs
//      (`multi_def_speech::get_senses`), merged in so homographs like "run" or
//      "light" carry their thesaurus data too.
//   3. The hand-coded `WordNet` relations and the `semantic_fields` grouping,
//      used to fill gaps and to surface loosely-related words.

mod adjectives;
mod verbs;
mod nouns;
mod adverbs;

use std::collections::HashMap;
use once_cell::sync::Lazy;

use super::WordType;
use super::multi_def_speech::{WordSense, get_senses};
use super::semantics::{WordNet, related_words};

/// A consolidated lexical entry: every known sense of a word (each with its part
/// of speech, definition, synonyms and antonyms), plus loosely-related words drawn
/// from the word's semantic field.
#[derive(Debug, Clone)]
pub struct LexicalEntry {
    pub word: String,
    pub senses: Vec<WordSense>,
    pub related: Vec<String>,
}

impl LexicalEntry {
    /// All synonyms across every sense, de-duplicated, original order preserved.
    pub fn synonyms(&self) -> Vec<String> {
        dedup(self.senses.iter().flat_map(|s| s.synonyms.iter().cloned()))
    }

    /// All antonyms across every sense, de-duplicated.
    pub fn antonyms(&self) -> Vec<String> {
        dedup(self.senses.iter().flat_map(|s| s.antonyms.iter().cloned()))
    }

    /// Every available definition paired with the part of speech it belongs to.
    pub fn definitions(&self) -> Vec<(WordType, String)> {
        self.senses
            .iter()
            .filter_map(|s| s.definition.clone().map(|d| (s.part_of_speech.clone(), d)))
            .collect()
    }

    /// True when nothing useful was found (no senses and no related words).
    pub fn is_empty(&self) -> bool {
        self.senses.is_empty() && self.related.is_empty()
    }
}

// ── Authored dataset ────────────────────────────────────────────────────────

/// Build a sense from string slices. Shared by the data files so each entry reads
/// as `adj("definition", &["syn", ...], &["ant", ...])`.
fn sense(part_of_speech: WordType, definition: &str, synonyms: &[&str], antonyms: &[&str]) -> WordSense {
    WordSense {
        part_of_speech,
        synonyms: synonyms.iter().map(|s| s.to_string()).collect(),
        antonyms: antonyms.iter().map(|s| s.to_string()).collect(),
        definition: Some(definition.to_string()),
    }
}

pub(super) fn adj(def: &str, syn: &[&str], ant: &[&str]) -> WordSense {
    sense(WordType::Adjective, def, syn, ant)
}
pub(super) fn verb(def: &str, syn: &[&str], ant: &[&str]) -> WordSense {
    sense(WordType::VerbBase, def, syn, ant)
}
pub(super) fn noun(def: &str, syn: &[&str], ant: &[&str]) -> WordSense {
    sense(WordType::NounSg, def, syn, ant)
}
pub(super) fn adv(def: &str, syn: &[&str], ant: &[&str]) -> WordSense {
    sense(WordType::Adverb, def, syn, ant)
}

/// Authored entries, keyed by word. A word may appear under several senses (e.g.
/// a noun and a verb reading) — they are collected into one `Vec`.
static THESAURUS: Lazy<HashMap<&'static str, Vec<WordSense>>> = Lazy::new(|| {
    let mut map: HashMap<&'static str, Vec<WordSense>> = HashMap::new();
    for (word, sense) in adjectives::entries()
        .into_iter()
        .chain(verbs::entries())
        .chain(nouns::entries())
        .chain(adverbs::entries())
    {
        map.entry(word).or_default().push(sense);
    }
    map
});

static WORDNET: Lazy<WordNet> = Lazy::new(WordNet::new);

// ── Public lookup ───────────────────────────────────────────────────────────

/// Look a word up across every data source, returning a consolidated entry, or
/// `None` if the word is completely unknown to the thesaurus.
pub fn lookup(word: &str) -> Option<LexicalEntry> {
    let key = word.to_lowercase();

    // 1. Authored data is the primary source.
    let mut senses: Vec<WordSense> = THESAURUS
        .get(key.as_str())
        .cloned()
        .unwrap_or_default();

    // 2. Fold in the senses carried by multi-definition homographs.
    for s in get_senses(&key) {
        merge_sense(&mut senses, s);
    }

    // 3. Fill gaps from the hand-coded WordNet relations. These have no part of
    //    speech, so they top up the first sense, or seed one if we have nothing.
    let wn_syn = WORDNET.get_synonyms(&key);
    let wn_ant = WORDNET.get_antonyms(&key);
    if !wn_syn.is_empty() || !wn_ant.is_empty() {
        if let Some(first) = senses.first_mut() {
            extend_dedup(&mut first.synonyms, wn_syn);
            extend_dedup(&mut first.antonyms, wn_ant);
        } else {
            senses.push(WordSense {
                part_of_speech: WordType::Unknown,
                synonyms: wn_syn,
                antonyms: wn_ant,
                definition: None,
            });
        }
    }

    let related = related_words(&key);

    let entry = LexicalEntry { word: key, senses, related };
    if entry.is_empty() { None } else { Some(entry) }
}

/// Synonyms for a word, flattened across senses. Empty when unknown.
pub fn synonyms(word: &str) -> Vec<String> {
    lookup(word).map(|e| e.synonyms()).unwrap_or_default()
}

/// Antonyms for a word, flattened across senses. Empty when unknown.
pub fn antonyms(word: &str) -> Vec<String> {
    lookup(word).map(|e| e.antonyms()).unwrap_or_default()
}

/// Definitions for a word, each tagged with its part of speech.
pub fn define(word: &str) -> Vec<(WordType, String)> {
    lookup(word).map(|e| e.definitions()).unwrap_or_default()
}

// ── Helpers ─────────────────────────────────────────────────────────────────

/// Merge an incoming sense into `senses`: if one with the same part of speech is
/// already present, union its synonyms/antonyms (and fill a missing definition);
/// otherwise append it.
fn merge_sense(senses: &mut Vec<WordSense>, incoming: WordSense) {
    if let Some(existing) = senses
        .iter_mut()
        .find(|s| s.part_of_speech == incoming.part_of_speech)
    {
        extend_dedup(&mut existing.synonyms, incoming.synonyms);
        extend_dedup(&mut existing.antonyms, incoming.antonyms);
        if existing.definition.is_none() {
            existing.definition = incoming.definition;
        }
    } else {
        senses.push(incoming);
    }
}

/// Push every item of `extra` not already in `target` (case-insensitive).
fn extend_dedup(target: &mut Vec<String>, extra: Vec<String>) {
    for item in extra {
        if !target.iter().any(|t| t.eq_ignore_ascii_case(&item)) {
            target.push(item);
        }
    }
}

/// Collect an iterator of strings, dropping case-insensitive duplicates.
fn dedup<I: Iterator<Item = String>>(iter: I) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for item in iter {
        if !out.iter().any(|t| t.eq_ignore_ascii_case(&item)) {
            out.push(item);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn authored_word_has_definition_and_relations() {
        let entry = lookup("happy").expect("happy should be known");
        assert!(!entry.synonyms().is_empty());
        assert!(entry.synonyms().iter().any(|s| s == "joyful"));
        assert!(entry.antonyms().iter().any(|s| s == "sad"));
        assert!(!entry.definitions().is_empty());
    }

    #[test]
    fn lookup_is_case_insensitive() {
        assert!(lookup("Happy").is_some());
        assert!(lookup("HAPPY").is_some());
    }

    #[test]
    fn unknown_word_returns_none() {
        assert!(lookup("zzzqqx").is_none());
    }

    #[test]
    fn synonyms_are_deduplicated() {
        let syns = synonyms("big");
        let mut seen = syns.clone();
        seen.sort();
        seen.dedup();
        assert_eq!(seen.len(), syns.len(), "synonyms should already be unique");
    }

    #[test]
    fn homograph_senses_are_merged() {
        // "light" is a multi-def homograph; it should still resolve to an entry.
        let entry = lookup("light");
        assert!(entry.is_some());
    }

    #[test]
    fn expanded_concrete_nouns_have_entries() {
        // Newly authored everyday nouns resolve with a definition and relations.
        for word in ["table", "river", "computer", "dog"] {
            let entry = lookup(word).unwrap_or_else(|| panic!("{word} should be known"));
            assert!(!entry.definitions().is_empty(), "{word} should have a definition");
        }
        assert!(synonyms("river").iter().any(|s| s == "stream"));
        assert!(antonyms("mountain").iter().any(|s| s == "valley"));
    }
}
