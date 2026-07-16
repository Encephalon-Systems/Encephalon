// examples/probe_wave2.rs - Fresh gap battery for the next pattern wave.
// Targets families probe_wave.rs never covered, plus the three constructions
// long noted as "blocked downstream" (present perfect, object-gap relatives,
// leading subordination) to find out whether they are pattern gaps or engine
// gaps.
use lexicon_grammaticae::{init_patterns, Lexicon, Validator, ValidationResult};

const CANDIDATES: &[(&str, &str)] = &[
    // --- present perfect (long-standing "blocked" note) ---
    ("pres_perfect", "They have eaten the food."),
    ("pres_perfect", "She has finished the work."),
    ("pres_perfect", "He has seen the dog."),
    ("pres_perfect_neg", "They have not eaten the food."),
    ("pres_perfect_q", "Have they eaten the food?"),
    ("pres_perfect_cont", "They have been waiting."),
    ("pres_perfect_cont", "She has been reading the book."),
    // --- past perfect ---
    ("past_perfect", "They had eaten the food."),
    ("past_perfect", "She had finished the work."),
    // --- modal perfect / passive stacks ---
    ("modal_perfect", "They could have eaten the food."),
    ("modal_perf_pass", "It could have been done."),
    ("modal_passive", "It must be finished."),
    ("perfect_passive", "The work has been finished."),
    // --- object-gap relatives ("blocked" note) ---
    ("objgap_rel", "The book that she wrote is good."),
    ("objgap_rel", "The boy that they like eats the food."),
    ("objgap_rel_bare", "The book she wrote is good."),
    ("objgap_rel_whom", "The man whom they saw left."),
    // --- subject-gap relatives (should pass; control) ---
    ("subjgap_rel", "The boy who eats the food is happy."),
    // --- leading subordination ---
    ("lead_sub_because", "Because it rained, they stayed."),
    ("lead_sub_when", "When the boy left, she cried."),
    ("lead_sub_if", "If it rains, they will stay."),
    ("lead_sub_although", "Although he tried, he failed."),
    ("lead_sub_after", "After they ate, they slept."),
    // --- serial / asyndetic coordination ---
    ("serial_np", "He bought apples, pears, and figs."),
    ("serial_adj", "The big, red, round ball rolled."),
    ("serial_vp", "She came, she saw, she conquered."),
    // --- reported / embedded questions ---
    ("embedded_q", "I know where he went."),
    ("embedded_q", "She asked why they left."),
    ("embedded_whether", "He wondered whether it was true."),
    // --- used to / would habitual ---
    ("used_to", "They used to live here."),
    ("would_habitual", "He would sit for hours."),
    // --- comparative structures ---
    ("comparative_than", "She is taller than her brother."),
    ("superlative", "He is the tallest boy in the class."),
    ("as_as", "She is as tall as her brother."),
    // --- ditransitive / dative ---
    ("ditransitive", "She gave him the book."),
    ("dative_shift", "She gave the book to him."),
    // --- object complement ---
    ("obj_complement", "They elected him president."),
    ("obj_complement_adj", "She painted the door red."),
    // --- infinitival complements ---
    ("want_to", "They want to leave."),
    ("want_obj_to", "She wants him to leave."),
    ("try_to", "He tried to open the door."),
    // --- gerund complements ---
    ("enjoy_ing", "They enjoy reading books."),
    ("stop_ing", "He stopped smoking."),
    // --- there existential variants ---
    ("there_past", "There was a boy in the garden."),
    ("there_pl", "There are three boys in the garden."),
    // --- passive with agent ---
    ("passive_agent", "The food was eaten by the dog."),
    ("passive_ditrans", "He was given the book."),
    // --- questions ---
    ("wh_obj_q", "What did they eat?"),
    ("wh_subj_q", "Who ate the food?"),
    ("yes_no_q", "Did they eat the food?"),
    ("tag_q", "They left, didn't they?"),
    // --- conditionals ---
    ("cond_second", "If they had money, they would buy the house."),
    ("cond_third", "If they had left, they would have arrived."),
    // --- subjunctive ---
    ("subjunctive", "I suggest that he leave."),
    ("subjunctive_were", "If I were rich, I would travel."),
    // --- misc real prose ---
    ("appositive", "The dog, a large animal, barked."),
    ("participial", "Running quickly, he caught the bus."),
    ("adv_fronted", "Yesterday, they left the house."),
    ("pp_fronted", "In the garden, the boys played."),
    ("coord_clause", "They ate the food and she drank the water."),
    ("not_only", "He not only sings but also dances."),
];

fn main() {
    let mut lexicon = Lexicon::new();
    lexicon.load_all();
    init_patterns(&mut lexicon);
    let v = Validator::new(&lexicon);
    let mut gaps = 0;
    for (fam, s) in CANDIDATES {
        let d = v.validate(s);
        if !matches!(d.result, ValidationResult::Valid) {
            gaps += 1;
            println!("[GAP] [{}] {:?}\n      tags={:?}", fam, s, d.tags);
        }
    }
    println!("\n=== {} candidates, {} gaps ===", CANDIDATES.len(), gaps);
}
