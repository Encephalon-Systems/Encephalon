//! The TOLERANT passage reader (src/answer/reading/world.rs): a world model of
//! who is where and who holds what, built one sentence at a time. Each test is
//! paired with a control, because the property that matters is what an
//! unread sentence does NOT cost and what ordinary chat does NOT trigger.
use lexi::answer::{Context, Mind, reply_with_mind};
use lexicon_grammaticae::{Lexicon, Validator, init_patterns};

/// The lexicon is `!Sync`, so it cannot be a shared static and loading one per
/// test would load it six times in parallel. One `#[test]` runs every case on
/// one lexicon, catching each panic so a failure names its case and the rest
/// still run.
#[test]
fn world_reader() {
    let mut lex = Lexicon::new();
    lex.load_all();
    init_patterns(&mut lex);
    let cases: &[(&str, fn(&Lexicon))] = &[
        ("an_unreadable_sentence_does_not_sink_the_story", an_unreadable_sentence_does_not_sink_the_story),
        ("chat_about_oneself_is_not_a_story", chat_about_oneself_is_not_a_story),
        ("objects_follow_whoever_holds_them", objects_follow_whoever_holds_them),
        ("time_words_order_events", time_words_order_events),
        ("partial_knowledge_answers_maybe", partial_knowledge_answers_maybe),
        ("pronouns_and_pairs_resolve_to_people", pronouns_and_pairs_resolve_to_people),
        ("deduction_follows_the_kind_chain", deduction_follows_the_kind_chain),
        ("induction_is_hedged_and_needs_a_fellow_member", induction_is_hedged_and_needs_a_fellow_member),
        ("a_negated_kind_is_not_read_as_a_kind", a_negated_kind_is_not_read_as_a_kind),
    ];
    let failed: Vec<&str> = cases
        .iter()
        .filter(|(_, case)| std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| case(&lex))).is_err())
        .map(|(name, _)| *name)
        .collect();
    assert!(failed.is_empty(), "failed: {failed:?}");
}

/// Read `story` in a fresh conversation, then ask each question in turn.
fn ask(lex: &Lexicon, story: &str, questions: &[&str]) -> (String, Vec<String>) {
    let v = Validator::new(lex);
    let (mut ctx, mut mind) = (Context::new(), Mind::new());
    let read = reply_with_mind(&mut ctx, &mut mind, lex, &v, story);
    let answers = questions
        .iter()
        .map(|q| reply_with_mind(&mut ctx, &mut mind, lex, &v, q).to_lowercase())
        .collect();
    (read, answers)
}

fn read_as_passage(reply: &str) -> bool {
    reply.contains("read the passage")
}

/// The whole point: one sentence the reader cannot interpret is skipped, not
/// fatal. The control is the same story without it.
fn an_unreadable_sentence_does_not_sink_the_story(lex: &Lexicon) {
    let plain = "Mary went to the kitchen. Mary got the milk there. Mary travelled to the garden.";
    let noisy = "Mary went to the kitchen. The weather was strangely quiet that day. \
                 Mary got the milk there. Mary travelled to the garden.";
    for story in [plain, noisy] {
        let (read, a) = ask(lex, story, &["Where is the milk?", "What is Mary carrying?"]);
        assert!(read_as_passage(&read), "{story:?} -> {read}");
        assert!(a[0].contains("garden"), "{story:?} -> {}", a[0]);
        assert!(a[1].contains("milk"), "{story:?} -> {}", a[1]);
    }
}

/// Ordinary chat must not become a story. First-person sentences are not
/// read at all, so a two-sentence turn about oneself is never claimed.
fn chat_about_oneself_is_not_a_story(lex: &Lexicon) {
    let (read, _) = ask(lex, "I went to the store. I bought some milk.", &[]);
    assert!(!read_as_passage(&read), "{read}");
}

/// Carrying moves things; dropping leaves them; giving changes the holder.
fn objects_follow_whoever_holds_them(lex: &Lexicon) {
    let story = "John went to the hallway. John picked up the apple. \
                 John journeyed to the office. John put down the apple. \
                 Fred went to the office. Fred grabbed the apple there. \
                 Fred gave the apple to Jeff.";
    let (_, a) = ask(
        lex,
        story,
        &[
            "Where is the apple?",
            "How many objects is John carrying?",
            "How many objects is Jeff carrying?",
            "Who gave the apple?",
            "What did Fred give to Jeff?",
        ],
    );
    assert!(a[0].contains("office"), "{}", a[0]);
    assert!(a[1].starts_with("none"), "{}", a[1]);
    assert!(a[2].starts_with("one"), "{}", a[2]);
    assert!(a[3].starts_with("fred") && !a[3].contains("jeff"), "{}", a[3]);
    assert!(a[4].contains("apple"), "{}", a[4]);
}

