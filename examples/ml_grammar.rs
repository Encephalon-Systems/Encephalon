// examples/ml_grammar.rs - Dedicated ML trainer for the grammaticality classifier.
//
// Run with:   cargo run --release --example ml_grammar --features ml
// Train on a Markdown corpus too:
//             cargo run --release --example ml_grammar --features ml -- <corpus-dir>
//
// This is the ONLY place the quarantined `src/ml/` module is compiled. It is
// pulled in via #[path] so the library and binary are never modified, and Burn
// is linked only because the `ml` feature is active. The model is a read-only
// observer: it learns from the Validator's verdicts and writes its own weights.
//
// When a corpus path is given, the (dependency-free) `src/markdown/` reader —
// also pulled in via #[path] — extracts sentences from every *.md file under it;
// those sentences are labeled by the Validator and folded into the training set,
// so the classifier learns from real prose as well as synthesized examples.

// Include the sealed model code without touching src/lib.rs.
#[path = "../src/ml/mod.rs"]
mod ml;

// Include the quarantined Markdown reader the same way (pure std, no extra deps).
#[path = "../src/markdown/mod.rs"]
#[allow(dead_code)] // each example uses a different subset of the vendored module
mod markdown;

use lexicon_grammaticae::lexicon::Lexicon;
use lexicon_grammaticae::patterns::init_patterns;
use lexicon_grammaticae::validator::Validator;
use rand::seq::SliceRandom;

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
    let mut dataset = data::build(&validator, &lexicon, 6000, 0.2);
    println!(
        "  synthesized: {} train / {} val examples, {} features each",
        dataset.train.len(),
        dataset.val.len(),
        dataset.feature_dim
    );

    // 2b. Optionally fold in a real Markdown corpus (first CLI argument). Every
    //     *.md under the path is read, split into sentences, labeled by the
    //     Validator, class-balanced, and split into the train/val sets.
    if let Some(corpus_dir) = std::env::args().nth(1) {
        fold_in_corpus(&validator, &mut dataset, &corpus_dir, 0.2);
    } else {
        println!("  (pass a corpus directory as an argument to also train on Markdown files)");
    }
    println!();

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

    // 4. Generalization check: score the trained model on a FRESH dataset
    //    (new random draws it has never seen — a truer held-out than the val
    //    split, which came from the same draw as train).
    let fresh = data::build(&validator, &lexicon, 1500, 0.0);
    let rows: Vec<Vec<f32>> = fresh.train.iter().map(|s| s.x.clone()).collect();
    let preds = train::predict(&model, &rows, fresh.feature_dim);
    let correct = preds
        .iter()
        .zip(fresh.train.iter())
        .filter(|(p, s)| **p == s.y)
        .count();
    println!(
        "\nFresh-draw generalization: {:.3} over {} samples",
        correct as f32 / fresh.train.len().max(1) as f32,
        fresh.train.len()
    );

    // 5. Show the learned model judging a few held-out sentences — including
    //    the minimal agreement pairs the old features could not even express.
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
        "the dog runs",
        "the dog run",
        "he runs",
        "he run",
        "they run",
        "they runs",
        "the the dog barked",
    ];
    let feats: Vec<Vec<f32>> = probes
        .iter()
        .map(|s| {
            let words: Vec<&str> = s.split_whitespace().collect();
            ml::features::encode(&validator.get_tags(s), &words)
        })
        .collect();
    let preds = train::predict(&model, &feats, dataset.feature_dim);
    for (s, p) in probes.iter().zip(preds.iter()) {
        let verdict = if *p == 1 { "grammatical" } else { "ungrammatical" };
        let truth = validator.is_valid(s);
        let mark = if (*p == 1) == truth { "✓" } else { "✗" };
        println!("  {} model: {:<14} (validator: {})  \"{}\"", mark, verdict, truth, s);
    }

    // 6. Persist the learned weights into the model folder (its only output).
    match train::save(model, ml::MODEL_PATH) {
        Ok(()) => println!("\nSaved weights to {}.postcard", ml::MODEL_PATH),
        Err(e) => eprintln!("\nCould not save weights: {e}"),
    }
}

/// Read every Markdown file under `corpus_dir`, label its sentences with the
/// Validator, balance the classes, and fold them into the dataset's train/val
/// sets. Read-only with respect to the engine.
fn fold_in_corpus(
    validator: &Validator,
    dataset: &mut data::Dataset,
    corpus_dir: &str,
    val_fraction: f64,
) {
    let path = std::path::Path::new(corpus_dir);
    if !path.exists() {
        eprintln!("  corpus path not found: {corpus_dir} (skipping)");
        return;
    }

    println!("  reading Markdown corpus from {corpus_dir} ...");
    let docs = match markdown::read_dir(path) {
        Ok(d) => d,
        Err(e) => {
            eprintln!("  could not read corpus: {e} (skipping)");
            return;
        }
    };

    let mut sentences: Vec<String> = Vec::new();
    for (_, doc) in &docs {
        sentences.extend(doc.sentences.iter().cloned());
    }
    let (n_files, n_sentences) = (docs.len(), sentences.len());

    let (mut samples, n_valid, n_invalid) = data::samples_from_sentences(validator, sentences);
    println!(
        "  corpus: {n_files} files, {n_sentences} sentences -> Validator labeled {n_valid} valid / {n_invalid} invalid"
    );
    if samples.is_empty() {
        println!("  no usable labeled corpus samples; skipping fold-in");
        return;
    }

    // Split the corpus samples into train/val (shuffled so val isn't one corner
    // of the corpus), and fold them in WITHOUT discarding the abundant real-prose
    // negatives. We then re-balance the *combined* sets, so the corpus invalids
    // are balanced against the synthesized valids rather than against the corpus's
    // own handful of valids — which is what actually lets the model learn from the
    // files.
    samples.shuffle(&mut rand::thread_rng());
    let val_n = ((samples.len() as f64) * val_fraction) as usize;
    let val = samples.split_off(samples.len() - val_n.min(samples.len()));
    let (added_train, added_val) = (samples.len(), val.len());
    dataset.train.extend(samples);
    dataset.val.extend(val);

    let train_per = data::balance_classes(&mut dataset.train);
    let val_per = data::balance_classes(&mut dataset.val);
    println!(
        "  folded in {added_train} train + {added_val} val real-prose examples; re-balanced to\n  {train_per}/class train, {val_per}/class val -> {} train / {} val total",
        dataset.train.len(),
        dataset.val.len()
    );
}
