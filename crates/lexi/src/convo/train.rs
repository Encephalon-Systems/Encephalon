// src/convo/train.rs - Manual training loop (mini-batch Adam + cross-entropy).
//
// Mirrors src/ml/train.rs but for the multi-class dialogue-act net: same hand-
// written loop over the CPU autodiff backend, printing accuracy each epoch.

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
use burn::tensor::{activation::softmax, backend::Backend, Int, Tensor, TensorData};

use super::data::Sample;
use super::model::ConvoNet;
use super::NUM_ACTS;

// Backend selection. The training code below is generic over `B: Backend`
// and builds its device with `Default::default()`, so switching backends is
// purely these two aliases — nothing else in this file changes.
//
// Default is the CPU NdArray backend (no GPU or driver dependency).
// `--features ml-vulkan` swaps in Burn's Vulkan backend: the wgpu runtime with
// kernels compiled to SPIR-V by CubeCL.
/// Autodiff-wrapped CPU backend used for training.
#[cfg(not(feature = "ml-vulkan"))]
pub type TrainBackend = Autodiff<NdArray>;
/// Plain inference backend (what gets saved).
#[cfg(not(feature = "ml-vulkan"))]
pub type InferBackend = NdArray;

/// Autodiff-wrapped Vulkan (GPU) backend used for training.
#[cfg(feature = "ml-vulkan")]
pub type TrainBackend = Autodiff<Vulkan>;
/// Plain Vulkan inference backend (what gets saved).
#[cfg(feature = "ml-vulkan")]
pub type InferBackend = Vulkan;
/// The trained model in inference form.
pub type InferModel = ConvoNet<InferBackend>;

/// Hidden-layer width. Defined once so `train` and `load` reconstruct the same
/// architecture before reading weights.
pub const HIDDEN: usize = 128;

/// Per-epoch metrics, surfaced so the example can print progress live.
pub struct EpochReport {
    pub epoch: usize,
    pub loss: f32,
    pub train_acc: f32,
    pub val_acc: f32,
}

fn feature_tensor<B: Backend>(rows: &[Sample], dim: usize, device: &B::Device) -> Tensor<B, 2> {
    let n = rows.len();
    let mut flat = Vec::with_capacity(n * dim);
    for s in rows {
        flat.extend_from_slice(&s.x);
    }
    Tensor::<B, 2>::from_data(TensorData::new(flat, [n, dim]), device)
}

/// Gather one shuffled mini-batch (by sample index) into tensors.
fn batch_tensors<B: Backend>(
    rows: &[Sample],
    idx: &[usize],
    dim: usize,
    device: &B::Device,
) -> (Tensor<B, 2>, Tensor<B, 1, Int>) {
    let n = idx.len();
    let mut flat = Vec::with_capacity(n * dim);
    let mut ys = Vec::with_capacity(n);
    for &i in idx {
        flat.extend_from_slice(&rows[i].x);
        ys.push(rows[i].y);
    }
    (
        Tensor::<B, 2>::from_data(TensorData::new(flat, [n, dim]), device),
        Tensor::<B, 1, Int>::from_data(TensorData::new(ys, [n]), device),
    )
}

fn accuracy<B: Backend>(logits: &Tensor<B, 2>, rows: &[Sample]) -> f32 {
    // Convert before reading: the int width is backend-specific (NdArray i64,
    // Vulkan i32) and `to_vec` is strict about the stored type.
    let preds: Vec<i64> = logits
        .clone()
        .argmax(1)
        .into_data()
        .convert::<i64>()
        .to_vec::<i64>()
        .unwrap();
    let correct = preds
        .iter()
        .zip(rows.iter())
        .filter(|(p, s)| **p == s.y)
        .count();
    correct as f32 / rows.len().max(1) as f32
}

