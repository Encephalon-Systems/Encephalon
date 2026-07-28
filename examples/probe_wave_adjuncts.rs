//! Probe: which of the corpus's high-mass reject shapes are MISSING PATTERNS
//! versus TAGGER-BLOCKED?
//!
//! `prose_scan buckets 5` puts the rejection mass in coordination (45),
//! relative/that (27) and comma adjuncts (37 across one-/multi-comma). Those
//! buckets are structural labels, not causes — a sentence lands in
//! "coordination" merely for containing " and ". So this probe distils each
//! bucket into a minimal synthetic sentence built ONLY from plain lexicon
//! vocabulary (no proper nouns, no quotes, no dates), and pairs every candidate
//! with a control that differs in exactly one way.
//!
//! If the control validates and the candidate does not, the construction is a
//! genuine pattern gap. If BOTH fail, or the tags are not what the construction
//! implies, the blocker is upstream in the resolver and authoring a pattern
//! against the imagined tags would be wasted work (the gap_closers2.rs lesson).
//!
//! Tag printing mirrors Validator::validate exactly (downcase → split_words →
//! expand_contractions → caps mask); see resolve_like_validator in prose_scan.

use lexicon_grammaticae::lexicon::{caps_mask, CapsHintGuard, Lexicon, WordType};
use lexicon_grammaticae::patterns::init_patterns;
use lexicon_grammaticae::utils::{expand_contractions, split_words};
use lexicon_grammaticae::validator::{Validator, ValidationResult};

fn resolve_like_validator(lex: &Lexicon, sentence: &str) -> (Vec<String>, Vec<WordType>) {
    let words = expand_contractions(split_words(&sentence.to_lowercase()));
    let _caps = CapsHintGuard::install(caps_mask(sentence));
    let tags = lex.resolve_sentence(&words);
    (words, tags)
}

/// (family, candidate, control-that-should-already-validate)
const CASES: &[(&str, &str, &str)] = &[
    // ── trailing participial free adjunct ───────────────────────────────────
    // Corpus: "...issued Executive Order 8802, banning racial discrimination..."
    ("trailing -ing adjunct",
     "The woman opened the door, holding a lamp.",
     "The woman opened the door."),
    ("trailing -ing adjunct, no object",
     "The woman waited, watching the road.",
     "The woman waited."),
    // ── leading participial free adjunct ────────────────────────────────────
    // Corpus: "...returning from a voter-education workshop, she and others..."
    ("leading -ing adjunct",
     "Holding a lamp, the woman opened the door.",
     "The woman opened the door."),
    // ── trailing past-participial adjunct ───────────────────────────────────
    ("trailing -ed adjunct",
     "The soldier returned home, wounded by a bullet.",
     "The soldier returned home."),
    // ── appositive NP ───────────────────────────────────────────────────────
    // Corpus: "...Cecilia Suyat, a former NAACP staff member."
    ("medial appositive NP",
     "The doctor, a kind woman, healed the child.",
     "The doctor healed the child."),
    ("final appositive NP",
     "She married the doctor, a kind woman.",
     "She married the doctor."),
    // ── comma-serial (3+) coordination ──────────────────────────────────────
    // Corpus: "Plato, Aristotle, Socrates, Euripides and Aristophanes"
    ("serial NP subjects",
     "The dog, the cat and the bird slept.",
     "The dog and the bird slept."),
    ("serial bare-noun objects",
     "She bought bread, milk and cheese.",
     "She bought bread and cheese."),
    ("serial adjectives",
     "The old, tired and hungry dog slept.",
     "The tired and hungry dog slept."),
    // ── fronted adverbial with comma ────────────────────────────────────────
    ("fronted PP + comma",
     "In the morning, the boy walked home.",
     "The boy walked home in the morning."),
    ("fronted adverb + comma",
     "Later, the boy walked home.",
     "The boy walked home later."),
    // ── trailing where/which relative on a comma ────────────────────────────
    // Corpus: "...in Detroit, Michigan, where she continued to work..."
    ("comma + where-relative",
     "She moved to the city, where she worked.",
     "She moved to the city."),
    ("comma + which-relative",
     "He wrote a book, which sold well.",
     "He wrote a book."),
    // ── contrastive "not" coordination ──────────────────────────────────────
    // Corpus: "...was to save the Union, not to free the enslaved."
    ("comma + not-phrase",
     "His aim was the union, not the war.",
     "His aim was the union."),
    // ── coordinated predicate adjectives with PPs ───────────────────────────
    // Corpus: "sweltering in summer and frigid in winter"
    ("coord adj + PP each",
     "The room was cold in winter and warm in summer.",
     "The room was cold in winter."),
];

fn main() {
    let lexicon: &'static Lexicon = Box::leak(Box::new({
        let mut lex = Lexicon::new();
        lex.load_all();
        init_patterns(&mut lex);
        lex
    }));
    let v = Validator::new(lexicon);

    let ok = |s: &str| matches!(v.validate(s).result, ValidationResult::Valid);

    let mut gaps = 0;
    let mut blocked = 0;
    println!("=== ADJUNCT / COORDINATION GAP PROBE ===\n");
    for (family, cand, ctrl) in CASES {
        let (cw, ct) = resolve_like_validator(lexicon, cand);
        let (c_ok, k_ok) = (ok(cand), ok(ctrl));
        let verdict = match (c_ok, k_ok) {
            (true, _) => "ALREADY VALID",
            (false, true) => {
                gaps += 1;
                "PATTERN GAP"
            }
            (false, false) => {
                blocked += 1;
                "CONTROL ALSO FAILS -> upstream"
            }
        };
        println!("[{verdict}] {family}");
        println!("   cand : {cand}");
        println!("   tags : {}", cw.iter().zip(&ct)
            .map(|(w, t)| format!("{w}/{t:?}"))
            .collect::<Vec<_>>().join(" "));
        println!("   ctrl : {ctrl}  => {}", if k_ok { "valid" } else { "INVALID" });
        println!();
    }
    println!("=== {gaps} genuine pattern gaps; {blocked} upstream-blocked ===");
}
