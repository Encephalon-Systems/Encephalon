// Probe: the ungrammatical strings :gen is emitting. Each bad sentence is paired
// with a CONTROL that differs in exactly one thing, so the report isolates which
// property the matcher is failing to enforce rather than which sentence is odd.
use lexicon_grammaticae::{init_patterns, Lexicon, Validator};

fn main() {
    let mut lexicon = Lexicon::new();
    lexicon.load_all();
    init_patterns(&mut lexicon);
    let v = Validator::new(&lexicon);

    // (label, should_be_valid, sentence)
    let cases: &[(&str, bool, &str)] = &[
        // A. Agreement across a coordinated VP. The second conjunct shares the
        //    3sg subject, so "change" must not be licensed.
        ("A-control ", true, "Her donkey plays my tune and changes a table."),
        ("A-BAD     ", false, "Her donkey plays my tune and change a table."),
        ("A-bare    ", false, "Her donkey change a table."),
        // B. Conjunction chain with a subjectless dangling verb.
        ("B-control ", true, "Those crocodiles eat this dinner but my eggplant stopped my story."),
        ("B-BAD     ", false, "Those crocodiles eat this dinner but started or my eggplant stopped my story."),
        ("B-BAD2    ", false, "Those scientists followed her short or my decade started this song."),
        // C. Bare adjective as a direct object (no head noun).
        ("C-control ", true, "Those scientists followed her short book."),
        ("C-BAD     ", false, "Those scientists followed her short."),
        // D. Adverb modifying an adjectival/nominal predicate of a copula.
        ("D-control ", true, "My editor is bad."),
        ("D-BAD     ", false, "My editor is gently bad."),
        ("D-control2", true, "Snow was art."),
        ("D-BAD2    ", false, "Snow was art loudly."),
    ];

    let mut wrong = 0;
    for &(label, want, s) in cases {
        let d = v.validate(s);
        let got = v.is_valid(s);
        let mark = if got == want { "  " } else { wrong += 1; "<<" };
        println!("{mark} {label} want={want:<5} got={got:<5} {s:?}");
        println!("       tags={:?}", d.tags);
        if got {
            println!("       matched={:?}", &d.matched_patterns);
        }
    }
    println!("\n{wrong} case(s) disagree with the intended verdict");
}
