// tests/composition.rs - Lever C: compositional (sub-pattern) slots.
//
// Demonstrates the payoff: a handful of noun-phrase sub-patterns plus one
// sentence frame accept the full cross-product of sentences, so coverage scales
// like N×M from N+M authored rules instead of N×M flat patterns.

use lexicon_grammaticae::lexicon::{Category, Lexicon, PatternPurpose, Slot, WordType};

fn words(s: &str) -> Vec<String> {
    s.split_whitespace().map(|w| w.to_string()).collect()
}

/// A minimal lexicon: a little vocabulary, three noun-phrase shapes, and ONE
/// composed sentence frame (NP verb NP).
fn composed_lexicon() -> Lexicon {
    let mut lex = Lexicon::new();

    lex.add_word("the", WordType::Determiner);
    lex.add_word("a", WordType::Determiner);
    lex.add_word("big", WordType::Adjective);
    lex.add_word("small", WordType::Adjective);
    lex.add_word("dog", WordType::NounSg);
    lex.add_word("cat", WordType::NounSg);
    lex.add_word("dogs", WordType::NounPl);
    lex.add_word("sees", WordType::VerbSg);
    lex.add_word("chases", WordType::VerbSg);

    // Building blocks: three noun-phrase shapes.
    lex.add_subpattern(
        Category::NounPhrase,
        "np_det_noun",
        vec![Slot::req(WordType::Determiner), Slot::req(WordType::NounSg)],
    );
    lex.add_subpattern(
        Category::NounPhrase,
        "np_det_adj_noun",
        vec![
            Slot::req(WordType::Determiner),
            Slot::req(WordType::Adjective),
            Slot::req(WordType::NounSg),
        ],
    );
    lex.add_subpattern(
        Category::NounPhrase,
        "np_bare_plural",
        vec![Slot::req(WordType::NounPl)],
    );

    // One frame that composes them. 3 NP shapes + 1 frame = 4 authored rules.
    lex.add_pattern_with_purpose(
        "comp_svo",
        vec![
            Slot::sub(Category::NounPhrase),
            Slot::req(WordType::VerbSg),
            Slot::sub(Category::NounPhrase),
        ],
        PatternPurpose::Sentence,
    );

    lex
}

/// One frame covers every realization of the noun phrases in it — that is the
/// whole point of composition, and it is what would let 104k enumerated
/// patterns collapse to ~15k constructions.
///
/// The SUBJECT is restricted to singular shapes here because `comp_svo` takes a
/// VerbSg, and composed patterns are now agreement-checked like flat ones: a
/// plural subject in front of "sees" is an agreement error, and this frame no
/// longer licenses it. That is the fix, not a limitation — `frame_enforces_
/// agreement_through_a_composed_subject` below pins it from the other side.
/// The OBJECT is unconstrained, so the cross product still spans every NP shape
/// there.
#[test]
fn frame_covers_full_noun_phrase_cross_product() {
    let lex = composed_lexicon();
    let subjects = ["the dog", "the big dog"];
    let objects = ["the dog", "the big dog", "dogs"];

    let mut covered = 0;
    for subj in &subjects {
        for obj in &objects {
            let sentence = format!("{} sees {}", subj, obj);
            let matches = lex.match_sentence_pattern(&words(&sentence));
            assert!(
                matches.contains(&"comp_svo".to_string()),
                "expected comp_svo to match `{sentence}`, got {matches:?}"
            );
            covered += 1;
        }
    }
    assert_eq!(covered, 6, "2 subject shapes x 3 object shapes from ONE frame");
}

/// Agreement reaches INSIDE a composed noun phrase.
///
/// The matcher's agreement walk reads flat slots to find a subject and its
/// verb, so a subject inside a `Slot::sub` span used to be invisible to it and
/// "the dogs sees the dog" matched happily. Composed candidates are now
/// flattened — the sub-pattern's concrete slots substituted in — and run
/// through the same walk as every flat pattern, so there is one agreement
/// implementation rather than two that drift.
///
/// This is the check that decides whether the grammar can be factored at all:
/// without it, composition buys size at the cost of the precision the engine
/// exists for.
#[test]
fn frame_enforces_agreement_through_a_composed_subject() {
    let lex = composed_lexicon();
    for bad in [
        "dogs sees the dog",         // bare plural subject, singular verb
        "the dogs sees the dog",     // hmm: det+plural is not an NP shape here
    ] {
        let matches = lex.match_sentence_pattern(&words(bad));
        assert!(
            !matches.contains(&"comp_svo".to_string()),
            "`{bad}` disagrees and must not match, got {matches:?}"
        );
    }
    // The agreeing twin still matches, so the check rejects the error rather
    // than the construction.
    let ok = lex.match_sentence_pattern(&words("the dog sees the dog"));
    assert!(ok.contains(&"comp_svo".to_string()), "got {ok:?}");
}

#[test]
fn frame_rejects_structurally_invalid() {
    let lex = composed_lexicon();
    for bad in [
        "the sees the cat",  // no valid subject noun phrase
        "the dog the cat",   // no verb
        "the dog sees",      // missing object noun phrase
        "the dog sees the",  // dangling determiner (no NP)
    ] {
        let matches = lex.match_sentence_pattern(&words(bad));
        assert!(
            !matches.contains(&"comp_svo".to_string()),
            "comp_svo should NOT match `{bad}`, got {matches:?}"
        );
    }
}

#[test]
fn subpatterns_never_match_standalone() {
    let lex = composed_lexicon();
    // A noun phrase on its own is a sub-pattern only — never a standalone match.
    assert!(lex.match_sentence_pattern(&words("the dog")).is_empty());
    assert!(lex.match_any_pattern(&words("the big dog")).is_empty());
}
