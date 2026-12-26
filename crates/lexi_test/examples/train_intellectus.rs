//! Train Intellectus, the English-comprehension model, on the GPU.
//!
//!     cargo run --release -p lexi_test --example intellectus_data
//!     cargo run --release -p lexi_test --example train_intellectus --features intellectus-gpu
//!
//! Reads `data/intellectus/{train,valid}.u16` and `vocab.txt`. Settings come
//! from the environment (defaults in `Settings::from_env`): INTELLECTUS_STEPS,
//! _BATCH, _LR, _D, _LAYERS, _HEADS, _FF, _EVERY (validation and export
//! interval), _RESUME (a Burn checkpoint to continue from), _START_FROM (an
//! exported file; a model with k times its layers grows from it, see
//! `imported`).
//!
//! The loss counts only the reading: every target up to and including
//! `<read>` is padding. At each validation the model is exported to
//! `data/intellectus/intellectus.bin` (f16) and `intellectus8.bin` (8-bit)
//! when its held-out loss is the best so far, after the reference forward
//! pass in `lexi_test::intellectus` has agreed with Burn on a held-out
//! example (a mismatch aborts).

use std::path::PathBuf;
use std::time::Instant;

use burn::module::{AutodiffModule, Module};
use burn::nn::loss::CrossEntropyLossConfig;
use burn::nn::{Embedding, EmbeddingConfig, Initializer, LayerNorm, LayerNormConfig, Linear, LinearConfig};
use burn::optim::{AdamWConfig, GradientsParams, Optimizer};
use burn::record::{BinFileRecorder, FullPrecisionSettings, Recorder};
use burn::tensor::activation::{gelu_approximate, softmax};
use burn::tensor::backend::Backend;
use burn::tensor::{Bool, Int, Tensor, TensorData};

use lexi_test::intellectus::{to_bytes, Config, Model as Reference};

#[cfg(feature = "intellectus-gpu")]
type Base = burn::backend::Vulkan;
#[cfg(not(feature = "intellectus-gpu"))]
type Base = burn::backend::NdArray;
type Train = burn::backend::Autodiff<Base>;

const CONTEXT: usize = 256;
type Row = [u16; CONTEXT + 1];

#[derive(Module, Debug)]
struct Block<B: Backend> {
    ln1: LayerNorm<B>,
    qkv: Linear<B>,
    out: Linear<B>,
    ln2: LayerNorm<B>,
    fc1: Linear<B>,
    fc2: Linear<B>,
}

#[derive(Module, Debug)]
struct Intellectus<B: Backend> {
    tok: Embedding<B>,
    pos: Embedding<B>,
    blocks: Vec<Block<B>>,
    lnf: LayerNorm<B>,
    heads: usize,
}

impl<B: Backend> Intellectus<B> {
    fn new(c: &Config, device: &B::Device) -> Self {
        let init = Initializer::Normal { mean: 0.0, std: 0.02 };
        let resid = Initializer::Normal { mean: 0.0, std: 0.02 / (2.0 * c.layers as f64).sqrt() };
        let d = c.d_model;
        let linear = |i, o, init: &Initializer| LinearConfig::new(i, o).with_initializer(init.clone()).init(device);
        Intellectus {
            tok: EmbeddingConfig::new(c.vocab, d).with_initializer(init.clone()).init(device),
            pos: EmbeddingConfig::new(c.context, d).with_initializer(init.clone()).init(device),
            blocks: (0..c.layers)
                .map(|_| Block {
                    ln1: LayerNormConfig::new(d).init(device),
                    qkv: linear(d, 3 * d, &init),
                    out: linear(d, d, &resid),
                    ln2: LayerNormConfig::new(d).init(device),
                    fc1: linear(d, c.d_ff, &init),
                    fc2: linear(c.d_ff, d, &resid),
                })
                .collect(),
            lnf: LayerNormConfig::new(d).init(device),
            heads: c.heads,
        }
    }

