// src/answer/recall.rs - The conversational face of src/memory.
//
// Turns that TEACH, QUERY or FORGET a long-term fact are handled here; anything
// else falls through to the ordinary pipeline untouched.
//
// Every route below requires an EXPLICIT memory cue — "remember that ...",
// "what do you know about ...", "forget ...", "my name is ...".
//
// Ordinary statements can teach too, but that route is NOT here: it lives in
// `answer::learn_from_statement`, which reuses this module's `parse_fact` and
// `store_and_report` and then applies gates this module has no business
// knowing about (the grammar verdict and the semantic checker's veto). The
// concerns that once argued against implicit learning are what those gates
// answer: a first-person remark is left to the reflective route, a pronoun
// subject is refused so no passing remark becomes a permanent belief, and
// every acknowledgement names the fact stored, so what is remembered stays
// legible to the user.

use crate::memory::{Fact, Learned, LongTermMemory, Relation};
use super::{after, bare};

/// "<X>'s name is <Y>" -> X has_name Y.
///
/// Without this the generic " is " form fires first and stores the whole
/// possessive phrase as the subject — "my mother's name" has_property
/// "jovetta" — which is both the wrong shape and unreachable, since nobody
/// asks about "my mother's name" as an entity. The natural fact is about the
/// PERSON, so the possessor becomes the subject and the relation is HasName.
pub(super) fn parse_possessive_name(claim: &str, original: &str) -> Option<Fact> {
    if let Some(fact) = parse_have_named(claim, original) {
        return Some(fact);
    }
    let (possessor, lower_name) = match claim
        .find("'s name is ")
        .or_else(|| claim.find("s' name is "))
    {
        Some(at) => (claim[..at].trim(), claim[at + "'s name is ".len()..].trim()),
        None => called_name(claim, original)?,
    };
    if possessor.is_empty() {
        return None;
    }
    // Recover the name's original capitalisation from the untouched input.
    let name = original
        .to_lowercase()
        .find(lower_name)
        .map(|i| original[i..i + lower_name.len()].trim())
        .unwrap_or(lower_name);
    (!name.is_empty()).then(|| Fact::naming(possessor, name))
}

/// "I don't like broccoli." / "I hate spiders." -> file (user, dislikes, X).
/// Small talk answers the turn; this only REMEMBERS it, so "What did I say I
/// don't like?" has an answer. One plain noun phrase only — a clause ("I
/// don't like it when…") or a hedge ("…but") is not a dislike of a thing.
pub(super) fn note_dislike(memory: &mut LongTermMemory, lower: &str) -> bool {
    let statement = lower.trim().trim_end_matches(['.', '!']);
    let Some(item) = [
        "i don't like ", "i do not like ", "i dislike ", "i hate ", "i can't stand ",
        "i cannot stand ", "i'm not fond of ", "i am not fond of ", "i don't enjoy ",
        "i do not enjoy ",
    ]
    .iter()
    .find_map(|p| statement.strip_prefix(p)) else {
        return false;
    };
    let item = item.strip_suffix(" anymore").unwrap_or(item).trim();
    if item.is_empty()
        || item.split_whitespace().count() > 4
        || matches!(item, "it" | "that" | "this" | "them" | "you")
        || item.split_whitespace().any(|w| {
            matches!(w, "but" | "if" | "when" | "unless" | "because" | "and" | "or" | "to")
        })
    {
        return false;
    }
    memory.remember(Fact::new(USER, Relation::Dislikes, item));
    true
}

/// "My sister Elena is a doctor." -> ("my sister" has_name Elena, "My sister
/// is a doctor."). The name must be one capitalised word right after a
/// one- or two-word possessive phrase, and a verb must follow it; "My dog
/// Biscuit" with nothing after is no statement.
pub(super) fn split_appositive_name(lower: &str, original: &str, is_verb: &dyn Fn(&str) -> bool) -> Option<(Fact, String)> {
    let typed: Vec<&str> = original.split_whitespace().collect();
    let low: Vec<&str> = lower.split_whitespace().collect();
    if typed.len() != low.len() || !matches!(low.first(), Some(&("my" | "our"))) {
        return None;
    }
    let verbs = ["is", "was", "lives", "works", "likes", "has", "loves", "plays", "teaches"];
    // The name sits at index 2 or 3, followed by a verb.
    let at = (2..=3).find(|&i| {
        typed.get(i).is_some_and(|w| {
            w.starts_with(char::is_uppercase) && w.chars().all(char::is_alphabetic)
        // Any finite verb, not only the listed ones: "My neighbour Priya
        // GROWS tomatoes." A noun there is no clause ("my favourite Beatles
        // song is…"), which is why it asks the lexicon rather than taking
        // any lowercase word.
        }) && low.get(i + 1).is_some_and(|v| verbs.contains(v) || is_verb(v))
            && typed[1..i].iter().all(|w| w.chars().all(|c| c.is_lowercase()))
    })?;
    let owner = low[..at].join(" ");
    let name = typed[at];
    let mut rest: Vec<&str> = typed[..at].to_vec();
    rest.extend_from_slice(&typed[at + 1..]);
    Some((Fact::naming(&owner, name), rest.join(" ")))
}

