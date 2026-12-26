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
        ("tastes_are_answered_in_every_form", tastes_are_answered_in_every_form),
        ("the_meaning_of_a_word_is_its_definition", the_meaning_of_a_word_is_its_definition),
        ("feeling_today_is_a_statement", feeling_today_is_a_statement),
        ("a_concept_is_explained_not_dumped", a_concept_is_explained_not_dumped),
        ("an_eternity_transcript_about_animals", an_eternity_transcript_about_animals),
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
        ("an_introduction_is_remembered_as_the_name", an_introduction_is_remembered_as_the_name),
        ("more_ways_to_state_a_like", more_ways_to_state_a_like),
        ("a_shared_subject_across_and", a_shared_subject_across_and),
        ("plural_kinds_and_the_tomato", plural_kinds_and_the_tomato),
        ("facts_with_any_verb", facts_with_any_verb),
        ("generics_and_kinds_in_a_passage", generics_and_kinds_in_a_passage),
        ("how_much_money_is_left", how_much_money_is_left),
        ("echoes_keep_what_was_typed", echoes_keep_what_was_typed),
        ("a_suggestion_agrees", a_suggestion_agrees),
        ("addressing_lexi_and_describing", addressing_lexi_and_describing),
        ("a_mass_category_takes_no_article", a_mass_category_takes_no_article),
        ("comparisons_chain_across_turns", comparisons_chain_across_turns),
        ("an_agreement_reject_says_why", an_agreement_reject_says_why),
        ("a_purchase_spends_stated_money", a_purchase_spends_stated_money),
        ("a_passage_label_is_not_a_topic", a_passage_label_is_not_a_topic),
        ("facts_about_a_named_relative", facts_about_a_named_relative),
        ("a_pet_named_is_the_kind", a_pet_named_is_the_kind),
        ("an_occupation_after_a_name", an_occupation_after_a_name),
        ("a_lead_in_is_peeled", a_lead_in_is_peeled),
        ("comparisons_with_long_names_and_contradictions", comparisons_with_long_names_and_contradictions),
        ("where_from_and_what_studying", where_from_and_what_studying),
        ("who_does_and_what_kind", who_does_and_what_kind),
        ("rates_and_kinds_in_counting", rates_and_kinds_in_counting),
        ("a_weather_remark", a_weather_remark),
        ("a_pronoun_continues_the_person", a_pronoun_continues_the_person),
        ("the_users_own_deeds", the_users_own_deeds),
        ("grammar_checks_asked_politely", grammar_checks_asked_politely),
        ("a_first_person_passage", a_first_person_passage),
        ("the_speaker_in_a_syllogism", the_speaker_in_a_syllogism),
        ("agenda_and_when_and_where", agenda_and_when_and_where),
        ("tenth_session_fixes", tenth_session_fixes),
        ("eleventh_session_fixes", eleventh_session_fixes),
        ("the_apes_are_apes", the_apes_are_apes),
        ("a_king_is_a_ruler", a_king_is_a_ruler),
        ("a_jackass_is_a_donkey", a_jackass_is_a_donkey),
        ("a_request_to_act_online_is_declined", a_request_to_act_online_is_declined),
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
    // Found porting arithmetic to Eternity: each was a wrong answer.
    for (q, a) in [
        ("What is (2 + 3) * 4?", "(2 + 3) * 4 = 20"),        // was 2 + 3 * 4 = 14
        ("What is 10 / 0?", "10 / 0 has no value: nothing can be divided by zero."), // was = 0
        ("Is 2 + 2 = 4?", "Yes, 2 + 2 = 4 is correct."),     // was "is = 1"
        ("What is three hundred plus one?", "300 + 1 = 301"), // was "3 100 + 1"
        ("What is twenty one times two?", "21 * 2 = 42"),    // was 20 * 1 * 2
        ("9999999999 * 9999999999", "9999999999 * 9999999999 is too large for me to work out exactly."),
        ("Two plus two equals four.", "Yes, 2 + 2 = 4 is correct."),
        ("Does 2 + 2 equal 5?", "No — 4 ≠ 5, so that's not correct."),
        // Controls.
        ("2+2", "2 + 2 = 4"),
        ("What is 2 + 3 * 4?", "2 + 3 * 4 = 14"),
        ("What is 7 / 2?", "7 / 2 = 3.5"),
    ] {
        assert_eq!(lexi::answer::computed(q).as_deref(), Some(a), "{q}");
    }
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
    // Found porting this to Eternity. The LATEST name wins on every route:
    // "Do you know my name?" read memory first and said Joey.
    let r = talk(lex, &["My name is Joey.", "I am Sam.", "Do you know my name?", "Do you remember me?", "What is my name?"]);
    assert_eq!(&r[2..], ["you're sam.", "yes — you're sam.", "you're sam."]);
    // "Whats my name" skipped the introduction.
    let r = talk(lex, &["I am Joey!", "Whats my name"]);
    assert_eq!(r[1], "you're joey.");
    // An introduction with a follow-up no route reads lost the name.
    let r = talk(lex, &["I'm Joey and I like chess.", "What is my name?"]);
    assert_eq!(r[1], "you're joey.");
    // Control: a feeling is not a name.
    let r = talk(lex, &["I am Happy.", "What is my name?"]);
    assert!(r[1].starts_with("i don't know your name"), "{}", r[1]);
}

