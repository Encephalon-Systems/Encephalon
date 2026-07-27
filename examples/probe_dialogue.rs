// Probe: drive the dialogue engine (src/answer) over a realistic conversation
// and print every turn, so weaknesses are visible rather than guessed at.
//
// The battery is grouped by the capability it exercises. Groups marked FOLLOW-UP
// are multi-turn: each line only makes sense given the one before it, which is
// exactly where a stateless reply() is expected to struggle.

use lexicon_grammaticae::answer::{self, Context};
use lexicon_grammaticae::{init_patterns, Lexicon, Validator};

fn main() {
    let mut lexicon = Lexicon::new();
    lexicon.load_all();
    init_patterns(&mut lexicon);
    let v = Validator::new(&lexicon);

    let groups: &[(&str, &[&str])] = &[
        ("small talk", &[
            "hello", "how are you", "thanks", "who are you",
            "what can you do", "goodbye",
        ]),
        ("definitions", &[
            "what is a dog", "define courage", "what does volcano mean",
            "tell me about gravity",
        ]),
        ("thesaurus", &[
            "a synonym for happy", "the opposite of bold",
        ]),
        ("math", &["what is 2 + 2", "12 * 7", "solve x + 3 = 10"]),
        ("science", &["what is a photon", "tell me about helium"]),
        ("reflective", &[
            "I am happy", "I like cats", "I think grammar is hard",
        ]),
        ("FOLLOW-UP: pronoun reference", &[
            "what is a volcano",
            "is it dangerous",
            "tell me more about it",
        ]),
        ("FOLLOW-UP: bare continuation", &[
            "what is a dog",
            "why",
            "and a cat",
        ]),
        ("FOLLOW-UP: topic carry-over", &[
            "a synonym for happy",
            "an antonym",
        ]),
        ("unanswerable / unknown", &[
            "what is a florblenoodle", "who won the world cup",
        ]),
        ("statements", &[
            "The cat sat on the mat.", "Dogs bark loudly.",
        ]),
        // --- second battery: harder, realistic conversational moves ---
        ("bare topic word", &["courage", "helium"]),
        ("imperative requests", &[
            "define courage", "look up helium", "spell courage",
        ]),
        ("opinion / preference", &[
            "do you like cats", "what do you think of grammar",
            "which is better, dogs or cats",
        ]),
        ("politeness mid-stream", &[
            "what is a dog", "thanks", "that's helpful",
        ]),
        ("correction", &[
            "what is a bat", "no, I meant the animal",
        ]),
        ("meta", &[
            "what did I just ask", "what are we talking about",
            "repeat that",
        ]),
        ("multi-part", &[
            "what is a dog and a cat", "define courage and bravery",
        ]),
        ("greeting mid-conversation", &[
            "what is a dog", "hello again", "ok",
        ]),
    ];

    for (label, turns) in groups {
        println!("\n=== {label} ===");
        // One context per GROUP: follow-ups see their own group's history, and
        // no group can leak a topic into the next one.
        let mut ctx = Context::new();
        for t in *turns {
            let r = answer::reply_in_context(&mut ctx, &lexicon, &v, t);
            println!("  you  > {t}");
            println!("  lexi > {r}");
        }
    }
}
