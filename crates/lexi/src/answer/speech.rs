//! Lingua PLANS, the engine WRITES.
//!
//! Lingua, the small language model, chooses what kind of reply to give: one
//! of the 21 replies it was trained on, with the user's name and activity in
//! its slots. Its own text is never spoken. It is read back as a [`Plan`],
//! and the grammar engine's writer (`lexicon_grammaticae::speak`) builds the
//! sentence from that plan, judging every sentence before it is said.
//! Lingua's vocabulary therefore limits what it can CHOOSE, never what
//! Lexi can say.

use lexicon_grammaticae::speak::{Clause, Formula, Infinitive, Np, Part, Vp};

/// A reply, as content: which kind, and the words that fill it.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum Plan {
    /// "What do you like about rowing, Ada?" — `verb` is like or enjoy.
    AskAbout { verb: String, activity: String, name: Option<String> },
    /// "Nice to meet you, Ada. How often do you practice rowing?"
    MeetAndAskPractice { name: String, activity: String },
    /// "Ada likes rowing."
    StateLikes { name: String, activity: String },
    /// "Did you and Ada enjoy rowing?"
    AskShared { verb: String, name: String, activity: String },
    /// "How did rowing go?"
    AskHowItWent { activity: String },
    /// "What made you want to try rowing?"
    AskWhatMadeYouTry { activity: String },
    /// "Nice to meet you, Ada. How are you?"
    MeetAndAskHow { name: String },
    AskWhatHappened,
    /// "What are you excited about?"
    AskFeelingAbout { feeling: String },
    OfferBreak,
    GreetAndAskHow,
    Welcome,
    Farewell,
    AskRather,
    /// "What do you and Ada like about rowing?"
    AskBothAbout { name: String, activity: String },
    /// "What did you learn / read / see?"
    AskWhatYouDid { verb: String },
    // Sermo's plans beyond Lingua's 21 replies.
    /// "I'm glad to hear that!" — to "I'm fine, thanks."
    GladToHear,
    /// "That's great news!" — to "I passed my exam!"
    GoodNews,
    /// "What kind of music do you like?"
    AskWhatKind { thing: String },
    /// "How was the concert?"
    AskHowWas { event: String },
}

/// The feelings "What are you … about?" may name (the user's own word or a
/// synonym of it must be in the turn: `social::names_the_feeling`).
pub(super) const FEELINGS: &[&str] = &[
    "excited", "worried", "happy", "nervous", "anxious", "scared", "proud", "glad", "thrilled", "afraid",
];

fn thing(s: &str) -> Np {
    Np::Thing(s.to_owned())
}

