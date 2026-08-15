//! Quantized GPT-NeoX (Pythia) for GGUF.
//!
//! candle-transformers has no GPT-NeoX at all — quantized or otherwise — so
//! this is written here rather than reached for. It is deliberately the
//! narrowest thing that runs a `gptneox` GGUF: no GQA (the architecture has
//! none), no sliding window, no MoE.
//!
//! Written against `examples/probe_gguf_dump.rs` output on the actual file,
//! not against a description of the architecture. Four things differ from the
//! Llama-shaped models next door, and every one of them is silent when wrong —
//! a mistake produces fluent-looking garbage rather than an error:
//!
//!   * **Rotary covers only PART of each head.** `gptneox.rope.dimension_count`
//!     is 16 against a head_dim of 64, so 25% of each head rotates and the
//!     other 48 dimensions pass through untouched. Rotating all 64 costs
//!     nothing at load time and destroys the model at inference.
//!   * **Parallel residual.** Attention and MLP both read the SAME input and
//!     their outputs are summed into it (`use_parallel_residual`), rather than
//!     the MLP reading the attention's output. Both orders run; only one is
//!     this model.
//!   * **LayerNorm with bias**, not RMSNorm — and biases on every projection,
//!     which the Llama family does not have.
//!   * **Packed QKV.** One `attn_qkv` tensor holds all three.
//!
//! The QKV layout is the trap worth naming. HF stores GPT-NeoX's
//! `query_key_value` interleaved PER HEAD — `[n_head, 3, head_dim, hidden]` —
//! but llama.cpp's converter rewrites it into three contiguous blocks
//! `[Q_all; K_all; V_all]` on the way into a GGUF. So the split here is a
//! plain `narrow`, and that is a fact about the FILE, not about the
//! architecture. If a GGUF ever arrives with the HF layout, the symptom is
//! coherent-looking but wrong text, and `examples/probe_gptneox.rs` is what
//! catches it.

use candle_core::quantized::{gguf_file, QMatMul};
use candle_core::{DType, Device, IndexOp, Module, Result, Tensor};
use candle_nn::{Embedding, LayerNorm};
use std::collections::HashMap;

/// Rotary base. GGUF carries no `gptneox.rope.freq_base`, and HF's
/// `rotary_emb_base` default — which Pythia uses — is 10000.
const DEFAULT_ROPE_FREQ_BASE: f32 = 10000.0;

struct LayerWeights {
    attn_qkv: QMatMul,
    attn_qkv_bias: Tensor,
    attn_output: QMatMul,
    attn_output_bias: Tensor,
    attn_norm: LayerNorm,
    ffn_norm: LayerNorm,
    ffn_up: QMatMul,
    ffn_up_bias: Tensor,
    ffn_down: QMatMul,
    ffn_down_bias: Tensor,
    n_head: usize,
    head_dim: usize,
    /// How many of `head_dim` actually rotate. The rest pass through.
    rope_dim: usize,
    cos: Tensor,
    sin: Tensor,
    kv_cache: Option<(Tensor, Tensor)>,
}

impl LayerWeights {
    /// Rotate the leading `rope_dim` of each head, leave the tail alone.
    fn apply_rotary(&self, x: &Tensor, index_pos: usize) -> Result<Tensor> {
        let (_b, _h, seq_len, _d) = x.dims4()?;
        let cos = self.cos.narrow(0, index_pos, seq_len)?;
        let sin = self.sin.narrow(0, index_pos, seq_len)?;

        // Whole head rotates: no split needed.
        if self.rope_dim == self.head_dim {
            return candle_nn::rotary_emb::rope(&x.contiguous()?, &cos, &sin);
        }

        let rotating = x.narrow(3, 0, self.rope_dim)?.contiguous()?;
        let passthrough = x
            .narrow(3, self.rope_dim, self.head_dim - self.rope_dim)?
            .contiguous()?;
        let rotated = candle_nn::rotary_emb::rope(&rotating, &cos, &sin)?;
        Tensor::cat(&[rotated, passthrough], 3)?.contiguous()
    }

