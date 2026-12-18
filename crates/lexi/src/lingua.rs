//! CPU inference from full-precision and legacy packed NumPy archives.
mod selector;
use std::{fs::File, io::Read, path::Path, sync::OnceLock};

// The first 73 IDs are the original slot dialogue alphabet. The next
// ten support new topics and feelings. Prose tokens are valid inputs
// in topic position and outputs for unrestricted next-word prediction.
const CORE: usize = 73;
const DIALOGUE: usize = 83;
const EXPANDED: usize = 6400;

pub fn model() -> Option<&'static Model> {
    static MODEL: OnceLock<Option<Model>> = OnceLock::new();
    MODEL
        .get_or_init(|| {
            Model::load(Path::new(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../../experiments/lingua/expanded.npz"
            )))
        })
        .as_ref()
}

struct Matrix {
    full: Vec<f32>,
    packed: Vec<u8>,
    scales: Vec<f32>,
}

impl Matrix {
    fn accumulate(&self, start: usize, x: f32, output: &mut [f32]) {
        if !self.full.is_empty() {
            for (out, w) in output.iter_mut().zip(&self.full[start..]) {
                *out += x * w;
            }
            return;
        }
        // The legacy final layer has an odd width, so a row can start halfway
        // through a byte. Scales always belong to the flattened matrix.
        let mut pos = start;
        let mut rest = output;
        while !rest.is_empty() {
            let count = rest.len().min(64 - pos % 64);
            let scale = self.scales[pos / 64];
            let (chunk, next) = rest.split_at_mut(count);
            for (j, out) in chunk.iter_mut().enumerate() {
                let index = pos + j;
                let byte = self.packed[index / 2];
                let code = if index % 2 == 0 { byte & 15 } else { byte >> 4 };
                *out += x * ((code as f32 - 7.0) * scale);
            }
            pos += count;
            rest = next;
        }
    }
}

pub struct Model {
    vocab: Vec<String>,
    weights: Vec<Matrix>,
    reader: Vec<f32>,
}

// Read only the little-endian, row-major NPY v1 layout emitted by pack().
// Bound each member before reading it, and let zip verify its checksum.
fn array(zip: &mut zip::ZipArchive<File>, name: &str, dtype: &str, size: usize) -> Option<Vec<u8>> {
    let mut file = zip.by_name(&format!("{name}.npy")).ok()?;
    if file.size() > size as u64 + 4096 {
        return None;
    }
    let mut prefix = [0; 10];
    file.read_exact(&mut prefix).ok()?;
    if &prefix[..8] != b"\x93NUMPY\x01\x00" {
        return None;
    }
    let len = u16::from_le_bytes([prefix[8], prefix[9]]) as usize;
    if len > 4086 || file.size() as usize != 10 + len + size {
        return None;
    }
    let mut header = vec![0; len];
    file.read_exact(&mut header).ok()?;
    let header = std::str::from_utf8(&header).ok()?;
    if !header.contains(&format!("'descr': '{dtype}'"))
        || !header.contains("'fortran_order': False")
    {
        return None;
    }
    let mut data = Vec::with_capacity(size);
    file.take(size as u64 + 1).read_to_end(&mut data).ok()?;
    (data.len() == size).then_some(data)
}

// Positive, finite binary16 quantization scales only.
fn scale(bytes: &[u8]) -> Option<f32> {
    let h = u16::from_le_bytes([bytes[0], bytes[1]]) as u32;
    if h == 0 || h >= 0x7c00 {
        return None;
    }
    Some(if h < 1024 {
        h as f32 / 16777216.0
    } else {
        f32::from_bits((h << 13) + (112 << 23))
    })
}

