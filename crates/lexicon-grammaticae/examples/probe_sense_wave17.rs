// Does the sense stage still work on the constructions wave 17 added?
//
// A pattern wave changes WHICH sentences reach the semantic checker. Shapes it
// never saw before — possessive and partitive subjects, passives as main
// predicates, object complements — can silently break the checker's idea of
// what the subject is, in either direction: a missed flag, or worse, a flag
// pinned on the wrong word. Each case below pairs the construction with a
// control that isolates it.

use lexicon_grammaticae::{init_patterns, Lexicon, Validator};

struct Case {
    sentence: &'static str,
    want_flag: bool,
    note: &'static str,
}

const CASES: &[Case] = &[
    // Possessive subject: the HEAD is the last noun, not the possessor.
    Case { sentence: "My mother's rock sleeps.", want_flag: true, note: "head is the rock" },
    Case { sentence: "My mother's dog sleeps.", want_flag: false, note: "head is the dog" },
    // The possessor must NOT be taken as the subject.
    Case { sentence: "The rock's owner sleeps.", want_flag: false, note: "owner sleeps, not the rock" },
    // Partitive subject.
    Case { sentence: "One of the rocks sleeps.", want_flag: true, note: "partitive head" },
    Case { sentence: "One of the boys sleeps.", want_flag: false, note: "partitive control" },
    // Passive as a main predicate — the surface subject is the patient, so the
    // checker must stay quiet rather than judge it as an agent.
    Case { sentence: "The story was told.", want_flag: false, note: "passive patient" },
    Case { sentence: "The rock was seen.", want_flag: false, note: "passive patient" },
    // Proper-noun subject: unknown animacy, so no opinion either way.
    Case { sentence: "Jovetta sleeps.", want_flag: false, note: "proper noun subject" },
    // Object complement adjective, the shape colloquial_frames added.
    Case { sentence: "It made the boy happy.", want_flag: false, note: "object complement" },
    // Appositive subject.
    Case { sentence: "My mother Jovetta sleeps.", want_flag: false, note: "appositive" },
    // Coordinated proper subject.
    Case { sentence: "Jovetta and Brenda sleep.", want_flag: false, note: "coordinated names" },
];

fn main() {
    let mut lexicon = Lexicon::new();
    lexicon.load_all();
    init_patterns(&mut lexicon);
    let v = Validator::new(&lexicon);

    let (mut hits, mut misses, mut false_alarms, mut ungrammatical) = (0, 0, 0, 0);
    for c in CASES {
        let d = v.validate(c.sentence);
        if !format!("{:?}", d.result).starts_with("Valid") {
            ungrammatical += 1;
            println!("  [GRAMMAR-REJECT] {}   ({})", c.sentence, c.note);
            continue;
        }
        let flagged = matches!(&d.sense, Some(s) if !s.plausible);
        let detail = match &d.sense {
            Some(s) if !s.plausible => format!("  {:?}", s.violations),
            Some(_) => String::new(),
            None => String::new(),
        };
        let tag = match (c.want_flag, flagged) {
            (true, true) => { hits += 1; "hit        " }
            (true, false) => { misses += 1; "MISS       " }
            (false, true) => { false_alarms += 1; "FALSE ALARM" }
            (false, false) => "ok         ",
        };
        println!("  [{tag}] {}   ({}){detail}", c.sentence, c.note);
    }
    println!(
        "\nhits {hits} | MISSES {misses} | FALSE ALARMS {false_alarms} | grammar-rejected {ungrammatical}"
    );
}
