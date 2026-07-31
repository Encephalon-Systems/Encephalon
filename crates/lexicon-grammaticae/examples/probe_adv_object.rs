// Probe: ":gen" emitted "They helped well bread." — an adverb wedged between a
// verb and its direct object. English forbids that (*"John ate quickly the
// apple"); Romance languages allow it, which is why it reads as a translation
// artifact rather than nonsense.
//
// The danger is that "verb + adverb + noun-ish" is a shape shared by several
// perfectly good constructions, so each BAD case is paired with controls that
// differ in exactly one thing:
//   - an adverb premodifying an ADJECTIVE inside the object NP ("saw very big dogs")
//   - an adverb modifying a PARTICIPLE inside the object NP ("read carefully written books")
//   - no object at all, i.e. an intransitive verb ("worked well")
//   - the adverb in a legal position instead (before the verb, or after the object)
//   - a copular predicate, which is not a direct object at all
//   - HEAVY-NP SHIFT, the one case where English does allow it, with a long object.

use lexicon_grammaticae::{init_patterns, Lexicon, Validator};

fn main() {
    let mut lexicon = Lexicon::new();
    lexicon.load_all();
    init_patterns(&mut lexicon);
    let v = Validator::new(&lexicon);

    let cases: &[(&str, bool, &str)] = &[
        // A. The reported bug and its legal repairs.
        ("A-BAD     ", false, "They helped well bread."),
        ("A-fix     ", true, "They helped bread well."),
        ("A-BAD2    ", false, "The teacher read quickly the book."),
        ("A-fix2    ", true, "The teacher read the book quickly."),
        ("A-fix3    ", true, "The teacher quickly read the book."),
        ("A-BAD3    ", false, "The girl ate slowly the apple."),
        ("A-BAD4    ", false, "The boy opened loudly the door."),
        // B. Adverb premodifying an ADJECTIVE inside the object NP — legal.
        ("B-control ", true, "They saw very big dogs."),
        ("B-control2", true, "The teacher read extremely long books."),
        // C. Adverb modifying a PARTICIPLE inside the object NP — legal.
        ("C-control ", true, "They read carefully written books."),
        // D. No object (intransitive) — legal.
        ("D-control ", true, "They worked well."),
        ("D-control2", true, "The children played quietly."),
        // E. Adverb before the verb / sentence-initial — legal.
        ("E-control ", true, "They quickly read the book."),
        ("E-control2", true, "Carefully the stepmother worked."),
        // F. Copular predicate — not a direct object.
        ("F-control ", true, "The story is truly good."),
        // G. Time/frequency adverbs are freer than manner ones, and a
        //    sentence-medial one before an object is at worst marginal.
        ("G-control ", true, "They often read the book."),
    ];

    let mut wrong = 0;
    for &(label, want, s) in cases {
        let d = v.validate(s);
        let got = v.is_valid(s);
        let mark = if got == want {
            "  "
        } else {
            wrong += 1;
            "<<"
        };
        println!("{mark} {label} want={want:<5} got={got:<5} {s:?}");
        println!("       tags={:?}", d.tags);
    }
    println!("\n{wrong} case(s) disagree with the intended verdict");
}
