//! The PROSE reader (src/answer/reading/prose.rs) on passages that are NOT
//! in the grade-5 benchmark. The benchmark has five items per skill, which is
//! too few to trust; every case here is held out, and each is paired with a
//! control for the way it could over-fire — a pronoun two people can share,
//! a "why" nothing in the passage explains, a state with no sign of it.
use lexi::answer::{Context, Mind, reply_with_mind};
use lexicon_grammaticae::{Lexicon, Validator, init_patterns};

/// One lexicon for every case (it is `!Sync` and slow to load); each case is
/// caught so a failure names itself and the rest still run.
#[test]
fn prose_reader() {
    let mut lex = Lexicon::new();
    lex.load_all();
    init_patterns(&mut lex);
    let cases: &[(&str, fn(&Lexicon))] = &[
        ("pronouns_resolve_by_agreement_or_admit_ambiguity", pronouns_resolve_by_agreement_or_admit_ambiguity),
        ("events_keep_their_order", events_keep_their_order),
        ("a_stated_cause_is_plain_an_inferred_one_is_hedged", a_stated_cause_is_plain_an_inferred_one_is_hedged),
        ("signs_earn_yes_and_no_and_silence_is_not_no", signs_earn_yes_and_no_and_silence_is_not_no),
        ("the_main_idea_is_a_topic_the_passage_returns_to", the_main_idea_is_a_topic_the_passage_returns_to),
        ("times_durations_and_frequencies_are_read_off_the_event", times_durations_and_frequencies_are_read_off_the_event),
        ("places_beneficiaries_and_counts_come_from_the_event", places_beneficiaries_and_counts_come_from_the_event),
        ("subject_questions_reasons_and_references", subject_questions_reasons_and_references),
        ("a_missed_question_keeps_the_passage", a_missed_question_keeps_the_passage),
        ("a_third_person_story_is_a_passage_and_chat_is_not", a_third_person_story_is_a_passage_and_chat_is_not),
    ];
    let failed: Vec<&str> = cases
        .iter()
        .filter(|(_, case)| std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| case(&lex))).is_err())
        .map(|(name, _)| *name)
        .collect();
    assert!(failed.is_empty(), "failed: {failed:?}");
}

/// Tell Lexi `text`, then ask each question in turn; replies lowercased.
fn ask(lex: &Lexicon, text: &str, questions: &[&str]) -> Vec<String> {
    let v = Validator::new(lex);
    let (mut ctx, mut mind) = (Context::new(), Mind::new());
    reply_with_mind(&mut ctx, &mut mind, lex, &v, text);
    questions
        .iter()
        .map(|q| reply_with_mind(&mut ctx, &mut mind, lex, &v, q).to_lowercase())
        .collect()
}

/// Gender, number and animacy decide a pronoun; when two candidates both
/// agree, Lexi says so rather than guessing the subject.
fn pronouns_resolve_by_agreement_or_admit_ambiguity(lex: &Lexicon) {
    let a = ask(lex, "Omar lent Grace his bike because she had a flat tire.", &["Who had a flat tire?"]);
    assert_eq!(a[0], "grace.");
    let a = ask(lex, "Omar lent Grace his bike because he was kind.", &["Who was kind?"]);
    assert_eq!(a[0], "omar.");
    let a = ask(lex, "The coach praised the players because they had worked hard.", &["Who had worked hard?"]);
    assert_eq!(a[0], "the players.");
    // Homework cannot be "he"; the brother can.
    let a = ask(lex, "Ruth helped her brother with his homework because he was stuck.", &["Who was stuck?"]);
    assert_eq!(a[0], "her brother.");
    // "he" defaults to the person over the animal; with only an animal to
    // agree, the animal.
    let a = ask(lex, "Leo fed the cat because he was hungry.", &["Who was hungry?"]);
    assert_eq!(a[0], "leo.");
    let a = ask(lex, "The cat chased the ball because it was bored.", &["Who was bored?"]);
    assert!(a[0].contains("can't tell") || a[0] == "the cat.", "{}", a[0]);
    // Control: two men, one "he" — no agreement decides it.
    let a = ask(lex, "The boy pushed the man because he was angry.", &["Who was angry?"]);
    assert!(a[0].contains("can't tell") && a[0].contains("boy") && a[0].contains("man"), "{}", a[0]);
}

