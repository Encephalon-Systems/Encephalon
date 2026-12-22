//! Sermo: Lexi's conversational language model, the replacement for Lingua.
//!
//! A small decoder-only transformer (pre-LayerNorm, learned positions, causal
//! multi-head attention, tanh-GELU feed-forward, output tied to the token
//! embedding) trained by `lexi_test`'s `train_sermo` on licensed open dialogue
//! plus Lexi's own synthetic plan conversations (experiments/sermo/README.md).
//!
//! This file is the WHOLE runtime: plain Rust, no ML dependency, weights read
//! from `experiments/sermo/sermo.bin` (half precision, expanded to f32 in
//! RAM). `lexi_test`'s `sermo_parity` checks these logits against the Burn
//! model that was trained, because every mistake here would be silent.
//!
//! Sermo never speaks for itself. Lexi asks it for a reply only where the
//! rules were silent or had a stock reply; the reply is read back as a plan
//! (`answer::speech::plan_of`) for the engine to write, or, where no plan
//! fits, every sentence is validated by the grammar engine and the guards in
//! `answer::sermo_reply` before it is said.

pub mod heads;
pub mod vocab;

use std::path::Path;
use std::sync::OnceLock;

pub use vocab::Vocab;
use vocab::{END, LEXI, USER};

pub const MAGIC: &[u8; 8] = b"SERMO\x00\x01\x00";

/// The architecture, stored in the weight file's header.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Config {
    pub vocab: usize,
    pub d_model: usize,
    pub layers: usize,
    pub heads: usize,
    pub d_ff: usize,
    pub context: usize,
}

impl Config {
    /// Parameter tensors in file order, with their shapes. The trainer's
    /// exporter writes exactly this list.
    pub fn tensors(&self) -> Vec<(String, Vec<usize>)> {
        let (d, f) = (self.d_model, self.d_ff);
        let mut out = vec![("tok_emb".into(), vec![self.vocab, d]), ("pos_emb".into(), vec![self.context, d])];
        for l in 0..self.layers {
            for (name, shape) in [
                ("ln1_g", vec![d]),
                ("ln1_b", vec![d]),
                ("wqkv", vec![d, 3 * d]),
                ("bqkv", vec![3 * d]),
                ("wo", vec![d, d]),
                ("bo", vec![d]),
                ("ln2_g", vec![d]),
                ("ln2_b", vec![d]),
                ("w1", vec![d, f]),
                ("b1", vec![f]),
                ("w2", vec![f, d]),
                ("b2", vec![d]),
            ] {
                out.push((format!("layer{l}.{name}"), shape));
            }
        }
        out.push(("lnf_g".into(), vec![d]));
        out.push(("lnf_b".into(), vec![d]));
        out
    }

    pub fn parameters(&self) -> usize {
        self.tensors().iter().map(|(_, s)| s.iter().product::<usize>()).sum()
    }
}

struct Layer {
    ln1_g: Vec<f32>,
    ln1_b: Vec<f32>,
    wqkv: Vec<f32>,
    bqkv: Vec<f32>,
    wo: Vec<f32>,
    bo: Vec<f32>,
    ln2_g: Vec<f32>,
    ln2_b: Vec<f32>,
    w1: Vec<f32>,
    b1: Vec<f32>,
    w2: Vec<f32>,
    b2: Vec<f32>,
}

pub struct Model {
    pub config: Config,
    pub vocab: Vocab,
    tok_emb: Vec<f32>,
    pos_emb: Vec<f32>,
    layers: Vec<Layer>,
    lnf_g: Vec<f32>,
    lnf_b: Vec<f32>,
}

/// IEEE half to single precision (the weight file's storage format).
pub fn f16_to_f32(h: u16) -> f32 {
    let sign = ((h >> 15) as u32) << 31;
    let exp = ((h >> 10) & 0x1f) as u32;
    let frac = (h & 0x3ff) as u32;
    let bits = match (exp, frac) {
        (0, 0) => sign,
        (0, _) => {
            // Subnormal: normalise.
            let mut e = 127 - 15 + 1;
            let mut f = frac;
            while f & 0x400 == 0 {
                f <<= 1;
                e -= 1;
            }
            sign | ((e as u32) << 23) | ((f & 0x3ff) << 13)
        }
        (0x1f, 0) => sign | 0x7f80_0000,
        (0x1f, _) => sign | 0x7fc0_0000,
        _ => sign | ((exp + 127 - 15) << 23) | (frac << 13),
    };
    f32::from_bits(bits)
}

