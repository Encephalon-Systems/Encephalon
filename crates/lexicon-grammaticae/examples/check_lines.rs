// Throwaway (like tags.rs): run the full Validator over each stdin line and
// print one verdict per line — handy for replaying log files to measure how
// many INVALID rows an engine change rescues.
use std::io::Read;
use lexicon_grammaticae::lexicon::Lexicon;
use lexicon_grammaticae::patterns::init_patterns;
use lexicon_grammaticae::validator::{ValidationResult, Validator};

fn main() {
    let mut lex = Lexicon::new();
    lex.load_all();
    init_patterns(&mut lex);
    let validator = Validator::new(&lex);
    let mut s = String::new();
    std::io::stdin().read_to_string(&mut s).unwrap();
    for line in s.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let v = match validator.validate(line).result {
            ValidationResult::Valid => "VALID  ",
            ValidationResult::Warning => "WARN   ",
            ValidationResult::Error => "INVALID",
        };
        println!("{v} | {line}");
    }
}