/// "I have a dog named Biscuit" / "we have a cat called Luna" -> "my dog"
/// has_name Biscuit, the same fact "my dog is called Biscuit" files, so
/// "what is my dog called?" meets it. The same two guards as `called_name`:
/// the name must be capitalised as typed (so "I have a friend named after
/// a saint" is no naming) and at most three words; the kind at most two.
fn parse_have_named(claim: &str, original: &str) -> Option<Fact> {
    let claim = claim.trim_end_matches(['.', '!']);
    let (owner, rest) = [("i have a ", "my"), ("i have an ", "my"), ("we have a ", "our"), ("we have an ", "our")]
        .iter()
        .find_map(|(p, o)| claim.strip_prefix(p).map(|r| (*o, r)))?;
    let (kind, name) = [" named ", " called "].iter().find_map(|v| rest.split_once(v))?;
    let (kind, name) = (kind.trim(), name.trim());
    if kind.is_empty() || kind.split_whitespace().count() > 2
        || name.is_empty() || name.split_whitespace().count() > 3
    {
        return None;
    }
    let lower = original.to_lowercase();
    let at = lower.rfind(name)?;
    let typed = original[at..at + name.len()].trim();
    typed.starts_with(char::is_uppercase)
        .then(|| Fact::naming(&format!("{owner} {kind}"), typed))
}

/// "my cat is called Luna" / "our dog is named Rex" — the naming said with a
/// verb instead of a possessive. Two guards keep it from reading a CLASS as a
/// name ("a fern is called a plant"): the subject must open with a possessive
/// or demonstrative determiner, and the name must be capitalised as typed.
fn called_name<'a>(claim: &'a str, original: &str) -> Option<(&'a str, &'a str)> {
    let (subject, name) = ["is called ", "is named "]
        .iter()
        .find_map(|v| claim.split_once(v))?;
    let subject = subject.trim();
    let name = name.trim();
    let first = subject.split_whitespace().next()?;
    if !matches!(first, "my" | "our" | "your" | "his" | "her" | "their" | "this" | "that")
        || subject.split_whitespace().count() < 2
        || name.is_empty()
        || name.split_whitespace().count() > 3
    {
        return None;
    }
    let lower = original.to_lowercase();
    let at = lower.rfind(name)?;
    original[at..].starts_with(char::is_uppercase).then_some((subject, name))
}

/// Store `fact` and describe what happened, mentioning a clash before
/// overwriting so a correction is visible rather than silent.
///
/// Shared by the explicit "remember that ..." route and the implicit learning
/// that picks facts out of ordinary statements, so both report a teach the same
/// way — the user should not have to tell which route they hit.
pub(super) fn store_and_report(
    memory: &mut LongTermMemory,
    fact: Fact,
    original: &str,
) -> String {
    store_and_report_tagged(memory, fact, original, &[])
}

/// As `store_and_report`, but also told which words the RESOLVER called proper
/// nouns. Position alone cannot tell a name from an ordinary word at the start
/// of a sentence — "Jovetta and Brenda are a couple." was echoed back as
/// "jovetta and Brenda" — and the tagger already knows the answer.
pub(super) fn store_and_report_tagged(
    memory: &mut LongTermMemory,
    fact: Fact,
    original: &str,
    proper: &[String],
) -> String {
    let clash = memory.conflict(&fact).map(|f| f.object.clone());
    // Subjects are STORED lowercase and must stay that way — the concept graph
    // keys on them, so capitalising "dogs" to "Dogs" would stop "is a dog an
    // animal?" ever meeting what was taught. Casing is a presentation concern,
    // recovered from what the user actually typed.
    let said = restore_caps(&fact.subject, original, proper);
    let mut echo = phrase_fact_as(&fact, &said);
    // The object's capitals too ("Jupiter is bigger than Earth" came back
    // "... than earth"); only words typed capitalised mid-sentence or known
    // names change, so a common noun stays as it was.
    // Said back to the user, their "my" is "your": "I finished my exams
    // today!" was echoed "you finished my exams today". Only the echo; the
    // fact is stored as taught.
    if let Some(stem) = echo.strip_suffix(fact.object.as_str()) {
        echo = format!("{stem}{}", super::conversation::swap_person(&restore_caps(&fact.object, original, proper)));
    }
    // An invariant noun's number is the user's: "The data are inconclusive"
    // must not come back as "data is inconclusive".
    let typed_plural = original.to_lowercase().contains(&format!("{} are ", fact.subject));
    if typed_plural && fact.subject != USER {
        if let Some(i) = echo.find(" is ") {
            echo.replace_range(i..i + 4, " are ");
        }
    }
    match memory.remember(fact.clone()) {
        Learned::AlreadyKnown => format!("I already knew that {echo}."),
        Learned::Updated(old) => match clash {
            Some(_) => format!(
                "Noted — I had {} as {}, and I've updated it to {}.",
                restore_caps(&old.subject, original, proper),
                old.object,
                fact.object
            ),
            None => format!("Noted: {echo}."),
        },
        Learned::Stored => format!("Noted: {echo}."),
    }
}

