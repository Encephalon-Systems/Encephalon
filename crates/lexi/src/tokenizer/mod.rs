//! A RON-backed tokenizer for Lexi.
//!
//! A clone of a HuggingFace tokenizer's DATA, in Rusty Object Notation, so
//! Lexi can tokenize without the `tokenizers` crate — which pulls in an ML
//! toolchain that has no business in the agent. `lexi_bert` owns that
//! dependency and converts; this side only ever reads.
//!
//! Why RON rather than reusing tokenizer.json: the format is the point. RON is
//! the workspace's own idiom, it round-trips through serde with the types
//! below, and — unlike a 1.8MB JSON blob with a schema that varies by model
//! family — what Lexi loads is exactly the three things a BPE tokenizer needs
//! and nothing it does not.
//!
//! # Status
//!
//! The data model, the loader and the decoder are complete and tested.
//! `encode` implements greedy longest-match over the vocabulary, which is
//! correct for WordPiece-style vocabularies and an APPROXIMATION for
//! merge-ranked BPE — it can differ from the reference tokenizer on rare
//! words. [`Tokenizer::merges`] is carried in the file for that reason, so a
//! rank-driven encoder can be added without regenerating anything. Callers
//! that need byte-exact parity with a specific model must not use this yet;
//! see [`Tokenizer::is_exact`].

pub mod distill;
mod ron_io;

pub use distill::{distill, DistillOptions, DistillReport};
pub use ron_io::{load, save, TokenizerError};

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

/// How `encode` is defined for a given vocabulary.
///
/// The distinction is not cosmetic. Greedy longest-match over a vocabulary
/// BORROWED from another model approximates that model's BPE and will differ
/// on rare words — so a caller needing parity must be warned. Over a
/// vocabulary built FOR greedy longest-match it is not an approximation of
/// anything; it is the definition, and `is_exact` can say so honestly.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Encoding {
    /// Longest vocabulary entry wins. Exact by construction — this IS the
    /// specification for tokenizers produced by [`distill`].
    GreedyLongestMatch,
    /// The vocabulary came from a merge-ranked BPE model and this tokenizer
    /// only approximates it.
    #[default]
    ApproximatesBpe,
}

/// The special tokens a model needs named rather than guessed at.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SpecialTokens {
    pub bos: Option<String>,
    pub eos: Option<String>,
    pub unk: Option<String>,
    pub pad: Option<String>,
}

/// A tokenizer's data, and nothing else.
///
/// Deliberately not a strategy object: no normalizer chain, no post-processor
/// graph. Those are where tokenizer.json's complexity lives, and reproducing
/// them badly would be worse than not reproducing them at all.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Tokenizer {
    /// token -> id.
    pub vocab: HashMap<String, u32>,
    /// Ordered BPE merge rules, most-preferred first. Empty for a pure
    /// WordPiece vocabulary.
    pub merges: Vec<(String, String)>,
    pub special: SpecialTokens,
    /// The marker a sub-word carries, e.g. "##" (BERT) or "\u{2581}" (Llama).
    /// Stored rather than inferred, because inferring it wrong silently
    /// corrupts every decode.
    pub continuation_prefix: Option<String>,
    /// What `encode` means here. Defaults to [`Encoding::ApproximatesBpe`], so
    /// a tokenizer converted from someone else's model is honest about itself
    /// without the converter having to remember to say so.
    #[serde(default)]
    pub encoding: Encoding,
}

impl Tokenizer {
    pub fn len(&self) -> usize {
        self.vocab.len()
    }

    pub fn is_empty(&self) -> bool {
        self.vocab.is_empty()
    }

    /// Whether `encode` is exact for THIS vocabulary.
    ///
    /// True once the vocabulary was built for greedy longest-match (see
    /// [`distill`]); false while it merely borrows another model's BPE
    /// vocabulary and approximates its merges. A method rather than a doc
    /// comment so callers can assert on it.
    pub fn is_exact(&self) -> bool {
        matches!(self.encoding, Encoding::GreedyLongestMatch)
    }

    pub fn id(&self, token: &str) -> Option<u32> {
        self.vocab.get(token).copied()
    }

    /// id -> token. Linear; fine for the decode sizes Lexi deals in, and
    /// avoids carrying a second index that could fall out of step with the
    /// first.
    pub fn token(&self, id: u32) -> Option<&str> {
        self.vocab
            .iter()
            .find(|(_, v)| **v == id)
            .map(|(k, _)| k.as_str())
    }

