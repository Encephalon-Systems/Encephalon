// lexicon/verbs/irregular.rs - Irregular verb table

use super::super::{Lexicon, WordType};

pub fn load_irregular_verbs(lexicon: &mut Lexicon) {
    let irregulars: Vec<(&str, &str, &str)> = vec![
        // ("base", "third_person_sg", "past")
        // Omit "be" entirely — its forms (is/am/are/was/were/been/being)
        // are already loaded as Auxiliary in core.rs and must not be overwritten.
        ("do",    "does",   "did"),
        ("have",  "has",    "had"),
        ("go",    "goes",   "went"),
        ("see",   "sees",   "saw"),
        ("run",   "runs",   "ran"),
        ("eat",   "eats",   "ate"),
        ("drink", "drinks", "drank"),
        ("buy",   "buys",   "bought"),
        ("bring", "brings", "brought"),
        ("begin", "begins", "began"),
        ("come",  "comes",  "came"),
        ("give",  "gives",  "gave"),
        ("take",  "takes",  "took"),
        ("get",   "gets",   "got"),
        ("make",  "makes",  "made"),
        ("say",   "says",   "said"),
        ("think", "thinks", "thought"),
        ("know",  "knows",  "knew"),
        ("sing",  "sings",  "sang"),
        ("fly",   "flies",  "flew"),
        ("swim",  "swims",  "swam"),
    ];

    for (base, third, past) in irregulars {
        lexicon.add_word(base,  WordType::VerbBase);
        lexicon.add_word(base,  WordType::VerbPl);
        lexicon.add_word(third, WordType::VerbSg);
        lexicon.add_word(past,  WordType::VerbPast);
    }
}