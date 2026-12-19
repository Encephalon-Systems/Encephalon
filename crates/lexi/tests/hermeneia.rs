use lexi::answer::{Context, Mind, reply_to_turn};
use lexicon_grammaticae::{Lexicon, Validator, init_patterns};

#[test]
fn evidence_and_elimination() {
    let mut lex = Lexicon::new();
    lex.load_all();
    init_patterns(&mut lex);
    let v = Validator::new(&lex);
    let (mut ctx, mut mind) = (Context::new(), Mind::new());
    let mut ask = |q: &str| reply_to_turn(&mut ctx, &mut mind, &lex, &v, q);
    assert!(
        ask("Read passage: Lena opened the gate. She did not carry the basket.").contains("read")
    );
    let items = "(A) Lena carried the basket. (B) Lena opened the gate. (C) Lena saw the basket.";
    assert_eq!(
        ask(&format!("Which statement is true? {items}")),
        "Lena opened the gate."
    );
    let proof = ask("Why?");
    assert!(ask("How sure are you?").contains("94% (16/16"));
    for part in [
        "A is contradicted",
        "B is supported",
        "C is unknown",
        "Sentence 1",
        "Sentence 2",
    ] {
        assert!(proof.contains(part), "{proof}");
    }
    assert_eq!(
        ask(&format!("Which statement is false? {items}")),
        "Lena carried the basket."
    );
    assert!(
        ask("Which statement is true? (A) Lena carried the basket. (B) Lena saw the basket.")
            .contains("couldn't verify")
    );
    ask("Read passage: Mira bought a lamp. She placed the lamp on the shelf.");
    assert_eq!(
        ask("Who placed the lamp on the shelf? (A) Mira (B) Tom"),
        "Mira"
    );
    assert_eq!(
        ask("Which statement is supported? (A) Mira purchased a lamp. (B) Mira bought a boat."),
        "Mira purchased a lamp."
    );
    ask("Read passage: Elena carried the box. The box contained the tools.");
    assert_eq!(
        ask("Who carried the box that contained the tools? (A) Mark (B) Elena"),
        "Elena"
    );
    let proof = ask("Why?");
    assert!(
        proof.contains("Sentence 1") && proof.contains("Sentence 2"),
        "{proof}"
    );
    assert!(
        ask("Who carried the box that contained the coins? (A) Mark (B) Elena")
            .contains("couldn't verify")
    );
    ask("Read passage: Ben helped Ada. Ada helped Mira.");
    assert!(
        ask("Which statement is true? (A) Ada helped Ben. (B) Mira helped Ada.")
            .contains("couldn't verify")
    );
    assert!(
        ask("Which statement is true? (A) Ben helped Ada. (B) Ada helped Mira.")
            .contains("couldn't verify")
    );
    ask("Read passage: Maya painted the wall. Maya did not paint the wall.");
    assert!(
        ask("Which statement is true? (A) Maya painted the wall. (B) Maya painted the door.")
            .contains("couldn't verify")
    );
    assert!(ask("Why?").contains("conflicting"));
    let note = ask("How sure are you?");
    assert!(note.contains("Conflict") && !note.contains("%"));
    ask("Hello");
    assert!(!ask("How sure are you?").contains("Evidence class"));
    ask(
        "Read passage: Daniel closed the window because rain entered the room. Ava left because the bus arrived.",
    );
    assert_eq!(
        ask("Why did Daniel close the window? (A) The bus arrived. (B) Rain entered the room."),
        "Rain entered the room."
    );
    assert_eq!(
        ask("Which statement is true? (A) Daniel closed the window. (B) Daniel opened the window."),
        "Daniel closed the window."
    );
    assert!(ask("Which statement about Ava is true? (A) Daniel closed the window. (B) Ava opened the window.").contains("couldn't verify"));
    ask("Read passage: Because the trail flooded, Maya stayed home. Ben visited the library.");
    assert_eq!(
        ask(
            "Based on the passage, why did Maya stay home? (A) The trail flooded. (B) The library closed."
        ),
        "The trail flooded."
    );
    ask("Read passage: Mira and Elena saw a lamp. She purchased the lamp.");
    assert!(ask("Who purchased the lamp? (A) Elena (B) Mira").contains("couldn't verify"));
    ask("Read passage: The soup was hot. The plates were clean.");
    assert_eq!(
        ask("Which statement is false? (A) The soup was cold. (B) The plates were clean."),
        "The soup was cold."
    );
    ask("Read passage: The soup was not hot. The plates were clean.");
    assert!(
        ask("Which statement is true? (A) The soup was cold. (B) The soup was hot.")
            .contains("couldn't verify")
    );
    ask("Read passage: Ben carried the bag. Mark opened a box.");
    assert!(
        ask("Which statement about Ben is true? (A) Ben opened a bag. (B) Mark opened a box.")
            .contains("couldn't verify")
    );
    assert!(ask("Why?").contains("inconclusive"));
    assert!(mind.memory().is_empty());
}

