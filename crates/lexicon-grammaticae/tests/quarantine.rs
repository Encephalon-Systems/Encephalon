// tests/quarantine.rs - Executable guardrails for the ML model quarantine.
//
// src/ml/, src/textgen/ and src/convo/ each carry a prose QUARANTINE block: they
// are sealed, read-only observers that must never change how the grammar engine
// behaves, must never link Burn into the library/binary, and may only write their
// own weights. Those promises were previously unenforced comments. This test
// turns them into hard invariants that fail CI if anyone breaks them.
//
// It is a plain integration test (no `ml` feature, no Burn) — it inspects the
// source tree and Cargo.toml as text, so it always runs under `cargo test`.
//
// This is a WORKSPACE-level invariant, not a crate-level one: `ml` and `textgen`
// live in the engine crate but `convo` lives in `crates/lexi`, and the promise
// ("Burn never reaches a default build") has to hold across both. So the test
// walks up from its own crate to the workspace root and checks every member.

use std::fs;
use std::path::{Path, PathBuf};

/// The three quarantined model modules, each with the crate that owns it.
const QUARANTINED: [(&str, &str); 3] = [
    ("ml", "crates/lexicon-grammaticae"),
    ("textgen", "crates/lexicon-grammaticae"),
    ("convo", "crates/lexi"),
];

/// Every crate whose default build must stay free of Burn, with its entry
/// points. The engine has only a library; Lexi also ships the `lexi` binary.
const MEMBERS: [(&str, &[&str]); 2] = [
    ("crates/lexicon-grammaticae", &["src/lib.rs"]),
    ("crates/lexi", &["src/lib.rs", "src/main.rs"]),
];

/// The workspace root — this test's crate is `<root>/crates/<name>`.
fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(|p| p.parent())
        .expect("crate must sit at <workspace>/crates/<name>")
        .to_path_buf()
}

fn read(rel: &str) -> String {
    let p = root().join(rel);
    fs::read_to_string(&p).unwrap_or_else(|e| panic!("cannot read {}: {e}", p.display()))
}

/// Path to a quarantined module's directory, relative to the workspace root.
fn module_dir(m: &str, krate: &str) -> String {
    format!("{krate}/src/{m}")
}

/// Collect every `.rs` file under `dir` (recursively).
fn rs_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else { return };
    for entry in entries.flatten() {
        let p = entry.path();
        if p.is_dir() {
            rs_files(&p, out);
        } else if p.extension().map_or(false, |e| e == "rs") {
            out.push(p);
        }
    }
}

/// Is `path` inside one of the quarantined module directories?
fn is_quarantined(path: &Path) -> bool {
    let s = path.to_string_lossy().replace('\\', "/");
    QUARANTINED
        .iter()
        .any(|(m, _)| s.contains(&format!("/src/{m}/")))
}

/// Does this source actually reference the Burn *crate* (as opposed to merely
/// containing the substring "burn" inside a word like "auburn"/"burned")?
fn links_burn(src: &str) -> bool {
    src.contains("use burn") || src.contains("burn::") || src.contains("extern crate burn")
}

// ---------------------------------------------------------------------------
// 1. The engine (library + binary) never names a quarantined module or Burn.
// ---------------------------------------------------------------------------
#[test]
fn engine_never_declares_a_quarantined_module() {
    for (krate, entries) in MEMBERS {
      for entry in entries {
        let entry = format!("{krate}/{entry}");
        let src = read(&entry);
        let lines: Vec<&str> = src.lines().collect();
        for (m, _) in QUARANTINED {
            for (i, line) in lines.iter().enumerate() {
                let t = line.trim_start();
                let decl = format!("mod {m}");
                // A real module declaration: `mod ml;` / `pub mod ml;` / `mod ml {`.
                if !((t.starts_with(&decl) || t.starts_with(&format!("pub mod {m}")))
                    && t.trim_end_matches(|c: char| c.is_whitespace())
                        .ends_with(|c: char| c == ';' || c == '{'))
                {
                    continue;
                }
                // ONE exception, and it is narrow: a declaration gated behind
                // `#[cfg(feature = "ml")]`. The promise this test enforces is
                // that a DEFAULT build never compiles a model and never links
                // Burn — and the cfg guarantees exactly that, which is why the
                // `lexi` binary may pull the dialogue-act model in this way and
                // still ship on the default feature set. Everything stronger is
                // still enforced elsewhere: burn_appears_only_inside_quarantined
                // _modules, and cargo_keeps_burn_optional_and_feature_gated.
                let ml_gated = lines[..i]
                    .iter()
                    .rev()
                    .take_while(|prev| {
                        let p = prev.trim_start();
                        p.starts_with("#[") || p.is_empty()
                    })
                    .any(|prev| prev.contains("cfg(feature = \"ml\")"));
                assert!(
                    ml_gated,
                    "{entry} declares quarantined module `{m}` WITHOUT an \
                     `#[cfg(feature = \"ml\")]` gate: {line:?}"
                );
            }
        }
      }
    }
}

#[test]
fn engine_never_links_burn() {
    // Burn must be invisible to the default build. "burn" is not a substring of
    // anything legitimate in these files, so a flat contains-check is safe.
    for (krate, entries) in MEMBERS {
        for entry in entries {
            let entry = format!("{krate}/{entry}");
            let src = read(&entry);
            assert!(
                !links_burn(&src),
                "{entry} references the Burn crate — it must stay behind the `ml` feature"
            );
        }
    }
}

