// src/textgen/model.rs - The Burn skeleton model: a neural n-gram over POS tags.
//
// Input is the previous CONTEXT tags, one-hot-encoded and concatenated
// (CONTEXT * VOCAB features); output is a distribution over the next tag (VOCAB
// logits). A plain MLP is plenty for this small, low-order language model.

use burn::module::Module;
use burn::nn::{Linear, LinearConfig, Relu};
use burn::tensor::{backend::Backend, Tensor};

/// A 3-layer MLP mapping a flattened context window to next-tag logits.
#[derive(Module, Debug)]
pub struct SkeletonNet<B: Backend> {
    fc1: Linear<B>,
    fc2: Linear<B>,
    fc3: Linear<B>,
    act: Relu,
}

impl<B: Backend> SkeletonNet<B> {
    pub fn new(device: &B::Device, input: usize, hidden: usize, vocab: usize) -> Self {
        Self {
            fc1: LinearConfig::new(input, hidden).init(device),
            fc2: LinearConfig::new(hidden, hidden).init(device),
            fc3: LinearConfig::new(hidden, vocab).init(device),
            act: Relu::new(),
        }
    }

    /// `x`: [batch, input] -> next-tag logits [batch, vocab].
    pub fn forward(&self, x: Tensor<B, 2>) -> Tensor<B, 2> {
        let x = self.act.forward(self.fc1.forward(x));
        let x = self.act.forward(self.fc2.forward(x));
        self.fc3.forward(x)
    }
}
