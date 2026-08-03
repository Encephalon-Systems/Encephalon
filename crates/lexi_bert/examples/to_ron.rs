// Convert a HuggingFace tokenizer.json into the RON form `lexi` reads.
//
//   cargo run --release -p lexi_bert --example to_ron -- \
//       crates/lexi_bert/weights/tinyllama/tokenizer.json out.ron
//
// The conversion lives HERE, not in lexi, because it needs the `tokenizers`
// crate — an ML-toolchain dependency the agent must not acquire. lexi_bert
// already owns that stack, so it does the translating and lexi only ever
// reads the result.
//
// The output is DERIVED from a downloaded model, so it is gitignored like the
// weights it came from. Regenerate rather than commit.

use std::collections::HashMap;

use lexi::tokenizer::{SpecialTokens, Tokenizer};

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let (Some(src), Some(dst)) = (args.get(1), args.get(2)) else {
        eprintln!("usage: to_ron <tokenizer.json> <out.ron>");
        std::process::exit(2);
    };

    let hf = match tokenizers::Tokenizer::from_file(src) {
        Ok(t) => t,
        Err(e) => {
            eprintln!("cannot read {src}: {e}");
            std::process::exit(1);
        }
    };

    let vocab: HashMap<String, u32> = hf.get_vocab(true).into_iter().collect();

    // Infer the continuation convention from the vocabulary rather than
    // guessing by model name: getting this wrong silently corrupts every
    // decode, and the vocabulary states it plainly.
    let continuation_prefix = if vocab.keys().any(|k| k.starts_with('\u{2581}')) {
        Some("\u{2581}".to_string())
    } else if vocab.keys().any(|k| k.starts_with("##")) {
        Some("##".to_string())
    } else {
        None
    };

    let present = |t: &str| vocab.contains_key(t).then(|| t.to_string());
    let special = SpecialTokens {
        bos: present("<s>").or_else(|| present("[CLS]")),
        eos: present("</s>").or_else(|| present("[SEP]")),
        unk: present("<unk>").or_else(|| present("[UNK]")),
        pad: present("<pad>").or_else(|| present("[PAD]")),
    };

    let tok = Tokenizer {
        vocab,
        // Merges are not exposed by the tokenizers API here. The field is
        // carried in the format so a rank-driven encoder can be added later
        // WITHOUT regenerating every file — see the note on exactness in
        // lexi::tokenizer.
        merges: Vec::new(),
        special,
        continuation_prefix,
        // A converted vocabulary approximates its source model's BPE. distill()
        // is what turns greedy longest-match into the specification.
        encoding: lexi::tokenizer::Encoding::ApproximatesBpe,
    };

    match lexi::tokenizer::save(&tok, std::path::Path::new(dst)) {
        Ok(()) => {
            println!("wrote {dst}");
            println!("  {} tokens", tok.len());
            println!("  continuation prefix: {:?}", tok.continuation_prefix);
            println!("  special: {:?}", tok.special);
            println!(
                "  NOTE: encoding is greedy longest-match, not byte-exact BPE \
                 (Tokenizer::is_exact() == {})",
                tok.is_exact()
            );
        }
        Err(e) => {
            eprintln!("cannot write {dst}: {e}");
            std::process::exit(1);
        }
    }
}
