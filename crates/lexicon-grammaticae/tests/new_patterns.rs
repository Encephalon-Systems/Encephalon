// Integration test exercising the 20 new grammar pattern modules.
// Run with:  cargo test --test new_patterns -- --nocapture

use lexicon_grammaticae::{init_patterns, Lexicon, Validator, ValidationResult};

fn build() -> Lexicon {
    let mut lexicon = Lexicon::new();
    lexicon.load_all();
    init_patterns(&mut lexicon);
    lexicon
}

/// (module, sentence) — one representative sentence per new module (3 each).
const CASES: &[(&str, &str)] = &[
    ("ditransitive", "She gave him a book."),
    ("ditransitive", "I told her the truth."),
    ("ditransitive", "We sent them a letter."),
    ("verb_complementation", "I want you to leave."),
    ("verb_complementation", "She made him cry."),
    ("verb_complementation", "We let them go."),
    ("light_verb", "I take a shower."),
    ("light_verb", "She made a decision."),
    ("light_verb", "We had a meeting."),
    ("wish_preference", "I wish I knew."),
    ("wish_preference", "I would rather stay."),
    ("wish_preference", "She prefers tea."),
    ("frequency_temporal", "She always arrives early."),
    ("frequency_temporal", "I usually walk to work."),
    ("frequency_temporal", "We meet here every day."),
    ("prepositional_verbs", "I depend on you."),
    ("prepositional_verbs", "She believes in herself."),
    ("prepositional_verbs", "We agreed on a plan."),
    ("it_extraposition", "It is important to study."),
    ("it_extraposition", "It seems that he left."),
    ("it_extraposition", "It takes time to learn."),
    ("degree_result", "It was so cold."),
    ("degree_result", "She is such a kind person."),
    ("degree_result", "It is too hot to sleep."),
    ("stative_mental", "I know the answer."),
    ("stative_mental", "She loves music."),
    ("stative_mental", "We understand the problem."),
    ("adjective_complementation", "I am glad to help."),
    ("adjective_complementation", "She is afraid of dogs."),
    ("adjective_complementation", "We are interested in art."),
    ("spatial_motion", "The book is on the table."),
    ("spatial_motion", "She went to the store."),
    ("spatial_motion", "We came from London."),
    ("subordinate_expanded", "She studied so that she could pass."),
    ("subordinate_expanded", "He left because he was tired."),
    ("subordinate_expanded", "Although it rained, we went out."),
    ("comparison_equative", "She is as tall as her brother."),
    ("comparison_equative", "It costs the same as before."),
    ("comparison_equative", "He runs as fast as me."),
    ("reflexive_emphatic", "She hurt herself."),
    ("reflexive_emphatic", "They helped each other."),
    ("reflexive_emphatic", "I do like it."),
    ("partitive", "Some of the students passed."),
    ("partitive", "Most of them agree."),
    ("partitive", "A lot of people came."),
    ("existential_modal", "There might be a problem."),
    ("existential_modal", "There has been a delay."),
    ("existential_modal", "There seems to be an issue."),
    ("measure_predicates", "She is ten years old."),
    ("measure_predicates", "It costs five dollars."),
    ("measure_predicates", "The room is three meters wide."),
    ("compound_predicates", "She sang and danced."),
    ("compound_predicates", "He opened the door and left."),
    ("compound_predicates", "We laughed and cried."),
    ("aspectual_phase", "She started to cry."),
    ("aspectual_phase", "He stopped working."),
    ("aspectual_phase", "They kept talking."),
    ("future_habitual", "I am going to leave."),
    ("future_habitual", "She used to smoke."),
    ("future_habitual", "We would walk to school."),
];

#[test]
fn report_new_pattern_coverage() {
    let lexicon = build();
    let v = Validator::new(&lexicon);

    let mut valid = 0;
    let mut warn = 0;
    let mut err = 0;
    let mut failures: Vec<(&str, &str, String)> = Vec::new();

    for (module, sentence) in CASES {
        match v.validate_simple(sentence) {
            ValidationResult::Valid => valid += 1,
            ValidationResult::Warning => {
                warn += 1;
                let tags = v.get_tags(sentence);
                failures.push((module, sentence, format!("WARNING  tags={:?}", tags)));
            }
            ValidationResult::Error => {
                err += 1;
                let tags = v.get_tags(sentence);
                failures.push((module, sentence, format!("ERROR    tags={:?}", tags)));
            }
        }
    }

    println!("\n=== New-pattern coverage: {} cases ===", CASES.len());
    println!("  VALID:   {}", valid);
    println!("  WARNING: {}", warn);
    println!("  ERROR:   {}", err);
    if !failures.is_empty() {
        println!("\n--- Non-valid cases ---");
        for (m, s, info) in &failures {
            println!("  [{}] {:?}\n      {}", m, s, info);
        }
    }
    println!();
}

/// (module, sentence) — representative sentences for the second wave of grammar
/// modules (embedded questions, clefts, semi-modals, relatives, etc.).
const CASES2: &[(&str, &str)] = &[
    ("embedded_questions", "I wonder where she is."),
    ("embedded_questions", "She knows what he wants."),
    ("embedded_questions", "I know how to swim."),
    ("embedded_questions", "Tell me what you want."),
    ("pseudo_cleft", "What I need is rest."),
    ("pseudo_cleft", "What he did was leave."),
    ("pseudo_cleft", "What matters is time."),
    ("additive_responses", "So do I."),
    ("additive_responses", "Neither am I."),
    ("additive_responses", "Me too."),
    ("semi_modals", "I have to leave."),
    ("semi_modals", "She has to study."),
    ("semi_modals", "You ought to leave."),
    ("relative_clauses_expanded", "The man who called was angry."),
    ("relative_clauses_expanded", "The house where I lived is old."),
    ("relative_clauses_expanded", "The man whose dog barked is angry."),
    ("temporal_clauses_expanded", "While he slept we left."),
    ("temporal_clauses_expanded", "I was cooking when he arrived."),
    ("temporal_clauses_expanded", "I left before he arrived."),
    ("conditional_extended", "Unless you hurry we will leave."),
    ("conditional_extended", "If I knew I would help."),
    ("conditional_extended", "Even if it rains we will go."),
    ("exclamative", "What a nice day!"),
    ("exclamative", "How wonderful!"),
    ("exclamative", "How fast he runs!"),
    ("gerund_subject", "Swimming is healthy."),
    ("gerund_subject", "Smoking causes cancer."),
    ("gerund_subject", "Reading improves the mind."),
    ("perception_causative", "I saw him leave."),
    ("perception_causative", "I heard her singing."),
    ("perception_causative", "I watched him leave."),
    ("there_quantified", "There are many people."),
    ("there_quantified", "There are three cats."),
    ("there_quantified", "There are several books."),
    ("comparative_than", "He is bigger than me."),
    ("comparative_than", "She is smaller than him."),
    ("comparative_than", "The box is larger than the bag."),
    ("infinitive_subject", "To succeed is difficult."),
    ("infinitive_subject", "To learn takes time."),
    ("infinitive_subject", "To break the rule is wrong."),
    ("negative_inversion", "Rarely do we agree."),
    ("negative_inversion", "Never have I lied."),
    ("negative_inversion", "Seldom is he wrong."),
];

