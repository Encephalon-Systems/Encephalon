// src/ml/train.rs - Manual training loop (full-batch Adam + cross-entropy).
//
// We deliberately use a hand-written loop over the autodiff backend rather than
// Burn's `Learner` infrastructure: it keeps the dependency surface small and the
// "watch it learn" output explicit. CPU `ndarray` backend, so no GPU/driver deps.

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

use super::data::Sample;
use super::model::GrammarNet;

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
/// The trained model in inference form — what `load` returns and callers hold.
pub type InferModel = GrammarNet<InferBackend>;

/// Hidden-layer width. Defined once so `train` (which builds the net) and `load`
/// (which must reconstruct the identical architecture before reading weights)
/// can never drift apart.
pub const HIDDEN: usize = 96;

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

/// Train the classifier, invoking `on_epoch` after each epoch so callers can
/// display live progress. Returns the BEST inference model seen during training
/// (by validation accuracy, or training accuracy when there is no val set) —
/// not necessarily the last epoch's, so cranking `epochs` up never makes the
/// returned model worse.
///
/// `patience` enables early stopping: training halts once that many consecutive
/// epochs pass with no improvement in the selection score. Pass `0` to disable
/// it and always run the full `epochs` budget.
///
/// `resume` warm-starts from previously-saved weights at that path (the bare
/// path `save`/`load` use — `.postcard` is appended). When the file is missing or
/// unreadable the run falls back to fresh random init, so passing the model's
/// own path makes repeated runs accumulate learning instead of restarting.
pub fn train<F>(
    train: &[Sample],
    val: &[Sample],
    dim: usize,
    epochs: usize,
    lr: f64,
    patience: usize,
    resume: Option<&str>,
    mut on_epoch: F,
) -> GrammarNet<InferBackend>
where
    F: FnMut(EpochReport),
{
    // Device type is inferred from the first backend-typed use below.
    let device = Default::default();
    let mut model = GrammarNet::<TrainBackend>::new(&device, dim, HIDDEN, 2);

    // Warm start: load prior weights into the fresh net so training continues
    // where the last run left off. A missing/unreadable file is fine — we just
    // keep the random init. So is a DIMENSION mismatch (weights saved under an
    // older feature encoding): loaded records carry their own shapes and would
    // only blow up mid-forward, so verify before adopting them.
    if let Some(path) = resume {
        let recorder = PostcardFileRecorder::<FullPrecisionSettings>::new();
        if let Ok(record) = recorder.load(path.into(), &device) {
            let loaded = model.clone().load_record(record);
            if loaded.input_dim() == dim {
                model = loaded;
            }
        }
    }

    // Weight decay regularizes the (easily-overfit) small MLP; the mini-batch
    // noise below does the rest.
    let mut optim = AdamConfig::new()
        .with_weight_decay(Some(WeightDecayConfig::new(1e-4)))
        .init();

    let x_train = feature_tensor::<TrainBackend>(train, dim, &device);
    let x_val = feature_tensor::<TrainBackend>(val, dim, &device);

    // Keep the best model seen so a late-training overfit can't degrade the
    // returned weights.
    let mut best_model = model.valid();
    let mut best_score = f32::NEG_INFINITY;
    let mut stale = 0usize;

    // Mini-batch SGD: shuffled batches converge faster per epoch than one
    // full-batch step and the gradient noise improves generalization.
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
    // The learning rate halves whenever a third of the patience budget passes
    // without improvement — plateaus get finer steps before early stop fires.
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

        // Evaluate (gradients not needed, but the train backend is fine here).
        let train_acc = accuracy(&model.forward(x_train.clone()), train);
        let val_acc = if val.is_empty() {
            f32::NAN
        } else {
            accuracy(&model.forward(x_val.clone()), val)
        };

        // Select on validation accuracy when available, else training accuracy.
        let score = if val.is_empty() { train_acc } else { val_acc };
        if score > best_score {
            best_score = score;
            best_model = model.valid();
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

/// Run the trained model over a batch of encoded feature vectors, returning the
/// predicted class per row (1 = grammatical).
pub fn predict(model: &GrammarNet<InferBackend>, rows: &[Vec<f32>], dim: usize) -> Vec<i64> {
    let device = Default::default();
    let n = rows.len();
    let mut flat = Vec::with_capacity(n * dim);
    for r in rows {
        flat.extend_from_slice(r);
    }
    let x = Tensor::<InferBackend, 2>::from_data(TensorData::new(flat, [n, dim]), &device);
    model
        .forward(x)
        .argmax(1)
        .into_data()
        .convert::<i64>()
        .to_vec::<i64>()
        .unwrap()
}

/// Like `predict`, but returns the model's confidence that each row is
/// grammatical — the softmax probability of the positive class, in `0.0..=1.0`.
/// Lets callers distinguish a hesitant judgment from a confident one.
pub fn predict_proba(model: &GrammarNet<InferBackend>, rows: &[Vec<f32>], dim: usize) -> Vec<f32> {
    let device = Default::default();
    let n = rows.len();
    let mut flat = Vec::with_capacity(n * dim);
    for r in rows {
        flat.extend_from_slice(r);
    }
    let x = Tensor::<InferBackend, 2>::from_data(TensorData::new(flat, [n, dim]), &device);
    let probs = burn::tensor::activation::softmax(model.forward(x), 1);
    let data = probs.into_data().to_vec::<f32>().unwrap();
    // Two classes per row: [P(invalid), P(valid)]. Return the positive class.
    (0..n).map(|i| data[i * 2 + 1]).collect()
}

/// Load previously-trained weights from `path` (the recorder appends `.postcard`).
/// Returns `None` if no weights file exists yet — or if the saved weights were
/// trained under a different feature dimension (stale encoding), since using
/// them would panic mid-forward.
pub fn load(path: &str, dim: usize) -> Option<GrammarNet<InferBackend>> {
    let device = Default::default();
    let model = GrammarNet::<InferBackend>::new(&device, dim, HIDDEN, 2);
    let recorder = PostcardFileRecorder::<FullPrecisionSettings>::new();
    let record = recorder.load(path.into(), &device).ok()?;
    let loaded = model.load_record(record);
    (loaded.input_dim() == dim).then_some(loaded)
}

/// Persist the trained weights to `path` (`.postcard` is appended by the recorder).
pub fn save(model: GrammarNet<InferBackend>, path: &str) -> std::io::Result<()> {
    if let Some(parent) = std::path::Path::new(path).parent() {
        std::fs::create_dir_all(parent)?;
    }
    let recorder = PostcardFileRecorder::<FullPrecisionSettings>::new();
    model
        .save_file(path, &recorder)
        .map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e.to_string()))
}
