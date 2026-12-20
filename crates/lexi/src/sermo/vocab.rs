//! Sermo's tokenizer: greedy longest match over a vocabulary built FOR it.
//!
//! The same convention as `crate::tokenizer` (a `▁` marks a word start, the
//! longest vocabulary entry wins), which is not an approximation of anyone's
//! BPE but the definition: `lexi_test`'s `sermo_data` builds the vocabulary
//! and encodes the training data through THIS code, so training and inference
//! cannot disagree on a split.
//!
//! Text is cut into PIECES first: a run of letters and digits (an apostrophe
//! inside a word stays in it: "don't", "Ada's"), or one punctuation mark. The
//! first piece of each whitespace-separated word carries the `▁`. Case is
//! kept, because names are what Sermo most often has to copy.

use std::collections::HashMap;

pub const MARK: char = '\u{2581}';
pub const PAD: u32 = 0;
pub const UNK: u32 = 1;
pub const USER: u32 = 2;
pub const LEXI: u32 = 3;
pub const END: u32 = 4;
pub const SPECIALS: [&str; 5] = ["<pad>", "<unk>", "<user>", "<lexi>", "<end>"];

/// Cut text into pieces, each word's first piece carrying the start mark.
pub fn pieces(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    for word in text.split_whitespace() {
        let chars: Vec<char> = word.chars().collect();
        let mut i = 0;
        let mut first = true;
        while i < chars.len() {
            let mut j = i + 1;
            if chars[i].is_alphanumeric() {
                while j < chars.len()
                    && (chars[j].is_alphanumeric()
                        || (chars[j] == '\'' && j + 1 < chars.len() && chars[j + 1].is_alphanumeric()))
                {
                    j += 1;
                }
            }
            let mut piece: String = chars[i..j].iter().collect();
            if first {
                piece.insert(0, MARK);
                first = false;
            }
            out.push(piece);
            i = j;
        }
    }
    out
}

#[derive(Debug, Clone)]
pub struct Vocab {
    tokens: Vec<String>,
    ids: HashMap<String, u32>,
    longest: usize,
}

impl Vocab {
    pub fn new(tokens: Vec<String>) -> Vocab {
        let ids = tokens.iter().enumerate().map(|(i, t)| (t.clone(), i as u32)).collect();
        let longest = tokens.iter().map(|t| t.chars().count()).max().unwrap_or(1);
        Vocab { tokens, ids, longest }
    }

    pub fn len(&self) -> usize {
        self.tokens.len()
    }

    pub fn is_empty(&self) -> bool {
        self.tokens.is_empty()
    }

    pub fn tokens(&self) -> &[String] {
        &self.tokens
    }

    pub fn id(&self, token: &str) -> Option<u32> {
        self.ids.get(token).copied()
    }

    pub fn token(&self, id: u32) -> &str {
        self.tokens.get(id as usize).map_or("", String::as_str)
    }

    /// Encode one piece by greedy longest match; a character the vocabulary
    /// lacks becomes `<unk>` (the builder keeps every character it saw).
    pub fn encode_piece(&self, piece: &str, out: &mut Vec<u32>) {
        let chars: Vec<char> = piece.chars().collect();
        let mut i = 0;
        while i < chars.len() {
            let mut taken = None;
            for end in (i + 1..=chars.len().min(i + self.longest)).rev() {
                let candidate: String = chars[i..end].iter().collect();
                if let Some(id) = self.id(&candidate) {
                    taken = Some((id, end));
                    break;
                }
            }
            match taken {
                Some((id, end)) => {
                    out.push(id);
                    i = end;
                }
                None => {
                    // A start mark on an unknown character: keep the mark's
                    // meaning by trying the bare mark first.
                    if i == 0 && chars[0] == MARK {
                        if let Some(id) = self.id(&MARK.to_string()) {
                            out.push(id);
                            i = 1;
                            continue;
                        }
                    }
                    out.push(UNK);
                    i += 1;
                }
            }
        }
    }

    pub fn encode(&self, text: &str) -> Vec<u32> {
        let mut out = Vec::new();
        for piece in pieces(text) {
            self.encode_piece(&piece, &mut out);
        }
        out
    }

    /// Text from ids; special tokens are skipped.
    pub fn decode(&self, ids: &[u32]) -> String {
        let mut out = String::new();
        for &id in ids {
            if (id as usize) < SPECIALS.len() {
                continue;
            }
            out.push_str(self.token(id));
        }
        out.replace(MARK, " ").trim().to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pieces_keep_internal_apostrophes_and_split_punctuation() {
        assert_eq!(pieces("Hello, I'm Ada."), ["▁Hello", ",", "▁I'm", "▁Ada", "."]);
        assert_eq!(pieces("'cause it's 9:30!"), ["▁'", "cause", "▁it's", "▁9", ":", "30", "!"]);
    }

    #[test]
    fn decode_undoes_encode() {
        let mut tokens: Vec<String> = SPECIALS.iter().map(|s| s.to_string()).collect();
        for t in ["▁", "▁Hello", ",", "▁I'm", "▁A", "d", "a", ".", "▁H", "e", "l", "o"] {
            tokens.push(t.into());
        }
        let v = Vocab::new(tokens);
        let ids = v.encode("Hello, I'm Ada.");
        assert_eq!(v.decode(&ids), "Hello, I'm Ada.");
        assert!(!ids.contains(&UNK));
        // An unknown character is <unk>, never a loop.
        assert!(v.encode("Hello ü").contains(&UNK));
    }
}
