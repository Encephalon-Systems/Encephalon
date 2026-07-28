//! Probe 2: the simple adjunct shapes ALREADY validate (see
//! probe_wave_adjuncts.rs — 14 of 15 passed), so the corpus rejection mass must
//! live in the COMPOSITE versions: a clause that stacks two or three of those
//! licensed pieces at once.
//!
//! Each case below is modelled on a real reject from `prose_scan buckets 5`,
//! rewritten with plain lexicon vocabulary so proper nouns, quotes and dates
//! cannot confound the result. Every candidate carries a control that removes
//! exactly ONE stacked piece; when the control validates and the candidate does
//! not, the composite frame is the gap.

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

/// (family, candidate, control with one piece removed)
const CASES: &[(&str, &str, &str)] = &[
    // ── coordinated predicate complements, each with its own PP ─────────────
    // "sweltering in summer and frigid in winter"
    ("coord predAdj + PP each",
     "The room was cold in winter and warm in summer.",
     "The room was cold in winter."),
    ("coord predNoun + PP each",
     "The man was a teacher in the city and a farmer in the country.",
     "The man was a teacher in the city."),
    // ── coordinated VPs where each conjunct carries an object + PP ──────────
    // "...banning racial discrimination in the defense industries and
    //  establishing a Fair Employment Practices Committee."
    ("coord VP, object + PP each",
     "He opened the door in the morning and closed the window in the evening.",
     "He opened the door in the morning."),
    ("coord -ing adjunct pair",
     "He wrote the letter, banning the practice and establishing a school.",
     "He wrote the letter, banning the practice."),
    // ── subject modified by a relative clause, then a modal predicate ───────
    // "But education which stops with efficiency may prove the greatest menace
    //  to society."
    ("rel-subject + modal + obj + PP",
     "The education which stops with efficiency may prove the greatest menace to society.",
     "The education may prove the greatest menace to society."),
    ("rel-subject + past + obj + PP",
     "The teacher who worked in the city wrote a book about the war.",
     "The teacher wrote a book about the war."),
    // ── copula + adjective + that-clause ────────────────────────────────────
    // "I am not unmindful that some of you have come here out of great trials."
    ("be + adj + that-clause",
     "I am aware that some of you have come here.",
     "I am aware."),
    ("be + not + adj + that-clause",
     "I am not aware that the man has come here.",
     "I am not aware."),
    // ── be + past-participle adjective + to-infinitive ──────────────────────
    // "We are determined to be people."
    ("be + participle-adj + to-inf",
     "We are determined to be teachers.",
     "We are teachers."),
    ("be + participle-adj + to-inf + obj",
     "She was forced to leave the city.",
     "She left the city."),
    // ── to-infinitive predicate contrasted with "not" ───────────────────────
    // "His foremost aim in the Civil War was to save the Union, not to free the
    //  enslaved."
    ("inf predicate, not inf",
     "His aim was to save the union, not to free the people.",
     "His aim was to save the union."),
    ("inf predicate + PP subject-mod",
     "His aim in the war was to save the union.",
     "His aim was to save the union."),
    // ── NP + too + adjective + infinitive with stranded preposition ─────────
    // "a space too low to stand in"
    ("NP + too-adj + inf + stranded P",
     "She found a space too low to stand in.",
     "She found a space."),
    // ── three-clause coordination ───────────────────────────────────────────
    ("three coordinated clauses",
     "The dog slept and the cat ate the fish and the bird sang.",
     "The dog slept and the cat ate the fish."),
    // ── noun postmodified by two stacked PPs ────────────────────────────────
    ("noun + two stacked PPs",
     "He noted the profit from the children of the village.",
     "He noted the profit from the children."),
    // ── "such as" exemplification with coordination ─────────────────────────
    // "...vocational skills such as farming and trades."
    ("such-as + coordination",
     "They gained skills such as farming and trades.",
     "They gained skills."),
    // ── existential + relative ──────────────────────────────────────────────
    ("existential + rel-clause",
     "There was a school where the children gained skills.",
     "There was a school."),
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

    let (mut gaps, mut upstream) = (0, 0);
    println!("=== COMPOSITE FRAME PROBE ===\n");
    for (family, cand, ctrl) in CASES {
        let (cw, ct) = resolve_like_validator(lexicon, cand);
        let (c_ok, k_ok) = (ok(cand), ok(ctrl));
        let verdict = match (c_ok, k_ok) {
            (true, _) => "ALREADY VALID",
            (false, true) => { gaps += 1; "PATTERN GAP" }
            (false, false) => { upstream += 1; "CONTROL ALSO FAILS -> upstream" }
        };
        println!("[{verdict}] {family}");
        if !c_ok {
            println!("   cand : {cand}");
            println!("   tags : {}", cw.iter().zip(&ct)
                .map(|(w, t)| format!("{w}/{t:?}"))
                .collect::<Vec<_>>().join(" "));
            println!("   ctrl : {ctrl}  => {}", if k_ok { "valid" } else { "INVALID" });
        }
        println!();
    }
    println!("=== {gaps} genuine pattern gaps; {upstream} upstream-blocked ===");
}
