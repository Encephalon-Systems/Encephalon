//! ONNX inference via the `ort` (onnxruntime) crate.

use std::collections::HashMap;
use std::path::Path;
use std::cell::RefCell;

use ort::session::builder::GraphOptimizationLevel;
use tokenizers::Tokenizer;

use crate::chat::{self, Template};
use crate::model::LanguageModel;

const MAX_NEW_TOKENS: usize = 320;
const MAX_NEW_TOKENS_REASONING: usize = 512;

pub const DEFAULT_TEMPERATURE: f64 = 0.3;

pub struct OnnxModel {
    session: RefCell<ort::session::Session>,
    tokenizer: Tokenizer,
    template: Template,
    eos: u32,
    name: String,
    input_names: Vec<String>,
    output_names: Vec<String>,
    config: OnnxConfig,
}

#[derive(Debug, Clone)]
pub struct OnnxConfig {
    pub model_type: String,
    pub vocab_size: usize,
    pub hidden_size: usize,
    pub num_attention_heads: usize,
    pub num_hidden_layers: usize,
    pub max_position_embeddings: usize,
    pub eos_token_id: Option<u32>,
    pub pad_token_id: Option<u32>,
}

impl OnnxConfig {
    fn from_file(path: &Path) -> Result<Self, String> {
        let text = std::fs::read_to_string(path).map_err(|e| e.to_string())?;

        let cfg: serde_json::Value = serde_json::from_str(&text)
            .map_err(|e| format!("invalid config.json: {e}"))?;

        Ok(Self {
            model_type: cfg
                .get("model_type")
                .and_then(|v| v.as_str())
                .unwrap_or("llama")
                .to_string(),

            vocab_size: cfg
                .get("vocab_size")
                .and_then(|v| v.as_u64())
                .unwrap_or(32000) as usize,

            hidden_size: cfg
                .get("hidden_size")
                .and_then(|v| v.as_u64())
                .unwrap_or(4096) as usize,

            num_attention_heads: cfg
                .get("num_attention_heads")
                .and_then(|v| v.as_u64())
                .unwrap_or(32) as usize,

            num_hidden_layers: cfg
                .get("num_hidden_layers")
                .and_then(|v| v.as_u64())
                .unwrap_or(32) as usize,

            max_position_embeddings: cfg
                .get("max_position_embeddings")
                .and_then(|v| v.as_u64())
                .unwrap_or(2048) as usize,

            eos_token_id: cfg
                .get("eos_token_id")
                .and_then(|v| v.as_u64())
                .map(|v| v as u32),

            pad_token_id: cfg
                .get("pad_token_id")
                .and_then(|v| v.as_u64())
                .map(|v| v as u32),
        })
    }
}

impl OnnxModel {
    pub fn load(dir: &Path) -> Result<Self, String> {
        let onnx = std::fs::read_dir(dir)
            .map_err(|e| format!("cannot read {}: {e}", dir.display()))?
            .flatten()
            .map(|entry| entry.path())
            .find(|p| {
                p.extension()
                    .map(|e| e == "onnx")
                    .unwrap_or(false)
            })
            .ok_or_else(|| format!("no ONNX model found in {}", dir.display()))?;

        let tokenizer_path = dir.join("tokenizer.json");

        if !tokenizer_path.exists() {
            return Err(format!("missing tokenizer: {}", tokenizer_path.display()));
        }

        let config_path = dir.join("config.json");

        let config = if config_path.exists() {
            OnnxConfig::from_file(&config_path)?
        } else {
            OnnxConfig {
                model_type: "llama".into(),
                vocab_size: 32000,
                hidden_size: 4096,
                num_attention_heads: 32,
                num_hidden_layers: 32,
                max_position_embeddings: 2048,
                eos_token_id: None,
                pad_token_id: None,
            }
        };

        let session = ort::session::Session::builder()
            .map_err(|e| format!("session builder: {e}"))?
            .with_optimization_level(GraphOptimizationLevel::Level3)
            .map_err(|e| format!("optimization: {e}"))?
            .commit_from_file(&onnx)
            .map_err(|e| format!("loading ONNX: {e}"))?;

        let input_names: Vec<String> = session
            .inputs()
            .iter()
            .map(|x| x.name().to_string())
            .collect();

        let output_names: Vec<String> = session
            .outputs()
            .iter()
            .map(|x| x.name().to_string())
            .collect();

        let tokenizer = Tokenizer::from_file(&tokenizer_path).map_err(|e| e.to_string())?;

        let template = Template::detect(&tokenizer);

        // Try to get EOS from common tokens or config
        let eos = tokenizer
            .token_to_id("</s>")
            .or_else(|| tokenizer.token_to_id("<|endoftext|>"))
            .or_else(|| tokenizer.token_to_id("<｜end▁of▁sentence｜>"))
            .or_else(|| tokenizer.token_to_id("<eos>"))
            .or_else(|| tokenizer.token_to_id("[EOS]"))
            .or(config.eos_token_id)
            .unwrap_or(2);

        Ok(Self {
            session: RefCell::new(session),
            tokenizer,
            template,
            eos,
            name: format!(
                "{} (ONNX)",
                dir.file_name()
                    .map(|x| x.to_string_lossy())
                    .unwrap_or_default()
            ),
            input_names,
            output_names,
            config,
        })
    }