/// Train the dialogue-act classifier, invoking `on_epoch` after each epoch.
///
/// Returns the BEST inference model seen during training (by validation
/// accuracy, or training accuracy when there is no val set) rather than the
/// last epoch's, so a larger `epochs` budget can only help.
///
/// `patience` enables early stopping: training halts once that many consecutive
/// epochs pass without improving the selection score (`0` disables it).
///
/// `resume` warm-starts from previously-saved weights at that path (`.postcard` is
/// appended, matching `save`/`load`). A missing/unreadable file falls back to
/// fresh random init, so passing the model's own path makes repeated runs
/// accumulate learning across sessions.
pub fn train<F>(
    train: &[Sample],
    val: &[Sample],
    dim: usize,
    epochs: usize,
    lr: f64,
    patience: usize,
    resume: Option<&str>,
    mut on_epoch: F,
) -> ConvoNet<InferBackend>
where
    F: FnMut(EpochReport),
{
    let device = Default::default();
    let mut model = ConvoNet::<TrainBackend>::new(&device, dim, HIDDEN, NUM_ACTS);

    // Warm start from prior weights when available; ignore a missing file.
    if let Some(path) = resume {
        let recorder = PostcardFileRecorder::<FullPrecisionSettings>::new();
        if let Ok(record) = recorder.load(path.into(), &device) {
            model = model.load_record(record);
        }
    }

    // Weight decay regularizes the net; mini-batch noise does the rest.
    let mut optim = AdamConfig::new()
        .with_weight_decay(Some(WeightDecayConfig::new(1e-4)))
        .init();

    // Track the best checkpoint so late-epoch overfitting can't degrade output.
    let mut best_model = model.valid();
    let mut best_score = f32::NEG_INFINITY;
    let mut stale = 0usize;

    // Mini-batch SGD (shuffled each epoch) converges faster than one full-batch
    // step per epoch and the gradient noise improves generalization. The
    // learning rate halves whenever a third of the patience budget passes
    // without improvement, so plateaus get finer steps before early stop fires.
    // Mini-batch size. 256 is the tuned CPU default and stays the default here.
    //
    // On the Vulkan backend these nets are DISPATCH-bound, not compute-bound:
    // each is tiny (a couple of small matmuls), so per-launch overhead
    // dominates and a bigger batch is nearly free. Measured on an RX 7600 over
    // 180 epochs of the SKELETON model (src/textgen), the largest of the three:
    //
    //   NdArray  batch  256   2.444 s/epoch
    //   Vulkan   batch  256   2.089 s/epoch   (1.17x - launch-bound)
    //   Vulkan   batch 2048   0.528 s/epoch   (4.6x, val acc 0.600 vs 0.597)
    //
    // Override without recompiling: LEXI_BATCH=2048 cargo run --release \
    //   --example <trainer> --features ml-vulkan
    let batch: usize = std::env::var("LEXI_BATCH")
        .ok()
        .and_then(|v| v.parse().ok())
        .filter(|&b| b > 0)
        .unwrap_or(256);
    let mut order: Vec<usize> = (0..train.len()).collect();
    let mut rng = rand::thread_rng();
    let mut cur_lr = lr;
    let decay_every = (patience / 3).max(1);

    for epoch in 1..=epochs {
        order.shuffle(&mut rng);
        let mut loss_sum = 0.0f32;
        let mut batches = 0usize;
        for idx in order.chunks(batch) {
            let (x, y) = batch_tensors::<TrainBackend>(train, idx, dim, &device);
            let logits = model.forward(x);
            let loss = CrossEntropyLossConfig::new().init(&device).forward(logits, y);
            loss_sum += loss.clone().into_scalar();
            batches += 1;

            let grads = loss.backward();
            let grads = GradientsParams::from_grads(grads, &model);
            model = optim.step(cur_lr, model, grads);
        }
        let loss_value = loss_sum / batches.max(1) as f32;

        // Evaluate with the inference view so dropout is disabled.
        let eval = model.valid();
        let train_acc = accuracy(&eval.forward(infer_x(train, dim)), train);
        let val_acc = if val.is_empty() {
            f32::NAN
        } else {
            accuracy(&eval.forward(infer_x(val, dim)), val)
        };

        // Select on validation accuracy when available, else training accuracy.
        let score = if val.is_empty() { train_acc } else { val_acc };
        if score > best_score {
            best_score = score;
            best_model = eval;
            stale = 0;
        } else {
            stale += 1;
            if patience > 0 && stale % decay_every == 0 {
                cur_lr *= 0.5;
            }
        }

        on_epoch(EpochReport {
            epoch,
            loss: loss_value,
            train_acc,
            val_acc,
        });

        if patience > 0 && stale >= patience {
            break;
        }
    }

    best_model
}

