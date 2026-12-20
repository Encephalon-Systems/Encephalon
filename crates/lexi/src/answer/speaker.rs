//! Which language model serves Lexi's model-shaped duties, in ONE place.
//!
//! Sermo, when its weights are present; Lingua otherwise (it is being
//! replaced: experiments/sermo/README.md). `LEXI_SPEAKER=lingua` forces
//! Lingua, which is how the two are compared head to head on the same rules.
//!
//! Every duty here is a CHOICE among things the rules already allow — a verb
//! ("like" or "enjoy"), a join ("and" or "."), the order handlers are tried
//! in, the order citations are listed in. None of them supplies content.

pub(crate) fn sermo() -> Option<&'static crate::sermo::Model> {
    if std::env::var("LEXI_SPEAKER").is_ok_and(|v| v == "lingua") {
        return None;
    }
    crate::sermo::model()
}

/// "What do you LIKE / ENJOY about rowing?"
pub(super) fn interest_verb(item: &str, name: Option<&str>) -> Option<&'static str> {
    if let Some(m) = sermo() {
        let input = match name {
            Some(n) => format!("I'm {n}. I like {item}."),
            None => format!("I like {item}."),
        };
        return m.prefer(&input, "What do you", &[" enjoy", " like"]).map(|i| ["enjoy", "like"][i]);
    }
    #[cfg(feature = "lingua")]
    if let Some(m) = crate::lingua::model() {
        return m.interest_verb(name.is_some());
    }
    None
}

/// "Did you and Ada ENJOY / LIKE rowing?"
pub(super) fn shared_activity_verb(person: &str, activity: &str) -> Option<&'static str> {
    if let Some(m) = sermo() {
        let input = format!("I went {activity} with {person}.");
        return m
            .prefer(&input, &format!("Did you and {person}"), &[" enjoy", " like"])
            .map(|i| ["enjoy", "like"][i]);
    }
    #[cfg(feature = "lingua")]
    if let Some(m) = crate::lingua::model() {
        return m.shared_activity_verb();
    }
    None
}

/// The question that answers a dislike.
pub(super) fn alternative_question(item: &str) -> Option<&'static str> {
    const OPTIONS: [&str; 2] = ["What would you rather do?", "What do you prefer?"];
    if let Some(m) = sermo() {
        return m.prefer(&format!("I dislike {item}."), "What", &[" would you rather do?", " do you prefer?"]).map(|i| OPTIONS[i]);
    }
    #[cfg(feature = "lingua")]
    if let Some(m) = crate::lingua::model() {
        return m.alternative_question();
    }
    None
}

/// How a second fact joins the first: "and" (one sentence) or "." (two).
pub(crate) fn fact_join() -> Option<&'static str> {
    if let Some(m) = sermo() {
        return m.prefer("What is it?", "It is a hobby", &[", and", "."]).map(|i| ["and", "."][i]);
    }
    #[cfg(feature = "lingua")]
    if let Some(m) = crate::lingua::model() {
        return m.fact_join();
    }
    None
}

/// The order Lexi's handlers try a turn in.
pub(crate) fn engine_order(q: &str) -> Option<[&'static str; 4]> {
    if let Some(m) = sermo() {
        return Some(m.engine_order(q));
    }
    #[cfg(feature = "lingua")]
    if let Some(m) = crate::lingua::model() {
        return Some(m.engine_order(q));
    }
    None
}

/// How strongly a passage sentence supports a question and option; only the
/// order means anything.
pub(crate) fn relevance(question: &str, choice: &str, sentence: &str) -> f32 {
    if let Some(m) = sermo() {
        return m.relevance(question, choice, sentence);
    }
    #[cfg(feature = "lingua")]
    if let Some(m) = crate::lingua::model() {
        return m.relevance(question, choice, sentence);
    }
    0.0
}
