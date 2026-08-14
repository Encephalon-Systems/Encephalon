//! Finding out which language models are actually on disk.
//!
//! Weights are a gitignored download, so what a given checkout can run is a
//! question about the filesystem, not about the code. This answers it, and
//! answers it HONESTLY: a model that is present but unsupported is listed with
//! the reason rather than hidden, because "my download is not in the menu" is
//! a far worse experience than "your download is the wrong format".

use std::path::{Path, PathBuf};

/// How a model's weights are stored.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Format {
    /// Quantized GGUF. Loadable today, and the format llama.cpp's Vulkan
    /// backend needs.
    Gguf,
    /// Full-precision safetensors, run through candle's Qwen2 implementation.
    /// Needs a `config.json` beside the weights — safetensors carry tensors but
    /// not the architecture. CPU only: candle has no Vulkan backend.
    Safetensors,
    /// ONNX format. Requires onnxruntime (ort crate). Can use CPU, CUDA,
    /// DirectML, TensorRT, or OpenVINO backends.
    /// Needs a `tokenizer.json` and optionally `config.json` beside the weights.
    Onnx,
}

impl Format {
    /// Which format to prefer when one directory holds several. Lower wins.
    ///
    /// Stated once, as data, because the preference used to live only in a
    /// comment while the code fell back on directory order.
    pub fn priority(self) -> u8 {
        match self {
            // The format this crate runs fastest, and the one Vulkan needs.
            Format::Gguf => 0,
            Format::Onnx => 1,
            Format::Safetensors => 2,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Format::Gguf => "GGUF",
            Format::Safetensors => "safetensors",
            Format::Onnx => "ONNX",
        }
    }
}

/// A model found on disk.
#[derive(Debug, Clone, PartialEq)]
pub struct Discovered {
    /// Directory name, which is what the user picks by.
    pub name: String,
    pub dir: PathBuf,
    /// The weights file itself.
    pub weights: PathBuf,
    pub format: Format,
    pub bytes: u64,
    /// A tokenizer beside the weights. Without one the model cannot be used,
    /// however good the weights are.
    pub tokenizer: Option<PathBuf>,
    /// Empty when this model can be loaded; otherwise why it cannot.
    pub blocker: Option<String>,
    /// A caveat about a model that IS loadable. Kept separate from `blocker`
    /// because `usable()` reads `blocker`: an ONNX model missing config.json
    /// still runs, and recording that caveat as a blocker hid every such model
    /// from the menu entirely rather than offering it with a note.
    pub warning: Option<String>,
}

impl Discovered {
    pub fn usable(&self) -> bool {
        self.blocker.is_none()
    }

    /// Human-readable size, because "1234567890" tells nobody anything.
    pub fn size(&self) -> String {
        const UNITS: [&str; 4] = ["B", "KB", "MB", "GB"];
        let mut v = self.bytes as f64;
        let mut u = 0;
        while v >= 1024.0 && u < UNITS.len() - 1 {
            v /= 1024.0;
            u += 1;
        }
        format!("{v:.0} {}", UNITS[u])
    }
}

