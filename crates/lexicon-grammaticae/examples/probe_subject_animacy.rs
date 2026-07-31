// Why does the subject-animacy tier fire on ordinary prose?
//
// The corpus exposure sweep turned up 34 objections, all false. This prints how
// each offending subject actually RESOLVES — semantic field, animacy registry,
// concreteness — so the fix targets the real cause instead of the symptom.

use lexicon_grammaticae::lexicon::animacy;
use lexicon_grammaticae::lexicon::semantics::debug_resolution;
use lexicon_grammaticae::{init_patterns, Lexicon};

fn main() {
    let mut lexicon = Lexicon::new();
    lexicon.load_all();
    init_patterns(&mut lexicon);

    println!("{:<14} {:<12} {:<12} {}", "word", "field", "registry", "concrete?");
    for w in [
        // abstract nouns that were flagged (should be NO OPINION)
        "intellect", "imagination", "glory", "slavery", "life", "right", "focus",
        "figure", "world", "result", "story", "entry", "line",
        // temporal (should be NO OPINION)
        "always", "now", "then", "later", "tonight", "year", "years",
        // people the lexicon should know (should be ANIMATE)
        "mayor", "witness", "witnesses",
        // metonymy (arguably no opinion)
        "eyes", "telegrams",
        // controls: these SHOULD stay flaggable
        "rock", "stool", "pencil", "table",
    ] {
        let (field, concrete) = debug_resolution(w);
        println!(
            "{:<14} {:<12} {:<12} {}",
            w,
            format!("{:?}", field),
            format!("{:?}", animacy::lookup(w)),
            concrete
        );
    }
}
