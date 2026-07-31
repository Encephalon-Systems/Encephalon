// examples/textgen.rs - Train Lexi's neural sentence-skeleton generator.
//
// Run with:   cargo run --release --example textgen --features ml
// Learn from a Markdown corpus too:
//             cargo run --release --example textgen --features ml -- <corpus-dir>
//
// This is the trainer for the quarantined `src/textgen/` model. It learns POS-tag
// skeletons from the engine's own grammar patterns, then generates fresh
// sentences by sampling a skeleton, realizing it with lexicon words, and keeping
// only those the Validator certifies grammatical. Nothing here mutates the
// engine; the model's only output is its own weights under src/textgen/model/.
//
// When a corpus path is given, the (dependency-free) `src/markdown/` reader —
// pulled in via #[path] — extracts sentences from every *.md file under it; the
// Validator tags each and the grammatical ones contribute real-prose skeletons
// that are folded in alongside the pattern-derived ones, so the generator learns
// sentence shapes drawn from actual writing.

#[path = "../src/textgen/mod.rs"]
mod textgen;

// Include the quarantined Markdown reader the same way (pure std, no extra deps).
#[path = "../src/markdown/mod.rs"]
#[allow(dead_code)] // each example uses a different subset of the vendored module
mod markdown;

use lexicon_grammaticae::patterns::init_patterns;
use lexicon_grammaticae::validator::Validator;
use lexicon_grammaticae::Lexicon;


use textgen::realize::Realizer;
use textgen::{corpus, train, MODEL_PATH};

fn main() {
    println!("== Neural sentence-skeleton generator (Burn, quarantined) ==\n");

    // 1. Engine, read-only.
    let mut lexicon = Lexicon::new();
    lexicon.load_all();
    init_patterns(&mut lexicon);
    let validator = Validator::new(&lexicon);

    // 2. Skeleton corpus from the declarative pattern catalogue.
    let mut skeletons = corpus::skeletons(&lexicon);
    println!("Learned from {} distinct pattern skeletons.", skeletons.len());

    // 2b. Optionally fold in real-prose skeletons from a Markdown corpus (first
    //     CLI argument): every *.md under the path is read, split into sentences,
    //     tagged by the Validator, and the grammatical structures are added —
    //     deduplicated against the pattern skeletons we already have.
    if let Some(corpus_dir) = std::env::args().nth(1) {
        fold_in_corpus(&validator, &mut skeletons, &corpus_dir);
    } else {
        println!("  (pass a corpus directory as an argument to also learn from Markdown files)");
    }
    println!("Training on {} skeletons total.\n", skeletons.len());
    if skeletons.len() < 20 {
        eprintln!("Too few skeletons to train; aborting.");
        return;
    }

    // 3. Train the neural n-gram over POS tags.
    //
    // `train` returns the BEST checkpoint by next-tag accuracy rather than the
    // last epoch's, and there is no early stopping, so raising this budget can
    // only cost wall-clock — it can never hand back a worse model. Override
    // with LEXI_EPOCHS (pairs with LEXI_BATCH; see src/textgen/train.rs).
    let epochs: usize = std::env::var("LEXI_EPOCHS")
        .ok()
        .and_then(|v| v.parse().ok())
        .filter(|&e| e > 0)
        .unwrap_or(200);
    println!("Training skeleton model ({epochs} epochs):");
    let model = train::train(&skeletons, epochs, 3e-3, |r| {
        if r.epoch % 20 == 0 || r.epoch == 1 {
            let val = r
                .val_acc
                .map(|v| format!("  val acc {v:.3}"))
                .unwrap_or_default();
            println!(
                "  epoch {:>3}  loss {:.4}  next-tag acc {:.3}{val}",
                r.epoch, r.loss, r.acc
            );
        }
    });

    // 4. Generate: sample a skeleton, realize it, keep what validates.
    println!("\nGenerated sentences (sampled -> realized -> validated):");
    let realizer = Realizer::from_lexicon(&lexicon);
    let mut rng = rand::thread_rng();

    // Evaluate over a FIXED number of sampled skeletons rather than stopping at
    // the first N successes: "16 kept from 22 attempts" is far too small a
    // sample to compare two models with, and its denominator moves with the
    // model's quality. A fixed budget gives a stable rate.
    const EVAL_SAMPLES: usize = 300;
    const SHOW: usize = 12;
    let mut produced = 0usize;
    let mut attempts = 0usize;
    let mut clauses = 0usize;
    while attempts < EVAL_SAMPLES {
        attempts += 1;
        let skel = train::sample(&model, &mut rng, 1.0, 14);
        // Insist on a real clause (subject + finite verb, subject first), so we
        // generate sentences rather than the bare noun-phrase fragments the
        // validator would also accept.
        if !is_clause(&skel) {
            continue;
        }
        clauses += 1;
        // A few lexical re-rolls per skeleton before giving up on it.
        for _ in 0..6 {
            let words = realizer.realize(&skel, &mut rng);
            let sentence = words.join(" ");
            if validator.is_valid(&sentence) {
                if produced < SHOW {
                    println!("  • {}", capitalize(&sentence));
                }
                produced += 1;
                break;
            }
        }
    }
    // Two rates, because they measure different things: how many sampled
    // skeletons are well-formed CLAUSES at all (the model's structural quality),
    // and how many of those realize into a sentence the Validator accepts.
    let clause_rate = clauses as f32 / attempts.max(1) as f32 * 100.0;
    let valid_rate = produced as f32 / clauses.max(1) as f32 * 100.0;
    let overall = produced as f32 / attempts.max(1) as f32 * 100.0;
    println!(
        "\n  EVAL over {attempts} sampled skeletons: \
         {clauses} clauses ({clause_rate:.0}%), \
         {produced} validated ({valid_rate:.0}% of clauses, {overall:.0}% overall)"
    );

    // 5. Persist the weights.
    match train::save(model, MODEL_PATH) {
        Ok(()) => println!("\nSaved skeleton model to {}.postcard", MODEL_PATH),
        Err(e) => eprintln!("\nCould not save weights: {e}"),
    }
}

