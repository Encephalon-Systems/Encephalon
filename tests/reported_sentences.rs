// Sentences reported as "should be valid", and the two tagger rules behind them.
//
// The tag assertions are the load-bearing ones. Both fixes here are RESOLUTION
// fixes, and a validity-only test would pass with either tagging — the sentence
// validates for other reasons — so each rule is asserted on the tags directly,
// per the project rule for tagger changes.

use lexicon_grammaticae::lexicon::WordType;
use lexicon_grammaticae::{init_patterns, Lexicon, Validator};

fn engine() -> Lexicon {
    let mut lex = Lexicon::new();
    lex.load_all();
    init_patterns(&mut lex);
    lex
}

fn tags(v: &Validator, s: &str) -> Vec<(String, WordType)> {
    let d = v.validate(s);
    d.words.iter().cloned().zip(d.tags.iter().cloned()).collect()
}

fn tag_of(v: &Validator, s: &str, word: &str) -> WordType {
    tags(v, s)
        .into_iter()
        .find(|(w, _)| w == word)
        .unwrap_or_else(|| panic!("{word:?} not among the words of {s:?}"))
        .1
}

#[test]
fn partitive_one_resolves_as_a_determiner() {
    // RULE 0-one-of. "some of"/"each of"/"many of" all resolve Determiner, so
    // the partitive patterns fired for every quantifier except "one", which
    // arrived Adjective — "One of my mothers is named Jovetta." was rejected
    // while "Each of the boys is tall." passed.
    let lex = engine();
    let v = Validator::new(&lex);
    assert_eq!(
        tag_of(&v, "One of my mothers is named Jovetta.", "one"),
        WordType::Determiner
    );
    assert_eq!(
        tag_of(&v, "One of the dogs is brown.", "one"),
        WordType::Determiner
    );
    // CONTROL: "one" before a noun is already a determiner, and standing before
    // another numeral it must stay a Number.
    assert_eq!(tag_of(&v, "One mother is named Jovetta.", "one"), WordType::Determiner);
    assert_eq!(tag_of(&v, "He counted one hundred sheep.", "one"), WordType::Number);
}

#[test]
fn coordination_carries_proper_noun_hood_across_and() {
    // A capitalised name that is ALSO an ordinary vocabulary word ("brenda")
    // resolved NounSg, because the proper-noun promotion rules stop at "and".
    // Only the unknown name got promoted, so coordinated-name predicates never
    // matched.
    let lex = engine();
    let v = Validator::new(&lex);
    for s in [
        "Jovetta and Brenda are a same sex couple.",
        "Brenda and Jovetta are a same sex couple.",
    ] {
        assert_eq!(tag_of(&v, s, "brenda"), WordType::ProperNoun, "{s}");
        assert_eq!(tag_of(&v, s, "jovetta"), WordType::ProperNoun, "{s}");
    }

    // CONTROL: a lowercase common noun coordinated with a name must NOT be
    // dragged into ProperNoun — the rule keys on capitalisation.
    assert_eq!(
        tag_of(&v, "Jovetta and dogs are here.", "dogs"),
        WordType::NounPl
    );
}

#[test]
fn reported_sentences_all_validate() {
    let lex = engine();
    let v = Validator::new(&lex);
    let rejected: Vec<&str> = [
        // The naming passive, which had no proper-noun complement at all.
        "One mother is named Jovetta.",
        "The mother is named Jovetta.",
        "He is named Rex.",
        "One of my mothers is named Jovetta.",
        // Copular with a proper-noun predicate and a MODIFIED subject.
        "My biological mother is Jovetta.",
        // Coordinated names, and "sex" which could only ever tag as a verb.
        "Brenda and Jovetta are a same sex couple.",
        "Jovetta and Brenda are a same sex couple.",
        // Plural possessive subject.
        "My mothers' names are Jovetta and Brenda.",
        // "ape" had a thesaurus entry but no lexicon home, so it tagged Unknown
        // and, capitalised, ProperNoun.
        "Apes are primates.",
        // Controls that already worked and must not regress.
        "My mother is Jovetta.",
        "My mother is a teacher.",
        "Dogs are animals.",
        "Each of the boys is tall.",
    ]
    .into_iter()
    .filter(|s| !format!("{:?}", v.validate(s).result).starts_with("Valid"))
    .collect();

    assert!(rejected.is_empty(), "should all validate: {rejected:?}");
}

#[test]
fn sex_resolves_as_a_noun() {
    // It lived ONLY in the verb list, so "a same sex couple" tagged as two bare
    // verbs and could not parse. The verb ("to sex chicks") never occurs.
    let lex = engine();
    let v = Validator::new(&lex);
    assert_eq!(
        tag_of(&v, "Brenda and Jovetta are a same sex couple.", "sex"),
        WordType::NounSg
    );
}
