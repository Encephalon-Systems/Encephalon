//! Whole TURNS, as typed — the failures found by holding a conversation with
//! the `lexi` binary, each paired with a control. `reply_to_turn` is what the
//! binary calls; `reply_with_mind` answers one move.
use lexi::answer::{reply_to_turn, Context, Mind};
use lexicon_grammaticae::{init_patterns, Lexicon, Validator};

#[test]
fn turns() {
    let mut lex = Lexicon::new();
    lex.load_all();
    init_patterns(&mut lex);
    let cases: &[(&str, fn(&Lexicon))] = &[
        ("a_passage_and_its_question_in_one_turn", a_passage_and_its_question_in_one_turn),
        ("a_greeting_is_its_own_move", a_greeting_is_its_own_move),
        ("a_name_ends_at_the_next_clause", a_name_ends_at_the_next_clause),
        ("is_called_names_a_possession", is_called_names_a_possession),
        ("a_names_gender_yields_to_the_pronoun", a_names_gender_yields_to_the_pronoun),
        ("a_reject_says_why", a_reject_says_why),
        ("an_introduction_and_an_occupation", an_introduction_and_an_occupation),
        ("a_taught_name_answers_who", a_taught_name_answers_who),
        ("an_exclamation_is_not_a_question", an_exclamation_is_not_a_question),
        ("reminders_are_scheduled_and_recalled", reminders_are_scheduled_and_recalled),
        ("prose_objects_and_order", prose_objects_and_order),
        ("arithmetic_in_words", arithmetic_in_words),
        ("some_does_not_settle_all", some_does_not_settle_all),
        ("remember_me_is_answered_from_memory", remember_me_is_answered_from_memory),
        ("feeling_today_is_a_statement", feeling_today_is_a_statement),
        ("a_concept_is_explained_not_dumped", a_concept_is_explained_not_dumped),
        ("have_a_dog_named_is_a_naming", have_a_dog_named_is_a_naming),
        ("a_taught_name_is_not_the_word", a_taught_name_is_not_the_word),
        ("a_kind_of_chains_to_the_kind", a_kind_of_chains_to_the_kind),
        ("questions_about_lexi_itself", questions_about_lexi_itself),
        ("a_help_request_is_answered_by_what_follows", a_help_request_is_answered_by_what_follows),
        ("a_word_problem_in_one_sentence", a_word_problem_in_one_sentence),
        ("is_this_sentence_correct", is_this_sentence_correct),
        ("conversation_small_fixes", conversation_small_fixes),
        ("a_greeting_with_a_comma_keeps_the_rest", a_greeting_with_a_comma_keeps_the_rest),
        ("an_appositive_name_is_its_own_fact", an_appositive_name_is_its_own_fact),
        ("an_opinion_question_is_not_a_faculty_question", an_opinion_question_is_not_a_faculty_question),
        ("a_mention_in_quotes_is_the_word", a_mention_in_quotes_is_the_word),
        ("give_me_a_synonym", give_me_a_synonym),
        ("embedded_time_and_date_questions", embedded_time_and_date_questions),
        ("dislikes_are_remembered", dislikes_are_remembered),
        ("prices_add_up", prices_add_up),
        ("an_invented_past_is_named", an_invented_past_is_named),
        ("a_description_needs_mass_objects", a_description_needs_mass_objects),
    ];
    let failed: Vec<&str> = cases
        .iter()
        .filter(|(_, case)| std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| case(&lex))).is_err())
        .map(|(name, _)| *name)
        .collect();
    assert!(failed.is_empty(), "failed: {failed:?}");
}

/// Play `turns` against a fresh mind; the replies, lowercased.
fn talk(lex: &Lexicon, turns: &[&str]) -> Vec<String> {
    let v = Validator::new(lex);
    let (mut ctx, mut mind) = (Context::new(), Mind::new());
    turns
        .iter()
        .map(|t| reply_to_turn(&mut ctx, &mut mind, lex, &v, t).to_lowercase())
        .collect()
}