    /// Logits [batch*time, vocab] for tokens [batch, time].
    fn forward(&self, tokens: Tensor<B, 2, Int>) -> Tensor<B, 2> {
        let [b, t] = tokens.dims();
        let device = tokens.device();
        let positions = Tensor::<B, 1, Int>::arange(0..t as i64, &device).reshape([1, t]).repeat_dim(0, b);
        let mut x = self.tok.forward(tokens) + self.pos.forward(positions);
        let d = x.dims()[2];
        let (h, hd) = (self.heads, d / self.heads);
        let future = Tensor::<B, 2, Bool>::tril_mask([t, t], 0, &device).reshape([1, 1, t, t]);
        for block in &self.blocks {
            let qkv = block.qkv.forward(block.ln1.forward(x.clone()));
            let split = |i: usize| qkv.clone().narrow(2, i * d, d).reshape([b, t, h, hd]).swap_dims(1, 2);
            let (q, k, v) = (split(0), split(1), split(2));
            let scores = q.matmul(k.transpose()) * (1.0 / (hd as f64).sqrt());
            let scores = scores.mask_fill(future.clone().expand([b, h, t, t]), -1e9);
            let att = softmax(scores, 3).matmul(v).swap_dims(1, 2).reshape([b, t, d]);
            x = x + block.out.forward(att);
            x = x.clone() + block.fc2.forward(gelu_approximate(block.fc1.forward(block.ln2.forward(x))));
        }
        let x = self.lnf.forward(x).reshape([b * t, d]);
        x.matmul(self.tok.weight.val().transpose())
    }
}

struct Settings {
    steps: usize,
    batch: usize,
    lr: f64,
    every: usize,
    config: Config,
    resume: Option<PathBuf>,
}

impl Settings {
    fn from_env() -> Self {
        let get = |k: &str, d: usize| std::env::var(format!("INTELLECTUS_{k}")).ok().and_then(|v| v.parse().ok()).unwrap_or(d);
        let d_model = get("D", 512);
        Settings {
            steps: get("STEPS", 40_000),
            batch: get("BATCH", 32),
            lr: std::env::var("INTELLECTUS_LR").ok().and_then(|v| v.parse().ok()).unwrap_or(3e-4),
            every: get("EVERY", 2_000),
            config: Config {
                vocab: 0,
                d_model,
                layers: get("LAYERS", 12),
                heads: get("HEADS", 8),
                d_ff: get("FF", 4 * d_model),
                context: CONTEXT,
            },
            resume: std::env::var("INTELLECTUS_RESUME").ok().map(PathBuf::from),
        }
    }
}

fn data() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("data/intellectus")
}

fn rows(path: &PathBuf) -> Vec<Row> {
    let bytes = std::fs::read(path).unwrap_or_else(|e| panic!("{}: {e} (run intellectus_data)", path.display()));
    bytes
        .chunks_exact(2 * (CONTEXT + 1))
        .map(|w| {
            let mut r = [0u16; CONTEXT + 1];
            for (r, b) in r.iter_mut().zip(w.chunks_exact(2)) {
                *r = u16::from_le_bytes([b[0], b[1]]);
            }
            r
        })
        .collect()
}

fn length(r: &Row) -> usize {
    r[1..].iter().rposition(|&t| t != 0).map_or(1, |p| p + 1)
}

/// The batches of one pass over the (already shuffled) training rows, as
/// row indices. A batch is cut to its longest row, so one long reading
/// passage made a batch of short rows cost a full 256 positions (v3 ran at
/// 1.26 s/step against v2's 0.59). Within each chunk of 64 batches the rows
/// are sorted by length before they are cut into batches, and the batches
/// are then shuffled (fixed seed): every row is still seen once a pass.
fn buckets(train: &[Row], batch: usize) -> Vec<Vec<usize>> {
    let mut out: Vec<Vec<usize>> = Vec::new();
    let chunk = batch * 64;
    let mut start = 0;
    while start + batch <= train.len() {
        let end = (start + chunk).min(train.len());
        let mut idx: Vec<usize> = (start..end).collect();
        idx.sort_by_key(|&i| length(&train[i]));
        for b in idx.chunks_exact(batch) {
            out.push(b.to_vec());
        }
        start = end;
    }
    let mut x: u64 = 0x2545_F491_4F6C_DD1D;
    for i in (1..out.len()).rev() {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        out.swap(i, (x % (i as u64 + 1)) as usize);
    }
    out
}

