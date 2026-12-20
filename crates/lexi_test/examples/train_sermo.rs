//! Train Sermo, Lexi's conversational model, and export experiments/sermo/sermo.bin.
//!
//!     cargo run --release -p lexi_test --example train_sermo --features sermo-gpu
//!
//! (Without `sermo-gpu` it trains on the CPU, which is only useful for a smoke
//! test.) Reads `data/sermo/{train,valid}.u16` from `sermo_data`. Settings come
//! from the environment, defaults in `Settings::from_env`:
//! SERMO_STEPS, SERMO_BATCH, SERMO_LR, SERMO_D, SERMO_LAYERS, SERMO_HEADS,
//! SERMO_FF, SERMO_EVERY (validation and export interval), SERMO_RESUME
//! (a Burn checkpoint to continue from).
//!
//! The model is written so `lexi::sermo` can run it in plain Rust: pre-LN
//! blocks, one fused QKV projection, learned positions, tanh-GELU, the output
//! tied to the token embedding. Every export is re-loaded through
//! `lexi::sermo::Model` and its log-probabilities are compared with Burn's on
//! a validation window: a mismatch aborts, because the runtime would otherwise
//! be silently wrong.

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

use lexi::sermo::{f32_to_f16, Config, Model as Runtime, MAGIC};

#[cfg(feature = "sermo-gpu")]
type Base = burn::backend::Vulkan;
#[cfg(not(feature = "sermo-gpu"))]
type Base = burn::backend::NdArray;
type Train = burn::backend::Autodiff<Base>;

const CONTEXT: usize = 128;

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
struct Sermo<B: Backend> {
    tok: Embedding<B>,
    pos: Embedding<B>,
    blocks: Vec<Block<B>>,
    lnf: LayerNorm<B>,
    heads: usize,
}