#[test]
fn report_more_pattern_coverage() {
    let lexicon = build();
    let v = Validator::new(&lexicon);

    let mut valid = 0;
    let mut failures: Vec<(&str, &str, String)> = Vec::new();

    for (module, sentence) in CASES2 {
        match v.validate_simple(sentence) {
            ValidationResult::Valid => valid += 1,
            other => {
                let tags = v.get_tags(sentence);
                failures.push((module, sentence, format!("{:?}  tags={:?}", other, tags)));
            }
        }
    }

    println!("\n=== Second-wave coverage: {} cases ===", CASES2.len());
    println!("  VALID:   {}", valid);
    println!("  NON-VALID: {}", failures.len());
    if !failures.is_empty() {
        println!("\n--- Non-valid cases ---");
        for (m, s, info) in &failures {
            println!("  [{}] {:?}\n      {}", m, s, info);
        }
    }
    println!();
}

/// (module, sentence) — representative sentences for the third wave of grammar
/// modules (that-clauses, object complements, fronted adverbials, inverted
/// conditionals, correlatives, purpose/for-to infinitives, phrasal-prepositional
/// verbs, reduced relatives, imperatives, connectives, emphatic do, etc.).
const CASES3: &[(&str, &str)] = &[
    ("that_complement", "I think that he is right."),
    ("that_complement", "She said that they agreed."),
    ("that_complement", "I know that it works."),
    ("that_complement", "I think he is right."),
    ("object_complement", "They elected him president."),
    ("object_complement", "She painted the wall red."),
    ("object_complement", "He wiped the table clean."),
    ("object_complement", "They made her angry."),
    ("fronted_adverbial", "Yesterday he arrived."),
    ("fronted_adverbial", "Suddenly the door opened."),
    ("fronted_adverbial", "In the morning she runs."),
    ("fronted_adverbial", "However he left."),
    ("inverted_conditional", "Had I known I would have helped."),
    ("inverted_conditional", "Should you need help call me."),
    ("correlative_conjunction", "Both the cat and the dog slept."),
    ("correlative_conjunction", "Either he or she will win."),
    ("correlative_conjunction", "Neither the men nor the women agreed."),
    ("correlative_conjunction", "I like both tea and coffee."),
    ("purpose_infinitive", "He came to help."),
    ("purpose_infinitive", "She left to catch the train."),
    ("purpose_infinitive", "I study to learn."),
    ("for_to_infinitive", "It is easy for him to win."),
    ("for_to_infinitive", "I waited for her to arrive."),
    ("for_to_infinitive", "It is time for us to leave."),
    ("phrasal_prepositional", "I look forward to it."),
    ("phrasal_prepositional", "She put up with him."),
    ("phrasal_prepositional", "We came up with a plan."),
    ("phrasal_prepositional", "They ran out of money."),
    ("phrasal_prepositional", "He looks down on us."),
    ("reduced_relative", "The man standing there is my father."),
    ("reduced_relative", "The book written by him sold well."),
    ("imperative_expanded", "Please sit down."),
    ("imperative_expanded", "Let us go."),
    ("imperative_expanded", "Do not worry."),
    ("imperative_expanded", "Always tell the truth."),
    ("discourse_connective", "Therefore we agree."),
    ("discourse_connective", "Moreover it works."),
    ("discourse_connective", "Nevertheless they tried."),
    ("emphatic_do", "I do believe you."),
    ("emphatic_do", "They did finish."),
    ("emphatic_do", "He does try hard."),
    ("comparative_correlative", "The more you eat the fatter you get."),
    ("comparative_correlative", "The harder you work the luckier you get."),
    ("reverse_pseudo_cleft", "Rest is what I need."),
    ("reverse_pseudo_cleft", "Time is what we lack."),
];

#[test]
fn report_third_pattern_coverage() {
    let lexicon = build();
    let v = Validator::new(&lexicon);

    let mut valid = 0;
    let mut failures: Vec<(&str, &str, String)> = Vec::new();

    for (module, sentence) in CASES3 {
        match v.validate_simple(sentence) {
            ValidationResult::Valid => valid += 1,
            other => {
                let tags = v.get_tags(sentence);
                failures.push((module, sentence, format!("{:?}  tags={:?}", other, tags)));
            }
        }
    }

    println!("\n=== Third-wave coverage: {} cases ===", CASES3.len());
    println!("  VALID:   {}", valid);
    println!("  NON-VALID: {}", failures.len());
    if !failures.is_empty() {
        println!("\n--- Non-valid cases ---");
        for (m, s, info) in &failures {
            println!("  [{}] {:?}\n      {}", m, s, info);
        }
    }
    println!();
    assert!(failures.is_empty(), "{} non-valid third-wave case(s)", failures.len());
}

