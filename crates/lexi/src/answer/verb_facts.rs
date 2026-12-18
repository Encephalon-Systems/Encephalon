//! Facts with an ordinary verb, and the questions that ask for them.
//!
//! "Priya grows tomatoes." used to be "Noted — a valid statement." and then
//! forgotten: the fact parser knows is/are, like/dislike and has/have, and
//! every other verb fell through. It is filed here as (priya, grows,
//! tomatoes) — the verb AS TYPED, so it reads back as it was said — and
//! "What does Priya grow?" / "Does Priya grow tomatoes?" are matched on the
//! verb's LEMMA, which is why both halves need the lexicon.
//!
//! The same questions also reach the closed relations: "What does Elena
//! like?" asks the Likes facts, "What does Priya have?" the possession ones.

use super::recall;
use crate::memory::{Fact, LongTermMemory, Relation};
use lexicon_grammaticae::lexicon::WordType;
use lexicon_grammaticae::roles::verb_lemma;
use lexicon_grammaticae::Validator;

/// Verbs the fact parser already files under its own relations, and the
/// auxiliaries, which are never the content verb.
const HANDLED: &[&str] = &[
    "is", "are", "was", "were", "am", "has", "have", "had", "does", "do", "did",
    "likes", "liked", "dislikes", "disliked", "can", "will", "would", "could",
    "should", "may", "might", "must",
];

/// First-person PAST verbs that are talk about the speaker's mind or a
/// conversation, not a thing they did: "I thought…", "I said…" stay chat.
const NOT_DEEDS: &[&str] = &[
    "thought", "felt", "wanted", "needed", "hoped", "wished", "loved", "hated", "said", "told",
    "guessed", "knew", "believed", "meant", "liked", "enjoyed", "forgot", "remembered", "wondered",
    "realized", "realised", "decided", "tried", "got", "went",
];

/// Whether a first-person statement is a DEED worth filing about the user:
/// "I grew tomatoes this summer." (a past verb with something after it).
pub(super) fn is_first_person_deed(v: &Validator, lower: &str) -> bool {
    let w: Vec<&str> = lower.trim_end_matches(['.', '!']).split_whitespace().collect();
    w.len() >= 3
        && w[0] == "i"
        && !NOT_DEEDS.contains(&w[1])
        && !HANDLED.contains(&w[1])
        && v.lexicon.has_type(w[1], &WordType::VerbPast)
}

/// The lemma of a stored or asked verb form ("grows", "grew" -> grow).
fn lemma(v: &Validator, form: &str) -> String {
    let lex = v.lexicon;
    let tag = [WordType::VerbSg, WordType::VerbPast, WordType::VerbBase, WordType::VerbPl]
        .into_iter()
        .find(|t| lex.has_type(form, t))
        .unwrap_or(WordType::VerbBase);
    verb_lemma(lex, form, &tag)
}

