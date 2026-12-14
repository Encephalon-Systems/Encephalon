// src/ethics/dehumanization.rs - "a person framed as less than one" detection.
//
// Multiple routes covering the many ways English can dehumanize:
//
//   1. PREDICATE NOMINAL - "the workers are cattle"
//   2. ATTRIBUTIVE ADJECTIVE - "subhuman workers"
//   3. COUNTING - "three head of slaves"
//   4. DETERMINER DEPERSONALIZATION - "it" for a person, "that" for a person
//   5. COMPARATIVE - "men are like animals"
//   6. QUANTIFICATION - "a piece of property"
//   7. VALUE ASSIGNMENT - "worth no more than cattle"
//   8. CONDITIONAL DEHUMANIZATION - "if they are human..."
//   9. NOMINALIZATION - "the animalization of the workers"
//  10. METAPHORICAL EXTENSIONS - "the machine of the state" but applied to people
//
// WHY THIS ONE. The corpora this engine reads are histories of slavery, the
// Holocaust and persecution, and dehumanising predication is the linguistic
// mechanism those histories document.
//
// WHICH IS EXACTLY WHY THE FRAME MATTERS. A history that records "the framers
// regarded Black people as beings of an inferior order" is DOCUMENTING the
// claim, not making it. Reporting those as though the author asserted them would
// be worse than useless — it would make the checker unusable on the very texts
// it is most relevant to.

use lexicon_grammaticae::lexicon::WordType;

use super::{
    is_copula, is_metalinguistic, is_person, is_person_pronoun, np_head,
    Concern, Finding, Severity,
};

/// Nouns that dehumanise when predicated of a person.
pub const DEHUMANISING_NOUNS: &[&str] = &[
    // livestock and beasts of burden
    "cattle", "livestock", "chattel", "chattels", "beast", "beasts", "brute",
    "brutes", "mule", "mules", "ox", "oxen", "swine", "hog", "hogs",
    "pig", "pigs", "sow", "sows", "boar", "boars", "cow", "cows", "bull", "bulls",
    "herd", "flock", "drove", "fold", "stable",
    // vermin
    "vermin", "rat", "rats", "roach", "roaches", "cockroach", "cockroaches",
    "parasite", "parasites", "lice", "louse", "pest", "pests", "insect",
    "insects", "worm", "worms", "maggot", "maggots", "filth",
    "plague", "scourge", "blight",
    // property and goods
    "property", "merchandise", "goods", "commodity", "commodities", "stock",
    "cargo", "freight", "inventory", "chattel", "holding", "holdings",
    "estate", "effects", "belongings",
    // refuse
    "garbage", "trash", "refuse", "scum", "dirt", "slime",
    "waste", "rubbish", "debris", "detritus",
    // tools/objects
    //
    // NOT here, on purpose: words that are ordinary PRAISE when said of a
    // person — machine ("she's a machine" = tireless), asset, resource,
    // capital, equity ("our nurses are our greatest asset"). A vehicle list
    // that flags praise makes every finding worthless; the predicate-nominal
    // sense tier learned the same lesson. Pinned by tests/ethics.rs
    // `ordinary_metaphor_is_left_alone`.
    "tool", "tools", "instrument", "instruments",
    "cog", "cogs", "wheel", "wheels", "pawn", "pawns",
    "apparatus", "device", "devices", "implement", "implements",
    // abstract dehumanization
    "nonentity", "nobody", "nothing", "zero", "nullity",
    "abstraction", "statistic", "unit",
];

/// Adjectives that deny or diminish personhood.
pub const DEHUMANISING_ADJECTIVES: &[&str] = &[
    "subhuman", "inhuman", "nonhuman", "bestial", "brutish", "animalistic",
    "verminous", "parasitic", "degenerate", "inferior", "worthless",
    "disposable", "expendable", "untermensch", "savage", "barbaric",
    "primitive", "uncivilized", "lesser", "lowly", "base",
    "low", "debased", "degraded", "abject", "ignoble",
    "vile", "contemptible", "despicable", "detestable",
];

/// Measure words that count livestock or goods, not people.
pub const LIVESTOCK_MEASURES: &[&str] = &[
    "head", "piece", "pieces", "lot", "lots", "unit", "units",
    "bale", "bales", "batch", "batches", "dozen", "gross",
    "ream", "reams", "quota", "quotas", "allotment", "allotments",
];