/// Single to half precision, round to nearest even (used by the exporter).
pub fn f32_to_f16(x: f32) -> u16 {
    let bits = x.to_bits();
    let sign = ((bits >> 16) & 0x8000) as u16;
    let exp = ((bits >> 23) & 0xff) as i32;
    let frac = bits & 0x7f_ffff;
    if exp == 0xff {
        return sign | 0x7c00 | if frac != 0 { 0x200 } else { 0 };
    }
    let e = exp - 127 + 15;
    if e >= 0x1f {
        return sign | 0x7c00;
    }
    if e <= 0 {
        if e < -10 {
            return sign;
        }
        let m = frac | 0x80_0000;
        let shift = (14 - e) as u32;
        let half = 1u32 << (shift - 1);
        let mut v = m >> shift;
        let rest = m & ((1 << shift) - 1);
        if rest > half || (rest == half && v & 1 == 1) {
            v += 1;
        }
        return sign | v as u16;
    }
    let mut v = ((e as u32) << 10) | (frac >> 13);
    let rest = frac & 0x1fff;
    if rest > 0x1000 || (rest == 0x1000 && v & 1 == 1) {
        v += 1;
    }
    sign | v as u16
}

struct Reader<'a> {
    bytes: &'a [u8],
    at: usize,
}

impl Reader<'_> {
    fn take(&mut self, n: usize) -> Option<&[u8]> {
        let s = self.bytes.get(self.at..self.at + n)?;
        self.at += n;
        Some(s)
    }
    fn u32(&mut self) -> Option<u32> {
        Some(u32::from_le_bytes(self.take(4)?.try_into().ok()?))
    }
    fn halves(&mut self, n: usize) -> Option<Vec<f32>> {
        let raw = self.take(2 * n)?;
        Some(raw.chunks_exact(2).map(|b| f16_to_f32(u16::from_le_bytes([b[0], b[1]]))).collect())
    }
}

/// One sequence's attention cache: keys and values per layer, position-major.
#[derive(Clone)]
pub struct Cache {
    keys: Vec<Vec<f32>>,
    values: Vec<Vec<f32>>,
    len: usize,
}

impl Cache {
    pub fn len(&self) -> usize {
        self.len
    }
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }
}

fn layer_norm(x: &[f32], g: &[f32], b: &[f32], out: &mut [f32]) {
    let n = x.len() as f32;
    let mean = x.iter().sum::<f32>() / n;
    let var = x.iter().map(|v| (v - mean) * (v - mean)).sum::<f32>() / n;
    let inv = 1.0 / (var + 1e-5).sqrt();
    for i in 0..x.len() {
        out[i] = (x[i] - mean) * inv * g[i] + b[i];
    }
}

fn gelu(x: f32) -> f32 {
    const C: f32 = 0.797_884_6; // sqrt(2/pi)
    0.5 * x * (1.0 + (C * (x + 0.044_715 * x * x * x)).tanh())
}

/// rows[r] · W + bias for every row, W stored [d_in, d_out] row-major. Each
/// weight row is read once for all rows, and output columns are split across
/// threads, so a beam of several hypotheses costs about one.
fn matmul(rows: &[Vec<f32>], w: &[f32], bias: &[f32], d_out: usize) -> Vec<Vec<f32>> {
    let d_in = w.len() / d_out;
    let mut out: Vec<Vec<f32>> = rows.iter().map(|_| bias.to_vec()).collect();
    let threads = std::thread::available_parallelism().map_or(1, |n| n.get()).clamp(1, 8);
    let work = rows.len() * d_in * d_out;
    if threads == 1 || work < 1 << 18 {
        for i in 0..d_in {
            let wrow = &w[i * d_out..(i + 1) * d_out];
            for (r, x) in rows.iter().enumerate() {
                let xi = x[i];
                if xi == 0.0 {
                    continue;
                }
                for (y, wv) in out[r].iter_mut().zip(wrow) {
                    *y += xi * wv;
                }
            }
        }
        return out;
    }
    let chunk = d_out.div_ceil(threads);
    let parts: Vec<Vec<Vec<f32>>> = std::thread::scope(|s| {
        let handles: Vec<_> = (0..threads)
            .map(|t| {
                let (lo, hi) = (t * chunk, ((t + 1) * chunk).min(d_out));
                s.spawn(move || {
                    let mut part: Vec<Vec<f32>> = rows.iter().map(|_| bias[lo..hi].to_vec()).collect();
                    for i in 0..d_in {
                        let wrow = &w[i * d_out + lo..i * d_out + hi];
                        for (r, x) in rows.iter().enumerate() {
                            let xi = x[i];
                            if xi == 0.0 {
                                continue;
                            }
                            for (y, wv) in part[r].iter_mut().zip(wrow) {
                                *y += xi * wv;
                            }
                        }
                    }
                    part
                })
            })
            .collect();
        handles.into_iter().map(|h| h.join().expect("matmul thread")).collect()
    });
    for (t, part) in parts.into_iter().enumerate() {
        let lo = t * chunk;
        for (r, p) in part.into_iter().enumerate() {
            out[r][lo..lo + p.len()].copy_from_slice(&p);
        }
    }
    out
}

