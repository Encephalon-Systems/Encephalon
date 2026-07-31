// Bug hunt, round 2: four invariance properties the validator must satisfy.
//
// Like probe_bughunt, every case here is a PROPERTY, not a hand-picked example:
// each family applies a transformation that provably cannot change the tags the
// engine resolves, and reports any pair whose verdict moves. Each report is a
// bug by construction, because the control is the pairing itself.
//
//   A. terminal punctuation   "S." / "S" / "S!"  -- split_words strips all three
//   B. whitespace             extra spaces between tokens
//   C. statefulness           validating B alone vs. after A (thread-local leak)
//   D. negation detection     is_negative is read off the RAW string, so a "not"
//                             that is not surrounded by literal spaces is missed
//
// Every family guards on tag identity first: if the tags differ the rewrite was
// not neutral for that sentence and the pair proves nothing.

use lexicon_grammaticae::{
    init_patterns, resolve_like_validator, Lexicon, ValidationResult, Validator,
};

const BASES: &[&str] = &[
    "The dog barked.",
    "She waited quietly.",
    "The man ate an apple.",
    "He is not running.",
    "They have not arrived.",
    "The woman never spoke.",
    "A house burned.",
    "The teacher gave the students a book.",
    "He does not know.",
    "She is not.",
    "They were not.",
    "The bird did not sing.",
];

fn verdict(v: &Validator, s: &str) -> bool {
    matches!(v.validate(s).result, ValidationResult::Valid)
}

fn tags_match(lex: &Lexicon, a: &str, b: &str) -> bool {
    let (aw, at) = resolve_like_validator(lex, a);
    let (bw, bt) = resolve_like_validator(lex, b);
    aw == bw && at == bt
}

fn report(name: &str, bugs: &[String], checked: usize, skipped: usize) -> usize {
    println!("=== {name} ===");
    println!("  {checked} checked, {skipped} skipped (tags differed), {} mismatches", bugs.len());
    for b in bugs {
        println!("{b}");
    }
    if bugs.is_empty() {
        println!("  clean.");
    }
    println!();
    bugs.len()
}

