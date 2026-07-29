// examples/probe_colloq.rs - Why the colloq_thatless / colloq_caus patterns fail
// the zero ratchet.
//
// The ratchet reports two tag mismatches:
//   * an object-position pronoun: pattern wants PronounSubj, resolver says PronounObj
//   * a bare infinitive:          pattern wants VerbBase,    resolver says VerbPl
//
// Both patterns were authored against what the resolver produced AT THE TIME (see
// the header of src/patterns/colloquial_frames.rs, which says so explicitly), so
// the question is whether the resolver is wrong now or the patterns are stale.
//
// Each target is paired with a control that isolates ONE variable, per the
// house rule: the generated sentences are themselves ungrammatical, so a probe
// that only looked at those would blame the resolver for the generator's mess.
//
//   cargo run --release --example probe_colloq

use lexicon_grammaticae::lexicon::Lexicon;
use lexicon_grammaticae::patterns::init_patterns;
use lexicon_grammaticae::validator::{ValidationResult, Validator};

fn main() {
    let mut lexicon = Lexicon::new();
    lexicon.load_all();
    init_patterns(&mut lexicon);
    let validator = Validator::new(&lexicon);

    // (label, sentence) — grouped so each target sits next to its control.
    let cases: &[(&str, &str)] = &[
        // -- A. object-position pronoun ------------------------------------
        ("A1 target  (reported prose)", "I thought I could take it."),
        ("A2 control (them, not it)", "I thought I could take them."),
        ("A3 control (full NP object)", "I thought I could take the apple."),
        ("A4 control (generated junk)", "he made them will make them."),
        // -- B. bare verb after an auxiliary -------------------------------
        ("B1 control (aux + bare)", "He will eat."),
        ("B2 control (aux + bare + obj)", "He will make them."),
        ("B3 target  (aux + bare + obj + bare)", "They will make them eat."),
        // -- C. causative + bare infinitive --------------------------------
        ("C1 target  (reported prose)", "It made me realize."),
        ("C2 control (VerbSg matrix)", "The boy makes them eat."),
        ("C3 control (VerbPl matrix, PL subj)", "They make them eat."),
        ("C4 control (VerbPl matrix, SG subj)", "The boy make them eat."),
        // -- D. the four prose sentences this module exists for. Narrowing the
        //       patterns must not cost their coverage.
        ("D1 header prose", "I thought I could take it all."),
        ("D2 header prose", "Let me get you that dose."),
        ("D3 header prose", "And it will drive you insane."),
        ("D4 header prose", "Then it made me realize."),
        // -- E. plural subjects must KEEP the VerbPl matrix that was dropped for
        //       singular ones.
        ("E1 plural subj + VerbPl", "They think they could take it."),
        ("E2 plural subj + causative", "They make them eat."),
    ];

    for (label, sentence) in cases {
        let details = validator.validate(sentence);
        let verdict = match details.result {
            ValidationResult::Valid => "VALID  ",
            ValidationResult::Warning => "WARN   ",
            ValidationResult::Error => "REJECT ",
        };
        println!("{verdict} {label}");
        println!("    {sentence}");
        for (w, t) in details.words.iter().zip(details.tags.iter()) {
            print!("    {w}:{t:?}");
        }
        println!("\n");
    }
}