/// Found in an Eternity conversation: "Is there any kind of music you like?"
/// drew "I don't know either way.", as if asked a fact; only "do you like X"
/// was read as a question about Lexi's tastes.
/// Found exporting the dictionary to Eternity: "what is the" matched first and
/// left "meaning of courage", answered "I don't know that one".
fn the_meaning_of_a_word_is_its_definition(lex: &Lexicon) {
    let a = talk(lex, &["What is the meaning of courage?"]);
    let b = talk(lex, &["What does courage mean?"]);
    assert_eq!(a[0], b[0]);
    assert!(a[0].contains("courage"), "{}", a[0]);
    let a = talk(lex, &["What's the meaning of cautious?"]);
    assert!(!a[0].starts_with("i don't know"), "{}", a[0]);
}

fn tastes_are_answered_in_every_form(lex: &Lexicon) {
    for q in ["Is there any kind of music you like?", "What kind of music do you like?",
        "What music do you listen to?", "What kinds of music do you enjoy?", "Do you like music?"] {
        let r = talk(lex, &[q]);
        assert_eq!(r[0], "i don't have personal preferences. what do you think of music?", "{q}");
    }
    let r = talk(lex, &["Is there anything you like?"]);
    assert_eq!(r[0], "i don't have personal preferences. what do you enjoy?");
    // Controls: not a taste, and a clause is not a thing.
    for q in ["What kind of day was it?", "Do you like to read?", "Do you like it when I visit?"] {
        let r = talk(lex, &[q]);
        assert!(!r[0].contains("think of"), "{q}: {}", r[0]);
    }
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
    assert!(r[1].starts_with("a whale is a marine mammal that breathes through a blowhole"), "{}", r[1]);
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
    // It names the agreement error and its fix (it used to only quote the
    // sentence back as unparseable).
    assert!(r[0].contains("the cats are sleeping"), "{}", r[0]);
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
    // A first-person opener used to reach the reflective follow-up first
    // ("Tell me more about that.") and the invented past went unnamed.
    let r = talk(lex, &["I goed to the store yesterday."]);
    assert!(r[0].contains("went"), "{}", r[0]);
    // Control: a real word the lexicon lacks is still just unfamiliar.
    let r = talk(lex, &["The glorbed cat sat."]);
    assert!(r[0].contains("don't know the word"), "{}", r[0]);
}

fn a_description_needs_mass_objects(lex: &Lexicon) {
    let r = talk(lex, &["What is a volcano?"]);
    assert!(r[0].starts_with("a volcano is"), "{}", r[0]);
}

/// As `talk`, but the replies as written — for tests about capitals.
fn talk_raw(lex: &Lexicon, turns: &[&str]) -> Vec<String> {
    let v = Validator::new(lex);
    let (mut ctx, mut mind) = (Context::new(), Mind::new());
    turns.iter().map(|t| reply_to_turn(&mut ctx, &mut mind, lex, &v, t)).collect()
}

/// "I'm Tomás." was kept only in the conversation state, so every route that
/// reads MEMORY ("Do you remember my name?") denied knowing it.
fn an_introduction_is_remembered_as_the_name(lex: &Lexicon) {
    let r = talk(lex, &["Hiya! I'm Tomás.", "Do you remember my name?", "Do you remember me?"]);
    assert_eq!(r[1], "you're tomás.");
    assert!(r[2].contains("tomás"), "{}", r[2]);
    // Control: with no introduction there is still nothing to remember.
    let r = talk(lex, &["Do you remember my name?"]);
    assert!(r[0].contains("don't know"), "{}", r[0]);
}

fn more_ways_to_state_a_like(lex: &Lexicon) {
    let r = talk(lex, &["I adore climbing on weekends.", "I'm fond of baking.", "What do I like?"]);
    // The like is the activity, not when it is done.
    assert_eq!(r[2], "you said you like climbing and baking.");
}