/// A hypothesis during beam search.
#[derive(Clone)]
struct Beam {
    cache: Cache,
    tokens: Vec<u32>,
    logprob: f32,
    next: Vec<f32>,
}

/// A finished reply with its mean log-probability per token.
#[derive(Debug, Clone, PartialEq)]
pub struct Candidate {
    pub text: String,
    pub score: f32,
}

impl Model {
    pub fn from_bytes(bytes: &[u8]) -> Option<Model> {
        let mut r = Reader { bytes, at: 0 };
        if r.take(8)? != MAGIC {
            return None;
        }
        let mut field = || r.u32().map(|v| v as usize);
        let config = Config {
            vocab: field()?,
            d_model: field()?,
            layers: field()?,
            heads: field()?,
            d_ff: field()?,
            context: field()?,
        };
        let mut tokens = Vec::with_capacity(config.vocab);
        for _ in 0..config.vocab {
            let n = r.u32()? as usize;
            tokens.push(String::from_utf8(r.take(n)?.to_vec()).ok()?);
        }
        let mut tensors = Vec::new();
        for (_, shape) in config.tensors() {
            tensors.push(r.halves(shape.iter().product())?);
        }
        if r.at != bytes.len() {
            return None;
        }
        let mut it = tensors.into_iter();
        let mut next = || it.next().expect("tensor count follows the config");
        let (tok_emb, pos_emb) = (next(), next());
        let layers = (0..config.layers)
            .map(|_| Layer {
                ln1_g: next(),
                ln1_b: next(),
                wqkv: next(),
                bqkv: next(),
                wo: next(),
                bo: next(),
                ln2_g: next(),
                ln2_b: next(),
                w1: next(),
                b1: next(),
                w2: next(),
                b2: next(),
            })
            .collect();
        let (lnf_g, lnf_b) = (next(), next());
        Some(Model { config, vocab: Vocab::new(tokens), tok_emb, pos_emb, layers, lnf_g, lnf_b })
    }

    pub fn load(path: &Path) -> Option<Model> {
        Model::from_bytes(&std::fs::read(path).ok()?)
    }

    pub fn empty_cache(&self) -> Cache {
        Cache { keys: vec![Vec::new(); self.config.layers], values: vec![Vec::new(); self.config.layers], len: 0 }
    }

    /// Feed one token to each cache (`steps[i]` goes to `caches[i]`) and return
    /// the next-token log-probabilities for each. All rows share each weight
    /// read. Returns None if a cache is full.
    pub fn step(&self, caches: &mut [&mut Cache], steps: &[u32]) -> Option<Vec<Vec<f32>>> {
        Some(self.step_hidden(caches, steps)?.iter().map(|h| self.log_probs(h)).collect())
    }

