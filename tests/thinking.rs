// Tests for the conversational face of concepts/reasoning/planning.
//
// The property these protect is that a reply STATES ITS GROUNDS. The reasoner
// carries derivations and distinguishes "contradicted" from "not known"; if the
// conversational layer collapsed either, all that care would be wasted at the
// last step.

use lexicon_grammaticae::answer::{reply_with_mind, Context, Mind};
use lexicon_grammaticae::memory::{Fact, Relation};
use lexicon_grammaticae::{init_patterns, Lexicon, Validator};

fn engine() -> Lexicon {
    let mut lex = Lexicon::new();
    lex.load_all();
    init_patterns(&mut lex);
    lex
}

#[test]
fn reasoning_answers_state_their_grounds() {
    let lex = engine();
    let v = Validator::new(&lex);
    let (mut ctx, mut mind) = (Context::new(), Mind::new());

    let r = reply_with_mind(&mut ctx, &mut mind, &lex, &v, "Is a dog an animal?").to_lowercase();
    assert!(r.starts_with("yes"), "{r}");
    // Not merely "yes" — the chain must be shown.
    assert!(r.contains("dog"), "answer should carry its derivation: {r}");
}

#[test]
fn unknown_is_said_out_loud_rather_than_denied() {
    let lex = engine();
    let v = Validator::new(&lex);
    let (mut ctx, mut mind) = (Context::new(), Mind::new());

    let r = reply_with_mind(&mut ctx, &mut mind, &lex, &v, "Is a blorptangle an animal?")
        .to_lowercase();
    assert!(r.contains("don't know"), "a data gap must not read as 'no': {r}");
    assert!(!r.starts_with("no"), "{r}");
}

#[test]
fn a_fact_taught_mid_conversation_is_reasoned_over_immediately() {
    // This is the point of Mind: teaching writes to memory AND the graph, so
    // the very next turn can reason over it without a reload.
    let lex = engine();
    let v = Validator::new(&lex);
    let (mut ctx, mut mind) = (Context::new(), Mind::new());

    let before = reply_with_mind(&mut ctx, &mut mind, &lex, &v, "Is a gizmo an animal?")
        .to_lowercase();
    assert!(before.contains("don't know"), "{before}");

    let taught = reply_with_mind(&mut ctx, &mut mind, &lex, &v, "Remember that a gizmo is a dog.")
        .to_lowercase();
    assert!(taught.contains("noted"), "{taught}");

    let after = reply_with_mind(&mut ctx, &mut mind, &lex, &v, "Is a gizmo an animal?")
        .to_lowercase();
    assert!(after.starts_with("yes"), "should now infer it: {after}");
    assert!(after.contains("dog"), "derivation should cite the taught edge: {after}");
}

#[test]
fn forgetting_retracts_the_inference_too() {
    // Memory is the source of truth and the graph is derived from it, so
    // forgetting must not leave an orphaned edge still supporting conclusions.
    let lex = engine();
    let v = Validator::new(&lex);
    let (mut ctx, mut mind) = (Context::new(), Mind::new());

    reply_with_mind(&mut ctx, &mut mind, &lex, &v, "Remember that a gizmo is a dog.");
    assert!(reply_with_mind(&mut ctx, &mut mind, &lex, &v, "Is a gizmo an animal?")
        .to_lowercase()
        .starts_with("yes"));

    reply_with_mind(&mut ctx, &mut mind, &lex, &v, "Forget about gizmo.");
    let after = reply_with_mind(&mut ctx, &mut mind, &lex, &v, "Is a gizmo an animal?")
        .to_lowercase();
    assert!(after.contains("don't know"), "inference should be retracted: {after}");
}

#[test]
fn relating_and_generalizing_two_concepts_in_conversation() {
    let lex = engine();
    let v = Validator::new(&lex);
    let (mut ctx, mut mind) = (Context::new(), Mind::new());

    let r = reply_with_mind(&mut ctx, &mut mind, &lex, &v, "What do a dog and a cat have in common?")
        .to_lowercase();
    assert!(r.contains("mammal"), "{r}");

    let r = reply_with_mind(&mut ctx, &mut mind, &lex, &v, "How are a wheel and a vehicle related?")
        .to_lowercase();
    assert!(r.contains("part of"), "{r}");
}