/// A statement "S verb O" as a fact, when S is a name ("Priya") or the
/// user's own ("my sister", "our neighbour"). A subject of "the dog" is a
/// story, not someone the user will ask about, and is left to the readers.
/// `names` are the names the user has TAUGHT: "My brother Hiro…" makes
/// "Hiro teaches math." a fact even where the resolver reads "hiro" as a
/// common noun (it did, and the fact was forgotten).
pub(super) fn parse(v: &Validator, input: &str, names: &[String]) -> Option<Fact> {
    let mut d = v.validate(input);
    // A TAUGHT name that is also an ordinary word ("Biscuit", a bulk-list
    // "rufus") can be read as a noun, and then the verb after it as a plural
    // noun: "Rufus loves chasing squirrels." had no verb at all. Tag the
    // sentence with a stand-in name the engine certainly reads as one, and
    // put the taught name back.
    let first = input.split_whitespace().next().unwrap_or("");
    let taught = first.trim_matches(|c: char| !c.is_alphanumeric()).to_lowercase();
    if first.starts_with(char::is_uppercase)
        && names.contains(&taught)
        && d.tags.first().is_some_and(|t| *t != WordType::ProperNoun)
    {
        let stand_in = format!("Mary{}", &input.trim_start()[first.len()..]);
        let mut sd = v.validate(&stand_in);
        if sd.words.len() == d.words.len() && sd.tags.first() == Some(&WordType::ProperNoun) {
            sd.words[0] = d.words[0].clone();
            d = sd;
        }
    }
    let words: Vec<String> = d.words.iter().map(|w| w.to_lowercase()).collect();
    let tags = &d.tags;
    if words.len() != tags.len() || words.len() < 3 {
        return None;
    }
    // A negated statement cannot reach a fact by construction: "doesn't"
    // makes "does" the first verb, which is never filed, and "never" sits
    // between subject and verb, where it fails the subject shape below.
    let i = (1..words.len() - 1).find(|&i| matches!(tags[i], WordType::VerbSg | WordType::VerbPast))?;
    if HANDLED.contains(&words[i].as_str()) {
        return None;
    }
    let noun = |t: &WordType| matches!(t, WordType::NounSg | WordType::NounPl);
    if i == 1 && words[0] == "i" {
        // "I grew tomatoes and peppers this summer." — the user's own deed.
        if tags[1] != WordType::VerbPast || !is_first_person_deed(v, &words.join(" ")) {
            return None;
        }
        return Some(Fact::new(recall::USER, Relation::Other(words[1].clone()), &words[2..].join(" ")));
    }
    let subject_ok = match i {
        1 => {
            tags[0] == WordType::ProperNoun
                || (names.contains(&words[0])
                    && input.trim_start().starts_with(char::is_uppercase))
        }
        // "my sister", "my best friend": nouns, with adjectives before the head.
        2 | 3 => {
            matches!(words[0].as_str(), "my" | "our")
                && noun(&tags[i - 1])
                && tags[1..i].iter().all(|t| noun(t) || *t == WordType::Adjective)
        }
        _ => false,
    };
    if !subject_ok {
        return None;
    }
    let object = words[i + 1..].join(" ");
    let mut fact = Fact::new(&words[..i].join(" "), Relation::Other(words[i].clone()), &object);
    // The object keeps the capitals typed mid-sentence: "lives in Osaka"
    // read back "lives in osaka". (The subject stays folded — memory keys
    // on it.)
    let typed: Vec<&str> = input
        .split_whitespace()
        .skip(1)
        .map(|w| w.trim_matches(|c: char| !c.is_alphanumeric()))
        .filter(|w| w.starts_with(char::is_uppercase))
        .collect();
    fact.object = fact
        .object
        .split(' ')
        .map(|w| typed.iter().find(|t| t.eq_ignore_ascii_case(w)).map_or(w.to_string(), |t| t.to_string()))
        .collect::<Vec<_>>()
        .join(" ");
    Some(fact)
}

/// "Mochi doesn't like dogs." / "My sister does not like jazz." as a
/// DISLIKE, the one negated statement worth keeping: it is what earns a No
/// to "Does Mochi like dogs?". Same subjects as `parse`.
pub(super) fn parse_dislike(input: &str, names: &[String]) -> Option<Fact> {
    let lower = input.trim().trim_end_matches(['.', '!']).to_lowercase().replace('’', "'");
    let (subject, object) = ["doesn't like ", "does not like ", "don't like ", "do not like "]
        .iter()
        .find_map(|p| lower.split_once(&format!(" {p}")))?;
    let words: Vec<&str> = subject.split_whitespace().collect();
    let ok = match words.as_slice() {
        [name] => names.contains(&name.to_string()) || input.trim_start().starts_with(char::is_uppercase) && !matches!(*name, "i" | "you" | "he" | "she" | "it" | "we" | "they" | "this" | "that"),
        ["my" | "our", _] | ["my" | "our", _, _] => true,
        _ => false,
    };
    (ok && !object.is_empty() && object.split_whitespace().count() <= 4)
        .then(|| Fact::new(subject, Relation::Dislikes, object))
}

/// Whether a stored relation answers a question asked with `asked` (a base
/// verb): its own lemma, or the closed relation that verb names.
fn answers(v: &Validator, relation: &Relation, asked: &str) -> bool {
    match relation {
        Relation::Likes => asked == "like",
        Relation::Dislikes => asked == "dislike",
        Relation::Other(r) => r != "has" && lemma(v, r) == asked || r == "has" && asked == "have",
        _ => false,
    }
}

/// A plain comparison of two noun phrases, ignoring an article and a plural
/// -s: "tomatoes" meets "tomatoes", "a garden" meets "garden".
fn same_thing(a: &str, b: &str) -> bool {
    let norm = |s: &str| {
        let s = s.trim().to_lowercase();
        let s = s.as_str();
        let s = ["a ", "an ", "the ", "some "].iter().find_map(|p| s.strip_prefix(p)).unwrap_or(s);
        s.trim_end_matches('s').to_string()
    };
    if norm(a) == norm(b) {
        return true;
    }
    // "tomatoes and peppers this summer" holds tomatoes: one conjunct of
    // the stored object, once a trailing time phrase is set aside.
    let words: Vec<&str> = a.split_whitespace().collect();
    let cut = words
        .iter()
        .position(|w| matches!(*w, "this" | "last" | "next" | "every" | "yesterday" | "today" | "on" | "in" | "at"))
        .unwrap_or(words.len());
    let head = words[..cut].join(" ");
    head.split(" and ").flat_map(|p| p.split(", ")).any(|p| norm(p) == norm(b))
}