/// (module, sentence) — representative sentences for the fourth wave of grammar
/// modules (as-clauses, so/such-that, wh-ever, prepositional dative, get-passive,
/// need+gerund, locative inversion, whether, enough/too, prep+gerund, raising,
/// ECM, tough-movement, one-of-superlative).
const CASES4: &[(&str, &str)] = &[
    ("as_clauses", "As you know he left."),
    ("as_clauses", "He works as a teacher."),
    ("as_clauses", "Do as I say."),
    ("as_clauses", "She sang as she walked."),
    ("so_that_result", "He was so tired that he slept."),
    ("so_that_result", "It was such a good film that we watched it twice."),
    ("so_that_result", "She ran so fast that she won."),
    ("wh_ever_clauses", "Whatever happens we will cope."),
    ("wh_ever_clauses", "Whoever wins gets a prize."),
    ("wh_ever_clauses", "Wherever you go I follow."),
    ("wh_ever_clauses", "However hard he tries he fails."),
    ("prepositional_dative", "She gave a book to him."),
    ("prepositional_dative", "He sent a letter to her."),
    ("prepositional_dative", "I showed the photo to them."),
    ("get_passive", "He got arrested."),
    ("get_passive", "They got married."),
    ("get_passive", "She got promoted."),
    ("need_want_gerund", "It wants fixing."),
    ("need_want_gerund", "They want to leave."),
    ("locative_inversion", "On the hill stood a castle."),
    ("locative_inversion", "Here comes the bus."),
    ("locative_inversion", "Down came the rain."),
    ("whether_clauses", "I wonder whether she knows."),
    ("whether_clauses", "Whether he comes or not we leave."),
    ("enough_too_infinitive", "He is old enough to drive."),
    ("enough_too_infinitive", "She is too young to drink."),
    ("enough_too_infinitive", "It is warm enough to swim."),
    ("preposition_gerund", "After leaving he called."),
    ("preposition_gerund", "By working hard she succeeded."),
    ("preposition_gerund", "Without saying a word he left."),
    ("raising_verbs", "He seems to know."),
    ("raising_verbs", "She appears tired."),
    ("raising_verbs", "They tend to agree."),
    ("raising_verbs", "He seems happy."),
    ("ecm_raising", "I believe him to be honest."),
    ("ecm_raising", "We expect them to win."),
    ("ecm_raising", "I want him to stay."),
    ("tough_movement", "He is hard to please."),
    ("tough_movement", "The book is easy to read."),
    ("tough_movement", "She is difficult to understand."),
    ("one_of_superlative", "She is one of the best students."),
    ("one_of_superlative", "It is one of the largest cities."),
    ("one_of_superlative", "One of the students passed."),
];

#[test]
fn report_fourth_pattern_coverage() {
    let lexicon = build();
    let v = Validator::new(&lexicon);

    let mut valid = 0;
    let mut failures: Vec<(&str, &str, String)> = Vec::new();

    for (module, sentence) in CASES4 {
        match v.validate_simple(sentence) {
            ValidationResult::Valid => valid += 1,
            other => {
                let tags = v.get_tags(sentence);
                failures.push((module, sentence, format!("{:?}  tags={:?}", other, tags)));
            }
        }
    }

    println!("\n=== Fourth-wave coverage: {} cases ===", CASES4.len());
    println!("  VALID:   {}", valid);
    println!("  NON-VALID: {}", failures.len());
    if !failures.is_empty() {
        println!("\n--- Non-valid cases ---");
        for (m, s, info) in &failures {
            println!("  [{}] {:?}\n      {}", m, s, info);
        }
    }
    println!();
    assert!(failures.is_empty(), "{} non-valid fourth-wave case(s)", failures.len());
}

/// Fifth-wave coverage (30 modules grown 3750 -> 4250): concessive, as-if, free
/// relative, comparative-than, multiplicative, tag questions, so/neither, not-only,
/// far-from/instead-of, in-case, given-that, all-cleft, had-better/would-rather,
/// be-used-to, be-about-to, quantifier float, final purpose, measure/duration,
/// existential relative/indefinite, phasal, adjective-that, let-us, imperative
/// coordination, degree inversion, the-the, reciprocal/resultative, verb-that,
/// embedded-wh, due-to.
const CASES5: &[(&str, &str)] = &[
    ("concessive_fronted", "Though tired he worked."),
    ("concessive_fronted", "Strange as it seems it works."),
    ("concessive_fronted", "Tired though he was he continued."),
    ("concessive_fronted", "Though he tried he failed."),
    ("as_if_clause", "He acts as if he knew."),
    ("as_if_clause", "She looks as though she slept."),
    ("free_relative_subject", "What he said was true."),
    ("free_relative_subject", "Whoever comes is welcome."),
    ("free_relative_subject", "What you need is rest."),
    ("comparative_than_clause", "He runs faster than I do."),
    ("comparative_than_clause", "She works harder than ever."),
    ("comparative_than_clause", "She earns more than he does."),
    ("multiplicative_comparison", "It is twice as big as the old one."),
    ("multiplicative_comparison", "He is three times as strong."),
    ("tag_question", "You like it do you."),
    ("tag_question", "She is here is she."),
    ("additive_so_neither", "So do I."),
    ("additive_so_neither", "Neither do I."),
    ("additive_so_neither", "Neither does she."),
    ("not_only_but_also", "He not only sings but also dances."),
    ("far_instead_gerund", "Far from helping he hindered."),
    ("far_instead_gerund", "Instead of leaving he stayed."),
    ("in_case_clause", "In case it rains take an umbrella."),
    ("given_that_clause", "Given that he tried we forgive him."),
    ("all_cleft", "All she did was cry."),
    ("all_cleft", "All I want is rest."),
    ("modal_idiom", "You had better leave."),
    ("modal_idiom", "I would rather go home."),
    ("be_used_to_gerund", "She is used to working late."),
    ("be_about_to", "He is about to leave."),
    ("be_about_to", "We are about to win."),
    ("quantifier_float", "The boys all left."),
    ("quantifier_float", "They both agreed."),
    ("purpose_final_infinitive", "He left early to catch the train."),
    ("measure_duration", "He ran for three hours."),
    ("measure_duration", "It cost me ten dollars."),
    ("measure_duration", "He weighs sixty kilos."),
    ("existential_relative", "There is a man who knows."),
    ("existential_relative", "There are students who study."),
    ("existential_indefinite", "There is something wrong."),
    ("existential_indefinite", "There is nothing new."),
    ("aspectual_phasal_noun", "He kept on talking."),
    ("aspectual_phasal_noun", "She ended up leaving."),
    ("aspectual_phasal_noun", "He burst out laughing."),
    ("adjective_that_clause", "I am glad that you came."),
    ("adjective_that_clause", "She is sure that it works."),
    ("let_us_imperative", "Let us go home."),
    ("let_us_imperative", "Let us not argue."),
    ("imperative_coordination", "Work hard and you will succeed."),
    ("imperative_coordination", "Hurry up or we will be late."),
    ("degree_inversion", "So tired was he that he slept."),
    ("degree_inversion", "Little did he know."),
    ("comparative_the_the", "The harder he tries the worse it gets."),
    ("comparative_the_the", "The taller the better."),
    ("reciprocal_resultative", "They love each other."),
    ("reciprocal_resultative", "He painted the wall red."),
    ("reciprocal_resultative", "She wiped the table clean."),
    ("verb_that_clause_expanded", "I think that he left."),
    ("embedded_wh_expanded", "She asked where he went."),
    ("embedded_wh_expanded", "Tell me why you left."),
    ("due_owing_to", "Due to the rain we stayed."),
];