/// Inputs and targets, trimmed to the longest example; targets before the
/// reading are padding (0), so only the reading is learned.
fn batch<B: Backend>(rows: &[Row], device: &B::Device) -> (Tensor<B, 2, Int>, Tensor<B, 1, Int>) {
    let len = rows.iter().map(length).max().unwrap_or(2).max(2);
    let t = len - 1;
    let mut xs = Vec::with_capacity(rows.len() * t);
    let mut ys = Vec::with_capacity(rows.len() * t);
    for r in rows {
        let read = r[0] as usize;
        let toks = &r[1..];
        xs.extend(toks[..t].iter().map(|&v| v as i64));
        ys.extend((0..t).map(|i| if i >= read { toks[i + 1] as i64 } else { 0 }));
    }
    (
        Tensor::from_data(TensorData::new(xs, [rows.len(), t]), device),
        Tensor::from_data(TensorData::new(ys, [rows.len() * t]), device),
    )
}

fn values<B: Backend, const D: usize>(t: Tensor<B, D>) -> Vec<f32> {
    t.into_data().convert::<f32>().to_vec::<f32>().expect("f32 tensor")
}

/// Every tensor of the model, in the file's order (`Config::tensors`).
fn tensors<B: Backend>(model: &Intellectus<B>) -> Vec<Vec<f32>> {
    let norm = |ln: &LayerNorm<B>| -> [Vec<f32>; 2] {
        let g = values(ln.gamma.val());
        let b = ln.beta.as_ref().map_or_else(|| vec![0.0; g.len()], |b| values(b.val()));
        [g, b]
    };
    let linear = |l: &Linear<B>| -> [Vec<f32>; 2] {
        let w = values(l.weight.val());
        let b = l.bias.as_ref().map_or_else(|| vec![0.0; l.weight.val().dims()[1]], |b| values(b.val()));
        [w, b]
    };
    let mut tensors = vec![values(model.tok.weight.val()), values(model.pos.weight.val())];
    for b in &model.blocks {
        tensors.extend(norm(&b.ln1));
        tensors.extend(linear(&b.qkv));
        tensors.extend(linear(&b.out));
        tensors.extend(norm(&b.ln2));
        tensors.extend(linear(&b.fc1));
        tensors.extend(linear(&b.fc2));
    }
    tensors.extend(norm(&model.lnf));
    tensors
}

/// The model's weights file: f16, or 8-bit matrices (`intellectus::MAGIC8`).
fn export<B: Backend>(model: &Intellectus<B>, config: &Config, vocab: &[String], eight_bit: bool) -> Vec<u8> {
    to_bytes(config, vocab, &tensors(model), eight_bit)
}

