//! Add shares of a common measure using exact arithmetic.
pub(super) fn total(statement: &str, question: &str) -> Option<(String, String)> {
    let (requested, action) = question.split_once(" did they ")?;
    let verb = match action {
        "use altogether" | "use in total" | "use together" => "used",
        "eat altogether" | "eat in total" | "eat together" => "ate",
        "drink altogether" | "drink in total" | "drink together" => "drank",
        _ => return None,
    };
    let mut scale = None;
    let mut shares = Vec::new();
    for line in statement.split(". ") {
        if let Some(definition) = line.strip_prefix("there are ") {
            let (measure, whole) = definition.split_once(" in ")?;
            let (amount, unit) = measure.split_once(' ')?;
            let amount = amount.parse::<u64>().ok()?;
            if scale.is_some() || amount == 0 {
                return None;
            }
            scale = Some((amount, unit, whole));
        } else if let Some((actor, part)) = line.split_once(&format!(" {verb} ")) {
            if actor.is_empty()
                || actor.split_whitespace().count() > 3
                || actor
                    .split_whitespace()
                    .any(|w| matches!(w, "never" | "not" | "if" | "almost" | "only"))
            {
                return None;
            }
            let (fraction, whole) = part.split_once(" of ")?;
            let (n, d) = fraction.split_once('/')?;
            let (n, d) = (n.parse::<u64>().ok()?, d.parse::<u64>().ok()?);
            if d == 0 || n > d {
                return None;
            }
            shares.push((n, d, whole));
        } else if !shares.is_empty() || line.contains(char::is_numeric) || line.contains(verb) {
            return None;
        }
    }
    let (amount, unit, whole) = scale?;
    if shares.len() < 2
        || !(requested == unit
            || whole
                .split_once(" of ")
                .is_some_and(|(_, material)| requested == format!("{unit} of {material}")))
    {
        return None;
    }
    let (mut numerator, mut denominator) = (0u64, 1u64);
    let mut terms = Vec::new();
    for (n, d, item) in shares {
        if item != whole {
            return None;
        }
        numerator = numerator
            .checked_mul(d)?
            .checked_add(n.checked_mul(denominator)?)?;
        denominator = denominator.checked_mul(d)?;
        terms.push(format!("{n}/{d}"));
    }
    let product = numerator.checked_mul(amount)?;
    if product % denominator != 0 {
        return None;
    }
    let answer = product / denominator;
    Some((
        answer.to_string(),
        format!("({}) × {amount} = {answer} {unit}.", terms.join(" + ")),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rejects_incompatible_or_inexact_measures() {
        let q = "slices did they eat together";
        let s = "alex ate 1/4 of a loaf. sam ate 1/2 of a loaf. there are 12 slices in a loaf";
        assert_eq!(total(s, q).unwrap().0, "9");
        for bad in [
            s.replace("1/4", "1/0"),
            s.replace("12", "13"),
            s.replacen("loaf", "cake", 1),
            s.replace("12", &u64::MAX.to_string()),
            s.replace("sam ate", "sam never ate"),
        ] {
            assert!(total(&bad, q).is_none());
        }
        assert!(total(s, "grams did they eat together").is_none());
    }
}