    fn budget(&self) -> usize {
        match self.template {
            Template::DeepSeekR1 => MAX_NEW_TOKENS_REASONING,
            _ => MAX_NEW_TOKENS,
        }
    }

    // Forward pass for a full sequence of tokens
    fn forward_tokens(
        &self,
        tokens: &[u32],
    ) -> Result<Vec<f32>, String> {
        let seq_len = tokens.len();
        
        // Use dynamic Value type for all inputs
        let input_ids: ort::value::Value = ort::value::Tensor::from_array(
            ([1usize, seq_len], tokens.iter().map(|&t| t as i64).collect::<Vec<_>>())
        )
        .map_err(|e| format!("input tensor: {e}"))?
        .into();

        let position_ids: ort::value::Value = ort::value::Tensor::from_array(
            ([1usize, seq_len], (0..seq_len as i64).collect::<Vec<_>>())
        )
        .map_err(|e| format!("position tensor: {e}"))?
        .into();

        let mut inputs = HashMap::new();

        let input_name = self
            .input_names
            .iter()
            .find(|name| name.contains("input_ids"))
            .cloned()
            .unwrap_or_else(|| "input_ids".into());

        inputs.insert(input_name, input_ids);

        if self.input_names.iter().any(|x| x.contains("attention_mask")) {
            let attention_mask: ort::value::Value = ort::value::Tensor::from_array(
                ([1usize, seq_len], vec![1i64; seq_len])
            )
            .map_err(|e| format!("attention mask tensor: {e}"))?
            .into();
            inputs.insert("attention_mask".to_string(), attention_mask);
        }

        if self.input_names.iter().any(|x| x.contains("position_ids")) {
            inputs.insert("position_ids".to_string(), position_ids);
        }

        // For models that require KV cache inputs, provide empty tensors
        let has_kv_cache = self.input_names.iter().any(|x| x.contains("past_key_values") || x.contains("past_key"));
        
        if has_kv_cache {
            for name in &self.input_names {
                if name.contains("past_key_values") || name.contains("past_key") {
                    let num_heads = self.config.num_attention_heads as i64;
                    let head_dim = (self.config.hidden_size / self.config.num_attention_heads) as i64;
                    let shape = vec![1, num_heads, 0, head_dim];
                    
                    let empty_tensor: ort::value::Value = ort::value::Tensor::from_array(
                        (shape.as_slice(), Vec::<f32>::new())
                    )
                    .map_err(|e| format!("create KV cache tensor for {}: {e}", name))?
                    .into();
                    
                    inputs.insert(name.clone(), empty_tensor);
                }
            }
        }

        let mut session_borrow = self.session.borrow_mut();
        let outputs = session_borrow
            .run(inputs)
            .map_err(|e| format!("inference: {e}"))?;

        let output_name = self
            .output_names
            .iter()
            .find(|x| x.contains("logits") || x.contains("output"))
            .cloned()
            .unwrap_or_else(|| self.output_names[0].clone());

        let value = outputs
            .get(output_name.as_str())
            .ok_or_else(|| "missing logits output".to_string())?;

        let (shape, data) = value
            .try_extract_tensor::<f32>()
            .map_err(|e| format!("extract logits: {e}"))?;

        if data.is_empty() {
            return Err("empty logits".into());
        }

        if shape.len() == 3 {
            let seq_len_in = shape[1] as usize;
            let vocab = shape[2] as usize;

            let start = (seq_len_in - 1) * vocab;

            if start + vocab <= data.len() {
                return Ok(data[start..start + vocab].to_vec());
            }
        }

        Ok(data.to_vec())
    }

