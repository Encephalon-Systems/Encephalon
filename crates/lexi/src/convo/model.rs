// src/convo/model.rs - The Burn model: a small feed-forward dialogue-act net.
//
// Same shape as src/ml/'s GrammarNet (a 3-layer MLP) but multi-class: it maps
// the utterance feature vector to one logit per dialogue act.

use burn::module::Module;
use burn::nn::{Dropout, DropoutConfig, Linear, LinearConfig, Relu};
use burn::tensor::{backend::Backend, Tensor};

/// A 3-layer MLP mapping utterance features to per-act logits. Dropout on the
/// first hidden layer regularises the hashed lexical bag (which is wide and
/// sparse) so the model leans on cues rather than memorising buckets.
#[derive(Module, Debug)]
pub struct ConvoNet<B: Backend> {
    fc1: Linear<B>,
    fc2: Linear<B>,
    fc3: Linear<B>,
    drop: Dropout,
    act: Relu,
}

impl<B: Backend> ConvoNet<B> {
    pub fn new(device: &B::Device, input: usize, hidden: usize, classes: usize) -> Self {
        Self {
            fc1: LinearConfig::new(input, hidden).init(device),
            fc2: LinearConfig::new(hidden, hidden / 2).init(device),
            fc3: LinearConfig::new(hidden / 2, classes).init(device),
            drop: DropoutConfig::new(0.2).init(),
            act: Relu::new(),
        }
    }

    /// `x`: [batch, input] -> logits [batch, classes]. Dropout is active only
    /// under the autodiff (training) backend; it is a no-op at inference.
    pub fn forward(&self, x: Tensor<B, 2>) -> Tensor<B, 2> {
        let x = self.drop.forward(self.act.forward(self.fc1.forward(x)));
        let x = self.act.forward(self.fc2.forward(x));
        self.fc3.forward(x)
    }
}
