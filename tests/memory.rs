// Tests for src/memory/ — long-term facts that survive a restart.
//
// The whole point of this module is durability across processes, so the tests
// round-trip through a REAL file rather than asserting on an in-process struct:
// an in-memory-only test would pass even if save/load were broken, which is the
// one failure that matters here.

use std::fs;
use std::path::PathBuf;

use lexicon_grammaticae::memory::{load, save, Fact, Learned, LongTermMemory, Relation};

/// A unique scratch path per test, so tests can run in parallel.
fn scratch(name: &str) -> PathBuf {
    let mut p = std::env::temp_dir();
    p.push(format!("lexi_memory_test_{name}_{}.tsv", std::process::id()));
    let _ = fs::remove_file(&p);
    p
}

#[test]
fn facts_survive_a_save_and_reload() {
    let path = scratch("roundtrip");
    let mut m = LongTermMemory::new();
    m.remember(Fact::new("joey", Relation::HasName, "Joey"));
    m.remember(Fact::new("dog", Relation::IsA, "animal"));
    m.remember(Fact::new("coffee", Relation::HasProperty, "bitter"));
    assert_eq!(m.len(), 3);
    assert!(m.is_dirty());

    save(&m, &path).expect("save");

    // A brand-new store, as if the process had restarted.
    let reloaded = load(&path).expect("load");
    assert_eq!(reloaded.len(), 3);
    assert!(!reloaded.is_dirty(), "a freshly loaded store is not dirty");
    assert_eq!(
        reloaded.recall_one("dog", &Relation::IsA).map(|f| f.object.clone()),
        Some("animal".to_string())
    );
    let _ = fs::remove_file(&path);
}

#[test]
fn a_missing_file_is_an_empty_memory_not_an_error() {
    let path = scratch("missing");
    let m = load(&path).expect("missing file must not error");
    assert!(m.is_empty());
}

#[test]
fn duplicates_are_ignored_and_functional_relations_replace() {
    let mut m = LongTermMemory::new();
    assert_eq!(m.remember(Fact::new("dog", Relation::IsA, "animal")), Learned::Stored);
    assert_eq!(
        m.remember(Fact::new("dog", Relation::IsA, "animal")),
        Learned::AlreadyKnown,
        "the same fact twice must not accumulate"
    );
    assert_eq!(m.len(), 1);

    // Non-functional relations legitimately accumulate: a dog can be several
    // kinds of thing at once.
    m.remember(Fact::new("dog", Relation::IsA, "pet"));
    assert_eq!(m.recall_relation("dog", &Relation::IsA).len(), 2);

    // A functional relation holds one value, and hands back the old one.
    m.remember(Fact::new("user", Relation::HasName, "joey"));
    let outcome = m.remember(Fact::new("user", Relation::HasName, "sam"));
    match outcome {
        Learned::Updated(old) => assert_eq!(old.object, "joey"),
        other => panic!("expected an update, got {other:?}"),
    }
    assert_eq!(m.recall_relation("user", &Relation::HasName).len(), 1);
    assert_eq!(
        m.recall_one("user", &Relation::HasName).unwrap().object,
        "sam"
    );
}

#[test]
fn conflicts_are_reported_only_for_functional_relations() {
    let mut m = LongTermMemory::new();
    m.remember(Fact::new("user", Relation::HasName, "joey"));
    m.remember(Fact::new("dog", Relation::IsA, "animal"));

    // Same functional relation, different value → a conflict worth mentioning.
    let clash = Fact::new("user", Relation::HasName, "sam");
    assert_eq!(m.conflict(&clash).map(|f| f.object.clone()), Some("joey".into()));

    // Accumulating relations never conflict.
    assert!(m.conflict(&Fact::new("dog", Relation::IsA, "pet")).is_none());
    // Nor does re-asserting the same value.
    assert!(m.conflict(&Fact::new("user", Relation::HasName, "joey")).is_none());
}

#[test]
fn recall_and_forget_work_by_subject() {
    let mut m = LongTermMemory::new();
    m.remember(Fact::new("Coffee", Relation::HasProperty, "Bitter"));
    m.remember(Fact::new("coffee", Relation::IsA, "drink"));
    m.remember(Fact::new("tea", Relation::IsA, "drink"));

    // Subjects and objects are normalised, so casing cannot split a subject.
    assert_eq!(m.recall("coffee").len(), 2);
    assert_eq!(m.recall("COFFEE").len(), 2);

    // Reverse lookup finds everything pointing at an object.
    assert_eq!(m.recall_by_object("drink").len(), 2);

    assert_eq!(m.forget("coffee"), 2);
    assert!(m.recall("coffee").is_empty());
    assert_eq!(m.recall("tea").len(), 1, "forgetting is scoped to its subject");
}

