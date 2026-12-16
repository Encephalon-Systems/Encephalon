//! Conservative rewrites for indirect questions and agentive passives.
//! Reject modifiers outside the supported frames rather than dropping them.
pub fn direct_question(raw: &str) -> Option<String> {
    let s = raw.trim().trim_end_matches('?').to_lowercase();
    let body = [
        "can you tell me ",
        "could you tell me ",
        "would you tell me ",
        "do you know ",
        "i wonder ",
        "please tell me ",
    ]
    .iter()
    .find_map(|p| s.strip_prefix(p))?;
    if body.contains(['.', '?', '!']) {
        return None;
    }
    let (wh, tail) = body.split_once(' ')?;
    if !matches!(wh, "where" | "who" | "when" | "what" | "how" | "which") {
        return None;
    }
    for aux in ["is", "are", "was", "were"] {
        if let Some(subject) = tail.strip_suffix(&format!(" {aux}")) {
            return Some(format!("{wh} {aux} {subject}?"));
        }
    }
    if wh == "what" {
        for (finite, base) in [
            ("measures", "measure"),
            ("eats", "eat"),
            ("studies", "study"),
        ] {
            if let Some(subject) = tail.strip_suffix(&format!(" {finite}")) {
                return Some(format!("what does {subject} {base}?"));
            }
        }
    }
    Some(format!("{body}?"))
}

pub fn active_voice(raw: &str) -> Option<String> {
    let text = raw.trim().trim_end_matches(['.', '!']);
    if text.len() > 256 || text.contains(['?', '.', ',']) {
        return None;
    }
    let (action, agent) = text.rsplit_once(" by ")?;
    let proper = |n: &str| {
        n.starts_with(char::is_uppercase)
            && n.chars().all(char::is_alphabetic)
            && !matches!(n, "He" | "She" | "They" | "You" | "It" | "We" | "I")
    };
    if !proper(agent) {
        return None;
    }
    let (object, action) = action.split_once(" was ")?;
    let (article, noun) = object.split_once(' ')?;
    if !matches!(article.to_ascii_lowercase().as_str(), "a" | "an" | "the")
        || !noun.chars().all(char::is_alphabetic)
    {
        return None;
    }
    let (verb, rest) = action.split_once(' ')?;
    let verb =
        match verb {
            "given" | "handed" | "passed" if proper(rest.strip_prefix("to ")?) => {
                if verb == "given" { "gave" } else { verb }
            }
            "placed" | "put" | "left" => {
                let (prep, place) = rest.split_once(" the ")?;
                if !matches!(prep, "on" | "in" | "under" | "inside" | "at")
                    || !place.chars().all(char::is_alphabetic)
                {
                    return None;
                }
                verb
            }
            _ => return None,
        };
    Some(format!("{agent} {verb} the {noun} {rest}."))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn preserve_roles() {
        assert_eq!(
            active_voice("The scarf was handed to Max by Bea.").as_deref(),
            Some("Bea handed the scarf to Max.")
        );
        assert!(active_voice("The scarf was not handed to Max by Bea.").is_none());
        assert!(active_voice("Was the scarf handed to Max by Bea?").is_none());
        assert_eq!(
            direct_question("Do you know where the scarf is?").as_deref(),
            Some("where is the scarf?")
        );
    }
}