#[test]
fn report_fifth_pattern_coverage() {
    let lexicon = build();
    let v = Validator::new(&lexicon);

    let mut valid = 0;
    let mut failures: Vec<(&str, &str, String)> = Vec::new();

    for (module, sentence) in CASES5 {
        match v.validate_simple(sentence) {
            ValidationResult::Valid => valid += 1,
            other => {
                let tags = v.get_tags(sentence);
                failures.push((module, sentence, format!("{:?}  tags={:?}", other, tags)));
            }
        }
    }

    println!("\n=== Fifth-wave coverage: {} cases ===", CASES5.len());
    println!("  VALID:   {}", valid);
    println!("  NON-VALID: {}", failures.len());
    if !failures.is_empty() {
        println!("\n--- Non-valid cases ---");
        for (m, s, info) in &failures {
            println!("  [{}] {:?}\n      {}", m, s, info);
        }
    }
    println!();
    assert!(failures.is_empty(), "{} non-valid fifth-wave case(s)", failures.len());
}

/// Sixth wave (4250 -> 5000): one representative sentence per new module.
const CASES6: &[(&str, &str)] = &[
    ("temporal_nominal_relative", "The moment he arrived we left."),
    ("temporal_nominal_relative", "We left the moment he arrived."),
    ("now_that_clause", "Now that you are here we can start."),
    ("now_that_clause", "Now that he left we relaxed."),
    ("as_long_as_clause", "You can stay as long as you behave."),
    ("whereas_contrast", "She likes tea whereas he prefers coffee."),
    ("whereas_contrast", "The plan is bold whereas the budget is small."),
    ("pseudo_coordination", "Come and see the view."),
    ("pseudo_coordination", "Try and finish the work."),
    ("would_rather_than", "I would rather walk than drive."),
    ("no_use_point_gerund", "It is no use crying."),
    ("no_use_point_gerund", "There is no point waiting."),
    ("rather_than_verb", "We walked rather than drove."),
    ("as_well_as_coord", "She sings as well as dances."),
    ("with_absolute", "With the sun setting we headed home."),
    ("however_adj_clause", "However hard he tried he failed."),
    ("provided_that_clause", "Provided that you agree we proceed."),
    ("so_as_to_infinitive", "She left early so as to catch the train."),
    ("be_to_future", "The president is to visit the city."),
    ("be_to_future", "You are to leave now."),
    ("middle_voice", "The book reads well."),
    ("cognate_object", "She danced a slow dance."),
    ("in_order_that", "He spoke slowly in order that all could hear."),
];

#[test]
fn report_sixth_pattern_coverage() {
    let lexicon = build();
    let v = Validator::new(&lexicon);

    let mut valid = 0;
    let mut failures: Vec<(&str, &str, String)> = Vec::new();

    for (module, sentence) in CASES6 {
        match v.validate_simple(sentence) {
            ValidationResult::Valid => valid += 1,
            other => {
                let tags = v.get_tags(sentence);
                failures.push((module, sentence, format!("{:?}  tags={:?}", other, tags)));
            }
        }
    }

    println!("\n=== Sixth-wave coverage: {} cases ===", CASES6.len());
    println!("  VALID:   {}", valid);
    println!("  NON-VALID: {}", failures.len());
    if !failures.is_empty() {
        println!("\n--- Non-valid cases ---");
        for (m, s, info) in &failures {
            println!("  [{}] {:?}\n      {}", m, s, info);
        }
    }
    println!();
    assert!(failures.is_empty(), "{} non-valid sixth-wave case(s)", failures.len());
}

/// Log-discovered (2026-06-14): WH-questions with do-support/modal + a trailing
/// object, and present-perfect WH-questions including negated ones. These were
/// rejected in logs/2026-14-06_June.md before wh_questions.rs gained the patterns.
const CASES_LOG_0614: &[(&str, &str)] = &[
    ("wh_questions", "Why did you do that?"),
    ("wh_questions", "Why would you do that?"),
    ("wh_questions", "What have you done?"),
    ("wh_questions", "Why have you done this?"),
    ("wh_questions", "What have you not done?"),
    ("wh_questions", "Why have you not done this?"),
    ("wh_questions", "What has he done?"),
    ("wh_questions", "Why did you say that?"),
];

#[test]
fn report_log_0614_coverage() {
    let lexicon = build();
    let v = Validator::new(&lexicon);

    let mut failures: Vec<(&str, &str, String)> = Vec::new();
    for (module, sentence) in CASES_LOG_0614 {
        if !matches!(v.validate_simple(sentence), ValidationResult::Valid) {
            let tags = v.get_tags(sentence);
            failures.push((module, sentence, format!("tags={:?}", tags)));
        }
    }
    if !failures.is_empty() {
        println!("\n--- Non-valid log-0614 cases ---");
        for (m, s, info) in &failures {
            println!("  [{}] {:?}\n      {}", m, s, info);
        }
    }
    assert!(failures.is_empty(), "{} non-valid log-0614 case(s)", failures.len());
}

