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
        if let Some(movements) = super::Events::movements(raw) {
            return Some(Passage {
                movements: Some(movements),
                reader: None,
                world: None,
                logic: None,
                prose: None,
                quantities: None,
            });
        }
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
    let words: Vec<_> = statement.split_whitespace().collect();
    let [
        "i",
        "have",
        n,
        containers,
        "with",
        each,
        item,
        "in",
        "each",
        container,
    ] = words.as_slice()
    else {
        return None;
    };
    if v.lexicon.singular_of(containers) != *container || question != format!("{item} do i have") {
        return None;
    }
    let n = quantities::number(n)?;
    let each = quantities::number(each)?;
    if n < 0 || each < 0 {
        return None;
    }
    let total = n.checked_mul(each)?;
    Some((
        format!("{total} {item}."),
        format!("{n} × {each} = {total}."),
    ))
}
