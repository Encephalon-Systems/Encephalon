// Verify the ADJUNCT atoms for the seventeenth wave, the same way the clause
// atoms were verified: as whole sentences, before any cross-product exists.
//
// Wave 16 shipped 15 trailing shapes; this wave needs about 26 to reach its
// target, so the new ones are checked against a known-good clause in both a
// singular and a plural frame (a trailing subordinate clause can disagree with
// the main one, which is the failure mode that matters here).

use lexicon_grammaticae::{init_patterns, Lexicon, Validator};

fn main() {
    let mut lexicon = Lexicon::new();
    lexicon.load_all();
    init_patterns(&mut lexicon);
    let v = Validator::new(&lexicon);
    let ok = |s: &str| format!("{:?}", v.validate(s).result).starts_with("Valid");

    // Trailing adjuncts, appended to a complete clause.
    let trailing: &[&str] = &[
        // wave 16's set, as controls
        "in the house",
        "in the big house",
        "among the houses",
        "in houses",
        "because the boy left",
        "because they left",
        "because the boy ate the apple",
        "because they ate the apple",
        "in the house in the big house",
        "quickly",
        "quickly in the house",
        "in the house quickly",
        "in the house because they left",
        "in the big house in the house",
        // candidates for this wave
        "with Jovetta",
        "in my mother's house",
        "because the boys left",
        "because they are old",
        "among the big houses",
        "quickly because they left",
        "in the house among the houses",
        "in my mother's house quickly",
        "with Jovetta in the house",
        "because the boy was seen",
        "in the house with Jovetta",
        "because Jovetta left",
    ];

    println!("=== TRAILING (appended to a clause) ===");
    let mut bad = 0;
    for t in trailing {
        let (a, b) = (
            ok(&format!("The boy left {t}.")),
            ok(&format!("The boys ate the apple {t}.")),
        );
        if !(a && b) {
            bad += 1;
        }
        println!("  sg:{} pl:{}  {t}", mark(a), mark(b));
    }

    // Leading adjuncts.
    let leading: &[&str] = &["Quickly", "In the house", "In my mother's house", "Yesterday"];
    println!("\n=== LEADING ===");
    for l in leading {
        let (a, b) = (
            ok(&format!("{l} the boy left.")),
            ok(&format!("{l} the boys ate the apple.")),
        );
        if !(a && b) {
            bad += 1;
        }
        println!("  sg:{} pl:{}  {l}", mark(a), mark(b));
    }

    println!("\nunusable adjuncts: {bad}");
}

fn mark(b: bool) -> &'static str {
    if b { "ok " } else { "BAD" }
}