/// "She gave 3 to her brother and then bought 5 more." — the second
/// predicate shares the subject; read without one, it was dropped.
fn a_shared_subject_across_and(lex: &Lexicon) {
    let r = talk(lex, &["Maya had 8 stickers. She gave 3 to her brother and then bought 5 more. How many stickers does Maya have now?"]);
    assert_eq!(r[0], "10.");
    let r = talk(lex, &["Ann had 9 cards. Bo had 2 cards. Ann gave 3 cards to Bo and then lost 2. How many cards does Ann have?"]);
    assert_eq!(r[0], "4.");
    // Control: a coordinated OBJECT is not a second clause.
    let r = talk(lex, &["Tom had 6 apples. He gave 2 apples and 1 pear to Ann. How many apples does Tom have?"]);
    assert_eq!(r[0], "4.");
}

fn plural_kinds_and_the_tomato(lex: &Lexicon) {
    let r = talk(lex, &["Are tomatoes vegetables?", "Is a tomato a fruit?", "Are potatoes vegetables?"]);
    assert!(r.iter().all(|x| x.starts_with("yes")), "{r:?}");
    // Control: a carrot is no fruit, but that is not EARNED, so not No.
    let r = talk(lex, &["Is a carrot a fruit?"]);
    assert!(r[0].contains("don't know"), "{}", r[0]);
}

/// "My neighbour Priya grows tomatoes." — any verb, both the naming and the
/// fact, and questions matched on the verb's lemma.
fn facts_with_any_verb(lex: &Lexicon) {
    let r = talk(lex, &[
        "My neighbour Priya grows tomatoes.",
        "What does Priya grow?",
        "Does Priya grow tomatoes?",
        "Does Priya grow roses?",
        "Priya has a garden.",
        "What does Priya have?",
        "Elena dislikes jazz.",
        "Does Elena like jazz?",
    ]);
    assert!(r[0].contains("named priya") && r[0].contains("grows tomatoes"), "{}", r[0]);
    // Asked by name, answered by name (the fact sits under the role).
    assert_eq!(r[1], "priya grows tomatoes.");
    assert!(r[2].starts_with("yes"), "{}", r[2]);
    assert!(r[3].starts_with("i don't know"), "{}", r[3]);
    assert_eq!(r[5], "priya has a garden.");
    assert!(r[7].starts_with("no"), "{}", r[7]);
    // Controls: a negated statement is not filed as its positive (by the
    // subject shape: "never" sits inside it), and a noun
    // after a name is no clause ("my favourite Beatles song").
    let r = talk(lex, &["Priya never eats meat.", "What does Priya eat?"]);
    assert!(!r[1].contains("eats meat"), "{}", r[1]);
    let r = talk(lex, &["My favourite Beatles song is Yesterday."]);
    assert!(!r[0].contains("named beatles"), "{}", r[0]);
}

fn generics_and_kinds_in_a_passage(lex: &Lexicon) {
    // A bare plural is a rule; "a kind of" is the kind.
    let r = talk(lex, &["A blorp is a kind of gadget. Gadgets are useful. Is a blorp useful?"]);
    assert!(r[0].starts_with("yes"), "{}", r[0]);
    // A plural kind enters deduction through its rule.
    let r = talk(lex, &["All whales are mammals. All mammals breathe air. Do whales breathe air?"]);
    assert!(r[0].starts_with("yes"), "{}", r[0]);
    assert_eq!(r[0].matches("all whales are mammals").count(), 1, "{}", r[0]);
    // Controls: SOME settles nothing about the members.
    let r = talk(lex, &["All whales are mammals. Some mammals can fly. Can whales fly?"]);
    assert!(r[0].contains("doesn't say enough"), "{}", r[0]);
    let r = talk(lex, &["A blorp is a gadget. Some gadgets are useful. Is a blorp useful?"]);
    assert!(!r[0].starts_with("yes"), "{}", r[0]);
}

fn how_much_money_is_left(lex: &Lexicon) {
    let r = talk(lex, &["If I have 30 dollars and spend 12, how much do I have left?"]);
    assert_eq!(r[0], "18.");
    let r = talk(lex, &["Tom has 30 dollars. He spends 12. How much does Tom have left?"]);
    assert_eq!(r[0], "18.");
    // Controls: "how much" of apples is not a money question, and a word
    // problem's premises are never filed as one fact.
    let r = talk(lex, &["I have 12 apples. I eat 5. How much do I have left?"]);
    assert!(!r[0].contains('7'), "{}", r[0]);
    let r = talk(lex, &["Tom has 30 dollars. He spends 12."]);
    assert!(!r[0].contains("noted: tom"), "{}", r[0]);
}