#[test]
fn a_damaged_line_is_skipped_rather_than_losing_the_file() {
    let path = scratch("damaged");
    let mut m = LongTermMemory::new();
    m.remember(Fact::new("dog", Relation::IsA, "animal"));
    m.remember(Fact::new("cat", Relation::IsA, "animal"));
    save(&m, &path).expect("save");

    // Simulate a truncated write: append a half-line and corrupt a field.
    let mut text = fs::read_to_string(&path).unwrap();
    text.push_str("| cat | is_a |\n");                          // too few columns
    text.push_str("| bird | is_a | animal | NOT_A_NUM | 1 |\n"); // bad confidence
    fs::write(&path, text).unwrap();

    let reloaded = load(&path).expect("damage must not be fatal");
    assert_eq!(reloaded.len(), 2, "good facts survive, bad lines are dropped");
    let _ = fs::remove_file(&path);
}

#[test]
fn tabs_and_newlines_round_trip_through_the_line_format() {
    let path = scratch("escaping");
    let mut m = LongTermMemory::new();
    // A free-form relation and an object containing the field separator itself
    // — a literal pipe, which would otherwise split the row into extra columns.
    m.remember(Fact::new(
        "note",
        Relation::Other("said | that".into()),
        "a line\nbreak",
    ));
    save(&m, &path).expect("save");

    let reloaded = load(&path).expect("load");
    assert_eq!(reloaded.len(), 1, "an embedded pipe must not split the record");
    let f = &reloaded.facts()[0];
    assert_eq!(f.object, "a line\nbreak");
    assert_eq!(f.relation, Relation::Other("said | that".into()));
    let _ = fs::remove_file(&path);
}

/// A v1 store was tab-separated. Those rows must still load, or upgrading the
/// format would silently discard everything a user had already taught.
#[test]
fn a_legacy_tab_separated_store_is_still_read_and_upgraded() {
    let path = scratch("legacy");
    fs::write(
        &path,
        "# lexi-memory v1\ngizmo\tis_a\tdog\t1.000\t1785262603\ncoffee\thas_property\tbitter\t1.000\t1785262604\n",
    )
    .unwrap();

    let m = load(&path).expect("legacy store must load");
    assert_eq!(m.len(), 2, "v1 rows must survive the format change");
    assert_eq!(m.recall_one("gizmo", &Relation::IsA).unwrap().object, "dog");

    // Saving rewrites it as Markdown, and it round-trips from there.
    save(&m, &path).expect("save");
    let text = fs::read_to_string(&path).unwrap();
    assert!(text.contains("| gizmo | is_a | dog |"), "should be a table now:\n{text}");
    assert_eq!(load(&path).unwrap().len(), 2);
    let _ = fs::remove_file(&path);
}

/// The saved file must be valid, readable Markdown — that is the whole reason
/// for the format — not merely parseable by us.
#[test]
fn the_store_is_a_renderable_markdown_table() {
    let path = scratch("markdown");
    let mut m = LongTermMemory::new();
    m.remember(Fact::new("gizmo", Relation::IsA, "dog"));
    save(&m, &path).expect("save");

    let text = fs::read_to_string(&path).unwrap();
    assert!(text.starts_with("# "), "needs a heading:\n{text}");
    assert!(text.contains("| Subject | Relation | Object |"), "needs a header row:\n{text}");
    assert!(text.contains("| --- |"), "needs the separator row that makes it a table:\n{text}");
    // Header and separator must not be mistaken for facts.
    assert_eq!(load(&path).unwrap().len(), 1);
    let _ = fs::remove_file(&path);
}

#[test]
fn facts_read_back_as_sentences() {
    let f = Fact::new("dog", Relation::IsA, "animal");
    assert_eq!(f.to_sentence(), "dog is a animal");
    let g = Fact::new("coffee", Relation::HasProperty, "bitter");
    assert_eq!(g.to_sentence(), "coffee is bitter");
}

// ---- the conversational face of the store -------------------------------

use lexicon_grammaticae::answer::{reply_with_memory, Context};
use lexicon_grammaticae::{init_patterns, Lexicon, Validator};

fn engine() -> Lexicon {
    let mut lex = Lexicon::new();
    lex.load_all();
    init_patterns(&mut lex);
    lex
}

