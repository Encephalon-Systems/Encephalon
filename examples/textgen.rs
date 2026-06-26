// examples/textgen.rs - Train Lexi's neural sentence-skeleton generator.
//
// Run with:   cargo run --release --example textgen --features ml
//
// This is the trainer for the quarantined `src/textgen/` model. It learns POS-tag
// skeletons from the engine's own grammar patterns, then generates fresh
// sentences by sampling a skeleton, realizing it with lexicon words, and keeping
// only those the Validator certifies grammatical. Nothing here mutates the
// engine; the model's only output is its own weights under src/textgen/model/.

#[path = "../src/textgen/mod.rs"]
mod textgen;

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
    let skeletons = corpus::skeletons(&lexicon);
    println!("Learned from {} distinct sentence skeletons.\n", skeletons.len());
    if skeletons.len() < 20 {
        eprintln!("Too few skeletons to train; aborting.");
        return;
    }

    // 3. Train the neural n-gram over POS tags.
    println!("Training skeleton model:");
    let model = train::train(&skeletons, 200, 3e-3, |r| {
        if r.epoch % 20 == 0 || r.epoch == 1 {
            println!("  epoch {:>3}  loss {:.4}  next-tag acc {:.3}", r.epoch, r.loss, r.acc);
        }
    });

    // 4. Generate: sample a skeleton, realize it, keep what validates.
    println!("\nGenerated sentences (sampled -> realized -> validated):");
    let realizer = Realizer::from_lexicon(&lexicon);
    let mut rng = rand::thread_rng();

    let target = 16usize;
    let mut produced = 0usize;
    let mut attempts = 0usize;
    while produced < target && attempts < target * 400 {
        attempts += 1;
        let skel = train::sample(&model, &mut rng, 1.0, 14);
        // Insist on a real clause (subject + finite verb, subject first), so we
        // generate sentences rather than the bare noun-phrase fragments the
        // validator would also accept.
        if !is_clause(&skel) {
            continue;
        }
        // A few lexical re-rolls per skeleton before giving up on it.
        for _ in 0..6 {
            let words = realizer.realize(&skel, &mut rng);
            let sentence = words.join(" ");
            if validator.is_valid(&sentence) {
                println!("  • {}", capitalize(&sentence));
                produced += 1;
                break;
            }
        }
    }
    let rate = produced as f32 / attempts.max(1) as f32 * 100.0;
    println!("\n  ({produced} kept from {attempts} sampled skeletons — {rate:.0}% validated)");

    // 5. Persist the weights.
    match train::save(model, MODEL_PATH) {
        Ok(()) => println!("\nSaved skeleton model to {}.postcard", MODEL_PATH),
        Err(e) => eprintln!("\nCould not save weights: {e}"),
    }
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