/// (module, sentence) — representative sentences for the eighth wave of grammar
/// modules (probe-discovered gaps: retained-object passives, evidential
/// passives, formulaic subjunctives/optatives, complex subordinators, etc.).
/// The colloquial seventh wave (have_got, hedges) predates this harness section.
const CASES8: &[(&str, &str)] = &[
    ("passive_ditransitive", "He was given a book."),
    ("passive_ditransitive", "She was told the truth."),
    ("passive_raising", "He is said to be rich."),
    ("passive_raising", "She is believed to have left."),
    ("passive_raising", "There is said to be a problem."),
    ("object_extraposition", "I find it hard to believe."),
    ("object_extraposition", "She made it clear that she was angry."),
    ("fact_that_subject", "The fact that he lied matters."),
    ("participial_adverbial", "Once finished, the report was sent."),
    ("participial_adverbial", "While walking home, I saw a fox."),
    ("participial_adverbial", "When asked, she refused."),
    ("ing_subordinator", "Seeing that it is late, we should go."),
    ("ing_subordinator", "Assuming that it works, we win."),
    ("ing_subordinator", "Granted that he tried, he still failed."),
    ("complex_subordinator_noun", "I will help on condition that you listen."),
    ("complex_subordinator_noun", "In the event that it rains, we will cancel."),
    ("complex_subordinator_noun", "He ran for fear that he would be caught."),
    ("complex_subordinator_noun", "I agree to the extent that it is fair."),
    ("negative_adverbial_inversion", "Not until midnight did he sleep."),
    ("negative_adverbial_inversion", "Only after dinner did she relax."),
    ("alternative_question", "Do you want tea or coffee?"),
    ("alternative_question", "Is it red or blue?"),
    ("each_of_partitive", "Each of the boys has a bike."),
    ("comparative_idioms", "It was more of a request than an order."),
    ("comparative_idioms", "She is as kind as ever."),
    ("comparative_idioms", "He is by far the best player."),
    ("many_a_singular", "Many a man has tried."),
    ("many_a_singular", "Many a night she cried."),
    ("serial_verb_motion", "Go get the keys."),
    ("serial_verb_motion", "Come catch me if you can."),
    ("optative_formula", "May the best team win."),
    ("optative_formula", "Long live the king."),
    ("optative_formula", "Let there be light."),
    ("subjunctive_formulas", "It is high time we left."),
    ("subjunctive_formulas", "If only she were here."),
    ("subjunctive_formulas", "Be careful lest you fall."),
    ("no_matter_wh", "No matter what happens, we will go."),
    ("no_matter_wh", "No matter how hard he tries, he fails."),
    ("minor_interrogatives", "What if she says no?"),
    ("minor_interrogatives", "How come you are late?"),
    ("minor_interrogatives", "Why not try again?"),
    ("minor_interrogatives", "Suppose we leave early."),
    ("as_for_topic", "As for me, I prefer tea."),
    ("not_that_clause", "Not that I care."),
    ("not_that_clause", "Not that it matters."),
    ("absolute_extended", "There being no objection, we proceeded."),
    ("absolute_extended", "The rules notwithstanding, he entered."),
    ("absolute_extended", "There is no denying that she won."),
    ("concessive_formula", "Try as he might, he failed."),
    ("concessive_formula", "Much as I like it, I cannot buy it."),
    ("had_best", "You had best leave now."),
    ("view_to_gerund", "He trained with a view to winning."),
    ("exclamatory_inversion", "Am I ever tired!"),
    ("exclamatory_inversion", "Boy, did I get lucky."),
];

#[test]
fn report_eighth_pattern_coverage() {
    let lexicon = build();
    let v = Validator::new(&lexicon);

    let mut valid = 0;
    let mut failures: Vec<(&str, &str, String)> = Vec::new();

    for (module, sentence) in CASES8 {
        match v.validate_simple(sentence) {
            ValidationResult::Valid => valid += 1,
            other => {
                let tags = v.get_tags(sentence);
                failures.push((module, sentence, format!("{:?}  tags={:?}", other, tags)));
            }
        }
    }

    println!("\n=== Eighth-wave coverage: {} cases ===", CASES8.len());
    println!("  VALID:   {}", valid);
    println!("  NON-VALID: {}", failures.len());
    if !failures.is_empty() {
        println!("\n--- Non-valid cases ---");
        for (m, s, info) in &failures {
            println!("  [{}] {:?}\n      {}", m, s, info);
        }
    }
    println!();
    assert!(failures.is_empty(), "{} non-valid eighth-wave case(s)", failures.len());
}

/// (module, sentence) — ninth wave: residual probe gaps that were cleanly
/// tagged but lacked a matching frame. Rising-intonation declarative questions,
/// the semi-modal "dare", object topicalization, and gapping coordination.
const CASES9: &[(&str, &str)] = &[
    ("declarative_question", "You are coming?"),
    ("declarative_question", "You are ready?"),
    ("declarative_question", "He left already?"),
    ("dare_semimodal", "He dare not speak."),
    ("dare_semimodal", "She dare not move."),
    ("dare_semimodal", "Dare we hope?"),
    ("topicalization", "That movie, I really liked."),
    ("topicalization", "That movie, I liked."),
    ("gapping_ellipsis", "She ordered tea, and he coffee."),
    ("absolute_extended", "What with the rain and the wind, we stayed home."),
    ("alternative_question", "Are you coming or not?"),
    ("alternative_question", "Is it red or not?"),
    ("alternative_question", "Do you want it or not?"),
    ("alternative_question", "Will you help or not?"),
];

#[test]
fn report_ninth_pattern_coverage() {
    let lexicon = build();
    let v = Validator::new(&lexicon);

    let mut valid = 0;
    let mut failures: Vec<(&str, &str, String)> = Vec::new();

    for (module, sentence) in CASES9 {
        match v.validate_simple(sentence) {
            ValidationResult::Valid => valid += 1,
            other => {
                let tags = v.get_tags(sentence);
                failures.push((module, sentence, format!("{:?}  tags={:?}", other, tags)));
            }
        }
    }

    println!("\n=== Ninth-wave coverage: {} cases ===", CASES9.len());
    println!("  VALID:   {}", valid);
    println!("  NON-VALID: {}", failures.len());
    if !failures.is_empty() {
        println!("\n--- Non-valid cases ---");
        for (m, s, info) in &failures {
            println!("  [{}] {:?}\n      {}", m, s, info);
        }
    }
    println!();
    assert!(failures.is_empty(), "{} non-valid ninth-wave case(s)", failures.len());
}

/// Advanced (src/patterns/advanced/) two-clause frames: coordination and
/// trailing adverbial subordination across the number-neutral clause shapes.
/// These exercise the isolated advanced module loaded last in init_patterns.
const CASES_ADVANCED: &[&str] = &[
    // coordination with phrasal / intransitive endings
    "He walked in, and she sat down.",
    "She opened the door, and he walked in.",
    "The dog chased him, and the cat ran.",
    "The dog was barking, and the cat was sleeping.",
    // trailing adverbial subordination
    "The dog slept after the cat ran.",
    "The boy cried before the bus arrived.",
    "The cat climbed the tree after the dog was chasing it.",
    // three-clause polysyndetic chains ("and ... and ...")
    "He ran and she walked and they sat.",
    "The dog slept and the cat ran and the bird flew.",
];

#[test]
fn report_advanced_pattern_coverage() {
    let lexicon = build();
    let v = Validator::new(&lexicon);

    let mut failures: Vec<(&str, String)> = Vec::new();
    for sentence in CASES_ADVANCED {
        // Accept Valid or Warning (some carry a benign semantic warning); only a
        // hard Error counts as a coverage failure.
        match v.validate_simple(sentence) {
            ValidationResult::Error => {
                failures.push((sentence, format!("Error  tags={:?}", v.get_tags(sentence))));
            }
            _ => {}
        }
    }

    println!("\n=== Advanced multi-clause coverage: {} cases ===", CASES_ADVANCED.len());
    println!("  NON-VALID: {}", failures.len());
    for (s, info) in &failures {
        println!("  {:?}\n      {}", s, info);
    }
    println!();
    assert!(failures.is_empty(), "{} advanced multi-clause case(s) errored", failures.len());
}