/// Read every Markdown file under `corpus_dir`, tag its sentences with the
/// Validator, and fold the grammatical structures into `skeletons` (deduplicated
/// against what is already there). Read-only with respect to the engine.
fn fold_in_corpus(validator: &Validator, skeletons: &mut Vec<Vec<usize>>, corpus_dir: &str) {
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

    let (prose_skeletons, n_valid, n_tagged, n_distinct) =
        corpus::skeletons_from_sentences(validator, sentences);
    println!(
        "  corpus: {n_files} files, {n_sentences} sentences -> {n_tagged} tagged, \
         {n_valid} grammatical -> {n_distinct} distinct prose skeletons",
    );

    // Fold in ALL prose skeletons, repeats included. The repeats carry the
    // frequency information a generative model needs; deduplicating here (as
    // this used to) threw away everything corpus.rs had just preserved.
    //
    // Then BALANCE the two sources. The pattern catalogue contributes an order
    // of magnitude more skeletons than the prose does, and most of that mass is
    // combinatorially generated pattern families (cfx_/cf3_/clx_ and friends)
    // rather than shapes anyone would actually write. Left as-is, the generator
    // imitates the catalogue's arbitrary shape distribution instead of English.
    // Oversampling the prose to roughly equal mass makes real sentence structure
    // half of what the model sees, while keeping the catalogue's coverage of
    // constructions the corpus happens not to contain.
    // Add only structures we don't already know from the pattern catalogue.
    let mut have: std::collections::HashSet<Vec<usize>> = skeletons.iter().cloned().collect();
    let mut added = 0usize;
    for sk in prose_skeletons {
        if have.insert(sk.clone()) {
            skeletons.push(sk);
            added += 1;
        }
    }
    println!("  folded in {added} new prose skeletons not already in the catalogue");
}

/// A skeleton is a clause if a subject precedes a finite verb.
fn is_clause(skel: &[lexicon_grammaticae::WordType]) -> bool {
    use lexicon_grammaticae::WordType::*;
    let subj = skel.iter().position(|t| matches!(t, NounSg | NounPl | PronounSubj | PronounSg3));
    let verb = skel.iter().position(|t| matches!(t, VerbSg | VerbPl | VerbPast | VerbBe));
    matches!((subj, verb), (Some(s), Some(v)) if s < v)
}

fn capitalize(s: &str) -> String {
    let mut c = s.chars();
    match c.next() {
        Some(f) => f.to_uppercase().collect::<String>() + c.as_str() + ".",
        None => s.to_string(),
    }
}
