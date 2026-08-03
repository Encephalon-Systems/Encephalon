//! The RESOLUTION bugs behind the August log's residual rejects.
//!
//! `probe_log_august.rs` ended at 0 pattern gaps and 21 mis-tagged words: every
//! sentence it still rejects is rejected because a word is read as the wrong
//! part of speech, not because a pattern is missing. This probe asserts the
//! TAGS directly, which is the only way to work on them — CLAUDE.md is explicit
//! that a tagger test written against `is_valid` passes with the change stubbed
//! out, because most sentences validate under either tagging.
//!
//! Each case names the word, the tag it must get, and a CONTROL sentence that
//! already tags it correctly. The control is what proves the word is in the
//! lexicon with the right reading available, so the bug is in disambiguation
//! rather than in vocabulary.
//!
//! `cargo probe probe_log_tagging`

use lexicon_grammaticae::{init_patterns, resolve_like_validator, Lexicon, WordType};

/// (family, sentence, word, expected tag, control sentence that already works)
type Case = (&'static str, &'static str, &'static str, WordType, &'static str);

fn cases() -> Vec<Case> {
    use WordType::*;
    vec![
        // ---- A. a determiner/quantifier read as a NOUN before its own NP ----
        ("A det-as-noun", "Finally a man of another race came by.", "another", Determiner, "Another race came by."),
        ("A det-as-noun", "And what is the other bread company?", "other", Adjective, "The other company failed."),
        ("A det-as-noun", "That is all this whole thing is about.", "all", Determiner, "All roads lead there."),
        ("A det-as-noun", "Now these are some practical things that we can do.", "some", Determiner, "Some things are hard."),
        // ---- B. an adjective read as a NOUN before the noun it modifies ----
        ("B adj-as-noun", "Now we are poor people.", "poor", Adjective, "The poor people arrived."),
        ("B adj-as-noun", "Let us develop a kind of dangerous unselfishness.", "kind", NounSg, "The kind of work matters."),
        // ---- C. a noun read as a VERB (verbs load first) ----
        ("C noun-as-verb", "And I have seen the promised land.", "land", NounSg, "The land was green."),
        ("C noun-as-verb", "He was convicted on all 15 counts.", "counts", NounPl, "The counts were read."),
        ("C noun-as-verb", "He died behind bars in 2001.", "bars", NounPl, "The bars were cold."),
        // ---- D. a verb read as an ADJECTIVE ----
        ("D verb-as-adj", "Most resumed their careers.", "resumed", VerbPast, "They resumed their careers."),
        ("D verb-as-adj", "Now, what does all of this mean?", "mean", VerbBase, "They mean well."),
        // ---- E. a proper-noun run whose parts are ordinary words ----
        ("E name-run", "Who was William Still?", "still", ProperNoun, "Who was William Baker?"),
        ("E name-run", "Louise Little was born in Grenada.", "louise", ProperNoun, "Mary Baker was born in Grenada."),
        ("E name-run", "Louise Little was born in Grenada.", "little", ProperNoun, "Mary Baker was born in Grenada."),
        // ---- F. a preposition read as an adverb before its object ----
        ("F prep-as-adv", "He died behind bars in 2001.", "behind", Preposition, "He died behind the wall."),
    ]
}

fn main() {
    let mut lexicon = Lexicon::new();
    lexicon.load_all();
    init_patterns(&mut lexicon);

    let mut wrong = 0;
    let mut control_broken = 0;
    let mut last_family = "";
    for (family, sentence, word, want, control) in cases() {
        if family != last_family {
            println!("\n=== {family} ===");
            last_family = family;
        }
        let got = tag_of(&lexicon, sentence, word);
        let control_ok = got_what_we_want(tag_of(&lexicon, control, word).as_ref(), &want)
            || !control.to_lowercase().contains(word);
        let mark = if got_what_we_want(got.as_ref(), &want) {
            "  ok  "
        } else {
            wrong += 1;
            " WRONG"
        };
        if !control_ok {
            control_broken += 1;
        }
        println!(
            "{mark} {word:<10} want {want:?}, got {}{}",
            got.map(|t| format!("{t:?}")).unwrap_or_else(|| "(absent)".into()),
            if control_ok { "" } else { "   [CONTROL ALSO WRONG]" }
        );
        println!("        {sentence}");
    }
    println!("\n{wrong} mis-tagged; {control_broken} control(s) also wrong");
}

/// VerbBase and VerbPl are the SAME answer as far as this probe is concerned,
/// because `Lexicon::slot_accepts` treats them as interchangeable: for a regular
/// verb the base form equals the plural form, and dynamic tagging is not
/// consistent about which it assigns. Distinguishing them here would report a
/// failure the engine cannot act on.
fn got_what_we_want(got: Option<&WordType>, want: &WordType) -> bool {
    let same = |a: &WordType, b: &WordType| {
        a == b
            || matches!(
                (a, b),
                (WordType::VerbBase, WordType::VerbPl) | (WordType::VerbPl, WordType::VerbBase)
            )
    };
    got.is_some_and(|g| same(g, want))
}

/// The tag `word` receives in `sentence`, through exactly the validator's
/// pipeline. Returns None when the word is not in the tokenized sentence —
/// which is itself worth seeing, since `split_words` drops punctuation and
/// `expand_contractions` rewrites tokens.
fn tag_of(lexicon: &Lexicon, sentence: &str, word: &str) -> Option<WordType> {
    let (words, tags) = resolve_like_validator(lexicon, sentence);
    words.iter().position(|w| w == word).map(|i| tags[i].clone())
}
