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
        ("orderings_chain_and_earn_their_no", orderings_chain_and_earn_their_no),
        ("fitting_inside_is_being_smaller", fitting_inside_is_being_smaller),
        ("the_grid_reading_is_stated_as_an_assumption", the_grid_reading_is_stated_as_an_assumption),
        ("a_map_is_adjacency_not_an_ordering", a_map_is_adjacency_not_an_ordering),
        ("routes_are_walked_in_order", routes_are_walked_in_order),
        ("a_motive_explains_only_what_it_fits", a_motive_explains_only_what_it_fits),
        ("a_stated_need_predicts_a_place_hedged", a_stated_need_predicts_a_place_hedged),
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

/// Orderings chain transitively; a No comes only from the REVERSE chain, and
/// two things nothing relates get "I don't know" — never a guessed No.
fn orderings_chain_and_earn_their_no(lex: &Lexicon) {
    let story = "The pink rectangle is to the left of the triangle. The triangle is to the left of the red square. \
                 The blue sphere is above the yellow square.";
    let (read, a) = ask(
        lex,
        story,
        &[
            "Is the pink rectangle to the left of the red square?",
            "Is the pink rectangle to the right of the red square?",
            "Is the pink rectangle to the left of the yellow square?",
        ],
    );
    assert!(read_as_passage(&read), "{read}");
    assert!(a[0].starts_with("yes") && !a[0].contains("assuming"), "{}", a[0]);
    assert!(a[1].starts_with("no"), "{}", a[1]);
    assert!(a[2].starts_with("i don't know"), "{}", a[2]);
}

/// "Fits inside" is the size axis read downwards, so it chains with "bigger
/// than": the chocolate fits in the box and the suitcase is bigger than the
/// box, so the chocolate fits in the suitcase — and not the other way round.
fn fitting_inside_is_being_smaller(lex: &Lexicon) {
    let story = "The chocolate fits inside the box. The suitcase is bigger than the box.";
    let (_, a) = ask(
        lex,
        story,
        &["Does the chocolate fit in the suitcase?", "Is the chocolate bigger than the suitcase?", "Does the suitcase fit in the chocolate?"],
    );
    assert!(a[0].starts_with("yes"), "{}", a[0]);
    assert!(a[1].starts_with("no"), "{}", a[1]);
    assert!(a[2].starts_with("no"), "{}", a[2]);
}

/// "The red square is below the blue square" read as DIRECTLY below — the
/// same column — is bAbI's convention and a child's picture, but it is an
/// assumption, so an answer that rests on it says so. The control: a direct
/// chain never mentions it.
fn the_grid_reading_is_stated_as_an_assumption(lex: &Lexicon) {
    let story = "The red square is below the blue square. The red square is to the left of the pink rectangle.";
    let (_, a) = ask(
        lex,
        story,
        &[
            "Is the blue square to the left of the pink rectangle?",
            "Is the blue square to the left of the red square?",
            "Is the red square to the left of the pink rectangle?",
        ],
    );
    assert!(a[0].starts_with("yes") && a[0].contains("assuming"), "{}", a[0]);
    assert!(a[1].starts_with("no") && a[1].contains("same column"), "{}", a[1]);
    assert!(a[2].starts_with("yes") && !a[2].contains("assuming"), "{}", a[2]);
}

/// "West of" on a map is the NEIGHBOUR, not anything further along: the
/// hallway is west of the bedroom, which is west of the kitchen, so what is
/// west of the kitchen is the bedroom. An ordering would answer hallway too;
/// that is why the map is not kept in `orders`. Both question directions,
/// and a polar No that a stated edge earns (a cell has one neighbour per
/// side), against a side of the kitchen the passage never mentions.
fn a_map_is_adjacency_not_an_ordering(lex: &Lexicon) {
    let story = "The bedroom is west of the kitchen. The hallway is west of the bedroom. The garden is north of the office.";
    let (read, a) = ask(
        lex,
        story,
        &[
            "What is west of the kitchen?",
            "What is the bedroom west of?",
            "Is the hallway west of the kitchen?",
            "Is the bedroom west of the kitchen?",
            "Is the garden north of the kitchen?",
        ],
    );
    assert!(read_as_passage(&read), "{read}");
    assert!(a[0].contains("bedroom") && !a[0].contains("hallway"), "{}", a[0]);
    assert!(a[1].contains("kitchen"), "{}", a[1]);
    assert!(a[2].starts_with("no") && a[2].contains("bedroom"), "{}", a[2]);
    assert!(a[3].starts_with("yes"), "{}", a[3]);
    assert!(a[4].starts_with("i don't know"), "{}", a[4]);
}