impl Plan {
    /// The plan as clause descriptions for the engine to write.
    pub(super) fn parts(&self) -> Vec<Part> {
        use Part::Clause as C;
        let you = || Np::You;
        match self {
            Plan::AskAbout { verb, activity, name } => {
                let mut c = Clause::new(you(), Vp::new(verb).pp("about", Some(thing(activity)))).wh("what");
                if let Some(n) = name {
                    c = c.vocative(n);
                }
                vec![C(c)]
            }
            Plan::MeetAndAskPractice { name, activity } => vec![
                Part::Formula(Formula::NiceToMeetYou(Some(name.clone()))),
                C(Clause::new(you(), Vp::new("practice").object(thing(activity))).wh("how often")),
            ],
            Plan::StateLikes { name, activity } => {
                vec![C(Clause::new(Np::Name(name.clone()), Vp::new("like").object(thing(activity))))]
            }
            Plan::AskShared { verb, name, activity } => vec![C(Clause::new(
                you().and(Np::Name(name.clone())),
                Vp::new(verb).object(thing(activity)),
            )
            .past()
            .yes_no())],
            Plan::AskHowItWent { activity } => vec![C(Clause::new(thing(activity), Vp::new("go")).past().wh("how"))],
            Plan::AskWhatMadeYouTry { activity } => {
                let want = Vp::new("want").then(Infinitive::To, Vp::new("try").object(thing(activity)));
                vec![C(Clause::new(Np::It, Vp::new("make").object(you()).then(Infinitive::Bare, want))
                    .past()
                    .wh_subject("what"))]
            }
            Plan::MeetAndAskHow { name } => vec![
                Part::Formula(Formula::NiceToMeetYou(Some(name.clone()))),
                C(Clause::new(you(), Vp::new("be")).wh("how")),
            ],
            Plan::AskWhatHappened => vec![C(Clause::new(Np::It, Vp::new("happen")).past().wh_subject("what"))],
            Plan::AskFeelingAbout { feeling } => {
                vec![C(Clause::new(you(), Vp::new("be").complement(feeling).pp("about", None)).wh("what"))]
            }
            Plan::OfferBreak => vec![C(Clause::new(
                you(),
                Vp::new("like").then(Infinitive::To, Vp::new("take").object(thing("a break"))),
            )
            .modal("would")
            .yes_no())],
            Plan::GreetAndAskHow => {
                vec![Part::Formula(Formula::Hello), C(Clause::new(you(), Vp::new("be")).wh("how"))]
            }
            Plan::Welcome => vec![C(Clause::new(you(), Vp::new("be").complement("welcome")).contract().exclaim())],
            Plan::Farewell => vec![
                Part::Formula(Formula::Goodbye),
                C(Clause::new(you(), Vp::new("see").object(you()).adverb("soon")).imperative()),
            ],
            Plan::AskRather => vec![C(Clause::new(you(), Vp::new("do")).modal("would").pre_adverb("rather").wh("what"))],
            Plan::AskBothAbout { name, activity } => vec![C(Clause::new(
                you().and(Np::Name(name.clone())),
                Vp::new("like").pp("about", Some(thing(activity))),
            )
            .wh("what"))],
            Plan::AskWhatYouDid { verb } => vec![C(Clause::new(you(), Vp::new(verb)).past().wh("what"))],
            Plan::GladToHear => vec![C(Clause::new(
                Np::I,
                Vp::new("be").complement("glad").then(Infinitive::To, Vp::new("hear").object(thing("that"))),
            )
            .contract()
            .exclaim())],
            Plan::GoodNews => {
                vec![C(Clause::new(thing("that"), Vp::new("be").complement("great news")).contract().exclaim())]
            }
            Plan::AskWhatKind { thing } => {
                vec![C(Clause::new(you(), Vp::new("like")).wh(&format!("what kind of {thing}")))]
            }
            Plan::AskHowWas { event } => {
                vec![C(Clause::new(Np::Thing(format!("the {event}")), Vp::new("be")).past().wh("how"))]
            }
        }
    }

    /// What was chosen, in words, for "why?".
    pub(super) fn describe(&self) -> String {
        match self {
            Plan::AskAbout { activity, .. } => format!("ask what you like about {activity}"),
            Plan::MeetAndAskPractice { activity, .. } => format!("greet you and ask how often you practise {activity}"),
            Plan::StateLikes { name, activity } => format!("say that {name} likes {activity}"),
            Plan::AskShared { name, activity, .. } => format!("ask whether you and {name} enjoyed {activity}"),
            Plan::AskHowItWent { activity } => format!("ask how {activity} went"),
            Plan::AskWhatMadeYouTry { activity } => format!("ask what made you want to try {activity}"),
            Plan::MeetAndAskHow { .. } => "greet you and ask how you are".into(),
            Plan::AskWhatHappened => "ask what happened".into(),
            Plan::AskFeelingAbout { feeling } => format!("ask what you are {feeling} about"),
            Plan::OfferBreak => "offer a break".into(),
            Plan::GreetAndAskHow => "greet you and ask how you are".into(),
            Plan::Welcome => "accept your thanks".into(),
            Plan::Farewell => "say goodbye".into(),
            Plan::AskRather => "ask what you would rather do".into(),
            Plan::AskBothAbout { name, activity } => format!("ask what you and {name} like about {activity}"),
            Plan::AskWhatYouDid { verb } => format!("ask what you {}", lexicon_grammaticae::lexicon::inflect(verb, lexicon_grammaticae::lexicon::VerbForm::Past)),
            Plan::GladToHear => "say I'm glad to hear it".into(),
            Plan::GoodNews => "share your good news".into(),
            Plan::AskWhatKind { thing } => format!("ask what kind of {thing} you like"),
            Plan::AskHowWas { event } => format!("ask how the {event} was"),
        }
    }
}