    /// As `step`, but the final (normalised) hidden state of each row.
    pub fn step_hidden(&self, caches: &mut [&mut Cache], steps: &[u32]) -> Option<Vec<Vec<f32>>> {
        let c = self.config;
        let (d, heads) = (c.d_model, c.heads);
        let hd = d / heads;
        let mut x: Vec<Vec<f32>> = Vec::with_capacity(steps.len());
        for (cache, &tok) in caches.iter().zip(steps) {
            if cache.len >= c.context || tok as usize >= c.vocab {
                return None;
            }
            let (t, p) = (tok as usize * d, cache.len * d);
            x.push((0..d).map(|i| self.tok_emb[t + i] + self.pos_emb[p + i]).collect());
        }
        let mut normed: Vec<Vec<f32>> = vec![vec![0.0; d]; x.len()];
        for (li, layer) in self.layers.iter().enumerate() {
            for (n, xi) in normed.iter_mut().zip(&x) {
                layer_norm(xi, &layer.ln1_g, &layer.ln1_b, n);
            }
            let qkv = matmul(&normed, &layer.wqkv, &layer.bqkv, 3 * d);
            let mut att: Vec<Vec<f32>> = Vec::with_capacity(x.len());
            for (cache, row) in caches.iter_mut().zip(&qkv) {
                cache.keys[li].extend_from_slice(&row[d..2 * d]);
                cache.values[li].extend_from_slice(&row[2 * d..3 * d]);
                let len = cache.keys[li].len() / d;
                let scale = 1.0 / (hd as f32).sqrt();
                let mut out = vec![0.0f32; d];
                let mut scores = vec![0.0f32; len];
                for h in 0..heads {
                    let q = &row[h * hd..(h + 1) * hd];
                    for (pos, s) in scores.iter_mut().enumerate() {
                        let k = &cache.keys[li][pos * d + h * hd..pos * d + (h + 1) * hd];
                        *s = q.iter().zip(k).map(|(a, b)| a * b).sum::<f32>() * scale;
                    }
                    let max = scores.iter().copied().fold(f32::NEG_INFINITY, f32::max);
                    let mut z = 0.0;
                    for s in scores.iter_mut() {
                        *s = (*s - max).exp();
                        z += *s;
                    }
                    for (pos, s) in scores.iter().enumerate() {
                        let w = s / z;
                        let v = &cache.values[li][pos * d + h * hd..pos * d + (h + 1) * hd];
                        for (o, vv) in out[h * hd..(h + 1) * hd].iter_mut().zip(v) {
                            *o += w * vv;
                        }
                    }
                }
                att.push(out);
            }
            let proj = matmul(&att, &layer.wo, &layer.bo, d);
            for (xi, p) in x.iter_mut().zip(&proj) {
                for (a, b) in xi.iter_mut().zip(p) {
                    *a += b;
                }
            }
            for (n, xi) in normed.iter_mut().zip(&x) {
                layer_norm(xi, &layer.ln2_g, &layer.ln2_b, n);
            }
            let mut hidden = matmul(&normed, &layer.w1, &layer.b1, c.d_ff);
            for h in hidden.iter_mut() {
                for v in h.iter_mut() {
                    *v = gelu(*v);
                }
            }
            let ff = matmul(&hidden, &layer.w2, &layer.b2, d);
            for (xi, f) in x.iter_mut().zip(&ff) {
                for (a, b) in xi.iter_mut().zip(f) {
                    *a += b;
                }
            }
        }
        for cache in caches.iter_mut() {
            cache.len += 1;
        }
        Some(
            x.iter()
                .map(|xi| {
                    let mut n = vec![0.0; d];
                    layer_norm(xi, &self.lnf_g, &self.lnf_b, &mut n);
                    n
                })
                .collect(),
        )
    }

    /// The mean final hidden state over a user turn: a summary of what was
    /// said, read by the routing head.
    pub fn pooled(&self, text: &str) -> Option<Vec<f32>> {
        let mut ids = vec![USER];
        ids.extend(self.vocab.encode(text));
        ids.truncate(self.config.context);
        let mut cache = self.empty_cache();
        let mut sum = vec![0.0f32; self.config.d_model];
        for &t in &ids {
            let h = self.step_hidden(&mut [&mut cache], &[t])?.pop()?;
            for (s, v) in sum.iter_mut().zip(h) {
                *s += v;
            }
        }
        let n = ids.len() as f32;
        Some(sum.into_iter().map(|v| v / n).collect())
    }

    /// The mean input embedding of some words (their word-start tokens and
    /// pieces alike), or zeros for none.
    pub fn embedding_mean(&self, words: &[&str]) -> Vec<f32> {
        let d = self.config.d_model;
        let mut sum = vec![0.0f32; d];
        let mut n = 0;
        for w in words {
            for id in self.vocab.encode(w) {
                for (s, v) in sum.iter_mut().zip(&self.tok_emb[id as usize * d..(id as usize + 1) * d]) {
                    *s += v;
                }
                n += 1;
            }
        }
        sum.into_iter().map(|v| v / n.max(1) as f32).collect()
    }

    /// Log-softmax of the tied output layer.
    fn log_probs(&self, h: &[f32]) -> Vec<f32> {
        let d = self.config.d_model;
        let logits: Vec<f32> = self.tok_emb.chunks_exact(d).map(|e| e.iter().zip(h).map(|(a, b)| a * b).sum()).collect();
        let max = logits.iter().copied().fold(f32::NEG_INFINITY, f32::max);
        let z = logits.iter().map(|l| (l - max).exp()).sum::<f32>().ln() + max;
        logits.into_iter().map(|l| l - z).collect()
    }

