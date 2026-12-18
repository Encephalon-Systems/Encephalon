//! Follow a single collection. Never infer the recipients' prior balances.
use lexicon_grammaticae::{
    lexicon::gender::{Gender, gender_of},
    rephrase::recipient_clause,
};
use lexicon_semantica::{Portion, named, number};

pub(in crate::answer) fn answer(raw: &str, q: &str) -> Option<(String, String)> {
    let raw = raw.trim().trim_end_matches('.');
    let (setup, rest) = raw.split_once(". ")?;
    let (owner, holding) = setup
        .split_once(" had ")
        .or_else(|| setup.split_once(" started with "))?;
    let (count, unit) = holding.split_once(' ')?;
    let total = number(count).filter(|n| *n > 0)?;
    if !named(owner) || unit.is_empty() || !unit.chars().all(char::is_alphabetic) {
        return None;
    }
    let (transfer, clause) = recipient_clause(rest)?;
    let (subject, action) = transfer
        .split_once(" gave ")
        .or_else(|| transfer.split_once(" handed "))?;
    if subject != owner
        && !matches!(
            (subject, gender_of(&owner.to_lowercase())),
            ("She", Some(Gender::Female)) | ("He", Some(Gender::Male)) | ("They", _)
        )
    {
        return None;
    }
    let (amount, recipient) = action.split_once(" to ")?;
    let portion = Portion::parse(amount.strip_suffix(&format!(" {unit}")).unwrap_or(amount))?;
    let (consumption, sharing) = clause
        .split_once(" and then ")
        .or_else(|| clause.split_once(" and "))?;
    let (verb, consumed) = consumption.split_once(' ')?;
    if !matches!(verb, "ate" | "used" | "spent") {
        return None;
    }
    let used = number(
        consumed
            .strip_suffix(&format!(" {unit}"))
            .unwrap_or(consumed),
    )
    .filter(|n| *n >= 0)?;
    let (split, partner) = sharing.split_once(" with ")?;
    let (verb2, remainder) = split.split_once(' ')?;
    if !matches!(verb2, "shared" | "split" | "divided")
        || !matches!(
            remainder,
            "the rest equally"
                | "the remainder equally"
                | "what was left equally"
                | "the rest evenly"
                | "the remainder evenly"
        )
    {
        return None;
    }
    if !named(recipient)
        || !named(partner)
        || owner.eq_ignore_ascii_case(recipient)
        || owner.eq_ignore_ascii_case(partner)
        || recipient.eq_ignore_ascii_case(partner)
    {
        return None;
    }
    let ask = lexicon_grammaticae::rephrase::count_focus(q, unit)?;
    let (count, divisor) = match portion {
        Portion::Count(n) => (Some(n), 1),
        Portion::UnitFraction(d) => (None, d),
    };
    let Some(d) = lexicon_logos::distribute(total, count, divisor, used, 2) else {
        return Some((
            "Those amounts don't work for whole items.".into(),
            "The transfer must be available and the remaining items must divide evenly.".into(),
        ));
    };

    let proof = format!(
        "{owner} gave {} to {recipient} and kept {}. {recipient} {verb} {used}. ({} - {used}) / 2 = {} each for {recipient} and {partner}.",
        d.transferred, d.retained, d.transferred, d.each
    );
    let reply = match ask {
        "does everyone have" | "does each person have" | "do they each have" => format!(
            "{owner} has {}, {recipient} has {}, and {partner} has {}. {} {unit} remain.",
            d.retained, d.each, d.each, d.remaining
        ),
        "remain" | "are left" | "are left in total" => format!("{}.", d.remaining),
        _ => {
            let who = ask
                .strip_prefix("does ")
                .and_then(|s| s.strip_suffix(" have"))
                .or_else(|| ask.strip_prefix("has ")?.strip_suffix(" got"))
                .or_else(|| {
                    ask.strip_suffix("'s got")
                        .or_else(|| ask.strip_suffix("’s got"))
                })?;
            if who.eq_ignore_ascii_case(owner) {
                format!("{}.", d.retained)
            } else if who.eq_ignore_ascii_case(recipient) || who.eq_ignore_ascii_case(partner) {
                format!("{}.", d.each)
            } else {
                return None;
            }
        }
    };
    Some((reply, proof))
}