#[test]
fn motives_themes_and_local_words() {
    let mut lex = Lexicon::new();
    lex.load_all();
    init_patterns(&mut lex);
    let v = Validator::new(&lex);
    let (mut ctx, mut mind) = (Context::new(), Mind::new());
    let mut ask = |q: &str| reply_to_turn(&mut ctx, &mut mind, &lex, &v, q);
    ask("Read passage: Elena wanted to protect the flowers. She built a fence.");
    assert_eq!(
        ask("Why did Elena build a fence?"),
        "Possibly to protect the flowers."
    );
    let proof = ask("Why?");
    assert!(
        proof.contains("Sentence 1") && proof.contains("Sentence 2"),
        "{proof}"
    );
    assert_eq!(
        ask("Why did Elena build a fence? (A) To protect the flowers. (B) To sell the flowers."),
        "To protect the flowers."
    );
    ask("Read passage: Tara failed. She tried again. She finally succeeded.");
    assert!(ask("What is the theme of the story?").contains("Persistence"));
    ask(
        "Read passage: Leo could not move the cart alone. Leo and Anna worked together to move the cart.",
    );
    assert!(ask("What lesson does the story teach?").contains("Working together"));
    ask("Read passage: Mila carried a zindle. It was a small wooden flute.");
    assert!(ask("What does zindle mean?").contains("small wooden flute"));
    assert_eq!(
        ask("What does zindle mean? (A) A small wooden flute. (B) A tool."),
        "A small wooden flute."
    );
    ask("Read passage: Bees help many plants. Bees carry pollen. Plants grow seeds.");
    assert!(ask("What is the main idea?").contains("Bees help many plants"));
    assert!(ask("Why?").contains("Sentence 3"));
    for (story, q) in [
        (
            "Elena wanted to protect the flowers. Ben built a fence.",
            "why did Ben build a fence",
        ),
        (
            "Elena wanted to protect the flowers. She did not build a fence.",
            "why did elena build a fence",
        ),
        (
            "Tara failed. Dan tried again. Tara finally won.",
            "what is the theme",
        ),
        (
            "Mila carried a zindle. It was not a flute.",
            "what does zindle mean",
        ),
        (
            "Mila carried a zindle. It was a flute. Dan carried a zindle. It was a hat.",
            "what does zindle mean",
        ),
        (
            "Birds sing. The lake froze. A horse ran.",
            "what is the main idea",
        ),
    ] {
        assert!(
            lexicon_hermeneia::interpret(&lex, story, &q.to_lowercase()).is_none(),
            "{story}"
        );
    }
    assert!(mind.memory().is_empty());
}

#[test]
fn copy_subject_from_evidence() {
    let mut lex = Lexicon::new();
    lex.load_all();
    init_patterns(&mut lex);
    let v = Validator::new(&lex);
    let (mut ctx, mut mind) = (Context::new(), Mind::new());
    let mut ask = |q: &str| reply_to_turn(&mut ctx, &mut mind, &lex, &v, q);
    ask("Read passage: Xavri found gold. Tovin found water.");
    assert_eq!(ask("Who found water?"), "Tovin");
    assert!(ask("Why?").contains("Sentence 2"));
    assert_eq!(ask("Who found gold?"), "Xavri");
    assert!(ask("Who found silver?").contains("couldn't verify"));
    ask("Read passage: Xavri found gold. Tovin found gold.");
    assert!(ask("Who found gold?").contains("More than one"));
    ask("Read passage: Xavri found gold. Xavri did not find gold.");
    assert!(ask("Who found gold?").contains("conflicting"));
    ask("Read passage: Tovin found gold. Xavri found water.");
    assert_eq!(ask("Who found gold?"), "Tovin");
    assert!(mind.memory().is_empty());
}

