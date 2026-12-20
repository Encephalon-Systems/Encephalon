//! Two small heads over Sermo's features, fitted by `lexi_test`'s
//! `sermo_heads` (same training prompts and held-out splits as Lingua's
//! engines.py and evidence.py, which they replace).
//!
//! * ROUTING ranks Lexi's handlers for a turn (passage reading, plan
//!   explanations, a suspended question, the general path) from Sermo's
//!   pooled hidden state plus counts of the training prompts' words. The
//!   handlers still check applicability; the order only says who tries first.
//! * EVIDENCE ranks a passage sentence's support for a question and option:
//!   five symbolic features (coverage of the question and the option, word
//!   order, first-word agreement, matching negation) plus the cosine of
//!   Sermo's mean embeddings. A score orders citations; it is never a verdict.

use std::sync::OnceLock;

use super::Model;

pub const ENGINES: [&str; 4] = ["disciplina", "logos", "dialogos", "default"];
pub const HEADS_MAGIC: &[u8; 8] = b"SRMHEAD1";
pub const EVIDENCE_FEATURES: usize = 6;

pub struct Heads {
    pub terms: Vec<String>,
    /// [features x 4], row-major; features = pooled (d) + bias + term counts.
    pub route: Vec<f32>,
    pub evidence: Vec<f32>,
}

impl Heads {
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut out = HEADS_MAGIC.to_vec();
        let terms = self.terms.join(" ");
        out.extend((terms.len() as u32).to_le_bytes());
        out.extend(terms.as_bytes());
        for v in [&self.route, &self.evidence] {
            out.extend((v.len() as u32).to_le_bytes());
            for x in v.iter() {
                out.extend(x.to_le_bytes());
            }
        }
        out
    }

    pub fn from_bytes(b: &[u8]) -> Option<Heads> {
        if b.get(..8)? != HEADS_MAGIC {
            return None;
        }
        let mut at = 8;
        let u32_at = |at: &mut usize| -> Option<usize> {
            let v = u32::from_le_bytes(b.get(*at..*at + 4)?.try_into().ok()?) as usize;
            *at += 4;
            Some(v)
        };
        let n = u32_at(&mut at)?;
        let terms = std::str::from_utf8(b.get(at..at + n)?).ok()?.split_whitespace().map(str::to_owned).collect();
        at += n;
        let floats = |at: &mut usize| -> Option<Vec<f32>> {
            let n = u32_at(at)?;
            let raw = b.get(*at..*at + 4 * n)?;
            *at += 4 * n;
            Some(raw.chunks_exact(4).map(|c| f32::from_le_bytes(c.try_into().unwrap())).collect())
        };
        let route = floats(&mut at)?;
        let evidence = floats(&mut at)?;
        (at == b.len() && evidence.len() == EVIDENCE_FEATURES).then_some(Heads { terms, route, evidence })
    }
}

fn words(text: &str) -> Vec<String> {
    text.to_lowercase()
        .replace('\u{2019}', "'")
        .split(|c: char| !c.is_ascii_lowercase() && c != '\'')
        .filter(|w| !w.is_empty())
        .map(str::to_owned)
        .collect()
}

/// The routing features of a turn: Sermo's pooled state, a bias, and how
/// often each training term occurs.
pub fn route_features(model: &Model, text: &str, terms: &[String]) -> Option<Vec<f32>> {
    let lower = text.to_lowercase();
    let mut x = model.pooled(&lower)?;
    x.push(1.0);
    let ws = words(&lower);
    x.extend(terms.iter().map(|t| ws.iter().filter(|w| *w == t).count() as f32));
    Some(x)
}

/// The words the evidence features compare: question words without the
/// frame ("what", "did", "which statement is true").
fn content(text: &str) -> Vec<String> {
    const FRAME: [&str; 12] = ["a", "an", "the", "what", "who", "did", "does", "which", "statement", "is", "true", ""];
    text.to_lowercase()
        .split(|c: char| !c.is_ascii_alphabetic())
        .filter(|w| !FRAME.contains(w))
        .map(str::to_owned)
        .collect()
}

pub fn evidence_features(model: &Model, question: &str, choice: &str, sentence: &str) -> Vec<f32> {
    let (q, c, s) = (content(question), content(choice), content(sentence));
    let coverage = |v: &[String]| v.iter().filter(|w| s.contains(w)).count() as f32 / v.len().max(1) as f32;
    let target: Vec<String> = q.iter().chain(&c).cloned().collect();
    let positions: Vec<usize> = target.iter().filter_map(|w| s.iter().position(|v| v == w)).collect();
    let negative = |v: &[String]| v.iter().any(|w| w == "not" || w == "never");
    fn refs(v: &[String]) -> Vec<&str> {
        v.iter().map(String::as_str).collect()
    }
    let (a, b) = (model.embedding_mean(&refs(&target)), model.embedding_mean(&refs(&s)));
    let dot: f32 = a.iter().zip(&b).map(|(x, y)| x * y).sum();
    let norm = |v: &[f32]| v.iter().map(|x| x * x).sum::<f32>().sqrt().max(1e-6);
    vec![
        coverage(&q),
        coverage(&c),
        f32::from(positions.is_sorted()),
        f32::from(!s.is_empty() && s.first() == target.first()),
        f32::from(negative(&s) == negative(&target)),
        dot / (norm(&a) * norm(&b)),
    ]
}

pub fn heads() -> Option<&'static Heads> {
    static HEADS: OnceLock<Option<Heads>> = OnceLock::new();
    HEADS
        .get_or_init(|| {
            let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../experiments/sermo/heads.bin");
            Heads::from_bytes(&std::fs::read(path).ok()?)
        })
        .as_ref()
}

impl Model {
    /// Lexi's handlers, most suitable first. Falls back to a fixed order when
    /// the heads are missing or do not match this model.
    pub fn engine_order(&self, text: &str) -> [&'static str; 4] {
        const FALLBACK: [&str; 4] = ["disciplina", "dialogos", "logos", "default"];
        let Some(h) = heads() else { return FALLBACK };
        let Some(x) = route_features(self, text, &h.terms) else { return FALLBACK };
        if x.len() * 4 != h.route.len() {
            return FALLBACK;
        }
        let mut scores = [0f32; 4];
        for (xi, row) in x.iter().zip(h.route.chunks_exact(4)) {
            for (s, w) in scores.iter_mut().zip(row) {
                *s += xi * w;
            }
        }
        let mut order = [0, 1, 2, 3];
        order.sort_by(|&a, &b| scores[b].total_cmp(&scores[a]));
        order.map(|i| ENGINES[i])
    }

    /// Pairwise relevance of a passage sentence to a question and option.
    /// Higher is more relevant; only the ORDER means anything.
    pub fn relevance(&self, question: &str, choice: &str, sentence: &str) -> f32 {
        let x = evidence_features(self, question, choice, sentence);
        match heads() {
            Some(h) => x.iter().zip(&h.evidence).map(|(a, b)| a * b).sum(),
            None => x.iter().sum(),
        }
    }
}