    fn forward_attn(
        &mut self,
        x: &Tensor,
        mask: Option<&Tensor>,
        index_pos: usize,
    ) -> Result<Tensor> {
        let (b_sz, seq_len, n_embd) = x.dims3()?;

        let qkv = self.attn_qkv.forward(x)?.broadcast_add(&self.attn_qkv_bias)?;
        // Three contiguous blocks, not per-head interleaving — see the module
        // note. `n_embd` each, because GPT-NeoX has no grouped-query attention.
        let q = qkv.narrow(2, 0, n_embd)?;
        let k = qkv.narrow(2, n_embd, n_embd)?;
        let v = qkv.narrow(2, 2 * n_embd, n_embd)?;

        let shape = (b_sz, seq_len, self.n_head, self.head_dim);
        let q = q.reshape(shape)?.transpose(1, 2)?.contiguous()?;
        let k = k.reshape(shape)?.transpose(1, 2)?.contiguous()?;
        let v = v.reshape(shape)?.transpose(1, 2)?.contiguous()?;

        let q = self.apply_rotary(&q, index_pos)?;
        let k = self.apply_rotary(&k, index_pos)?;

        let (k, v) = match &self.kv_cache {
            Some((k_cache, v_cache)) if index_pos != 0 => (
                Tensor::cat(&[k_cache, &k], 2)?.contiguous()?,
                Tensor::cat(&[v_cache, &v], 2)?.contiguous()?,
            ),
            _ => (k, v),
        };
        self.kv_cache = Some((k.clone(), v.clone()));

        let att = (q.matmul(&k.t()?)? / (self.head_dim as f64).sqrt())?;
        let att = match mask {
            None => att,
            Some(mask) => att.broadcast_add(mask)?,
        };
        let att = candle_nn::ops::softmax_last_dim(&att)?;
        let y = att.matmul(&v)?.transpose(1, 2)?.reshape((b_sz, seq_len, n_embd))?;
        self.attn_output.forward(&y)?.broadcast_add(&self.attn_output_bias)
    }

    fn forward_mlp(&self, x: &Tensor) -> Result<Tensor> {
        let h = self.ffn_up.forward(x)?.broadcast_add(&self.ffn_up_bias)?;
        // HF's `hidden_act: "gelu"` is the exact erf form, not the tanh
        // approximation candle's `gelu()` uses.
        let h = h.gelu_erf()?;
        self.ffn_down.forward(&h)?.broadcast_add(&self.ffn_down_bias)
    }
}

pub struct ModelWeights {
    tok_embeddings: Embedding,
    layers: Vec<LayerWeights>,
    output_norm: LayerNorm,
    output: QMatMul,
    /// Attention and MLP read the same input, rather than one feeding the
    /// other. True for Pythia and GPT-NeoX-20B; the sequential form is kept
    /// because the flag exists and some derivatives set it false.
    parallel_residual: bool,
    masks: HashMap<(usize, usize), Tensor>,
    device: Device,
}

/// Frequencies for the ROTATING part of a head only, so `rope_dim` rather
/// than `head_dim` sets the width.
fn precompute_freqs(
    rope_dim: usize,
    freq_base: f32,
    context_length: usize,
    device: &Device,
) -> Result<(Tensor, Tensor)> {
    let theta: Vec<_> = (0..rope_dim)
        .step_by(2)
        .map(|i| 1f32 / freq_base.powf(i as f32 / rope_dim as f32))
        .collect();
    let theta = Tensor::new(theta.as_slice(), device)?;
    let idx_theta = Tensor::arange(0, context_length as u32, device)?
        .to_dtype(DType::F32)?
        .reshape((context_length, 1))?
        .matmul(&theta.reshape((1, theta.elem_count()))?)?;
    Ok((idx_theta.cos()?, idx_theta.sin()?))
}

