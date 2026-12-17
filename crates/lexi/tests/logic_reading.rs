//! The LOGIC readers — quantifiers and syllogisms (src/answer/reading/
//! logic.rs) and word problems (quantities.rs) — on held-out passages, none
//! of them in the grade-5 benchmark. Each Yes or No is paired with a control
//! where the same words must NOT earn one: a member of another kind, the
//! converse of a rule, "some" (which does not say "not all"), a receiver
//! whose starting count was never given.
use lexi::answer::{Context, Mind, reply_with_mind};
use lexicon_grammaticae::{Lexicon, Validator, init_patterns};

#[test]
fn logic_readers() {
    let mut lex = Lexicon::new();
    lex.load_all();
    init_patterns(&mut lex);
    let cases: &[(&str, fn(&Lexicon))] = &[
        ("a_rule_applies_to_its_members_only", a_rule_applies_to_its_members_only),
        ("modus_tollens_needs_a_contradiction", modus_tollens_needs_a_contradiction),
        ("quantifiers_follow_the_square_of_opposition", quantifiers_follow_the_square_of_opposition),
        ("a_negated_fact_answers_no", a_negated_fact_answers_no),
        ("word_problems_keep_a_ledger", word_problems_keep_a_ledger),
        ("owners_with_verb_readings", owners_with_verb_readings),
        ("an_unstated_count_is_not_zero", an_unstated_count_is_not_zero),
        ("an_elided_unit_is_the_owners_only_one", an_elided_unit_is_the_owners_only_one),
        ("an_unapplied_change_is_not_the_old_count", an_unapplied_change_is_not_the_old_count),
    ];
    let failed: Vec<&str> = cases
        .iter()
        .filter(|(_, case)| std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| case(&lex))).is_err())
        .map(|(name, _)| *name)
        .collect();
    assert!(failed.is_empty(), "failed: {failed:?}");
}

fn ask(lex: &Lexicon, text: &str, questions: &[&str]) -> Vec<String> {
    let v = Validator::new(lex);
    let (mut ctx, mut mind) = (Context::new(), Mind::new());
    reply_with_mind(&mut ctx, &mut mind, lex, &v, text);
    questions
        .iter()
        .map(|q| reply_with_mind(&mut ctx, &mut mind, lex, &v, q).to_lowercase())
        .collect()
}

fn undecided(a: &str) -> bool {
    !a.starts_with("yes") && !a.starts_with("no")
}

fn a_rule_applies_to_its_members_only(lex: &Lexicon) {
    let a = ask(lex, "All cats have whiskers. Tom is a cat.", &["Does Tom have whiskers?"]);
    assert!(a[0].starts_with("yes"), "{}", a[0]);
    let a = ask(lex, "No birds have teeth. A parrot is a bird.", &["Does a parrot have teeth?"]);
    assert!(a[0].starts_with("no"), "{}", a[0]);
    let a = ask(lex, "Every player on the team wears a helmet. Nico is a player on the team.", &["Does Nico wear a helmet?"]);
    assert!(a[0].starts_with("yes"), "{}", a[0]);
    // Control: Rex is not said to be a cat, so the rule says nothing of him.
    let a = ask(lex, "All cats have whiskers. Rex is a dog.", &["Does Rex have whiskers?"]);
    assert!(undecided(&a[0]), "{}", a[0]);
}

/// A thing with five sides is not a triangle; a thing with three sides is
/// not thereby one either (affirming the consequent), so that stays open.
fn modus_tollens_needs_a_contradiction(lex: &Lexicon) {
    let a = ask(lex, "All triangles have three sides. This shape has five sides.", &["Is this shape a triangle?"]);
    assert!(a[0].starts_with("no"), "{}", a[0]);
    let a = ask(lex, "All triangles have three sides. This shape has three sides.", &["Is this shape a triangle?"]);
    assert!(undecided(&a[0]), "{}", a[0]);
}

fn quantifiers_follow_the_square_of_opposition(lex: &Lexicon) {
    let a = ask(lex, "Some of the cookies are burnt. The rest are fine.", &["Are all of the cookies burnt?"]);
    assert!(a[0].starts_with("no"), "{}", a[0]);
    let a = ask(lex, "None of the birds were singing.", &["Was any bird singing?"]);
    assert!(a[0].starts_with("no"), "{}", a[0]);
    let a = ask(lex, "Every dog in the park was wearing a collar.", &["Was any dog without a collar?"]);
    assert!(a[0].starts_with("no"), "{}", a[0]);
    let a = ask(lex, "Not all fruits are sweet.", &["Are all fruits sweet?"]);
    assert!(a[0].starts_with("no"), "{}", a[0]);
    // Control: "some are burnt" does not say the others are not.
    let a = ask(lex, "Some of the cookies are burnt.", &["Are all of the cookies burnt?"]);
    assert!(undecided(&a[0]), "{}", a[0]);
}

