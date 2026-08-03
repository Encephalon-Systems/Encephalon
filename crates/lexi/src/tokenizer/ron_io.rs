//! RON on disk.
//!
//! Separate from the data model so the format is swappable without touching
//! encode/decode, and so a corrupt file produces a message naming the path
//! rather than a serde error with no context.

use std::path::Path;

use super::Tokenizer;

#[derive(Debug)]
pub enum TokenizerError {
    Io(std::io::Error),
    Ron(String),
}

impl std::fmt::Display for TokenizerError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            TokenizerError::Io(e) => write!(f, "{e}"),
            TokenizerError::Ron(e) => write!(f, "{e}"),
        }
    }
}

impl std::error::Error for TokenizerError {}

impl From<std::io::Error> for TokenizerError {
    fn from(e: std::io::Error) -> Self {
        TokenizerError::Io(e)
    }
}

/// Write a tokenizer as RON. Pretty-printed: it is a data file people will
/// open, and a 30k-token vocabulary on one line helps nobody.
pub fn save(t: &Tokenizer, path: &Path) -> Result<(), TokenizerError> {
    let text = ron::ser::to_string_pretty(t, ron::ser::PrettyConfig::default())
        .map_err(|e| TokenizerError::Ron(e.to_string()))?;
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(path, text)?;
    Ok(())
}

/// Read one back.
pub fn load(path: &Path) -> Result<Tokenizer, TokenizerError> {
    let text = std::fs::read_to_string(path)?;
    ron::from_str(&text)
        .map_err(|e| TokenizerError::Ron(format!("{} in {}", e, path.display())))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tokenizer::SpecialTokens;
    use std::collections::HashMap;

    #[test]
    fn a_tokenizer_round_trips_through_ron() {
        let t = Tokenizer {
            vocab: HashMap::from([("the".to_string(), 1u32), ("##s".to_string(), 2)]),
            merges: vec![("t".into(), "he".into())],
            special: SpecialTokens { unk: Some("[UNK]".into()), ..Default::default() },
            continuation_prefix: Some("##".into()),
            encoding: crate::tokenizer::Encoding::ApproximatesBpe,
        };
        let dir = std::env::temp_dir().join("lexi_ron_tok_test");
        let path = dir.join("tok.ron");
        save(&t, &path).expect("save");
        assert_eq!(load(&path).expect("load"), t, "RON round-trip must be lossless");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_corrupt_file_names_the_path() {
        let dir = std::env::temp_dir().join("lexi_ron_tok_bad");
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("bad.ron");
        std::fs::write(&path, "this is not RON").unwrap();
        let e = load(&path).unwrap_err().to_string();
        assert!(e.contains("bad.ron"), "error should name the file, got {e:?}");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