// ---------------------------------------------------------------------------
// 2. No NON-quarantined source file links Burn (the leak guard for the whole
//    engine, not just lib.rs/main.rs).
// ---------------------------------------------------------------------------
#[test]
fn burn_appears_only_inside_quarantined_modules() {
    let mut files = Vec::new();
    for (krate, _) in MEMBERS {
        rs_files(&root().join(krate).join("src"), &mut files);
    }
    assert!(!files.is_empty(), "no source files found");

    for f in files {
        if is_quarantined(&f) {
            continue;
        }
        let src = fs::read_to_string(&f).unwrap();
        assert!(
            !links_burn(&src),
            "{} links the Burn crate but is outside the quarantine",
            f.display()
        );
    }
}

// ---------------------------------------------------------------------------
// 3. Quarantined modules are READ-ONLY: they never take a mutable borrow of
//    engine state, so they cannot feed back into the lexicon/validator.
// ---------------------------------------------------------------------------
#[test]
fn quarantined_modules_take_no_mutable_engine_borrow() {
    let mut files = Vec::new();
    for (m, krate) in QUARANTINED {
        rs_files(&root().join(module_dir(m, krate)), &mut files);
    }
    assert!(!files.is_empty(), "quarantined modules not found");

    let forbidden = ["&mut Lexicon", "&mut Validator", "&mut Patterns"];
    for f in files {
        let src = fs::read_to_string(&f).unwrap();
        for pat in forbidden {
            assert!(
                !src.contains(pat),
                "{} takes `{pat}` — quarantined code must be read-only",
                f.display()
            );
        }
    }
}

// ---------------------------------------------------------------------------
// 4. Each quarantined module writes ONLY into its own model/ directory.
// ---------------------------------------------------------------------------
#[test]
fn each_module_writes_only_its_own_weights() {
    for (m, krate) in QUARANTINED {
        let modrs = read(&format!("{}/mod.rs", module_dir(m, krate)));
        let needle = format!("/src/{m}/model/");
        assert!(
            modrs.contains(&needle),
            "{krate}/src/{m}/mod.rs MODEL_PATH must live under src/{m}/model/ \
             (looking for {needle:?})"
        );
        // The path must be anchored to the OWNING CRATE, not the process working
        // directory. A bare relative path only worked while the crate root and
        // the repo root were the same directory; under the workspace it would
        // silently resolve to nothing.
        assert!(
            modrs.contains("env!(\"CARGO_MANIFEST_DIR\")"),
            "{krate}/src/{m}/mod.rs MODEL_PATH must be anchored to CARGO_MANIFEST_DIR, \
             not to the working directory"
        );
        // And it must not point at a sibling module's folder.
        for (other, _) in QUARANTINED {
            if other != m {
                assert!(
                    !modrs.contains(&format!("/src/{other}/model/")),
                    "{krate}/src/{m}/mod.rs writes into src/{other}/'s model folder"
                );
            }
        }
    }
}

// ---------------------------------------------------------------------------
// 5. Cargo.toml keeps Burn optional and gated behind the `ml` feature, and every
//    ML example refuses to build without it.
// ---------------------------------------------------------------------------
#[test]
fn cargo_keeps_burn_optional_and_feature_gated() {
    for (krate, _) in MEMBERS {
    let toml = read(&format!("{krate}/Cargo.toml"));
    assert!(
        toml.contains("[dependencies.burn]") && toml.contains("optional = true"),
        "Burn must be declared `optional = true`"
    );
    // The `ml` feature must pull in Burn, and no OTHER feature may. Checked by
    // intent rather than an exact list literal, so the feature can carry extra
    // ml-only deps (e.g. `dep:postcard` for model serialization) without
    // weakening the quarantine.
    let feature_lines: Vec<&str> = toml
        .lines()
        .skip_while(|l| l.trim() != "[features]")
        .skip(1)
        .take_while(|l| !l.trim_start().starts_with('['))
        .collect();
    assert!(
        feature_lines.iter().any(|l|
            l.trim_start().starts_with("ml = [") && l.contains("\"dep:burn\"")),
        "the `ml` feature must pull in Burn (`dep:burn`)"
    );
    assert!(
        feature_lines.iter().all(|l|
            l.trim_start().starts_with("ml = [") || !l.contains("\"dep:burn\"")),
        "no feature other than `ml` may pull in Burn"
    );
    }
}

#[test]
fn every_ml_example_requires_the_ml_feature() {
    for (krate, _) in MEMBERS {
    let toml = read(&format!("{krate}/Cargo.toml"));
    // The trainers that compile a quarantined module via #[path].
    let ml_examples = ["ml_grammar", "textgen", "convo"];
    for block in toml.split("[[example]]") {
        let names_an_ml_example = ml_examples
            .iter()
            .find(|name| block.contains(&format!("name = \"{name}\"")));
        if let Some(name) = names_an_ml_example {
            assert!(
                block.contains("required-features = [\"ml\"]"),
                "example `{name}` must set required-features = [\"ml\"]"
            );
        }
    }
    }
}

// ---------------------------------------------------------------------------
// 6. The QUARANTINE documentation block itself may not be silently deleted.
// ---------------------------------------------------------------------------
#[test]
fn quarantine_notice_is_present_in_each_module() {
    for (m, krate) in QUARANTINED {
        let modrs = read(&format!("{}/mod.rs", module_dir(m, krate)));
        assert!(
            modrs.contains("QUARANTINE"),
            "src/{m}/mod.rs lost its QUARANTINE notice"
        );
    }
}