#[test]
fn lexi_learns_recalls_and_forgets_across_a_conversation() {
    let lex = engine();
    let v = Validator::new(&lex);
    let mut ctx = Context::new();
    let mut mem = LongTermMemory::new();

    let mut say = |ctx: &mut Context, mem: &mut LongTermMemory, s: &str| {
        reply_with_memory(ctx, mem, &lex, &v, s).to_lowercase()
    };

    assert!(say(&mut ctx, &mut mem, "Remember that a dog is an animal.").contains("noted"));
    assert_eq!(mem.len(), 1);

    let known = say(&mut ctx, &mut mem, "What do you know about a dog?");
    assert!(known.contains("animal"), "should recall the stored fact: {known}");

    // Re-teaching the same fact must not accumulate.
    assert!(say(&mut ctx, &mut mem, "Remember that a dog is an animal.").contains("already"));
    assert_eq!(mem.len(), 1);

    // Name handling, including a visible correction rather than a silent one.
    say(&mut ctx, &mut mem, "My name is Joey.");
    assert!(say(&mut ctx, &mut mem, "What is my name?").contains("joey"));
    let corrected = say(&mut ctx, &mut mem, "My name is Sam.");
    assert!(corrected.contains("joey"), "a correction should surface the old value: {corrected}");
    assert!(say(&mut ctx, &mut mem, "What is my name?").contains("sam"));

    let gone = say(&mut ctx, &mut mem, "Forget about a dog.");
    assert!(gone.contains("forgotten"), "{gone}");
    assert!(say(&mut ctx, &mut mem, "What do you know about a dog?").contains("don't know"));
}

#[test]
fn ordinary_conversation_is_not_captured_as_memory() {
    let lex = engine();
    let v = Validator::new(&lex);
    let mut ctx = Context::new();
    let mut mem = LongTermMemory::new();

    // No explicit cue → the normal pipeline answers and nothing is stored.
    // Silently harvesting every statement would make the store unpredictable.
    for s in ["The dog is an animal.", "Hello!", "What is a volcano?"] {
        let _ = reply_with_memory(&mut ctx, &mut mem, &lex, &v, s);
    }
    assert!(mem.is_empty(), "nothing should be stored without an explicit cue: {:?}", mem.facts());
}

/// "<X>'s name is <Y>" must become a fact ABOUT X, and be askable back.
///
/// The generic " is " form fired first and stored the whole possessive phrase
/// as the subject — "my mother's name" has_property "jovetta" — which is both
/// the wrong shape and unreachable, since nobody asks about "my mother's name"
/// as an entity. It could be taught and never recalled.
#[test]
fn possessive_names_are_taught_about_the_person_and_can_be_asked_back() {
    let lex = engine();
    let v = Validator::new(&lex);
    let mut ctx = Context::new();
    let mut mem = LongTermMemory::new();
    let mut say = |ctx: &mut Context, mem: &mut LongTermMemory, s: &str| {
        reply_with_memory(ctx, mem, &lex, &v, s)
    };

    say(&mut ctx, &mut mem, "Remember that my mother's name is Jovetta.");

    // The fact is about the PERSON, under HasName — not the phrase.
    let f = mem
        .recall_one("my mother", &Relation::HasName)
        .expect("should be filed under the possessor");
    assert_eq!(f.object, "Jovetta", "a name keeps its capitalisation");
    assert!(mem.recall("my mother's name").is_empty(), "not the whole phrase");

    // ...and it can be asked back.
    let answer = say(&mut ctx, &mut mem, "What is my mother's name?");
    assert!(answer.contains("Jovetta"), "{answer}");

    // A possessor we know nothing about says so.
    let unknown = say(&mut ctx, &mut mem, "What is my father's name?");
    assert!(unknown.to_lowercase().contains("don't know"), "{unknown}");

    // The plain "my name is X" route keeps its capitalisation too.
    say(&mut ctx, &mut mem, "My name is Joey.");
    assert_eq!(mem.recall_one("user", &Relation::HasName).unwrap().object, "Joey");
    assert!(say(&mut ctx, &mut mem, "What is my name?").contains("Joey"));
}

/// A store written by the older parse held naming facts against the whole
/// possessive PHRASE, which the query side cannot reach. Loading must upgrade
/// them, or an existing store silently holds facts that can never be recalled.
#[test]
fn a_legacy_possessive_name_fact_is_migrated_on_load() {
    let path = scratch("migrate");
    fs::write(
        &path,
        "# Lexi\n\n<!-- lexi-memory v2 -->\n\n| Subject | Relation | Object | Confidence | Learned |\n\
         | --- | --- | --- | --- | --- |\n\
         | my mother's name | has_property | jovetta | 1.000 | 1785266019 |\n\
         | coffee | has_property | bitter | 1.000 | 1785266019 |\n",
    )
    .unwrap();

    let m = load(&path).expect("load");
    // Rewritten as a fact about the person, under HasName.
    let f = m.recall_one("my mother", &Relation::HasName).expect("should be migrated");
    assert_eq!(f.object, "jovetta");
    assert!(m.recall("my mother's name").is_empty(), "the phrase-subject is gone");
    // An ordinary property fact is left alone.
    assert_eq!(m.recall_one("coffee", &Relation::HasProperty).unwrap().object, "bitter");
    let _ = fs::remove_file(&path);
}
