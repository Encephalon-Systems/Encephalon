use lexi::answer::{Context, Mind, reply_with_mind};
use lexicon_grammaticae::{Lexicon, Validator, init_patterns};

#[test]
fn events_survive_followups_and_stay_in_their_session() {
    let mut lex = Lexicon::new();
    lex.load_all();
    init_patterns(&mut lex);
    let v = Validator::new(&lex);
    let (mut ctx, mut mind) = (Context::new(), Mind::new());
    let mut ask = |s: &str| reply_with_mind(&mut ctx, &mut mind, &lex, &v, s);
    ask("Hello, Lexi!");
    ask("I'm Mira.");
    ask("I like cats.");
    ask("Because they are playful.");
    ask("Alice gave Bob a red book yesterday.");
    assert_eq!(ask("Who received the book?"), "Bob.");
    assert_eq!(ask("What colour was it?"), "Red.");
    assert_eq!(ask("When did Alice give it to him?"), "Yesterday.");
    assert!(ask("Where did she give it to him?").contains("Where"));
    assert!(ask("At the library.").contains("library"));
    assert!(ask("Why did she give it to him?").contains("reason"));
    ask("Because it was his birthday.");
    assert!(ask("Why did Alice give Bob the book?").contains("his birthday"));
    assert!(ask("Actually, it was blue.").contains("blue book"));
    assert_eq!(ask("What color was it?"), "Blue.");
    assert!(ask("Then Bob gave it to Carol today.").contains("Carol"));
    assert_eq!(ask("Who received it?"), "Carol.");
    assert_eq!(ask("What colour was it?"), "Blue.");
    assert!(ask("Where did it happen?").contains("Where"));
    assert_eq!(ask("Who received the book first?"), "Bob.");
    assert!(ask("What happened next?").contains("Carol"));
    assert!(ask("Who got the book?").contains("Which event"));
    assert_eq!(ask("The first one."), "Bob.");
    assert!(ask("How do you know?").contains("library"));
    assert_eq!(ask("What is my name?"), "You're Mira.");
    assert!(ask("Why do I like cats?").contains("playful"));
    assert!(ask("What do you remember about me?").contains("Mira"));
    ask("Bob gave Alice a green pen today.");
    assert_eq!(ask("What did Bob give Alice?"), "The green pen.");
    assert_eq!(ask("What did Alice give Bob?"), "The blue book.");
    assert!(ask("Did Alice give Bob a pen?").contains("don't remember"));
    assert!(ask("Did Bob give Alice a green pen?").starts_with("Yes"));
    assert!(ask("Forget that event.").contains("forgotten"));
    assert_eq!(ask("Who got the book last?"), "Carol.");
    ask("Alice didn't give Bob a car.");
    ask("If Alice gave Bob a car.");
    ask("Analyze Alice gave Bob a car.");
    assert!(ask("Who received the car?").contains("don't remember"));
    ask("A gizmo is a dog.");
    ask("Forget gizmo.");
    assert_eq!(ask("Who received the book first?"), "Bob.");
    assert_eq!(ask("What is my name?"), "You're Mira.");
    assert!(ask("Forget about Carol.").contains("cleared related details"));
    assert_eq!(ask("Who received the book?"), "Bob.");
    ask("Clear this conversation.");
    assert_ne!(ask("Who received the book?"), "Bob.");
    assert!(!ask("What is my name?").contains("Mira"));
    assert!(
        mind.memory().is_empty(),
        "session details must not turn into durable facts"
    );
}

