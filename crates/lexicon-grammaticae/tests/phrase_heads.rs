// Tagger fixes from the 2026-12-22 corpus triage. Each test asserts TAGS (most
// of these sentences validate under either tagging), and each case is paired
// with a CONTROL the rule must leave alone.

use lexicon_grammaticae::{resolve_like_validator, Lexicon, WordType};

thread_local! {
    // Lexicon is not Sync (its pattern index is a RefCell): one per test thread.
    static LEX: &'static Lexicon = Box::leak(Box::new({
        let mut l = Lexicon::new();
        l.load_all();
        l
    }));
}

fn lex() -> &'static Lexicon {
    LEX.with(|l| *l)
}

/// The tag of the `nth` occurrence (0-based) of `word` in `sentence`.
fn tag(sentence: &str, word: &str, nth: usize) -> WordType {
    let (words, tags) = resolve_like_validator(lex(), sentence);
    let i = words
        .iter()
        .enumerate()
        .filter(|(_, w)| *w == word)
        .nth(nth)
        .unwrap_or_else(|| panic!("'{word}' not in {words:?}"))
        .0;
    tags[i].clone()
}

fn is_verb(t: &WordType) -> bool {
    matches!(t, WordType::VerbSg | WordType::VerbPl | WordType::VerbBase | WordType::VerbPast)
}

#[test]
fn that_before_a_plural_or_a_name_opens_a_clause() {
    // 0c-comp (fails with it removed). A determiner "that" is singular, so this is a clause.
    assert_eq!(tag("Its critics argue that young children are already tired.", "that", 0), WordType::Conjunction);
    assert_eq!(tag("The town council argued that Millbrook would wither.", "that", 0), WordType::Conjunction);
    // Control: no finite verb follows, so the determiner stays.
    assert_eq!(tag("I remember that Monday.", "that", 0), WordType::Determiner);
}

#[test]
fn that_before_an_adjective_and_a_noun_is_a_determiner() {
    // 0c-det.
    assert_eq!(tag("I like that red car.", "that", 0), WordType::Determiner);
    assert_eq!(tag("We slept in that old barn.", "that", 0), WordType::Determiner);
    // Controls: no noun follows, so it stays a pronoun; and a plural with
    // its own verb is a clause (0c-comp).
    assert_ne!(tag("I know that.", "that", 0), WordType::Determiner);
    assert_eq!(tag("He said that old men sleep late.", "that", 0), WordType::Conjunction);
}

#[test]
fn all_that_and_a_noun() {
    // 0c-all.
    assert_eq!(tag("It makes a change after all that rain.", "rain", 0), WordType::NounSg);
    assert_eq!(tag("It makes a change after all that rain.", "that", 0), WordType::Determiner);
    // Control: a real relative clause keeps its verb.
    assert_eq!(tag("All that glitters is not gold.", "glitters", 0), WordType::VerbSg);
}

#[test]
fn a_3sg_subject_reads_a_base_equals_past_verb_as_past_across_an_adverb() {
    // base=past rule, now on VerbBase as well as VerbPl.
    assert_eq!(tag("It was the day it first let him scratch its ears.", "let", 0), WordType::VerbPast);
    assert_eq!(tag("He always let me win.", "let", 0), WordType::VerbPast);
    // Control: a modal selects the base.
    assert_ne!(tag("He can read the letter.", "read", 0), WordType::VerbPast);
}

#[test]
fn adverbs_are_not_plural_nouns() {
    // ADVERB_NOT_PLURAL: "always" was the generated plural of `alway`.
    for w in ["always", "sometimes", "overseas", "upstairs"] {
        assert!(!lex().has_type(w, &WordType::NounPl), "{w}");
    }
    // Control: a real noun of that shape keeps its reading.
    assert!(lex().has_type("whereabouts", &WordType::NounPl));
}

#[test]
fn a_phrase_head_after_an_article_is_a_noun() {
    // L1.
    assert_eq!(tag("Do not touch the stove.", "stove", 0), WordType::NounSg);
    assert_eq!(tag("He saw its supports.", "supports", 0), WordType::NounPl);
    // Control: a participle before a noun stays a modifier.
    assert!(!matches!(tag("The injured man waited.", "injured", 0), WordType::NounSg | WordType::NounPl));
}

