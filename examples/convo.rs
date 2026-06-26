// examples/convo.rs - Trainer for the conversational-understanding model.
//
// Run with:   cargo run --release --example convo --features ml
//
// This is the ONLY place the quarantined `src/convo/` module is compiled. It is
// pulled in via #[path] so the library and binary are never modified, and Burn
// is linked only because the `ml` feature is active. The model is the third in
// the trio: src/ml/ JUDGES a sentence, src/textgen/ GENERATES one, and this one
// UNDERSTANDS a conversational turn — classifying its dialogue act. It is a
// read-only observer: it reads the Lexicon and the Validator's tagger and writes
// only its own weights.

// Include the sealed model code without touching src/lib.rs.
#[path = "../src/convo/mod.rs"]
mod convo;

use lexicon_grammaticae::lexicon::Lexicon;
use lexicon_grammaticae::patterns::init_patterns;
use lexicon_grammaticae::validator::Validator;

use convo::{act_name, data, guard, id_act, features, train};

fn main() {
    println!("== Conversational understanding: dialogue-act classifier (Burn, quarantined) ==\n");

    // 1. Load the engine exactly as the other trainers do. We only READ from it.
    let mut lexicon = Lexicon::new();
    lexicon.load_all();
    init_patterns(&mut lexicon);
    let validator = Validator::new(&lexicon);

    // 2. Synthesise a labeled dialogue-act dataset (templates per act, content
    //    words drawn from the live lexicon).
    println!("Building dialogue-act dataset...");
    let dataset = data::build(&validator, &lexicon, 400, 0.2);
    print!("  per-act examples:");
    for (i, c) in dataset.per_class.iter().enumerate() {
        print!(" {}={}", act_name(id_act(i).unwrap()), c);
    }
    println!(
        "\n  {} train / {} val, {} features each\n",
        dataset.train.len(),
        dataset.val.len(),
        dataset.feature_dim
    );

    if dataset.train.len() < 20 {
        eprintln!("Not enough labeled data to train; aborting.");
        return;
    }

    // 3. Train, printing progress as it learns. A long epoch budget capped by
    //    early stopping, warm-started from any weights a prior run left behind so
    //    learning accumulates across sessions instead of restarting each run.
    println!("Training:");
    let model = train::train(
        &dataset.train,
        &dataset.val,
        dataset.feature_dim,
        1000,                    // generous ceiling; early stopping usually ends sooner
        1e-3,
        80,                      // patience: stop after 80 epochs with no val gain
        Some(convo::MODEL_PATH), // warm-start from prior weights when present
        |r| {
            println!(
                "  epoch {:>3}  loss {:.4}  train_acc {:.3}  val_acc {:.3}",
                r.epoch, r.loss, r.train_acc, r.val_acc
            );
        },
    );

    // 4. Show the learned model understanding a few held-out turns.
    println!("\nUnderstood dialogue acts:");
    let probes = [
        "hello there friend",
        "see you later",
        "thanks so much",
        "how are you doing today",
        "what is your name",
        "what can you do for me",
        "yes absolutely",
        "no i do not think so",
        "what is a mountain",
        "the happy dog ran home",
    ];
    let feats: Vec<Vec<f32>> = probes
        .iter()
        .map(|s| {
            let tokens: Vec<String> = s.split_whitespace().map(|w| w.to_string()).collect();
            let tags = validator.get_tags(s);
            features::encode(&tokens, &tags)
        })
        .collect();
    for (s, (cls, conf)) in probes
        .iter()
        .zip(train::predict_top(&model, &feats, dataset.feature_dim))
    {
        let name = id_act(cls).map(act_name).unwrap_or("?");
        println!("  {:<12} ({:>4.1}%)  \"{}\"", name, conf * 100.0, s);
    }

    // 4b. Guardrails: abstain instead of confidently mislabelling. Edge cases
    //     the raw classifier would otherwise force into some class.
    println!("\nGuarded understanding (abstains when unsure):");
    let long_turn = "well anyway ".repeat(40); // far longer than any training turn
    let edge: [&str; 6] = [
        "good evening everyone",      // confident greeting
        "",                           // empty -> Empty
        "asdf qwerty zxcv plover",    // gibberish -> uncertain
        "maybe perhaps possibly",     // vague -> low confidence
        long_turn.trim(),             // out-of-distribution length
        "the small cat slept",        // confident statement
    ];
    for s in edge {
        let u = guard::understand(&model, &validator, s);
        let shown = if s.len() > 32 { format!("{}…", &s[..32]) } else { s.to_string() };
        println!("  {}  \"{}\"", guard::describe(u), shown);
    }

    // 5. Persist the learned weights (the model's only output).
    match train::save(model, convo::MODEL_PATH) {
        Ok(()) => println!("\nSaved weights to {}.postcard", convo::MODEL_PATH),
        Err(e) => eprintln!("\nCould not save weights: {e}"),
    }
}