#[test]
fn lexical_evidence_and_causal_links() {
    let mut lex = Lexicon::new();
    lex.load_all();
    init_patterns(&mut lex);
    let v = Validator::new(&lex);
    let (mut ctx, mut mind) = (Context::new(), Mind::new());
    let mut ask = |q: &str| reply_to_turn(&mut ctx, &mut mind, &lex, &v, q);
    ask("Read passage: The horse was rapid. The rider smiled.");
    assert_eq!(
        ask("What is the meaning of the word rapid? (A) fast (B) cold"),
        "fast"
    );
    assert!(ask("How sure are you?").contains("8/8 correct, smoothed"));
    assert!(ask("What does the word silent mean? (A) quiet (B) cold").contains("couldn't verify"));
    assert!(ask("What does rapid mean? (A) fast (B) swift").contains("couldn't verify"));
    ask("Read passage: We could laugh, or cry. It was late.");
    assert!(
        ask("Which word helps explain the meaning of cry? (A) laugh (B) late")
            .contains("couldn't verify")
    );
    ask("Read passage: The surface began to tremble, or shake. Then it stopped.");
    assert_eq!(
        ask(
            "Reread paragraphs 1 and 2. Which word helps explain the meaning of shake? (A) stopped (paragraph 2) (B) tremble (paragraph 1)"
        ),
        "tremble (paragraph 1)"
    );
    ask("Read passage: The road closed because the bridge broke. The road closed, so Nina waited.");
    let q = "Why did Nina wait? (A) The bridge broke. (B) The train arrived.";
    assert_eq!(ask(q), "The bridge broke.");
    let proof = ask("Why?");
    assert!(
        proof.contains("Sentence 1") && proof.contains("Sentence 2"),
        "{proof}"
    );
    ask(
        "Read passage: The road did not close because the bridge broke. The road closed, so Nina waited.",
    );
    assert!(ask(q).contains("couldn't verify"));
    ask("Read passage: The shop closed because the bridge broke. The road closed, so Nina waited.");
    assert!(ask(q).contains("couldn't verify"));
}

#[test]
fn parallel_actions_require_both_citations() {
    let mut lex = Lexicon::new();
    lex.load_all();
    init_patterns(&mut lex);
    let v = Validator::new(&lex);
    let (mut ctx, mut mind) = (Context::new(), Mind::new());
    let mut ask = |q: &str| reply_to_turn(&mut ctx, &mut mind, &lex, &v, q);
    let q = "Why did the author repeat similar words in paragraphs 1 and 3?";
    let choices = format!(
        "{q} (A) To explain the weather. (B) To show that Rina follows the same steps as Maya."
    );
    let start = "1 Maya opened the door and rang the bell. 2 The night fell.";
    let end = "3 Rina opens the door and rings the bell.";
    ask(&format!("Read passage: {start} {end}"));
    assert!(ask(q).starts_with("The author may"));
    assert_eq!(
        ask(&choices),
        "To show that Rina follows the same steps as Maya."
    );
    let why = ask("Why?");
    assert!(
        why.contains("open door") && why.contains("ring bell") && why.contains("Sentence 3"),
        "{why}"
    );
    assert!(ask("How sure are you?").contains("8/8 correct, smoothed"));
    for story in [
        format!("{start} 3 Rina rang the bell and opened the door."),
        format!("{start} 3 Rina never opened the door and rang the bell."),
        format!("{start} 3 Rina saw the door and the bell."),
        format!("{start} 1 A new text begins. {end}"),
        format!("{start} {end} {start} {end}"),
        format!("{start} 3 Nina opened the door and rang the bell."),
        format!("{start} 3 Nina opened the door and rang the bell for Rina."),
    ] {
        ask(&format!("Read passage: {story}"));
        assert!(ask(&choices).contains("couldn't verify"), "{story}");
    }
}