#[test]
fn lexi_can_describe_the_plan_it_would_follow() {
    let lex = engine();
    let v = Validator::new(&lex);
    let (mut ctx, mut mind) = (Context::new(), Mind::new());

    // Unknown topic → the honest plan is to ask.
    let r = reply_with_mind(
        &mut ctx, &mut mind, &lex, &v,
        "How would you find out about a blorptangle?",
    ).to_lowercase();
    assert!(r.contains("ask"), "{r}");

    // A shipped concept → consult the taxonomy instead.
    let r = reply_with_mind(&mut ctx, &mut mind, &lex, &v, "How would you find out about a dog?")
        .to_lowercase();
    assert!(r.contains("taxonomy") || r.contains("recall"), "{r}");
}

/// Lexi can now be told No, with grounds. Before the taxonomy carried any
/// exclusivity the only answers available were "yes" and "I don't know", so
/// every false premise came back as ignorance.
#[test]
fn a_false_premise_is_contradicted_with_grounds() {
    let lex = engine();
    let v = Validator::new(&lex);
    let (mut ctx, mut mind) = (Context::new(), Mind::new());
    let mut ask = |ctx: &mut Context, mind: &mut Mind, q: &str| {
        reply_with_mind(ctx, mind, &lex, &v, q).to_lowercase()
    };

    let r = ask(&mut ctx, &mut mind, "Is a dog a vehicle?");
    assert!(r.starts_with("no"), "{r}");
    assert!(r.contains("organism") || r.contains("artifact"), "must say why: {r}");

    assert!(ask(&mut ctx, &mut mind, "Are dogs cats?").starts_with("no"));
    assert!(ask(&mut ctx, &mut mind, "Is an animal a dog?").starts_with("no"));

    // ...and a genuine gap is still not a denial.
    assert!(ask(&mut ctx, &mut mind, "Is a dog a pet?").contains("don't know"));
}

/// Property questions look exactly like bare-plural category questions ("are
/// dogs animals?" vs "are dogs warm-blooded?"), so both routes are tried.
#[test]
fn property_questions_are_answered_from_the_hierarchy() {
    let lex = engine();
    let v = Validator::new(&lex);
    let (mut ctx, mut mind) = (Context::new(), Mind::new());
    let mut ask = |ctx: &mut Context, mind: &mut Mind, q: &str| {
        reply_with_mind(ctx, mind, &lex, &v, q).to_lowercase()
    };

    let r = ask(&mut ctx, &mut mind, "Is a dog warm-blooded?");
    assert!(r.starts_with("yes"), "{r}");
    assert!(r.contains("mammal"), "should cite where it comes from: {r}");

    assert!(ask(&mut ctx, &mut mind, "Are dogs cold-blooded?").starts_with("no"));
    assert!(ask(&mut ctx, &mut mind, "Is a salmon cold-blooded?").starts_with("yes"));

    // The category route must still win where it applies.
    assert!(ask(&mut ctx, &mut mind, "Are dogs animals?").starts_with("yes"));

    // A property of something taught this turn.
    ask(&mut ctx, &mut mind, "Remember that a gizmo is a dog.");
    let r = ask(&mut ctx, &mut mind, "Is a gizmo warm-blooded?");
    assert!(r.starts_with("yes"), "{r}");
}

/// Part-whole questions, which had no conversational route at all.
#[test]
fn part_whole_questions_reach_the_reasoner() {
    let lex = engine();
    let v = Validator::new(&lex);
    let (mut ctx, mut mind) = (Context::new(), Mind::new());
    let mut ask = |ctx: &mut Context, mind: &mut Mind, q: &str| {
        reply_with_mind(ctx, mind, &lex, &v, q).to_lowercase()
    };

    assert!(ask(&mut ctx, &mut mind, "Is a wheel part of a car?").starts_with("yes"));
    // Composed with the hierarchy: a car is a vehicle.
    assert!(ask(&mut ctx, &mut mind, "Is a wheel part of a vehicle?").starts_with("yes"));
    assert!(ask(&mut ctx, &mut mind, "Is a wheel part of a dog?").starts_with("no"));

    let r = ask(&mut ctx, &mut mind, "What is a car made of?");
    assert!(r.contains("engine") || r.contains("wheel"), "{r}");
}

/// "What kind of thing is X" summarises the hierarchy. It must NOT hijack plain
/// "what is X", which reaches the dictionary and gives a real definition.
#[test]
fn describing_a_concept_does_not_shadow_the_dictionary() {
    let lex = engine();
    let v = Validator::new(&lex);
    let (mut ctx, mut mind) = (Context::new(), Mind::new());
    let mut ask = |ctx: &mut Context, mind: &mut Mind, q: &str| {
        reply_with_mind(ctx, mind, &lex, &v, q).to_lowercase()
    };

    let r = ask(&mut ctx, &mut mind, "What kind of thing is a dog?");
    assert!(r.contains("mammal"), "{r}");
    assert!(r.contains("warm-blooded"), "should include what follows from that: {r}");

    // The plain question still goes wherever it went before, which is not here.
    let plain = ask(&mut ctx, &mut mind, "What is a dog?");
    assert!(
        !plain.starts_with("a dog is a mammal, and so"),
        "the describe route must not shadow the dictionary: {plain}"
    );
}

