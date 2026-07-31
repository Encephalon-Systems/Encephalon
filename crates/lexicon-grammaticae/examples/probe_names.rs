// Throwaway probe for the capitalization rule (d) in resolve_sentence: a
// mid-sentence capitalized token that the names module registers should take
// its name reading, even when its common-word reading is primary.
//
// POSITIVE half: homograph-name sentences, each paired with a control using a
// novel name ("Emmett") that has no common-word reading — so a break is
// attributable to the name alone.
// NEGATIVE half: rule (d) must not buy acceptance by going soft. Lowercase
// homographs must keep their common-word reading, and junk must stay rejected.
use lexicon_grammaticae::lexicon::Lexicon;
use lexicon_grammaticae::patterns::init_patterns;
use lexicon_grammaticae::validator::{Validator, ValidationResult};

fn main() {
    let mut lex = Lexicon::new();
    lex.load_all();
    init_patterns(&mut lex);
    let lex: &'static Lexicon = Box::leak(Box::new(lex));
    let v = Validator::new(lex);
    let valid = |s: &str| matches!(v.validate(s).result, ValidationResult::Valid);

    let pairs = [
        ("The house that Jack built collapsed.", "The house that Emmett built collapsed."),
        ("The book that Bill wrote sold well.", "The book that Emmett wrote sold well."),
        ("Jack owns a house.", "Emmett owns a house."),
        ("Rose owns a house.", "Emmett owns a house."),
        ("I saw Jack yesterday.", "I saw Emmett yesterday."),
        ("The dog that Mark trained won.", "The dog that Emmett trained won."),
        ("She thanked Grant warmly.", "She thanked Emmett warmly."),
        ("The letter that Dawn signed arrived.", "The letter that Emmett signed arrived."),
        ("The song that Art wrote won.", "The song that Emmett wrote won."),
    ];
    println!("--- positive: homograph names vs novel-name control ---");
    let mut broken = 0;
    for (probe, control) in pairs {
        let (p, c) = (valid(probe), valid(control));
        let flag = if !p && c { broken += 1; "  <== NAME-ONLY BREAK" } else { "" };
        println!("{p:>5} / ctrl {c:>5}  {probe:<45}{flag}");
    }

    // Lowercase homographs keep the common-word reading; rule (d) is keyed on a
    // mid-sentence capital, so none of these should be pulled toward a name.
    println!("\n--- negative: must stay VALID as ordinary words ---");
    let ordinary = [
        "The nurses chase the dog.",
        "I mark the paper.",
        "She rose from the chair.",
        "The hunter chased a deer.",
        "He paid the bill today.",
    ];
    let mut lost = 0;
    for s in ordinary {
        let ok = valid(s);
        if !ok { lost += 1; }
        println!("{ok:>5}  {s}{}", if ok { "" } else { "  <== REGRESSED" });
    }

    // Rule (d) must not make the engine accept junk.
    println!("\n--- negative: must stay INVALID ---");
    let junk = [
        "Jack own a house.",
        "Bill wrote sold the.",
        "Him saw Jack yesterday.",
    ];
    let mut leaked = 0;
    for s in junk {
        let ok = valid(s);
        if ok { leaked += 1; }
        println!("{ok:>5}  {s}{}", if ok { "  <== OVER-ACCEPTED" } else { "" });
    }

    println!("\n=== {broken} name-only breaks | {lost} ordinary regressions | {leaked} over-accepted ===");
}
