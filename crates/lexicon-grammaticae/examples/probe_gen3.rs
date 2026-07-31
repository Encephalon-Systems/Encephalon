// Probe: third :gen transcript. Same method as probe_gen_sense.rs — replay what
// the generator actually said, print the grammar verdict AND the sense verdict,
// then test the specific hypotheses against minimal pairs.
//
// Most of this transcript is grammatical-but-odd, which is the generator's word
// choice rather than an engine defect. The candidates worth testing are the ones
// where English has a real RULE being broken, not just an unusual collocation.

use lexicon_grammaticae::{init_patterns, Lexicon, Validator};

fn main() {
    let mut lexicon = Lexicon::new();
    lexicon.load_all();
    init_patterns(&mut lexicon);
    let v = Validator::new(&lexicon);

    let transcript: &[&str] = &[
        "Three servants might be with her beautiful station.",
        "Slowly this lobster watched her garden happily on their farms.",
        "These dark laborers were loving this book under a window.",
        "They may stop.",
        "Ostriches waited or watched the game but stop cars.",
        "They watched suddenly.",
        "Seven stepbrothers loved books finally at that park.",
        "Ten welders stopped a clean game.",
        "Gently a fourth fellow waits by the offices.",
        "Really their gibbons should see three bright shows.",
        "Dirty full ferries must be stopping this nice car or they started.",
        "The dark tarsier played or a concussion started ten great games.",
    ];

    println!("=== transcript: grammar + sense ===");
    for s in transcript {
        let d = v.validate(s);
        let sense = match &d.sense {
            None => "-".to_string(),
            Some(c) if c.plausible => "plausible".to_string(),
            Some(c) => format!("FLAGGED {:?}", c.violations),
        };
        println!("  valid={:<5} sense={:<12} {s}", v.is_valid(s), sense);
    }

    // HYPOTHESIS A: stative verbs resist the progressive. "were loving this
    // book" — English blocks the progressive for stative verbs of emotion,
    // cognition and possession (*"I am knowing the answer"). The famous
    // colloquial exception ("I'm loving it") is exactly why this needs care.
    println!("\n=== A. stative verbs in the progressive ===");
    for (want, s) in [
        (false, "They were loving this book."),
        (false, "He is knowing the answer."),
        (false, "She is owning a car."),
        (false, "They are believing the story."),
        (true, "They were reading this book."),   // dynamic verb: fine
        (true, "He is building a house."),        // dynamic verb: fine
        (true, "They loved this book."),          // stative, simple past: fine
        (true, "He knows the answer."),           // stative, simple present: fine
    ] {
        let got = v.is_valid(s);
        let mark = if got == want { "  " } else { "<<" };
        println!("{mark} want={want:<5} got={got:<5} {s:?}");
        println!("       tags={:?}", v.validate(s).tags);
    }

    // HYPOTHESIS B: the mixed-tense coordinated VP ("waited or watched … but
    // stop"). Checking whether this is really an error before touching it —
    // English does allow deliberate tense mixing across conjuncts.
    println!("\n=== B. coordinated VPs, tense mixing ===");
    for s in [
        "Ostriches waited or watched the game but stop cars.",
        "Ostriches waited or watched the game but stopped cars.",
        "He came yesterday but leaves tomorrow.", // legitimately mixed
    ] {
        println!("   valid={:<5} {s:?}", v.is_valid(s));
        println!("       tags={:?}", v.validate(s).tags);
    }
}
