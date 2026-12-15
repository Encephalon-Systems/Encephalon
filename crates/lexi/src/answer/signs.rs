//! Signs of a state: what a reader notices that tells them it is cold, that
//! someone is tired, that it is about to rain. "Jen put on her mittens and
//! could see her breath. Was it cold outside?" is answered by nothing the
//! passage SAYS — a fifth grader infers it from the signs.
//!
//! Like `needs`, a small explicit table of commonsense, one row per state,
//! with more signs than any one passage uses. Three rules keep it honest:
//!
//! - **A Yes needs a sign** in the passage, and the reply names it.
//! - **A No needs a sign of the CONTRARY state**: Ella yawned, so she was not
//!   full of energy. The absence of signs is "I don't know", never No.
//! - **It is inference, so it is hedged**: "Yes, probably".

pub(super) struct State {
    /// Words a question uses to ask about the state.
    pub names: &'static [&'static str],
    /// Words a question uses for the OPPOSITE state.
    pub contrary: &'static [&'static str],
    /// Signs: each is a set of words that must all occur in one sentence.
    pub signs: &'static [&'static [&'static str]],
}

pub(super) const STATES: &[State] = &[
    State {
        names: &["cold", "chilly", "freezing", "winter"],
        contrary: &["hot", "warm", "summer"],
        signs: &[&["coat"], &["mittens"], &["gloves"], &["scarf"], &["breath"], &["shivered"], &["shivering"],
                 &["snow"], &["frost"], &["froze"], &["icy"], &["jacket"], &["fireplace"]],
    },
    State {
        names: &["hot", "warm"],
        contrary: &["cold", "chilly", "freezing"],
        signs: &[&["sweat"], &["sweating"], &["sweated"], &["shade"], &["fanned"], &["sunscreen"], &["melted"]],
    },
    State {
        names: &["rain", "raining", "rained", "storm"],
        contrary: &["sunny", "dry", "clear"],
        signs: &[&["umbrella"], &["umbrellas"], &["clouds"], &["sky", "dark"], &["thunder"], &["raincoat"],
                 &["puddles"], &["lightning"]],
    },
    State {
        names: &["hungry", "starving"],
        contrary: &["full"],
        signs: &[&["stomach"], &["second", "helping"], &["growled"], &["snack"], &["starving"]],
    },
    State {
        names: &["tired", "sleepy", "exhausted"],
        contrary: &["awake", "energy", "energetic", "rested", "alert", "lively"],
        signs: &[&["yawned"], &["yawning"], &["eyes", "closing"], &["eyes", "kept"], &["fell", "asleep"],
                 &["sleepy"], &["nap"], &["lamp", "off"], &["bed"]],
    },
    State {
        names: &["win", "won", "winner"],
        contrary: &["lose", "lost", "loser"],
        signs: &[&["gold", "medal"], &["trophy"], &["first", "place"], &["blue", "ribbon"], &["champion"]],
    },
    State {
        names: &["sad", "unhappy", "upset"],
        contrary: &["happy", "glad", "cheerful"],
        signs: &[&["cried"], &["tears"], &["frowned"], &["sobbed"]],
    },
    State {
        names: &["happy", "glad", "cheerful"],
        contrary: &["sad", "unhappy", "upset"],
        signs: &[&["smiled"], &["laughed"], &["grinned"], &["cheered"]],
    },
];

fn words(s: &str) -> Vec<String> {
    s.split(|c: char| !c.is_alphanumeric() && c != '\'')
        .filter(|w| !w.is_empty())
        .map(str::to_lowercase)
        .collect()
}

/// The sentence that shows a sign of `state`, if any.
fn sign_of<'a>(state: &State, sentences: &'a [String]) -> Option<&'a str> {
    sentences.iter().find_map(|s| {
        let ws = words(s);
        state
            .signs
            .iter()
            .any(|sign| sign.iter().all(|w| ws.iter().any(|x| x == w)))
            .then_some(s.as_str())
    })
}

/// A polar question about a state, answered from the passage's signs.
pub(super) fn answer(sentences: &[String], question: &str) -> Option<(String, String)> {
    let q = words(question);
    let asks = |list: &[&str]| list.iter().any(|w| q.iter().any(|x| x == w));
    // The state the question names; a question naming its contrary asks
    // the same thing negated ("was Ella awake and full of energy?").
    // Several states can match ("full" is the contrary of hungry, "energy"
    // of tired); the one whose sign the passage shows is the one meant.
    let asked: Vec<(&State, bool)> = STATES
        .iter()
        .filter(|s| asks(s.names))
        .map(|s| (s, false))
        .chain(STATES.iter().filter(|s| asks(s.contrary)).map(|s| (s, true)))
        .collect();
    let &(state, negated) = asked
        .iter()
        .find(|(s, _)| sign_of(s, sentences).is_some())
        .or(asked.first())?;
    match sign_of(state, sentences) {
        Some(sentence) if negated => Some((format!("No, probably not — {sentence}"), format!("That is a sign of being {}.", state.names[0]))),
        Some(sentence) => Some((format!("Yes, probably — {sentence}"), format!("That is a sign of being {}.", state.names[0]))),
        None => {
            // A sign of the state the question NEGATES: asked "was it hot?",
            // the mittens answer No.
            let opposite = STATES.iter().find(|s| s.names.iter().any(|n| state.contrary.contains(n)) && !negated)?;
            let sentence = sign_of(opposite, sentences)?;
            Some((format!("No, probably not — {sentence}"), format!("That is a sign of being {}.", opposite.names[0])))
        }
    }
}