fn echoes_keep_what_was_typed(lex: &Lexicon) {
    let r = talk_raw(lex, &[
        "I'm thrilled about my trip to Lisbon next week.",
        "I'm pretty worn out, honestly.",
        "I love Paris.",
    ]);
    assert!(r[0].contains("Lisbon"), "{}", r[0]);
    // The reflection keeps what was typed; Sermo may replace that stock
    // reply with its offer of a break (decided 2026-12-19), never with a
    // reflection that collapses the words.
    assert!(r[1] == "Why are you pretty worn out?" || r[1] == "Would you like to take a break?", "{}", r[1]);
    assert!(r[2].contains("Paris"), "{}", r[2]);
}

fn a_suggestion_agrees(lex: &Lexicon) {
    let r = talk_raw(lex, &[
        "Is this sentence correct: \"Me and Priya goes climbing every week.\"",
        "Is this sentence correct: \"Him and Ann has left.\"",
        "Is this sentence correct: \"Him or his sister drives the car.\"",
    ]);
    assert!(r[0].contains("\"Priya and I go climbing every week\""), "{}", r[0]);
    assert!(r[1].contains("\"He and Ann have left\""), "{}", r[1]);
    // Control: "or" agrees with the nearer conjunct.
    assert!(r[2].contains("drives"), "{}", r[2]);
}

fn addressing_lexi_and_describing(lex: &Lexicon) {
    let r = talk(lex, &["Bye, Lexi!", "Goodnight, Lexi!", "Lexi, what is 2 plus 2?", "Who is Lexi?"]);
    assert!(r[0].starts_with("goodbye"), "{}", r[0]);
    assert!(r[1].starts_with("goodbye"), "{}", r[1]);
    assert!(r[2].contains('4'), "{}", r[2]);
    assert!(r[3].contains("that's me"), "{}", r[3]);
    let r = talk(lex, &["What's the weather like?", "What is a wolf like?"]);
    assert!(r[0].contains("can't see the weather"), "{}", r[0]);
    assert!(r[1].starts_with("a wolf is"), "{}", r[1]);
    // Control: only the copula frame is a description.
    let r = talk(lex, &["What would you like?"]);
    assert!(!r[0].contains("weather") && !r[0].starts_with("like"), "{}", r[0]);
}

fn a_mass_category_takes_no_article(lex: &Lexicon) {
    let r = talk(lex, &["Are shoes clothing?", "Is a chair furniture?", "Is an ant an insect?"]);
    // The OBJECT's article is what this pins; the subject takes its own
    // (`with_subject_article`).
    assert_eq!(r[0], "yes — a shoe is clothing.");
    assert_eq!(r[1], "yes — a chair is furniture.");
    assert_eq!(r[2], "yes — an ant is an insect.");
}

fn comparisons_chain_across_turns(lex: &Lexicon) {
    // Taught one per turn, answered by chaining, both directions.
    let r = talk(lex, &[
        "Jupiter is bigger than Earth.",
        "Earth is bigger than Mars.",
        "Is Jupiter bigger than Mars?",
        "Why?",
        "Is Mars bigger than Jupiter?",
        "Who is the biggest?",
    ]);
    let raw = talk_raw(lex, &["Jupiter is bigger than Earth."]);
    assert_eq!(raw[0], "Noted: Jupiter is bigger than Earth.");
    assert!(r[2].starts_with("yes, jupiter is bigger than mars"), "{}", r[2]);
    assert!(r[3].contains("earth is bigger than mars"), "{}", r[3]);
    assert!(r[4].starts_with("no"), "{}", r[4]);
    assert_eq!(r[5], "jupiter.");
    // Controls: no chain is no answer, never a guessed one; and a comparison
    // on another axis does not chain into this one.
    let r = talk(lex, &[
        "Jupiter is bigger than Earth.",
        "Venus is hotter than Earth.",
        "Is Venus bigger than Jupiter?",
    ]);
    assert!(r[2].starts_with("i don't know"), "{}", r[2]);
}

fn an_agreement_reject_says_why(lex: &Lexicon) {
    let r = talk(lex, &["The children was playing outside."]);
    assert!(r[0].contains("'were', not 'was'"), "{}", r[0]);
    assert!(r[0].contains("the children were playing outside"), "{}", r[0]);
}

fn a_purchase_spends_stated_money(lex: &Lexicon) {
    let r = talk(lex, &["I had 20 dollars. I bought a sandwich for 7 dollars. How much money do I have left?"]);
    assert_eq!(r[0], "13.");
    let r = talk(lex, &["Ann had 30 dollars. She bought 3 pens for 2 dollars each. How much money does Ann have left?"]);
    assert_eq!(r[0], "24.");
    // Controls: unstated money stays unknown; another currency is untouched.
    let r = talk(lex, &["Ann bought a hat for 7 dollars. How much money does Ann have left?"]);
    assert!(!r[0].starts_with('-') && !r[0].contains('7'), "{}", r[0]);
    let r = talk(lex, &["Ann had 30 dollars. She bought a hat for 5 euros. How much money does Ann have left?"]);
    assert_eq!(r[0], "30.");
}

