// Throwaway: dump the resolver's tag sequence for each stdin line. Unlike the
// validator path, this preserves original case (the validator lower-cases via
// downcase_atom before resolving), so it is handy for inspecting raw tagging.
use std::io::Read;
use lexicon_grammaticae::lexicon::Lexicon;
use lexicon_grammaticae::patterns::init_patterns;
fn main() {
    let mut lex = Lexicon::new(); lex.load_all(); init_patterns(&mut lex);
    let mut s = String::new(); std::io::stdin().read_to_string(&mut s).unwrap();
    for line in s.lines() { let line = line.trim(); if line.is_empty() { continue; }
        let words: Vec<String> = line.split_whitespace().map(|w| w.to_string()).collect();
        // Mirror the validator: install the capitalization mask so the
        // proper-noun inference is visible here too.
        let _caps = lexicon_grammaticae::lexicon::CapsHintGuard::install(
            lexicon_grammaticae::lexicon::caps_mask(line));
        let tags = lex.resolve_sentence(&words);
        println!("{line}\n   {:?}", tags.iter().zip(&words).map(|(t,w)| format!("{w}:{t:?}")).collect::<Vec<_>>());
    }
}
