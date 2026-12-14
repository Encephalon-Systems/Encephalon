//! Ask Lexi ONE question about ONE passage, as the grade-5 benchmark does,
//! and print the reply. With `LEXI_WORLD_TRACE=1` the tolerant reader prints
//! each sentence it understood or skipped, and its world model at the question.
//!
//!     LEXI_WORLD_TRACE=1 cargo run --release -p lexi_test --example probe_world -- \
//!         "Mary went to the kitchen. Mary got the milk there." "What is Mary carrying?"
use lexi_test::grade5;
use lexicon_grammaticae::Validator;

fn main() {
    let mut args = std::env::args().skip(1);
    let (Some(passage), Some(question)) = (args.next(), args.next()) else {
        eprintln!("usage: probe_world PASSAGE QUESTION");
        std::process::exit(2);
    };
    let lexicon = lexi_test::engine();
    let validator = Validator::new(&lexicon);
    println!("{}", grade5::ask_lexi(&lexicon, &validator, &passage, &question));
}