/// A NEGATIVE fact can be taught, is reasoned over, survives a save/load, and is
/// attributed to whoever said it.
///
/// The graph honoured `DistinctFrom` before this, but nothing could produce one:
/// there was no memory relation for it, so the only way in was programmatic. That
/// made a whole class of correction unsayable — a user could teach that a gizmo is
/// a dog but not that it is not a widget.
#[test]
fn a_negative_fact_can_be_taught_and_is_attributed() {
    let lex = engine();
    let v = Validator::new(&lex);
    let (mut ctx, mut mind) = (Context::new(), Mind::new());
    let mut ask = |ctx: &mut Context, mind: &mut Mind, q: &str| {
        reply_with_mind(ctx, mind, &lex, &v, q).to_lowercase()
    };

    assert!(ask(&mut ctx, &mut mind, "Is a gizmo a widget?").contains("don't know"));

    ask(&mut ctx, &mut mind, "Remember that a gizmo is not a widget.");
    let r = ask(&mut ctx, &mut mind, "Is a gizmo a widget?");
    assert!(r.starts_with("no"), "{r}");
    // Attributed, not dressed up as an inference: the answer rests on something
    // the user said, and they need to see that to be able to correct it.
    assert!(r.contains("you told me"), "a taught exclusion must be attributed: {r}");

    // It must not be filed as a PROPERTY. " is " would match "is not a widget"
    // and leave the reasoner believing a gizmo IS "not a widget".
    let facts = mind.memory().facts();
    assert!(
        facts.iter().any(|f| f.object == "widget"),
        "object should be the concept, not the negated phrase: {facts:?}"
    );

    // Inherited by everything under what it was taught of, and reaching the
    // plural form the taxonomy files singular.
    ask(&mut ctx, &mut mind, "Remember that a doohickey is a gizmo.");
    assert!(ask(&mut ctx, &mut mind, "Is a doohickey a widget?").starts_with("no"));
    ask(&mut ctx, &mut mind, "Remember that sprockets are not widgets.");
    assert!(ask(&mut ctx, &mut mind, "Is a sprocket a widget?").starts_with("no"));
}

/// A taught negative must survive persistence — it is stored as a relation, so a
/// round-trip through the file has to preserve it AND fold it back into the graph.
#[test]
fn a_taught_negative_survives_a_reload() {
    use lexicon_grammaticae::memory::{save, Fact, LongTermMemory, Relation};

    let mut path = std::env::temp_dir();
    path.push(format!("lexi_negative_reload_{}.tsv", std::process::id()));
    let _ = std::fs::remove_file(&path);

    let mut store = LongTermMemory::new();
    store.remember(Fact::new("gizmo", Relation::IsA, "dog"));
    store.remember(Fact::new("gizmo", Relation::DistinctFrom, "widget"));
    save(&store, &path).expect("save");

    let mind = Mind::load(&path).expect("load");
    let verdict = mind.reasoner().is_a("gizmo", "widget");
    assert!(
        matches!(verdict, lexicon_grammaticae::reasoning::Verdict::No(_)),
        "a reloaded negative must still constrain, got {verdict:?}"
    );
    // ...and the positive fact alongside it still works.
    assert!(mind.reasoner().is_a("gizmo", "animal").is_yes());

    let _ = std::fs::remove_file(&path);
}

#[test]
fn ordinary_turns_still_reach_the_normal_pipeline() {
    let lex = engine();
    let v = Validator::new(&lex);
    let (mut ctx, mut mind) = (Context::new(), Mind::new());

    // Nothing here is a memory, reasoning or planning cue; the reply must come
    // from the existing pipeline and nothing must be stored.
    let r = reply_with_mind(&mut ctx, &mut mind, &lex, &v, "Hello!");
    assert!(!r.is_empty());
    assert!(mind.memory().is_empty(), "small talk must not be captured");
}

