// examples/probe_wave.rs - Fresh gap battery for the next pattern wave.
use lexicon_grammaticae::{init_patterns, Lexicon, Validator, ValidationResult};

const CANDIDATES: &[(&str, &str)] = &[
    // --- residual gaps from probe_gaps ---
    ("optative_may", "May you live long."),
    ("optative_may", "May the force be with you."),
    ("why_not", "Why not ask her?"),
    ("why_not", "Why not try the door?"),
    ("dont_you_dare", "Don't you dare touch that."),
    ("vocative", "John, come here."),
    ("vocative", "Come here, John."),
    ("vocative", "Martin, we found the box."),
    // --- this session's found gaps ---
    ("wh_det_subject", "Which boy eats the food?"),
    ("wh_det_subject", "Which boys eat the food?"),
    ("wh_det_subject", "What girl likes the dog?"),
    ("sg3_proper_verb", "God blesses them."),
    // --- wh measure/attribute questions ---
    ("how_adj_q", "How old are you?"),
    ("how_adj_q", "How far is the station?"),
    ("how_much_q", "How much does it cost?"),
    ("how_many_q", "How many people came?"),
    ("what_time_q", "What time is it?"),
    ("whose_q", "Whose book is this?"),
    // --- negative inversion openers ---
    ("no_sooner", "No sooner had he left than she called."),
    ("hardly_when", "Hardly had he arrived when it started."),
    ("scarcely_when", "Scarcely had we sat down when the phone rang."),
    // --- absolutes / speaking adjuncts ---
    ("speaking_adjunct", "Generally speaking, dogs are loyal."),
    ("speaking_adjunct", "Strictly speaking, that is wrong."),
    ("judging_by", "Judging by his face, he lost."),
    ("truth_be_told", "Truth be told, I forgot."),
    ("believe_it_or_not", "Believe it or not, he won."),
    // --- concessive inversion ---
    ("try_as", "Try as he might, he failed."),
    ("much_as", "Much as I admire him, I disagree."),
    // --- formulae / minor clauses ---
    ("so_be_it", "So be it."),
    ("if_need_be", "If need be."),
    ("come_rain", "Come rain or shine."),
    ("better_late", "Better late than never."),
    ("the_sooner", "The sooner, the better."),
    ("once_upon", "Once upon a time, there lived a king."),
    // --- idiomatic clause frames ---
    ("let_alone", "He cannot walk, let alone run."),
    ("as_good_as", "He as good as admitted it."),
    ("goes_without", "It goes without saying that he won."),
    ("all_of_a_sudden", "All of a sudden, he left."),
    ("by_and_large", "By and large, it works."),
    // --- polite / tag imperatives ---
    ("imper_tag", "Pass the salt, will you?"),
    ("lets_not", "Let's not argue."),
    ("shall_we", "Shall we dance?"),
    ("would_you_mind", "Would you mind closing the window?"),
    // --- misc clause types ---
    ("it_takes", "It takes two hours to get there."),
    ("there_seems", "There seems to be a problem."),
    ("said_to_be", "He is said to be rich."),
    ("causative_made", "She made him cry."),
    ("happen_to", "Do you happen to know the answer?"),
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
