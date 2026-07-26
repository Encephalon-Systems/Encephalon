// Guards for the bulk vocabulary import (src/lexicon/bulk_vocab.rs).
//
// The import is 40,000 machine-classified headwords, so its failure mode is not
// a false reject — generated_corpus.rs already ratchets those — but silent
// MIS-TAGGING: a word registered under the wrong part of speech poisons every
// sentence containing it, and nothing else in the suite would notice.
//
// Per CLAUDE.md, the tagging tests here assert TAGS rather than `is_valid`.
// Most of these sentences validate under either tagging, so an is_valid-only
// test would pass with the classifier stubbed out and prove nothing.

use lexicon_grammaticae::lexicon::bulk_vocab::{self, BulkPos};
use lexicon_grammaticae::{init_patterns, Lexicon, Validator, WordType};

fn build() -> Lexicon {
    let mut lexicon = Lexicon::new();
    lexicon.load_all();
    init_patterns(&mut lexicon);
    lexicon
}

/// Nothing shorter than four letters may enter the import.
///
/// The 30,000-word expansion is drawn from a WEB frequency list, whose head is
/// thick with domain and markup fragments (com, faq, inc, ibm, jan). They are
/// not English lemmas and they actively break the resolver: importing "com" as
/// a noun made "comes" look like its plural, which retagged the verb in
/// "Whoever comes is welcome" to NounPl and broke the sentence. Any 3-letter
/// word actually worth having is already in the authored lexicon, so anything
/// that short which was still UNKNOWN is an artifact by construction.
#[test]
fn no_word_is_shorter_than_four_letters() {
    let short: Vec<&str> = bulk_vocab::WORDS.iter().copied().filter(|w| w.len() < 4).collect();
    assert!(short.is_empty(), "web-crawl artifacts in the import: {short:?}");
}

/// The import is lemmas only: candidates whose inflection stripped back to a
/// real dictionary word were dropped, because the lexicon derives plurals and
/// participles itself. A stray "-ing" form would register as a singular noun.
#[test]
fn import_carries_no_ing_inflections() {
    let ing: Vec<&str> = bulk_vocab::WORDS
        .iter()
        .copied()
        .filter(|w| w.len() > 5 && w.ends_with("ing"))
        .collect();
    assert!(ing.is_empty(), "inflected forms leaked into the import: {ing:?}");
}

/// `classify` is the single source of truth for both the lexicon registration
/// and the thesaurus mirror, so pin one representative per suffix family —
/// including the exact-match escapes that keep the noun readings out of the
/// adjective route.
#[test]
fn classify_routes_each_suffix_family() {
    let cases: &[(&str, BulkPos)] = &[
        // -ize/-ify: verbs.
        ("randomize", BulkPos::Verb),
        // -ic / -al: adjectival by default...
        ("aquatic", BulkPos::Adjective),
        ("tropical", BulkPos::Adjective),
        ("ecological", BulkPos::Adjective),
        // ...with the noun readings pinned by exact match.
        ("fabric", BulkPos::Noun),
        ("arsenic", BulkPos::Noun),
        ("withdrawal", BulkPos::Noun),
        ("carnival", BulkPos::Noun),
        // -ive is reliably adjectival; "derivative" is a pinned noun because
        // tests/calculus_grammar.rs asks for the derivative of x.
        ("attractive", BulkPos::Adjective),
        ("derivative", BulkPos::Noun),
        ("adjective", BulkPos::Noun),
        // -ed survives the lemma filter only as a participial adjective...
        ("unlimited", BulkPos::Adjective),
        ("lighthearted", BulkPos::Adjective),
        // ...except the compound nouns that merely end in -ed.
        ("seabed", BulkPos::Noun),
        ("cottonseed", BulkPos::Noun),
        ("bloodshed", BulkPos::Noun),
        ("quadruped", BulkPos::Noun),
        // -ly only routes to Adverb on unambiguously adverb-forming endings.
        ("irresistibly", BulkPos::Adverb),
        ("undeniably", BulkPos::Adverb),
        ("telepathically", BulkPos::Adverb),
        // The -ly nouns and -y adjectives a bare "-ly" test would have eaten.
        ("monopoly", BulkPos::Noun),
        ("hillbilly", BulkPos::Noun),
        ("cuddly", BulkPos::Noun),
        // Everything unmarked falls through to the noun default.
        ("cathode", BulkPos::Noun),
    ];
    for &(word, expected) in cases {
        assert!(bulk_vocab::WORDS.contains(&word), "{word} is not in the import");
        assert_eq!(bulk_vocab::classify(word), expected, "classify({word})");
    }
}

/// What `classify` decides must be what the RESOLVER actually produces in a
/// sentence — the registration and the tagger are separate code paths, and a
/// word can be classified correctly yet still tag as something else.
#[test]
fn imported_words_tag_as_classified() {
    let lexicon = build();
    let v = Validator::new(&lexicon);
    let cases: &[(&str, usize, WordType)] = &[
        ("The tropical climate is humid.", 1, WordType::Adjective),
        ("The scientist studied the cathode.", 4, WordType::NounSg),
        ("The offer is unlimited.", 3, WordType::Adjective),
        ("She sang irresistibly.", 2, WordType::Adverb),
        ("The monopoly is large.", 1, WordType::NounSg),
    ];
    for (sentence, index, expected) in cases {
        let tags = v.get_tags(sentence);
        assert_eq!(tags[*index], *expected, "{sentence:?} -> {tags:?}");
    }
}

/// Regression guard for the "com" incident: a short import must never turn a
/// finite verb into a plural noun. This asserts the TAG, not validity — the
/// sentence still validated under the broken tagging in some pattern routes.
#[test]
fn import_does_not_retag_verbs_as_plural_nouns() {
    let lexicon = build();
    let v = Validator::new(&lexicon);
    let tags = v.get_tags("Whoever comes is welcome.");
    assert_eq!(tags[1], WordType::VerbSg, "\"comes\" must stay a verb: {tags:?}");
}
