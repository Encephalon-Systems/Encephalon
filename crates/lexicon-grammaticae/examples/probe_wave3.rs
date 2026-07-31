// examples/probe_wave3.rs - Hard gap battery: rarer/complex constructions.
// probe_wave2 closed at 2/61, so this battery pushes into wh-subject questions,
// perfect/nonfinite stacks, multi-clause embedding, ellipsis and anaphora.
use lexicon_grammaticae::{init_patterns, Lexicon, Validator, ValidationResult};

const CANDIDATES: &[(&str, &str)] = &[
    // --- wh-SUBJECT questions (probe_wave2 found "Who ate the food?" open) ---
    ("wh_subj_past", "Who ate the food?"),
    ("wh_subj_past", "What broke the window?"),
    ("wh_subj_pres", "Who eats the food?"),
    ("wh_subj_be", "Who is the boy?"),
    ("wh_subj_obj", "Who saw them?"),
    ("wh_subj_modal", "Who will eat the food?"),
    // --- perfect continuous / nonfinite stacks ---
    ("perf_cont", "They have been waiting."),
    ("perf_cont_obj", "She has been reading the book."),
    ("past_perf_cont", "They had been waiting."),
    ("perf_inf", "He seems to have left."),
    ("pass_inf", "He wants to be paid."),
    ("perf_pass_inf", "It seems to have been finished."),
    ("modal_perf_cont", "He must have been sleeping."),
    // --- cleft / pseudo-cleft / extraposition ---
    ("it_cleft", "It was John who left."),
    ("it_cleft_obj", "It was the book that she wrote."),
    ("pseudo_cleft", "What I want is a book."),
    ("extraposition", "It is likely that he left."),
    ("expletive_obj", "I find it strange that he left."),
    // --- raising / tough / control ---
    ("raising", "He seems to be tired."),
    ("tough_move", "He is easy to please."),
    ("tough_move", "The book is hard to read."),
    ("control_persuade", "She persuaded him to leave."),
    // --- negative / degree inversion ---
    ("not_until", "Not until then did he realize."),
    ("only_then", "Only then did he realize the truth."),
    ("never_have", "Never have I seen such a thing."),
    ("so_adj_that", "So tired was he that he slept."),
    ("such_that", "Such was his anger that he left."),
    ("little_did", "Little did they know."),
    // --- fronted / absolute constructions ---
    ("absolute", "His work finished, he left."),
    ("absolute_with", "The boy ran, his dog following him."),
    ("quotative", "I am tired, he said."),
    // --- nominal relatives / free relatives ---
    ("free_rel_subj", "Whoever comes is welcome."),
    ("free_rel_obj", "They eat whatever they find."),
    ("free_rel_where", "They go where the food is."),
    // --- multiple embedding ---
    ("double_rel", "The man who lives in the house that Jack built died."),
    ("that_that", "He said that the boy who left was tired."),
    ("deep_embed", "She knows that they think that he left."),
    // --- gerund with subject ---
    ("poss_gerund", "I dislike his smoking."),
    ("acc_gerund", "I remember him leaving."),
    ("gerund_subj_obj", "Reading books improves the mind."),
    // --- ellipsis / anaphora ---
    ("vp_ellipsis", "She can swim and he can too."),
    ("do_so", "He asked her to leave and she did so."),
    ("so_do_i", "They like the food and so do I."),
    ("sluicing", "He left, but I do not know why."),
    ("comparative_ellipsis", "She eats more than he does."),
    // --- coordination edge cases ---
    ("right_node", "He wrote and she edited the book."),
    ("coord_pp", "The boy in the garden and the girl in the house left."),
    ("either_or", "Either he leaves or I do."),
    ("neither_nor", "Neither the boy nor the girl left."),
    // --- comparative correlative / sub-deletion ---
    ("the_more", "The more he ate, the fatter he got."),
    ("comp_subdel", "He ate more food than she did."),
    ("as_many_as", "He ate as many apples as she did."),
    // --- semi-modals / preference ---
    ("had_better", "You had better leave."),
    ("would_rather", "I would rather stay here."),
    ("be_supposed", "He is supposed to leave."),
    ("used_to_neg", "They did not use to live here."),
    // --- misc prose realism ---
    ("heavy_shift", "She gave to the boy all the books that she owned."),
    ("appos_proper", "John, the teacher, left."),
    ("date_adjunct", "On Monday, they left the house."),
    ("adv_mid", "He quickly ate the food."),
    ("pp_stack", "The boy walked to the house in the garden."),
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
