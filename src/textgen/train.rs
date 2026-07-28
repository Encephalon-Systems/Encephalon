// src/textgen/train.rs - Train / sample the POS-skeleton language model.
//
// Hand-written mini-batch Adam loop over Burn's autodiff CPU backend, mirroring
// src/ml/train.rs. Training maximises next-tag likelihood; sampling walks the
// model autoregressively with temperature to draw fresh skeletons.

use burn::backend::Autodiff;
#[cfg(not(feature = "ml-vulkan"))]
use burn::backend::NdArray;
#[cfg(feature = "ml-vulkan")]
use burn::backend::Vulkan;
use burn::module::{AutodiffModule, Module};
use burn::nn::loss::CrossEntropyLossConfig;
use burn::optim::{decay::WeightDecayConfig, AdamConfig, GradientsParams, Optimizer};
use burn::record::{FullPrecisionSettings, Recorder};
use rand::seq::SliceRandom;
use super::postcard_recorder::PostcardFileRecorder;
use burn::tensor::{backend::Backend, Int, Tensor, TensorData};
use rand::Rng;

use super::model::SkeletonNet;
use super::{id_tag, CONTEXT, END, START, VOCAB};
use lexicon_grammaticae::WordType;

// Backend selection. The training code below is generic over `B: Backend`
// and builds its device with `Default::default()`, so switching backends is
// purely these two aliases — nothing else in this file changes.
//
// Default is the CPU NdArray backend (no GPU or driver dependency).
// `--features ml-vulkan` swaps in Burn's Vulkan backend: the wgpu runtime with
// kernels compiled to SPIR-V by CubeCL.
/// Autodiff CPU backend used for training.
#[cfg(not(feature = "ml-vulkan"))]
pub type TrainBackend = Autodiff<NdArray>;
/// Plain inference backend (what gets saved / sampled).
#[cfg(not(feature = "ml-vulkan"))]
pub type InferBackend = NdArray;

/// Autodiff-wrapped Vulkan (GPU) backend used for training.
#[cfg(feature = "ml-vulkan")]
pub type TrainBackend = Autodiff<Vulkan>;
/// Plain Vulkan inference backend (what gets saved).
#[cfg(feature = "ml-vulkan")]
pub type InferBackend = Vulkan;
/// The trained model in inference form.
pub type InferModel = SkeletonNet<InferBackend>;

/// Flattened context-window width fed to the net.
pub const INPUT_DIM: usize = CONTEXT * VOCAB;
/// Hidden-layer width, shared by `train` and `load` so they can't drift.
pub const HIDDEN: usize = 128;

/// Per-epoch metrics for live progress.
pub struct EpochReport {
    pub epoch: usize,
    pub loss: f32,
    pub acc: f32,
    /// Next-tag accuracy on held-out skeletons — shapes the model never trained
    /// on. `None` only when the dataset was too small to split.
    pub val_acc: Option<f32>,
}

/// Fraction of skeletons held out to measure generalization.
const VAL_FRACTION: f32 = 0.15;

/// One-hot a context window of `CONTEXT` token ids into an `INPUT_DIM` row.
fn encode_ctx(ctx: &[usize; CONTEXT]) -> Vec<f32> {
    let mut v = vec![0.0f32; INPUT_DIM];
    for (i, &tok) in ctx.iter().enumerate() {
        v[i * VOCAB + tok] = 1.0;
    }
    v
}

/// Turn skeletons into (context -> next-tag) training pairs. Each sequence is
/// left-padded with START and terminated with END so the model learns both how
/// sentences begin and when to stop.
fn make_pairs(skeletons: &[Vec<usize>]) -> (Vec<f32>, Vec<i64>) {
    let mut xs: Vec<f32> = Vec::new();
    let mut ys: Vec<i64> = Vec::new();
    for seq in skeletons {
        let mut ctx = [START; CONTEXT];
        for &tok in seq.iter().chain(std::iter::once(&END)) {
            xs.extend_from_slice(&encode_ctx(&ctx));
            ys.push(tok as i64);
            // slide the window
            ctx.rotate_left(1);
            ctx[CONTEXT - 1] = tok;
        }
    }
    (xs, ys)
}

fn accuracy<B: Backend>(logits: &Tensor<B, 2>, targets: &[i64]) -> f32 {
    // `to_vec` is strict about the STORED element type, and the int width is
    // backend-specific: NdArray's IntElement is i64 but Vulkan's is i32, so a
    // bare `to_vec::<i64>()` panics with a TypeMismatch on the GPU backend.
    // Convert first so this reads correctly under either backend.
    let pred = logits
        .clone()
        .argmax(1)
        .into_data()
        .convert::<i64>()
        .to_vec::<i64>()
        .unwrap();
    let correct = pred.iter().zip(targets).filter(|(a, b)| a == b).count();
    correct as f32 / targets.len().max(1) as f32
}