fn a_passage_and_its_question_in_one_turn(lex: &Lexicon) {
    let r = talk(lex, &["Mary went to the kitchen. John went to the garden. Mary picked up the apple. Where is the apple?"]);
    assert!(r[0].contains("kitchen"), "{}", r[0]);
    let r = talk(lex, &["Sara had 12 stickers. She gave 5 stickers to her friend. How many stickers does Sara have now?"]);
    assert_eq!(r[0], "7.");
    let r = talk(lex, &["Jupiter is bigger than Earth. Earth is bigger than Mars. Is Jupiter bigger than Mars?"]);
    assert!(r[0].starts_with("yes"), "{}", r[0]);
    // Control: a passage alone is still read, not split.
    let r = talk(lex, &["Mary went to the kitchen. Mary picked up the apple.", "Where is the apple?"]);
    assert!(r[0].contains("read the passage"), "{}", r[0]);
    assert!(r[1].contains("kitchen"), "{}", r[1]);
    // Control: one sentence is never touched.
    let r = talk(lex, &["What is 17 times 23?"]);
    assert!(r[0].contains("391"), "{}", r[0]);
}

fn a_greeting_is_its_own_move(lex: &Lexicon) {
    let r = talk(lex, &["Hello! My name is Sam.", "What is my name?"]);
    assert!(r[0].starts_with("hello!") && r[0].contains("nice to meet you, sam"), "{}", r[0]);
    assert_eq!(r[1], "you're sam.");
}

fn a_name_ends_at_the_next_clause(lex: &Lexicon) {
    let r = talk(lex, &["My name is Sam and I love astronomy.", "What is my name?"]);
    assert!(r[0].contains("nice to meet you, sam.") && r[0].contains("astronomy"), "{}", r[0]);
    assert_eq!(r[1], "you're sam.");
    // Restating the same name is not a correction.
    let r = talk(lex, &["My name is Sam.", "My name is Sam."]);
    assert!(!r[1].contains("i had you as"), "{}", r[1]);
}

fn is_called_names_a_possession(lex: &Lexicon) {
    let r = talk(lex, &["My cat is called Luna.", "What is my cat called?", "What is my cat's name?"]);
    assert!(r[1].contains("luna") && r[2].contains("luna"), "{r:?}");
    // Control: a CLASS is not a name.
    let r = talk(lex, &["A fern is called a plant.", "What is a fern called?"]);
    assert!(!r[0].contains("named"), "{}", r[0]);
}

fn a_names_gender_yields_to_the_pronoun(lex: &Lexicon) {
    let r = talk(lex, &["Sam is happy. She smiled at her friend.", "Who smiled?"]);
    assert_eq!(r[1], "sam.");
    // Controls: strict agreement still decides, and a LEXICAL gender never yields.
    let r = talk(lex, &["Sam met Mary. She smiled at him.", "Who smiled?"]);
    assert_eq!(r[1], "mary.");
    let r = talk(lex, &["The man was happy. She smiled at her friend.", "Who smiled?"]);
    assert!(!r[1].contains("man"), "{}", r[1]);
}

fn a_reject_says_why(lex: &Lexicon) {
    let r = talk(lex, &["Him went to the store."]);
    assert!(r[0].contains("object pronoun") && r[0].contains("he went to the store"), "{}", r[0]);
    let r = talk(lex, &["Sam is happy. Him went to the store."]);
    assert!(r[0].contains("him went to the store") && r[0].contains("object pronoun"), "{}", r[0]);
    let r = talk(lex, &["Colorless green ideas sleep furiously."]);
    assert!(!r[0].contains("unfamiliar"), "{}", r[0]);
}

fn an_introduction_and_an_occupation(lex: &Lexicon) {
    let r = talk(lex, &["Hi there! I'm Priya and I work as a nurse.", "What is my name?", "What do I do for work?"]);
    assert!(r[0].contains("priya") && r[0].contains("nurse"), "{}", r[0]);
    assert_eq!(r[1], "you're priya.");
    assert_eq!(r[2], "you're a nurse.");
    // Control: an interest after the name is still answered as one move.
    let r = talk(lex, &["I'm Priya and I like painting."]);
    assert!(r[0].contains("painting"), "{}", r[0]);
    // Control: not every "I am a …" is an occupation.
    let r = talk(lex, &["I am a bit tired.", "What do I do?"]);
    assert!(!r[1].starts_with("you're a"), "{}", r[1]);
}