impl<B: Backend> Sermo<B> {
    fn new(c: &Config, device: &B::Device) -> Self {
        let init = Initializer::Normal { mean: 0.0, std: 0.02 };
        let d = c.d_model;
        // Residual projections scaled down with depth (GPT-2's scheme).
        let resid = Initializer::Normal { mean: 0.0, std: 0.02 / (2.0 * c.layers as f64).sqrt() };
        let linear = |i, o, init: &Initializer| LinearConfig::new(i, o).with_initializer(init.clone()).init(device);
        Sermo {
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
        // true above the diagonal = a future position, masked out.
        let future = Tensor::<B, 2, Bool>::tril_mask([t, t], 0, &device).reshape([1, 1, t, t]);
        for block in &self.blocks {
            let qkv = block.qkv.forward(block.ln1.forward(x.clone()));
            let split = |i: usize| qkv.clone().narrow(2, i * d, d).reshape([b, t, h, hd]).swap_dims(1, 2);
            let (q, k, v) = (split(0), split(1), split(2));
            let scores = q.matmul(k.transpose()) * (1.0 / (hd as f64).sqrt());
            let scores = scores.mask_fill(future.clone().expand([b, h, t, t]), -1e9);
            let att = softmax(scores, 3).matmul(v).swap_dims(1, 2).reshape([b, t, d]);
            x = x + block.out.forward(att);
            let ff = block.fc2.forward(gelu_approximate(block.fc1.forward(block.ln2.forward(x.clone()))));
            x = x + ff;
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
        let get = |k: &str, d: usize| std::env::var(k).ok().and_then(|v| v.parse().ok()).unwrap_or(d);
        let d_model = get("SERMO_D", 512);
        Settings {
            steps: get("SERMO_STEPS", 30_000),
            batch: get("SERMO_BATCH", 32),
            lr: std::env::var("SERMO_LR").ok().and_then(|v| v.parse().ok()).unwrap_or(6e-4),
            every: get("SERMO_EVERY", 2_000),
            config: Config {
                vocab: 0,
                d_model,
                layers: get("SERMO_LAYERS", 8),
                heads: get("SERMO_HEADS", 8),
                d_ff: get("SERMO_FF", 4 * d_model),
                context: CONTEXT,
            },
            resume: std::env::var("SERMO_RESUME").ok().map(PathBuf::from),
        }
    }
}

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn windows(path: &PathBuf) -> Vec<[u16; CONTEXT]> {
    let bytes = std::fs::read(path).unwrap_or_else(|e| panic!("{}: {e} (run sermo_data)", path.display()));
    bytes
        .chunks_exact(2 * CONTEXT)
        .map(|w| {
            let mut row = [0u16; CONTEXT];
            for (r, b) in row.iter_mut().zip(w.chunks_exact(2)) {
                *r = u16::from_le_bytes([b[0], b[1]]);
            }
            row
        })
        .collect()
}

/// Inputs and targets for a batch, trimmed to the longest window in it.
fn batch<B: Backend>(rows: &[[u16; CONTEXT]], device: &B::Device) -> (Tensor<B, 2, Int>, Tensor<B, 1, Int>) {
    let len = rows.iter().map(|r| r.iter().rposition(|&t| t != 0).map_or(1, |p| p + 1)).max().unwrap_or(2).max(2);
    let t = len - 1;
    let mut xs = Vec::with_capacity(rows.len() * t);
    let mut ys = Vec::with_capacity(rows.len() * t);
    for r in rows {
        xs.extend(r[..t].iter().map(|&v| v as i64));
        ys.extend(r[1..len].iter().map(|&v| v as i64));
    }
    (
        Tensor::from_data(TensorData::new(xs, [rows.len(), t]), device),
        Tensor::from_data(TensorData::new(ys, [rows.len() * t]), device),
    )
}

fn values<B: Backend, const D: usize>(t: Tensor<B, D>) -> Vec<f32> {
    t.into_data().convert::<f32>().to_vec::<f32>().expect("f32 tensor")
}

/// Write the runtime's file: header, vocabulary, then every tensor in
/// `Config::tensors` order as half precision.
fn export<B: Backend>(model: &Sermo<B>, config: &Config, vocab: &[String]) -> Vec<u8> {
    let mut out = MAGIC.to_vec();
    for v in [config.vocab, config.d_model, config.layers, config.heads, config.d_ff, config.context] {
        out.extend((v as u32).to_le_bytes());
    }
    for t in vocab {
        out.extend((t.len() as u32).to_le_bytes());
        out.extend(t.as_bytes());
    }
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
    for ((name, shape), t) in config.tensors().iter().zip(&tensors) {
        assert_eq!(shape.iter().product::<usize>(), t.len(), "{name}");
        for v in t {
            out.extend(f32_to_f16(*v).to_le_bytes());
        }
    }
    out
}

/// Burn's and the runtime's next-token log-probabilities on one window must
/// agree (to half-precision rounding).
fn parity<B: Backend>(model: &Sermo<B>, bytes: &[u8], row: &[u16; CONTEXT], device: &B::Device) -> f32 {
    let runtime = Runtime::from_bytes(bytes).expect("the exported file parses");
    let len = row.iter().rposition(|&t| t != 0).map_or(1, |p| p + 1).min(24);
    let (x, _) = batch::<B>(&[*row], device);
    let x = x.narrow(1, 0, len);
    let burn = values(burn::tensor::activation::log_softmax(model.forward(x), 1));
    let v = runtime.config.vocab;
    let mut cache = runtime.empty_cache();
    let mut worst = 0.0f32;
    for (i, &tok) in row[..len].iter().enumerate() {
        let lp = runtime.step(&mut [&mut cache], &[tok as u32]).expect("step").pop().unwrap();
        // Compare the top of the distribution, where rounding matters least.
        let best = (0..v).max_by(|&a, &b| burn[i * v + a].total_cmp(&burn[i * v + b])).unwrap();
        worst = worst.max((lp[best] - burn[i * v + best]).abs());
    }
    worst
}

fn evaluate<B: Backend>(model: &Sermo<B>, valid: &[[u16; CONTEXT]], device: &B::Device, batch_size: usize) -> f64 {
    let loss = CrossEntropyLossConfig::new().with_pad_tokens(Some(vec![0])).init(device);
    let mut total = 0.0;
    let mut n = 0;
    for rows in valid.chunks(batch_size).take(40) {
        let (x, y) = batch::<B>(rows, device);
        total += values(loss.forward(model.forward(x), y))[0] as f64;
        n += 1;
    }
    total / n.max(1) as f64
}

fn main() {
    let s = Settings::from_env();
    let data = root().join("crates/lexi_test/data/sermo");
    let vocab: Vec<String> = std::fs::read_to_string(root().join("experiments/sermo/vocab.txt"))
        .expect("experiments/sermo/vocab.txt (run sermo_data)")
        .lines()
        .map(str::to_owned)
        .collect();
    let mut config = s.config;
    config.vocab = vocab.len();
    let train = windows(&data.join("train.u16"));
    let valid = windows(&data.join("valid.u16"));
    let device = Default::default();
    let mut model: Sermo<Train> = Sermo::new(&config, &device);
    let checkpoint = data.join("sermo_ckpt");
    if let Some(path) = &s.resume {
        let record = BinFileRecorder::<FullPrecisionSettings>::new().load(path.clone(), &device).expect("checkpoint");
        model = model.load_record(record);
        println!("resumed from {}", path.display());
    }
    println!(
        "Sermo: {} parameters ({:.1} MB as f16); {} train / {} valid windows; {} steps of {}",
        config.parameters(),
        config.parameters() as f64 * 2.0 / 1e6,
        train.len(),
        valid.len(),
        s.steps,
        s.batch
    );
    let mut optim = AdamWConfig::new()
        .with_beta_2(0.95)
        .with_weight_decay(0.05)
        .with_grad_clipping(Some(burn::grad_clipping::GradientClippingConfig::Norm(1.0)))
        .init();
    let loss_fn = CrossEntropyLossConfig::new().with_pad_tokens(Some(vec![0])).init(&device);
    let warmup = 1_000.min(s.steps / 10).max(1);
    let started = Instant::now();
    let mut running = 0.0;
    let mut cursor = 0usize;
    for step in 1..=s.steps {
        let lr = if step <= warmup {
            s.lr * step as f64 / warmup as f64
        } else {
            let p = (step - warmup) as f64 / (s.steps - warmup).max(1) as f64;
            s.lr * (0.1 + 0.9 * 0.5 * (1.0 + (std::f64::consts::PI * p).cos()))
        };
        if cursor + s.batch > train.len() {
            cursor = 0;
        }
        let (x, y) = batch::<Train>(&train[cursor..cursor + s.batch], &device);
        cursor += s.batch;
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
            let bytes = export(&inner, &config, &vocab);
            let gap = parity(&inner, &bytes, &valid[0], &device);
            println!("== step {step}: validation loss {val:.4} (perplexity {:.1}); runtime parity {gap:.4}", val.exp());
            assert!(gap < 0.05, "the Rust runtime disagrees with Burn by {gap}");
            std::fs::write(root().join("experiments/sermo/sermo.bin"), &bytes).expect("write sermo.bin");
            BinFileRecorder::<FullPrecisionSettings>::new()
                .record(inner.clone().into_record(), checkpoint.clone())
                .expect("checkpoint");
        }
    }
}