#[test]
fn saved_events_keep_dates_and_stated_causes_but_not_focus() {
    let mut lex = Lexicon::new();
    lex.load_all();
    init_patterns(&mut lex);
    let v = Validator::new(&lex);
    let path = std::env::temp_dir().join(format!("lexi-events-{}.postcard", std::process::id()));
    let (mut ctx, mut mind) = (Context::new(), Mind::new());
    // The original postcard layout had only a magic string, version and facts.
    let old =
        postcard::to_allocvec(&("lexi-memory", 1u32, Vec::<lexi::memory::Fact>::new())).unwrap();
    std::fs::write(&path, old).unwrap();
    assert_eq!(Mind::load(&path).unwrap().memory().event_count(), 0);
    for s in [
        "Alice gave Bob a book today because he was bored.",
        "Bob gave Carol a pen yesterday.",
    ] {
        reply_with_mind(&mut ctx, &mut mind, &lex, &v, s);
    }
    assert!(mind.memory().is_dirty());
    mind.save(&path).unwrap();
    let (mut ctx, mut mind) = (Context::new(), Mind::load(&path).unwrap());
    let mut ask = |s: &str| reply_with_mind(&mut ctx, &mut mind, &lex, &v, s);
    assert_ne!(ask("Who received it?"), "Carol.");
    assert!(ask("What happened first?").contains("Carol"));
    assert!(ask("Why did Bob give Carol the pen?").contains("haven't told"));
    assert!(ask("What happened next?").contains("Alice"));
    assert!(ask("Why did Alice give Bob the book?").contains("bored"));
    ask("Forget that event.");
    mind.save(&path).unwrap();
    let mut mind = Mind::load(&path).unwrap();
    assert_eq!(mind.memory().event_count(), 1);
    reply_with_mind(&mut ctx, &mut mind, &lex, &v, "Clear this conversation.");
    mind.save(&path).unwrap();
    assert_eq!(Mind::load(&path).unwrap().memory().event_count(), 0);
    std::fs::remove_file(path).unwrap();
}

#[test]
fn noun_packs_answer_followups_and_attribute_the_source() {
    let mut lex = Lexicon::new();
    lex.load_all();
    init_patterns(&mut lex);
    let v = Validator::new(&lex);
    let (mut ctx, mut mind) = (Context::new(), Mind::new());
    let mut ask = |s: &str| reply_with_mind(&mut ctx, &mut mind, &lex, &v, s);
    for (q, expected) in [
        ("What is a bicycle?", "land vehicle"),
        ("How many wheels does it have?", "2 wheels"),
        ("What powers it?", "human-powered"),
        ("Where do cherries grow?", "tree"),
        ("How many players are on a soccer team?", "11 players"),
        ("Where is it played?", "pitch"),
        ("What is an apple?", "fruit"),
        ("Where does it grow?", "tree"),
        ("What kind of fruit is it?", "pome"),
        ("What do lions eat?", "zebra"),
        ("Where do they live?", "savanna"),
        ("What is its scientific name?", "Panthera leo"),
        ("What is the function of the heart?", "blood circulation"),
        ("How do you know?", "Lexicon Enkyklios"),
    ] {
        let answer = ask(q);
        assert!(answer.contains(expected), "{q} -> {answer}");
    }
    assert!(mind.memory().is_empty());
}

/// The planetary pack's moons and dwarf planets. A body is named, not given
/// an article; a list is "include" unless the pack's count says it is whole;
/// "no moons" only where the count is stated; and a moon named like a
/// common noun ("a titan") does not capture the noun.
#[test]
fn moons_and_dwarf_planets() {
    let mut lex = Lexicon::new();
    lex.load_all();
    init_patterns(&mut lex);
    let v = Validator::new(&lex);
    let (mut ctx, mut mind) = (Context::new(), Mind::new());
    let mut ask = |s: &str| reply_with_mind(&mut ctx, &mut mind, &lex, &v, s);
    for (q, expected) in [
        ("What is Neptune?", "Neptune is a planet."),
        ("What is Pluto?", "Pluto is a dwarf planet."),
        ("What kind of planet is Ceres?", "Ceres is a dwarf planet."),
        ("Where does Eris orbit?", "Eris orbits in the scattered disc."),
        ("What is Titan?", "Titan is a moon."),
        ("What does it orbit?", "Titan orbits Saturn."),
        ("What does the moon orbit?", "The Moon orbits Earth."),
        ("What are the moons of Mars?", "The moons of Mars are Phobos and Deimos."),
        ("What are the moons of Jupiter?", "The moons of Jupiter include Io, Europa, Ganymede, Callisto and Amalthea."),
        ("What are the moons of Venus?", "Venus has no moons."),
        ("How many moons does Pluto have?", "Pluto has 5 moons."),
        ("What is the largest moon of Neptune?", "The largest moon of Neptune is Triton."),
        ("What does Hydra orbit?", "Hydra orbits Pluto."),
    ] {
        assert_eq!(ask(q), expected, "{q}");
    }
    // The giants keep gaining small moons: no count rather than a stale one.
    assert!(!ask("How many moons does Saturn have?").contains("moons."));
    // Common nouns keep their own readings.
    assert!(!ask("What is a titan?").contains("moon"));
    assert!(!ask("What is a hydra?").contains("moon"));
    assert!(ask("What is a bicycle?").contains("land vehicle"));
}