fn a_negated_fact_answers_no(lex: &Lexicon) {
    let a = ask(lex, "Lily did not eat the cake. She ate an apple.", &["Did Lily eat the cake?"]);
    assert!(a[0].starts_with("no"), "{}", a[0]);
}

/// The reply is the bare answer — the passage's own numbers are the wrong
/// answers — and "why?" shows the working.
fn word_problems_keep_a_ledger(lex: &Lexicon) {
    let a = ask(lex, "Ben had 20 marbles. He lost 6 marbles.", &["How many marbles does Ben have now?", "Why?"]);
    assert_eq!(a[0], "14.");
    assert!(a[1].contains("20 - 6 = 14"), "{}", a[1]);
    let a = ask(lex, "There are 3 bags. Each bag holds 5 apples.", &["How many apples are there in all?"]);
    assert_eq!(a[0], "15.");
    let a = ask(lex, "A cake is cut into 10 pieces. Jo eats 2 pieces and Kim eats 3 pieces.", &["How many pieces are left?"]);
    assert_eq!(a[0], "5.");
    let a = ask(lex, "Ava has 4 fewer shells than Mia. Mia has 11 shells.", &["How many shells does Ava have?"]);
    assert_eq!(a[0], "7.");
    let a = ask(lex, "A van has 12 seats. 5 children are sitting in the van.", &["How many seats are empty?"]);
    assert_eq!(a[0], "7.");
    let a = ask(lex, "Bo had 2 cards. Ann had 8 cards. She gave 3 cards to Bo.", &["How many cards does Bo have?"]);
    assert_eq!(a[0], "5.");
}

/// Ann gave Bo 3 cards, but how many Bo had before was never said: Bo's
/// count is unknown, not 3. Likewise for someone never counted at all.
fn an_unstated_count_is_not_zero(lex: &Lexicon) {
    let a = ask(lex, "Ann had 8 cards. She gave 3 cards to Bo.", &["How many cards does Bo have?", "How many cards does Ann have?"]);
    assert!(!a[0].starts_with('3'), "{}", a[0]);
    assert_eq!(a[1], "5.");
    let a = ask(lex, "Ben had 20 marbles. He lost 6 marbles.", &["How many marbles does Sam have?"]);
    assert!(!a[0].chars().next().is_some_and(|c| c.is_ascii_digit()), "{}", a[0]);
}

fn owners_with_verb_readings(lex: &Lexicon) {
    let answers = ask(
        lex,
        "Mark had 20 shells. Rose had 3 shells. Mark gave 6 shells to Rose.",
        &[
            "How many shells does Mark have?",
            "Why?",
            "How many shells does Rose have?",
            "How many shells does Chase have?",
        ],
    );
    assert_eq!(answers[0], "14.");
    assert!(answers[1].contains("20 - 6 = 14"));
    assert_eq!(answers[2], "9.");
    assert!(!answers[3].chars().next().is_some_and(|c| c.is_ascii_digit()));
}

/// "He gives 2 to Ann" leaves the noun out; it is whatever he is counted in.
/// Found in a chat session, where the change was skipped and the reply was
/// the count BEFORE it ("5.").
fn an_elided_unit_is_the_owners_only_one(lex: &Lexicon) {
    let a = ask(lex, "Tom has 5 apples. He gives 2 to Ann.", &["How many apples does Tom have?"]);
    assert_eq!(a[0], "3.");
    let a = ask(lex, "Ann has 4 apples. Tom has 5 apples. He gives 2 to Ann.", &["How many apples does Ann have?"]);
    assert_eq!(a[0], "6.");
    let a = ask(lex, "Tom has 5 apples. He eats 2.", &["How many apples does Tom have?"]);
    assert_eq!(a[0], "3.");
    let a = ask(lex, "Tom has 5 apples. He gave 2 of them to Ann.", &["How many apples does Tom have?"]);
    assert_eq!(a[0], "3.");
    let a = ask(lex, "A pizza is cut into 8 slices. Tom eats 3.", &["How many slices are left?"]);
    assert_eq!(a[0], "5.");
    // "N more" with no "than" is an addition, not a comparison.
    let a = ask(lex, "Tom has 5 apples. He buys 4 more.", &["How many apples does Tom have?"]);
    assert_eq!(a[0], "9.");
}

/// A change that happened but cannot be applied — two kinds of thing, and
/// "2" names neither — makes the count UNKNOWN. Reporting the old count
/// would be a confident wrong answer.
fn an_unapplied_change_is_not_the_old_count(lex: &Lexicon) {
    let a = ask(lex, "Tom has 5 apples and 3 pears. He gives 2 to Ann.", &["How many apples does Tom have?"]);
    assert!(!a[0].chars().next().is_some_and(|c| c.is_ascii_digit()), "{}", a[0]);
}