/// After, before, first, last and when — read from telling order and time
/// phrases, through pronoun chains ("she ... then she").
fn events_keep_their_order(lex: &Lexicon) {
    let story = "Leo fed the cat. After that he washed the dishes. Then he read a book.";
    let a = ask(lex, story, &["What did Leo do after he fed the cat?", "What did Leo do before he read a book?"]);
    assert_eq!(a[0], "leo washed the dishes.");
    assert_eq!(a[1], "leo washed the dishes.");
    let a = ask(lex, "First the children saw the lions. Then they saw the bears.", &["What did the children see first?", "What did the children see last?"]);
    assert_eq!(a, ["the lions.", "the bears."]);
    let a = ask(lex, "On Friday the class planted beans. In June the beans had pods.", &["When did the beans have pods?", "When did the class plant beans?"]);
    assert_eq!(a, ["in june.", "on friday."]);
}

/// A "because" in the text is the answer, quoted as the stated reason. Without one, the
/// earlier events of a short narrative are its causes — an inference, so
/// "probably". Control: the FIRST event has nothing before it to explain it.
fn a_stated_cause_is_plain_an_inferred_one_is_hedged(lex: &Lexicon) {
    let a = ask(lex, "The team lost because Max dropped the ball.", &["Why did the team lose?"]);
    assert_eq!(a[0], "the stated reason was “max dropped the ball”.");
    let story = "The wind knocked over the tree. The tree blocked the road. The cars stopped.";
    let a = ask(lex, story, &["Why did the cars stop?", "Why did the wind knock over the tree?"]);
    assert!(a[0].starts_with("probably because the wind knocked over the tree"), "{}", a[0]);
    assert!(!a[1].contains("because"), "nothing explains the first event: {}", a[1]);
}

/// A Yes needs a sign of the state; a No needs a sign of its contrary; no
/// sign at all is not a No.
fn signs_earn_yes_and_no_and_silence_is_not_no(lex: &Lexicon) {
    let story = "Tim wrapped a scarf around his neck. He pulled on his gloves.";
    let a = ask(lex, story, &["Was it cold outside?", "Was it hot outside?"]);
    assert!(a[0].starts_with("yes"), "{}", a[0]);
    assert!(a[1].starts_with("no"), "{}", a[1]);
    let a = ask(lex, "Tim read a book in the kitchen. He drank some tea.", &["Was it cold outside?"]);
    assert!(!a[0].starts_with("yes") && !a[0].starts_with("no"), "no sign either way: {}", a[0]);
}

/// The first sentence's subject is the topic only if the passage comes back
/// to it; a passage about a person is about what they did.
fn the_main_idea_is_a_topic_the_passage_returns_to(lex: &Lexicon) {
    let q = ["What is the passage mostly about?"];
    let a = ask(lex, "Owls hunt at night. They have very good eyes. Their soft feathers make them quiet.", &q);
    assert_eq!(a[0], "it is mostly about owls.");
    let a = ask(lex, "Nina wanted to learn to swim. She took lessons every Saturday. By summer she could swim across the pool.", &q);
    assert!(a[0].starts_with("it is mostly about how nina wanted to learn to swim"), "{}", a[0]);
    // Control: three unrelated sentences have no main idea to find.
    let a = ask(lex, "The bus was late. Sam ate an apple. The sun came out.", &q);
    assert!(!a[0].contains("mostly about"), "{}", a[0]);
}

fn times_durations_and_frequencies_are_read_off_the_event(lex: &Lexicon) {
    let a = ask(
        lex,
        "The library opens at ten. Felix arrived late, so he missed the story hour. He read comics for twenty minutes instead.",
        &["When does the library open?", "How long did he read comics?", "How long did Felix miss the story hour?"],
    );
    assert!(a[0].contains("at ten"), "{a:?}");
    assert!(a[1].contains("for twenty minutes"), "{a:?}");
    // CONTROL: no duration was stated for that event.
    assert!(!a[2].contains("minutes"), "{a:?}");

    let a = ask(
        lex,
        "Nadia knitted a scarf for her brother. She finished it in December. Her brother wore it every day.",
        &["When did she finish it?", "How often did her brother wear it?", "How often did Nadia knit?"],
    );
    assert!(a[0].contains("in december"), "{a:?}");
    assert!(a[1].contains("every day"), "{a:?}");
    assert!(!a[2].contains("every day"), "{a:?}");

    // Told in sequence with no time phrase: after what it waited "until".
    let a = ask(
        lex,
        "The fox chased the rabbit into a hole. The rabbit hid there until the fox left. Then it came out slowly.",
        &["When did the rabbit come out?", "When did the fox leave?"],
    );
    assert!(a[0].contains("after the fox left"), "{a:?}");
    assert!(!a[1].contains("after"), "{a:?}");
}

