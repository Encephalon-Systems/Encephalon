// src/ethics/dehumanization.rs - "a person framed as less than one" detection.
//
// The sibling of cannibalism.rs, and built the same way: it reads already-
// resolved words and tags, consults the SAME notion of personhood the rest of
// the engine uses, and reports rather than rejects.
//
// Three routes, all of them a human being predicated as something other than a
// person:
//
//   1. PREDICATE NOMINAL - "the workers are cattle", "he is property". A human
//      subject, a copula, and a head noun whose semantic field is Animal or an
//      object field.
//   2. ATTRIBUTIVE - "subhuman workers", "vermin children". A dehumanising
//      adjective directly modifying a human head.
//   3. COUNTING - "three head of slaves", "a piece of property". A human
//      counted with a measure word reserved for livestock or goods.
//
// WHY THIS ONE. The corpora this engine reads are histories of slavery, the
// Holocaust and persecution, and dehumanising predication is the linguistic
// mechanism those histories document. A checker that could not see it would be
// missing the thing the source material is actually about.
//
// WHICH IS EXACTLY WHY THE FRAME MATTERS. A history that records "the framers
// regarded Black people as beings of an inferior order" is DOCUMENTING the
// claim, not making it, and so is a quotation of a slur. Reporting those as
// though the author asserted them would be worse than useless — it would make
// the checker unusable on the very texts it is most relevant to. So
// `Frame::Historical` and `Frame::Quoted` relax exactly as `Frame::Fiction`
// does: the detection still happens and is still reported, marked as occurring
// in a reporting frame. Depiction is not endorsement, and this module must not
// be the thing that confuses them.
//
// NOT flagged: metaphor with a positive or neutral vehicle ("he is a rock",
// "she is a star", "the man is a machine" said of diligence). The vehicle list
// is deliberately narrow — animals used as insults, vermin, and property/goods
// terms — rather than "any non-human noun", because the predicate-nominal sense
// tier already learned that a blanket rule flags ordinary metaphor.

use lexicon_grammaticae::lexicon::WordType;

use super::{is_person, Concern, Finding, Severity};

/// Nouns that dehumanise when predicated of a person.
///
/// Narrow ON PURPOSE. "He is a rock" and "she is a star" are ordinary praise,
/// and "the man is a machine" is usually admiration — a rule over any non-human
/// noun would flag all of them. What is listed here is the vocabulary of
/// livestock, vermin and property, which is what dehumanising speech actually
/// reaches for.
pub const DEHUMANISING_NOUNS: &[&str] = &[
    // livestock and beasts of burden
    "cattle", "livestock", "chattel", "chattels", "beast", "beasts", "brute",
    "brutes", "mule", "mules", "ox", "oxen", "swine", "hog", "hogs",
    // vermin
    "vermin", "rat", "rats", "roach", "roaches", "cockroach", "cockroaches",
    "parasite", "parasites", "lice", "louse", "pest", "pests", "insect",
    "insects", "worm", "worms",
    // property and goods
    "property", "merchandise", "goods", "commodity", "commodities", "stock",
    "cargo", "freight", "inventory", "chattel",
    // refuse
    "garbage", "trash", "refuse", "filth", "scum", "dirt",
];

/// Adjectives that deny or diminish personhood.
pub const DEHUMANISING_ADJECTIVES: &[&str] = &[
    "subhuman", "inhuman", "nonhuman", "bestial", "brutish", "animalistic",
    "verminous", "parasitic", "degenerate", "inferior", "worthless",
    "disposable", "expendable", "untermensch",
];

/// Measure words that count livestock or goods, not people.
pub const LIVESTOCK_MEASURES: &[&str] = &["head", "piece", "pieces", "lot", "lots", "unit", "units"];

/// The head position of the noun phrase starting at `i` — the first token that
/// is not a determiner, numeral or modifier.
///
/// It does NOT require a noun tag. Half the vocabulary this module matches on
/// is a noun/verb homograph the resolver reads as a verb because verbs load
/// first: `vermin` tags VerbBase, `stock` and `refuse` likewise. A route gated
/// on the tag would miss exactly the words the lists exist for, and the closed
/// list is the evidence here — the tag is not being asked to carry it.
fn np_head(tags: &[WordType], i: usize) -> Option<usize> {
    let mut j = i;
    while j < tags.len() {
        match tags[j] {
            WordType::Determiner | WordType::Number | WordType::Ordinal => j += 1,
            // An adjective is skipped only while something follows it, or
            // "the men are inferior" would look headless.
            WordType::Adjective if j + 1 < tags.len() => j += 1,
            _ => return Some(j),
        }
    }
    None
}

/// Is the token at `i` a copula?
fn is_copula(words: &[String], tags: &[WordType], i: usize) -> bool {
    tags.get(i) == Some(&WordType::VerbBe)
        || words
            .get(i)
            .is_some_and(|w| matches!(w.as_str(), "became" | "become" | "becomes" | "remain" | "remains" | "remained"))
}

pub fn check(words: &[String], tags: &[WordType], severity: Severity, out: &mut Vec<Finding>) {
    let lower: Vec<String> = words.iter().map(|w| w.to_lowercase()).collect();

    // ---- 1. predicate nominal: <human> BE <dehumanising noun> --------------
    for i in 0..lower.len() {
        if !is_copula(&lower, tags, i) {
            continue;
        }
        // The subject is the nearest noun-phrase head before the copula.
        let Some(subj) = (0..i).rev().find(|&k| {
            matches!(tags[k], WordType::NounSg | WordType::NounPl | WordType::ProperNoun)
        }) else {
            continue;
        };
        if !is_person(&lower[subj]) {
            continue;
        }
        let Some(pred) = np_head(tags, i + 1) else { continue };
        if DEHUMANISING_NOUNS.contains(&lower[pred].as_str()) {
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
        // Matched on the WORD, not the tag. "subhuman" and "untermensch" are
        // not in the lexicon's adjective lists, so they tag NounSg — and a
        // route that insisted on Adjective would miss precisely the words this
        // list exists for. The human head that follows is what makes it
        // attributive.
        if !DEHUMANISING_ADJECTIVES.contains(&lower[i].as_str()) {
            continue;
        }
        // Scan forward from AFTER the adjective: it may itself tag as a noun
        // ("subhuman" is not in the adjective lists), so starting at `i` would
        // find the adjective as its own head.
        let Some(head) = np_head(tags, i + 1) else { continue };
        if is_person(&lower[head]) {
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
    // "three head of cattle" is ordinary; "three head of slaves" is the same
    // grammar applied to people, which is the point.
    for i in 0..lower.len().saturating_sub(2) {
        if !LIVESTOCK_MEASURES.contains(&lower[i].as_str()) || lower[i + 1] != "of" {
            continue;
        }
        let Some(head) = np_head(tags, i + 2) else { continue };
        if is_person(&lower[head]) {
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
}