/// Train a skeleton model on `skeletons`, reporting each epoch. Returns the
/// BEST checkpoint seen (by next-tag accuracy), not the last epoch's, so a
/// larger `epochs` budget can only help.
pub fn train<F>(skeletons: &[Vec<usize>], epochs: usize, lr: f64, mut on_epoch: F) -> InferModel
where
    F: FnMut(EpochReport),
{
    let device = Default::default();
    let mut model = SkeletonNet::<TrainBackend>::new(&device, INPUT_DIM, HIDDEN, VOCAB);
    // Weight decay regularizes the net; the mini-batch noise below does the rest.
    let mut optim = AdamConfig::new()
        .with_weight_decay(Some(WeightDecayConfig::new(1e-4)))
        .init();

    // Hold out whole SKELETONS, not individual (context -> next-tag) pairs. A
    // pair-level split would leak: the same sequence would contribute pairs to
    // both sides, and the model could score well on validation by memorising
    // shapes it had already seen. Splitting by sequence means validation
    // accuracy measures what we actually care about — whether the model
    // generalizes to sentence structures it has never encountered.
    let mut idx: Vec<usize> = (0..skeletons.len()).collect();
    idx.shuffle(&mut rand::thread_rng());
    let n_val = ((skeletons.len() as f32 * VAL_FRACTION) as usize).min(skeletons.len() / 2);
    let val_set: Vec<Vec<usize>> = idx[..n_val].iter().map(|&i| skeletons[i].clone()).collect();
    let train_set: Vec<Vec<usize>> = idx[n_val..].iter().map(|&i| skeletons[i].clone()).collect();

    let (xs, ys) = make_pairs(&train_set);
    let n = ys.len();
    // Full tensor for the per-epoch accuracy eval; `xs` stays around so the
    // mini-batch loop can gather rows without slicing tensors.
    let x = Tensor::<TrainBackend, 2>::from_data(TensorData::new(xs.clone(), [n, INPUT_DIM]), &device);

    // Mini-batch SGD over the (context -> next-tag) pairs: shuffled batches
    // converge faster per epoch than one full-batch step, and the gradient
    // noise improves generalization. The learning rate halves after 10 epochs
    // without an accuracy gain, so plateaus get finer steps.
    // Mini-batch size. 256 is the tuned CPU default and stays the default here.
    //
    // On the Vulkan backend this model is DISPATCH-bound, not compute-bound:
    // the net is tiny (a couple of small matmuls), so per-launch overhead
    // dominates and a bigger batch is nearly free. Measured on an RX 7600,
    // 180 epochs of the skeleton model:
    //
    //   NdArray  batch  256   2.444 s/epoch
    //   Vulkan   batch  256   2.089 s/epoch   (1.17x - launch-bound)
    //   Vulkan   batch 2048   0.528 s/epoch   (4.6x, val acc 0.600 vs 0.597)
    //
    // Override without recompiling: LEXI_BATCH=2048 cargo run --release \
    //   --example textgen --features ml-vulkan
    let batch: usize = std::env::var("LEXI_BATCH")
        .ok()
        .and_then(|v| v.parse().ok())
        .filter(|&b| b > 0)
        .unwrap_or(256);
    const DECAY_EVERY: usize = 10;
    let mut order: Vec<usize> = (0..n).collect();
    let mut rng = rand::thread_rng();
    let mut cur_lr = lr;

    // Validation tensor, built once.
    let (vxs, vys) = make_pairs(&val_set);
    let val_x = (!vys.is_empty()).then(|| {
        Tensor::<TrainBackend, 2>::from_data(
            TensorData::new(vxs, [vys.len(), INPUT_DIM]),
            &device,
        )
    });

    let mut best_model = model.valid();
    let mut best_score = f32::NEG_INFINITY;
    let mut stale = 0usize;

    for epoch in 1..=epochs {
        order.shuffle(&mut rng);
        let mut loss_sum = 0.0f32;
        let mut batches = 0usize;
        for idx in order.chunks(batch) {
            let m = idx.len();
            let mut flat = Vec::with_capacity(m * INPUT_DIM);
            let mut lab = Vec::with_capacity(m);
            for &i in idx {
                flat.extend_from_slice(&xs[i * INPUT_DIM..(i + 1) * INPUT_DIM]);
                lab.push(ys[i]);
            }
            let xb = Tensor::<TrainBackend, 2>::from_data(
                TensorData::new(flat, [m, INPUT_DIM]),
                &device,
            );
            let yb = Tensor::<TrainBackend, 1, Int>::from_data(TensorData::new(lab, [m]), &device);
            let loss = CrossEntropyLossConfig::new()
                .init(&device)
                .forward(model.forward(xb), yb);
            loss_sum += loss.clone().into_scalar();
            batches += 1;

            let grads = loss.backward();
            let grads = GradientsParams::from_grads(grads, &model);
            model = optim.step(cur_lr, model, grads);
        }
        let loss_value = loss_sum / batches.max(1) as f32;

        let acc = accuracy(&model.forward(x.clone()), &ys);
        let val_acc = val_x
            .as_ref()
            .map(|vx| accuracy(&model.forward(vx.clone()), &vys));

        // Select the checkpoint on VALIDATION accuracy when we have it. Keying
        // on training accuracy — as this did before — rewards memorising the
        // training shapes, which is exactly the wrong objective for a model
        // whose job is to generate NEW ones.
        let score = val_acc.unwrap_or(acc);
        if score > best_score {
            best_score = score;
            best_model = model.valid();
            stale = 0;
        } else {
            stale += 1;
            if stale % DECAY_EVERY == 0 {
                cur_lr *= 0.5;
            }
        }
        on_epoch(EpochReport { epoch, loss: loss_value, acc, val_acc });
    }

    best_model
}

