// What Lingua would add to Lexi, measured on Lingua's own 64 prompts.
//
//   cargo run --release -p lexi --example probe_lingua_hybrid
//
// For each prompt (names and activities filled in as Ada / rowing) prints
// Lexi's reply, whether it is a LAST-RESORT acknowledgement (the silence the
// hybrid fills), Lingua's raw reply, and whether the grammar engine accepts
// Lingua's reply as a sentence. "held" marks the phrasing Lingua never trained
// on. The summary line is the number the hybrid exists to move.
use lexi::answer::{is_last_resort, reply_to_turn, Context, Mind};
use lexicon_grammaticae::validator::ValidationResult;
use lexicon_grammaticae::{init_patterns, Lexicon, Validator};

const CASES: &[(&str, &str, bool)] = &[
    ("What do you like about rowing, Ada?", "I'm Ada. I like rowing.", false),
    ("What do you like about rowing, Ada?", "I'm Ada. I love rowing.", false),
    ("What do you like about rowing, Ada?", "I am Ada. I enjoy rowing.", false),
    ("What do you like about rowing, Ada?", "I'm Ada. I enjoy rowing.", true),
    ("Nice to meet you, Ada. How often do you practice rowing?", "My name is Ada. I enjoy rowing.", false),
    ("Nice to meet you, Ada. How often do you practice rowing?", "My name is Ada. I love rowing.", false),
    ("Nice to meet you, Ada. How often do you practice rowing?", "My name is Ada. I like rowing.", false),
    ("Nice to meet you, Ada. How often do you practice rowing?", "My name is Ada. I really enjoy rowing.", true),
    ("Ada likes rowing.", "Ada likes rowing. Who likes it?", false),
    ("Ada likes rowing.", "Ada likes rowing. What does Ada like?", false),
    ("Ada likes rowing.", "Ada likes rowing. Who likes rowing?", false),
    ("Ada likes rowing.", "Ada likes rowing. Who really likes it?", true),
    ("Did you and Ada enjoy rowing?", "I went rowing with Ada.", false),
    ("Did you and Ada enjoy rowing?", "I tried rowing with Ada.", false),
    ("Did you and Ada enjoy rowing?", "I went rowing with Ada today.", false),
    ("Did you and Ada enjoy rowing?", "Today I went rowing with Ada.", true),
    ("What do you enjoy about rowing?", "I like rowing.", false),
    ("What do you enjoy about rowing?", "I enjoy rowing.", false),
    ("What do you enjoy about rowing?", "I really love rowing.", false),
    ("What do you enjoy about rowing?", "I really like rowing.", true),
    ("How did rowing go?", "I tried rowing today.", false),
    ("How did rowing go?", "I went rowing today.", false),
    ("How did rowing go?", "I tried rowing.", false),
    ("How did rowing go?", "Today I tried rowing.", true),
    ("What made you want to try rowing?", "I want to try rowing.", false),
    ("What made you want to try rowing?", "I would like to try rowing.", false),
    ("What made you want to try rowing?", "I want to learn rowing.", false),
    ("What made you want to try rowing?", "I would really like to try rowing.", true),
    ("Nice to meet you, Ada. How are you?", "I'm Ada.", false),
    ("Nice to meet you, Ada. How are you?", "My name is Ada.", false),
    ("Nice to meet you, Ada. How are you?", "I am Ada.", false),
    ("Nice to meet you, Ada. How are you?", "Hello, I'm Ada.", true),
    ("What happened?", "I'm sad.", false),
    ("What happened?", "I feel sad.", false),
    ("What happened?", "I'm feeling sad.", false),
    ("What happened?", "I feel really sad.", true),
    ("What are you excited about?", "I'm excited.", false),
    ("What are you excited about?", "I feel excited.", false),
    ("What are you excited about?", "I'm feeling excited.", false),
    ("What are you excited about?", "I feel really excited.", true),
    ("Would you like to take a break?", "I'm tired.", false),
    ("Would you like to take a break?", "I feel tired.", false),
    ("Would you like to take a break?", "I'm feeling tired.", false),
    ("Would you like to take a break?", "I feel really tired.", true),
    ("Hello! How are you?", "Hi!", false),
    ("Hello! How are you?", "Hello!", false),
    ("Hello! How are you?", "Hi there!", false),
    ("Hello! How are you?", "Hello there!", true),
    ("You're welcome!", "Thanks!", false),
    ("You're welcome!", "Thank you!", false),
    ("You're welcome!", "Thanks for the help!", false),
    ("You're welcome!", "Thank you for the help!", true),
    ("Goodbye! See you soon.", "Bye!", false),
    ("Goodbye! See you soon.", "Goodbye!", false),
    ("Goodbye! See you soon.", "See you soon!", false),
    ("Goodbye! See you soon.", "See you!", true),
    ("What would you rather do?", "I don't like rowing.", false),
    ("What would you rather do?", "I don't enjoy rowing.", false),
    ("What would you rather do?", "I dislike rowing.", false),
    ("What would you rather do?", "I don't really like rowing.", true),
    ("What do you and Ada like about rowing?", "Ada and I like rowing.", false),
    ("What do you and Ada like about rowing?", "Ada and I enjoy rowing.", false),
    ("What do you and Ada like about rowing?", "Ada and I love rowing.", false),
    ("What do you and Ada like about rowing?", "Ada and I really like rowing.", true),
];

fn main() {
    let mut lex = Lexicon::new();
    lex.load_all();
    init_patterns(&mut lex);
    let v = Validator::new(&lex);
    let model = lexi::lingua::model().expect("shipped Lingua checkpoint");

    let (mut silent, mut filled, mut valid_fill) = (0, 0, 0);
    for (want, prompt, held) in CASES {
        let (mut ctx, mut mind) = (Context::new(), Mind::new());
        let lexi_reply = reply_to_turn(&mut ctx, &mut mind, &lex, &v, prompt);
        let fallback = is_last_resort(&lexi_reply);
        let raw = model.reply(prompt);
        let grammatical = raw
            .as_deref()
            .is_some_and(|r| matches!(v.validate(r).result, ValidationResult::Valid));
        if fallback {
            silent += 1;
            if raw.is_some() {
                filled += 1;
                valid_fill += usize::from(grammatical);
            }
        }
        println!(
            "{} {:<5} {:<42} | lexi: {:<48} | lingua: {:?} {}{}",
            if fallback { "SILENT" } else { "      " },
            if *held { "held" } else { "" },
            prompt,
            lexi_reply.lines().next().unwrap_or(""),
            raw,
            if grammatical { "valid" } else { "-" },
            if raw.as_deref() == Some(*want) { "" } else { "  (not the trained reply)" },
        );
    }
    println!(
        "\n{silent}/{} prompts get a last-resort reply from Lexi; Lingua answers {filled} of them, {valid_fill} grammatically.",
        CASES.len()
    );
}
