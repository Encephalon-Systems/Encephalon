//! A clause-initial modifier is read as the clause's PREDICATE.
//!
//! `Rose petals covered the path.` tags `rose` VerbPast. So does `Freed slaves
//! built the church.` and `Enslaved people worked the fields.` — which is not a
//! curiosity about flowers but the core vocabulary of the corpora this engine
//! reads. In every one of them the clause ALREADY HAS a finite verb, so the
//! opening token cannot be the predicate; it is a participial or nominal
//! modifier of the noun beside it.
//!
//! This is the residual `probe_name_context.rs` ends on, and it is a FRAME
//! question rather than a capitalisation one: nothing in the cascade asks
//! whether the clause needs this word to be a verb. `The rose petals covered
//! the path.` already tags right, so the determiner case is covered and
//! position 0 is the gap.
//!
//! Every case is paired with a CONTROL that differs in one slot, because a
//! recurring tag sequence is equally consistent with a missing rule and with a
//! word that is simply registered wrong.
//!
//! `cargo probe probe_modifier_frame`

use lexicon_grammaticae::{init_patterns, resolve_like_validator, Lexicon, WordType};

/// (sentence, index under test, wanted tag, why the control pins it)
struct Case {
    sentence: &'static str,
    index: usize,
    want: WordType,
    note: &'static str,
}

fn main() {
    let mut lexicon = Lexicon::new();
    lexicon.load_all();
    init_patterns(&mut lexicon);

    // ---- the bug: a modifier opening a clause that already has a verb ----
    let bugs = [
        Case { sentence: "Rose petals covered the path.", index: 0, want: WordType::Adjective,
               note: "attributive modifier; matches its determiner twin, the control below" },
        Case { sentence: "Freed slaves built the church.", index: 0, want: WordType::Adjective,
               note: "participial modifier; the verb is 'built'" },
        Case { sentence: "Enslaved people worked the fields.", index: 0, want: WordType::Adjective,
               note: "participial modifier; the verb is 'worked'" },
        Case { sentence: "Covered wagons crossed the plains.", index: 0, want: WordType::Adjective,
               note: "participial modifier; the verb is 'crossed'" },
        Case { sentence: "Left hands moved quickly.", index: 0, want: WordType::Adjective,
               note: "adjective modifier; the verb is 'moved'" },
    ];

    // ---- controls: the SAME opener where the verb reading is correct ----
    let controls = [
        Case { sentence: "Rose bloomed early.", index: 0, want: WordType::ProperNoun,
               note: "a verb follows, not a noun — the name reading must win" },
        Case { sentence: "Rose planted flowers.", index: 0, want: WordType::ProperNoun,
               note: "same: the next token is the predicate" },
        Case { sentence: "The rose petals covered the path.", index: 1, want: WordType::Adjective,
               note: "the determiner case ALREADY works; do not regress it" },
        Case { sentence: "Free men fought bravely.", index: 0, want: WordType::Adjective,
               note: "an opener with no verb reading at all" },
        Case { sentence: "Brown paint covered the wall.", index: 0, want: WordType::Adjective,
               note: "a registered NAME that is correctly the modifier" },
        Case { sentence: "Said the man who arrived.", index: 0, want: WordType::VerbPast,
               note: "quotative inversion — a DETERMINER follows, so no modifier reading" },
        Case { sentence: "Gone are the days of slavery.", index: 0, want: WordType::VerbPast,
               note: "fronted participle before a copula — a verb follows" },
    ];

    let mut wrong = 0;
    for (title, cases) in [("THE BUG", &bugs[..]), ("CONTROLS", &controls[..])] {
        println!("\n=== {title} ===");
        for c in cases {
            let (words, tags) = resolve_like_validator(&lexicon, c.sentence);
            let got = tags.get(c.index).cloned().unwrap_or(WordType::Unknown);
            let ok = got == c.want;
            if !ok {
                wrong += 1;
            }
            println!(
                "  {}  {:<12} want {:?}, got {:?}\n        {}  [{}]",
                if ok { "ok   " } else { "WRONG" },
                words.get(c.index).cloned().unwrap_or_default(),
                c.want,
                got,
                c.sentence,
                c.note
            );
        }
    }
    println!("\n{wrong} wrong of {}", bugs.len() + controls.len());
}
