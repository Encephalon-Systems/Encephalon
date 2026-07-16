// Throwaway: plural-noun/3sg-verb homographs ("rights", "skills", "details")
// mis-tagging as VerbSg in positions where a finite verb is impossible.
// Prints the tag line so the mis-tag is visible, plus validity.
use lexicon_grammaticae::lexicon::{CapsHintGuard, Lexicon, caps_mask};
use lexicon_grammaticae::patterns::init_patterns;
use lexicon_grammaticae::utils::{expand_contractions, split_words, downcase_atom};
use lexicon_grammaticae::validator::{Validator, ValidationResult};

fn main() {
    let mut lex = Lexicon::new();
    lex.load_all();
    init_patterns(&mut lex);
    let lex: &'static Lexicon = Box::leak(Box::new(lex));
    let v = Validator::new(lex);

    let cases = [
        // after an Adjective, before a noun (compound modifier)
        "The civil rights movement grew.",
        "He gained vocational skills.",
        "The young leader joined the civil rights movement.",
        // after a Preposition
        "See the file for details.",
        "She asked for details.",
        "They fought for jobs.",
        // control: the same words as genuine verbs must keep working
        "He rights the wrong.",
        "She details the plan.",
        "The tower falls.",
    ];

    for s in cases {
        let ok = matches!(v.validate(s).result, ValidationResult::Valid);
        let lower = s.chars().map(|c| c.to_lowercase().next().unwrap()).collect::<String>();
        let words: Vec<String> = expand_contractions(
            split_words(&lower).iter().map(|w| downcase_atom(w)).collect::<Vec<_>>());
        let _g = CapsHintGuard::install(caps_mask(s));
        let tags = lex.resolve_sentence(&words);
        let line: Vec<String> = words.iter().zip(&tags).map(|(w, t)| format!("{w}/{t:?}")).collect();
        println!("{:>5}  {s}\n       {}", ok, line.join(" "));
    }
}