impl Model {
    pub fn load(path: &Path) -> Option<Self> {
        let mut zip = zip::ZipArchive::new(File::open(path).ok()?).ok()?;
        if path.metadata().ok()?.len() > 95_000_000 {
            return None;
        }
        let (n, stride, dtype) = if zip.by_name("vocab.npy").ok()?.size() > 4096 {
            (EXPANDED, 60, "<U15")
        } else {
            (CORE, 32, "<U8")
        };
        let mut vocab = Vec::with_capacity(n);
        for row in array(&mut zip, "vocab", dtype, n * stride)?.chunks_exact(stride) {
            let mut word = String::new();
            for c in row.chunks_exact(4) {
                let ch = char::from_u32(u32::from_le_bytes(c.try_into().ok()?))?;
                if ch == '\0' {
                    break;
                }
                if !ch.is_ascii_graphic() {
                    return None;
                }
                word.push(ch);
            }
            if word.is_empty() {
                return None;
            }
            vocab.push(word);
        }
        if vocab[..4] != ["<pad>", "<unk>", "<reply>", "<end>"] {
            return None;
        }
        let mut weights = Vec::new();
        for (i, size) in [n * 64, 768 * 2048, 2048 * 2048, 2048 * 2048, 2048 * n]
            .into_iter()
            .enumerate()
        {
            if n == EXPANDED {
                let full = array(&mut zip, &format!("arr_{i}"), "<f4", size * 4)?
                    .chunks_exact(4)
                    .map(|b| f32::from_le_bytes(b.try_into().unwrap()))
                    .collect::<Vec<_>>();
                if !full.iter().all(|w| w.is_finite()) {
                    return None;
                }
                weights.push(Matrix {
                    full,
                    packed: vec![],
                    scales: vec![],
                });
                continue;
            }
            let packed = array(&mut zip, &format!("q{i}"), "|u1", size / 2)?;
            let scales = array(&mut zip, &format!("s{i}"), "<f2", size / 32)?
                .chunks_exact(2)
                .map(scale)
                .collect::<Option<Vec<_>>>()?;
            weights.push(Matrix {
                full: vec![],
                packed,
                scales,
            });
        }
        let reader = if n == EXPANDED {
            let values = array(&mut zip, "reader", "<f4", 770 * 4)?
                .chunks_exact(4)
                .map(|b| f32::from_le_bytes(b.try_into().unwrap()))
                .collect::<Vec<_>>();
            if !values.iter().all(|w| w.is_finite()) {
                return None;
            }
            values
        } else {
            vec![]
        };
        Some(Self {
            vocab,
            weights,
            reader,
        })
    }

    /// Binary head trained by route.py on the same 12 token embedding window.
    pub fn requests_reader(&self, prompt: &str) -> bool {
        if self.reader.is_empty() || prompt.len() > 256 {
            return false;
        }
        let activities = include_str!("../../../experiments/lingua/activities.txt");
        let mut ids = [0; 12];
        let mut unfamiliar = 0;
        for word in prompt
            .replace('’', "'")
            .replace(['.', '!', '?', ','], " ")
            .split_whitespace()
        {
            let token = word.to_lowercase();
            let id = if activities.split_whitespace().any(|a| a == token) {
                self.vocab.iter().position(|w| w == "hobby")
            } else {
                self.vocab.iter().position(|w| w == &token).or_else(|| {
                    if word.starts_with(char::is_uppercase)
                        && word.chars().skip(1).all(char::is_lowercase)
                    {
                        self.vocab.iter().position(|w| w == "person")
                    } else {
                        None
                    }
                })
            }
            .unwrap_or(1);
            unfamiliar += usize::from(id == 1 || id >= DIALOGUE);
            ids.rotate_left(1);
            ids[11] = id;
        }
        let mut score = self.reader[769] + self.reader[768] * unfamiliar as f32;
        for (id, coefficients) in ids.iter().zip(self.reader.chunks_exact(64)) {
            let start = id * 64;
            for (value, coefficient) in self.weights[0].full[start..start + 64]
                .iter()
                .zip(coefficients)
            {
                score += value * coefficient;
            }
        }
        score > 0.0
    }

    fn logits(&self, context: &[usize], limit: usize) -> Vec<f32> {
        let mut input = vec![0.0; 768];
        for (id, row) in context.iter().zip(input.chunks_exact_mut(64)) {
            self.weights[0].accumulate(id * 64, 1.0, row);
        }
        for (i, weights) in self.weights[1..].iter().enumerate() {
            let width = (weights.full.len() + weights.packed.len() * 2) / input.len();
            let mut output = vec![0f32; if i == 3 { width.min(limit) } else { width }];
            for (row, x) in input.iter().enumerate() {
                if *x != 0.0 {
                    weights.accumulate(row * width, *x, &mut output);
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
    }

    // Both approved questions share the same prefix. Rank only the verb
    // at the branch point. The engine supplies the actual activity and name.
    pub(crate) fn interest_verb(&self, named: bool) -> Option<&'static str> {
        let prompt = [
            "i'm", "person", ".", "i", "like", "hobby", ".", "<reply>", "what", "do", "you",
        ];
        self.rank_pair(&prompt[if named { 0 } else { 3 }..], "enjoy", "like")
    }

    pub(crate) fn shared_activity_verb(&self) -> Option<&'static str> {
        // Score both complete continuations, including the activity and
        // question boundary. Only the verb can vary in the rendered reply.
        let mut context = [0; 12];
        let id = |word: &str| self.vocab.iter().position(|s| s == word);
        for word in [
            "i", "went", "hobby", "with", "person", ".", "<reply>", "did", "you", "and", "person",
        ] {
            context.rotate_left(1);
            context[11] = id(word)?;
        }
        let score = |verb: &str| -> Option<f32> {
            let mut window = context;
            let mut sum = 0.0;
            for word in [verb, "hobby", "?", "<end>"] {
                let token = id(word)?;
                let logits = self.logits(&window, CORE);
                let max = logits.iter().copied().fold(f32::NEG_INFINITY, f32::max);
                let z = logits.iter().map(|x| (x - max).exp()).sum::<f32>();
                sum += logits[token] - max - z.ln();
                window.rotate_left(1);
                window[11] = token;
            }
            sum.is_finite().then_some(sum)
        };
        Some(if score("enjoy")? >= score("like")? {
            "enjoy"
        } else {
            "like"
        })
    }

    pub(crate) fn alternative_question(&self) -> Option<&'static str> {
        let prefix = ["i", "dislike", "hobby", ".", "<reply>", "what"];
        Some(match self.rank_pair(&prefix, "would", "do")? {
            "would" => "What would you rather do?",
            _ => "What do you prefer?",
        })
    }