    fn generate(
        &self,
        prompt: &str,
        seed: u64,
        temperature: f64,
    ) -> Result<String, String> {
        use rand::{Rng, SeedableRng};

        let encoding = self.tokenizer
            .encode(prompt, true)
            .map_err(|e| e.to_string())?;

        let mut tokens: Vec<u32> = encoding.get_ids().to_vec();

        if tokens.is_empty() {
            return Ok(String::new());
        }

        let mut rng = rand::rngs::StdRng::seed_from_u64(seed);
        let mut produced = Vec::new();

        for _ in 0..self.budget() {
            let logits = self.forward_tokens(&tokens)?;

            let next_token = if temperature <= f64::EPSILON {
                logits
                    .iter()
                    .enumerate()
                    .max_by(|(_, a), (_, b)| {
                        a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal)
                    })
                    .map(|(i, _)| i as u32)
                    .unwrap_or(self.eos)
            } else {
                let scaled: Vec<f64> = logits
                    .iter()
                    .map(|v| *v as f64 / temperature)
                    .collect();

                let max = scaled
                    .iter()
                    .fold(f64::NEG_INFINITY, |a, &b| a.max(b));

                let exp: Vec<f64> = scaled
                    .iter()
                    .map(|v| (v - max).exp())
                    .collect();

                let sum: f64 = exp.iter().sum();
                let mut sample = rng.r#gen::<f64>();
                let mut selected = self.eos;

                for (i, value) in exp.iter().enumerate() {
                    sample -= *value / sum;
                    if sample <= 0.0 {
                        selected = i as u32;
                        break;
                    }
                }

                selected
            };

            if next_token == self.eos {
                break;
            }

            tokens.push(next_token);
            produced.push(next_token);
        }

        self.tokenizer
            .decode(&produced, true)
            .map_err(|e| e.to_string())
    }

    fn generate_clean(
        &self,
        prompt: &str,
        seed: u64,
        temperature: f64,
    ) -> Result<String, String> {
        let mut output = self.generate(prompt, seed, temperature)?;

        if self.template == Template::DeepSeekR1 && chat::thought_unfinished(&output) {
            let extended = format!("{}{}", prompt, chat::FORCED_CLOSE);
            output = self.generate(&extended, seed, temperature)?;
        }

        Ok(output)
    }

    pub fn reply_with_facts(
        &self,
        history: &[(String, String)],
        user: &str,
        facts: &str,
        seed: u64,
    ) -> Result<String, String> {
        self.reply_at(history, user, facts, seed, DEFAULT_TEMPERATURE)
    }

    pub fn reply_at(
        &self,
        history: &[(String, String)],
        user: &str,
        facts: &str,
        seed: u64,
        temperature: f64,
    ) -> Result<String, String> {
        let prompt = self.template.prompt(history, user, facts);
        let answer = self.generate_clean(&prompt, seed, temperature)?;
        Ok(chat::clean(&answer))
    }
}

impl LanguageModel for OnnxModel {
    fn name(&self) -> &str {
        &self.name
    }

    fn rank_fillers(
        &self,
        prefix: &str,
        suffix: &str,
        candidates: &[String],
    ) -> Vec<(String, f32)> {
        let mut scored = candidates
            .iter()
            .map(|candidate| {
                let sentence = crate::masked::fill_public(prefix, candidate, suffix);
                (candidate.clone(), self.score_sentence(&sentence))
            })
            .collect::<Vec<_>>();

        scored.sort_by(|a, b| {
            b.1.partial_cmp(&a.1)
                .unwrap_or(std::cmp::Ordering::Equal)
                .then_with(|| a.0.cmp(&b.0))
        });

        scored
    }

    fn score_sentence(
        &self,
        sentence: &str,
    ) -> f32 {
        let encoding = match self.tokenizer.encode(sentence, true) {
            Ok(v) => v,
            Err(_) => return 0.0,
        };

        let ids = encoding.get_ids();

        if ids.len() < 2 {
            return 0.0;
        }

        let mut total = 0.0f32;
        let mut count = 0usize;

        match self.forward_tokens(ids) {
            Ok(logits) => {
                let vocab_size = self.config.vocab_size;
                let seq_len = ids.len();
                
                for position in 0..seq_len - 1 {
                    let start = position * vocab_size;
                    if start + vocab_size > logits.len() {
                        continue;
                    }
                    
                    let logits_slice = &logits[start..start + vocab_size];
                    let target_id = ids[position + 1];
                    
                    let max = logits_slice
                        .iter()
                        .fold(f32::NEG_INFINITY, |a, &b| a.max(b));
                    
                    let mut sum = 0.0f64;
                    let mut target = f32::NEG_INFINITY;
                    
                    for (i, &value) in logits_slice.iter().enumerate() {
                        sum += ((value - max) as f64).exp();
                        if i as u32 == target_id {
                            target = value;
                        }
                    }
                    
                    if target.is_finite() && sum > 0.0 {
                        let log_probability = target - max - sum.ln() as f32;
                        total += log_probability;
                        count += 1;
                    }
                }
            }
            Err(_) => return 0.0,
        }

        if count == 0 {
            return 0.0;
        }

        (total / count as f32).exp()
    }

    fn accepts(
        &self,
        sentence: &str,
    ) -> bool {
        self.score_sentence(sentence) > 0.003
    }
}