    /// The token sequence for a turn: an optional previous Lexi reply for
    /// context, the user's turn, then Lexi's role mark (what follows is the
    /// reply).
    pub fn prompt(&self, previous: Option<&str>, input: &str) -> Vec<u32> {
        let mut ids = Vec::new();
        if let Some(p) = previous.filter(|p| !p.trim().is_empty()) {
            ids.push(LEXI);
            ids.extend(self.vocab.encode(p));
        }
        ids.push(USER);
        ids.extend(self.vocab.encode(input));
        ids.push(LEXI);
        // Keep the END of an over-long prompt: the turn matters most.
        let room = self.config.context.saturating_sub(40);
        if ids.len() > room {
            let cut = ids.len() - room;
            ids.drain(..cut);
        }
        ids
    }

    /// Run a prompt into a fresh cache; the log-probabilities of what follows.
    pub fn prefill(&self, prompt: &[u32]) -> Option<(Cache, Vec<f32>)> {
        let mut cache = self.empty_cache();
        let mut last = None;
        for &t in prompt {
            last = self.step(&mut [&mut cache], &[t])?.pop();
        }
        Some((cache, last?))
    }

    /// Mean log-probability per token of `reply` (and its end) after `prompt`.
    pub fn score(&self, prompt: &[u32], reply: &str) -> Option<f32> {
        let (cache, next) = self.prefill(prompt)?;
        self.score_from(&cache, &next, reply)
    }

    /// Score several replies to one prompt, reading the prompt once.
    pub fn score_all(&self, prompt: &[u32], replies: &[&str]) -> Option<Vec<f32>> {
        let (cache, next) = self.prefill(prompt)?;
        replies.iter().map(|r| self.score_from(&cache, &next, r)).collect()
    }

    fn score_from(&self, cache: &Cache, next: &[f32], reply: &str) -> Option<f32> {
        let (mut cache, mut next) = (cache.clone(), next.to_vec());
        let mut ids = self.vocab.encode(reply);
        ids.push(USER);
        let mut total = 0.0;
        for (i, &t) in ids.iter().enumerate() {
            // The reply may end with any turn boundary, not just <user>.
            total += if i + 1 == ids.len() { logsumexp(&[next[USER as usize], next[END as usize]]) } else { next[t as usize] };
            if i + 1 < ids.len() {
                next = self.step(&mut [&mut cache], &[t])?.pop()?;
            }
        }
        Some(total / ids.len() as f32)
    }

    /// Beam search for replies. Returns finished replies, best first, scored
    /// by mean log-probability per token. A 3-gram never repeats within a
    /// reply (small models loop).
    pub fn replies(&self, prompt: &[u32], width: usize, max_tokens: usize) -> Vec<Candidate> {
        let Some((cache, next)) = self.prefill(prompt) else { return Vec::new() };
        let mut beams = vec![Beam { cache, tokens: Vec::new(), logprob: 0.0, next }];
        let mut done: Vec<Candidate> = Vec::new();
        for _ in 0..max_tokens {
            let mut options: Vec<(usize, u32, f32)> = Vec::new();
            for (b, beam) in beams.iter().enumerate() {
                let mut ranked: Vec<(u32, f32)> = beam.next.iter().enumerate().map(|(i, &l)| (i as u32, l)).collect();
                ranked.sort_unstable_by(|a, b| b.1.total_cmp(&a.1));
                for &(tok, lp) in ranked.iter().take(width * 2) {
                    if repeats_trigram(&beam.tokens, tok) {
                        continue;
                    }
                    options.push((b, tok, beam.logprob + lp));
                }
            }
            options.sort_unstable_by(|a, b| b.2.total_cmp(&a.2));
            let mut kept: Vec<(usize, u32, f32)> = Vec::new();
            for (b, tok, lp) in options {
                if kept.len() >= width {
                    break;
                }
                if matches!(tok, USER | LEXI | END) {
                    let beam = &beams[b];
                    if !beam.tokens.is_empty() {
                        let n = beam.tokens.len() + 1;
                        done.push(Candidate { text: self.vocab.decode(&beam.tokens), score: lp / n as f32 });
                    }
                    continue;
                }
                if (tok as usize) < vocab::SPECIALS.len() {
                    continue;
                }
                kept.push((b, tok, lp));
            }
            if kept.is_empty() || done.len() >= width {
                break;
            }
            let mut next_beams: Vec<Beam> = kept
                .iter()
                .map(|&(b, tok, lp)| {
                    let mut beam = beams[b].clone();
                    beam.tokens.push(tok);
                    beam.logprob = lp;
                    beam
                })
                .collect();
            let toks: Vec<u32> = kept.iter().map(|k| k.1).collect();
            let mut refs: Vec<&mut Cache> = next_beams.iter_mut().map(|b| &mut b.cache).collect();
            let Some(nexts) = self.step(&mut refs, &toks) else { break };
            for (beam, n) in next_beams.iter_mut().zip(nexts) {
                beam.next = n;
            }
            beams = next_beams;
        }
        done.sort_by(|a, b| b.score.total_cmp(&a.score));
        done.dedup_by(|a, b| a.text == b.text);
        done
    }

