//! Hypotheses for the rejects in logs/2026-03-08_August.md.
//!
//! `probe_log_triage` sorted 902 INVALID rows into buckets; this takes the
//! pattern-shaped bucket and asks, family by family, WHAT is actually broken.
//! The triage cannot answer that — a recurring tag sequence is equally
//! consistent with a missing pattern and with a mis-tagged word, and CLAUDE.md
//! is explicit that patterns authored against buggy tagging are a trap.
//!
//! So every case is paired with a CONTROL that isolates one variable:
//!   * the same sentence in sentence case, to separate a title-case artifact
//!     from a grammar gap (the log is full of markdown headings, and
//!     "When and Where Was David Walker Born?" tags `Born` as a PROPER NOUN);
//!   * the same clause without the feature under test (no coordinator, no
//!     mid-sentence adverb, no apposition);
//!   * a sentence that SHOULD reject, so a fix that starts waving those through
//!     is visible as a regression rather than as a win.
//!
//! `cargo probe probe_log_august`

use lexicon_grammaticae::{init_patterns, resolve_like_validator, Lexicon, Validator};

/// (label, sentence, expected-valid, the word this sentence MIS-TAGS)
///
/// The fourth field is what turns this from a wish list into a diagnosis. When
/// a case fails and names a word, the failure is a RESOLUTION bug — the word is
/// read as the wrong part of speech and no pattern over those tags could be
/// right. Authoring one anyway is the trap CLAUDE.md warns about: a later
/// tagger fix breaks the pattern. Only the cases with `None` are pattern work.
type Case = (&'static str, &'static str, bool, Option<&'static str>);

const GROUPS: &[(&str, &[Case])] = &[
    (
        "H1 coordinated wh-question over a passive (16 log hits)",
        &[
            ("control: single wh", "When was David Walker born?", true, None),
            ("control: the other wh", "Where was David Walker born?", true, None),
            ("coordinated, sentence case", "When and where was David Walker born?", true, None),
            ("AS LOGGED, title case", "When and Where Was David Walker Born?", true, Some("Born -> ProperNoun (title case)")),
            ("control: title case, single wh", "When Was David Walker Born?", true, None),
            ("longer name", "When and where was Henry Box Brown born?", true, None),
            ("control: who + copula", "Who was William Still?", true, Some("Still -> Adverb")),
            ("do-support sibling", "When did Martin Luther King die?", true, None),
        ],
    ),
    (
        "H2 sentence-initial coordinator",
        &[
            ("control: no coordinator", "Finally a man of another race came by.", true, Some("another -> NounSg")),
            ("and + adverb + clause", "And finally a man of another race came by.", true, Some("another -> NounSg")),
            ("control: bare clause", "That is all this whole thing is about.", true, Some("all -> NounSg")),
            ("and + contraction", "And that's all this whole thing is about.", true, Some("all -> NounSg")),
            ("and + perfect", "And I have seen the promised land.", true, Some("promised -> VerbPast, land -> VerbBase")),
            ("but + comma + inversion", "But now, no longer can they just talk about it.", true, Some("it -> PronounSubj after a particle")),
            ("and + wh-question", "And what is the other bread company?", true, Some("other -> NounSg")),
        ],
    ),
    (
        "H3 let-us hortative with a complement",
        &[
            ("control: bare", "Let us go.", true, None),
            ("+ object", "Let us develop a kind of dangerous unselfishness.", true, Some("kind -> Adjective")),
            ("+ particle + PP", "Let us rise up tonight with a greater readiness.", true, Some("up -> Adjective")),
            ("+ embedded wh", "Let us keep the issues where they are.", true, None),
            ("fronted adverb", "Secondly, let us keep the issues where they are.", true, None),
            ("third-person let", "Let freedom ring from the slopes of California!", true, None),
        ],
    ),
    (
        "H4 bare quantifier subject",
        &[
            ("control: overt head", "Both men were executed during the purge.", true, None),
            ("bare both + passive", "Both were executed during the purge.", true, None),
            ("bare both + copula", "Both were young.", true, None),
            ("bare most + past", "Most resumed their careers.", true, Some("resumed -> Adjective")),
            ("bare some + perfect", "Some of you have come fresh from narrow jail cells.", true, Some("come -> VerbPl, not a participle")),
        ],
    ),
    (
        "H5 adverb between subject and verb",
        &[
            ("control: no adverb", "He has numerous connections.", true, None),
            ("also + have", "He also has numerous connections.", true, None),
            ("also + past", "He also promoted the officer.", true, None),
            ("never + passive", "Rodenberg was never publicly confronted by medical associations.", true, None),
            ("openly + past + that", "Johnson openly avowed that the country was wrong.", true, None),
        ],
    ),
    (
        "H6 do-support question with a mid adverb",
        &[
            ("control: no adverb", "Did you think about that?", true, None),
            ("ever", "Did you ever think about that?", true, None),
            ("really", "Did you really think about that?", true, None),
            ("control: declarative twin", "You did think about that.", true, None),
        ],
    ),
    (
        "H7 appositive subject",
        &[
            ("control: no apposition", "His mother was born in Grenada.", true, None),
            ("name apposition", "His mother, Louise Little, was born in Grenada.", true, Some("Louise -> VerbBase, Little -> Adjective")),
            ("control: name subject", "Louise Little was born in Grenada.", true, Some("Louise -> VerbBase, Little -> Adjective")),
        ],
    ),
    (
        "H8 fronted adverb with a comma",
        &[
            ("control: no comma", "Now we are poor people.", true, Some("poor -> NounSg")),
            ("comma", "Now, we are poor people.", true, Some("poor -> NounSg")),
            ("comma + wh-question", "Now, what does all of this mean?", true, Some("mean -> Adjective")),
            ("demonstrative subject", "Now these are some practical things that we can do.", true, Some("some -> NounSg")),
        ],
    ),
    (
        "H9 numbers inside a noun phrase",
        &[
            ("control: no number", "He was convicted on all the counts.", true, None),
            ("quantifier + numeral", "He was convicted on all 15 counts.", true, Some("counts -> VerbSg")),
            ("partitive numerals", "He won 14 of the 19 cases.", true, None),
            ("year in a PP", "He died in 2001.", true, None),
            ("PP + year", "He died behind bars in 2001.", true, Some("behind -> Adverb, bars -> VerbSg")),
        ],
    ),
    (
        "H10 must KEEP rejecting",
        &[
            // A markdown heading glued to the following sentence. This is the
            // single commonest shape in the log's NOMATCH bucket, and it is the
            // reader's doing, not English.
            ("heading run-on", "Ultimate Fate The SA leaders were killed.", false, None),
            ("heading run-on", "Professional Solidarity The German medical profession protected its own.", false, None),
            // Two independent clauses with no conjunction or semicolon.
            ("comma splice", "Hate cannot drive out hate only love can do that.", false, None),
            // A bare heading.
            ("heading", "The Civil War and After", false, None),
        ],
    ),
];

fn main() {
    let mut lexicon = Lexicon::new();
    lexicon.load_all();
    init_patterns(&mut lexicon);
    let validator = Validator::new(&lexicon);

    let mut total = 0;
    let mut pattern_gaps: Vec<&str> = Vec::new();
    let mut tagging: Vec<(&str, &str)> = Vec::new();
    let mut leaks: Vec<&str> = Vec::new();
    let mut surprises: Vec<&str> = Vec::new();

    for (group, cases) in GROUPS {
        println!("\n=== {group} ===");
        for (label, sentence, want, mistag) in *cases {
            total += 1;
            let got = validator.is_valid(sentence);
            let mark = match (got == *want, want, mistag) {
                (true, _, Some(_)) => {
                    // A case annotated as mis-tagged that now passes: the
                    // resolver was fixed and the annotation is stale.
                    surprises.push(sentence);
                    " STALE"
                }
                (true, _, None) => "  ok  ",
                (false, true, Some(w)) => {
                    tagging.push((sentence, w));
                    " TAG  "
                }
                (false, true, None) => {
                    pattern_gaps.push(sentence);
                    " GAP  "
                }
                (false, false, _) => {
                    leaks.push(sentence);
                    " LEAK "
                }
            };
            println!("{mark} {label:<28} {sentence}");
            if got != *want && mistag.is_none() {
                let (_, tags) = resolve_like_validator(&lexicon, sentence);
                println!("         tags {tags:?}");
                for issue in validator.validate(sentence).grammar_issues.iter().take(1) {
                    println!("         · {issue}");
                }
            }
        }
    }

    println!(
        "\n{total} cases · {} pattern gap(s) · {} tagging bug(s) · {} leak(s) · {} stale",
        pattern_gaps.len(),
        tagging.len(),
        leaks.len(),
        surprises.len()
    );
    // A LEAK is the only result that means this session broke something. A
    // pattern gap is work; a tagging bug is a different kind of work, and the
    // point of separating them is that authoring patterns over wrong tags makes
    // the tagger harder to fix later.
    for s in &leaks {
        println!("  LEAK (was rejecting, now accepted): {s}");
    }
    for s in &pattern_gaps {
        println!("  still a pattern gap: {s}");
    }
    if !tagging.is_empty() {
        println!("\n  RESOLUTION bugs — a pattern over these tags would be wrong:");
        for (s, w) in &tagging {
            println!("    {w:<40} {s}");
        }
    }
    for s in &surprises {
        println!("  STALE annotation (now passes, drop the Some(..)): {s}");
    }
}