/// Build an inference-backend feature tensor from samples.
fn infer_x(rows: &[Sample], dim: usize) -> Tensor<InferBackend, 2> {
    let device = Default::default();
    feature_tensor::<InferBackend>(rows, dim, &device)
}

/// Predict the dialogue-act class id for each encoded utterance.
pub fn predict(model: &ConvoNet<InferBackend>, rows: &[Vec<f32>], dim: usize) -> Vec<i64> {
    tensor_of(rows, dim)
        .map(|x| {
            model
                .forward(x)
                .argmax(1)
                .into_data()
                .convert::<i64>()
                .to_vec::<i64>()
                .unwrap()
        })
        .unwrap_or_default()
}

/// Predict the class id AND its softmax confidence for each utterance.
pub fn predict_top(
    model: &ConvoNet<InferBackend>,
    rows: &[Vec<f32>],
    dim: usize,
) -> Vec<(usize, f32)> {
    let n = rows.len();
    let Some(x) = tensor_of(rows, dim) else {
        return Vec::new();
    };
    let probs = softmax(model.forward(x), 1);
    let data = probs.into_data().to_vec::<f32>().unwrap();
    (0..n)
        .map(|i| {
            let row = &data[i * NUM_ACTS..(i + 1) * NUM_ACTS];
            let mut best = 0;
            for c in 1..NUM_ACTS {
                if row[c] > row[best] {
                    best = c;
                }
            }
            (best, row[best])
        })
        .collect()
}

/// Full per-act softmax distribution for each utterance (one inner Vec of length
/// NUM_ACTS per row). Lets the guardrail layer inspect confidence AND margin.
pub fn distribution(model: &ConvoNet<InferBackend>, rows: &[Vec<f32>], dim: usize) -> Vec<Vec<f32>> {
    let Some(x) = tensor_of(rows, dim) else {
        return Vec::new();
    };
    let probs = softmax(model.forward(x), 1);
    let data = probs.into_data().to_vec::<f32>().unwrap();
    data.chunks(NUM_ACTS).map(|c| c.to_vec()).collect()
}

fn tensor_of(rows: &[Vec<f32>], dim: usize) -> Option<Tensor<InferBackend, 2>> {
    if rows.is_empty() {
        return None;
    }
    let device = Default::default();
    let n = rows.len();
    let mut flat = Vec::with_capacity(n * dim);
    for r in rows {
        flat.extend_from_slice(r);
    }
    Some(Tensor::<InferBackend, 2>::from_data(
        TensorData::new(flat, [n, dim]),
        &device,
    ))
}

/// Load previously-trained weights from `path` (the recorder appends `.postcard`).
/// The architecture must match what `train` produced.
pub fn load(path: &str, dim: usize) -> Option<ConvoNet<InferBackend>> {
    let device = Default::default();
    let model = ConvoNet::<InferBackend>::new(&device, dim, HIDDEN, NUM_ACTS);
    let recorder = PostcardFileRecorder::<FullPrecisionSettings>::new();
    let record = recorder.load(path.into(), &device).ok()?;
    Some(model.load_record(record))
}

/// Persist the trained weights to `path` (`.postcard` is appended by the recorder).
pub fn save(model: ConvoNet<InferBackend>, path: &str) -> std::io::Result<()> {
    if let Some(parent) = std::path::Path::new(path).parent() {
        std::fs::create_dir_all(parent)?;
    }
    let recorder = PostcardFileRecorder::<FullPrecisionSettings>::new();
    model
        .save_file(path, &recorder)
        .map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e.to_string()))
}
