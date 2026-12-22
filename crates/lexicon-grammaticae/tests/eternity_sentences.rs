// Sentences the Eternity Edition's port of Lexi's plan machinery found the
// engine refusing or mis-reading (2026-12-22): ordinary English that Sermo
// proposes and the plans write. Tag assertions carry the resolver and lexicon
// fixes, since a validity test alone passes under either tagging; the
// verdict tests carry the new frames and fallbacks. The negatives are in
// negative_corpus.rs.

use lexicon_grammaticae::lexicon::WordType;
use lexicon_grammaticae::{init_patterns, Lexicon, ValidationResult, Validator};

fn engine() -> Lexicon {
    let mut lex = Lexicon::new();
    lex.load_all();
    init_patterns(&mut lex);
    lex
}

fn tag_of(v: &Validator, s: &str, word: &str) -> WordType {
    let d = v.validate(s);
    d.words
        .iter()
        .zip(&d.tags)
        .find(|(w, _)| *w == word)
        .unwrap_or_else(|| panic!("{word:?} not among the words of {s:?}"))
        .1
        .clone()
}

#[test]
fn the_lexicon_fixes() {
    let lex = engine();
    let v = Validator::new(&lex);
    // imogen was a bulk-import common noun; a name is a name.
    assert_eq!(tag_of(&v, "Nice to meet you, Imogen.", "imogen"), WordType::ProperNoun);
    // yoga was in the polluted verb list ("practice yoga" read as two verbs).
    assert_eq!(tag_of(&v, "How often do you practice yoga?", "yoga"), WordType::NounSg);
    // favourite/favorite had no adjective reading.
    assert_eq!(tag_of(&v, "Gardening is my favourite hobby.", "favourite"), WordType::Adjective);
    assert_eq!(tag_of(&v, "My favorite food is pizza.", "favorite"), WordType::Adjective);
    // CONTROL: the noun reading stays.
    assert_eq!(tag_of(&v, "It is my favourite.", "favourite"), WordType::NounSg);
}

#[test]
fn the_resolver_fixes() {
    let lex = engine();
    let v = Validator::new(&lex);
    // 0-advverb: an adverb between the subject and the verb.
    assert_eq!(tag_of(&v, "I really love rowing.", "love"), WordType::VerbPl);
    assert_eq!(tag_of(&v, "He really loves rowing.", "loves"), WordType::VerbSg);
    // 0-mention keeps a pronoun the subject.
    assert_eq!(tag_of(&v, "What do you mean?", "you"), WordType::PronounSubj);
    assert_eq!(tag_of(&v, "What does happy mean?", "happy"), WordType::NounSg);
    // 0-like: stranded after a be-form, the verb after a do-form.
    assert_eq!(tag_of(&v, "What was it like?", "like"), WordType::Preposition);
    assert_eq!(tag_of(&v, "What was the party like?", "like"), WordType::Preposition);
    assert_eq!(tag_of(&v, "What do you like?", "like"), WordType::VerbPl);
    // 0-linkthat: the pair, not one of them.
    assert_eq!(tag_of(&v, "That sounds fun.", "that"), WordType::PronounSubj);
    assert_eq!(tag_of(&v, "That sounds fun.", "sounds"), WordType::VerbSg);
    assert_eq!(tag_of(&v, "The sounds were loud.", "sounds"), WordType::NounPl);
}

#[test]
fn the_sentences_validate() {
    let lex = engine();
    let v = Validator::new(&lex);
    let rejected: Vec<&str> = [
        "Nice to meet you, Imogen.",
        "How often do you practice yoga?",
        "What do you mean?",
        "What was it like?",
        "I really love rowing.",
        "That sounds fun.",
        // An interjection or discourse word, then a sentence of its own.
        "Oh, cool.",
        "Oh, how was it?",
        "Well, how was it?",
        "Oh, what's it about?",
        "Wow, that sounds fun.",
        // The wh-word as the infinitive's object.
        "What do you like to cook?",
        "Where did she want to go?",
        // The greeting question, and a wh-subject progressive with a particle.
        "What's up?",
        "What is going on?",
        "Who is coming in?",
        // A clause after sure/glad/afraid without its "that".
        "I'm sure you'll have a great time.",
        "I am glad you came.",
        // The perfect idiom, and a causative with a to-infinitive.
        "What have you been up to lately?",
        "What has she been up to?",
        "What made you decide to go sailing?",
        "What made you decide to go?",
    ]
    .into_iter()
    .filter(|s| !matches!(v.validate(s).result, ValidationResult::Valid))
    .collect();
    assert!(rejected.is_empty(), "should all validate: {rejected:?}");
}
