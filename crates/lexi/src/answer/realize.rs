//! Realise clauses from a subject, verb, complement and level of certainty.
#[derive(Clone, Copy)]
pub(super) enum Mode {
    Present,
    Past,
    Probable,
    Possible,
    Prediction,
    Negative,
}
pub(super) fn clause(subject: &str, verb: &str, object: &str, mode: Mode) -> String {
    use Mode::*;
    let plural = matches!(subject.to_lowercase().as_str(), "they" | "you" | "we")
        || subject.contains(" and ");
    let past = || match verb {
        "eat" => "ate".into(),
        "drink" => "drank".into(),
        "go" => "went".into(),
        "take" => "took".into(),
        "put" => "put".into(),
        "leave" => "left".into(),
        "be" => if plural { "were" } else { "was" }.into(),
        v if v.ends_with('e') => format!("{v}d"),
        v => format!("{v}ed"),
    };
    let predicate = match mode {
        Present if verb == "be" => if plural {
            "are"
        } else if subject == "I" {
            "am"
        } else {
            "is"
        }
        .into(),
        Present if plural || subject == "I" => verb.into(),
        Present if verb == "have" => "has".into(),
        Present
            if verb.ends_with(['s', 'x', 'o']) || verb.ends_with("sh") || verb.ends_with("ch") =>
        {
            format!("{verb}es")
        }
        Present => format!("{verb}s"),
        Past => past(),
        Probable => format!("probably {}", past()),
        Possible => format!(
            "might have {}",
            match verb {
                "eat" => "eaten".into(),
                "drink" => "drunk".into(),
                "take" => "taken".into(),
                "go" => "gone".into(),
                _ => past(),
            }
        ),
        Prediction => format!("will probably {verb}"),
        Negative => format!(
            "{} not {verb}",
            if plural || subject == "I" {
                "do"
            } else {
                "does"
            }
        ),
    };
    let mut chars = subject.chars();
    let first = chars
        .next()
        .map(|c| c.to_uppercase().to_string())
        .unwrap_or_default();
    format!(
        "{}.",
        format!("{first}{} {predicate} {object}", chars.as_str()).trim_end()
    )
}