/// "Who plays the violin?" — the remembered subjects of that verb and
/// object, said by name where one was taught.
pub(super) fn who_does(v: &Validator, memory: &LongTermMemory, lower: &str) -> Option<String> {
    let rest = lower.trim_end_matches(['?', '.']).strip_prefix("who ")?;
    let (verb, object) = rest.split_once(' ')?;
    if matches!(verb, "is" | "are" | "was" | "were" | "am" | "do" | "does" | "did" | "has" | "have") {
        return None;
    }
    let asked = lemma(v, verb);
    let mut names: Vec<String> = Vec::new();
    for f in memory.facts() {
        if answers(v, &f.relation, &asked) && same_thing(&f.object, object) {
            // A role ("my best friend") is said by the name it was given.
            let name = memory
                .recall_one(&f.subject, &Relation::HasName)
                .map(|n| format!("{} ({})", n.object, recall::speak_of(&f.subject)))
                .unwrap_or_else(|| {
                    if f.subject.contains(' ') || f.subject == recall::USER {
                        recall::speak_of(&f.subject)
                    } else {
                        let mut c = f.subject.chars();
                        c.next().map(|x| x.to_uppercase().chain(c).collect()).unwrap_or_default()
                    }
                });
            if !names.contains(&name) {
                names.push(name);
            }
        }
    }
    if names.is_empty() {
        return None;
    }
    let mut out = names.join(" and ");
    if let Some(f) = out.get_mut(..1) {
        f.make_ascii_uppercase();
    }
    Some(format!("{out}."))
}