/// A route is the shortest one, its steps in WALKING order — north then
/// east is not east then north. The scorer only sees the set of words, so
/// this is the test that holds the order.
fn routes_are_walked_in_order(lex: &Lexicon) {
    let story = "The garden is north of the bathroom. The hallway is east of the garden. The office is south of the hallway.";
    let (_, a) = ask(lex, story, &["How do you go from the bathroom to the hallway?", "How do you go from the office to the garden?"]);
    assert_eq!(a[0], "go north, then east.");
    assert_eq!(a[1], "go north, then west.");
}

/// Task 20. A need explains an act only when it FITS it: hunger explains a
/// trip to the kitchen and an apple, not a trip to the garden or the milk —
/// the milk is a drink, which the engine's taxonomy says, not a list here.
/// Someone with no stated need gets "I don't know", never a guessed motive.
/// The reply names only the need; the commonsense step is the evidence.
fn a_motive_explains_only_what_it_fits(lex: &Lexicon) {
    let story = "Jason is hungry. Jason went to the kitchen. Jason got the apple there. Jason took the milk there. \
                 Mary went to the garden. Antoine is tired. Antoine picked up the pajamas.";
    let (read, a) = ask(
        lex,
        story,
        &[
            "Why did jason go to the kitchen?",
            "Why did jason get the apple?",
            "Why did jason take the milk?",
            "Why did jason go to the garden?",
            "Why did mary go to the garden?",
            "Why did antoine pick up the pajamas?",
            "why?",
        ],
    );
    assert!(read_as_passage(&read), "{read}");
    assert_eq!(a[0], "because jason is hungry.");
    assert_eq!(a[1], "because jason is hungry.");
    assert!(a[2].starts_with("i don't know"), "{}", a[2]);
    assert!(a[3].starts_with("i don't know"), "{}", a[3]);
    assert!(a[4].starts_with("i don't know"), "{}", a[4]);
    assert_eq!(a[5], "because antoine is tired.");
    assert!(a[6].contains("wants to sleep") && a[6].contains("pajamas"), "{}", a[6]);
}

/// "Jason is thirsty." alone is one sentence — a fact for memory, not a
/// story — and the prediction must still come: from memory. It is a guess
/// about a choice, so it is hedged, and "why?" shows the need behind it.
/// Control: a stated property that is no need predicts nothing.
fn a_stated_need_predicts_a_place_hedged(lex: &Lexicon) {
    let v = Validator::new(lex);
    let (mut ctx, mut mind) = (Context::new(), Mind::new());
    reply_with_mind(&mut ctx, &mut mind, lex, &v, "Jason is thirsty.");
    reply_with_mind(&mut ctx, &mut mind, lex, &v, "Where will jason go?");
    let why = reply_with_mind(&mut ctx, &mut mind, lex, &v, "why?");
    assert!(why.contains("Jason is thirsty"), "the name keeps its capital: {why}");
    let (read, a) = ask(lex, "Jason is thirsty.", &["Where will jason go?", "why?"]);
    assert!(!read_as_passage(&read), "{read}");
    assert_eq!(a[0], "probably to the kitchen.");
    assert!(a[1].contains("thirsty") && a[1].contains("drink"), "{}", a[1]);
    let (_, a) = ask(lex, "Jason is tall.", &["Where will jason go?"]);
    assert!(!a[0].contains("kitchen") && !a[0].starts_with("probably"), "{}", a[0]);
    let (_, a) = ask(lex, "Jason is tired. Antoine is bored.", &["Where will jason go?", "Where will antoine go?"]);
    assert_eq!(a, ["probably to the bedroom.", "probably to the garden."]);
}
