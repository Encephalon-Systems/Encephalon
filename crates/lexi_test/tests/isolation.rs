// The crate boundary that makes this experiment legitimate.
//
// The engine's ML quarantine keeps Burn out of every default build. lexi_test
// depends on Burn unconditionally, which is only safe because NOTHING depends
// on lexi_test: the edge runs lexi_test -> {engine, lexi} and never back. If
// that reverses, Burn re-enters the engine's build through the side door and
// the quarantine is over.
//
// Text inspection of the manifests, like the engine's own quarantine test —
// it needs no build and cannot be defeated by a feature flag.

use std::path::PathBuf;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(|p| p.parent())
        .expect("crate sits at <workspace>/crates/<name>")
        .to_path_buf()
}

fn manifest(krate: &str) -> String {
    let p = root().join("crates").join(krate).join("Cargo.toml");
    std::fs::read_to_string(&p).unwrap_or_else(|e| panic!("cannot read {}: {e}", p.display()))
}

#[test]
fn nothing_depends_on_lexi_test() {
    for krate in ["lexicon-grammaticae", "lexi"] {
        let toml = manifest(krate);
        assert!(
            !toml.contains("lexi_test"),
            "{krate} names lexi_test — the dependency edge must run lexi_test -> {{engine, lexi}}, \
             never back, or Burn re-enters a default build"
        );
    }
}

#[test]
fn the_engine_still_keeps_burn_optional() {
    // lexi_test taking Burn unconditionally must not have tempted anyone into
    // relaxing it where it matters.
    let toml = manifest("lexicon-grammaticae");
    let burn = toml
        .split("[dependencies.burn]")
        .nth(1)
        .expect("engine still declares burn");
    assert!(
        burn.contains("optional = true"),
        "the engine's Burn dependency must stay optional"
    );
}

#[test]
fn lexi_test_persists_in_postcard() {
    // The format is a deliberate choice, matching the engine's model recorders
    // rather than introducing a second serialization for the same job.
    let toml = manifest("lexi_test");
    assert!(toml.contains("postcard"), "lexi_test stores its runs as Postcard");
}

/// The GPU backend is a heavier quarantine than Burn's.
///
/// `llama-cpp-2` builds llama.cpp from source and, with `vulkan`, compiles
/// SPIR-V shaders — so it needs a C++ toolchain, cmake, the Vulkan SDK and
/// SPIRV-Headers present. A default `cargo build` must never require any of
/// that, and the two library crates must never require it at all. Same shape
/// as the Burn rule above, enforced the same way: read the manifests.
#[test]
fn the_gpu_backend_is_optional_and_confined_to_lexi_test() {
    for krate in ["lexicon-grammaticae", "lexi"] {
        assert!(
            !manifest(krate).contains("llama-cpp-2"),
            "{krate} names llama-cpp-2 — building it would demand cmake, a C++ \
             toolchain and the Vulkan SDK for a plain grammar build"
        );
    }

    let toml = manifest("lexi_test");
    let section = toml
        .split("[dependencies.llama-cpp-2]")
        .nth(1)
        .expect("lexi_test should declare llama-cpp-2 as its GPU backend");
    // Stop at the next section header, so `optional` cannot be borrowed from
    // a later dependency's block.
    let block = section.split("\n[").next().unwrap_or_default();
    assert!(
        block.contains("optional = true"),
        "llama-cpp-2 must be optional — a plain `cargo build -p lexi_test` has \
         to work on a machine with no Vulkan SDK"
    );

    assert!(
        toml.contains("vulkan = [\"dep:llama-cpp-2\""),
        "the `vulkan` feature is what turns the GPU backend on; nothing else may"
    );
}