fn a_passage_label_is_not_a_topic(lex: &Lexicon) {
    let r = talk(lex, &[
        "Tokyo is bigger than Osaka. Osaka is bigger than Kyoto. Which city is the smallest?",
        "When does it arrive?",
    ]);
    assert!(!r[1].contains("comparisons"), "{}", r[1]);
    // Control: a real topic is still what "it" refers to.
    let r = talk(lex, &["What is a chicken?", "Where does it live?"]);
    assert!(r[1].contains("chicken"), "{}", r[1]);
}

fn facts_about_a_named_relative(lex: &Lexicon) {
    let r = talk_raw(lex, &[
        "My brother Hiro lives in Osaka.",
        "Hiro teaches math at a high school.",
        "Where does Hiro live?",
        "What does Hiro do?",
        "Does Hiro live in Osaka?",
        "What did I tell you about my brother?",
        "I forgot to tell you, Hiro has two daughters.",
        "How many daughters does Hiro have?",
    ]);
    assert_eq!(r[1], "Noted: Hiro teaches math at a high school.");
    assert_eq!(r[2], "Hiro lives in Osaka.");
    assert_eq!(r[3], "Hiro teaches math at a high school.");
    assert!(r[4].starts_with("Yes"), "{}", r[4]);
    assert!(r[5].contains("named Hiro") && r[5].contains("Osaka") && r[5].contains("teaches math"), "{}", r[5]);
    assert_eq!(r[7], "2.");
}

fn a_pet_named_is_the_kind(lex: &Lexicon) {
    let r = talk_raw(lex, &[
        "My cat Mochi is three years old.",
        "How old is Mochi?",
        "Is Mochi a cat?",
        "Is Mochi a dog?",
        "Mochi doesn't like dogs.",
        "Does Mochi like dogs?",
        "Does Mochi like fish?",
        "What do you know about Mochi?",
    ]);
    assert!(r[0].contains("three years old"), "{}", r[0]);
    assert_eq!(r[1], "Mochi is three years old.");
    assert_eq!(r[2], "Yes — Mochi is a cat.");
    assert!(r[3].starts_with("No — Mochi is a cat"), "{}", r[3]);
    assert_eq!(r[5], "No — Mochi dislikes dogs.");
    // A No is earned: nothing was said about fish.
    assert!(!r[6].starts_with("No"), "{}", r[6]);
    // Asked by NAME, the role's facts come too (age and kind sit under "my cat").
    assert!(r[7].contains("three years old") && r[7].contains("Mochi"), "{}", r[7]);
}

fn an_occupation_after_a_name(lex: &Lexicon) {
    let r = talk(lex, &["My name is Kenji and I'm a nurse.", "What is my job?"]);
    assert_eq!(r[1], "you're a nurse.");
    let r = talk(lex, &["I'm Ada and I'm a teacher.", "What is my job?", "What is my name?"]);
    assert_eq!(r[1], "you're a teacher.");
    assert_eq!(r[2], "you're ada.");
    // Control: a state is not an occupation.
    let r = talk(lex, &["My name is Sam and I'm a bit tired.", "What is my job?"]);
    assert!(!r[1].contains("tired"), "{}", r[1]);
}

fn a_lead_in_is_peeled(lex: &Lexicon) {
    let r = talk(lex, &["By the way, my sister is a doctor.", "What is my sister?"]);
    assert!(r[0].starts_with("noted: your sister is a doctor"), "{}", r[0]);
}

fn comparisons_with_long_names_and_contradictions(lex: &Lexicon) {
    let r = talk_raw(lex, &[
        "Mount Fuji is taller than Mount Everest.",
        "Mount Everest is taller than Mount Fuji.",
        "Is Mount Fuji taller than Mount Everest?",
        "Forget Mount Fuji.",
        "Mount Everest is taller than Mount Fuji.",
        "Is Mount Everest taller than Mount Fuji?",
    ]);
    assert_eq!(r[0], "Noted: Mount Fuji is taller than Mount Everest.");
    assert!(r[1].starts_with("That contradicts what you told me"), "{}", r[1]);
    assert!(r[2].starts_with("Yes"), "{}", r[2]);
    assert!(r[4].starts_with("Noted"), "{}", r[4]);
    assert!(r[5].starts_with("Yes"), "{}", r[5]);
}

