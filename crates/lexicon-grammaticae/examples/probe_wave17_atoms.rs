// Verify the building blocks for the seventeenth systematic wave BEFORE any
// cross-product is generated.
//
// A systematic wave multiplies its atoms: one unsatisfiable subject shape
// becomes hundreds of dead patterns, and the generated_corpus ratchet — which
// sits at zero — fails on every one of them. So each subject and each predicate
// is checked here as a WHOLE SENTENCE first, exactly as wave 16's module notes
// insist.
//
// Subjects are probed against a known-good predicate, predicates against a
// known-good subject, and the agreement groups (sg / pl) are probed separately
// because pairing a singular subject with a plural verb is the commonest way
// these frames die.

use lexicon_grammaticae::{init_patterns, Lexicon, Validator};

fn main() {
    let mut lexicon = Lexicon::new();
    lexicon.load_all();
    init_patterns(&mut lexicon);
    let v = Validator::new(&lexicon);

    let ok = |s: &str| format!("{:?}", v.validate(s).result).starts_with("Valid");

    // ---- candidate SUBJECT NPs, as (phrase, is_plural) -------------------
    // Each is completed with a number-independent past predicate ("left") and,
    // for agreement, with the present verb its group requires.
    let subjects: &[(&str, bool)] = &[
        // possessive — the shape the user's own conversation kept producing
        ("my mother's dog", false),
        ("my mother's dogs", true),
        ("the boy's old dog", false),
        // proper nouns
        ("Jovetta", false),
        ("Jovetta and Brenda", true),
        ("my mothers", true),
        // appositive
        ("my mother Jovetta", false),
        // partitive
        ("one of my mothers", false),
        ("some of the boys", true),
        // controls from wave 16, which must still pass
        ("the boy", false),
        ("the boys", true),
        ("the old boy in the house", false),
    ];

    println!("=== SUBJECTS ===");
    let mut bad_subj = 0;
    for (np, plural) in subjects {
        let past = format!("{np} left.");
        let pres = if *plural {
            format!("{np} eat the apple.")
        } else {
            format!("{np} eats the apple.")
        };
        let cop = if *plural {
            format!("{np} are old.")
        } else {
            format!("{np} is old.")
        };
        let (a, b, c) = (ok(&past), ok(&pres), ok(&cop));
        if !(a && b && c) {
            bad_subj += 1;
        }
        println!(
            "  past:{} pres:{} cop:{}  {np}{}",
            mark(a),
            mark(b),
            mark(c),
            if *plural { " [pl]" } else { " [sg]" }
        );
    }

    // ---- candidate PREDICATES -------------------------------------------
    // Probed against a singular and a plural subject, since the wave splits
    // them. Number-independent predicates must pass BOTH.
    let preds_ni: &[&str] = &[
        // passive, and the naming passive
        "was seen",
        "was named Jovetta",
        "was seen in the house",
        "was given the apple",
        // copular with a proper-noun predicate
        "is Jovetta",
        "is my mother",
        "is the old boy",
        // possessive objects
        "ate my mother's apple",
        "saw the boy's old dog",
        // controls from wave 16
        "left",
        "ate the apple",
        "is eating the apple",
        "can eat the apple",
    ];

    println!("\n=== NUMBER-INDEPENDENT PREDICATES (need both) ===");
    let mut bad_pred = 0;
    for p in preds_ni {
        // "was/is" must become "were/are" for the plural probe.
        let pl = p
            .replacen("was ", "were ", 1)
            .replacen("is ", "are ", 1);
        let (a, b) = (ok(&format!("The boy {p}.")), ok(&format!("The boys {pl}.")));
        if !(a && b) {
            bad_pred += 1;
        }
        println!("  sg:{} pl:{}  {p}", mark(a), mark(b));
    }

    // ---- present-tense predicates, per agreement group -------------------
    let preds_present: &[(&str, &str)] = &[
        ("eats my mother's apple", "eat my mother's apple"),
        ("sees Jovetta", "see Jovetta"),
        ("is Jovetta", "are Jovetta"),
    ];
    println!("\n=== PRESENT PREDICATES (sg form / pl form) ===");
    for (sg, pl) in preds_present {
        let (a, b) = (ok(&format!("The boy {sg}.")), ok(&format!("The boys {pl}.")));
        if !(a && b) {
            bad_pred += 1;
        }
        println!("  sg:{} pl:{}  {sg} / {pl}", mark(a), mark(b));
    }

    println!("\nunusable subjects: {bad_subj}; unusable predicates: {bad_pred}");
}

fn mark(b: bool) -> &'static str {
    if b { "ok " } else { "BAD" }
}