fn a_taught_name_answers_who(lex: &Lexicon) {
    let r = talk(lex, &["My brother is called Arjun.", "Who is Arjun?"]);
    assert_eq!(r[1], "arjun is your brother.");
    // An untaught name is admitted, never defined by a placeholder gloss.
    let r = talk(lex, &["Who is Arjun?"]);
    assert!(!r[0].contains("thing or concept"), "{}", r[0]);
}

fn an_exclamation_is_not_a_question(lex: &Lexicon) {
    let r = talk(lex, &["What a beautiful day it is!"]);
    assert_eq!(r[0], "it does sound like a beautiful day!");
    // Control: a real what-question still asks.
    let r = talk(lex, &["What is a day?"]);
    assert!(r[0].contains("time"), "{}", r[0]);
}

fn reminders_are_scheduled_and_recalled(lex: &Lexicon) {
    let r = talk(lex, &["Remind me to call John tomorrow.", "What do I need to do tomorrow?"]);
    assert!(r[0].starts_with("i'll remind you to call john"), "{}", r[0]);
    assert!(r[1].contains("call john"), "{}", r[1]);
    let r = talk(lex, &["Remind me to call my mom tomorrow."]);
    assert!(r[0].contains("call your mom"), "{}", r[0]);
}

fn prose_objects_and_order(lex: &Lexicon) {
    let story = "Lily planted seeds in the spring. She watered them every day. By summer, tall sunflowers grew in her garden.";
    let r = talk(lex, &[story, "What did Lily plant?", "What happened first?"]);
    assert_eq!(r[1], "seeds.");
    assert!(r[2].contains("planted seeds"), "{}", r[2]);
}

fn arithmetic_in_words(lex: &Lexicon) {
    let r = talk(lex, &["Ben has 3 red balls and 4 blue balls. How many balls does Ben have?"]);
    assert!(r[0].ends_with("7."), "{}", r[0]);
    let r = talk(lex, &["Ben has 3 red balls and 4 blue balls. How many blue balls does Ben have?"]);
    assert!(r[0].ends_with("4."), "{}", r[0]);
    // Controls: the benchmark shapes are unchanged.
    let r = talk(lex, &["Sara had 12 stickers. She gave 5 stickers to her friend. How many stickers does Sara have now?"]);
    assert_eq!(r[0], "7.");
    let r = talk(lex, &["What is 15% of 80?"]);
    assert!(r[0].ends_with("= 12"), "{}", r[0]);
    let r = talk(lex, &["If x + 5 = 12, what is x?"]);
    assert_eq!(r[0], "x = 7");
}

fn some_does_not_settle_all(lex: &Lexicon) {
    let r = talk(lex, &["Some students are tall. Are all students tall?"]);
    assert!(r[0].contains("can't tell"), "{}", r[0]);
    let r = talk(lex, &["All students are tall. Are all students tall?"]);
    assert!(r[0].starts_with("yes"), "{}", r[0]);
}

/// Found talking to Lexi: right after "My name is Maya.", "Do you remember
/// me?" answered "No — I don't remember across turns", and "Do you know who I
/// am?" answered "My name." (the prose reader, over the name statement).
fn remember_me_is_answered_from_memory(lex: &Lexicon) {
    let r = talk(lex, &["My name is Maya.", "Do you remember me?", "Do you know who I am?"]);
    assert!(r[1].starts_with("yes") && r[1].contains("maya"), "{}", r[1]);
    assert!(r[2].contains("maya"), "{}", r[2]);
    // With no name taught, say so rather than claim to know.
    let r = talk(lex, &["Do you remember me?"]);
    assert!(!r[0].starts_with("yes") && !r[0].starts_with("no —"), "{}", r[0]);
    // Memory is the one faculty Lexi has; it must not deny it.
    let r = talk(lex, &["Can you remember things?"]);
    assert!(r[0].starts_with("yes"), "{}", r[0]);
    let r = talk(lex, &["Can you think?"]);
    assert!(r[0].starts_with("no"), "{}", r[0]);
}

/// "I feel sad today." was rejected while "I feel sad." drew a follow-up.
fn feeling_today_is_a_statement(lex: &Lexicon) {
    let r = talk(lex, &["I feel sad today."]);
    assert!(!r[0].contains("doesn't parse"), "{}", r[0]);
}