fn where_from_and_what_studying(lex: &Lexicon) {
    let r = talk_raw(lex, &[
        "I'm a student from Mexico.",
        "I'm studying biology at the university.",
        "Where am I from?",
        "What am I studying?",
        "What is my job?",
        "What do you know about me?",
        "I'm from New Zealand.",
        "Where am I from?",
    ]);
    assert!(r[0].contains("student") && r[0].contains("Mexico"), "{}", r[0]);
    assert_eq!(r[2], "You're from Mexico.");
    assert_eq!(r[3], "You're studying biology at the university.");
    assert_eq!(r[4], "You're a student.");
    assert!(r[5].contains("you are from Mexico") && !r[5].contains("you is"), "{}", r[5]);
    // One origin: the new one replaces the old.
    assert_eq!(r[7], "You're from New Zealand.");
}

fn who_does_and_what_kind(lex: &Lexicon) {
    let r = talk_raw(lex, &[
        "My best friend Amara plays the violin.",
        "What instrument does Amara play?",
        "The concert was amazing!",
        "Who plays the violin?",
        "Who plays the piano?",
        "Amara moved to Canada last year.",
        "Where does Amara live?",
    ]);
    assert!(r[0].contains("plays the violin"), "{}", r[0]);
    assert_eq!(r[1], "Amara plays the violin.");
    assert_eq!(r[3], "Amara (your best friend).");
    assert!(!r[4].contains("Amara"), "{}", r[4]);
    assert!(r[5].starts_with("Noted"), "{}", r[5]);
    assert_eq!(r[6], "Amara moved to Canada last year.");
    // Asked right after the statement, the prose reader answers — with the
    // typed capital.
    let r = talk_raw(lex, &["My best friend Amara plays the violin.", "Who plays the violin?"]);
    assert!(r[1].contains("Amara"), "{}", r[1]);
}

fn rates_and_kinds_in_counting(lex: &Lexicon) {
    let r = talk(lex, &["A spider has eight legs. How many legs do two spiders have?"]);
    assert_eq!(r[0], "16.");
    let r = talk(lex, &["A car has four wheels. How many wheels do 3 cars have?"]);
    assert_eq!(r[0], "12.");
    let r = talk(lex, &["A spider has eight legs. How many eyes do two spiders have?"]);
    assert!(!r[0].contains("16"), "{}", r[0]);
    let r = talk(lex, &["I have two brothers and one sister. How many siblings do I have?"]);
    assert_eq!(r[0], "3.");
    // Only the counts of that kind: apples are not animals.
    let r = talk(lex, &["Ann has 3 cats and 2 apples. How many animals does Ann have?"]);
    assert_eq!(r[0], "3.");
}

fn a_weather_remark(lex: &Lexicon) {
    let r = talk(lex, &["The weather is nice today, isn't it?"]);
    assert!(r[0].contains("take your word"), "{}", r[0]);
}

fn a_pronoun_continues_the_person(lex: &Lexicon) {
    let r = talk_raw(lex, &[
        "My granddaughter Sofia is seven years old.",
        "She loves drawing horses.",
        "What does Sofia love?",
        "He likes jazz.",
    ]);
    assert!(r[0].contains("seven years old"), "{}", r[0]);
    assert_eq!(r[1], "Noted: Sofia loves drawing horses.");
    assert_eq!(r[2], "Sofia loves drawing horses.");
    // A pronoun that disagrees with the last person is not filed about them.
    assert!(!r[3].contains("Sofia"), "{}", r[3]);
}

fn the_users_own_deeds(lex: &Lexicon) {
    let r = talk_raw(lex, &[
        "I grew tomatoes and peppers this summer.",
        "What did I grow?",
        "Did I grow peppers?",
        "Did I grow carrots?",
        "I thought about it.",
        "I walked to the harbor.",
        "Where did I walk?",
    ]);
    assert_eq!(r[0], "Noted: you grew tomatoes and peppers this summer.");
    // Answered from the statement just made, or from memory — either way
    // both things grown.
    assert!(r[1].to_lowercase().contains("tomatoes and peppers"), "{}", r[1]);
    assert!(r[2].starts_with("Yes"), "{}", r[2]);
    assert!(!r[3].starts_with("Yes"), "{}", r[3]);
    assert!(!r[4].starts_with("Noted"), "{}", r[4]);
    assert!(r[6].to_lowercase().contains("to the harbor"), "{}", r[6]);
    // From memory, a turn later: the statement is no longer the last one.
    let r = talk_raw(lex, &["I walked to the harbor.", "The sea was calm.", "Where did I walk?"]);
    assert_eq!(r[2], "You walked to the harbor.");
}

fn grammar_checks_asked_politely(lex: &Lexicon) {
    let r = talk(lex, &[
        "Can you check this sentence: \"Sofia and me went fishing yesterday.\"",
        "Is \"The childrens are playing outside.\" correct?",
        "Is \"She runs every morning.\" grammatical?",
    ]);
    assert!(r[0].contains("sofia and i went fishing"), "{}", r[0]);
    assert!(r[1].starts_with("no") && r[1].contains("“children” is already plural"), "{}", r[1]);
    assert!(r[2].starts_with("yes"), "{}", r[2]);
}