    /// Greedy longest-match encode. See the module note on exactness.
    pub fn encode(&self, text: &str) -> Vec<u32> {
        let mut out = Vec::new();
        for word in text.split_whitespace() {
            // EVERY word start carries the marker under the Llama convention,
            // including the first. Exempting the first was a bug with a
            // measurable cost: a leading word could never match a "▁"-prefixed
            // entry, so "nations" fell back to "nat"+"ions" even with "▁nations"
            // in the vocabulary — which made whole-word additions look useless.
            let mut rest = match &self.continuation_prefix {
                Some(p) if p == "\u{2581}" => format!("{p}{word}"),
                _ => word.to_string(),
            };
            let mut first_piece = true;
            while !rest.is_empty() {
                let mut taken = None;
                for end in (1..=rest.len()).rev() {
                    if !rest.is_char_boundary(end) {
                        continue;
                    }
                    let candidate = if first_piece {
                        rest[..end].to_string()
                    } else {
                        match &self.continuation_prefix {
                            Some(p) if p != "\u{2581}" => format!("{p}{}", &rest[..end]),
                            _ => rest[..end].to_string(),
                        }
                    };
                    if let Some(id) = self.id(&candidate) {
                        taken = Some((id, end));
                        break;
                    }
                }
                match taken {
                    Some((id, end)) => {
                        out.push(id);
                        rest = rest[end..].to_string();
                        first_piece = false;
                    }
                    None => {
                        // Nothing matched: emit UNK and drop one character, so
                        // an unknown word cannot loop forever.
                        if let Some(unk) = self.special.unk.as_ref().and_then(|u| self.id(u)) {
                            out.push(unk);
                        }
                        let step = rest.chars().next().map(|c| c.len_utf8()).unwrap_or(1);
                        rest = rest[step..].to_string();
                        first_piece = false;
                    }
                }
            }
        }
        out
    }

    /// Reassemble text from ids, undoing whichever continuation convention the
    /// vocabulary uses.
    pub fn decode(&self, ids: &[u32]) -> String {
        let mut out = String::new();
        for id in ids {
            let Some(tok) = self.token(*id) else { continue };
            if self.special_ids().contains(id) {
                continue;
            }
            match &self.continuation_prefix {
                // Llama: "▁" marks a word START.
                Some(p) if p == "\u{2581}" => {
                    if let Some(stripped) = tok.strip_prefix(p.as_str()) {
                        if !out.is_empty() {
                            out.push(' ');
                        }
                        out.push_str(stripped);
                    } else {
                        out.push_str(tok);
                    }
                }
                // BERT: "##" marks a CONTINUATION.
                Some(p) => match tok.strip_prefix(p.as_str()) {
                    Some(stripped) => out.push_str(stripped),
                    None => {
                        if !out.is_empty() {
                            out.push(' ');
                        }
                        out.push_str(tok);
                    }
                },
                None => {
                    if !out.is_empty() {
                        out.push(' ');
                    }
                    out.push_str(tok);
                }
            }
        }
        out
    }

    fn special_ids(&self) -> Vec<u32> {
        [
            self.special.bos.as_ref(),
            self.special.eos.as_ref(),
            self.special.pad.as_ref(),
        ]
        .into_iter()
        .flatten()
        .filter_map(|t| self.id(t))
        .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A tiny BERT-style vocabulary — enough to exercise every path without a
    /// downloaded model.
    fn bert_like() -> Tokenizer {
        let vocab: HashMap<String, u32> = [
            ("[UNK]", 0u32),
            ("[CLS]", 1),
            ("[SEP]", 2),
            ("the", 3),
            ("dog", 4),
            ("bark", 5),
            ("##ed", 6),
            ("cat", 7),
        ]
        .into_iter()
        .map(|(k, v)| (k.to_string(), v))
        .collect();
        Tokenizer {
            vocab,
            merges: vec![],
            special: SpecialTokens {
                unk: Some("[UNK]".into()),
                bos: Some("[CLS]".into()),
                eos: Some("[SEP]".into()),
                pad: None,
            },
            continuation_prefix: Some("##".into()),
            encoding: Encoding::ApproximatesBpe,
        }
    }

    #[test]
    fn splits_a_word_into_known_pieces() {
        let t = bert_like();
        assert_eq!(t.encode("the dog barked"), vec![3, 4, 5, 6]);
    }

    #[test]
    fn decode_undoes_encode_for_known_words() {
        let t = bert_like();
        assert_eq!(t.decode(&t.encode("the dog barked")), "the dog barked");
    }

    #[test]
    fn an_unknown_word_yields_unk_and_terminates() {
        // The important half is TERMINATES: a greedy loop that cannot match
        // must still consume input, or it hangs.
        let t = bert_like();
        let ids = t.encode("zzz");
        assert!(!ids.is_empty());
        assert!(ids.iter().all(|i| *i == 0), "expected UNK ids, got {ids:?}");
    }

    #[test]
    fn special_tokens_do_not_appear_in_decoded_text() {
        let t = bert_like();
        assert_eq!(t.decode(&[1, 3, 4, 2]), "the dog");
    }

    #[test]
    fn llama_style_marks_word_starts_not_continuations() {
        let vocab: HashMap<String, u32> = [("\u{2581}the", 10u32), ("\u{2581}dog", 11), ("s", 12)]
            .into_iter()
            .map(|(k, v)| (k.to_string(), v))
            .collect();
        let t = Tokenizer {
            vocab,
            merges: vec![],
            special: SpecialTokens::default(),
            continuation_prefix: Some("\u{2581}".into()),
            encoding: Encoding::ApproximatesBpe,
        };
        assert_eq!(t.decode(&[10, 11, 12]), "the dogs");
    }

    #[test]
    fn exactness_is_advertised_not_assumed() {
        // A BORROWED vocabulary approximates its source model's BPE, and a
        // caller needing parity must be able to ask. distill() flips this.
        assert!(!bert_like().is_exact());
    }
}
