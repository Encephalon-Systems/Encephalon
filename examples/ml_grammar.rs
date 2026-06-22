// examples/ml_grammar.rs - Dedicated ML trainer for the grammaticality classifier.
//
// Run with:   cargo run --release --example ml_grammar --features ml
//
// This is the ONLY place the quarantined `src/ml/` module is compiled. It is
// pulled in via #[path] so the library and binary are never modified, and Burn
// is linked only because the `ml` feature is active. The model is a read-only
// observer: it learns from the Validator's verdicts and writes its own weights.

// Include the sealed model code without touching src/lib.rs.
#[path = "../src/ml/mod.rs"]
mod ml;

use lexicon_grammaticae::lexicon::Lexicon;
use lexicon_grammaticae::patterns::init_patterns;
use lexicon_grammaticae::validator::Validator;

use ml::{data, train};

fn main() {
    println!("== Grammaticality classifier (Burn, quarantined / read-only) ==\n");

    // 1. Load the engine exactly as the generator/validator examples do. We only
    //    READ from it.
    let mut lexicon = Lexicon::new();
    lexicon.load_all();
    init_patterns(&mut lexicon);
    let validator = Validator::new(&lexicon);

    // 2. Build a labeled dataset by asking the Validator about synthesized
    //    sentences (template fills + order corruptions + random bags).
    println!("Building dataset from Validator verdicts...");
    let dataset = data::build(&validator, &lexicon, 6000, 0.2);
    println!(
        "  {} train / {} val examples, {} features each\n",
        dataset.train.len(),
        dataset.val.len(),
        dataset.feature_dim
    );

    if dataset.train.len() < 10 {
        eprintln!("Not enough labeled data to train; aborting.");
        return;
    }

    // 3. Train automatically, printing progress as it learns. We give it a long
    //    epoch budget but let early stopping (patience) cut it off once val
    //    accuracy plateaus, and warm-start from any weights a prior run saved so
    //    repeated runs keep building on what was already learned.
    println!("Training:");
    let model = train::train(
        &dataset.train,
        &dataset.val,
        dataset.feature_dim,
        600,                  // generous ceiling; early stopping usually ends sooner
        1e-3,
        60,                   // patience: stop after 60 epochs with no val gain
        Some(ml::MODEL_PATH), // warm-start from prior weights when present
        |r| {
            println!(
                "  epoch {:>3}  loss {:.4}  train_acc {:.3}  val_acc {:.3}",
                r.epoch, r.loss, r.train_acc, r.val_acc
            );
        },
    );

    // 4. Show the learned model judging a few held-out sentences.
    println!("\nLearned judgments:");
    let probes = [
        "the dog barked",
        "barked the dog",
        "the dog is big",
        "big is dog the",
        "she ran quickly",
        "quickly she the",
        "the dogs run",
        "the dogs runs",
    ];
    let feats: Vec<Vec<f32>> = probes
        .iter()
        .map(|s| ml::features::encode(&validator.get_tags(s)))
        .collect();
    let preds = train::predict(&model, &feats, dataset.feature_dim);
    for (s, p) in probes.iter().zip(preds.iter()) {
        let verdict = if *p == 1 { "grammatical" } else { "ungrammatical" };
        let truth = validator.is_valid(s);
        let mark = if (*p == 1) == truth { "✓" } else { "✗" };
        println!("  {} model: {:<14} (validator: {})  \"{}\"", mark, verdict, truth, s);
    }

    // 5. Persist the learned weights into the model folder (its only output).
    match train::save(model, ml::MODEL_PATH) {
        Ok(()) => println!("\nSaved weights to {}.bin", ml::MODEL_PATH),
        Err(e) => eprintln!("\nCould not save weights: {e}"),
    }
}
