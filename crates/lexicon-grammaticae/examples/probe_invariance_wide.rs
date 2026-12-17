// probe_invariance_wide: the probe_invariance properties over a CORPUS read
// from stdin (one sentence per line), not a dozen hand-picked bases.
//
//   A. terminal punctuation   statements: "S." / "S!" / "S" (all stripped)
//   B. whitespace             doubled spaces between tokens
//   C. order dependence       S judged fresh vs. right after a comma- and
//                             name-heavy sentence (the hint masks are
//                             thread-local, and CapsHintGuard now RESTORES)
//   E. quote wrapping         "S" vs. \"S\" (Validator::unwrap_wrapped)
//   F. title case             every word capitalised
//   G. contractions           "is not" <-> "isn't", "I am" <-> "I'm", ...
//
// Every family compares only pairs whose tags are IDENTICAL, so each report
// is a bug by construction. Feed it e.g. every sentence literal in tests/.
use std::io::Read;
use lexicon_grammaticae::{init_patterns, resolve_like_validator, Lexicon, ValidationResult, Validator};

fn ok(v: &Validator, s: &str) -> bool {
    matches!(v.validate(s).result, ValidationResult::Valid)
}

fn same_tags(lex: &Lexicon, a: &str, b: &str) -> bool {
    resolve_like_validator(lex, a) == resolve_like_validator(lex, b)
}

fn main() {
    let mut lex = Lexicon::new();
    lex.load_all();
    init_patterns(&mut lex);
    let v = Validator::new(&lex);
    let mut input = String::new();
    std::io::stdin().read_to_string(&mut input).unwrap();
    let corpus: Vec<&str> = input.lines().map(str::trim).filter(|l| !l.is_empty()).collect();

    // Fresh verdicts first, in a stable order, each after a neutral sentence.
    let fresh: Vec<bool> = corpus.iter().map(|s| { ok(&v, "The dog barked."); ok(&v, s) }).collect();
    let noisy = [
        "Girl, you are my angel, Ada.",
        "Mary Ann, come here, my friend.",
        "Emmett Till, a boy from Chicago, was murdered in Money, Mississippi.",
        "What do you like about rowing, Ada?",
    ];
    let mut bugs: Vec<String> = Vec::new();
    let (mut checked, mut skipped) = (0usize, 0usize);
    for (i, s) in corpus.iter().enumerate() {
        let base = fresh[i];
        let body = s.trim_end_matches(['.', '!', '?']);
        let question = s.ends_with('?');
        let mut variants: Vec<(&str, String)> = Vec::new();
        if !question {
            variants.push(("A:!", format!("{body}!")));
            variants.push(("A:none", body.to_string()));
        }
        variants.push(("B:spaces", s.split(' ').collect::<Vec<_>>().join("  ")));
        variants.push(("E:quoted", format!("\"{s}\"")));
        // F. Title Case: every word capitalised. Tag-guarded, so only pairs the
        // capital letters did not retag are compared.
        let title: Vec<String> = s.split(' ').map(|w| {
            let mut c = w.chars();
            c.next().map(|f| f.to_uppercase().chain(c).collect()).unwrap_or_default()
        }).collect();
        variants.push(("F:title", title.join(" ")));
        // G. Contractions, both directions; expand_contractions must make them
        // the same tokens AND keep the caps/comma masks aligned.
        for (long, short) in [
            (" is not ", " isn't "), (" are not ", " aren't "), (" do not ", " don't "),
            (" does not ", " doesn't "), (" did not ", " didn't "), (" was not ", " wasn't "),
            (" will not ", " won't "), (" can not ", " can't "), ("I am ", "I'm "),
            (" they are ", " they're "), (" it is ", " it's "), (" you are ", " you're "),
        ] {
            let padded = format!(" {s}");
            if padded.contains(long) {
                variants.push(("G:contract", padded.replacen(long, short, 1).trim_start().to_string()));
            } else if padded.contains(short) {
                variants.push(("G:expand", padded.replacen(short, long, 1).trim_start().to_string()));
            }
        }
        for (fam, t) in variants {
            if !same_tags(&lex, s, &t) {
                skipped += 1;
                continue;
            }
            checked += 1;
            if ok(&v, &t) != base {
                bugs.push(format!("{fam:9} {base:5} -> {:5} | {s}  ||  {t}", !base));
            }
        }
        for n in noisy {
            ok(&v, n);
            checked += 1;
            if ok(&v, s) != base {
                bugs.push(format!("C:after   {base:5} -> {:5} | {s}  (after: {n})", !base));
            }
        }
    }
    println!("{} sentences, {checked} pairs checked, {skipped} skipped (tags differed)", corpus.len());
    println!("{} property violations", bugs.len());
    for b in &bugs {
        println!("  {b}");
    }
}