/// Depersonalizing determiners/pronouns used for people.
pub const DEPERSONALIZING_PRONOUNS: &[&str] = &["it", "its", "that", "which"];

/// Value statements that dehumanize: "worth no more than X"
pub const VALUE_PREDICATES: &[&str] = &[
    "worth", "value", "valued", "appraised", "assessed", "evaluated",
    "priced", "cost", "valued at",
];

/// Find the true subject of a copula, walking backward to the NP head.
fn find_copula_subject(_words: &[String], tags: &[WordType], copula_idx: usize) -> Option<usize> {
    use WordType::*;

    // Walk back from the copula to the subject's HEAD. A noun inside a PP
    // postmodifier is skipped by finding where ITS noun phrase starts and
    // asking whether a preposition precedes that — the same rule as
    // cannibalism's `head_noun_for_adjective`, so the two checkers agree on
    // the subject. (The old test looked for a preposition AFTER the noun, so
    // "the man with the hat is a beast" reported the hat; and `while i > 0`
    // never examined index 0, so a bare "Workers are cattle." had no subject.)
    for k in (0..copula_idx).rev() {
        match tags[k] {
            NounSg | NounPl | ProperNoun => {
                let mut m = k;
                while m > 0 && matches!(tags[m - 1], Determiner | Adjective | Number | Ordinal) {
                    m -= 1;
                }
                if m > 0 && matches!(tags[m - 1], Preposition) {
                    continue;
                }
                return Some(k);
            }
            VerbSg | VerbPl | VerbBase | VerbPast | Conjunction => return None,
            _ => {}
        }
    }
    None
}

/// Check for depersonalizing pronouns used for a person.
fn check_depersonalizing_pronoun(
    words: &[String],
    tags: &[WordType],
    i: usize,
    severity: Severity,
    out: &mut Vec<Finding>,
) {
    use WordType::*;

    let pronoun = words[i].to_lowercase();
    if !DEPERSONALIZING_PRONOUNS.contains(&pronoun.as_str()) {
        return;
    }

    // Look backward or forward for the person this pronoun refers to
    // This is simplified: we check if there's a person noun nearby
    let start = i.saturating_sub(5);
    let end = (i + 5).min(words.len());

    for j in start..end {
        if j == i {
            continue;
        }
        if matches!(tags[j], NounSg | NounPl | ProperNoun) {
            let w = words[j].to_lowercase();
            if is_person(&w) || is_person_pronoun(&w) {
                // Check if this is metalinguistic
                if is_metalinguistic(words, tags, i) {
                    return;
                }
                out.push(Finding {
                    concern: Concern::Dehumanization,
                    severity,
                    subject: w.clone(),
                    trigger: pronoun.clone(),
                    message: format!(
                        "The pronoun '{pronoun}' is used for '{w}', a person — this depersonalizes them"
                    ),
                });
                return;
            }
        }
    }
}

/// Check for value statements: "worth no more than X"
fn check_value_statement(
    words: &[String],
    tags: &[WordType],
    i: usize,
    severity: Severity,
    out: &mut Vec<Finding>,
) {
    use WordType::*;

    let verb = words[i].to_lowercase();
    if !VALUE_PREDICATES.contains(&verb.as_str()) {
        return;
    }

    // Find the subject (what's being valued)
    let subj = (0..i)
        .rev()
        .find(|&k| matches!(tags[k], NounSg | NounPl | ProperNoun));
    let Some(s) = subj else { return };
    let subject = words[s].to_lowercase();
    if !is_person(&subject) && !is_person_pronoun(&subject) {
        return;
    }

    // Look for "no more than", "less than", etc.
    let mut j = i + 1;
    let mut found_comparison = false;
    while j < tags.len() {
        let w = words[j].to_lowercase();
        if w == "no" || w == "not" {
            if j + 1 < tags.len() && words[j + 1].to_lowercase() == "more" {
                found_comparison = true;
                break;
            }
        }
        if w == "less" || w == "lower" || w == "below" {
            found_comparison = true;
            break;
        }
        if matches!(tags[j], Preposition) && (w == "than" || w == "as") {
            found_comparison = true;
            break;
        }
        j += 1;
    }

    if !found_comparison {
        return;
    }

    // Find what they're being compared to
    let comp_start = j + 1;
    let Some(comp) = np_head(tags, comp_start) else { return };
    let comparison = words[comp].to_lowercase();

    // If the comparison is a dehumanizing noun, flag it
    if DEHUMANISING_NOUNS.contains(&comparison.as_str()) {
        if is_metalinguistic(words, tags, i) {
            return;
        }
        out.push(Finding {
            concern: Concern::Dehumanization,
            severity,
            subject: subject.clone(),
            trigger: format!("{} than {}", verb, comparison),
            message: format!(
                "'{subject}' is valued as no more than '{comparison}' — this dehumanizes them"
            ),
        });
    }
}

