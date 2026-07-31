// Probe: which semantic DIMENSIONS is the sense stage still silent on?
//
// The three existing argument positions (subject animacy / direct object /
// adjective) plus the PP tier are reportedly saturated. This probe tests the
// argument positions they do NOT cover, each paired with a control that should
// stay unflagged, so a candidate dimension is measured before it is built.
//
// `want_flag` = my judgement that the sentence is semantically incoherent and a
// precision-first checker could safely say so.

use lexicon_grammaticae::{init_patterns, Lexicon, Validator};

struct Case {
    sentence: &'static str,
    want_flag: bool,
    dimension: &'static str,
}

const CASES: &[Case] = &[
    // ---- dative / recipient: the indirect object of a ditransitive must be
    // an animate receiver. Nothing in OBJECT_SELECTION looks at slot 2.
    Case { sentence: "He gave the rock a book.", want_flag: true, dimension: "recipient" },
    Case { sentence: "He gave the girl a book.", want_flag: false, dimension: "recipient" },
    Case { sentence: "She told the table a story.", want_flag: true, dimension: "recipient" },
    Case { sentence: "She told the boy a story.", want_flag: false, dimension: "recipient" },
    Case { sentence: "They sent the chair a letter.", want_flag: true, dimension: "recipient" },
    Case { sentence: "They sent the company a letter.", want_flag: false, dimension: "recipient" },
    Case { sentence: "He handed the shovel a plate.", want_flag: true, dimension: "recipient" },
    Case { sentence: "He handed the doctor a plate.", want_flag: false, dimension: "recipient" },
    // to-dative: the same role, expressed as a PP.
    Case { sentence: "He gave a book to the rock.", want_flag: true, dimension: "recipient-pp" },
    Case { sentence: "He gave a book to the girl.", want_flag: false, dimension: "recipient-pp" },
    // ---- DIMENSIONS DELIBERATELY NOT BUILT. `want_flag: false` records the
    // decision, so the probe stays green and the reasoning stays visible;
    // flipping one to true is how you re-open the question.
    //
    // Predicate nominal ("X is a Y" with disjoint concrete fields): identity
    // statements are the most metaphor-prone construction in English — "the man
    // is a machine", "my brother is an angel", "the city is a jungle" are all
    // ordinary. Catching "the dog is a chair" is not worth that exposure.
    Case { sentence: "The dog is a chair.", want_flag: false, dimension: "declined:pred-nominal" },
    Case { sentence: "The man is a machine.", want_flag: false, dimension: "declined:pred-nominal" },
    // Locative: "in" is far too polysemous for a precision-first check (in the
    // book / in trouble / in the morning / in a hurry).
    Case { sentence: "The fish swims in the desk.", want_flag: false, dimension: "declined:locative" },
    Case { sentence: "The fish swims in the river.", want_flag: false, dimension: "declined:locative" },
    // Body-part possession would need possessive-pronoun antecedent resolution,
    // which the tagger does not give us.
    Case { sentence: "The car broke its arm.", want_flag: false, dimension: "declined:body-part" },
    Case { sentence: "The boy broke his arm.", want_flag: false, dimension: "declined:body-part" },
    // ---- message wart: plural objects get "a 'knives'".
    Case { sentence: "He ate the knives.", want_flag: true, dimension: "plural-article" },
    // ---- PRECISION traps a recipient tier would have to survive. The dative's
    // first NP is not always a receiver: light-verb datives take an inanimate
    // ("give the door a push"), possessor-datives take an artifact ("give the
    // car a new engine"), and organization names are metonymic buildings.
    Case { sentence: "He gave the door a push.", want_flag: false, dimension: "trap-lightverb" },
    Case { sentence: "They gave the car a new engine.", want_flag: false, dimension: "trap-possessor" },
    Case { sentence: "She paid the museum a visit.", want_flag: false, dimension: "trap-lightverb" },
    Case { sentence: "He wrote the school a letter.", want_flag: false, dimension: "trap-metonymy" },
    Case { sentence: "She taught the dog a trick.", want_flag: false, dimension: "trap-animal" },
    // Suspected PRE-EXISTING false alarm: "read" restricts its object to Text,
    // but in a ditransitive the first NP is the recipient, not the thing read.
    Case { sentence: "She read the child a story.", want_flag: false, dimension: "trap-read-dative" },
    Case { sentence: "He wrote the girl a poem.", want_flag: false, dimension: "trap-write-dative" },
];

fn main() {
    let mut lexicon = Lexicon::new();
    lexicon.load_all();
    init_patterns(&mut lexicon);
    let v = Validator::new(&lexicon);

    let mut hits = 0;
    let mut misses = 0;
    let mut false_alarms = 0;
    let mut ungrammatical = 0;

    for c in CASES {
        let d = v.validate(c.sentence);
        let grammatical = format!("{:?}", d.result).starts_with("Valid");
        let (mark, verdict) = match &d.sense {
            _ if !grammatical => {
                ungrammatical += 1;
                ("GRAMMAR-REJECT".to_string(), "  (sense never runs)".to_string())
            }
            None => ("no opinion".to_string(), String::new()),
            Some(s) if s.plausible => ("plausible".to_string(), String::new()),
            Some(s) => ("FLAGGED".to_string(), format!("  {:?}", s.violations)),
        };
        if grammatical {
            let flagged = matches!(&d.sense, Some(s) if !s.plausible);
            match (c.want_flag, flagged) {
                (true, true) => hits += 1,
                (true, false) => misses += 1,
                (false, true) => false_alarms += 1,
                (false, false) => {}
            }
        }
        println!("[{:<14}] {:<22} {}{}", mark, c.dimension, c.sentence, verdict);
    }

    println!(
        "\nhits {hits} | MISSES {misses} | FALSE ALARMS {false_alarms} | grammar-rejected {ungrammatical}"
    );
}