/// Known-good / known-bad sentences that must keep their verdict after lexicon
/// resolver changes. Guards against regressions in core tagging.
const REGRESSION: &[(&str, bool)] = &[
    ("The cat sleeps.", true),
    ("The cats sleep.", true),
    ("She runs quickly.", true),
    ("She run quickly.", false),
    ("He is happy.", true),
    ("He are happy.", false),
    ("They are running.", true),
    ("They is running.", false),
    ("I am a doctor.", true),
    ("Me am a doctor.", false),
    ("I have two cats.", true),
    ("I have one cat.", true),
    ("I have one cats.", false),
    ("I have two cat.", false),
    ("She ate three apples.", true),
    ("He is first in line.", true),
    ("We meet here every day.", true),
    ("He opened the door and left.", true),
    ("The dog runs fast.", true),
    ("She gave him a book.", true),
    ("I want you to leave.", true),
    ("The book is on the table.", true),
    ("She sang and danced.", true),
    ("I know the answer.", true),
    // Targeted guards for the resolver rules touched by the lexicon fixes:
    ("This is her book.", true),       // "her" stays possessive Determiner before a noun
    ("They saw her yesterday.", true), // "her" object pronoun after a verb
    ("She depends on you.", true),     // "you" object after preposition
    ("He is so tall.", true),          // "so" degree adverb before adjective
    ("She walks in the morning.", true), // preposition + determiner + noun
    ("The police report was filed.", true), // compound-noun head demotion still works
    // Verb transitivity: strictly intransitive verbs reject a bare direct object,
    // but stay valid with a preposition, with no object, or as a duration phrase.
    ("A man smiles a cat.", false),       // intransitive verb + direct object
    ("A man smiles at the cat.", true),   // ... fixed with a preposition
    ("A man sleeps a cat.", false),       // pure intransitive cannot take an object
    ("A man sleeps.", true),
    ("She listens to the music.", true),
    ("The child waited a minute.", true), // temporal NP is not a direct object
    ("She runs a company.", true),        // ambitransitive verb unaffected
    ("The man walked the dog.", true),    // ambitransitive verb unaffected
    // Grammar-engine fine-tuning guards (agreement, subjunctive, frame gaps):
    // Gerund/infinitive subjects are singular — the object inside the phrase is
    // not the subject, and the finite verb must agree as singular.
    ("Reading books is useful.", true),
    ("To read books takes time.", true),
    ("To win is everything.", true),
    ("Swimming are healthy.", false),     // gerund subject takes a singular verb
    // Existential "there" agrees in number with its noun phrase.
    ("There is many people.", false),
    ("There are one cat.", false),
    ("There are three cats.", true),      // still valid
    ("There is a cat.", true),            // still valid
    // Past subjunctive "were" is licensed in irrealis (if/wish) contexts.
    ("If I were you I would leave.", true),
    ("If he were here it would help.", true),
    ("I wish I were taller.", true),
    ("I were happy.", false),             // ... but not in plain declaratives
    // Frame-gap fills.
    ("What annoys me is noise.", true),   // free-relative pseudo-cleft with object
    ("Never have I seen such things.", true), // perfect negative inversion + object
    ("He is taller than me.", true),      // comparative -er adjective recovered
    ("He is more careful than me.", true), // periphrastic "more" + adjective
];

#[test]
fn regression_known_verdicts() {
    let lexicon = build();
    let v = Validator::new(&lexicon);
    let mut failures = Vec::new();
    for (sentence, expected_valid) in REGRESSION {
        let is_valid = matches!(v.validate_simple(sentence), ValidationResult::Valid);
        if is_valid != *expected_valid {
            failures.push((sentence, *expected_valid, v.get_tags(sentence)));
        }
    }
    if !failures.is_empty() {
        println!("\n=== REGRESSIONS ===");
        for (s, exp, tags) in &failures {
            println!("  {:?} expected valid={} tags={:?}", s, exp, tags);
        }
    }
    assert!(failures.is_empty(), "{} regression(s)", failures.len());
}

#[test]
fn probe_problem_words() {
    use lexicon_grammaticae::lexicon::multi_def_speech::get_possible_types;
    let lexicon = build();
    let words = ["her","stay","so","glad","dogs","interested","might",
                 "meters","dollars","tall","herself","seems","most","London"];
    println!("\n=== Problem-word classification ===");
    for w in words {
        let dynamic = lexicon.get_type_dynamic(w);
        let possible = get_possible_types(w);
        println!("  {:12} dynamic={:?}  possible={:?}", w, dynamic, possible);
    }
    println!();
}

/// Resolve a sentence and print the part-of-speech tag for each word — handy for
/// diagnosing whether a validation failure is a pattern gap or a lexicon mis-tag.
#[test]
fn probe_resolve() {
    let lexicon = build();
    for (_module, sent) in CASES {
        let words: Vec<String> = sent.trim_end_matches(['.', '?', '!']).split_whitespace()
            .map(|w| w.to_lowercase()).collect();
        let tags = lexicon.resolve_sentence(&words);
        println!("  {:?}", sent);
        for (w, t) in words.iter().zip(&tags) {
            println!("      {:12} -> {:?}", w, t);
        }
    }
}


/// Wh-SUBJECT questions ("Who ate the food?") — added with
/// src/patterns/wh_subject_questions.rs. A wh subject is 3rd-singular, so the
/// accept/reject pair matters: the frames must take VerbSg/VerbPast and must
/// NOT take a present-plural verb. "Who saw them?" only resolves to VerbPast
/// via the wh-subject retag rule in `resolve_sentence` ("saw" first tags NounSg
/// — the cutting tool), so it guards that rule too.
#[test]
fn wh_subject_questions_accept_and_reject() {
    let lexicon = build();
    let v = Validator::new(&lexicon);

    let good = [
        "Who ate the food?",
        "What broke the window?",
        "Who eats the food?",
        "Who saw them?",
        "Who will eat the food?",
    ];
    for s in good {
        assert!(
            matches!(v.validate(s).result, ValidationResult::Valid),
            "should validate: {:?} (tags={:?})",
            s,
            v.validate(s).tags
        );
    }

    // A 3sg wh subject must not take a plural verb.
    let bad = ["Who eat the food?", "Who see them?"];
    for s in bad {
        assert!(
            !matches!(v.validate(s).result, ValidationResult::Valid),
            "should NOT validate: {:?} (tags={:?})",
            s,
            v.validate(s).tags
        );
    }
}