impl ModelWeights {
    pub fn from_gguf<R: std::io::Seek + std::io::Read>(
        ct: gguf_file::Content,
        reader: &mut R,
        device: &Device,
    ) -> Result<Self> {
        let md_get = |s: &str| match ct.metadata.get(s) {
            None => candle_core::bail!("cannot find {s} in metadata"),
            Some(v) => Ok(v),
        };

        let n_head = md_get("gptneox.attention.head_count")?.to_u32()? as usize;
        let embedding_length = md_get("gptneox.embedding_length")?.to_u32()? as usize;
        let block_count = md_get("gptneox.block_count")?.to_u32()? as usize;
        let context_length = md_get("gptneox.context_length")?.to_u32()? as usize;
        let layer_norm_eps = md_get("gptneox.attention.layer_norm_epsilon")?.to_f32()? as f64;
        let parallel_residual = md_get("gptneox.use_parallel_residual")
            .and_then(|v| v.to_bool())
            .unwrap_or(true);
        let rope_freq_base = md_get("gptneox.rope.freq_base")
            .and_then(|v| v.to_f32())
            .unwrap_or(DEFAULT_ROPE_FREQ_BASE);

        let head_dim = embedding_length / n_head;
        // The partial-rotary width. Absent, the whole head rotates — which is
        // the Llama convention, and the right fallback for a file that does
        // not say otherwise.
        let rope_dim = md_get("gptneox.rope.dimension_count")
            .and_then(|v| v.to_u32())
            .map(|v| v as usize)
            .unwrap_or(head_dim);
        if rope_dim > head_dim || rope_dim % 2 != 0 {
            candle_core::bail!(
                "rope.dimension_count {rope_dim} is not a usable even split of head_dim {head_dim}"
            );
        }

        let (cos, sin) = precompute_freqs(rope_dim, rope_freq_base, context_length, device)?;

        let tok_embeddings = ct.tensor(reader, "token_embd.weight", device)?;
        let tok_embeddings = Embedding::new(tok_embeddings.dequantize(device)?, embedding_length);
        let output_norm = layer_norm(&ct, reader, "output_norm", layer_norm_eps, device)?;
        // Pythia unties its embedding and output matrices, but a tied file is
        // valid GGUF and simply omits `output.weight`.
        let output = match ct.tensor(reader, "output.weight", device) {
            Ok(t) => QMatMul::from_qtensor(t)?,
            Err(_) => QMatMul::from_qtensor(ct.tensor(reader, "token_embd.weight", device)?)?,
        };

        let mut layers = Vec::with_capacity(block_count);
        for i in 0..block_count {
            let p = format!("blk.{i}");
            // Loaded into locals rather than through a closure: `ct.tensor`
            // takes the reader mutably, and a closure capturing it would hold
            // that borrow across the whole struct literal.
            let attn_qkv = ct.tensor(reader, &format!("{p}.attn_qkv.weight"), device)?;
            let attn_qkv_bias = ct.tensor(reader, &format!("{p}.attn_qkv.bias"), device)?;
            let attn_output = ct.tensor(reader, &format!("{p}.attn_output.weight"), device)?;
            let attn_output_bias = ct.tensor(reader, &format!("{p}.attn_output.bias"), device)?;
            let ffn_up = ct.tensor(reader, &format!("{p}.ffn_up.weight"), device)?;
            let ffn_up_bias = ct.tensor(reader, &format!("{p}.ffn_up.bias"), device)?;
            let ffn_down = ct.tensor(reader, &format!("{p}.ffn_down.weight"), device)?;
            let ffn_down_bias = ct.tensor(reader, &format!("{p}.ffn_down.bias"), device)?;
            let attn_norm = layer_norm(&ct, reader, &format!("{p}.attn_norm"), layer_norm_eps, device)?;
            let ffn_norm = layer_norm(&ct, reader, &format!("{p}.ffn_norm"), layer_norm_eps, device)?;

            layers.push(LayerWeights {
                attn_qkv: QMatMul::from_qtensor(attn_qkv)?,
                attn_qkv_bias: attn_qkv_bias.dequantize(device)?,
                attn_output: QMatMul::from_qtensor(attn_output)?,
                attn_output_bias: attn_output_bias.dequantize(device)?,
                attn_norm,
                ffn_norm,
                ffn_up: QMatMul::from_qtensor(ffn_up)?,
                ffn_up_bias: ffn_up_bias.dequantize(device)?,
                ffn_down: QMatMul::from_qtensor(ffn_down)?,
                ffn_down_bias: ffn_down_bias.dequantize(device)?,
                n_head,
                head_dim,
                rope_dim,
                cos: cos.clone(),
                sin: sin.clone(),
                kv_cache: None,
            });
        }

        Ok(Self {
            tok_embeddings,
            layers,
            output_norm,
            output,
            parallel_residual,
            masks: HashMap::new(),
            device: device.clone(),
        })
    }