/// Lingua's trained replies, as templates: {P} is the person slot, {H} the
/// activity. Each maps to the plan it expresses.
pub(super) const TEMPLATES: &[&str] = &[
    "What do you like about {H}, {P}?",
    "Nice to meet you, {P}. How often do you practice {H}?",
    "{P} likes {H}.",
    "Did you and {P} enjoy {H}?",
    "Did you and {P} like {H}?",
    "What do you enjoy about {H}?",
    "What do you like about {H}?",
    "How did {H} go?",
    "What made you want to try {H}?",
    "Nice to meet you, {P}. How are you?",
    "What happened?",
    "What are you excited about?",
    "What are you worried about?",
    "What are you happy about?",
    "Would you like to take a break?",
    "Hello! How are you?",
    "You're welcome!",
    "Goodbye! See you soon.",
    "What would you rather do?",
    "What do you and {P} like about {H}?",
    "What did you learn?",
    "What did you read?",
    "What did you see?",
    "I'm glad to hear that!",
    "That's great news!",
    "What kind of {H} do you like?",
    "How was the {H}?",
    "What are you {H} about?",
];

/// Match `text` against a template, returning its slot values.
fn fill(template: &str, text: &str) -> Option<(Option<String>, Option<String>)> {
    let (mut person, mut hobby) = (None, None);
    let mut rest = text;
    let mut t = template;
    loop {
        let next = [t.find("{P}"), t.find("{H}")].into_iter().flatten().min();
        let Some(i) = next else {
            return (rest == t).then_some((person, hobby));
        };
        rest = rest.strip_prefix(&t[..i])?;
        let slot = &t[i..i + 3];
        t = &t[i + 3..];
        // The slot runs up to the template's next literal text.
        let stop = t.find('{').map_or(t, |j| &t[..j]);
        let end = if stop.is_empty() { rest.len() } else { rest.find(stop)? };
        let value = rest[..end].to_owned();
        if value.is_empty() {
            return None;
        }
        rest = &rest[end..];
        if slot == "{P}" { person = Some(value) } else { hobby = Some(value) }
    }
}