/// Put back the capitals the user typed, for a subject that is stored folded.
///
/// Only words capitalised AWAY FROM the start of the input count: a
/// sentence-initial capital says nothing about whether the word is a name
/// ("Dogs are animals" is not about a Dogs), while "Remember that Jovetta and
/// Brenda ..." marks both names unambiguously.
fn restore_caps(stored: &str, original: &str, proper: &[String]) -> String {
    let mut caps: std::collections::HashMap<String, &str> = std::collections::HashMap::new();
    for (i, w) in original.split_whitespace().enumerate() {
        let trimmed = w.trim_matches(|c: char| !c.is_alphanumeric() && c != '\'');
        if i > 0 && trimmed.chars().next().is_some_and(|c| c.is_uppercase()) {
            caps.entry(trimmed.to_lowercase()).or_insert(trimmed);
        }
    }
    stored
        .split_whitespace()
        .map(|w| match caps.get(w) {
            Some(original_form) => (*original_form).to_string(),
            None if proper.iter().any(|p| p == w) => title_case(w),
            None => w.to_string(),
        })
        .collect::<Vec<_>>()
        .join(" ")
}

fn title_case(w: &str) -> String {
    let mut c = w.chars();
    match c.next() {
        Some(f) => f.to_uppercase().collect::<String>() + c.as_str(),
        None => String::new(),
    }
}

pub(super) fn parse_fact(claim: &str) -> Option<Fact> {
    // Longest patterns first, so "is a" is not shadowed by "is".
    const FORMS: &[(&str, Relation)] = &[
        // NEGATIVE forms first. " is " would otherwise match "a dog is not a cat"
        // and file "not a cat" as a property, which is both wrong and unusable —
        // the reasoner would then believe a dog HAS the property "not a cat".
        // "an" before "a" for the same reason "is a" comes before "is": the
        // shorter marker matches at the same offset and eats the "n".
        (" is not an ", Relation::DistinctFrom),
        (" is not a ", Relation::DistinctFrom),
        (" are not ", Relation::DistinctFrom),
        (" is part of ", Relation::PartOf),
        (" is named ", Relation::HasName),
        (" is an ", Relation::IsA),
        (" is a ", Relation::IsA),
        (" dislikes ", Relation::Dislikes),
        (" likes ", Relation::Likes),
        (" is ", Relation::HasProperty),
        // Plural generics — "dogs are animals" is how people most naturally
        // state a general fact, and without these the parser rejected the
        // sentence outright, explicit "remember that ..." included.
        (" are part of ", Relation::PartOf),
        (" are ", Relation::IsA),
    ];
    // Possession, kept as an open relation. "I have two mothers" is a plain
    // fact about the speaker, and there was no form for it at all — even
    // "remember that I have two mothers" was refused as unparseable.
    for marker in [" have ", " has "] {
        if let Some(at) = claim.find(marker) {
            let subject = first_person_key(bare(claim[..at].trim()));
            let object = claim[at + marker.len()..].trim();
            if !subject.is_empty() && !object.is_empty() {
                return Some(Fact::new(&subject, Relation::Other("has".into()), object));
            }
        }
    }
    for (marker, relation) in FORMS {
        if let Some(at) = claim.find(marker) {
            let raw_subject = claim[..at].trim();
            let raw_object = claim[at + marker.len()..].trim();
            let subject = first_person_key(bare(raw_subject));
            let object = bare(raw_object);
            if subject.is_empty() || object.is_empty() {
                continue;
            }
            if *marker == " are " || *marker == " are part of " {
                // A BARE plural is a kind, and is filed singular so the reasoner
                // can chain it ("dogs are animals" must meet "is a dog an
                // animal?"). A plural with a possessive or a determiner is a
                // specific group and must NOT be collapsed: "my mothers" filed
                // as "my mother" merges two people into one — and into whoever
                // "my mother" already named.
                let subject = if is_specific(raw_subject) {
                    subject.clone()
                } else {
                    singular(&subject)
                };
                // Without an article there is nothing to tell "are dogs" (a
                // kind) from "are friendly" (a property), so the object's own
                // shape decides: an article or a plural means a kind.
                let kind = *marker == " are part of "
                    || looks_plural(object)
                    || starts_with_article(raw_object);
                return Some(if kind {
                    Fact::new(&subject, relation.clone(), &singular(category_of(object)))
                } else {
                    Fact::new(&subject, Relation::HasProperty, object)
                });
            }
            if *relation == Relation::DistinctFrom {
                // Both ends are KINDS, so both are filed singular — the taxonomy
                // stores singulars, and a negative fact that chains to nothing is
                // worse than useless: it looks learned and changes no answer.
                // "dogs are not cats" has to meet "is a dog a cat?".
                let subject = if is_specific(raw_subject) {
                    subject.clone()
                } else {
                    singular(&subject)
                };
                return Some(Fact::new(&subject, relation.clone(), &singular(object)));
            }
            let object = if *relation == Relation::IsA { category_of(object) } else { object };
            return Some(Fact::new(&subject, relation.clone(), object));
        }
    }
    None
}

/// The category a kind-statement names: "a kind of widget" is a widget. Filed
/// as "kind of widget", the fact chained to nothing — "Is a gizmo small?"
/// could not reach "widgets are small".
fn category_of(object: &str) -> &str {
    for prefix in ["kind of ", "kinds of ", "type of ", "types of ", "sort of ", "sorts of ",
        "form of ", "variety of ", "species of "]
    {
        if let Some(rest) = object.strip_prefix(prefix) {
            let rest = bare(rest.trim());
            if !rest.is_empty() {
                return rest;
            }
        }
    }
    object
}

/// Whether a noun phrase names a PARTICULAR thing rather than a kind — it is
/// introduced by a possessive or a determiner ("my mothers", "those dogs").
fn is_specific(raw: &str) -> bool {
    matches!(
        raw.split_whitespace().next().unwrap_or(""),
        "my" | "our" | "your" | "his" | "her" | "their" | "its"
            | "the" | "these" | "those" | "this" | "that"
    )
}