/// "What is a wolf?" used to print every sense — the VERB first ("eat greedily
/// and quickly") — plus four relation lists. Now a short explanation, the full
/// entry kept for "why?".
fn a_concept_is_explained_not_dumped(lex: &Lexicon) {
    let r = talk(lex, &["What is a wolf?", "why?"]);
    // The noun sense, both noun glosses merged, the taxonomy and a property.
    assert!(r[0].starts_with("a wolf is a wild carnivorous mammal of the dog family that hunts in packs."), "{}", r[0]);
    assert!(r[0].contains("kind of canine") && r[0].contains("like all mammals"), "{}", r[0]);
    for dump in ["eat greedily", "synonyms", "broader", "(noun)", "devour"] {
        assert!(!r[0].contains(dump), "{dump}: {}", r[0]);
    }
    // The full entry is the evidence.
    assert!(r[1].contains("from the dictionary") && r[1].contains("eat greedily"), "{}", r[1]);
    // An uncountable noun takes no article; a plural finds its singular.
    let r = talk(lex, &["What is courage?", "tell me about whales"]);
    assert!(r[0].starts_with("courage is the ability"), "{}", r[0]);
    assert!(r[1].starts_with("a whale is a very large marine mammal"), "{}", r[1]);
    // Controls: "define" still asks which sense, science keeps its table, and
    // a knowledge-pack answer is untouched.
    let r = talk(lex, &["define wolf", "What is helium?", "What is a hammer?"]);
    assert!(r[0].contains("which meaning"), "{}", r[0]);
    assert!(r[1].contains("element 2"), "{}", r[1]);
    assert_eq!(r[2], "a hammer is a hand tool.");
}

// ---- the 2026-12-17 conversation (two sessions with the binary) -----------

fn have_a_dog_named_is_a_naming(lex: &Lexicon) {
    let v = Validator::new(lex);
    let (mut ctx, mut mind) = (Context::new(), Mind::new());
    reply_to_turn(&mut ctx, &mut mind, lex, &v, "I have a dog named Biscuit.");
    // Raw case: the reply opens a sentence, so "Your", not "your".
    let r = reply_to_turn(&mut ctx, &mut mind, lex, &v, "What is my dog called?");
    assert_eq!(r, "Your dog's name is Biscuit.");
    // Control: "named after" a lowercase thing is no naming.
    let r = talk(lex, &["I have a friend named after a saint.", "What is my friend called?"]);
    assert!(!r[1].contains("saint"), "{}", r[1]);
}

fn a_taught_name_is_not_the_word(lex: &Lexicon) {
    let r = talk(lex, &["I have a dog named Biscuit.", "Biscuit likes to chase squirrels."]);
    assert!(!r[1].contains("doesn't add up"), "{}", r[1]);
    // Controls: the word itself, uncapitalised, is still the food — and an
    // untaught word is still objected to.
    let r = talk(lex, &["I have a dog named Biscuit.", "The biscuit likes to sing."]);
    assert!(r[1].contains("doesn't add up"), "{}", r[1]);
    let r = talk(lex, &["The rock sleeps."]);
    assert!(r[0].contains("doesn't add up"), "{}", r[0]);
}

fn a_kind_of_chains_to_the_kind(lex: &Lexicon) {
    let r = talk(lex, &["A gizmo is a kind of widget.", "Widgets are small.", "Is a gizmo small?"]);
    assert!(r[2].starts_with("yes"), "{}", r[2]);
    let r = talk(lex, &["Gadgets are a type of device.", "Devices are useful.", "Is a gadget useful?"]);
    assert!(r[2].starts_with("yes"), "{}", r[2]);
    // A direct answer says Yes too.
    let r = talk(lex, &["Widgets are small.", "Is a widget small?"]);
    assert!(r[1].starts_with("yes"), "{}", r[1]);
}

fn questions_about_lexi_itself(lex: &Lexicon) {
    let r = talk(lex, &["What's your favorite color?", "Tell me a joke."]);
    assert!(r[0].contains("favourites"), "{}", r[0]);
    assert!(!r[1].contains("valid statement"), "{}", r[1]);
    assert!(r[1].contains("comma"), "{}", r[1]);
}