/// Present-perfect continuous and the other gap_closers2 families. These are
/// the intransitive tails ("They have been waiting.") that the transitive
/// frames never covered, plus agreement guards on the perfect stack.
#[test]
fn gap_closers2_families() {
    let lexicon = build();
    let v = Validator::new(&lexicon);

    let good = [
        "They have been waiting.",
        "She has been waiting.",
        "Only then did he realize the truth.",
        "Never have I seen such a thing.",
        "They go where the food is.",
        "Reading books improves the mind.",
        "Either he leaves or I do.",
        "He ate more food than she did.",
        "He ate as many apples as she did.",
    ];
    for s in good {
        assert!(
            matches!(v.validate(s).result, ValidationResult::Valid),
            "should validate: {:?} (tags={:?})",
            s,
            v.validate(s).tags
        );
    }

    let bad = [
        "They has been waiting.",
        "She have been waiting.",
        "Reading books improve the mind.",
    ];
    for s in bad {
        assert!(
            !matches!(v.validate(s).result, ValidationResult::Valid),
            "should NOT validate: {:?} (tags={:?})",
            s,
            v.validate(s).tags
        );
    }
}

/// Composite predicate complements (src/patterns/predicate_complements.rs).
///
/// Found by examples/probe_wave_composite.rs: the SIMPLE adjunct shapes all
/// already validated, so the corpus rejection mass sat in copular complements
/// that stack two licensed pieces at once. Each case below was verified to
/// REJECT before the module was added — see the module header for the controls
/// that isolate each family.
const CASES_PREDCOMP: &[(&str, &str)] = &[
    // A. coordinated predicate adjectives, each with its own PP
    ("predadj-coord-pp", "The room was cold in winter and warm in summer."),
    ("predadj-coord-pp", "It was cold in winter and warm in summer."),
    ("predadj-coord-pp", "The room was cold in the winter and warm in the summer."),
    ("predadj-coord-pp", "The rooms were cold in winter and warm in summer."),
    ("predadj-coord-pp", "The house was cold in winter and warm in the summer."),
    // B. copula + past participle + to-infinitive complement
    ("becop-part-tobe", "We are determined to be teachers."),
    ("becop-part-tobe", "She is expected to be a teacher."),
    ("becop-part-tobe", "He was said to be a teacher."),
    ("becop-part-tobe", "The man is said to be a teacher."),
    ("becop-part-tobe", "The men are said to be teachers."),
    ("becop-part-tobe", "She is expected to be a teacher in the city."),
    // C. partitive subject + plural verb group
    ("partitive-vpl", "Some of you have come here."),
    ("partitive-vpl", "Some of you have come."),
    ("partitive-vpl", "Some of you have a book."),
    ("partitive-vpl", "Some of you have come to the city."),
];

#[test]
fn report_predicate_complement_coverage() {
    let lexicon = build();
    let v = Validator::new(&lexicon);

    let mut failures: Vec<(&str, &str, String)> = Vec::new();
    for (family, sentence) in CASES_PREDCOMP {
        if !matches!(v.validate_simple(sentence), ValidationResult::Valid) {
            let tags = v.get_tags(sentence);
            failures.push((family, sentence, format!("tags={:?}", tags)));
        }
    }

    println!("\n=== Predicate-complement coverage: {} cases ===", CASES_PREDCOMP.len());
    println!("  VALID:     {}", CASES_PREDCOMP.len() - failures.len());
    println!("  NON-VALID: {}", failures.len());
    for (f, s, info) in &failures {
        println!("  [{}] {:?}\n      {}", f, s, info);
    }
    assert!(failures.is_empty(), "{} non-valid predicate-complement case(s)", failures.len());
}

/// Precision guard for the three families above. Adding a frame can only widen
/// what matches, so each near-miss here differs from a licensed case by exactly
/// one thing (agreement, a truncated conjunct, a bare determiner) and must
/// still be rejected.
#[test]
fn predicate_complements_do_not_over_accept() {
    let lexicon = build();
    let v = Validator::new(&lexicon);

    let bad = [
        // subject-verb agreement inside the partitive
        "Some of you has come here.",
        "Some of the men has come.",
        // "a" is not a partitive quantifier
        "A of you have come.",
        // truncated second conjunct — the PP has no object
        "The room was cold in winter and warm in.",
        // number clash in the to-be complement
        "She is expected to be a teachers.",
        // dangling determiner in the complement
        "He is said to be a.",
        // the copula must agree with its subject
        "We is determined to be teachers.",
    ];
    for s in bad {
        assert!(
            !matches!(v.validate(s).result, ValidationResult::Valid),
            "should NOT validate: {:?} (tags={:?})",
            s,
            v.validate(s).tags
        );
    }
}

/// The semantic companion to family A. A coordinated predicate adjective
/// predicates of the copular SUBJECT, not of the nearest noun, so the sense
/// checker must judge the trailing conjunct too — otherwise the new frames
/// would let "the car was cold in winter and delicious in summer" through
/// unremarked. Before the coherence fix, only the conjunct sitting directly
/// after the copula was ever judged.
#[test]
fn coordinated_predicate_adjectives_are_sense_checked() {
    let lexicon = build();
    let v = Validator::new(&lexicon);

    let flagged = [
        "The car was cold in winter and delicious in summer.",
        "The car was cold and delicious.",
    ];
    for s in flagged {
        let d = v.validate(s);
        assert_eq!(d.result, ValidationResult::Valid, "grammar should pass: {s:?}");
        let sense = d.sense.unwrap_or_else(|| panic!("no sense verdict for {s:?}"));
        assert!(
            sense.violations.iter().any(|vi| vi.contains("delicious")),
            "trailing conjunct not judged for {s:?}: {:?}",
            sense.violations
        );
    }

    // ...and a sensible coordination must stay unflagged.
    let d = v.validate("The car was cold in winter and warm in summer.");
    assert_eq!(d.result, ValidationResult::Valid);
    if let Some(sense) = d.sense {
        assert!(sense.violations.is_empty(), "false positive: {:?}", sense.violations);
    }
}