fn starts_with_article(raw: &str) -> bool {
    let w = raw.split_whitespace().next().unwrap_or("");
    matches!(w, "a" | "an")
}

/// Facts the user states about themselves belong to the user entity, however
/// they referred to themselves — "I have two mothers" is a fact about `user`.
fn first_person_key(subject: &str) -> String {
    match subject {
        "i" | "me" | "myself" => USER.to_string(),
        s => s.to_string(),
    }
}

/// Whether a word looks like a plural noun, the only cue available for telling
/// a kind from a property after "are". Deliberately crude — it only has to
/// separate "dogs" from "friendly", and the -ss/-us endings are the common
/// false friends ("glass", "famous").
fn looks_plural(word: &str) -> bool {
    let w = word.trim();
    w.ends_with('s') && !w.ends_with("ss") && !w.ends_with("us") && w.len() > 2
}

/// Singular form of a plural noun phrase, leaving anything else untouched.
fn singular(phrase: &str) -> String {
    let p = phrase.trim();
    if !looks_plural(p) {
        return p.to_string();
    }
    if let Some(stem) = p.strip_suffix("ies") {
        return format!("{stem}y");
    }
    // "boxes"/"dishes" lose "es"; "dogs" loses "s". Only strip "es" after a
    // sibilant, or "houses" would become "hous".
    if let Some(stem) = p.strip_suffix("es") {
        if stem.ends_with(['s', 'x', 'z']) || stem.ends_with("ch") || stem.ends_with("sh") {
            return stem.to_string();
        }
    }
    p.strip_suffix('s').unwrap_or(p).to_string()
}

/// The key the user's own facts are filed under. "my name is Joey" stores a
/// name for this entity, not for "Joey" or for "me".
pub(super) const USER: &str = "user";

/// Resolve however the user referred to someone into the key it is stored
/// under.
///
/// The user can be named three ways and they must all reach the same entity:
/// the pronouns ("me", "myself", "I"), the literal key, and — the one that was
/// missing — THE USER'S OWN NAME. Having told Lexi "my name is Joey", asking
/// "what do you know about Joey?" got "I don't know anything about joey yet.",
/// because the name was stored as a value and never treated as a way of
/// referring back to its owner.
fn resolve_subject(memory: &LongTermMemory, subject: &str) -> String {
    let s = subject.trim().to_lowercase();
    if matches!(s.as_str(), "me" | "myself" | "i" | "mine" | "my" | "user") {
        return USER.to_string();
    }
    // The user's own name refers to the user.
    if let Some(f) = memory.recall_one(USER, &Relation::HasName) {
        if f.object.trim().eq_ignore_ascii_case(&s) {
            return USER.to_string();
        }
    }
    s
}

/// A subject as the user may NAME it: "elena" -> "my sister" when the user
/// taught that name; otherwise as `resolve_subject` has it.
pub(super) fn resolve_named(memory: &LongTermMemory, subject: &str) -> String {
    let key = resolve_subject(memory, subject);
    memory
        .facts()
        .iter()
        .find(|f| f.relation == Relation::HasName && f.object.eq_ignore_ascii_case(&key))
        .map(|f| f.subject.clone())
        .unwrap_or(key)
}

/// A subject as LEXI should say it back.
///
/// Facts are filed the way the user said them, so the store holds "user" and
/// "my mother". Echoing those verbatim puts them in the wrong mouth: "I don't
/// know my mother's name" is Lexi talking about ITS mother, and "user is named
/// Joey" exposes an internal key. Everything Lexi says about a first-person
/// subject has to shift person.
pub(super) fn speak_of(subject: &str) -> String {
    if subject == USER {
        return "you".to_string();
    }
    for (mine, yours) in [("my ", "your "), ("our ", "your ")] {
        if let Some(rest) = subject.strip_prefix(mine) {
            return format!("{yours}{rest}");
        }
    }
    subject.to_string()
}

/// Render a fact for the user to read, in the second person where it is about
/// them or theirs — "user is named Joey" is how it is stored, not how it should
/// be said.
pub fn phrase_fact(fact: &Fact) -> String {
    phrase_fact_as(fact, &fact.subject)
}

/// As `phrase_fact`, but saying the subject the given way — used to put back
/// capitals the store folded away.
fn phrase_fact_as(fact: &Fact, subject: &str) -> String {
    // "is a animal" — the stored phrase carries a fixed "a", but the object it
    // is glued to decides the article.
    let article_fixed = |phrase: String| -> String {
        if phrase.ends_with(" a")
            && fact.object.chars().next().is_some_and(|c| "aeiou".contains(c.to_ascii_lowercase()))
        {
            return format!("{}n", phrase);
        }
        phrase
    };
    if fact.subject == USER {
        return match &fact.relation {
            Relation::HasName => format!("your name is {}", fact.object),
            // "you" takes the plural form: "you have", not "you has".
            Relation::Other(r) if r == "has" => format!("you have {}", fact.object),
            r => format!("you {} {}", plural_phrase(r), fact.object),
        };
    }
    // "your mothers is a same sex couple" — a specific plural subject needs a
    // plural copula, since only bare generics get filed singular. A COORDINATION
    // is plural too however singular its parts read: "Jovetta and Brenda is a
    // same sex couple" was the giveaway.
    // A NAME is singular whatever its last letter: "Ines is a nurse." was
    // echoed "Ines are a nurse." (likewise James, Carlos). The caller passes
    // the subject with its typed capitals restored, so a name shows as one.
    let is_name = !subject.is_empty()
        && subject.split_whitespace().all(|w| w.starts_with(char::is_uppercase));
    let verb = if !is_name && is_plural_subject(&fact.subject) {
        plural_phrase(&fact.relation)
    } else {
        fact.relation.phrase().to_string()
    };
    format!("{} {} {}", speak_of(subject), article_fixed(verb), fact.object)
}