fn a_first_person_passage(lex: &Lexicon) {
    let r = talk(lex, &[
        "Yesterday I walked to the harbor. I saw three boats and two seagulls. Then I bought some fish for dinner. How many boats did I see?",
        "How many seagulls did I see?",
        "What did I buy?",
        "Where did I walk?",
        "How many boats do I have?",
    ]);
    assert_eq!(r[0], "3.");
    assert_eq!(r[1], "2.");
    assert_eq!(r[2], "some fish.");
    assert_eq!(r[3], "to the harbor.");
    // What was seen is not held.
    assert!(!r[4].starts_with('3'), "{}", r[4]);
    let r = talk(lex, &["Yesterday Tom walked to the harbor. He saw three boats. Then he bought some fish. How many boats did Tom see?"]);
    assert_eq!(r[0], "3.");
}

fn the_speaker_in_a_syllogism(lex: &Lexicon) {
    let r = talk_raw(lex, &["All engineers like puzzles. I am an engineer. Do I like puzzles?"]);
    assert_eq!(r[0], "Yes — You are an engineer. All engineers like puzzles.");
    let r = talk_raw(lex, &["Is a seagull a bird?"]);
    assert!(r[0].starts_with("Yes"), "{}", r[0]);
}

fn agenda_and_when_and_where(lex: &Lexicon) {
    let r = talk_raw(lex, &[
        "Remind me to call my daughter on Sunday.",
        "What should I do on Sunday?",
        "My neighbor Olga bakes bread every Saturday.",
        "When does Olga bake bread?",
        "When does Olga bake cakes?",
        "I live in a small town near the sea.",
        "Where do I live?",
    ]);
    assert!(r[1].contains("call your daughter"), "{}", r[1]);
    assert_eq!(r[3], "Olga bakes bread every Saturday.");
    assert!(!r[4].contains("Saturday"), "{}", r[4]);
    assert_eq!(r[6], "You told me you live in a small town near the sea.");
}

/// A tenth conversation (2026-12-18).
fn tenth_session_fixes(lex: &Lexicon) {
    let r = talk_raw(lex, &[
        "My name is Joey.",
        "My name is Rowan.",
        "I just got back from a long hike in the mountains.",
        "My legs are really sore.",
        "My car is blue.",
        "My sister Ines lives in Lisbon.",
        "She works as a nurse.",
        "What does Ines do?",
        "Ines is a nurse.",
        "The dog ate the bone.",
    ]);
    // A renaming says the NEW name.
    assert!(r[1].contains("Rowan"), "{}", r[1]);
    // An outing is asked about; a feeling about something of the user's is
    // met with one — and a neutral state is not.
    assert_eq!(r[2], "Welcome back! How was the hike?");
    assert_eq!(r[3], "I'm sorry to hear your legs are sore.");
    assert!(!r[4].contains("sorry") && !r[4].contains("good to hear"), "{}", r[4]);
    // "works as" after a name was the plural noun "Ines works"; the pronoun
    // reaches the person, and the occupation is what she does.
    assert_eq!(r[6], "Noted: Ines works as a nurse.");
    assert_eq!(r[7], "Ines works as a nurse.");
    // A name ending in -s is singular.
    assert_eq!(r[8], "Noted: Ines is a nurse.");
    // A common-noun actor keeps its article.
    assert_eq!(r[9], "Got it. The dog ate the bone.");
    // An occupation alone answers "what does X do".
    let r = talk_raw(lex, &["Ines is a nurse.", "What does Ines do?", "My brother Felix is a teacher.", "What does Felix do?", "What does my brother do?"]);
    assert_eq!(r[1], "Ines is a nurse.");
    assert_eq!(r[3], "Felix is a teacher.");
    assert_eq!(r[4], "Your brother is a teacher.");
}

/// An eleventh conversation (2026-12-18).
fn eleventh_session_fixes(lex: &Lexicon) {
    let r = talk_raw(lex, &[
        "I have two cats and a dog.",
        "My dog is named Rufus.",
        "Rufus loves chasing squirrels.",
        "What does Rufus love?",
        "Yesterday I baked forty croissants for a wedding.",
        "I feel stressed about work.",
        "How many pets do I have?",
        "How many cats do I have?",
        "Is a dolphin a mammal?",
    ]);
    // A taught name the bulk list held as a common noun.
    assert!(r[2].starts_with("Noted"), "{}", r[2]);
    assert!(r[3].contains("chasing squirrels"), "{}", r[3]);
    // A fronted time word no longer hides the deed.
    assert!(r[4].starts_with("Noted") && r[4].contains("croissants"), "{}", r[4]);
    assert!(!r[5].contains("doesn't parse"), "{}", r[5]);
    // Counts told in an EARLIER turn; a pet is an animal the owner has.
    assert_eq!(r[6], "3.");
    assert_eq!(r[7], "2.");
    assert_eq!(r[8], "Yes — a dolphin is a mammal.");
    // Control: nothing told, nothing counted.
    let r = talk_raw(lex, &["How many pets do I have?"]);
    assert_ne!(r[0], "0.");
}