/// The model with the weights of an exported file: `export` in reverse.
/// A model with more layers than the file GROWS from it (Intellectus v6):
/// when it has k times the layers, block j is the file's block j / k for
/// every k-th j, and each block between starts as a pass-through (its two
/// output projections zero, so it adds nothing to the residual stream). The
/// grown model computes exactly what the file's does; training then
/// teaches the new blocks.
fn imported<B: Backend>(
    mut model: Intellectus<B>,
    config: &Config,
    start: &Config,
    weights: &[Vec<f32>],
    device: &B::Device,
) -> Intellectus<B> {
    assert!(
        (start.vocab, start.d_model, start.heads, start.d_ff, start.context)
            == (config.vocab, config.d_model, config.heads, config.d_ff, config.context),
        "the start file has another shape: {start:?} for {config:?}"
    );
    assert!(config.layers % start.layers == 0, "{} layers cannot grow from {}", config.layers, start.layers);
    let every = config.layers / start.layers;
    let shapes = start.tensors();
    let t = |i: usize, want: Vec<usize>| -> TensorData {
        assert_eq!(shapes[i].1, want, "{}", shapes[i].0);
        TensorData::new(weights[i].clone(), want)
    };
    let zeros = |shape: Vec<usize>| TensorData::new(vec![0.0f32; shape.iter().product()], shape);
    use burn::module::Param;
    fn p<B: Backend, const D: usize>(t: TensorData, device: &B::Device) -> Param<Tensor<B, D>> {
        Param::from_tensor(Tensor::from_data(t, device))
    }
    let (d, f) = (config.d_model, config.d_ff);
    model.tok.weight = p(t(0, vec![config.vocab, d]), device);
    model.pos.weight = p(t(1, vec![config.context, d]), device);
    for (j, b) in model.blocks.iter_mut().enumerate() {
        if j % every == 0 {
            let at = 2 + 12 * (j / every);
            b.ln1.gamma = p(t(at, vec![d]), device);
            b.ln1.beta = Some(p(t(at + 1, vec![d]), device));
            b.qkv.weight = p(t(at + 2, vec![d, 3 * d]), device);
            b.qkv.bias = Some(p(t(at + 3, vec![3 * d]), device));
            b.out.weight = p(t(at + 4, vec![d, d]), device);
            b.out.bias = Some(p(t(at + 5, vec![d]), device));
            b.ln2.gamma = p(t(at + 6, vec![d]), device);
            b.ln2.beta = Some(p(t(at + 7, vec![d]), device));
            b.fc1.weight = p(t(at + 8, vec![d, f]), device);
            b.fc1.bias = Some(p(t(at + 9, vec![f]), device));
            b.fc2.weight = p(t(at + 10, vec![f, d]), device);
            b.fc2.bias = Some(p(t(at + 11, vec![d]), device));
        } else {
            b.out.weight = p(zeros(vec![d, d]), device);
            b.out.bias = Some(p(zeros(vec![d]), device));
            b.fc2.weight = p(zeros(vec![f, d]), device);
            b.fc2.bias = Some(p(zeros(vec![d]), device));
        }
    }
    let at = 2 + 12 * start.layers;
    assert_eq!(at + 2, shapes.len(), "every tensor of the start file is used");
    model.lnf.gamma = p(t(at, vec![d]), device);
    model.lnf.beta = Some(p(t(at + 1, vec![d]), device));
    model
}

/// The reference forward pass and Burn must agree on a held-out example.
fn parity<B: Backend>(model: &Intellectus<B>, bytes: &[u8], row: &Row, device: &B::Device) -> f32 {
    let reference = Reference::from_bytes(bytes).expect("the exported file parses");
    let len = length(row).min(20);
    let (x, _) = batch::<B>(&[*row], device);
    let x = x.narrow(1, 0, len);
    let burn = values(burn::tensor::activation::log_softmax(model.forward(x), 1));
    let ids: Vec<u32> = row[1..=len].iter().map(|&t| t as u32).collect();
    let lp = reference.log_probs(&ids);
    let v = reference.config.vocab;
    let mut worst = 0.0f32;
    for (i, lp) in lp.iter().enumerate() {
        let best = (0..v).max_by(|&a, &b| burn[i * v + a].total_cmp(&burn[i * v + b])).unwrap();
        worst = worst.max((lp[best] - burn[i * v + best]).abs());
    }
    worst
}

fn evaluate<B: Backend>(model: &Intellectus<B>, valid: &[Row], device: &B::Device, batch_size: usize) -> f64 {
    let loss = CrossEntropyLossConfig::new().with_pad_tokens(Some(vec![0])).init(device);
    let (mut total, mut n) = (0.0, 0);
    for rows in valid.chunks(batch_size) {
        let (x, y) = batch::<B>(rows, device);
        total += values(loss.forward(model.forward(x), y))[0] as f64;
        n += 1;
    }
    total / n.max(1) as f64
}