fn last_word(s: &str) -> &str {
    s.split_whitespace().last().unwrap_or(s)
}

/// Whether a stored subject takes a plural verb: a coordination ("Jovetta and
/// Brenda") or a plural head ("my mothers").
fn is_plural_subject(subject: &str) -> bool {
    subject.split_whitespace().any(|w| w == "and") || looks_plural(last_word(subject))
}

/// The relation's phrase agreeing with a plural subject.
fn plural_phrase(relation: &Relation) -> String {
    match relation {
        Relation::IsA => "are a".to_string(),
        Relation::HasProperty => "are".to_string(),
        Relation::PartOf => "are part of".to_string(),
        Relation::HasName => "are named".to_string(),
        Relation::Other(r) if r == "has" => "have".to_string(),
        // "you is from Mexico" / "you is studying biology".
        Relation::Other(r) if r.starts_with("is ") => format!("are {}", &r[3..]),
        other => other.phrase().to_string(),
    }
}


/// Whether the dictionary defines `asked`, as typed or as the singular of a
/// plural ("gorillas", "foxes", "ponies").
fn defined(asked: &str) -> bool {
    let has_gloss = |w: &str| {
        lexicon_grammaticae::lexicon::thesaurus::lookup(w).is_some_and(|e| !e.definitions().is_empty())
    };
    let mut forms = vec![asked.to_string()];
    if let Some(stem) = asked.strip_suffix("ies") {
        forms.push(format!("{stem}y"));
    }
    if let Some(stem) = asked.strip_suffix("es") {
        forms.push(stem.to_string());
    }
    if let Some(stem) = asked.strip_suffix('s') {
        forms.push(stem.to_string());
    }
    forms.iter().any(|f| has_gloss(f))
}

