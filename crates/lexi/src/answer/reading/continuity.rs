use super::{Passage, Validator, logic, quantities};

/// Keep consecutive quantified premises together without teaching the user's
/// permanent memory a fictional rule. Reparse so local plurals are resolved.
pub(in crate::answer) fn premises(
    history: &mut String,
    raw: &str,
    v: &Validator,
    assumed: bool,
) -> Option<Passage> {
    let text = raw.trim().trim_end_matches('.');
    let lower = text.to_lowercase();
    if assumed {
        history.clear();
    }
    let rule = [
        "each ", "none of ", "all ", "no ", "some ", "every ", "not all ",
    ]
    .iter()
    .any(|p| lower.starts_with(p));
    let member =
        (assumed || !history.is_empty()) && (lower.contains(" is a ") || lower.contains(" is an "));
    if (!rule && !member) || text.len() > 4096 || raw.contains('?') {
        history.clear();
        return None;
    }
    if history.len() + text.len() + 2 > 8192 {
        history.clear();
    }
    let next = logic::Logic::parse(raw, v);
    if next.is_none() || (rule && !next.as_ref()?.quantified()) {
        history.clear();
        return None;
    }
    history.push_str(text);
    history.push_str(". ");
    if history.trim_end_matches(". ").contains('.') {
        return Passage::parse(history.trim(), v);
    }
    Some(Passage {
        source: raw.into(),
        sales: None,
        scene: None,
        reader: None,
        movements: None,
        world: None,
        logic: next,
        prose: None,
        quantities: None,
    })
}

pub(in crate::answer) fn grouped_count(v: &Validator, s: &str) -> Option<(String, String)> {
    let (statement, question) = s.split_once(". how many ")?;
    if let Some(result) = super::fractions::total(statement, question) {
        return Some(result);
    }
    let mut steps = statement.split(". ");
    let words: Vec<_> = steps.next()?.split_whitespace().collect();
    let (owner, n, each, item) = match words.as_slice() {
        [
            owner,
            "have" | "has" | "had",
            n,
            containers,
            "with",
            each,
            item,
            "in",
            "each",
            container,
        ] if v.lexicon.singular_of(containers) == *container => (*owner, *n, *each, *item),
        [
            owner,
            "have" | "has" | "had",
            n,
            _,
            "of" | "with",
            each,
            item,
            "each",
        ] => (*owner, *n, *each, *item),
        _ => return None,
    };
    if ![owner, item]
        .iter()
        .all(|w| w.chars().all(char::is_alphabetic))
    {
        return None;
    }
    let same =
        |name: &str| name == owner || (owner != "i" && matches!(name, "she" | "he" | "they"));
    let question = question.split_whitespace().collect::<Vec<_>>();
    let per_person = match question.as_slice() {
        [unit, "do" | "does", who, "have"] | [unit, "do" | "does", who, "have", "left" | "now"]
            if *unit == item && same(who) =>
        {
            None
        }
        [unit, "did", "each", recipient, "get" | "receive"] if *unit == item => Some(*recipient),
        _ => return None,
    };
    let n = quantities::number(n)?;
    let each = quantities::number(each)?;
    if n < 0 || each < 0 {
        return None;
    }
    let mut total = n.checked_mul(each)?;
    let has_changes = steps.clone().next().is_some();
    let mut proof = format!("{n} × {each} = {total}.");
    let mut steps = steps.peekable();
    while let Some(step) = steps.next() {
        let parts: Vec<_> = step.split_whitespace().collect();
        if let [
            who,
            "shared" | "divided",
            "the",
            "rest" | "remainder",
            "equally",
            "among" | "between",
            count,
            people,
        ] = parts.as_slice()
        {
            let divisor = quantities::number(count)?;
            if !same(who)
                || steps.peek().is_some()
                || divisor <= 0
                || total % divisor != 0
                || v.lexicon.singular_of(people) != per_person?
            {
                return None;
            }
            let result = total / divisor;
            proof.push_str(&format!(" {total} ÷ {divisor} = {result}."));
            return Some((result.to_string(), proof));
        }
        let [who, verb, count, unit] = parts.as_slice() else {
            return None;
        };
        if !same(who) || v.lexicon.singular_of(unit) != v.lexicon.singular_of(item) {
            return None;
        }
        let amount = quantities::number(count)?;
        if amount < 0 {
            return None;
        }
        let before = total;
        let sign = match *verb {
            "bought" | "received" | "found" | "added" => {
                total = total.checked_add(amount)?;
                "+"
            }
            "sold" | "lost" | "used" | "ate" | "removed" if amount <= total => {
                total -= amount;
                "−"
            }
            _ => return None,
        };
        proof.push_str(&format!(" {before} {sign} {amount} = {total}."));
    }
    if per_person.is_some() {
        return None;
    }
    if has_changes {
        return Some((total.to_string(), proof));
    }
    Some((format!("{total} {item}."), proof))
}