fn main() {
    let s = Settings::from_env();
    let dir = data();
    let vocab: Vec<String> = std::fs::read_to_string(dir.join("vocab.txt"))
        .expect("data/intellectus/vocab.txt (run intellectus_data)")
        .lines()
        .map(str::to_owned)
        .collect();
    let mut config = s.config;
    config.vocab = vocab.len();
    let train = rows(&dir.join("train.u16"));
    let valid = rows(&dir.join("valid.u16"));
    let device = Default::default();
    let mut model: Intellectus<Train> = Intellectus::new(&config, &device);
    if let Some(path) = &s.resume {
        let record = BinFileRecorder::<FullPrecisionSettings>::new().load(path.clone(), &device).expect("checkpoint");
        model = model.load_record(record);
        println!("resumed from {}", path.display());
    }
    // An exported (f16) file, such as a blend of several runs, as the start.
    if let Ok(path) = std::env::var("INTELLECTUS_START_FROM") {
        let bytes = std::fs::read(&path).expect("the start file");
        let start = Reference::from_bytes(&bytes).expect("an Intellectus file");
        assert_eq!(start.vocab.tokens(), &vocab[..], "the start file has another vocabulary");
        model = imported(model, &config, &start.config, start.weights(), &device);
        println!("started from {path} ({} layers, grown to {})", start.config.layers, config.layers);
        // A grown model must read as its start did: the file's held-out
        // loss, before any step.
        let val = evaluate(&model.valid(), &valid, &device, s.batch);
        println!("== step 0: held-out reading loss {val:.4}");
    }
    println!(
        "Intellectus: {} parameters ({:.1} MB as f16, {:.1} MB as 8-bit); {} train / {} valid rows; {} steps of {}",
        config.parameters(),
        config.parameters() as f64 * 2.0 / 1e6,
        config.parameters() as f64 * (1.0 + 2.0 / lexi_test::intellectus::GROUP as f64) / 1e6,
        train.len(),
        valid.len(),
        s.steps,
        s.batch
    );
    let mut optim = AdamWConfig::new()
        .with_beta_2(0.95)
        .with_weight_decay(0.1)
        .with_grad_clipping(Some(burn::grad_clipping::GradientClippingConfig::Norm(1.0)))
        .init();
    let loss_fn = CrossEntropyLossConfig::new().with_pad_tokens(Some(vec![0])).init(&device);
    let order = buckets(&train, s.batch);
    let warmup = 1_000.min(s.steps / 10).max(1);
    let started = Instant::now();
    let (mut running, mut cursor, mut best) = (0.0, 0usize, f64::INFINITY);
    for step in 1..=s.steps {
        let lr = if step <= warmup {
            s.lr * step as f64 / warmup as f64
        } else {
            let p = (step - warmup) as f64 / (s.steps - warmup).max(1) as f64;
            s.lr * (0.1 + 0.9 * 0.5 * (1.0 + (std::f64::consts::PI * p).cos()))
        };
        if cursor == order.len() {
            cursor = 0;
        }
        let rows: Vec<Row> = order[cursor].iter().map(|&i| train[i]).collect();
        let (x, y) = batch::<Train>(&rows, &device);
        cursor += 1;
        let loss = loss_fn.forward(model.forward(x), y);
        running += values(loss.clone().inner())[0] as f64;
        let grads = GradientsParams::from_grads(loss.backward(), &model);
        model = optim.step(lr, model, grads);
        if step % 100 == 0 {
            let el = started.elapsed().as_secs_f64();
            println!(
                "step {step:>6}  loss {:.4}  lr {lr:.2e}  {:.2} s/step  eta {:.0} min",
                running / 100.0,
                el / step as f64,
                el / step as f64 * (s.steps - step) as f64 / 60.0
            );
            running = 0.0;
        }
        if step % s.every == 0 || step == s.steps {
            let inner = model.valid();
            let val = evaluate(&inner, &valid, &device, s.batch);
            let bytes = export(&inner, &config, &vocab, false);
            let gap = parity(&inner, &bytes, &valid[0], &device);
            let eight = export(&inner, &config, &vocab, true);
            let gap8 = parity(&inner, &eight, &valid[0], &device);
            let improved = val < best;
            println!(
                "== step {step}: held-out reading loss {val:.4}; reference parity {gap:.4} (8-bit {gap8:.4}){}",
                if improved { "; best so far, exported" } else { "" }
            );
            assert!(gap < 0.05, "the reference forward pass disagrees with Burn by {gap}");
            if improved {
                best = val;
                std::fs::write(dir.join("intellectus.bin"), &bytes).expect("write intellectus.bin");
                std::fs::write(dir.join("intellectus8.bin"), &eight).expect("write intellectus8.bin");
                BinFileRecorder::<FullPrecisionSettings>::new()
                    .record(inner.clone().into_record(), dir.join("intellectus_best"))
                    .expect("checkpoint");
            }
            BinFileRecorder::<FullPrecisionSettings>::new()
                .record(inner.into_record(), dir.join("intellectus_last"))
                .expect("checkpoint");
        }
    }
}