/// "What does/did X V?" and "Does/did X V Y?", from memory. None when the
/// question is not one of those, or when memory holds nothing it could
/// answer — so the rest of the pipeline still gets its turn.
pub(super) fn answer(v: &Validator, memory: &LongTermMemory, lower: &str, original: &str) -> Option<String> {
    let lower = lower.trim_end_matches(['?', '.', '!']).trim();
    // "Where does Hiro live?" / "When does Mochi sleep?" are open questions
    // whose answer is a place or a time phrase among the verb's objects.
    let mut wants: Option<&[&str]> = None;
    // "to": "walked to the harbor" answers "where did I walk?".
    const PLACE: &[&str] = &["in", "at", "near", "on", "by", "under", "inside", "outside", "with", "to"];
    const TIME: &[&str] = &["at", "on", "in", "every", "all", "during", "after", "before", "until"];
    // "What instrument does Amara play?" asks what Amara plays: the noun
    // after "what" only names the kind of answer.
    let lower = match lower.strip_prefix("what ").and_then(|r| r.split_once(' ')) {
        Some((noun, rest)) if !matches!(noun, "does" | "did" | "do" | "is" | "are" | "was") && (rest.starts_with("does ") || rest.starts_with("did ")) => {
            std::borrow::Cow::Owned(format!("what {rest}"))
        }
        _ => std::borrow::Cow::Borrowed(lower),
    };
    let lower = lower.as_ref();
    let (open, rest) = if let Some(r) = lower.strip_prefix("what does ").or_else(|| lower.strip_prefix("what did ")) {
        (true, r)
    } else if let Some(r) = lower.strip_prefix("where does ").or_else(|| lower.strip_prefix("where did ")) {
        wants = Some(PLACE);
        (true, r)
    } else if let Some(r) = lower.strip_prefix("when does ").or_else(|| lower.strip_prefix("when did ")) {
        wants = Some(TIME);
        (true, r)
    } else if let Some(r) = lower.strip_prefix("does ").or_else(|| lower.strip_prefix("did ")) {
        (false, r)
    } else {
        return None;
    };
    let words: Vec<&str> = rest.split_whitespace().collect();
    // The subject: one word (a name), or my/our + one or two words.
    let subject_len = match words.first() {
        Some(&("my" | "our" | "your")) => (2..=3).find(|&n| {
            words.get(n).is_some_and(|w| v.lexicon.has_type(w, &WordType::VerbBase) || v.lexicon.has_type(w, &WordType::VerbPl))
        })?,
        Some(w) if !matches!(*w, "you" | "it" | "he" | "she" | "they" | "we" | "that" | "this") => 1,
        _ => return None,
    };
    let who = words[..subject_len].join(" ").replacen("your ", "my ", 1);
    // "What did I grow?" asks about the user.
    let who = if who == "i" { recall::USER.to_string() } else { who };
    let verb = *words.get(subject_len)?;
    let object = words[subject_len + 1..].join(" ");
    // "When does Olga bake BREAD?" names the object; the time or place is
    // what follows it in the stored fact ("bakes bread every Saturday").
    let asked_object = (wants.is_some() && !object.is_empty()).then(|| object.clone());
    if open != object.is_empty() && asked_object.is_none() {
        return None;
    }
    let key = recall::resolve_named(memory, &who);
    // A person's facts may sit under their ROLE ("my neighbour grows
    // tomatoes", from "My neighbour Priya grows…") or their NAME ("Priya
    // has a garden"), so both are read.
    let about = |pred: &dyn Fn(&Fact) -> bool| -> Vec<&Fact> {
        let mut out: Vec<&Fact> = memory.recall(&key).into_iter().filter(|f| pred(f)).collect();
        if key != who {
            out.extend(memory.recall(&who).into_iter().filter(|f| pred(f)));
        }
        out
    };
    // "What does Hiro do?" asks for everything he does: each verb fact
    // (not possession) and an occupation.
    // Where someone LIVES is not something they do.
    let doing = |f: &Fact| match &f.relation {
        Relation::Other(r) => r != "has" && !r.ends_with(" than") && !matches!(r.as_str(), "lives" | "lived"),
        _ => false,
    };
    let facts = if verb == "do" && wants.is_none() {
        about(&doing)
    } else {
        about(&|f: &Fact| {
            // Where someone LIVES is also where they MOVED to ("Amara moved
            // to Canada last year." answers "Where does Amara live?").
            let moved = verb == "live"
                && wants.is_some()
                && matches!(&f.relation, Relation::Other(r) if lemma(v, r) == "move")
                && f.object.starts_with("to ");
            moved
                || (answers(v, &f.relation, verb)
                    // The phrase may follow an object: "teaches math AT a school".
                    && wants.is_none_or(|set| f.object.split(' ').any(|p| set.contains(&p)))
                    && asked_object.as_ref().is_none_or(|o| {
                        let stored = f.object.to_lowercase();
                        let o = o.trim_start_matches("the ").trim_start_matches("a ");
                        stored.starts_with(o) || stored.starts_with(&format!("the {o}")) || stored.starts_with(&format!("a {o}"))
                    }))
        })
    };
    // How the subject is said: as the user typed a name, else "your sister"
    // — capitalised only where it opens the reply.
    // Asked by a typed NAME ("Does Mochi like dogs?"), answer by it;
    // asked by role ("Does my sister…"), by the role.
    let typed_name = original
        .split_whitespace()
        .map(|w| w.trim_matches(|c: char| !c.is_alphanumeric()))
        .find(|w| w.eq_ignore_ascii_case(&who) && w.starts_with(char::is_uppercase))
        .map(str::to_string);
    let said = match typed_name {
        Some(name) if !who.contains(' ') => name,
        _ if key.contains(' ') || key == recall::USER => recall::speak_of(&key),
        _ => who.clone(),
    };
    let phrased = |f: &Fact| format!("{} {}", f.relation.phrase(), f.object);
    if open {
        if facts.is_empty() {
            return None;
        }
        let said_all: Vec<String> = facts.iter().map(|f| phrased(f)).collect();
        let mut c = said.chars();
        let opening: String = c.next().map(|f| f.to_uppercase().chain(c).collect()).unwrap_or_default();
        return Some(format!("{opening} {}.", said_all.join(" and ")));
    }
    if let Some(f) = facts.iter().find(|f| same_thing(&f.object, &object)) {
        return Some(format!("Yes — {said} {}.", phrased(f)));
    }
    // A No is EARNED: only a stated dislike answers "does X like Y" with No.
    if verb == "like" {
        if let Some(f) = about(&|f: &Fact| f.relation == Relation::Dislikes && same_thing(&f.object, &object)).first() {
            return Some(format!("No — {said} {}.", phrased(f)));
        }
    }
    if facts.is_empty() {
        return None;
    }
    let known: Vec<String> = facts.iter().map(|f| phrased(f)).collect();
    Some(format!("I don't know — I only know that {said} {}.", known.join(" and ")))
}