    /// How a short explanation joins its second fact to its first: "and"
    /// (one sentence) or "." (two). Ranked at the branch point after "it is a
    /// hobby", the placeholder standing for the concept as it does in
    /// training. The engine supplies every fact; this is wording only.
    pub(crate) fn fact_join(&self) -> Option<&'static str> {
        self.rank_pair(
            &[
                "what", "is", "it", "?", "<reply>", "it", "is", "a", "hobby", ",",
            ],
            "and",
            ".",
        )
    }

    fn rank_pair(&self, prefix: &[&str], a: &'static str, b: &'static str) -> Option<&'static str> {
        let mut context = [0usize; 12];
        let id = |word: &str| self.vocab.iter().position(|s| s == word);
        for word in prefix {
            context.rotate_left(1);
            context[11] = id(word)?;
        }
        let scores = self.logits(&context, DIALOGUE);
        let (x, y) = (scores[id(a)?], scores[id(b)?]);
        (x.is_finite() && y.is_finite()).then_some(if x > y { a } else { b })
    }

    fn next(&self, context: &[usize]) -> Option<usize> {
        self.logits(context, DIALOGUE)
            .iter()
            .enumerate()
            .max_by(|a, b| a.1.total_cmp(b.1))
            .map(|(i, _)| i)
    }

    /// A multiword subject occupies one unknown-token slot. The engine
    /// retains its spelling and checks the selected verb before copying it.
    pub(crate) fn subject_question(&self, prefix: &str) -> Option<String> {
        let mut context = [0; 12];
        for token in prefix.split_whitespace().chain(["<unk>", ".", "<reply>"]) {
            context.rotate_left(1);
            context[11] = self.vocab.iter().position(|w| w == token)?;
        }
        let mut words = Vec::new();
        for _ in 0..7 {
            let id = self.next(&context)?;
            if id == 3 {
                return Some(words.join(" "));
            }
            words.push(self.vocab[id].as_str());
            context.rotate_left(1);
            context[11] = id;
        }
        None
    }

    /// Top continuations over the entire learned vocabulary. No reply
    /// delimiter, name copying or grammar rewriting in this diagnostic.
    pub fn next_words(&self, text: &str, k: usize) -> Vec<(&str, f32)> {
        let mut context = [0; 12];
        let mut input = text.to_lowercase().replace('’', "'");
        for c in ['.', ',', '?', '!'] {
            input = input.replace(c, &format!(" {c} "));
        }
        for token in input.split_whitespace() {
            context.rotate_left(1);
            context[11] = self.vocab.iter().position(|w| w == token).unwrap_or(1);
        }
        let scores = self.logits(&context, self.vocab.len());
        let max = scores.iter().copied().fold(f32::NEG_INFINITY, f32::max);
        let z = scores.iter().map(|s| (s - max).exp()).sum::<f32>();
        let mut ranked: Vec<_> = self
            .vocab
            .iter()
            .zip(scores)
            .skip(4)
            .map(|(w, s)| (w.as_str(), (s - max).exp() / z))
            .collect();
        ranked.sort_unstable_by(|a, b| b.1.total_cmp(&a.1));
        ranked.truncate(k.min(20));
        ranked
    }

    /// All tokens, including the prose vocabulary.
    pub fn vocabulary(&self) -> &[String] {
        &self.vocab
    }

    /// The words of `prompt` Lingua cannot read: not in its vocabulary, not a
    /// capitalised name (copied into the "person" slot) and not a listed
    /// activity (the "hobby" slot). Why `reply` returned None, said plainly.
    pub fn unknown_words(&self, prompt: &str) -> Vec<String> {
        let activities = include_str!("../../../experiments/lingua/activities.txt");
        let mut out = Vec::new();
        for word in prompt.replace('’', "'").split_whitespace() {
            let w = word.trim_matches(|c: char| matches!(c, '.' | ',' | '?' | '!'));
            let lower = w.to_lowercase();
            if w.is_empty()
                || self.vocab.contains(&lower)
                || activities.split_whitespace().any(|a| a == lower)
                || (w.starts_with(char::is_uppercase) && w.chars().all(char::is_alphabetic))
                || out.contains(&lower)
            {
                continue;
            }
            out.push(lower);
        }
        out
    }

    pub fn reply(&self, prompt: &str) -> Option<String> {
        self.reply_with(prompt, &|_| false)
    }

    /// `reply`, with `extra` naming activities beyond Lingua's own list —
    /// what `answer::lingua_read` found through the engine. Only the slot
    /// widens: the guards on names, activities and polarity are the same.
    pub fn reply_with(&self, prompt: &str, extra: &dyn Fn(&str) -> bool) -> Option<String> {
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
        if let Some(rest) = input.to_ascii_lowercase().strip_prefix("i feel really ") {
            if matches!(
                rest.trim_end_matches(['.', '!']),
                "sad" | "excited" | "tired" | "happy" | "worried" | "upset"
            ) {
                input = format!("I feel {rest}");
            }
        }
        if !input.ends_with(['.', '!', '?']) {
            input.push('.');
        }
        for c in ['.', ',', '?', '!'] {
            input = input.replace(c, &format!(" {c} "));
        }
        // Only topic slots may consume arbitrary prose words. A known
        // word elsewhere is not automatically a supported chat intent.
        let folded = input.to_lowercase();
        let body = folded.trim().trim_end_matches('.').trim();
        let body = body.strip_prefix("today ").unwrap_or(body);
        let topic = [
            "i learned about ",
            "i studied ",
            "i read about ",
            "i was reading about ",
            "i saw ",
            "i noticed ",
        ]
        .iter()
        .find_map(|prefix| body.strip_prefix(prefix))
        .filter(|word| {
            word.chars().all(char::is_alphabetic)
                && !matches!(*word, "not" | "never" | "nothing" | "nobody" | "no")
        });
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
            if topic.is_some() {
                // The word itself, including e.g. "reading", is the input.
            } else if include_str!("../../../experiments/lingua/activities.txt")
                .split_whitespace()
                .any(|w| w == token)
                || extra(token)
            {
                if hobby.replace(word).is_some_and(|h| h != word) {
                    return None;
                }
                token = "hobby";
            } else if !self.vocab[..CORE].contains(&lower)
                && !matches!(token, "worried" | "happy" | "upset")
                && word.starts_with(char::is_uppercase)
                && word.chars().all(char::is_alphabetic)
            {
                if name.replace(word).is_some_and(|n| n != word) {
                    return None;
                }
                token = "person";
            }
            context.rotate_left(1);
            let id = self.vocab.iter().position(|s| s == token)?;
            if topic.is_none() && id >= CORE && !matches!(token, "worried" | "happy" | "upset") {
                return None;
            }
            context[11] = id;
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

#[cfg(test)]
mod packed_tests {
    use super::*;
    #[test]
    fn shipped_weights_fit_budget() {
        let weights = &model().expect("shipped checkpoint").weights;
        let bytes: usize = weights.iter().map(|m| m.full.len() * 4).sum();
        assert_eq!(model().unwrap().vocabulary().len(), EXPANDED);
        assert_eq!(bytes, 23_478_272 * 4);
    }
    #[test]
    fn trained_reader_head_and_prose() {
        let m = model().unwrap();
        for p in [
            "I went kayaking with Ana.",
            "I enjoy tennis.",
            "I'm exhausted.",
            "I attempted surfing today.",
        ] {
            assert!(m.requests_reader(p), "{p}");
        }
        for p in [
            "I went rowing with Ana.",
            "I feel tired.",
            "Today I studied trees.",
        ] {
            assert!(!m.requests_reader(p), "{p}");
        }
        let top = m.next_words("The sun was", 5);
        assert_eq!(top.len(), 5);
        assert!(top.iter().all(|(_, p)| p.is_finite() && *p > 0.0));
        assert!(top.windows(2).all(|w| w[0].1 >= w[1].1));
    }
    #[test]
    fn interest_ranking_matches_shipped_prompts() {
        assert!(matches!(
            model().unwrap().shared_activity_verb(),
            Some("like" | "enjoy")
        ));
        let m = model().unwrap();
        assert_eq!(m.alternative_question(), Some("What would you rather do?"));
        assert_eq!(m.interest_verb(false), Some("enjoy"));
        assert_eq!(m.interest_verb(true), Some("like"));
    }
    #[test]
    fn odd_offset_across_scale_boundary() {
        let m = Matrix {
            full: vec![],
            packed: vec![0x98; 33],
            scales: vec![1., 3.],
        };
        let mut out = [0.; 3];
        m.accumulate(63, 2., &mut out);
        assert_eq!(out, [4., 6., 12.]);
    }
}
