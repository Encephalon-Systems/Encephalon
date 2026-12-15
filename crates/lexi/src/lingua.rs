//! Opt-in inference for the exported fixed-window dialogue network.
//! Prompts issued to this command are isolated from the memory engine.
use std::{fs, path::Path};

pub struct Model {
    vocab: Vec<String>,
    activities: Vec<String>,
    weights: Vec<Vec<f32>>,
}

impl Model {
    pub fn load(path: &Path) -> Option<Self> {
        if fs::metadata(path).ok()?.len() > 8_000_000 {
            return None;
        }
        let bytes = fs::read(path).ok()?;
        let mut lines = bytes.splitn(4, |b| *b == b'\n');
        if lines.next()? != b"LINGUA1" {
            return None;
        }
        let words = |b: &[u8]| -> Option<Vec<String>> {
            let line = std::str::from_utf8(b).ok()?;
            if line.len() > 4096 || line.chars().any(char::is_control) {
                return None;
            }
            Some(line.split_whitespace().map(str::to_string).collect())
        };
        let vocab = words(lines.next()?)?;
        let activities = words(lines.next()?)?;
        let n = vocab.len();
        if !(4..=256).contains(&n) || vocab[..4] != ["<pad>", "<unk>", "<reply>", "<end>"] {
            return None;
        }
        let mut data = lines.next()?;
        let mut weights = Vec::new();
        for size in [n * 64, 768 * 2048, 2048 * 2048, 2048 * 2048, 2048 * n] {
            let (packed, rest) = data.split_at_checked(size / 2)?;
            let (scales, rest) = rest.split_at_checked(size / 16)?;
            data = rest;
            let mut w = Vec::with_capacity(size);
            for (block, s) in packed.chunks_exact(32).zip(scales.chunks_exact(4)) {
                let scale = f32::from_le_bytes(s.try_into().ok()?);
                if !scale.is_finite() || scale <= 0.0 {
                    return None;
                }
                for byte in block {
                    w.push(((byte & 15) as f32 - 7.0) * scale);
                    w.push(((byte >> 4) as f32 - 7.0) * scale);
                }
            }
            weights.push(w);
        }
        data.is_empty().then_some(Self {
            vocab,
            activities,
            weights,
        })
    }

    fn next(&self, context: &[usize]) -> Option<usize> {
        let mut input = Vec::with_capacity(768);
        for id in context {
            input.extend_from_slice(&self.weights[0][id * 64..id * 64 + 64]);
        }
        for (i, weights) in self.weights[1..].iter().enumerate() {
            let width = weights.len() / input.len();
            let mut output = vec![0f32; width];
            for (x, row) in input.iter().zip(weights.chunks_exact(width)) {
                if *x != 0.0 {
                    for (out, w) in output.iter_mut().zip(row) {
                        *out += x * w;
                    }
                }
            }
            if i < 3 {
                for x in &mut output {
                    *x = x.max(0.0);
                }
            }
            input = output;
        }
        input
            .iter()
            .enumerate()
            .max_by(|a, b| a.1.total_cmp(b.1))
            .map(|(i, _)| i)
    }

    pub fn reply(&self, prompt: &str) -> Option<String> {
        let mut input = prompt.trim().replace('’', "'");
        if input.is_empty() || input.len() > 256 {
            return None;
        }
        if matches!(
            input.trim_end_matches(['.', '!']).to_lowercase().as_str(),
            "see you" | "see you later" | "take care" | "bye" | "goodbye"
        ) {
            input = "Goodbye!".into();
        }
        if let Some(rest) = input.to_ascii_lowercase().strip_prefix("i also ") {
            if ["like ", "love ", "enjoy "]
                .iter()
                .any(|verb| rest.starts_with(verb))
            {
                input.replace_range(0..7, "I ");
            }
        }
        if !input.ends_with(['.', '!', '?']) {
            input.push('.');
        }
        for c in ['.', ',', '?', '!'] {
            input = input.replace(c, &format!(" {c} "));
        }
        let mut name = None;
        let mut hobby = None;
        let mut context = [0usize; 12];
        let mut negative = false;
        let mut has_likes = false;
        for (index, word) in input.split_whitespace().enumerate() {
            if index >= 11 {
                return None;
            }
            let lower = word.to_lowercase();
            let mut token = lower.as_str();
            has_likes |= token == "likes";
            if matches!(token, "person" | "hobby") || (token == "?" && !has_likes) {
                return None;
            }
            if matches!(token, "don't" | "dislike") {
                negative = true;
            }
            if self.activities.contains(&lower) {
                if hobby.replace(word).is_some_and(|h| h != word) {
                    return None;
                }
                token = "hobby";
            } else if !self.vocab.contains(&lower)
                && word.starts_with(char::is_uppercase)
                && word.chars().all(char::is_alphabetic)
            {
                if name.replace(word).is_some_and(|n| n != word) {
                    return None;
                }
                token = "person";
            }
            context.rotate_left(1);
            context[11] = self.vocab.iter().position(|s| s == token)?;
        }
        context.rotate_left(1);
        context[11] = 2;
        let mut text = String::new();
        let (mut used_name, mut used_hobby) = (false, false);
        for _ in 0..20 {
            let id = self.next(&context)?;
            if id == 3 {
                return (!text.is_empty()
                    && used_name == name.is_some()
                    && used_hobby == (hobby.is_some() && !negative)
                    && negative == text.contains("rather"))
                .then_some(text);
            }
            if id < 3 {
                return None;
            }
            let word = match self.vocab[id].as_str() {
                "person" => {
                    used_name = true;
                    name?
                }
                "hobby" => {
                    used_hobby = true;
                    hobby?
                }
                w => w,
            };
            let start = text.is_empty() || text.ends_with(['.', '!', '?']);
            if !text.is_empty() && !matches!(word, "." | "," | "?" | "!") {
                text.push(' ');
            }
            if start {
                let mut chars = word.chars();
                text.extend(chars.next()?.to_uppercase());
                text.push_str(chars.as_str());
            } else {
                text.push_str(word);
            }
            context.rotate_left(1);
            context[11] = id;
        }
        None
    }
}