#[test]
fn open_causes_in_passages_and_conversation() {
    let mut lex = Lexicon::new();
    lex.load_all();
    init_patterns(&mut lex);
    let v = Validator::new(&lex);
    let (mut ctx, mut mind) = (Context::new(), Mind::new());
    let mut ask = |q: &str| reply_to_turn(&mut ctx, &mut mind, &lex, &v, q);
    ask("My train was late, so I missed the game.");
    assert!(ask("Why did I miss the game?").contains("My train was late"));
    assert!(ask("Why?").contains("Sentence 1"));
    ask(
        "Read passage: The ferry stopped because fog covered the bay. The ferry stopped, so Lina waited.",
    );
    let answer = ask("Why did Lina wait?");
    assert!(
        answer.contains("The ferry stopped") && answer.contains("fog covered the bay"),
        "{answer}"
    );
    let proof = ask("Why?");
    assert!(proof.contains("Sentence 1") && proof.contains("Sentence 2"));
    ask(
        "Read passage: Because a pipe broke, the kitchen flooded. The chef left because the kitchen flooded.",
    );
    assert!(ask("Why did the chef leave?").contains("a pipe broke"));
    ask("Read passage: The lights failed, so Morgan lit a candle. The rain stopped.");
    assert!(ask("Why did Morgan light a candle?").contains("The lights failed"));
    ask("Read passage: The bus arrived late, so I missed the concert.");
    assert!(ask("Why did I miss the concert?").contains("The bus arrived late"));
    ask("Read passage: The bakery closed because of a power failure. The library opened.");
    assert!(ask("Why did the bakery close?").contains("a power failure"));
    ask("Read passage: An owl called. The dog barked.");
    assert!(ask("Why did the dog bark?").contains("couldn't establish"));
    for story in [
        "Tara left because it snowed. Tara left because it rained.",
        "If it rains, Tara might leave because the river floods.",
        "Tara did not leave because it snowed.",
        "Tara left because Nina waited. Nina waited because Tara left.",
        "Nina left because it snowed. Tara arrived.",
        "Tara left because Nina waited, so Ella left.",
    ] {
        ask(&format!("Read passage: {story}"));
        let answer = ask("Why did Tara leave?");
        assert!(answer.contains("couldn't establish"), "{story} -> {answer}");
    }
}

#[test]
fn weighted_inferences_and_paragraphs() {
    let mut lex = Lexicon::new();
    lex.load_all();
    init_patterns(&mut lex);
    let v = Validator::new(&lex);
    let (mut ctx, mut mind) = (Context::new(), Mind::new());
    let mut ask = |q: &str| reply_to_turn(&mut ctx, &mut mind, &lex, &v, q);
    let q = "What can we infer about Milo? (A) Milo is an animal. (B) Milo is a fish.";
    ask("Read passage: 1 Milo is a robin. 2 All robins are birds. 3 All birds are animals.");
    assert_eq!(ask(q), "Milo is an animal.");
    let proof = ask("Why?");
    for s in ["Paragraph 1", "Paragraph 2", "Paragraph 3", "9/10"] {
        assert!(proof.contains(s), "{proof}");
    }
    assert!(ask("How sure are you?").contains("8/8 correct, smoothed"));
    for story in [
        "1 Milo is a robin. 2 Some robins are birds. 3 All birds are animals.",
        "1 Milo is a robin. 2 All robins are birds. 1 All birds are animals.",
        "1 Milo is a robin. 2 All robins are birds. 3 No robins are birds. 4 All birds are animals.",
        "1 Milo is a robin. 2 No robins are fish.",
        "1 Milo is a robin. 2 All robins are birds. 3 All birds are animals. 4 Milo is not an animal.",
    ] {
        ask(&format!("Read passage: {story}"));
        assert!(ask(q).contains("couldn't verify"), "{story}");
    }
    ask("Read passage: 1 Zora is a pilot. 2 All pilots are trained. 3 No pilots are careless.");
    assert_eq!(
        ask("What can be inferred about Zora? (A) Zora is careless. (B) Zora is trained."),
        "Zora is trained."
    );
    assert!(ask("Why?").contains("eliminated"));
    ask("Read passage: Maya bought a large coat. Sam found a coin.");
    assert_eq!(
        ask(
            "What can we infer about Maya? (A) Maya purchased a big coat. (B) Maya purchased a small coat."
        ),
        "Maya purchased a big coat."
    );
    assert!(
        ask("What can we infer about Maya? (A) Sam found a coin. (B) Maya purchased a small coat.")
            .contains("couldn't verify")
    );
    let summary = "What is the main idea of the passage? (A) The village changed over time. (B) The village was empty.";
    ask(
        "Read passage: 1 The village was small at first. 2 Years later the village grew. 3 Finally the village became a city.",
    );
    assert_eq!(ask(summary), "The village changed over time.");
    let proof = ask("Why?");
    assert!(proof.contains("Paragraph 1") && proof.contains("Paragraph 3"));
    assert!(ask("What is the main idea of the passage? (A) The village changed over time. (B) The village developed in stages.").contains("couldn't verify"));
    assert!(ask("How sure are you?").contains("Ambiguous"));
    ask(
        "Read passage: 1 The village was small at first. 2 Years later the village was small. 3 Finally the village was small.",
    );
    assert!(ask(summary).contains("couldn't verify"));
}