/// A predicate adjective predicates of the NP HEAD, not of a noun sitting in
/// that NP's prepositional postmodifier. Taking the nearest noun was wrong in
/// BOTH directions: it flagged good sentences ("the soup in the house is
/// delicious" → "'house' can't be 'delicious'") and missed real violations
/// ("the car in the kitchen is delicious" tested the kitchen and said nothing).
#[test]
fn predicate_adjective_binds_to_the_np_head_not_a_pp_object() {
    let lexicon = build();
    let v = Validator::new(&lexicon);

    let flags = |s: &str| -> Vec<String> {
        let d = v.validate(s);
        assert_eq!(d.result, ValidationResult::Valid, "grammar should pass: {s:?}");
        d.sense.map(|x| x.violations).unwrap_or_default()
    };

    // Head is edible → no complaint, whatever the postmodifier contains.
    for s in [
        "The soup in the house is delicious.",
        "The bread on the table is delicious.",
        "The stew in the pot is delicious.",
    ] {
        assert!(flags(s).is_empty(), "false positive on {s:?}: {:?}", flags(s));
    }

    // Head is NOT edible → the head is what gets named.
    let v1 = flags("The car in the kitchen is delicious.");
    assert!(
        v1.iter().any(|x| x.contains("car")),
        "should flag the head noun: {v1:?}"
    );
    assert!(
        !v1.iter().any(|x| x.contains("kitchen")),
        "must not blame the PP object: {v1:?}"
    );
}

/// The surface subject of a passive is the patient and is rightly exempt from
/// the agent checks — but that left the real agent, the `by`-phrase, judged by
/// nothing, so "the rock ate the apple" was flagged while its passive
/// paraphrase sailed through. Active and passive must agree.
#[test]
fn passive_by_agent_is_judged_like_an_active_subject() {
    let lexicon = build();
    let v = Validator::new(&lexicon);
    let flags = |s: &str| -> Vec<String> {
        v.validate(s).sense.map(|x| x.violations).unwrap_or_default()
    };

    for s in ["The apple was eaten by the rock.", "The bread got eaten by the rock."] {
        assert!(
            flags(s).iter().any(|x| x.contains("rock")),
            "inanimate agent should be flagged: {s:?} -> {:?}",
            flags(s)
        );
    }

    // ...and the exemptions still hold.
    for s in [
        "The apple was eaten by the dog.",   // animate agent
        "The law was approved by the committee.", // institution acts through members
        "The story is told.",                // agentless passive
        "The apple was eaten in the kitchen.", // a PP that is not an agent
    ] {
        assert!(flags(s).is_empty(), "false positive on {s:?}: {:?}", flags(s));
    }
}

/// "know how to <VP>" where the infinitive takes its own complement. The BARE
/// case already validated ("they know how to swim"), so the gap was never the
/// wh-infinitive frame itself — only its transitive and object-complement
/// variants, every one of which rejected before.
#[test]
fn wh_infinitive_complements_validate_and_keep_agreement() {
    let lexicon = build();
    let v = Validator::new(&lexicon);

    for s in [
        "They know how to keep it real.",
        "They know how to keep it.",
        "He learned how to drive a car.",
        "They know how to make it better.",
        "She knows how to keep the house clean.",
        // the bare cases must keep working
        "They know how to swim.",
        "They know what to do.",
    ] {
        assert!(
            matches!(v.validate(s).result, ValidationResult::Valid),
            "should validate: {s:?} (tags={:?})",
            v.validate(s).tags
        );
    }

    // Widening a frame can only loosen it, so agreement must still bite.
    for s in [
        "They knows how to keep it real.",
        "She know how to keep it real.",
        "The boys knows how to drive a car.",
        "They know how to keep it the.",
    ] {
        assert!(
            !matches!(v.validate(s).result, ValidationResult::Valid),
            "should NOT validate: {s:?} (tags={:?})",
            v.validate(s).tags
        );
    }
}

/// "My mother's name is Jovetta." — a possessive subject with a PROPER NOUN
/// predicate.
///
/// The symptom pointed at vocabulary, not structure: "...is Mary" validated
/// while "...is Jovetta" did not, which looks like an unknown name. It wasn't.
/// Jovetta resolves ProperNoun and works everywhere else; Mary only succeeded
/// because a common first name also carries a NOUN reading with a pattern
/// behind it. The frame was blocked for every name the lexicon does not ship.
#[test]
fn possessive_subjects_take_a_proper_noun_predicate() {
    let lexicon = build();
    let v = Validator::new(&lexicon);

    for s in [
        "My mother's name is Jovetta.",
        "My mother's name is Jovetta Smith.",
        "My dear mother's name is Jovetta.",
        "My mother's full name is Jovetta.",
        "The dog's name is Rex.",
        "His father's name is Rex.",
        "My mother's friend is Jovetta.",
        "My brother's names are Jovetta and Rex.",
        // A shipped name must keep working, and so must the predicate types
        // that already did.
        "My mother's name is Mary.",
        "My mother's name is a secret.",
        "His brother's car is red.",
    ] {
        assert!(
            matches!(v.validate(s).result, ValidationResult::Valid),
            "should validate: {s:?} (tags={:?})",
            v.validate(s).tags
        );
    }

    // Adding a frame can only widen what matches, so the near-misses must stay
    // rejected: no copula, and no predicate.
    for s in ["My mother's name Jovetta.", "My mother's is Jovetta."] {
        assert!(
            !matches!(v.validate(s).result, ValidationResult::Valid),
            "should NOT validate: {s:?} (tags={:?})",
            v.validate(s).tags
        );
    }
}

/// No two patterns may share a shape.
///
/// Matching takes the FIRST pattern whose slots fit, so a second pattern with
/// the same slot sequence, purpose and category is unreachable — it can never
/// change a verdict, and it costs a scan slot on every sentence that does not
/// match. Forty-odd modules author patterns as nested loops over overlapping
/// tables and nothing checked, so **19% of the set was duplicates**: 24,388
/// patterns. `Lexicon::dedup_patterns` sweeps them at the end of
/// `init_patterns`; this holds the line.
///
/// If this fires, do NOT relax it — a new module has started authoring shapes
/// another already had, and the sweep should have caught it. That means
/// something now edits patterns after the sweep runs.
#[test]
fn no_two_patterns_share_a_shape() {
    use std::collections::HashMap;

    let lexicon = build();
    let mut seen: HashMap<String, &str> = HashMap::new();
    let mut clashes: Vec<(&str, &str)> = Vec::new();
    for p in &lexicon.patterns {
        // The matcher's identity for a pattern: slots (type + optionality +
        // sub-category), purpose, category. The NAME is deliberately excluded.
        let key = format!(
            "{:?}|{:?}|{:?}",
            p.slots
                .iter()
                .map(|s| (&s.word_type, s.optional, &s.sub))
                .collect::<Vec<_>>(),
            p.purpose,
            p.category
        );
        match seen.get(&key) {
            Some(first) => clashes.push((p.name.as_str(), first)),
            None => {
                seen.insert(key, p.name.as_str());
            }
        }
    }
    assert!(
        clashes.is_empty(),
        "{} unreachable duplicate pattern(s); first few: {:?}",
        clashes.len(),
        &clashes[..clashes.len().min(5)]
    );
}