fn a_help_request_is_answered_by_what_follows(lex: &Lexicon) {
    let r = talk(lex, &["Can you help me with some math? What is 15 percent of 80?"]);
    // Not just "12": the help text's own example is "what is 12 * 7".
    assert!(r[0].contains("= 12") && !r[0].starts_with("try"), "{}", r[0]);
    // Control: a bare request still gets the help text.
    let r = talk(lex, &["Can you help me?"]);
    assert!(r[0].starts_with("try"), "{}", r[0]);
}

fn a_word_problem_in_one_sentence(lex: &Lexicon) {
    let r = talk(lex, &["If I have 12 apples and give 5 to my sister, how many do I have left?"]);
    assert_eq!(r[0], "7.");
    let r = talk(lex, &["If she has 10 marbles and loses 3, how many marbles does she have?"]);
    assert_eq!(r[0], "7.");
    // Controls: an unnamed unit with two units is ambiguous, and so is
    // "she" among two named owners.
    let r = talk(lex, &["I have 3 red balls and 4 blue cards. How many do I have?"]);
    assert_ne!(r[0], "3.");
    assert_ne!(r[0], "4.");
    let r = talk(lex, &["Ann has 10 marbles. Bo has 4 cards. How many cards does she have?"]);
    assert_ne!(r[0], "4.");
    // "cards" is also a verb: the second count was dropped.
    let r = talk(lex, &["Tom has 3 red balls and 4 blue cards. How many cards does Tom have?"]);
    assert_eq!(r[0], "4.");
}

fn is_this_sentence_correct(lex: &Lexicon) {
    let r = talk(lex, &["Is this sentence correct: me and him went to the store?"]);
    assert!(r[0].starts_with("no"), "{}", r[0]);
    assert!(r[0].contains("he and i went to the store"), "{}", r[0]);
    let r = talk(lex, &["Is this grammatical: She has eaten the cake."]);
    assert!(r[0].starts_with("yes"), "{}", r[0]);
}

fn conversation_small_fixes(lex: &Lexicon) {
    let r = talk(lex, &["Remind me to call my mom tomorrow.", "What do I need to do tomorrow?"]);
    assert!(r[1].contains("call your mom"), "{}", r[1]);
    let r = talk(lex, &["Had I known, I would have come."]);
    assert!(!r[0].contains("can't answer"), "{}", r[0]);
    // Control: an inverted question is still a question.
    let r = talk(lex, &["Had you seen it?"]);
    assert!(!r[0].contains("valid statement"), "{}", r[0]);
    let r = talk(lex, &["My name is Sam.", "Do you remember my name?"]);
    assert!(r[1].contains("sam"), "{}", r[1]);
}

fn a_greeting_with_a_comma_keeps_the_rest(lex: &Lexicon) {
    let r = talk(lex, &[
        "Hey Lexi, I'm Marcus. I'm a teacher and I live in Chicago.",
        "Where do I live?",
        "What do I do for a living?",
        "What is my name?",
    ]);
    assert!(r[0].contains("marcus"), "{}", r[0]);
    assert!(!r[0].contains("why are you"), "{}", r[0]);
    assert!(r[1].contains("chicago"), "{}", r[1]);
    assert!(r[2].contains("teacher"), "{}", r[2]);
    assert!(r[3].contains("marcus"), "{}", r[3]);
    // Control: narration about the speaker is still one passage, not a list
    // of facts acknowledged one by one.
    let r = talk(lex, &["I went to the store. I bought milk."]);
    assert_eq!(r[0].lines().count(), 1, "{}", r[0]);
}

fn an_appositive_name_is_its_own_fact(lex: &Lexicon) {
    let r = talk(lex, &[
        "My sister Elena is a doctor.",
        "What does my sister do?",
        "Who is Elena?",
        "What is my sister's name?",
    ]);
    assert!(r[1].contains("doctor"), "{}", r[1]);
    assert!(r[2].contains("sister") && r[2].contains("doctor"), "{}", r[2]);
    assert!(r[3].contains("elena"), "{}", r[3]);
}