/// Scan `weights_dir` for models: one subdirectory per model.
///
/// Sorted by name so the menu is stable between runs — a list whose order
/// shifts makes "press 2" a different choice each time.
pub fn discover(weights_dir: &Path) -> Vec<Discovered> {
    let Ok(entries) = std::fs::read_dir(weights_dir) else {
        return Vec::new();
    };
    let mut out: Vec<Discovered> = Vec::new();

    for entry in entries.flatten() {
        let dir = entry.path();
        if !dir.is_dir() {
            continue;
        }
        let name = dir
            .file_name()
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or_default();

        // Pick the weights file. A partial download (".part") is ignored: it
        // is not a model yet, and offering it would fail confusingly at load.
        let mut weights: Option<(PathBuf, Format)> = None;
        let mut tokenizer = None;
        if let Ok(files) = std::fs::read_dir(&dir) {
            for f in files.flatten() {
                let p = f.path();
                let fname = p.file_name().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
                if fname.ends_with(".part") {
                    continue;
                }
                if fname == "tokenizer.json" {
                    tokenizer = Some(p.clone());
                    continue;
                }
                // Rank by FORMAT, never by the order the directory happened to
                // be read in. The old chain took onnx or safetensors only when
                // nothing was chosen yet, so with both present the winner was
                // whichever `read_dir` yielded first — the preference was real
                // in the comment and absent from the code.
                let candidate = if fname.ends_with(".gguf") {
                    Some(Format::Gguf)
                } else if fname.ends_with(".onnx") {
                    Some(Format::Onnx)
                } else if fname.ends_with(".safetensors") {
                    Some(Format::Safetensors)
                } else {
                    None
                };
                if let Some(format) = candidate {
                    let better = weights
                        .as_ref()
                        .is_none_or(|(_, chosen)| format.priority() < chosen.priority());
                    if better {
                        weights = Some((p, format));
                    }
                }
            }
        }

        let Some((weights, format)) = weights else { continue };
        let bytes = std::fs::metadata(&weights).map(|m| m.len()).unwrap_or(0);

        let blocker = if tokenizer.is_none() {
            Some("no tokenizer.json beside the weights".to_string())
        } else if format == Format::Safetensors && !dir.join("config.json").exists() {
            // Weights alone are not a model: safetensors store tensors, not the
            // architecture that arranges them.
            Some("safetensors without config.json — fetch the model's config".to_string())
        } else if is_probably_incomplete(&dir, &weights) {
            Some("download looks unfinished (a .part file is still present)".to_string())
        } else {
            None
        };

        // An ONNX graph carries its own architecture, so a missing config.json
        // is a caveat rather than a blocker — unlike safetensors above, which
        // are just tensors and genuinely cannot be arranged without one.
        let warning = (blocker.is_none()
            && format == Format::Onnx
            && !dir.join("config.json").exists())
        .then(|| "ONNX without config.json — may lack architecture metadata".to_string());

        out.push(Discovered { name, dir, weights, format, bytes, tokenizer, blocker, warning });
    }

    out.sort_by(|a, b| a.name.cmp(&b.name));
    out
}

