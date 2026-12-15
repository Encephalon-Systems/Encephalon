//! Which words can Lexi define with NO passage? A word-meaning item is only
//! measurable if the answer is "no": otherwise the dictionary passes the
//! blind control and the item scores nothing. Prints KNOWN/UNKNOWN per word.
//! usage: probe_unknown_words WORD...
use lexi_test::grade5;
use lexicon_grammaticae::Validator;

fn main() {
    let lexicon = lexi_test::engine();
    let validator = Validator::new(&lexicon);
    for w in std::env::args().skip(1) {
        let a = grade5::ask_lexi(&lexicon, &validator, "", &format!("What does {w} mean?"));
        let known = a.to_lowercase().contains(&format!("{w} —")) || a.contains("(adj)") || a.contains("(noun)") || a.contains("(verb)");
        println!("{} {w:<14} {}", if known { "KNOWN  " } else { "UNKNOWN" }, a.chars().take(90).collect::<String>().replace('\n', " "));
    }
}
