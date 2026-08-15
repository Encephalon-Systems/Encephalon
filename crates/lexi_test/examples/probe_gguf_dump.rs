//! What is actually IN a GGUF file?
//!
//! Metadata keys and tensor names, so a loader is written against the file
//! rather than against a blog post about the architecture. Run it on the model
//! that will not load and on one that does, and the difference is the work.
//!
//!     cargo run --release -p lexi_test --example probe_gguf_dump -- <path.gguf>

use candle_core::quantized::gguf_file;

fn main() {
    let path = std::env::args().nth(1).expect("usage: probe_gguf_dump <path.gguf>");
    let mut file = std::fs::File::open(&path).expect("open");
    let content = gguf_file::Content::read(&mut file).expect("read gguf");

    println!("=== metadata ({}) ===", content.metadata.len());
    let mut keys: Vec<_> = content.metadata.keys().cloned().collect();
    keys.sort();
    for k in keys {
        let v = &content.metadata[&k];
        // Token lists are thousands of entries; say how many, not which.
        let rendered = match v {
            gguf_file::Value::String(s) => format!("{s:?}"),
            gguf_file::Value::Array(a) => format!("<array of {}>", a.len()),
            other => format!("{other:?}"),
        };
        println!("  {k:<44} {rendered}");
    }

    println!("\n=== tensors ({}) ===", content.tensor_infos.len());
    let mut names: Vec<_> = content.tensor_infos.keys().cloned().collect();
    names.sort();
    // Layer 0 in full, then one line per distinct suffix, so a 300-tensor file
    // is readable.
    for n in names.iter().filter(|n| !n.starts_with("blk.") || n.starts_with("blk.0.")) {
        let info = &content.tensor_infos[n];
        println!("  {n:<44} {:?} {:?}", info.shape.dims(), info.ggml_dtype);
    }
    let blocks: std::collections::BTreeSet<&str> = names
        .iter()
        .filter(|n| n.starts_with("blk."))
        .filter_map(|n| n.splitn(3, '.').nth(2))
        .collect();
    println!("\n  per-block suffixes: {blocks:?}");
}
