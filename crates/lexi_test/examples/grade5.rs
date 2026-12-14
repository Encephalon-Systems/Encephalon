//! The grade-5 benchmark: Lexi over the bAbI tasks, scored per task.
//!
//!     make babi                                    # once: fetch the test split
//!     cargo run --release -p lexi_test --example grade5 [PER_TASK] [SHOW]
//!
//! The authored items (benchmarks/grade5.jsonl, committed) are always read;
//! bAbI is added when `make babi` has fetched it.
//!
//! A pass counts only if the same question asked WITHOUT the passage fails;
//! the rest are reported as `blind` — right answers that show no reading.
//!
//! PER_TASK (default 50) caps the items read from each task — the FIRST ones,
//! so runs are comparable. SHOW (default 3) is how many failures to print per
//! task; the failures are the useful part.
use lexi_test::grade5;
use lexicon_grammaticae::Validator;

fn main() {
    let mut args = std::env::args().skip(1);
    let per_task: usize = args.next().and_then(|a| a.parse().ok()).unwrap_or(50);
    let show: usize = args.next().and_then(|a| a.parse().ok()).unwrap_or(3);

    let mut items = match grade5::load(&grade5::authored_path()) {
        Ok(items) => items,
        Err(e) => {
            eprintln!("{e}");
            std::process::exit(1);
        }
    };
    match grade5::load(&grade5::babi_path()) {
        Ok(babi) => items.extend(babi),
        Err(e) => eprintln!("bAbI skipped — {e}"),
    }
    let lexicon = lexi_test::engine();
    let validator = Validator::new(&lexicon);

    let started = std::time::Instant::now();
    let scores = grade5::run(&items, per_task, |p, q| {
        grade5::ask_lexi(&lexicon, &validator, p, q)
    });

    println!("\n== grade 5: first {per_task} items per skill / bAbI task ==\n");
    let (mut passed, mut total) = (0, 0);
    for (task, s) in &scores {
        passed += s.passed;
        total += s.total;
        println!(
            "  {task:<40} {:>4}/{:<4} {:>5.1}%  blind {:>3}  {:>7.0} ms/item",
            s.passed,
            s.total,
            100.0 * s.rate(),
            s.blind,
            s.elapsed.as_secs_f64() * 1000.0 / s.total.max(1) as f64
        );
    }
    let solved = scores.values().filter(|s| s.rate() >= 0.95).count();
    println!(
        "\n  overall {passed}/{total} ({:.1}%)  ·  at >=95% (bAbI's 'solved' bar): {solved}/{}  ·  {:.1}s",
        100.0 * passed as f64 / total.max(1) as f64,
        scores.len(),
        started.elapsed().as_secs_f64()
    );

    if show > 0 {
        println!("\n== failures (first {show} per task) ==");
        for (task, s) in &scores {
            if s.failures.is_empty() {
                continue;
            }
            println!("\n  -- {task}");
            for f in s.failures.iter().take(show) {
                let tail: Vec<&str> = f.item.passage.lines().rev().take(3).collect();
                println!("     ...{}", tail.into_iter().rev().collect::<Vec<_>>().join(" "));
                println!("     Q: {}   gold: {}", f.item.question, f.item.answer);
                println!("     A: {}", f.reply.replace('\n', " / "));
            }
        }
    }
}