/// A RELOADED fact must be reasoned over, not merely stored.
///
/// This is the property the REPL depends on and the one most easily broken:
/// `Mind::load` has to fold the store into the concept graph, because reasoning
/// reads the graph, not memory. If it only read the facts back, a restarted
/// Lexi would list what it knows and still answer "I don't know either way".
#[test]
fn a_reloaded_fact_is_reasoned_over_in_the_next_session() {
    use lexicon_grammaticae::memory::{save, LongTermMemory};

    let mut path = std::env::temp_dir();
    path.push(format!("lexi_mind_reload_{}.tsv", std::process::id()));
    let _ = std::fs::remove_file(&path);

    // "Session one": teach and persist.
    let mut store = LongTermMemory::new();
    store.remember(Fact::new("gizmo", Relation::IsA, "dog"));
    save(&store, &path).expect("save");

    // "Session two": a brand-new Mind built only from the file.
    let mind = Mind::load(&path).expect("load");
    assert_eq!(mind.memory().len(), 1);

    let verdict = mind.reasoner().is_a("gizmo", "animal");
    assert!(
        verdict.is_yes(),
        "a reloaded fact must be inferentially live, got {verdict:?}"
    );
    assert!(verdict.explain().contains("dog"), "{}", verdict.explain());

    let _ = std::fs::remove_file(&path);
}

/// Plural questions must reach the same concepts as singular ones — the
/// taxonomy files things under singulars, so "are dogs animals?" would
/// otherwise miss a concept the engine plainly has.
#[test]
fn plural_questions_resolve_to_the_same_concepts_as_singular_ones() {
    let lex = engine();
    let v = Validator::new(&lex);
    let (mut ctx, mut mind) = (Context::new(), Mind::new());
    let mut ask = |ctx: &mut Context, mind: &mut Mind, q: &str| {
        reply_with_mind(ctx, mind, &lex, &v, q).to_lowercase()
    };

    // Regular plural, and the singular it must agree with.
    assert!(ask(&mut ctx, &mut mind, "Are dogs animals?").starts_with("yes"));
    assert!(ask(&mut ctx, &mut mind, "Is a dog an animal?").starts_with("yes"));
    // Irregular plural, via the lexicon's own table.
    assert!(ask(&mut ctx, &mut mind, "Are wolves animals?").starts_with("yes"));
    // -ses, which a bare "strip one s" rule would get wrong.
    assert!(ask(&mut ctx, &mut mind, "Are buses vehicles?").starts_with("yes"));

    // A taught concept works in the plural too.
    ask(&mut ctx, &mut mind, "Remember that a gizmo is a dog.");
    let r = ask(&mut ctx, &mut mind, "Are gizmos animals?");
    assert!(r.starts_with("yes"), "{r}");
    assert!(r.contains("dog"), "should carry its derivation: {r}");

    // Unknown stays unknown rather than becoming a false yes.
    assert!(ask(&mut ctx, &mut mind, "Are blorptangles animals?").contains("don't know"));
}

/// De-pluralisation must never damage a singular that merely ends in "s".
/// Stripping blindly would turn "gas" into "ga" and "lens" into "len".
#[test]
fn singulars_ending_in_s_are_not_mangled() {
    let lex = engine();
    let v = Validator::new(&lex);
    let (mut ctx, mut mind) = (Context::new(), Mind::new());

    // Teach a fact about a concept whose name ends in "s", then ask about it.
    // If the lookup mangled the word, the taught fact would be unreachable.
    reply_with_mind(&mut ctx, &mut mind, &lex, &v, "Remember that a lens is a tool.");
    let r = reply_with_mind(&mut ctx, &mut mind, &lex, &v, "Is a lens a tool?").to_lowercase();
    assert!(r.starts_with("yes"), "an s-final singular must survive lookup: {r}");
}

/// Plural mapping must apply to EVERY concept route, not just is/are.
/// It was added to the is/are route first, which left "what do humans and
/// chimps have in common?" failing on concepts the engine plainly had — the
/// singular form of the same question answered fine.
#[test]
fn relate_and_generalize_accept_plurals_too() {
    let lex = engine();
    let v = Validator::new(&lex);
    let (mut ctx, mut mind) = (Context::new(), Mind::new());
    let mut ask = |ctx: &mut Context, mind: &mut Mind, q: &str| {
        reply_with_mind(ctx, mind, &lex, &v, q).to_lowercase()
    };

    assert!(ask(&mut ctx, &mut mind, "What do dogs and cats have in common?").contains("mammal"));
    assert!(ask(&mut ctx, &mut mind, "How are wheels and vehicles related?").contains("part of"));
    // ...and the singular form still agrees.
    assert!(ask(&mut ctx, &mut mind, "What do a dog and a cat have in common?").contains("mammal"));

    // Taught concepts, asked in the plural.
    ask(&mut ctx, &mut mind, "Remember that a human is a primate.");
    ask(&mut ctx, &mut mind, "Remember that a chimp is a primate.");
    let r = ask(&mut ctx, &mut mind, "What do humans and chimps have in common?");
    assert!(r.contains("primate"), "{r}");
}