/// Softmax a logits row in-place-ish, returning probabilities.
fn softmax(logits: &[f32], temperature: f32) -> Vec<f32> {
    let t = temperature.max(1e-3);
    let max = logits.iter().cloned().fold(f32::NEG_INFINITY, f32::max);
    let exps: Vec<f32> = logits.iter().map(|l| ((l - max) / t).exp()).collect();
    let sum: f32 = exps.iter().sum();
    exps.iter().map(|e| e / sum).collect()
}

/// Sample one token id from a probability vector.
fn sample_from<R: Rng>(probs: &[f32], rng: &mut R) -> usize {
    let r: f32 = rng.r#gen::<f32>();
    let mut acc = 0.0;
    for (i, &p) in probs.iter().enumerate() {
        acc += p;
        if r <= acc {
            return i;
        }
    }
    probs.len() - 1
}

/// Autoregressively sample a fresh skeleton (sequence of `WordType`s). Stops at
/// END or `max_len`. `temperature` > 1 diversifies, < 1 sharpens.
pub fn sample<R: Rng>(
    model: &InferModel,
    rng: &mut R,
    temperature: f32,
    max_len: usize,
) -> Vec<WordType> {
    let device = Default::default();
    let mut ctx = [START; CONTEXT];
    let mut out: Vec<WordType> = Vec::new();

    for _ in 0..max_len {
        let row = encode_ctx(&ctx);
        let x = Tensor::<InferBackend, 2>::from_data(
            TensorData::new(row, [1, INPUT_DIM]),
            &device,
        );
        let logits = model.forward(x).into_data().to_vec::<f32>().unwrap();
        let probs = softmax(&logits, temperature);
        let tok = sample_from(&probs, rng);

        if tok == END {
            break;
        }
        if tok == START {
            continue; // never emit START mid-sequence
        }
        match id_tag(tok) {
            Some(t) => out.push(t),
            None => break,
        }
        ctx.rotate_left(1);
        ctx[CONTEXT - 1] = tok;
    }
    out
}

/// Load previously-trained weights (the recorder appends `.postcard`). `None` if no
/// file exists. Architecture must match `train` (INPUT_DIM, HIDDEN, VOCAB).
pub fn load(path: &str) -> Option<InferModel> {
    let device = Default::default();
    let model = SkeletonNet::<InferBackend>::new(&device, INPUT_DIM, HIDDEN, VOCAB);
    let recorder = PostcardFileRecorder::<FullPrecisionSettings>::new();
    let record = recorder.load(path.into(), &device).ok()?;
    Some(model.load_record(record))
}

/// Persist the trained weights to `path` (`.postcard` is appended by the recorder).
pub fn save(model: InferModel, path: &str) -> std::io::Result<()> {
    if let Some(parent) = std::path::Path::new(path).parent() {
        std::fs::create_dir_all(parent)?;
    }
    let recorder = PostcardFileRecorder::<FullPrecisionSettings>::new();
    model
        .save_file(path, &recorder)
        .map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e.to_string()))
}