    /// Additive causal mask: 0 where attention is allowed, -inf where not.
    /// Additive rather than `where_cond` so the cached tensor can be broadcast
    /// straight onto the scores.
    fn mask(&mut self, seq_len: usize, index_pos: usize) -> Result<Tensor> {
        if let Some(mask) = self.masks.get(&(seq_len, index_pos)) {
            return Ok(mask.clone());
        }
        let total = seq_len + index_pos;
        let values: Vec<f32> = (0..seq_len)
            .flat_map(|i| {
                (0..total).map(move |j| if j > i + index_pos { f32::NEG_INFINITY } else { 0.0 })
            })
            .collect();
        let mask = Tensor::from_vec(values, (1, 1, seq_len, total), &self.device)?;
        self.masks.insert((seq_len, index_pos), mask.clone());
        Ok(mask)
    }

    pub fn forward(&mut self, x: &Tensor, index_pos: usize) -> Result<Tensor> {
        let (_b_sz, seq_len) = x.dims2()?;
        // A single token attends to everything behind it, so there is nothing
        // to mask; building one would be a (1 x total) tensor of zeros.
        let mask = if seq_len == 1 { None } else { Some(self.mask(seq_len, index_pos)?) };

        let parallel = self.parallel_residual;
        let mut layer_in = self.tok_embeddings.forward(x)?;
        for layer in self.layers.iter_mut() {
            let attn = layer.forward_attn(
                &layer.attn_norm.forward(&layer_in)?,
                mask.as_ref(),
                index_pos,
            )?;
            layer_in = if parallel {
                // Both branches read the ORIGINAL input.
                let mlp = layer.forward_mlp(&layer.ffn_norm.forward(&layer_in)?)?;
                ((layer_in + attn)? + mlp)?
            } else {
                let h = (layer_in + attn)?;
                let mlp = layer.forward_mlp(&layer.ffn_norm.forward(&h)?)?;
                (h + mlp)?
            };
        }

        // Only the last position's logits are ever sampled, so the output
        // projection runs on one row instead of the whole sequence — the
        // vocabulary is 50,304 wide and this is the largest matmul in the
        // model.
        let last = layer_in.i((.., seq_len - 1..))?;
        self.output.forward(&self.output_norm.forward(&last)?)
    }

    /// Forget the cached keys and values, so an unrelated prompt does not
    /// attend to the previous one.
    pub fn clear_kv_cache(&mut self) {
        for layer in self.layers.iter_mut() {
            layer.kv_cache = None;
        }
    }
}

/// GPT-NeoX normalizes with LayerNorm, which carries a bias — the Llama family
/// uses RMSNorm and has none, so this cannot borrow their loader.
fn layer_norm<R: std::io::Seek + std::io::Read>(
    ct: &gguf_file::Content,
    reader: &mut R,
    prefix: &str,
    eps: f64,
    device: &Device,
) -> Result<LayerNorm> {
    let weight = ct.tensor(reader, &format!("{prefix}.weight"), device)?.dequantize(device)?;
    let bias = ct.tensor(reader, &format!("{prefix}.bias"), device)?.dequantize(device)?;
    Ok(LayerNorm::new(weight, bias, eps))
}
