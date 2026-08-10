//! `Let X be Y` — the let-causative with a complement.
//!
//! Surfaced by `probe_log_triage` on a live `:read`:
//!
//!     "Let your motto be resistance!
//!
//! CLAUDE.md records that log_august added "let-us hortatives with a
//! complement", so `Let us be free.` is expected to work. The question this
//! probe answers is whether the gap is the CONSTRUCTION or just the subject:
//! `let us` is a fixed hortative, while `let <NP> <verb>` is the general
//! causative and may never have been authored.
//!
//! Each row is grouped so the boundary is visible rather than asserted.
//!
//! `cargo probe probe_let_causative`

use lexicon_grammaticae::{init_patterns, resolve_like_validator, Lexicon, Validator};

fn main() {
    let mut lexicon = Lexicon::new();
    lexicon.load_all();
    init_patterns(&mut lexicon);
    let v = Validator::new(&lexicon);

    let groups: [(&str, &[&str]); 4] = [
        (
            "let + US (the hortative log_august covered)",
            &["Let us be free.", "Let us go.", "Let us build a school."],
        ),
        (
            "let + PRONOUN + verb",
            &["Let them be.", "Let it be known.", "Let him go.", "Let them go free."],
        ),
        (
            "let + NP + BE + complement  <-- the log's row",
            &[
                "Let your motto be resistance.",
                "Let the man be free.",
                "Let your motto be strong.",
                "Let the record be clear.",
            ],
        ),
        (
            "let + NP + bare verb",
            &["Let the prisoners go.", "Let freedom ring.", "Let the people decide."],
        ),
    ];

    for (title, cases) in groups {
        println!("\n=== {title} ===");
        for s in cases {
            let (ws, tags) = resolve_like_validator(&lexicon, s);
            let shown: Vec<String> =
                ws.iter().zip(&tags).map(|(w, t)| format!("{w}/{t:?}")).collect();
            println!(
                "  {:<8} {:<32} {}",
                if v.is_valid(s) { "ok" } else { "REJECT" },
                s,
                shown.join(" ")
            );
        }
    }
}
