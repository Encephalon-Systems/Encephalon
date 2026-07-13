// src/ml/model.rs - The Burn model: a small feed-forward grammaticality net.

use burn::module::Module;
use burn::nn::{Linear, LinearConfig, Relu};
use burn::tensor::{backend::Backend, Tensor};

/// A 3-layer MLP mapping POS features to {invalid, valid} logits.
#[derive(Module, Debug)]
pub struct GrammarNet<B: Backend> {
    fc1: Linear<B>,
    fc2: Linear<B>,
    fc3: Linear<B>,
    act: Relu,
}

impl<B: Backend> GrammarNet<B> {
    pub fn new(device: &B::Device, input: usize, hidden: usize, classes: usize) -> Self {
        Self {
            fc1: LinearConfig::new(input, hidden).init(device),
            fc2: LinearConfig::new(hidden, hidden / 2).init(device),
            fc3: LinearConfig::new(hidden / 2, classes).init(device),
            act: Relu::new(),
        }
    }

    /// `x`: [batch, input] -> logits [batch, classes].
    pub fn forward(&self, x: Tensor<B, 2>) -> Tensor<B, 2> {
        let x = self.act.forward(self.fc1.forward(x));
        let x = self.act.forward(self.fc2.forward(x));
        self.fc3.forward(x)
    }

    /// Input width of the first layer. Loaded weights carry their own shapes,
    /// so after `load_record` this tells whether they match the expected
    /// feature dimension — a mismatch (stale weights from an older feature
    /// encoding) would otherwise only surface as a panic mid-forward.
    pub fn input_dim(&self) -> usize {
        self.fc1.weight.shape()[0]
    }
}