/// Story time, not telling order: "yesterday" happened before "this
/// morning" even when it is told after.
fn time_words_order_events(lex: &Lexicon) {
    let story = "Bill travelled to the park this morning. Bill went to the school yesterday. \
                 Bill went back to the kitchen this afternoon.";
    let (_, a) = ask(lex, story, &["Where was Bill before the park?", "Where was Bill before the kitchen?"]);
    assert!(a[0].contains("school"), "{}", a[0]);
    assert!(a[1].contains("park"), "{}", a[1]);
}

/// Negation and disjunction give partial knowledge, and partial knowledge
/// answers "maybe" rather than guessing.
fn partial_knowledge_answers_maybe(lex: &Lexicon) {
    let story = "Mary is in the kitchen. Bill is either in the park or the school. John is not in the hallway.";
    let (_, a) = ask(
        lex,
        story,
        &["Is Bill in the park?", "Is Bill in the kitchen?", "Is John in the hallway?", "Is Mary in the kitchen?"],
    );
    assert!(a[0].starts_with("maybe"), "{}", a[0]);
    assert!(a[1].starts_with("no"), "{}", a[1]);
    assert!(a[2].starts_with("no"), "{}", a[2]);
    assert!(a[3].starts_with("yes"), "{}", a[3]);
}

/// Coordinated subjects and pronouns: "John and Mary went…", "Then they…".
fn pronouns_and_pairs_resolve_to_people(lex: &Lexicon) {
    let story = "John and Mary went to the garden. Then they moved to the office. \
                 Sandra went to the hallway. After that she journeyed to the bedroom.";
    let (_, a) = ask(lex, story, &["Where is John?", "Where is Mary?", "Where is Sandra?"]);
    assert!(a[0].contains("office"), "{}", a[0]);
    assert!(a[1].contains("office"), "{}", a[1]);
    assert!(a[2].contains("bedroom"), "{}", a[2]);
}

/// Deduction: an individual inherits what is stated of its kind, through as
/// many kinds as the passage chains, and a plural question form ("what are
/// mice afraid of") reaches the same kind. Kind facts are stated as fact.
fn deduction_follows_the_kind_chain(lex: &Lexicon) {
    let story = "Wolves are afraid of mice. Mice are afraid of cats. Winona is a wolf. \
                 Swans are birds. Birds are white. Lily is a swan.";
    let (read, a) = ask(
        lex,
        story,
        &["What is Winona afraid of?", "What are mice afraid of?", "What color is Lily?"],
    );
    assert!(read_as_passage(&read), "{read}");
    assert!(a[0].contains("mouse") && !a[0].contains("cat"), "{}", a[0]);
    assert!(a[1].contains("cat"), "{}", a[1]);
    assert!(a[2].starts_with("white"), "{}", a[2]);
}

/// Induction: with nothing stated of Lily or of swans, another swan's colour
/// is EVIDENCE, not proof — the reply says "probably". The control: a white
/// FROG says nothing about a swan, so no colour may be claimed.
fn induction_is_hedged_and_needs_a_fellow_member(lex: &Lexicon) {
    let (_, a) = ask(lex, "Lily is a swan. Greg is a swan. Greg is white.", &["What color is Lily?"]);
    assert!(a[0].starts_with("probably white") && a[0].contains("greg"), "{}", a[0]);
    let (_, a) = ask(lex, "Lily is a swan. Greg is a frog. Greg is white.", &["What color is Lily?"]);
    assert!(!a[0].contains("white"), "{}", a[0]);
}

/// "Winona is not a wolf" must not be recorded as "Winona is a wolf". The
/// control is the same story without the "not".
fn a_negated_kind_is_not_read_as_a_kind(lex: &Lexicon) {
    let q = ["What is Winona afraid of?"];
    let (_, a) = ask(lex, "Wolves are afraid of mice. Winona is a wolf. Jessica is a cat.", &q);
    assert!(a[0].contains("mouse"), "{}", a[0]);
    let (_, a) = ask(lex, "Wolves are afraid of mice. Winona is not a wolf. Jessica is a cat.", &q);
    assert!(!a[0].contains("mouse"), "{}", a[0]);
}
