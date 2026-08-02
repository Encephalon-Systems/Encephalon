// Load a converted RON tokenizer and exercise it — the check that the format
// survives a real 32k vocabulary, not just the inline fixtures in the tests.
fn main() {
    // Default to lexi's OWN weights directory: a converted tokenizer belongs
    // with the crate that reads it, not with the one that produced it. Both
    // are gitignored — the file is derived from a downloaded model.
    let path = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "crates/lexi/weights/tinyllama.tokenizer.ron".into());
    let t = match lexi::tokenizer::load(std::path::Path::new(&path)) {
        Ok(t) => t,
        Err(e) => {
            eprintln!("no tokenizer at {path}: {e}");
            eprintln!("generate one: cargo run -p lexi_bert --example to_ron -- <tokenizer.json> <out.ron>");
            return;
        }
    };
    println!("{} tokens, continuation {:?}", t.len(), t.continuation_prefix);
    for s in ["the dog barked", "hello there", "Lexicon Grammaticae"] {
        let ids = t.encode(s);
        println!("  {:<22} -> {:?}\n     decode: {:?}", s, &ids[..ids.len().min(8)], t.decode(&ids));
    }
}