/// Read Lingua's reply back as the plan it chose. None for anything that is
/// not one of its trained replies: then nothing of it is said.
pub(super) fn plan_of(lingua: &str) -> Option<Plan> {
    let text = lingua.trim();
    for template in TEMPLATES {
        let Some((p, h)) = fill(template, text) else { continue };
        let (name, activity) = (p.clone().unwrap_or_default(), h.clone().unwrap_or_default());
        let plan = match *template {
            "What do you like about {H}, {P}?" => Plan::AskAbout { verb: "like".into(), activity, name: p },
            "What do you enjoy about {H}?" => Plan::AskAbout { verb: "enjoy".into(), activity, name: None },
            "What do you like about {H}?" => Plan::AskAbout { verb: "like".into(), activity, name: None },
            "Nice to meet you, {P}. How often do you practice {H}?" => Plan::MeetAndAskPractice { name, activity },
            "{P} likes {H}." => Plan::StateLikes { name, activity },
            "Did you and {P} enjoy {H}?" => Plan::AskShared { verb: "enjoy".into(), name, activity },
            "Did you and {P} like {H}?" => Plan::AskShared { verb: "like".into(), name, activity },
            "How did {H} go?" => Plan::AskHowItWent { activity },
            "What made you want to try {H}?" => Plan::AskWhatMadeYouTry { activity },
            "Nice to meet you, {P}. How are you?" => Plan::MeetAndAskHow { name },
            "What happened?" => Plan::AskWhatHappened,
            "What are you excited about?" => Plan::AskFeelingAbout { feeling: "excited".into() },
            "What are you worried about?" => Plan::AskFeelingAbout { feeling: "worried".into() },
            "What are you happy about?" => Plan::AskFeelingAbout { feeling: "happy".into() },
            "Would you like to take a break?" => Plan::OfferBreak,
            "Hello! How are you?" => Plan::GreetAndAskHow,
            "You're welcome!" => Plan::Welcome,
            "Goodbye! See you soon." => Plan::Farewell,
            "What would you rather do?" => Plan::AskRather,
            "What do you and {P} like about {H}?" => Plan::AskBothAbout { name, activity },
            "What did you learn?" => Plan::AskWhatYouDid { verb: "learn".into() },
            "What did you read?" => Plan::AskWhatYouDid { verb: "read".into() },
            "What did you see?" => Plan::AskWhatYouDid { verb: "see".into() },
            "I'm glad to hear that!" => Plan::GladToHear,
            "That's great news!" => Plan::GoodNews,
            "What kind of {H} do you like?" if one_word(&activity) => Plan::AskWhatKind { thing: activity },
            "How was the {H}?" if one_word(&activity) => Plan::AskHowWas { event: activity },
            "What are you {H} about?" if FEELINGS.contains(&activity.as_str()) => {
                Plan::AskFeelingAbout { feeling: activity }
            }
            _ => continue,
        };
        return Some(plan);
    }
    None
}

/// A slot filled by one plain word: a plan never carries a phrase the model
/// made up ("the big concert" is not an event name).
fn one_word(s: &str) -> bool {
    !s.is_empty() && s.chars().all(|c| c.is_ascii_alphabetic())
}

/// The engine's text for a plan, unchecked (`speech_tests` checks every
/// plan's shape against the validator).
pub(super) fn write(plan: &Plan) -> String {
    lexicon_grammaticae::speak::write(&plan.parts())
}

#[cfg(test)]
mod speech_tests {
    use super::*;
    use lexicon_grammaticae::{init_patterns, Lexicon, Validator};

    #[test]
    fn every_trained_reply_is_read_back_and_rewritten_identically() {
        // The engine writes each of Lingua's replies exactly as Lingua was
        // trained to say it, and every one passes the grammar engine.
        let mut lex = Lexicon::new();
        lex.load_all();
        init_patterns(&mut lex);
        let v = Validator::new(&lex);
        for template in TEMPLATES {
            let slot = match *template {
                "What are you {H} about?" => "nervous",
                "What kind of {H} do you like?" => "music",
                "How was the {H}?" => "concert",
                _ => "rowing",
            };
            let text = template.replace("{P}", "Ada").replace("{H}", slot);
            let plan = plan_of(&text).unwrap_or_else(|| panic!("no plan for {text:?}"));
            assert_eq!(write(&plan), text, "{plan:?}");
            assert_eq!(lexicon_grammaticae::speak::say(&v, &plan.parts()).as_deref(), Some(text.as_str()), "rejected: {text}");
        }
    }

    #[test]
    fn untrained_text_is_not_a_plan() {
        for text in [
            "What is rowing?",
            "I like rowing.",
            "Did you and Ada enjoy?",
            "",
            "What are you rowing about?",
            "How was the big concert?",
        ] {
            assert_eq!(plan_of(text), None, "{text:?}");
        }
    }

    #[test]
    fn the_engine_writes_words_lingua_does_not_know() {
        // Lingua's vocabulary has no "kayaking" or "Bartholomew"; the plan
        // carries them and the engine writes them.
        let plan = Plan::AskShared { verb: "enjoy".into(), name: "Bartholomew".into(), activity: "kayaking".into() };
        assert_eq!(write(&plan), "Did you and Bartholomew enjoy kayaking?");
    }
}
