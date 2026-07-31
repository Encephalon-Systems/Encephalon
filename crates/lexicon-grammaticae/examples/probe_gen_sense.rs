// Probe: what does the SENSE stage say about the sentences :gen actually emits?
//
// The generator only speaks strings the grammar validator accepts, so its output
// is a standing sample of what the semantic checker is still missing. This probe
// replays a real :gen transcript plus targeted minimal pairs, and prints the
// sense verdict for each, so a gap is countable rather than argued about.
//
// `want` is my judgement of whether the sentence is semantically COHERENT (not
// whether it is beautiful — the generator's word choice is often merely odd, and
// the checker is deliberately precision-first, so "no opinion" is the right
// answer for anything arguable).

use lexicon_grammaticae::{init_patterns, Lexicon, Validator};

fn main() {
    let mut lexicon = Lexicon::new();
    lexicon.load_all();
    init_patterns(&mut lexicon);
    let v = Validator::new(&lexicon);

    // Real :gen transcript.
    let transcript: &[&str] = &[
        "Carefully the stepmother worked.",
        "Deeply they may see three long games.",
        "Soon that fast youth is the story in this big city near her kitchen.",
        "Great janitors read three soft stories under her tree.",
        "My third albatross followed her river.",
        "Deeply our lions will eat my sandwich at the small office under the roof.",
        "Already this second veteran must like a house but her saxophone moved my picture.",
        "That conductor is with markets.",
        "They were under their bridges.",
        "Deeply my counselors would dance already by my great beach.",
        "They helped well bread.",
        "Her third beetle might be probably young by the library.",
        "The seven cellists opened windows slowly by our villages.",
        "Sometimes beautiful music stopped ten clean engines with their offices.",
        "Seven babies walk in my gardens.",
        "Empty tunas moved that chair.",
        "A fresh scoundrel by a kitchen was changing.",
    ];

    println!("=== :gen TRANSCRIPT — current sense verdicts ===");
    let mut silent = 0;
    for s in transcript {
        let d = v.validate(s);
        match &d.sense {
            None => {
                silent += 1;
                println!("  [no opinion] {s}");
            }
            Some(c) if c.plausible => {
                silent += 1;
                println!("  [plausible ] {s}");
            }
            Some(c) => println!("  [FLAGGED   ] {s}\n                {:?}", c.violations),
        }
    }
    println!("  => {silent}/{} drew no flag", transcript.len());

    // Minimal pairs for the candidate new dimension: a physical-property
    // adjective applied to a noun of the wrong semantic field.
    println!("\n=== CANDIDATE DIMENSION: physical-property adjectives ===");
    let pairs: &[(&str, bool, &str)] = &[
        // (label, want_coherent, sentence)
        ("hollow-BAD ", false, "The tuna is empty."),
        ("hollow-ok  ", true, "The box is empty."),
        // DECLINED tiers — `want` records the SHIPPED behaviour (no opinion),
        // not an aspiration. A texture tier ("soft"/"hard"/"sharp") would have
        // to fire on Human to catch anything, and "a soft man" / "a hard man" /
        // "a sharp mind" are all conventional. "fresh" is worse: "fresh
        // recruits"/"fresh troops" put it on Human too, and `recruit` resolves
        // to Human, so the tier would false-flag ordinary English. Both are
        // left to the concreteness gate on purpose.
        ("texture-dec", true, "The story is soft."),
        ("texture-ok ", true, "The pillow is soft."),
        ("fresh-dec  ", true, "The scoundrel is fresh."),
        ("fresh-ok   ", true, "The bread is fresh."),
        ("attr-BAD   ", false, "Empty tunas moved that chair."),
        ("attr-ok    ", true, "Empty boxes moved that chair."),
    ];
    for &(label, want, s) in pairs {
        let d = v.validate(s);
        let flagged = matches!(&d.sense, Some(c) if !c.plausible);
        let coherent = !flagged;
        let mark = if coherent == want { "  " } else { "<<" };
        let note = match &d.sense {
            None => "no opinion".to_string(),
            Some(c) if c.plausible => "plausible".to_string(),
            Some(c) => format!("{:?}", c.violations),
        };
        println!("{mark} {label} want_coherent={want:<5} valid={:<5} {s:?}  {note}", v.is_valid(s));
    }

    // The tagger gate the memory warns about: an adjective tier is DEAD unless
    // the word actually resolves to Adjective.
    println!("\n=== TAGGER GATE: does each candidate adjective tag as Adjective? ===");
    for w in [
        "empty", "hollow", "soft", "hard", "smooth", "rough", "fresh", "stale",
        "rotten", "heavy", "light", "clean", "dirty", "sharp", "blunt", "wet", "dry",
    ] {
        let s = format!("the cat is {w}");
        let d = v.validate(&s);
        let tag = d.tags.get(3).map(|t| format!("{t:?}")).unwrap_or("<none>".into());
        println!("   {w:<8} -> {tag}");
    }
}
