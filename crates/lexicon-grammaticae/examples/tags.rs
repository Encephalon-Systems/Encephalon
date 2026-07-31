// Dump the resolver's tag sequence for each stdin line:
//
//   echo "The house that Jack built collapsed." | cargo run --release --example tags
//
// The tokenisation MIRRORS Validator::validate exactly — downcase the sentence,
// split_words, expand_contractions, and install the capitalization mask built
// from the ORIGINAL text. That fidelity is the whole point: the resolver's
// output depends on all four steps, so any shortcut here prints tags the engine
// never actually sees.
//
// It previously split on whitespace and kept the original case while still
// installing the mask, which made it lie in three ways at once: every
// capitalized word came back ProperNoun (the lookup missed, so Unknown + a
// capital hit the proper-noun inference), trailing punctuation tagged Unknown
// ("collapsed." was not a word), and contractions never expanded. "The house
// that Jack built collapsed." dumped as The:ProperNoun house:VerbBase
// collapsed.:Unknown — none of which is what the validator resolves.
use std::io::Read;

use lexicon_grammaticae::lexicon::{caps_mask, CapsHintGuard, Lexicon};
use lexicon_grammaticae::patterns::init_patterns;
use lexicon_grammaticae::utils::{downcase_atom, expand_contractions, split_words};

fn main() {
    let mut lex = Lexicon::new();
    lex.load_all();
    init_patterns(&mut lex);

    let mut s = String::new();
    std::io::stdin().read_to_string(&mut s).unwrap();
    for line in s.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        // Exactly Validator::validate's pipeline (see src/validator.rs).
        let lower = downcase_atom(line);
        let words = expand_contractions(split_words(&lower));
        let _caps = CapsHintGuard::install(caps_mask(line));
        let tags = lex.resolve_sentence(&words);

        println!("{line}");
        println!(
            "   {}",
            words
                .iter()
                .zip(&tags)
                .map(|(w, t)| format!("{w}/{t:?}"))
                .collect::<Vec<_>>()
                .join(" ")
        );
    }
}