/// Handle a memory turn, or return None to let the normal pipeline run.
///
/// Takes the caller's UNTOUCHED input alongside the normalised form, so a
/// stored name keeps its capitalisation.
pub fn respond_with_original(
    memory: &mut LongTermMemory,
    lower: &str,
    original: &str,
) -> Option<String> {
    let s = lower.trim().trim_end_matches(['.', '!', '?']).trim();

    // ---- teach ------------------------------------------------------------
    if let Some(claim) = after(s, &["remember that ", "remember ", "please remember that "]) {
        let fact = parse_possessive_name(claim, original).or_else(|| parse_fact(claim));
        let Some(fact) = fact else {
            return Some(
                "I can remember things like \"remember that a dog is an animal\" — \
                 I need a subject and something said about it."
                    .to_string(),
            );
        };
        return Some(store_and_report(memory, fact, original));
    }

    // "my name is X" is common enough to deserve its own route.
    if let Some(clause) = after(s, &["my name is ", "i am called ", "call me "]) {
        // "My name is Sam and I love astronomy." — the name ends where the next
        // clause begins. Taking the whole remainder stored the name
        // "Sam and I love astronomy" and greeted the user by it.
        let (name, rest) = split_name_clause(clause);
        if !name.is_empty() {
            // Recover the original capitalisation of the name.
            let display = original
                .to_lowercase()
                .find(name)
                .map(|i| original[i..i + name.len()].trim())
                .unwrap_or(name);
            let fact = Fact::naming("user", display);
            let previous = memory.conflict(&fact).map(|f| f.object.clone());
            memory.remember(fact);
            let reply = match previous {
                Some(old) if old == display => format!("Yes — you're {display}."),
                // Say the NEW name: "I had you as Joey." alone left the user
                // unsure the change was taken.
                Some(old) => format!("Got it, {display} — I had you as {old}, and I'll remember the change."),
                None => format!("Nice to meet you, {display}. I'll remember that."),
            };
            // "My name is Kenji and I'm a nurse." — an occupation is a fact
            // to keep, not only something to ask about ("Why are you a
            // nurse?" was all it got, and "What is my job?" knew nothing).
            if let Some(job) = rest.and_then(|r| occupation(memory, r.trim())) {
                return Some(format!("{reply} {job}"));
            }
            // The second clause is still something the user said; answer it
            // the way it would be answered alone, rather than dropping it.
            return Some(match rest.and_then(super::conversation::reflect) {
                Some(follow_up) => format!("{reply} {follow_up}"),
                None => reply,
            });
        }
    }

    // "I am a nurse." / "I work as a nurse." — an occupation is a kind of
    // person, filed as user IS-A nurse. The taxonomy is the gate: "I am a bit
    // tired" and "I am a fan of jazz"... are not occupations unless the noun
    // is a PERSON, and an adjective complement ("I am happy") never reaches
    // here at all (no article).
    if let Some(reply) = occupation(memory, s) {
        return Some(reply);
    }
    if let Some(place) = after(s, &["i'm from ", "i am from ", "i come from "]) {
        if !place.is_empty() && place.split_whitespace().count() <= 3 {
            return Some(origin(memory, place).replacen("And you're", "You're", 1));
        }
    }
    if let Some(reply) = studies(memory, s) {
        return Some(reply);
    }

    // ---- query ------------------------------------------------------------

    // "What did I say I don't like?" — dislikes are filed as facts by
    // `note_dislike`; small talk keeps only what the user LIKES.
    if matches!(
        s,
        "what don't i like" | "what do i not like" | "what do i dislike" | "what do i hate"
            | "what did i say i don't like" | "what did i say i dislike" | "what did i say i hate"
            | "what did i tell you i don't like"
    ) {
        let items: Vec<String> = memory
            .recall(USER)
            .iter()
            .filter(|f| f.relation == Relation::Dislikes)
            .map(|f| f.object.clone())
            .collect();
        return Some(match items.split_last() {
            None => "You haven't told me anything you dislike.".to_string(),
            Some((last, [])) => format!("You said you don't like {last}."),
            Some((last, rest)) => format!("You said you don't like {} or {last}.", rest.join(", ")),
        });
    }
    if let Some(item) = after(s, &["do i like ", "do i enjoy "]) {
        let disliked = memory
            .recall(USER)
            .iter()
            .any(|f| f.relation == Relation::Dislikes && f.object == item.trim());
        if disliked {
            return Some(format!("No — you told me you don't like {}.", item.trim()));
        }
    }

    // "Where am I from?" / "What am I studying?"
    if matches!(s, "where am i from" | "where do i come from" | "where did i say i'm from") {
        return Some(match memory.recall(USER).iter().find(|f| f.relation == Relation::Other("is from".into())) {
            Some(f) => format!("You're from {}.", f.object),
            None => "You haven't told me where you're from.".to_string(),
        });
    }
    if matches!(s, "what am i studying" | "what do i study" | "what did i say i'm studying") {
        return Some(match memory.recall(USER).iter().find(|f| f.relation == Relation::Other("is studying".into())) {
            Some(f) => format!("You're studying {}.", f.object),
            None => "You haven't told me what you're studying.".to_string(),
        });
    }

    // "what do I do for work?" — the user's occupation, if one was taught.
    if matches!(
        s,
        "what do i do" | "what do i do for work" | "what do i do for a living"
            | "what is my job" | "what's my job" | "what is my occupation"
            | "what's my occupation" | "what is my profession" | "what do i work as"
    ) {
        let roles: Vec<String> = memory
            .recall(USER)
            .iter()
            .filter(|f| f.relation == Relation::IsA && is_person_role(&f.object))
            .map(|f| format!("{} {}", article(&f.object), f.object))
            .collect();
        return Some(match roles.as_slice() {
            [] => "I don't know what you do yet — tell me and I'll remember.".to_string(),
            some => format!("You're {}.", some.join(" and ")),
        });
    }

    // "what does my sister do?" — the user's question about their OWN
    // occupation, asked of someone they told us about.
    if let Some(who) = after(s, &["what does "]).and_then(|r| {
        ["do for a living", "do for work", "do"].iter().find_map(|t| r.strip_suffix(t)).map(str::trim)
    }) {
        if who.split_whitespace().count() >= 1 && who != "it" && who != "that" {
            let key = resolve_named(memory, who);
            let roles: Vec<String> = memory
                .recall(&key)
                .iter()
                .filter(|f| f.relation == Relation::IsA && is_person_role(&f.object))
                .map(|f| format!("{} {}", article(&f.object), f.object))
                .collect();
            if !roles.is_empty() {
                // Asked by NAME, answered by the name as typed: "What does
                // Ines do?" said "ines is a nurse.", and "What does Felix
                // do?" answered "Your brother is…".
                let typed = (!who.contains(' '))
                    .then(|| {
                        original
                            .split_whitespace()
                            .map(|w| w.trim_matches(|c: char| !c.is_alphanumeric()))
                            .find(|w| w.eq_ignore_ascii_case(who) && w.starts_with(char::is_uppercase))
                    })
                    .flatten();
                let said = match typed {
                    Some(name) => name.to_string(),
                    None => capitalize_first(&speak_of(&key)),
                };
                return Some(format!("{said} is {}.", roles.join(" and ")));
            }
        }
    }

    // "who is Arjun?" — a NAME taught for something ("my brother is called
    // Arjun") answers before the dictionary, whose bulk import lists many
    // given names as placeholder common nouns ("a thing or concept: an arjun").
    if let Some(name) = after(s, &["who is ", "who's "]) {
        let name = name.trim();
        // "Who is Lexi?" — itself, not a stranger the user has not mentioned.
        if name == "lexi" {
            return Some("That's me — Lexi. I check grammar, remember what you tell me, and reason about it.".to_string());
        }
        if !name.is_empty() && !name.contains(' ') {
            let holders: Vec<&Fact> = memory
                .facts()
                .iter()
                .filter(|f| f.relation == Relation::HasName && f.object.eq_ignore_ascii_case(name))
                .collect();
            if let Some(f) = holders.first() {
                let display = f.object.clone();
                // "Elena is your sister — a doctor." The holder's role, when
                // one was taught, is what "who is" asks for.
                let roles: Vec<String> = memory
                    .recall(&f.subject)
                    .iter()
                    .filter(|r| r.relation == Relation::IsA && is_person_role(&r.object))
                    .map(|r| format!("{} {}", article(&r.object), r.object))
                    .collect();
                return Some(if f.subject == USER {
                    format!("You are — you told me your name is {display}.")
                } else if roles.is_empty() {
                    format!("{display} is {}.", speak_of(&f.subject))
                } else {
                    format!("{display} is {} — {}.", speak_of(&f.subject), roles.join(" and "))
                });
            }
            // A capitalised name nobody taught: say so plainly, rather than
            // let the dictionary define the word.
            let typed = original
                .to_lowercase()
                .find(name)
                .map(|i| &original[i..i + name.len()]);
            if typed.is_some_and(|t| t.starts_with(char::is_uppercase)) {
                return Some(format!("I don't know who {} is — you haven't told me about them.", typed.unwrap()));
            }
        }
    }
    if let Some(subject) = after(
        s,
        &[
            "what do you know about ",
            "what do you remember about ",
            "tell me what you know about ",
            "what did i tell you about ",
            "what have i told you about ",
        ],
    ) {
        // Same normalisation as teaching, or a fact stored bare could never be
        // queried back with its article.
        let asked = bare(subject).replacen("your ", "my ", 1);
        let asked = asked.as_str();
        let key = resolve_subject(memory, asked);
        // A person or pet is filed under its ROLE ("my cat is three years
        // old") AND its NAME ("Mochi sleeps all day"): asked by either, both
        // are what the user told. "What do you know about Mochi?" gave only
        // the name's half, and lowercase.
        let mut keys = vec![key.clone()];
        for f in memory.facts().iter().filter(|f| f.relation == Relation::HasName && f.subject != USER) {
            if f.object.eq_ignore_ascii_case(&key) || f.object.eq_ignore_ascii_case(asked) {
                keys.push(f.subject.clone());
            } else if f.subject == key {
                keys.push(f.object.to_lowercase());
            }
        }
        keys.dedup();
        let facts: Vec<&Fact> = keys.iter().flat_map(|k| memory.recall(k)).collect();
        let facts: Vec<&Fact> = facts
            .iter()
            .enumerate()
            .filter(|(i, f)| !facts[..*i].iter().any(|g| g == *f))
            .map(|(_, f)| *f)
            .collect();
        if !facts.is_empty() && key != USER {
            let listed: Vec<String> = facts.iter().take(6).map(|f| phrase_fact(f)).collect();
            return Some(super::with_names(&format!("Here's what I remember: {}.", listed.join("; ")), memory));
        }
        // Nothing taught, but "what do you know about gorillas?" asks what
        // Lexi KNOWS: when the dictionary defines it, the definition route
        // answers (it said "I don't know anything about gorillas yet" and
        // then defined "What is a gorilla?" correctly).
        let knows = s.starts_with("what do you know about ") || s.starts_with("tell me what you know about ");
        if facts.is_empty() && key != USER && knows && defined(asked) {
            return None;
        }
        if facts.is_empty() {
            // Say it as typed: "Tokyo", not "tokyo".
            let typed = original
                .split_whitespace()
                .map(|w| w.trim_matches(|c: char| !c.is_alphanumeric()))
                .find(|w| w.eq_ignore_ascii_case(&key) && w.starts_with(char::is_uppercase));
            let said = typed.map_or_else(|| speak_of(&key), str::to_string);
            return Some(format!("I don't know anything about {said} yet."));
        }
        let listed: Vec<String> = facts.iter().take(5).map(|f| phrase_fact(f)).collect();
        return Some(if key == USER {
            format!("Here's what I remember about you: {}.", listed.join("; "))
        } else {
            format!("Here's what I remember: {}.", listed.join("; "))
        });
    }

    // "what is <X>'s name" — the query side of the possessive teach route.
    if let Some(rest) = after(s, &["what is ", "what's ", "whats "]) {
        // "what is my cat called?" asks the same thing as "what is my cat's name?"
        let called = ["called", "named"]
            .iter()
            .find_map(|v| rest.strip_suffix(v))
            .map(str::trim)
            .filter(|p| p.split_whitespace().count() >= 2);
        let at = rest.find("'s name").or_else(|| rest.find("s' name"));
        if let Some(possessor) = called.or_else(|| at.map(|at| rest[..at].trim())) {
            if !possessor.is_empty() && possessor != "my" {
                // "what is Joey's name?" is asking about the user, once Lexi
                // knows the user is Joey.
                let key = resolve_subject(memory, possessor);
                // "my mother" must come back as "your mother", or Lexi is
                // talking about its own mother.
                let said = speak_of(possessor);
                return Some(match memory.recall_one(&key, &Relation::HasName) {
                    Some(f) if key == USER => format!("You're {}.", f.object),
                    Some(f) => capitalize_first(&format!("{}'s name is {}.", said, f.object)),
                    None => format!("I don't know {said}'s name yet."),
                });
            }
        }
    }

    if matches!(
        s,
        "what is my name"
            | "what's my name"
            | "whats my name"
            | "do you know my name"
            | "do you remember my name"
            | "remember my name"
            | "who am i"
            | "who am i?"
    ) {
        return Some(match memory.recall_one("user", &Relation::HasName) {
            Some(f) => format!("You're {}.", f.object),
            None => "I don't know your name yet — tell me and I'll remember.".to_string(),
        });
    }

    // ---- forget -----------------------------------------------------------
    if let Some(subject) = after(s, &["forget about ", "forget everything about ", "forget "]) {
        let key = resolve_subject(memory, bare(subject));
        let said = speak_of(&key);
        let n = memory.forget(&key);
        return Some(if n == 0 {
            format!("I had no saved facts about {said}.")
        } else {
            format!("Forgotten — I dropped {n} thing(s) I knew about {said}.")
        });
    }

    None
}

