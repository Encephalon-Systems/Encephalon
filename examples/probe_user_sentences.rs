// Sentences a user reported as "should be valid", with their tags.
//
// Kept as a standing list so each reported rejection is measured rather than
// argued about, and so a later engine change can't silently un-fix one. Prints
// the resolved tags for every rejected sentence, because in this engine a
// "missing pattern" is usually a mis-tagged word wearing a hat.

use lexicon_grammaticae::{init_patterns, Lexicon, Validator};

/// (sentence, note) — every one of these is ordinary English and must validate.
const SHOULD_BE_VALID: &[(&str, &str)] = &[
    ("One mother is named Jovetta.", "numeral determiner subject"),
    ("One of my mothers is named Jovetta.", "partitive one-of subject"),
    ("Brenda and Jovetta are a same sex couple.", "coordinated proper subject"),
    ("Apes are primates.", "bare plural generic"),
    ("My mothers' names are Jovetta and Brenda.", "plural possessive + coordinated names"),
    ("Jovetta and Brenda are a same sex couple.", "coordinated names as subject"),
    ("My biological mother is Jovetta.", "modified subject NP + proper predicate"),
    // Reported later, from ordinary prose rather than family facts.
    ("I thought I could take it all.", "that-less complement + modal + quantifier"),
    ("Let me get you that dose.", "let-imperative + ditransitive"),
    ("And it will drive you insane.", "leading conj + object complement adj"),
    ("Then it made me realize.", "causative make + bare infinitive"),
    // Controls that already worked — they must not regress.
    ("The mother is named Jovetta.", "control: determiner subject"),
    ("Brenda and Jovetta are a couple.", "control: no compound modifier"),
    ("Dogs are animals.", "control: bare plural generic"),
    ("My mother is Jovetta.", "control: unmodified subject"),
    ("My mother is a teacher.", "control: common-noun predicate"),
];

fn main() {
    let mut lexicon = Lexicon::new();
    lexicon.load_all();
    init_patterns(&mut lexicon);
    let v = Validator::new(&lexicon);

    let mut bad = 0;
    for (s, note) in SHOULD_BE_VALID {
        let d = v.validate(s);
        let ok = matches!(format!("{:?}", d.result).as_str(), "Valid" | "Warning");
        if ok {
            println!("  ok      {s}");
        } else {
            bad += 1;
            println!("  REJECT  {s}   [{note}]");
            let tags: Vec<String> = d
                .words
                .iter()
                .zip(d.tags.iter())
                .map(|(w, t)| format!("{w}/{t:?}"))
                .collect();
            println!("          {}", tags.join(" "));
        }
    }
    println!("\n{bad} of {} rejected", SHOULD_BE_VALID.len());
}