#[test]
fn followups_after_a_bike_ride() {
    let mut lex = Lexicon::new();
    lex.load_all();
    init_patterns(&mut lex);
    let v = Validator::new(&lex);
    let (mut ctx, mut mind) = (Context::new(), Mind::new());
    let mut ask = |s: &str| reply_with_mind(&mut ctx, &mut mind, &lex, &v, s);
    assert!(ask("I'm Rowan. I just got back from a long bike ride.").contains("bike ride?"));
    assert_eq!(ask("What was my name again?"), "You're Rowan.");
    ask("I like cycling.");
    ask("It gives me time to think, especially after a busy day.");
    assert!(ask("Why do I like cycling?").contains("gives you time to think"));
    ask("I like cats.");
    ask("What do I like?");
    ask("Why do I like cats?");
    ask("Because they make me laugh.");
    assert!(ask("Why do I like cats?").contains("make you laugh"));
    assert!(ask("I'm thirsty.").contains("water"));
    assert!(ask("No, I left my bottle at home.").contains("kitchen"));
    assert!(ask("No, I'm still outside.").contains("fountain"));
    ask("Yesterday I lent my bicycle to Alex.");
    assert_eq!(ask("When did I lend it to him?"), "Yesterday.");
    assert_eq!(ask("When did I lend my bicycle to Alex?"), "Yesterday.");
    let advice = ask("Do you think I should ask for it back?");
    assert!(
        advice.contains("Alex") && advice.contains("bicycle"),
        "{advice}"
    );
    ask("Last week, Alice gave Bob a book.");
    assert_eq!(ask("When did Alice give it to him?"), "Last week.");
    assert!(!ask("Should I ask for it back?").contains("Alex"));
}

#[test]
fn corrections_update_preferences_and_plans() {
    let mut lex = Lexicon::new();
    lex.load_all();
    init_patterns(&mut lex);
    let v = Validator::new(&lex);
    let (mut ctx, mut mind) = (Context::new(), Mind::new());
    let mut ask = |s: &str| reply_with_mind(&mut ctx, &mut mind, &lex, &v, s);
    ask("I really enjoy cycling.");
    ask("It helps me relax.");
    ask("I like cycling.");
    assert!(ask("Why do I enjoy it?").contains("helps you relax"));
    ask("Actually, I don't like cycling anymore.");
    assert!(ask("What do I like?").contains("don't know"));
    assert!(!ask("What do you remember about me?").contains("relax"));
    ask("I'm thirsty.");
    assert!(ask("I don't have water.").contains("kitchen"));
    assert!(ask("I'm outside.").contains("fountain"));
    ask("I'm thirsty.");
    ask("No.");
    assert_eq!(ask("I found water."), "You could drink the water.");
}

