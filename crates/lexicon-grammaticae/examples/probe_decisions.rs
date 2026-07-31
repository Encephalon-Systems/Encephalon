// Probe: the decision engine's subject-number and participle choices.
//
// `src/decisions` picks words to fill slots. Two of its rules are surface
// heuristics sitting next to a lexicon that already knows the right answer:
//
//   * subject number is decided by "does the word end in -s", which is wrong in
//     both directions — irregular plurals (children, men, mice) have no -s, and
//     plenty of singulars do (news, physics, a class, a bus, a species).
//   * a past participle is drawn from ANY VerbPast word, including simple-past-
//     only forms ("saw", "ran", "went") that cannot follow have/has/had — the
//     validator's own check_perfect_participle rejects exactly those.
//
// Each case below prints what the engine decides and what is correct.

use lexicon_grammaticae::decisions::DecisionEngine;
use lexicon_grammaticae::{init_patterns, Lexicon, Validator};
use rand::SeedableRng;

fn main() {
    let mut lexicon = Lexicon::new();
    lexicon.load_all();
    init_patterns(&mut lexicon);
    let v = Validator::new(&lexicon);
    let engine = DecisionEngine::new(&lexicon);
    let mut rng = rand::rngs::StdRng::seed_from_u64(7);

    // (subject, is it semantically singular?)
    let subjects: &[(&str, bool)] = &[
        // Irregular plurals — no "-s", but plural.
        ("children", false), ("men", false), ("women", false), ("mice", false),
        ("feet", false), ("teeth", false), ("geese", false), ("people", false),
        // Singulars that DO end in "-s".
        ("news", true), ("physics", true), ("mathematics", true),
        ("class", true), ("bus", true), ("glass", true), ("species", true),
        // Regular cases the heuristic already gets right.
        ("dog", true), ("dogs", false), ("cat", true), ("cats", false),
        // Pronouns.
        ("he", true), ("they", false), ("i", false), ("you", false),
    ];

    println!("=== subject number and be-verb ===");
    println!("  {:<14} {:>9} {:>9}   {:>7} {:>7}", "subject", "engine", "correct", "be", "want");
    let mut wrong = 0;
    for &(subj, want_sg) in subjects {
        let got_sg = engine.agreement.is_singular_subject(subj);
        let be = engine.agreement.get_be_verb(subj);
        let want_be = if subj == "i" {
            "am"
        } else if want_sg {
            "is"
        } else {
            "are"
        };
        let bad = got_sg != want_sg || be != want_be;
        if bad {
            wrong += 1;
        }
        println!(
            "{} {:<14} {:>9} {:>9}   {:>7} {:>7}",
            if bad { "<<" } else { "  " },
            subj,
            got_sg,
            want_sg,
            be,
            want_be,
        );
    }
    println!("  => {wrong} of {} subjects decided wrongly", subjects.len());

    // Past participles: draw a batch and see how many cannot follow "have".
    println!("\n=== past participles for a perfect ===");
    let mut bad = 0;
    let mut shown = 0;
    for _ in 0..40 {
        let p = engine.verb.select_past_participle(&mut rng);
        let sentence = format!("they have {p}");
        if !v.is_valid(&sentence) {
            bad += 1;
            if shown < 10 {
                println!("  << \"they have {p}\" is not valid");
                shown += 1;
            }
        }
    }
    println!("  => {bad} of 40 sampled participles cannot follow \"have\"");
}
