//! Embedded wh-clauses: `know` + `what ... is`.
//!
//! `Do you know what my name is?` is the false reject a real lexi_test session
//! produced, recorded in CLAUDE.md and never chased. It is an ordinary shape —
//! a wh-clause as the OBJECT of a verb — so before authoring anything, measure
//! WHICH of its variants reject and which already validate. A pattern wave
//! aimed at shapes that already pass is a wave that changes nothing.
//!
//! Each case is paired with a CONTROL that isolates one thing:
//!   * the same clause standing alone as a direct question,
//!   * the same matrix verb with an ordinary noun-phrase object.
//! If a control rejects too, the embedded clause is not what is broken.
//!
//! `cargo probe probe_embedded_wh`

use lexicon_grammaticae::{init_patterns, resolve_like_validator, Lexicon, Validator};

fn main() {
    let mut lexicon = Lexicon::new();
    lexicon.load_all();
    init_patterns(&mut lexicon);
    let validator = Validator::new(&lexicon);

    // (sentence, control that isolates the embedding)
    let cases = [
        ("Do you know what my name is?", "What is my name?"),
        ("Do you know my name?", "What is my name?"),
        ("I know what my name is.", "What is my name?"),
        ("I know what he wants.", "What does he want?"),
        ("I know where he lives.", "Where does he live?"),
        ("I know who she is.", "Who is she?"),
        ("I know why he left.", "Why did he leave?"),
        ("I know how it works.", "How does it work?"),
        ("Tell me what you want.", "What do you want?"),
        ("She asked what the answer was.", "What was the answer?"),
        ("He wonders whether it matters.", "Does it matter?"),
        ("I forgot what the word means.", "What does the word mean?"),
        ("Do you remember where we met?", "Where did we meet?"),
        ("Nobody knows what happened.", "What happened?"),
        ("I see what you mean.", "What do you mean?"),
    ];

    let mut broken = Vec::new();
    for (s, control) in cases {
        let ok = validator.is_valid(s);
        let control_ok = validator.is_valid(control);
        let mark = match (ok, control_ok) {
            (true, _) => "  ok      ",
            // The embedding is what broke: the same clause stands alone fine.
            (false, true) => {
                broken.push(s);
                "  EMBEDDED"
            }
            // Both fail, so the clause itself is the problem, not the embedding.
            (false, false) => "  both    ",
        };
        println!("{mark}  {s:<34} | control {}", if control_ok { "ok" } else { "REJECTS" });
        let d = validator.validate(s);
        if ok {
            // WHICH pattern carried it? Two sentences here have identical tags
            // and opposite verdicts, so the tag list alone cannot explain the
            // split — the pattern that matched can.
            println!("              via {:?}", &d.matched_patterns);
        } else {
            for issue in d.grammar_issues.iter().take(2) {
                println!("              · {issue}");
            }
            println!("              tags {:?}", resolve_like_validator(&lexicon, s));
        }
    }

    println!("\n{} of {} reject with a working control", broken.len(), cases.len());
    for s in &broken {
        println!("    {s}");
    }

    // ---- residual: a TAGGING asymmetry, not a missing pattern --------------
    //
    // `what` retags to PronounSubj before a present-tense embedded verb and
    // stays QuestionWord before a past one, so one tense of the same
    // construction reaches a different set of patterns. Adding patterns for the
    // PronounSubj reading would paper over it — per CLAUDE.md, when the corpus
    // number is the goal, fix RESOLUTION, not pattern count. Reported here so
    // the next person sees the pairing that proves it is the tag.
    println!("\n  residual — same construction, different tag by tense:");
    for (present, past) in [
        ("Nobody knows what happens.", "Nobody knows what happened."),
        ("Everyone knows what matters.", "Everyone knew what mattered."),
    ] {
        for s in [present, past] {
            let (_, tags) = resolve_like_validator(&lexicon, s);
            println!(
                "    {:<8} {s:<32} {:?}",
                if validator.is_valid(s) { "ok" } else { "REJECT" },
                tags.get(2)
            );
        }
    }
}