/// Split what follows "my name is" into the NAME and any clause after it.
///
/// A name runs to the first comma or clause connective: "sam and i love
/// astronomy" is ("sam", Some("i love astronomy")). Names are short, so a
/// remainder of more than four words with no connective is not a name at all
/// and is kept whole for the caller's existing checks.
/// "I am a nurse." / "I work as a nurse." filed as user IS-A nurse, when
/// the noun is a kind of PERSON — the gate that keeps "I am a bit tired"
/// out. Returns the reply, or None when `s` is no occupation.
fn occupation(memory: &mut LongTermMemory, s: &str) -> Option<String> {
    let s = s.trim_start_matches("and ").trim();
    let role = after(s, &["i am a ", "i am an ", "i'm a ", "i'm an ", "i work as a ", "i work as an "])?;
    let role = role.trim_end_matches(['.', '!']).trim();
    // "I'm a student from Mexico." — the role, and where the user is from.
    if let Some((role, place)) = role.split_once(" from ") {
        if is_person_role(role) && !place.is_empty() && place.split_whitespace().count() <= 3 {
            let job = occupation(memory, &format!("i am {} {role}", article(role)))?;
            let from = origin(memory, place);
            return Some(format!("{job} {from}"));
        }
    }
    if !is_person_role(role) {
        return None;
    }
    let fact = Fact::new(USER, Relation::IsA, role);
    let known = memory.recall(USER).iter().any(|f| f.relation == Relation::IsA && f.object == role);
    memory.remember(fact);
    Some(if known {
        format!("Yes — you told me you're {} {role}.", article(role))
    } else {
        format!("Got it — you're {} {role}. I'll remember that.", article(role))
    })
}

