//! Conservative rewrites for indirect questions and agentive passives.
//! Reject modifiers outside the supported frames rather than dropping them.
pub fn direct_question(raw: &str) -> Option<String> {
    let s = raw.trim().trim_end_matches('?').to_lowercase();
    let body = [
        "any idea ",
        "do you happen to know ",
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
    if let Some(clause) = body
        .strip_prefix("whether ")
        .or_else(|| body.strip_prefix("if "))
    {
        let (subject, predicate) = clause.split_once(" is ")?;
        if subject.is_empty()
            || predicate.is_empty()
            || predicate.contains(" is ")
            || clause
                .split_whitespace()
                .any(|w| matches!(w, "or" | "and" | "if" | "unless"))
        {
            return None;
        }
        return Some(format!("is {subject} {predicate}?"));
    }
    // Reported negatives invert the auxiliary and subject, preserving negation.
    for (reported, direct) in [
        ("why i didn't ", "why didn't i "),
        ("why i couldn't ", "why couldn't i "),
        ("why i did not ", "why did i not "),
    ] {
        if let Some(action) = body.strip_prefix(reported) {
            if !action.is_empty() && !action.contains(" and ") {
                return Some(format!("{direct}{action}?"));
            }
        }
    }
    let (wh, tail) = body.split_once(' ')?;
    if !matches!(wh, "where" | "who" | "when" | "what" | "how" | "which") {
        return None;
    }
    // `am` too: "do you know who I am" is "who am I", not "who I am".
    for aux in ["am", "is", "are", "was", "were"] {
        if let Some(subject) = tail.strip_suffix(&format!(" {aux}")) {
            // A wh-PHRASE moves as a unit: "what time it is" -> "what time is
            // it" (not "what is time it"), "how old he is", "how many apples
            // there are". The word after the wh-word joins it unless it opens
            // the subject itself (a determiner or a pronoun: "what the date
            // is", "what it is").
            let opens_subject = |w: &str| {
                matches!(w,
                    "the" | "a" | "an" | "my" | "your" | "his" | "her" | "its" | "our" | "their"
                    | "this" | "that" | "these" | "those" | "some" | "i" | "you" | "he" | "she"
                    | "it" | "we" | "they" | "there")
            };
            let words: Vec<&str> = subject.split_whitespace().collect();
            if matches!(wh, "what" | "which" | "whose" | "how") && words.len() >= 2 && !opens_subject(words[0]) {
                // "how many/much" carries one more word: "how many apples".
                let take = if wh == "how" && matches!(words[0], "many" | "much") && words.len() >= 3 { 2 } else { 1 };
                let phrase = words[..take].join(" ");
                let rest = words[take..].join(" ");
                return Some(format!("{wh} {phrase} {aux} {rest}?"));
            }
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
            "placed" | "put" | "left" | "moved" | "carried" => {
                let (prep, place) = rest.split_once(" the ")?;
                if !(matches!(prep, "on" | "in" | "under" | "inside" | "at")
                    || (prep == "to" && matches!(verb, "moved" | "carried")))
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

    /// Found talking to Lexi: "Do you know who I am?" became "who i am?",
    /// which no frame reads, and was answered from the last statement ("My
    /// name.") instead of from memory.
    #[test]
    fn first_person_copula_is_inverted() {
        assert_eq!(
            direct_question("Do you know who I am?").as_deref(),
            Some("who am i?")
        );
        assert_eq!(
            direct_question("Do you know where we are?").as_deref(),
            Some("where are we?")
        );
    }

    /// A wh-PHRASE moves as one unit. "Do you know what time it is?" became
    /// "what is time it?" and no time question could match it.
    #[test]
    fn a_wh_phrase_moves_whole() {
        for (embedded, direct) in [
            ("Do you know what time it is?", "what time is it?"),
            ("Can you tell me what day it is?", "what day is it?"),
            ("Do you know how old he is?", "how old is he?"),
            ("Do you know how many apples there are?", "how many apples are there?"),
            // Controls: the subject opens on a determiner or pronoun.
            ("Do you know what the date is?", "what is the date?"),
            ("Do you know what my name is?", "what is my name?"),
            ("Do you know what it is?", "what is it?"),
        ] {
            assert_eq!(direct_question(embedded).as_deref(), Some(direct), "{embedded}");
        }
    }
}

/// Return independent copular premises and the result. Ellipsis is limited
/// to a shared subject with a single predicate word, never a disjunction.
pub fn conditional(s: &str) -> Option<(Vec<String>, &str)> {
    let (left, right) = if let Some(rule) = s
        .strip_prefix("if ")
        .or_else(|| s.strip_prefix("whenever "))
    {
        rule.split_once(", then ")
            .or_else(|| rule.split_once(" then "))
            .or_else(|| rule.split_once(", "))?
    } else {
        let (result, condition) = s
            .split_once(" provided that ")
            .or_else(|| s.split_once(" if "))?;
        (condition, result)
    };
    let mut subject = None;
    let mut premises = Vec::new();
    for part in left.split(" and ") {
        if let Some((who, _)) = part.split_once(" is ") {
            subject = Some(who);
            premises.push(part.to_owned());
        } else {
            let predicate = part.strip_prefix("is ").unwrap_or(part);
            let word = predicate.strip_prefix("not ").unwrap_or(predicate);
            if word.is_empty() || !word.chars().all(char::is_alphabetic) {
                return None;
            }
            premises.push(format!("{} is {predicate}", subject?));
        }
    }
    Some((premises, right))
}

/// Keep the idiom interpretation confined to a person's state.
pub fn state_phrase(phrase: &str) -> &str {
    match phrase {
        "under the weather" => "ill",
        "on cloud nine" => "very happy",
        "in high spirits" => "cheerful",
        _ => phrase,
    }
}

#[test]
fn coordinated_condition_and_indirect_question() {
    let (needs, result) = conditional("mia is glad if ben is ready and not tired").unwrap();
    assert_eq!(needs, ["ben is ready", "ben is not tired"]);
    assert_eq!(result, "mia is glad");
    assert!(conditional("if ben is ready and jo might leave, mia is glad").is_none());
    assert_eq!(
        direct_question("Could you tell me whether Mia is glad?").as_deref(),
        Some("is mia glad?")
    );
    assert!(direct_question("Do you know if Mia is glad or Ben is sad?").is_none());
}

/// Normalize two completed actions in chronological order. The host still
/// validates both actions transactionally before accepting a scene.
pub fn ordered_actions(raw: &str) -> Option<String> {
    let text = raw.trim().trim_end_matches(['.', '!']);
    if text.len() > 512 || text.contains(['?', '.', ';', '"']) {
        return None;
    }
    let (reverse, first, second) = if let Some((reverse, rest)) = text
        .strip_prefix("After ")
        .map(|s| (false, s))
        .or_else(|| text.strip_prefix("Before ").map(|s| (true, s))) {
        let (first, second) = rest.split_once(", ")?;
        (reverse, first, second)
    } else {
        // Resolve pronouns in mention order before reordering the events.
        let (reverse, (first, second)) = text.split_once(" after ").map(|pair| (true, pair))
            .or_else(|| text.split_once(" before ").map(|pair| (false, pair)))?;
        (reverse, first, second)
    };
    let normalize = |clause: &str| {
        active_voice(clause)
            .unwrap_or_else(|| clause.to_owned())
            .trim_end_matches('.')
            .to_owned()
    };
    let first = normalize(first);
    let mut second = normalize(second);
    let (subject, action) = second.split_once(' ')?;
    if matches!(subject, "he" | "she" | "they") {
        use crate::lexicon::gender::{Gender, gender_of};
        let names: Vec<_> = first
            .split_whitespace()
            .filter(|w| w.starts_with(char::is_uppercase))
            .collect();
        let actor = match names.as_slice() {
            [name] => *name,
            [a, b] if subject != "they" && gender_of(a)? != gender_of(b)? => {
                let gender = if subject == "he" {
                    Gender::Male
                } else {
                    Gender::Female
                };
                if gender_of(a)? == gender { *a } else { *b }
            }
            _ => return None,
        };
        second = format!("{actor} {action}");
    }
    if reverse {
        Some(format!("{second}. {first}."))
    } else {
        Some(format!("{first}. {second}."))
    }
}

/// Bare "or" permits both alternatives. Only an explicit exclusion
/// licenses the reverse inference from one true alternative.
pub fn alternatives(s: &str) -> Option<(&str, String, bool)> {
    let body = s.strip_prefix("either ")?;
    let exclusive = body.ends_with(", but not both");
    let body = body.strip_suffix(", but not both").unwrap_or(body);
    let (left, right) = body.split_once(" or ")?;
    if right.contains(" or ") || right.is_empty() {
        return None;
    }
    let (subject, _) = left.split_once(" is ")?;
    let right = if right.contains(" is ") {
        right.to_owned()
    } else {
        format!(
            "{subject} is {}",
            right.strip_prefix("is ").unwrap_or(right)
        )
    };
    Some((left, right, exclusive))
}

#[test]
fn ordered_and_alternative_clauses() {
    assert_eq!(
        ordered_actions("Before Maya carried the bag to the park, she put the key in the bag.")
            .unwrap(),
        "Maya put the key in the bag. Maya carried the bag to the park."
    );
    assert!(ordered_actions("After Sam gave Alex the bag, they left.").is_none());
    assert_eq!(
        alternatives("either lina is calm or happy, but not both").unwrap(),
        ("lina is calm", "lina is happy".into(), true)
    );
    assert!(alternatives("either lina is calm or happy or tired").is_none());
}

/// Move an introductory reason behind its main clause. The caller must
/// validate the resulting assertion before using it as a fact.
pub fn trailing_reason(raw: &str) -> Option<String> {
    let text = raw.trim().trim_end_matches(['.', '!']);
    let body = text.strip_prefix("Because ").or_else(|| text.strip_prefix("because "))?;
    let (cause, main) = body.split_once(", ")?;
    if cause.trim().is_empty() || main.is_empty() || main.contains(',') || body.contains(['?', ';', '.', '!'])
        || body.contains(" because ") {
        return None;
    }
    Some(format!("{main} because {cause}"))
}

/// Split a recipient-relative clause or a new sentence repeating that
/// recipient. Keep the original name for the semantic reader.
pub fn recipient_clause(text: &str) -> Option<(&str, &str)> {
    if let Some(pair) = text.split_once(", who ") {
        return Some(pair);
    }
    let (transfer, next) = text.split_once(". ")?;
    let recipient = transfer.split_whitespace().last()?;
    let (subject, action) = next.split_once(' ')?;
    (subject == recipient).then_some((transfer, action))
}

/// Informal count questions can omit the unit in a single-collection story.
pub fn count_focus<'a>(q: &'a str, unit: &str) -> Option<&'a str> {
    let body = q.strip_prefix("how many ")?;
    if body.starts_with("does ") || body.starts_with("has ") || body.starts_with("do ")
        || matches!(body, "are left" | "remain" | "are left in total") {
        return Some(body);
    }
    let (noun, tail) = body.split_once(' ')?;
    noun.eq_ignore_ascii_case(unit).then_some(tail)
}

pub fn transport_verb(verb: &str) -> bool {
    matches!(verb, "carried" | "took" | "brought" | "transported")
}

/// Identify the main event without treating a simultaneous activity as
/// evidence that someone witnessed (or missed) it.
pub fn movement_clause<'a>(line: &'a str, previous: Option<&'a str>) -> Option<(&'a str, &'a str, &'static str, &'a str)> {
    use crate::lexicon::gender::{Gender, gender_of};
    let main = if let Some(rest) = line.strip_prefix("While ") {
        let (background, main) = rest.split_once(", ")?;
        if background.is_empty() || main.contains(',') {return None;}
        main
    } else {
        line.strip_prefix("Then ").unwrap_or(line)
    };
    let (subject, action) = main.split_once(' ')?;
    let actor = match subject {
        "He" if gender_of(previous?) == Some(Gender::Male) => previous?,
        "She" if gender_of(previous?) == Some(Gender::Female) => previous?,
        "He" | "She" | "They" | "It" => return None,
        name => name,
    };
    let (verb, rest) = action.split_once(' ')?;
    let insert = matches!(verb, "slipped" | "tucked" | "packed" | "inserted");
    if !insert && !transport_verb(verb) && !matches!(verb, "placed" | "put" | "hid" | "moved" | "relocated" | "slid") {
        return None;
    }
    for (sep,relation) in [(" into ","in"),(" in ","in"),(" onto ","on"),(" on ","on"),(" to ","at")] {
        if let Some((object,target))=rest.split_once(sep) {
            if insert && relation != "in" { return None; }
            return Some((actor,object,relation,target));
        }
    }
    None
}

/// Independent event clauses, in dependency order. A reason stays
/// attached to its nearest clause. The caller validates each assertion.
#[derive(Debug)]
pub struct EventClause {
    pub text: String,
    pub reason: Option<String>,
    pub relative: bool,
}

pub fn event_clauses(sentence: &str) -> Option<Vec<EventClause>> {
    let sentence = sentence.trim().trim_end_matches('.');
    if sentence.contains(['?', '!', ';'])
        || sentence.split_whitespace().any(|w| {
            matches!(
                w.to_ascii_lowercase().as_str(),
                "not"
                    | "never"
                    | "if"
                    | "might"
                    | "maybe"
                    | "almost"
                    | "or"
                    | "perhaps"
                    | "possibly"
                    | "didn't"
            )
        })
    {
        return None;
    }
    // In a passive main clause the head noun supplies the missing
    // object of the relative. Leave any time adjunct inside that clause.
    if let Some((head, delivery)) = sentence.split_once(" was given to ") {
        let head = head.strip_prefix("The ").or_else(|| head.strip_prefix("the "))?;
        let (object, relative) = head.split_once(" that ").or_else(|| head.split_once(" which "))?;
        let (recipient, sender) = delivery.split_once(" by ")?;
        let (subject, action) = relative.split_once(' ')?;
        let action = action.strip_prefix("had ").unwrap_or(action);
        let (verb, adjunct) = action.split_once(' ').unwrap_or((action, ""));
        return Some(vec![
            EventClause {
                text: format!("{subject} {verb} the {object} {adjunct}").trim_end().into(),
                reason: None,
                relative: true,
            },
            EventClause {
                text: format!("{sender} gave {recipient} the {object}"),
                reason: None,
                relative: false,
            },
        ]);
    }
    let mut events = Vec::new();
    for part in sentence.split(" and then ").flat_map(|s| s.split(" and ")) {
        let (body, reason) = match part.split_once(" because ") {
            Some((body, r)) if !r.is_empty() && !r.contains(" because ") => {
                (body, Some(r.to_string()))
            }
            Some(_) => return None,
            None => (part, None),
        };
        let body = body.trim_end_matches(',');
        if let Some((main, relative)) = body
            .split_once(" that ")
            .or_else(|| body.split_once(" which "))
        {
            let (_, object) = main.rsplit_once(" the ")?;
            let (relative, main) = if let Some((clause, target)) = relative.rsplit_once(" to ") {
                (clause, format!("{main} to {target}"))
            } else {
                (relative, main.to_string())
            };
            let (actor, verb) = relative.rsplit_once(' ')?;
            let actor = actor.strip_suffix(" had").unwrap_or(actor);
            if object.is_empty()
                || actor.is_empty()
                || body.contains(" which ") && body.contains(" that ")
            {
                return None;
            }
            events.push(EventClause {
                text: format!("{actor} {verb} the {object}"),
                reason,
                relative: true,
            });
            events.push(EventClause {
                text: main.into(),
                reason: None,
                relative: false,
            });
        } else {
            events.push(EventClause {
                text: body.into(),
                reason,
                relative: false,
            });
        }
        if events.len() > 16 {
            return None;
        }
    }
    Some(events)
}

/// A first-person intention interrupted by another event. Keep the contrast
/// distinct from an explicit reason, and never assume the plan was cancelled.
pub fn interrupted_plan(line: &str) -> Option<(&str, &str, bool)> {
    let (action, event, explicit) = if let Some(rest) = line.strip_prefix("because ") {
        let (reason, action) = rest.split_once(", i couldn't ")?;
        (action, reason, true)
    } else if let Some(rest) = ["i couldn't ", "i didn't ", "i could not ", "i did not "]
        .iter()
        .find_map(|p| line.strip_prefix(p))
    {
        let (action, reason) = rest.split_once(" because ")?;
        (action, reason, true)
    } else {
        let rest = [
            "i was going to ",
            "i planned to ",
            "i had planned to ",
            "i wanted to ",
            "i was hoping to ",
            "i intended to ",
            "i was about to ",
        ]
        .iter()
        .find_map(|p| line.strip_prefix(p))?;
        let (action, event) = rest.split_once(" but ")?;
        (action.trim_end_matches(','), event, false)
    };
    let simple = |part: &str| {
        !part.is_empty()
            && part.len() <= 96
            && part
                .chars()
                .all(|c| c.is_alphabetic() || matches!(c, ' ' | '\'' | '-'))
            && !part
                .split_whitespace()
                .any(|w| matches!(w, "if" | "unless" | "maybe" | "perhaps" | "or"))
    };
    (simple(action) && simple(event) && !action.starts_with("not "))
        .then_some((action, event, explicit))
}

/// Normalize equivalent activity descriptions without dropping destinations.
pub fn activity_phrase(action: &str) -> &str {
    match action {
        "ride my bike" | "ride a bike" | "ride my bicycle" | "go biking" | "cycle" | "bike" | "cycling" | "biking" => {
            "go cycling"
        }
        "take a walk" | "go for a walk" | "walking" => "walk",
        "go for a run" | "running" => "go running",
        "go for a swim" | "swimming" => "go swimming",
        "go for a hike" | "hiking" => "go hiking",
        _ => action,
    }
}
