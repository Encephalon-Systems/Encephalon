// examples/probe_gaps.rs - Probe for grammatical constructions not yet covered.
// Run with: cargo run --example probe_gaps

use lexicon_grammaticae::{init_patterns, Lexicon, Validator, ValidationResult};

const CANDIDATES: &[(&str, &str)] = &[
    // --- optative / formulaic may-inversion ---
    ("optative_may", "May you live long."),
    ("optative_may", "May the best team win."),
    ("optative_may", "Long live the king."),
    // --- lest clauses ---
    ("lest_clause", "Be careful lest you fall."),
    ("lest_clause", "She whispered lest anyone hear her."),
    // --- if only exclamation ---
    ("if_only", "If only I had known."),
    ("if_only", "If only she were here."),
    // --- it is high time + past ---
    ("high_time", "It is high time we left."),
    ("high_time", "It is time you went home."),
    // --- no matter wh- ---
    ("no_matter_wh", "No matter what happens, we will go."),
    ("no_matter_wh", "No matter how hard he tries, he fails."),
    // --- what if / suppose suggestions ---
    ("what_if", "What if we fail?"),
    ("what_if", "What if she says no?"),
    ("suppose_suggestion", "Suppose we leave early."),
    ("suppose_suggestion", "Supposing it rains, what then?"),
    // --- how come / why not ---
    ("how_come", "How come you are late?"),
    ("why_not", "Why not try again?"),
    ("why_not", "Why not ask her?"),
    // --- topicalization / as for ---
    ("as_for_topic", "As for me, I prefer tea."),
    ("as_for_topic", "As for the rest, it can wait."),
    ("fronted_object", "That movie, I really liked."),
    // --- gapping ellipsis ---
    ("gapping", "She ordered tea, and he coffee."),
    // --- not that ... ---
    ("not_that", "Not that I care."),
    ("not_that", "Not that it matters."),
    // --- echo / declarative questions ---
    ("echo_question", "You did what?"),
    ("declarative_question", "You are coming?"),
    // --- alternative questions ---
    ("alt_question", "Do you want tea or coffee?"),
    ("alt_question", "Is it red or blue?"),
    // --- exclamatory inversion ---
    ("excl_inversion", "Boy, did I get lucky."),
    ("excl_inversion", "Am I ever tired!"),
    // --- negative imperative dare ---
    ("dont_you_dare", "Don't you dare touch that."),
    ("dare_bare", "He dare not speak."),
    // --- quotative inversion ---
    ("quotative", "Hello, said John."),
    // --- there being absolute ---
    ("there_being", "There being no objection, we proceeded."),
    // --- what with absolute ---
    ("what_with", "What with the rain and the wind, we stayed home."),
    // --- many a + singular ---
    ("many_a", "Many a man has tried."),
    ("many_a", "Many a night she cried."),
    // --- anticipatory it object ---
    ("it_object", "I find it hard to believe."),
    ("it_object", "She made it clear that she was angry."),
    // --- passive ditransitive ---
    ("passive_ditrans", "He was given a book."),
    ("passive_ditrans", "She was told the truth."),
    // --- be said to (passive raising) ---
    ("said_to", "He is said to be rich."),
    ("said_to", "She is believed to have left."),
    // --- seeing that / considering that / granted that / assuming that ---
    ("seeing_that", "Seeing that it is late, we should go."),
    ("considering_that", "Considering that he is new, he did well."),
    ("assuming_that", "Assuming that it works, we win."),
    ("granted_that", "Granted that he tried, he still failed."),
    // --- on condition that / in the event that / for fear that / to the extent that ---
    ("on_condition", "I will help on condition that you listen."),
    ("in_the_event", "In the event that it rains, we will cancel."),
    ("for_fear_that", "He ran for fear that he would be caught."),
    ("to_the_extent", "I agree to the extent that it is fair."),
    // --- so much so that ---
    ("so_much_so", "He was tired, so much so that he slept."),
    // --- much as / try as ---
    ("much_as", "Much as I like it, I cannot buy it."),
    ("try_as", "Try as he might, he failed."),
    // --- once/while + participle ---
    ("once_participle", "Once finished, the report was sent."),
    ("while_participle", "While walking home, I saw a fox."),
    ("when_participle", "When asked, she refused."),
    // --- a N of a N ---
    ("n_of_a_n", "He is a giant of a man."),
    // --- more of a X than ---
    ("more_of_a", "It was more of a request than an order."),
    // --- prefer X to Y ---
    ("prefer_to", "I prefer tea to coffee."),
    // --- notwithstanding ---
    ("notwithstanding", "The rules notwithstanding, he entered."),
    // --- vocative ---
    ("vocative", "John, come here."),
    ("vocative", "Come here, John."),
    // --- right dislocation ---
    ("dislocation", "He is a genius, that man."),
    // --- the fact that subject ---
    ("fact_that_subj", "The fact that he lied matters."),
    // --- there's no denying ---
    ("no_denying", "There is no denying that she won."),
    // --- come/go bare verb ---
    ("come_bare", "Come catch me if you can."),
    ("go_bare", "Go get the keys."),
    // --- let there be ---
    ("let_there_be", "Let there be light."),
    // --- with a view to / on the verge of ---
    ("view_to", "He trained with a view to winning."),
    ("verge_of", "She is on the verge of crying."),
    // --- not until inversion ---
    ("not_until", "Not until midnight did he sleep."),
    ("only_after", "Only after dinner did she relax."),
    ("little_did", "Little did he know."),
    // --- would sooner ---
    ("would_sooner", "I would sooner die than surrender."),
    // --- had best ---
    ("had_best", "You had best leave now."),
    // --- double passive existential ---
    ("there_said", "There is said to be a problem."),
    // --- as ... as ever ---
    ("as_ever", "She is as kind as ever."),
    // --- by far superlative ---
    ("by_far", "He is by far the best player."),
    // --- each/every + of ---
    ("each_of", "Each of the boys has a bike."),
    // --- one another ---
    ("one_another", "They respect one another."),
];

fn main() {
    let mut lexicon = Lexicon::new();
    lexicon.load_all();
    init_patterns(&mut lexicon);
    let v = Validator::new(&lexicon);

    let mut valid = 0;
    let mut bad: Vec<(&str, &str, &str)> = Vec::new();

    for (group, sentence) in CANDIDATES {
        match v.validate_simple(sentence) {
            ValidationResult::Valid => valid += 1,
            ValidationResult::Warning => bad.push((group, sentence, "WARN")),
            ValidationResult::Error => bad.push((group, sentence, "ERROR")),
        }
    }

    println!("=== Gap probe: {} candidates ===", CANDIDATES.len());
    println!("  already VALID: {}", valid);
    println!("  gaps: {}", bad.len());
    for (g, s, r) in &bad {
        println!("  [{:5}] [{}] {:?}", r, g, s);
        println!("          tags={:?}", v.get_tags(s));
    }
}
