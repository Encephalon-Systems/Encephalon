use lexi::answer::{Context, Mind, reply_to_turn};
use lexicon_grammaticae::{Lexicon, Validator, init_patterns};

#[test]
fn phase_four_conversations() {
    let mut lex = Lexicon::new();
    lex.load_all();
    init_patterns(&mut lex);
    let v = Validator::new(&lex);
    let mut failed = Vec::new();
    let mut total = 0;
    for script in [
        &[
            ("How long from 08:45 to 10:20?", "95 minutes"),
            (
                "How much do 08:45 to 10:20 and 09:50 to 11:30 overlap?",
                "30 minutes",
            ),
            (
                "Do 09:00 to 10:00 and 10:00 to 11:00 overlap?",
                "do not overlap",
            ),
            (
                "How much do 13:00 to 16:00 and 14:05 to 14:25 overlap?",
                "20 minutes",
            ),
        ][..],
        &[
            ("A nellik is a fictional mammal.", ""),
            ("It eats leaves.", ""),
            ("A vexor is a fictional mammal.", ""),
            ("It eats leaves.", ""),
            ("A peldin is a fictional mammal.", ""),
            ("It eats berries.", ""),
            ("List fictional lessons.", "nellik, peldin, vexor"),
            ("List other lessons.", "none"),
            (
                "Where did you learn about a nellik?",
                "a nellik is a fictional mammal",
            ),
            ("What is the diet pattern for a nellik?", "2 of 3"),
            (
                "What is the diet pattern for a vexor?",
                "exceptions for berries include peldin",
            ),
            ("What does a peldin eat?", "berries"),
            ("Actually, a peldin eats leaves.", ""),
            ("What is the diet pattern for a nellik?", "3 of 3"),
        ],
        &[
            ("I tried rowing with Nora.", "nora"),
            ("Eli and I tried swimming.", "swimming"),
        ],
        &[
            (
                "Nora had 14 pencils. Eli borrowed five pencils from Nora. How many pencils does Nora have?",
                "9.",
            ),
            (
                "Nora had 14 pencils. Eli borrowed five pencils from Nora. How many pencils did Eli borrow?",
                "5.",
            ),
            ("How many books did Jane lend Paul?", "enough"),
        ],
    ] {
        let (mut ctx, mut mind) = (Context::new(), Mind::new());
        for &(q, expected) in script {
            let answer = reply_to_turn(&mut ctx, &mut mind, &lex, &v, q).to_lowercase();
            if expected.is_empty() {
                continue;
            }
            println!("{q} => {answer}");
            total += 1;
            let matches = match expected {
                "5." | "9." => answer == expected,
                "nora" => {
                    answer.contains("nora") && answer.contains("rowing") && answer.ends_with('?')
                }
                "swimming" => {
                    answer.contains("eli") && answer.contains("swimming") && answer.ends_with('?')
                }
                _ => answer.contains(expected),
            };
            if !matches {
                failed.push(q);
            }
        }
    }
    println!("{} of {total} passed", total - failed.len());
    assert!(failed.is_empty(), "{failed:?}");
}