fn an_opinion_question_is_not_a_faculty_question(lex: &Lexicon) {
    let r = talk(lex, &[
        "Why do you think people get stressed?",
        "Do you think it will rain?",
        // A wh-question asks for a view even when what follows is short.
        "What do you think of dogs?",
    ]);
    for reply in &r {
        assert!(!reply.starts_with("no — i don't think"), "{reply}");
        assert!(reply.contains("opinions"), "{reply}");
    }
    // Control: the faculty question itself.
    let r = talk(lex, &["Can you think?"]);
    assert!(r[0].starts_with("no — i don't think"), "{}", r[0]);
}

fn a_mention_in_quotes_is_the_word(lex: &Lexicon) {
    let r = talk(lex, &["What does \"ubiquitous\" mean?"]);
    assert!(r[0].contains("everywhere"), "{}", r[0]);
    // Control: a quoted SENTENCE stays a sentence, and the request's own
    // question mark outside the quotes is not part of it.
    let r = talk(lex, &["Is this sentence correct: \"The cats is sleeping.\"?"]);
    assert!(r[0].starts_with("no"), "{}", r[0]);
    assert!(r[0].contains("“the cats is sleeping.”"), "{}", r[0]);
}

fn give_me_a_synonym(lex: &Lexicon) {
    let r = talk(lex, &["Give me a synonym for big."]);
    assert!(r[0].contains("large"), "{}", r[0]);
}

fn embedded_time_and_date_questions(lex: &Lexicon) {
    let r = talk(lex, &["Do you know what time it is?", "Can you tell me what day it is?"]);
    assert!(r[0].starts_with("it's"), "{}", r[0]);
    assert!(r[1].starts_with("today is"), "{}", r[1]);
}

fn dislikes_are_remembered(lex: &Lexicon) {
    let r = talk(lex, &[
        "I don't like broccoli.",
        "I hate spiders.",
        "What did I say I don't like?",
        "Do I like broccoli?",
    ]);
    assert!(r[2].contains("broccoli") && r[2].contains("spiders"), "{}", r[2]);
    assert!(r[3].starts_with("no"), "{}", r[3]);
    // Control: a dislike of a SITUATION is not a thing to prefer instead of.
    let r = talk(lex, &["I don't like it when it rains.", "What do I dislike?"]);
    assert!(!r[0].contains("instead of"), "{}", r[0]);
    assert!(!r[1].contains("rains"), "{}", r[1]);
}

fn prices_add_up(lex: &Lexicon) {
    let r = talk(lex, &["I bought 3 notebooks for 2 dollars each. How much did I spend?"]);
    assert!(r[0].ends_with("6 dollars."), "{}", r[0]);
    let r = talk(lex, &["Sam bought 4 pens at 3 dollars each and 2 pads at 1 dollar each. How much did Sam spend?"]);
    assert_eq!(r[0], "14 dollars.");
    let r = talk(lex, &["Sam bought 4 pens at 3 dollars each. He bought a book for 5 dollars. How much did Sam spend?"]);
    assert_eq!(r[0], "17 dollars.");
    // Controls: two currencies do not add, an unpriced item makes the total
    // unknown, and an unpriced purchase has no cost at all.
    for passage in [
        "Ana bought a hat for 7 dollars and a scarf for 3 euros. How much did Ana spend?",
        "Ana bought a hat for 7 dollars and a red scarf. How much did Ana spend?",
        "Sam bought 4 pens. How much did Sam spend?",
    ] {
        let r = talk(lex, &[passage]);
        assert!(!r[0].contains("dollars."), "{passage} -> {}", r[0]);
    }
}

fn an_invented_past_is_named(lex: &Lexicon) {
    let r = talk(lex, &["Yesterday I goed to the store."]);
    assert!(r[0].contains("went"), "{}", r[0]);
    // Control: a real word the lexicon lacks is still just unfamiliar.
    let r = talk(lex, &["The glorbed cat sat."]);
    assert!(r[0].contains("don't know the word"), "{}", r[0]);
}

fn a_description_needs_mass_objects(lex: &Lexicon) {
    let r = talk(lex, &["What is a volcano?"]);
    assert!(r[0].starts_with("a volcano is"), "{}", r[0]);
}