fn main() {
    let mut lexicon = Lexicon::new();
    lexicon.load_all();
    init_patterns(&mut lexicon);
    let v = Validator::new(&lexicon);

    let mut total = 0usize;

    // --- A. terminal punctuation -------------------------------------------
    {
        let (mut checked, mut skipped) = (0, 0);
        let mut bugs = Vec::new();
        for base in BASES {
            let stem = base.trim_end_matches('.');
            let base_ok = verdict(&v, base);
            for variant in [stem.to_string(), format!("{stem}!"), format!("{stem} .")] {
                checked += 1;
                if !tags_match(&lexicon, base, &variant) {
                    skipped += 1;
                    continue;
                }
                let var_ok = verdict(&v, &variant);
                if var_ok != base_ok {
                    bugs.push(format!(
                        "  {:<38} {}\n  {:<38} {}",
                        base,
                        if base_ok { "VALID" } else { "REJECT" },
                        variant,
                        if var_ok { "VALID" } else { "REJECT" }
                    ));
                }
            }
        }
        total += report("A. terminal punctuation", &bugs, checked, skipped);
    }

    // --- B. whitespace ------------------------------------------------------
    {
        let (mut checked, mut skipped) = (0, 0);
        let mut bugs = Vec::new();
        for base in BASES {
            let base_ok = verdict(&v, base);
            for variant in [
                base.replace(' ', "  "),
                format!("  {base}"),
                format!("{base}  "),
                base.replace(' ', "\t"),
            ] {
                checked += 1;
                if !tags_match(&lexicon, base, &variant) {
                    skipped += 1;
                    continue;
                }
                let var_ok = verdict(&v, &variant);
                if var_ok != base_ok {
                    bugs.push(format!(
                        "  {:<38} {}\n  {:<38} {}   [{}]",
                        base,
                        if base_ok { "VALID" } else { "REJECT" },
                        variant.replace('\t', "\\t"),
                        if var_ok { "VALID" } else { "REJECT" },
                        "whitespace"
                    ));
                }
            }
        }
        total += report("B. whitespace", &bugs, checked, skipped);
    }

    // --- C. statefulness ----------------------------------------------------
    // A verdict must not depend on what was validated before it. The engine
    // carries thread-local state (the clause memo, the caps-hint mask), so a
    // leak would show up as an order-dependent verdict.
    {
        let mut checked = 0;
        let mut bugs = Vec::new();
        // Priming sentences chosen to load the caps mask and the clause memo.
        let primers = [
            "Emmett Till was murdered in Mississippi.",
            "WHAT DID HE SAY?",
            "The dog barked.",
            "Jack built a house that collapsed.",
        ];
        let baseline: Vec<bool> = BASES.iter().map(|s| verdict(&v, s)).collect();
        for primer in primers {
            for (i, base) in BASES.iter().enumerate() {
                checked += 1;
                let _ = v.validate(primer);
                let after = verdict(&v, base);
                if after != baseline[i] {
                    bugs.push(format!(
                        "  {:<38} {} alone, {} after {:?}",
                        base,
                        if baseline[i] { "VALID" } else { "REJECT" },
                        if after { "VALID" } else { "REJECT" },
                        primer
                    ));
                }
            }
        }
        total += report("C. statefulness (order dependence)", &bugs, checked, 0);
    }

    // --- D. negation detection ---------------------------------------------
    // `is_negative` is computed with `raw.contains(" not ")` on the ORIGINAL
    // string, so a negator that is not flanked by literal spaces is missed and
    // the sentence takes the non-negative matching route. Pair each sentence
    // whose negator is sentence-final (no trailing space) with the same
    // sentence carrying a trailing word, which restores the space.
    {
        let mut checked = 0;
        let mut bugs = Vec::new();
        for (final_neg, padded) in [
            ("She is not.", "She is not here."),
            ("They were not.", "They were not late."),
            ("He does not.", "He does not care."),
            ("The dog is no.", "The dog is no problem."),
        ] {
            checked += 1;
            let d1 = v.validate(final_neg);
            let d2 = v.validate(padded);
            if !d1.is_negative || !d2.is_negative {
                bugs.push(format!(
                    "  {:<28} is_negative={:<5}   {:<28} is_negative={}",
                    final_neg, d1.is_negative, padded, d2.is_negative
                ));
            }
        }
        total += report("D. is_negative on the raw string", &bugs, checked, 0);
    }

    // --- E. quoted dialogue -------------------------------------------------
    // `is_question` is read off the RAW string too: `trimmed.ends_with('?')`
    // and `lower_trimmed.starts_with("what ")`. Wrapping a whole sentence in
    // quotation marks — exactly how dialogue appears in prose — puts a quote
    // mark on both ends, so BOTH tests fail and a question stops being routed
    // as one. split_words strips the quotes, so the tags are unchanged.
    {
        let (mut checked, mut skipped) = (0, 0);
        let mut bugs = Vec::new();
        let questions = [
            "What did he say?",
            "Where did they go?",
            "Who broke the window?",
            "Did the dog bark?",
            "Is she running?",
        ];
        for base in questions {
            let base_d = v.validate(base);
            for variant in [format!("\"{base}\""), format!("'{base}'")] {
                checked += 1;
                if !tags_match(&lexicon, base, &variant) {
                    skipped += 1;
                    continue;
                }
                let var_d = v.validate(&variant);
                let ok = |b: bool| if b { "VALID " } else { "REJECT" };
                if var_d.is_question != base_d.is_question
                    || matches!(var_d.result, ValidationResult::Valid)
                        != matches!(base_d.result, ValidationResult::Valid)
                {
                    bugs.push(format!(
                        "  {:<26} q={:<5} {}\n  {:<26} q={:<5} {}",
                        base,
                        base_d.is_question,
                        ok(matches!(base_d.result, ValidationResult::Valid)),
                        variant,
                        var_d.is_question,
                        ok(matches!(var_d.result, ValidationResult::Valid))
                    ));
                }
            }
        }
        total += report("E. quoted dialogue keeps its sentence type", &bugs, checked, skipped);
    }

    println!("=== total: {total} property violations ===");
}
