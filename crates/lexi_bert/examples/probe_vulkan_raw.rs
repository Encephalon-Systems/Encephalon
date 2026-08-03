//! What does the Vulkan backend ACTUALLY emit, before `chat::clean` runs?
//!
//! "(nothing generated)" is ambiguous: it means either the model produced no
//! tokens, or it produced only text that `clean` strips. Those need different
//! fixes, so print both sides.
//!
//! `cargo run --release -p lexi_bert --features vulkan --example probe_vulkan_raw`

#[cfg(not(feature = "vulkan"))]
fn main() {
    eprintln!("needs --features vulkan");
}

#[cfg(feature = "vulkan")]
fn main() -> Result<(), String> {
    use lexi_bert::LanguageModel;
    let dir = std::env::args().nth(1).unwrap_or_else(|| "deepseek_1.5b-q4_k_m".into());
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("weights");
    let found = lexi_bert::models::discover(&root);
    let d = found
        .iter()
        .find(|d| d.name == dir)
        .ok_or_else(|| format!("no model named {dir}"))?;
    let m = lexi_bert::vulkan::VulkanModel::load(&d.dir)?;
    println!("model: {}\n", m.name());
    for q in ["What is a dog?", "Hello.", "Name three mammals."] {
        let raw = m.raw_for_probe(&[], q, "", 7)?;
        println!("--- {q}");
        println!("RAW  ({} chars): {:?}", raw.len(), raw);
        println!("CLEAN: {:?}\n", lexi_bert::chat::clean(&raw));
    }
    Ok(())
}
