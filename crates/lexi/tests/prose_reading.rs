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