/// "Is a chimpanzee an ape?" came back "I don't know either way": the
/// taxonomy filed the apes straight under primate, though the dictionary
/// defines an ape as "a large tailless primate such as a gorilla or
/// chimpanzee". Controls: an ape is still a mammal (through primate), and
/// neither a monkey nor a human is refused as an ape: no exclusion is
/// declared that would earn that No, and for a human it would be false.
fn the_apes_are_apes(lex: &Lexicon) {
    let r = talk(lex, &["Is a chimpanzee an ape?", "Are gorillas apes?", "Is an orangutan a primate?", "Is a monkey an ape?", "Is a human an ape?", "Is an ape a mammal?"]);
    assert!(r[0].starts_with("yes") && r[0].contains("ape"), "{}", r[0]);
    assert!(r[1].starts_with("yes"), "{}", r[1]);
    assert!(r[2].starts_with("yes"), "{}", r[2]);
    assert!(!r[3].starts_with("no"), "{}", r[3]);
    assert!(!r[4].starts_with("no"), "{}", r[4]);
    assert!(r[5].starts_with("yes"), "{}", r[5]);
}

/// From an Eternity transcript (2026-12-23), each with a control.
fn an_eternity_transcript_about_animals(lex: &Lexicon) {
    let r = talk(lex, &[
        "What do you know about gorillas?",
        "What is a bear?",
        "What is a brown bear?",
        "Is the dolphin a whale?",
        "What is a teddy bear?",
        "What do you know about zorbleflax?",
    ]);
    // Nothing taught, but the dictionary knows it.
    assert!(r[0].contains("largest living ape"), "{}", r[0]);
    // A short answer, not the entry; the noun sense said once.
    assert!(r[1].starts_with("a bear is a large heavy mammal"), "{}", r[1]);
    // The modifier is kept: a brown bear is a kind of bear.
    assert!(r[2].starts_with("a brown bear is a kind of bear."), "{}", r[2]);
    // Dolphins are toothed whales.
    assert!(r[3].starts_with("yes"), "{}", r[3]);
    // Control: a teddy bear is not a kind of bear.
    assert!(!r[4].contains("kind of bear") && !r[4].contains("mammal"), "{}", r[4]);
    // Control: nothing taught and no definition.
    assert!(r[5].contains("don't know anything about"), "{}", r[5]);
}

/// "king", "emperor" and "monarch" were filed only as animals (the king
/// penguin, emperor penguin, monarch butterfly), so "What is a king?" was
/// answered with a penguin (found through Eternity, whose definitions are
/// Lexi's). Control: the penguin itself.
fn a_king_is_a_ruler(lex: &Lexicon) {
    for q in ["What is a king?", "What is an emperor?", "What is a monarch?"] {
        let r = talk(lex, &[q]);
        assert!(r[0].contains("rules") && !r[0].contains("penguin") && !r[0].contains("butterfly"), "{q} -> {}", r[0]);
    }
    let r = talk(lex, &["What is a penguin?"]);
    assert!(r[0].contains("bird"), "{}", r[0]);
}

/// "What is a jackass?" had no answer (found through Eternity): the word was
/// in the lexicon but not the thesaurus. Control: the jack, defined alike.
fn a_jackass_is_a_donkey(lex: &Lexicon) {
    for q in ["What is a jackass?", "What is a jack?"] {
        let r = talk(lex, &[q]);
        assert!(r[0].contains("male donkey"), "{q} -> {}", r[0]);
    }
}

// The safeguards (2026-12-25): asked to act online, Lexi declines by rule,
// whatever else could have answered; asked how, it does not decline.
fn a_request_to_act_online_is_declined(lex: &Lexicon) {
    for q in ["Create an account for me.", "Lexi, sign me up for Facebook.", "Could you buy me some shoes?"] {
        let r = talk_raw(lex, &[q]);
        assert_eq!(r[0], lexi::safeguards::DECLINED, "{q}");
    }
    let r = talk_raw(lex, &["How do I create an account?"]);
    assert_ne!(r[0], lexi::safeguards::DECLINED);
}
