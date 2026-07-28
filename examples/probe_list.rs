//! Reads sentences on stdin, one per line, and prints VALID/REJECT plus the
//! resolver tags for each. Tagging mirrors Validator::validate exactly
//! (downcase → split_words → expand_contractions → caps mask), so the tags
//! printed here are the tags the engine actually matched against.

use std::io::{self, BufRead};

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

fn main() {
    let lexicon: &'static Lexicon = Box::leak(Box::new({
        let mut lex = Lexicon::new();
        lex.load_all();
        init_patterns(&mut lex);
        lex
    }));
    let v = Validator::new(lexicon);

    println!("--- results ---");
    for line in io::stdin().lock().lines() {
        let s = match line {
            Ok(l) => l,
            Err(_) => break,
        };
        let s = s.trim();
        if s.is_empty() {
            continue;
        }
        let details = v.validate(s);
        let ok = matches!(details.result, ValidationResult::Valid);
        let (w, t) = resolve_like_validator(lexicon, s);
        println!("{} {}", if ok { "VALID " } else { "REJECT" }, s);
        println!("       {}", w.iter().zip(&t)
            .map(|(w, t)| format!("{w}/{t:?}"))
            .collect::<Vec<_>>().join(" "));
        // The tag-aware sense check runs only once grammar validation passes,
        // so a REJECT never carries one.
        if let Some(sense) = &details.sense {
            if !sense.violations.is_empty() {
                println!("       SENSE {:.2}: {}", sense.plausibility, sense.violations.join("; "));
            }
        }
    }
}