/// A sibling `.part` alongside the weights means the download is still running,
/// and loading now would read a truncated file.
fn is_probably_incomplete(dir: &Path, _weights: &Path) -> bool {
    std::fs::read_dir(dir)
        .map(|files| {
            files.flatten().any(|f| {
                f.path()
                    .file_name()
                    .map(|s| s.to_string_lossy().ends_with(".part"))
                    .unwrap_or(false)
            })
        })
        .unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("lexi_test_models_{name}"));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    fn model(root: &Path, name: &str, files: &[(&str, &str)]) {
        let d = root.join(name);
        std::fs::create_dir_all(&d).unwrap();
        for (f, body) in files {
            std::fs::write(d.join(f), body).unwrap();
        }
    }

    #[test]
    fn a_complete_gguf_model_is_usable() {
        let root = scratch("ok");
        model(&root, "tinyllama", &[("model.gguf", "x"), ("tokenizer.json", "{}")]);
        let found = discover(&root);
        assert_eq!(found.len(), 1);
        assert!(found[0].usable(), "{:?}", found[0].blocker);
        assert_eq!(found[0].format, Format::Gguf);
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn a_complete_onnx_model_is_usable() {
        let root = scratch("onnx_ok");
        model(&root, "my_model", &[("model.onnx", "x"), ("tokenizer.json", "{}")]);
        let found = discover(&root);
        assert_eq!(found.len(), 1);
        assert!(found[0].usable(), "{:?}", found[0].blocker);
        assert_eq!(found[0].format, Format::Onnx);
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn safetensors_needs_a_config_and_says_so() {
        let root = scratch("st");
        model(&root, "deepseek", &[("model.safetensors", "x"), ("tokenizer.json", "{}")]);
        let found = discover(&root);
        assert_eq!(found.len(), 1, "it must still appear");
        assert!(!found[0].usable());
        assert!(found[0].blocker.as_ref().unwrap().contains("config.json"));
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn safetensors_with_a_config_is_usable() {
        let root = scratch("st_ok");
        model(
            &root,
            "deepseek",
            &[("model.safetensors", "x"), ("tokenizer.json", "{}"), ("config.json", "{}")],
        );
        let found = discover(&root);
        assert!(found[0].usable(), "{:?}", found[0].blocker);
        assert_eq!(found[0].format, Format::Safetensors);
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn onnx_without_config_is_usable_with_a_warning() {
        let root = scratch("onnx_noconfig");
        model(&root, "model_no_config", &[("model.onnx", "x"), ("tokenizer.json", "{}")]);
        let found = discover(&root);
        // As the name says: USABLE, and warned about. These were the same
        // field, and since `usable()` is `blocker.is_none()` the two halves
        // contradicted each other — the assertion could never pass, and the
        // shipped behaviour was to hide a runnable model from the menu.
        assert!(found[0].usable(), "ONNX should still be usable");
        assert!(found[0].blocker.is_none(), "a caveat is not a blocker");
        assert!(found[0].warning.as_ref().unwrap().contains("without config.json"));
        let _ = std::fs::remove_dir_all(&root);
    }

    /// Two formats in one directory must resolve by preference, not by
    /// whatever order the filesystem hands them back.
    #[test]
    fn format_preference_does_not_depend_on_directory_order() {
        assert!(Format::Gguf.priority() < Format::Onnx.priority());
        assert!(Format::Onnx.priority() < Format::Safetensors.priority());
    }

    #[test]
    fn onnx_with_config_is_fully_usable() {
        let root = scratch("onnx_with_config");
        model(
            &root,
            "model_with_config",
            &[("model.onnx", "x"), ("tokenizer.json", "{}"), ("config.json", "{}")],
        );
        let found = discover(&root);
        assert!(found[0].usable());
        assert_eq!(found[0].format, Format::Onnx);
        assert!(found[0].blocker.is_none());
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn a_download_in_progress_is_not_offered() {
        let root = scratch("part");
        model(
            &root,
            "half",
            &[("model.gguf", "x"), ("tokenizer.json", "{}"), ("model.abc.gguf.part", "")],
        );
        let found = discover(&root);
        assert!(!found[0].usable(), "a live download must not be offered");
        assert!(found[0].blocker.as_ref().unwrap().contains("unfinished"));
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn weights_without_a_tokenizer_cannot_be_used() {
        let root = scratch("notok");
        model(&root, "orphan", &[("model.gguf", "x")]);
        let found = discover(&root);
        assert!(!found[0].usable());
        assert!(found[0].blocker.as_ref().unwrap().contains("tokenizer"));
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn the_listing_is_sorted_so_the_menu_is_stable() {
        let root = scratch("sort");
        for n in ["zeta", "alpha", "mid"] {
            model(&root, n, &[("model.gguf", "x"), ("tokenizer.json", "{}")]);
        }
        let names: Vec<String> = discover(&root).into_iter().map(|d| d.name).collect();
        assert_eq!(names, vec!["alpha", "mid", "zeta"]);
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn an_empty_or_missing_directory_is_no_models_not_a_panic() {
        assert!(discover(Path::new("/nonexistent/lexi_test/weights")).is_empty());
        let root = scratch("empty");
        assert!(discover(&root).is_empty());
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn format_priority_gguf_over_onnx_over_safetensors() {
        let root = scratch("priority");
        model(
            &root,
            "multi",
            &[
                ("model.gguf", "x"),
                ("model.onnx", "x"),
                ("model.safetensors", "x"),
                ("tokenizer.json", "{}"),
            ],
        );
        let found = discover(&root);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].format, Format::Gguf, "GGUF should be preferred");
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn onnx_preferred_over_safetensors_when_no_gguf() {
        let root = scratch("onnx_preferred");
        model(
            &root,
            "multi",
            &[("model.onnx", "x"), ("model.safetensors", "x"), ("tokenizer.json", "{}")],
        );
        let found = discover(&root);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].format, Format::Onnx, "ONNX should be preferred over safetensors");
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn human_readable_size_formatting() {
        let root = scratch("size");
        model(&root, "size_test", &[("model.gguf", "x"), ("tokenizer.json", "{}")]);
        let found = discover(&root);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].size(), "1 B");
        let _ = std::fs::remove_dir_all(&root);
    }
}