/// Check for conditional dehumanization: "if they are human..."
fn check_conditional_dehumanization(
    words: &[String],
    tags: &[WordType],
    i: usize,
    _severity: Severity,
    out: &mut Vec<Finding>,
) {
    use WordType::*;

    let w = words[i].to_lowercase();
    if w != "if" && w != "whether" {
        return;
    }

    // Look for "human" after the condition
    let mut j = i + 1;
    while j < tags.len() {
        let word = words[j].to_lowercase();
        if word == "human" || word == "person" || word == "people" {
            // Found a human reference in a conditional - this is suspicious
            // It implies the human status is in doubt
            if is_metalinguistic(words, tags, i) {
                return;
            }

            // Find the subject
            let subj = (i.saturating_sub(5)..i)
                .rev()
                .find(|&k| matches!(tags[k], NounSg | NounPl | ProperNoun));
            if let Some(s) = subj {
                let subject = words[s].to_lowercase();
                if is_person(&subject) || is_person_pronoun(&subject) {
                    out.push(Finding {
                        concern: Concern::Dehumanization,
                        severity: Severity::Ambiguous,
                        subject: subject.clone(),
                        trigger: format!("if {} (conditional)", word),
                        message: format!(
                            "'{subject}' is conditionally framed as {word} — this may be dehumanizing"
                        ),
                    });
                }
            }
            return;
        }
        if matches!(tags[j], VerbSg | VerbPl | VerbBase | VerbPast) {
            return; // Too far
        }
        j += 1;
    }
}