#[test]
fn a_phrase_head_after_a_preposition_is_a_noun() {
    // Settled before the phrase-head pass; guarded here.
    assert_eq!(tag("Look for a stream of bubbles.", "bubbles", 0), WordType::NounPl);
    // Control: "to" precedes the infinitive, not a head.
    assert!(is_verb(&tag("I want to run.", "run", 0)));
}

#[test]
fn do_not_takes_a_bare_verb_and_its_object() {
    // L3.
    assert_eq!(tag("Don't throw water on it.", "throw", 0), WordType::VerbBase);
    assert_eq!(tag("Don't throw water on it.", "water", 0), WordType::NounSg);
    // Control: the copula keeps its tag.
    assert_eq!(tag("Do not be careless.", "be", 0), WordType::VerbBe);
    // Control: "let" takes a bare verb, which stays a verb.
    assert!(is_verb(&tag("Do not let go.", "go", 0)));
}

#[test]
fn a_singular_subject_at_a_clause_start_takes_the_s_form_as_its_verb() {
    // L4.
    assert_eq!(tag("Water the plant before you start, so the soil holds together.", "holds", 0), WordType::VerbSg);
    assert_eq!(tag("If the oil catches fire, run.", "catches", 0), WordType::VerbSg);
    // Control: a compound followed by its own verb stays a noun.
    assert_eq!(tag("The bus stops are far away.", "stops", 0), WordType::NounPl);
}

#[test]
fn common_nouns_known_only_as_verbs_have_noun_readings() {
    // homograph_nouns.rs, fourth sweep.
    for w in ["hole", "support", "summer", "project", "corner", "station", "habit", "crack", "bubble"] {
        assert!(lex().has_type(w, &WordType::NounSg), "{w}");
    }
    // Control: adjectives and function words dropped in review stay without one.
    for w in ["own", "while", "must"] {
        assert!(!lex().has_type(w, &WordType::NounSg), "{w}");
    }
}

#[test]
fn a_material_that_ends_its_phrase_is_a_noun() {
    // Materials were listed only as adjectives (2026-12-23: Lexi could not say
    // "A bear is a large heavy mammal with thick fur and a short tail.").
    assert_eq!(tag("A bear is a large heavy mammal with thick fur and a short tail.", "fur", 0), WordType::NounSg);
    assert_eq!(tag("The coat has leather.", "leather", 0), WordType::NounSg);
    assert_eq!(tag("She bought silk and cotton.", "silk", 0), WordType::NounSg);
    // Controls: a modifier before a noun, and a predicate after the copula.
    assert_eq!(tag("She wore a leather coat.", "leather", 0), WordType::Adjective);
    assert_eq!(tag("The ring is gold.", "gold", 0), WordType::Adjective);
}

// Found by Intellectus's teacher (2026-12-25): the engine refused plain
// passives and plural present-tense clauses that the teacher wanted to use.
#[test]
fn a_participle_after_be_is_the_participle() {
    assert_eq!(tag("The axe was lent by the baker.", "lent", 0), WordType::VerbPast);
    assert_eq!(tag("The book was read by the baker.", "read", 0), WordType::VerbPast);
    assert_eq!(tag("The book is read every day.", "read", 0), WordType::VerbPast);
    // Control: a base verb that is no participle is not touched.
    assert_ne!(tag("Will you read the book?", "read", 0), WordType::VerbPast);
}

#[test]
fn an_adjective_verb_between_a_plural_subject_and_a_determiner_is_the_verb() {
    assert_eq!(tag("The bakers clean the barns.", "clean", 0), WordType::VerbPl);
    assert_eq!(tag("The bakers empty the bags.", "empty", 0), WordType::VerbPl);
    assert_eq!(tag("The bakers open the doors.", "open", 0), WordType::VerbPl);
    // Controls: an adjective before its noun, and after a finite verb.
    assert_eq!(tag("The clean barns are red.", "clean", 0), WordType::Adjective);
    assert_eq!(tag("They kept the rooms clean.", "clean", 0), WordType::Adjective);
}