fn places_beneficiaries_and_counts_come_from_the_event(lex: &Lexicon) {
    let a = ask(
        lex,
        "The fox chased the rabbit into a hole. The rabbit hid there until the fox left. Then it came out slowly.",
        &["Where did the rabbit go?", "Where did the rabbit hide?", "Where did the fox go?"],
    );
    assert!(a[0].contains("into a hole"), "{a:?}");
    // "there" is the place named before it.
    assert!(a[1].contains("hole"), "{a:?}");
    // CONTROL: where the fox went is never said.
    assert!(!a[2].contains("hole"), "{a:?}");

    let a = ask(
        lex,
        "Priya baked a cake for her grandmother's birthday. She forgot to add sugar, so the cake tasted bland. Her grandmother laughed and ate two slices anyway.",
        &["Who was the cake for?", "How many slices did her grandmother eat?", "Who was the pie for?", "How many cakes did Priya eat?"],
    );
    assert!(a[0].contains("grandmother"), "{a:?}");
    assert!(a[1].contains("two"), "{a:?}");
    assert!(!a[2].contains("grandmother"), "{a:?}");
    assert!(!a[3].contains("two"), "{a:?}");

    // A place adverb, and a recipient's count that is the transfer, not a total.
    let a = ask(lex, "Leah arrived early, so she waited outside. Then she went home.", &["Where did Leah wait?"]);
    assert!(a[0].contains("outside"), "{a:?}");
    let a = ask(
        lex,
        "Marco had ten stickers. He gave four to his friend and lost one on the bus.",
        &["How many stickers did his friend get?", "How many stickers does Marco have now?"],
    );
    assert!(a[0].contains('4'), "{a:?}");
    assert!(a[1].contains('5'), "{a:?}");

    // Left somewhere: the thing is there, before anyone was placed.
    let a = ask(lex, "Tomas left his keys in the kitchen. Then he walked to the garden.", &["Where are the keys?", "Where is Tomas?"]);
    assert!(a[0].contains("kitchen"), "{a:?}");
    assert!(a[1].contains("garden"), "{a:?}");
}

fn subject_questions_reasons_and_references(lex: &Lexicon) {
    let a = ask(
        lex,
        "The dog chased the cat up a tree. The cat stayed there until the dog fell asleep. Then it climbed down quietly.",
        &["What chased the cat?", "What does \"it\" refer to?", "When did the cat climb down?"],
    );
    assert!(a[0].contains("the dog"), "{a:?}");
    assert!(a[1].contains("the cat"), "{a:?}");
    // The capital that opened a sentence is not a typed capital.
    assert!(a[2].contains("after the dog fell asleep"), "{a:?}");

    // A relative clause on the subject is not the clause's verb.
    let a = ask(
        lex,
        "The bakery closed early because the oven broke. Customers who came in the afternoon found a sign on the door.",
        &["What did customers find?", "Why did the bakery close early?"],
    );
    assert!(a[0].contains("a sign"), "{a:?}");
    assert!(a[1].contains("oven"), "{a:?}");

    // "so" states the cause; a yes is earned by an event, a no by a negated one.
    let a = ask(
        lex,
        "Felix arrived late, so he missed the story hour. He did not eat lunch.",
        &["Why did Felix miss the story hour?", "Did Felix miss the story hour?", "Did Felix eat lunch?", "Did Felix miss the bus?"],
    );
    assert!(a[0].contains("because felix arrived late"), "{a:?}");
    assert!(a[1].starts_with("yes"), "{a:?}");
    assert!(a[2].starts_with("no"), "{a:?}");
    assert!(!a[3].starts_with("yes") && !a[3].starts_with("no"), "{a:?}");
}

fn a_missed_question_keeps_the_passage(lex: &Lexicon) {
    let a = ask(
        lex,
        "Priya baked a cake for her grandmother's birthday. She forgot to add sugar, so the cake tasted bland. Her grandmother laughed and ate two slices anyway.",
        &["Did the cake have frosting?", "What did Priya bake?"],
    );
    assert!(a[1].contains("a cake"), "{a:?}");
}

fn a_third_person_story_is_a_passage_and_chat_is_not(lex: &Lexicon) {
    let v = Validator::new(lex);
    let (mut ctx, mut mind) = (Context::new(), Mind::new());
    let r = reply_with_mind(&mut ctx, &mut mind, lex, &v, "The dog chased the cat up a tree. The cat stayed there.");
    assert!(r.starts_with("I've read the passage"), "{r}");
    assert_eq!(mind.memory().event_count(), 0, "a story is not the user's events");
    // CONTROL: the speaker's own news stays a statement.
    let (mut ctx, mut mind) = (Context::new(), Mind::new());
    let r = reply_with_mind(&mut ctx, &mut mind, lex, &v, "My brother went home. He was tired.");
    assert!(!r.starts_with("I've read the passage"), "{r}");
}
