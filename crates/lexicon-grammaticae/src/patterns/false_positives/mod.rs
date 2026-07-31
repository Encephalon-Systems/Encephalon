// patterns/false_positives/mod.rs - Patterns that incorrectly match valid sentences
// These patterns represent known false positives - sentences that are grammatically valid
// but were previously marked as invalid. They are used for regression testing to ensure
// that fixes don't regress.

// Note: These patterns are NOT added to the main pattern list.
// They serve as test cases for the regression suite and documentation.

use crate::lexicon::Lexicon;

// This module is for documentation and testing only
// Actual false positive fixes are implemented in the main pattern files

/// Known false positives that have been fixed
/// Each entry represents a sentence that was once incorrectly flagged as invalid
pub struct FixedFalsePositive {
    pub sentence: &'static str,
    pub pattern_that_fixed_it: &'static str,
    pub fixed_in_version: &'static str,
}

/// List of fixed false positives for regression testing
pub const FIXED_FALSE_POSITIVES: &[FixedFalsePositive] = &[
    // =====================================================
    // SUBJECT-VERB AGREEMENT (fixed by agreement patterns)
    // =====================================================
    FixedFalsePositive {
        sentence: "The cats sleep.",
        pattern_that_fixed_it: "sv_noun_pl_verbpl",
        fixed_in_version: "0.1.0",
    },
    FixedFalsePositive {
        sentence: "They run quickly.",
        pattern_that_fixed_it: "sv_pronoun_verbpl",
        fixed_in_version: "0.1.0",
    },
    
    // =====================================================
    // PERFECT TENSE (fixed by complex.rs patterns)
    // =====================================================
    FixedFalsePositive {
        sentence: "I have seen the cat.",
        pattern_that_fixed_it: "perf_pronoun_have_pastpart_noun",
        fixed_in_version: "0.2.0",
    },
    FixedFalsePositive {
        sentence: "She has gone home.",
        pattern_that_fixed_it: "perf_sg3_has_pastpart",
        fixed_in_version: "0.2.0",
    },
    
    // =====================================================
    // NUMBER AGREEMENT (fixed by numbers.rs patterns)
    // =====================================================
    FixedFalsePositive {
        sentence: "two cats",
        pattern_that_fixed_it: "num_cardinal_noun_pl",
        fixed_in_version: "0.2.0",
    },
    FixedFalsePositive {
        sentence: "one cat",
        pattern_that_fixed_it: "num_cardinal_noun_sg",
        fixed_in_version: "0.2.0",
    },
    
    // =====================================================
    // RELATIVE CLAUSES (fixed by relative_clauses.rs)
    // =====================================================
    FixedFalsePositive {
        sentence: "the two cats that are sleeping",
        pattern_that_fixed_it: "rel_det_num_pl_that_are_ing",
        fixed_in_version: "0.2.0",
    },
    FixedFalsePositive {
        sentence: "the cat that is asleep",
        pattern_that_fixed_it: "rel_det_sg_that_is_adj",
        fixed_in_version: "0.2.0",
    },
    
    // =====================================================
    // NEGATION (fixed by negation.rs)
    // =====================================================
    FixedFalsePositive {
        sentence: "I am not",
        pattern_that_fixed_it: "neg_copula_i_am_not",
        fixed_in_version: "0.2.0",
    },
    FixedFalsePositive {
        sentence: "You are not happy",
        pattern_that_fixed_it: "neg_copula_pronoun_are_not_adj",
        fixed_in_version: "0.2.0",
    },
    
    // =====================================================
    // QUESTION WORDS (fixed by fragments.rs and questions.rs)
    // =====================================================
    FixedFalsePositive {
        sentence: "Where?",
        pattern_that_fixed_it: "frag_qword_where",
        fixed_in_version: "0.2.0",
    },
    FixedFalsePositive {
        sentence: "Who?",
        pattern_that_fixed_it: "frag_qword_who",
        fixed_in_version: "0.2.0",
    },
    FixedFalsePositive {
        sentence: "With who?",
        pattern_that_fixed_it: "echo_q_prep_qword",
        fixed_in_version: "0.2.0",
    },
    
    // =====================================================
    // PROGRESSIVE TENSES (fixed by progressive.rs)
    // =====================================================
    FixedFalsePositive {
        sentence: "the dogs are chasing the cats",
        pattern_that_fixed_it: "prog_noun_pl_are_ing_noun_pl",
        fixed_in_version: "0.2.0",
    },
    FixedFalsePositive {
        sentence: "two dogs are chasing the cat",
        pattern_that_fixed_it: "prog_num_noun_pl_are_ing_noun_sg",
        fixed_in_version: "0.2.0",
    },
    
    // =====================================================
    // INFINITIVES (fixed by complex.rs)
    // =====================================================
    FixedFalsePositive {
        sentence: "would you like to go",
        pattern_that_fixed_it: "inf_modal_pronoun_verb_to_verb",
        fixed_in_version: "0.2.0",
    },
    FixedFalsePositive {
        sentence: "would you like to go to the store",
        pattern_that_fixed_it: "inf_modal_pronoun_verb_to_verb_prep_noun",
        fixed_in_version: "0.2.0",
    },
];

/// Known false positives that are still under investigation
pub const OPEN_FALSE_POSITIVES: &[&str] = &[
    // Sentences that are valid but still incorrectly flagged
    // "Colorless green ideas sleep furiously." (grammatically valid, semantically weird)
    // "The rock sleeps." (grammatically valid, but flagged by semantic check?)
];

/// Run regression tests for false positives
pub fn run_false_positive_tests(lexicon: &Lexicon) -> Vec<(String, bool)> {
    let mut results = Vec::new();
    
    for fp in FIXED_FALSE_POSITIVES {
        let lower = fp.sentence.to_lowercase();
        let words = crate::utils::split_words(&lower);
        let has_match = !lexicon.match_pattern(&words).is_empty();
        
        results.push((fp.sentence.to_string(), has_match));
    }
    
    results
}

/// Print a report of false positive test results
pub fn print_false_positive_report(results: &[(String, bool)]) {
    use colored::Colorize;
    
    println!();
    println!("{}", "════════════════════════════════════════════════════════".cyan());
    println!("{}", "           FALSE POSITIVE REGRESSION TESTS".cyan().bold());
    println!("{}", "════════════════════════════════════════════════════════".cyan());
    println!();
    
    let mut passed = 0;
    let mut failed = 0;
    
    for (sentence, is_valid) in results {
        if *is_valid {
            passed += 1;
            println!("  {} {}", "✓".green(), sentence);
        } else {
            failed += 1;
            println!("  {} {} {}", "✗".red(), sentence, "(still failing)".yellow());
        }
    }
    
    println!();
    println!("  Passed: {} / {}", passed, passed + failed);
    println!("  Failed: {} / {}", failed, passed + failed);
    println!("  Success rate: {:.1}%", (passed as f64 / (passed + failed) as f64) * 100.0);
    println!();
    println!("{}", "════════════════════════════════════════════════════════".cyan());
    println!();
}