    /// The single most likely reply (greedy).
    pub fn reply(&self, previous: Option<&str>, input: &str) -> Option<String> {
        let prompt = self.prompt(previous, input);
        self.replies(&prompt, 1, 40).into_iter().next().map(|c| c.text)
    }

    /// Which continuation of `prefix` the model prefers, as Lexi's reply to
    /// `input`: the index into `options`. Each option is scored by the total
    /// log-probability of the tokens it adds. Used for wording the engine
    /// leaves open ("like" or "enjoy"), never for content.
    pub fn prefer(&self, input: &str, prefix: &str, options: &[&str]) -> Option<usize> {
        let mut prompt = self.prompt(None, input);
        let base = self.vocab.encode(prefix);
        prompt.extend(&base);
        let (cache, next) = self.prefill(&prompt)?;
        let mut best: Option<(usize, f32)> = None;
        for (i, option) in options.iter().enumerate() {
            let ids = self.vocab.encode(&format!("{prefix}{option}"));
            let shared = ids.iter().zip(&base).take_while(|(a, b)| a == b).count();
            if shared != base.len() || ids.len() == shared {
                return None; // the option re-tokenised the prefix: not comparable
            }
            let mut c = cache.clone();
            let mut lp = next.clone();
            let mut total = 0.0;
            for (k, &t) in ids[shared..].iter().enumerate() {
                total += lp[t as usize];
                if k + 1 < ids.len() - shared {
                    lp = self.step(&mut [&mut c], &[t])?.pop()?;
                }
            }
            if best.is_none_or(|(_, b)| total > b) {
                best = Some((i, total));
            }
        }
        best.map(|(i, _)| i)
    }
}

fn logsumexp(xs: &[f32]) -> f32 {
    let max = xs.iter().copied().fold(f32::NEG_INFINITY, f32::max);
    max + xs.iter().map(|x| (x - max).exp()).sum::<f32>().ln()
}

fn repeats_trigram(tokens: &[u32], next: u32) -> bool {
    let n = tokens.len();
    if n < 2 {
        return false;
    }
    let (a, b) = (tokens[n - 2], tokens[n - 1]);
    tokens.windows(3).any(|w| w == [a, b, next])
}

/// The shipped model, loaded once from the checkout. None when the weight
/// file is missing or does not parse (Lexi then runs on its rules alone).
/// The weights are built into the binary, so Sermo is Lexi's speaker
/// wherever `lexi` runs — a copied or installed binary does not quietly
/// fall back to the rules alone. Retraining rewrites sermo.bin, and Cargo
/// rebuilds whatever embeds it.
pub static WEIGHTS: &[u8] = include_bytes!("../../../../experiments/sermo/sermo.bin");

pub fn model() -> Option<&'static Model> {
    static MODEL: OnceLock<Option<Model>> = OnceLock::new();
    MODEL.get_or_init(|| Model::from_bytes(WEIGHTS)).as_ref()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn half_precision_round_trips() {
        for x in [0.0f32, 1.0, -2.5, 0.000_061_035_156, 65504.0, 1e-7, -0.333_251_95] {
            let back = f16_to_f32(f32_to_f16(x));
            assert!((back - x).abs() <= x.abs() * 1e-3 + 1e-7, "{x} -> {back}");
        }
        assert!(f16_to_f32(f32_to_f16(1e6)).is_infinite());
    }

    #[test]
    fn trigram_blocking() {
        assert!(repeats_trigram(&[5, 6, 7, 5, 6], 7));
        assert!(!repeats_trigram(&[5, 6, 7, 5, 6], 8));
    }
}
