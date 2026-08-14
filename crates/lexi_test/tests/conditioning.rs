// The reply-conditioning half of the chat loop.
//
// The generative model has NO semantics — it samples POS shapes — so left
// alone it produces grammatical sentences about nothing in particular. Topic
// words are what make a reply about the thing you said. Only the deterministic
// part is asserted here; the sampling itself is random by design.

use lexi_test::generator::Generator;
use lexicon_grammaticae::WordType;

#[test]
fn topic_words_take_content_and_leave_function_words() {
    let lexicon = lexi_test::engine();
    let Ok(g) = Generator::load(&lexicon) else {
        // The weights are checked in, but a tree mid-retrain should skip
        // rather than fail — this test is about conditioning, not weights.
        eprintln!("skipping: no skeleton weights");
        return;
    };

    let topic = g.topic_words("The dog barked at the cat.");
    let words: Vec<&str> = topic.iter().map(|(_, w)| w.as_str()).collect();

    assert!(words.contains(&"dog"), "content nouns are topic words: {words:?}");
    assert!(words.contains(&"cat"), "content nouns are topic words: {words:?}");
    // Echoing "the" or "at" back would add nothing to a reply.
    assert!(!words.contains(&"the"), "determiners are not topic words: {words:?}");
    assert!(!words.contains(&"at"), "prepositions are not topic words: {words:?}");

    // Each word carries the tag it resolved to, so a substitution can only go
    // into a slot of the same type.
    for (tag, w) in &topic {
        assert!(
            matches!(
                tag,
                WordType::NounSg
                    | WordType::NounPl
                    | WordType::Adjective
                    | WordType::VerbBase
                    | WordType::VerbPl
                    | WordType::VerbPast
            ),
            "{w:?} kept a non-content tag {tag:?}"
        );
    }
}

#[test]
fn an_input_with_no_content_words_yields_no_topic() {
    let lexicon = lexi_test::engine();
    let Ok(g) = Generator::load(&lexicon) else { return };
    // A bare greeting has nothing to be about, and the generator must fall
    // back rather than substitute nonsense.
    assert!(g.topic_words("of the a").is_empty());
}
