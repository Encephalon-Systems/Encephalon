// The engine as Lingua's reader, measured. Lingua is never retrained; what
// moves is how many prompts it can be GIVEN.
//
//   cargo run --release -p lexi --example probe_lingua_read
//
// Three tables:
//   1. Lingua's own training prompts (names/activities filled): it reads
//      every one RAW, so the reader is never consulted — the property that
//      a prompt Lingua already reads cannot change.
//   2. Paraphrases with the reply family they should reach: RAW reply vs the
//      reply to the engine's READING, and the steps taken.
//   3. Prompts that must stay UNREAD (negation, unknown content, a dislike
//      of a situation) — a reading here is a precision failure.
use lexicon_grammaticae::Lexicon;
use lexi::answer::lingua_read::read;

const PARAPHRASES: &[(&str, &str)] = &[
    ("I'm exhausted.", "take a break"),
    ("I feel so weary.", "take a break"),
    ("I'm completely worn out.", "take a break"),
    ("I'm miserable.", "What happened"),
    ("I feel unhappy today.", "What happened"),
    ("I'm thrilled.", "excited"),
    ("I adore knitting.", "about knitting"),
    ("I really relish cooking.", "about cooking"),
    ("I hate skiing.", "rather"),
    ("I detest gardening.", "rather"),
    ("I attempted surfing today.", "surfing go"),
    ("Honestly I like knitting on weekends.", "about knitting"),
    ("I like jogging.", "about jogging"),
    ("I enjoy tennis.", "about tennis"),
    ("I went kayaking with Ana.", "Ana enjoy kayaking"),
    ("Hey!", "Hello"),
    ("Howdy!", "Hello"),
    ("Farewell!", "Goodbye"),
    ("I'm into knitting.", "about knitting"),
    ("Skating is my favorite pastime.", "about skating"),
    ("You can call me Lila.", "Lila"),
];

const UNREAD: &[&str] = &[
    "I'm not tired.",
    "I never liked skiing.",
    "My grandmother passed away.",
    "I don't like it when it rains.",
    "The weather is terrible.",
];

fn main() {
    let mut lex = Lexicon::new();
    lex.load_all();
    let model = lexi::lingua::model().expect("Lingua weights");
    let vocab = model.vocabulary();
    let none = |_: &str| None::<String>;
    let tennis = |w: &str| (w == "tennis").then(|| "sport".to_string());

    // 1. Training prompts read raw.
    let training = [
        "I'm Ada. I like rowing.", "My name is Ada. I enjoy rowing.", "Ada likes rowing. Who likes it?",
        "I went rowing with Ada.", "I like rowing.", "I tried rowing today.", "I want to try rowing.",
        "I'm Ada.", "I'm sad.", "I'm excited.", "I'm tired.", "Hi!", "Thanks!", "Bye!",
        "I don't like rowing.", "Ada and I like rowing.",
    ];
    let raw_ok = training.iter().filter(|p| model.reply(p).is_some()).count();
    println!("1. training prompts read RAW: {raw_ok}/{} (the reader is not consulted for these)\n", training.len());

    // 2. Paraphrases.
    println!("2. paraphrases: raw · read · steps");
    let (mut raw_hits, mut read_hits) = (0, 0);
    for (p, want) in PARAPHRASES {
        let raw = model.reply(p);
        let reading = read(p, vocab, &lex, &tennis);
        let read_reply = match (&raw, &reading) {
            (Some(r), _) => Some(r.clone()),
            (None, Ok(rd)) if !rd.steps.is_empty() => {
                model.reply_with(&rd.text, &|w| rd.activities.iter().any(|a| a == w))
            }
            _ => None,
        };
        let hit = |r: &Option<String>| r.as_deref().is_some_and(|r| r.contains(want));
        raw_hits += hit(&raw) as usize;
        read_hits += hit(&read_reply) as usize;
        let steps = match &reading {
            Ok(rd) => rd.steps.join("; "),
            Err(e) => format!("unread: {e}"),
        };
        println!(
            "  {:3} {:3}  {p:42} -> {:40} [{steps}]",
            if hit(&raw) { "ok" } else { "-" },
            if hit(&read_reply) { "ok" } else { "-" },
            read_reply.unwrap_or_default()
        );
    }
    println!("  raw {raw_hits}/{n} -> read {read_hits}/{n}\n", n = PARAPHRASES.len());

    // 3. Must stay unread (no reply after reading).
    println!("3. must stay unread");
    let mut leaks = 0;
    for p in UNREAD {
        let reading = read(p, vocab, &lex, &none);
        let reply = match &reading {
            Ok(rd) if !rd.steps.is_empty() => model.reply_with(&rd.text, &|w| rd.activities.iter().any(|a| a == w)),
            _ => None,
        };
        if reply.is_some() {
            leaks += 1;
        }
        println!("  {:5} {p:36} {:?}", if reply.is_some() { "LEAK" } else { "ok" }, reading.map(|r| r.text));
    }
    println!("  leaks: {leaks}");
}
