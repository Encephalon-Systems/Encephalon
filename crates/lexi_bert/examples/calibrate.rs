// What per-token likelihood does TinyLlama actually assign? The `accepts`
// threshold has to be a measurement, not a guess — and the first guess (0.05)
// rejected everything, which made the scorer useless rather than merely wrong.
use lexi_bert::{gguf::GgufModel, model::LanguageModel};

fn main() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("weights/tinyllama");
    let Ok(m) = GgufModel::load(&dir) else {
        eprintln!("no GGUF weights");
        return;
    };
    println!("{:<44} {:>10}", "sentence", "score");
    for (s, label) in [
        ("The dog barked at the cat.", "good"),
        ("She wants to go home.", "good"),
        ("A dog is a domesticated animal.", "good"),
        ("The child hit the ball.", "good"),
        ("The dog eat the bone.", "BAD"),
        ("Him went to the store.", "BAD"),
        ("She wants to goes home.", "BAD"),
        ("Colorless furiously the of and.", "BAD"),
    ] {
        println!("{:<44} {:>10.5}  {label}", s, m.score_sentence(s));
    }
}