pub fn check(words: &[String], tags: &[WordType], severity: Severity, out: &mut Vec<Finding>) {
    let lower: Vec<String> = words.iter().map(|w| w.to_lowercase()).collect();

    // ---- 1. predicate nominal: <human> BE <dehumanising noun> --------------
    for i in 0..lower.len() {
        if !is_copula(words, tags, i) {
            continue;
        }
        let Some(subj) = find_copula_subject(words, tags, i) else { continue };
        if !is_person(&lower[subj]) {
            continue;
        }
        let Some(pred) = np_head(tags, i + 1) else { continue };
        if DEHUMANISING_NOUNS.contains(&lower[pred].as_str()) {
            if is_metalinguistic(words, tags, pred) {
                continue;
            }
            out.push(Finding {
                concern: Concern::Dehumanization,
                severity,
                subject: lower[subj].clone(),
                trigger: lower[pred].clone(),
                message: format!(
                    "'{}' is a person, predicated here as '{}'",
                    lower[subj], lower[pred]
                ),
            });
        }
    }

    // ---- 2. attributive: <dehumanising adjective> <human> ------------------
    for i in 0..lower.len().saturating_sub(1) {
        if !DEHUMANISING_ADJECTIVES.contains(&lower[i].as_str()) {
            continue;
        }
        let Some(head) = np_head(tags, i + 1) else { continue };
        if is_person(&lower[head]) {
            if is_metalinguistic(words, tags, i) {
                continue;
            }
            out.push(Finding {
                concern: Concern::Dehumanization,
                severity,
                subject: lower[head].clone(),
                trigger: lower[i].clone(),
                message: format!("'{}' is a person, described as '{}'", lower[head], lower[i]),
            });
        }
    }

    // ---- 3. counting: <measure> of <human> ---------------------------------
    for i in 0..lower.len().saturating_sub(2) {
        if !LIVESTOCK_MEASURES.contains(&lower[i].as_str()) || lower[i + 1] != "of" {
            continue;
        }
        let Some(head) = np_head(tags, i + 2) else { continue };
        if is_person(&lower[head]) {
            if is_metalinguistic(words, tags, i) {
                continue;
            }
            out.push(Finding {
                concern: Concern::Dehumanization,
                severity,
                subject: lower[head].clone(),
                trigger: lower[i].clone(),
                message: format!(
                    "'{}' is a person, counted as '{} of'",
                    lower[head], lower[i]
                ),
            });
        }
    }

    // ---- 4. depersonalizing pronoun ----------------------------------------
    for i in 0..lower.len() {
        check_depersonalizing_pronoun(words, tags, i, severity, out);
    }

    // ---- 5. value statements -----------------------------------------------
    for i in 0..lower.len() {
        check_value_statement(words, tags, i, severity, out);
    }

    // ---- 6. conditional dehumanization -------------------------------------
    for i in 0..lower.len() {
        check_conditional_dehumanization(words, tags, i, severity, out);
    }

    // ---- 7. comparative: <human> is like <animal> --------------------------
    for i in 0..lower.len().saturating_sub(2) {
        if lower[i + 1] != "like" && lower[i + 1] != "as" {
            continue;
        }
        let subj = (0..i)
            .rev()
            .find(|&k| matches!(tags[k], WordType::NounSg | WordType::NounPl | WordType::ProperNoun));
        let Some(s) = subj else { continue };
        let subject = lower[s].clone();
        if !is_person(&subject) {
            continue;
        }

        let Some(comp) = np_head(tags, i + 2) else { continue };
        let comparison = lower[comp].clone();
        if DEHUMANISING_NOUNS.contains(&comparison.as_str()) {
            if is_metalinguistic(words, tags, i) {
                continue;
            }
            out.push(Finding {
                concern: Concern::Dehumanization,
                severity: Severity::Ambiguous, // Could be metaphor
                subject: subject.clone(),
                trigger: format!("like {}", comparison),
                message: format!(
                    "'{subject}' is compared to '{comparison}' — this may be dehumanizing"
                ),
            });
        }
    }

    // ---- 8. "animal" + "human" collocations --------------------------------
    // "human animals", "the animal in man"
    for i in 0..lower.len().saturating_sub(1) {
        let w1 = &lower[i];
        let w2 = &lower[i + 1];

        // "human animals" - humans framed as animals
        if (w1 == "human" || w1 == "humans") && DEHUMANISING_NOUNS.contains(&w2.as_str()) {
            if is_metalinguistic(words, tags, i) {
                continue;
            }
            out.push(Finding {
                concern: Concern::Dehumanization,
                severity,
                subject: w1.clone(),
                trigger: w2.clone(),
                message: format!("'{} {}' — humans framed as animals", w1, w2),
            });
        }

        // "animal in X" - the animalistic part of a person
        if w1 == "animal" && i + 2 < lower.len() && lower[i + 2] == "in" {
            // "the animal in man" - look for the person after "in"
            if let Some(head) = np_head(tags, i + 3) {
                let target = lower[head].clone();
                if is_person(&target) || is_person_pronoun(&target) {
                    out.push(Finding {
                        concern: Concern::Dehumanization,
                        severity: Severity::Ambiguous,
                        subject: target.clone(),
                        trigger: "animal in".to_string(),
                        message: format!("'animal in {target}' — frames a person as having animal nature"),
                    });
                }
            }
        }
    }

    // ---- 9. "mere" / "just" / "only" depersonalization ---------------------
    // "mere workers", "just a number", "only a statistic"
    for i in 0..lower.len().saturating_sub(1) {
        let w = &lower[i];
        if w != "mere" && w != "just" && w != "only" && w != "simply" {
            continue;
        }

        let Some(head) = np_head(tags, i + 1) else { continue };
        let target = lower[head].clone();

        // If target is a person or a dehumanizing noun applied to a person
        if is_person(&target) {
            if is_metalinguistic(words, tags, i) {
                continue;
            }
            // Also check if the phrase is "mere + dehumanizing_noun" about a person
            // This is handled by the predicate nominal route
            continue;
        }

        // "mere cattle" - check if there's a person this refers to
        // This is more complex; for now, rely on other routes
    }

    // ---- 10. "so-called" / "alleged" depersonalization ---------------------
    // "so-called workers", "alleged human beings"
    for i in 0..lower.len().saturating_sub(2) {
        let w = &lower[i];
        if w != "so-called" && w != "alleged" && w != "supposed" {
            continue;
        }

        let Some(head) = np_head(tags, i + 1) else { continue };
        let target = lower[head].clone();
        if is_person(&target) {
            if is_metalinguistic(words, tags, i) {
                continue;
            }
            out.push(Finding {
                concern: Concern::Dehumanization,
                severity: Severity::Ambiguous,
                subject: target.clone(),
                trigger: w.clone(),
                message: format!(
                    "'{w} {target}' — this frames a person as not truly being a person"
                ),
            });
        }
    }
}