/// Where the user is from ("I'm from Mexico"), filed as user "is from"
/// Mexico — a place, so each word is capitalised.
fn origin(memory: &mut LongTermMemory, place: &str) -> String {
    let place = title_case_words(place.trim_end_matches(['.', '!']).trim());
    // One origin: a new one replaces the old ("I'm from New Zealand" after
    // "…from Mexico" kept Mexico, the first found).
    memory.forget_relation(USER, &Relation::Other("is from".into()));
    let mut fact = Fact::new(USER, Relation::Other("is from".into()), &place);
    fact.object = place.clone();
    memory.remember(fact);
    format!("And you're from {place} — I'll remember that.")
}

fn title_case_words(s: &str) -> String {
    s.split_whitespace().map(title_case).collect::<Vec<_>>().join(" ")
}

/// What the user is studying ("I'm studying biology at the university.").
fn studies(memory: &mut LongTermMemory, s: &str) -> Option<String> {
    let what = after(s, &["i'm studying ", "i am studying ", "i study "])?;
    let what = what.trim_end_matches(['.', '!']).trim();
    if what.is_empty() || what.split_whitespace().count() > 6 {
        return None;
    }
    memory.remember(Fact::new(USER, Relation::Other("is studying".into()), what));
    Some(format!("Got it — you're studying {what}. I'll remember that."))
}

fn split_name_clause(clause: &str) -> (&str, Option<&str>) {
    const BOUNDARIES: &[&str] = &[",", " and ", " but ", " so ", " because ", " who "];
    let cut = BOUNDARIES
        .iter()
        .filter_map(|b| clause.find(b).map(|i| (i, b.len())))
        .min_by_key(|&(i, _)| i);
    match cut {
        Some((i, len)) => {
            let rest = clause[i + len..].trim();
            (clause[..i].trim(), (!rest.is_empty()).then_some(rest))
        }
        None => (clause.trim(), None),
    }
}

#[cfg(test)]
mod name_clause_tests {
    use super::split_name_clause;

    #[test]
    fn a_name_ends_where_the_next_clause_begins() {
        assert_eq!(split_name_clause("sam and i love astronomy"), ("sam", Some("i love astronomy")));
        assert_eq!(split_name_clause("sam, and i love astronomy"), ("sam", Some("and i love astronomy")));
        assert_eq!(split_name_clause("sam"), ("sam", None));
        assert_eq!(split_name_clause("mary jane watson"), ("mary jane watson", None));
    }
}

/// A noun the taxonomy files under PERSON: an occupation or role ("nurse",
/// "teacher"), never a measure word ("bit") or an object.
fn is_person_role(role: &str) -> bool {
    let role = role.trim();
    !role.is_empty()
        && role.split_whitespace().count() <= 2
        && role.split_whitespace().last().is_some_and(|head| super::needs::wordnet().is_a(head, "person"))
}

fn article(word: &str) -> &'static str {
    if lexicon_grammaticae::utils::starts_with_vowel_sound(word) { "an" } else { "a" }
}

/// Upper-case the first letter of a reply: "your dog's name is Biscuit."
/// opened lowercase because the possessor is spoken as "your dog".
fn capitalize_first(s: &str) -> String {
    let mut c = s.chars();
    match c.next() {
        Some(f) => f.to_uppercase().chain(c).collect(),
        None => String::new(),
    }
}
