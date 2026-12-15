//! Trace the prose reader: each event it read, and its answer to a question.
//! usage: probe_prose PASSAGE QUESTION
use lexi_test::grade5;
use lexicon_grammaticae::Validator;

fn main() {
    let mut args = std::env::args().skip(1);
    let (Some(passage), Some(question)) = (args.next(), args.next()) else {
        eprintln!("usage: probe_prose PASSAGE QUESTION");
        std::process::exit(2);
    };
    let lexicon = lexi_test::engine();
    let validator = Validator::new(&lexicon);
    for s in lexicon_grammaticae::utils::split_sentences(&passage) {
        for chunk in s.trim_end_matches(['.', '!']).split(',') {
            let d = validator.validate(chunk.trim());
            let tagged: Vec<String> = d.words.iter().zip(&d.tags).map(|(w, t)| format!("{w}/{t:?}")).collect();
            println!("  {}", tagged.join(" "));
        }
    }
    println!("{}", grade5::ask_lexi(&lexicon, &validator, &passage, &question));
}