#[test]
fn conversations_keep_interests_separate() {
    let mut lex = Lexicon::new();
    lex.load_all();
    init_patterns(&mut lex);
    let v = Validator::new(&lex);
    let (mut ctx, mut mind) = (Context::new(), Mind::new());
    let mut ask = |s: &str| reply_with_mind(&mut ctx, &mut mind, &lex, &v, s);
    assert!(ask("I'm Sam. How are you?").contains("Sam"));
    ask("I'm feeling a little nervous.");
    assert!(ask("I have a job interview tomorrow.").contains("preparing"));
    assert!(ask("Do you have any advice?").contains("problem you solved"));
    assert_eq!(ask("What's my name?"), "You're Sam.");
    ask("I love hiking.");
    ask("It helps me relax.");
    ask("I also like reading.");
    ask("It lets me explore new places.");
    assert!(ask("What do I like?").contains("hiking and reading"));
    assert!(ask("Why do I like hiking?").contains("helps you relax"));
    assert!(ask("Why do I enjoy it?").contains("helps you relax"));
    ask("I enjoy painting.");
    ask("Why do I like reading?");
    assert!(ask("Why do I enjoy painting?").contains("haven't told"));
    ask("Because it makes me happy.");
    assert!(ask("Why do I love reading?").contains("lets you explore"));
    assert!(ask("Forget about hiking.").contains("cleared related details"));
    ask("I no longer like reading.");
    let summary = ask("What do you remember about me?");
    assert!(summary.contains("painting") && summary.contains("makes you happy"));
    assert!(!summary.contains("reading") && !summary.contains("hiking"));
    ask("Clear this conversation.");
    assert!(!ask("What do I like?").contains("painting"));
    assert!(mind.memory().is_empty());
}

#[test]
fn conversation_resumes_across_restarts_without_saving_a_transcript() {
    let mut lex = Lexicon::new();
    lex.load_all();
    init_patterns(&mut lex);
    let v = Validator::new(&lex);
    let path = std::env::temp_dir().join(format!("lexi-resume-{}.postcard", std::process::id()));
    let session = |turns: &[&str]| {
        let mut mind = Mind::load(&path).unwrap();
        let mut ctx = Context::new();
        let replies: Vec<_> = turns
            .iter()
            .map(|s| reply_with_mind(&mut ctx, &mut mind, &lex, &v, s))
            .collect();
        mind.save(&path).unwrap();
        replies
    };
    // v2 stored facts and an event vector, without conversation state.
    let old = postcard::to_allocvec(&(
        "lexi-memory",
        2u32,
        Vec::<lexi::memory::Fact>::new(),
        Vec::<u8>::new(),
    ))
    .unwrap();
    std::fs::write(&path, old).unwrap();
    session(&[
        "I'm Sam.",
        "I like hiking because it helps me relax.",
        "I enjoy reading.",
    ]);
    let mind = Mind::load(&path).unwrap();
    assert!(mind.memory().has_conversation());
    assert!(!mind.memory().is_dirty());
    assert!(mind.memory().is_empty());
    let replies = session(&[
        "Hello!",
        "Where did we leave off?",
        "It lets me explore.",
        "What's my name?",
    ]);
    assert!(replies[1].contains("reading?"));
    assert!(replies[2].contains("lets you explore"));
    assert_eq!(replies[3], "You're Sam.");
    let replies = session(&[
        "Why do I enjoy reading?",
        "Why do I like hiking?",
        "Forget about hiking.",
        "I'm thirsty.",
        "No.",
    ]);
    assert!(replies[0].contains("explore"));
    assert!(replies[1].contains("relax"));
    let replies = session(&[
        ":resume",
        "I'm outside.",
        "What do I like?",
        "Alice gave Bob a book.",
        "Where did it happen?",
    ]);
    assert!(replies[0].contains("kitchen"));
    assert!(replies[1].contains("fountain"));
    assert_eq!(replies[2], "You said you like reading.");
    let replies = session(&[":resume", "At the library.", "Who received it?"]);
    assert!(replies[0].contains("Bob") && replies[0].contains("Where"));
    assert!(replies[1].contains("library"));
    assert_eq!(replies[2], "Bob.");
    session(&["What is a volcano?", "Clear this conversation."]);
    let mind = Mind::load(&path).unwrap();
    assert!(!mind.memory().has_conversation());
    assert_eq!(mind.memory().event_count(), 0);
    let replies = session(&[":resume", "What's my name?", "What do I like?"]);
    assert!(replies[0].contains("don't have"));
    assert!(!replies[1].contains("Sam"));
    assert!(!replies[2].contains("reading"));
    std::fs::remove_file(path).unwrap();
}