#[test]
fn character_evidence_and_messages() {
    let mut lex = Lexicon::new();
    lex.load_all();
    init_patterns(&mut lex);
    let v = Validator::new(&lex);
    let (mut ctx, mut mind) = (Context::new(), Mind::new());
    let mut ask = |q: &str| reply_to_turn(&mut ctx, &mut mind, &lex, &v, q);
    let choice = "How did Mara most likely feel? (A) sad (B) joyful";
    ask("Read passage: Mara smiled. Mara laughed.");
    assert_eq!(ask("How did Mara feel?"), "Most likely happy.");
    assert_eq!(ask(choice), "joyful");
    let proof = ask("Why?");
    assert!(proof.contains("Sentence 1") && proof.contains("Sentence 2"));
    assert!(ask("How sure are you?").contains("8/8 correct, smoothed"));
    for story in [
        "Mara smiled. Nina laughed.",
        "Mara smiled. Mara smiled.",
        "Mara smiled. Mara laughed. Mara was not happy.",
        "Mara was sad. Mara was delighted.",
        "Mara smiled. Mara laughed. Mara cried. Mara sobbed.",
    ] {
        ask(&format!("Read passage: {story}"));
        assert!(ask(choice).contains("couldn't verify"), "{story}");
    }
    ask("Read passage: Mara smiled. Mara laughed. Mara was sad.");
    assert_eq!(ask(choice), "sad");
    ask("Read passage: Mara felt nervous. The rain started.");
    assert_eq!(ask("How did Mara feel?"), "Most likely worried.");
    ask("Read passage: Lina intended to save the apples. Lina bought a basket.");
    assert_eq!(
        ask("Why did Lina buy a basket?"),
        "Possibly to save the apples."
    );
    ask("Read passage: Tara failed. She tried again. She finally succeeded.");
    let lesson = "What lesson does the author want readers to learn? (A) Teamwork (B) Perseverance";
    assert_eq!(ask(lesson), "Perseverance");
    ask("Read passage: Tara failed. Ben tried again. Tara finally succeeded.");
    assert!(ask(lesson).contains("couldn't verify"));
    ask(
        "Read passage: Leo could not move the cart alone. Leo and Anna worked together to move the cart.",
    );
    assert_eq!(ask(lesson), "Teamwork");
    ask("Read passage: The river was as cold as ice. The sun rose.");
    let comparison = "Why does the author compare the river to ice? (A) To emphasize how cold the river is. (B) To emphasize how hard the river is.";
    assert_eq!(ask(comparison), "To emphasize how cold the river is.");
    assert!(ask("Why?").contains("Sentence 1"));
    ask("Read passage: The river was not as cold as ice. The sun rose.");
    assert!(ask(comparison).contains("couldn't verify"));
}
