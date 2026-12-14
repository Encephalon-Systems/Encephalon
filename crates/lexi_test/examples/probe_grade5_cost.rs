//! Where does the grade-5 benchmark's time go? Times single items of one task
//! against the length of the story Lexi reads first.
//!
//!     cargo run --release -p lexi_test --example probe_grade5_cost -- TASK N
use lexi_test::grade5;
use lexicon_grammaticae::Validator;

fn main() {
    let mut args = std::env::args().skip(1);
    let task: u32 = args.next().and_then(|a| a.parse().ok()).unwrap_or(2);
    let n: usize = args.next().and_then(|a| a.parse().ok()).unwrap_or(10);
    let mut items = grade5::load(&grade5::babi_path()).expect("make babi");
    items.extend(grade5::load(&grade5::authored_path()).expect("authored items"));
    let lexicon = lexi_test::engine();
    let validator = Validator::new(&lexicon);
    // TASK 0 = the authored items.
    for item in items.iter().filter(|i| i.task == task).take(n) {
        let sentences = item.passage.lines().filter(|l| !l.trim().is_empty()).count();
        let passage = item.passage.lines().map(str::trim).collect::<Vec<_>>().join(" ");
        // Bisection: the engine alone, validating the whole story as ONE input,
        // and as its separate sentences.
        let t = std::time::Instant::now();
        let whole = format!("{:?}", validator.validate(&passage).result);
        let whole_ms = t.elapsed().as_secs_f64() * 1000.0;
        let t = std::time::Instant::now();
        for s in item.passage.lines().filter(|l| !l.trim().is_empty()) {
            let _ = validator.validate(s.trim());
        }
        let each_ms = t.elapsed().as_secs_f64() * 1000.0;
        println!("    validate(whole)={whole_ms:.0} ms (valid={whole})  validate(each)={each_ms:.0} ms");
        let t = std::time::Instant::now();
        let reply = grade5::ask_lexi(&lexicon, &validator, &passage, &item.question);
        {
            use lexi::answer::{reply_with_mind, Context, Mind};
            let (mut c, mut m) = (Context::new(), Mind::new());
            println!("    PASSAGE REPLY: {}", reply_with_mind(&mut c, &mut m, &lexicon, &validator, &passage).lines().next().unwrap_or(""));
        }
        println!(
            "{:>3} sentences {:>9.0} ms   {} -> {}",
            sentences,
            t.elapsed().as_secs_f64() * 1000.0,
            item.question,
            reply.lines().next().unwrap_or("")
        );
    }
}
