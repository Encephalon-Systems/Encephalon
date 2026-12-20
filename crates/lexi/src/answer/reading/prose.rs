//! A reader for PROSE: short passages as a fifth grader meets them — a
//! character doing things in order, a cause and its effect, a few facts about
//! a kind of animal — rather than the world model's templated stories.
//!
//! The passage becomes a list of EVENTS in telling order. Each sentence is
//! split at commas and at connectives (because, so, until, when, and + a new
//! clause or verb), and each piece is tagged by the engine on its own, so a
//! clause the role analysis would fold into a preposition ("until it climbed a
//! tree" reads as `until it`) still arrives as a clause. An event keeps its
//! subject, its main verb as a lemma, the predicate as written, any time
//! phrase ("on Wednesday", "by the fall"), and the connective that joined it.
//!
//! Five kinds of question, each answered only when the text supports it:
//!
//! - **Who did it** — a pronoun subject is resolved by AGREEMENT alone:
//!   number, gender (`lexicon::gender`) and animacy. If more than one earlier
//!   mention survives, the answer is that it is ambiguous; subject
//!   preference is not used, because "the dog chased the cat until it
//!   climbed a tree" is decided by knowing what climbs, which is not here.
//! - **Sequence** — what someone did after or before an event, or first or
//!   last; and when something happened, from its time phrase.
//! - **Cause** — a stated "because" is the answer. Without one, a short
//!   narrative's earlier events are read as its causes and the FIRST as the
//!   root — the reading a child gives — which is an inference, so it is said
//!   as "probably", with the chain as the evidence.
//! - **Inference** — signs of a state (mittens and visible breath mean cold)
//!   from `answer::signs`; a Yes or No is earned by a sign, never by absence.
//! - **Main idea** — the first sentence's subject, when the passage keeps
//!   coming back to it: the topic-sentence convention, checked.

use lexicon_grammaticae::lexicon::animacy::{lookup as animacy, Animacy};
use lexicon_grammaticae::lexicon::gender::{gender_of, Gender};
use lexicon_grammaticae::lexicon::semantics::{get_semantic_field, SemanticField};
use lexicon_grammaticae::roles::verb_lemma;
use lexicon_grammaticae::utils::split_sentences;
use lexicon_grammaticae::{Validator, WordType};

use super::super::signs;

/// One clause of the passage.
#[derive(Clone, Debug)]
struct Event {
    sentence: usize,
    words: Vec<String>,
    tags: Vec<WordType>,
    /// Subject span within `words` (empty when inherited from the clause
    /// before, as in "woke up and brushed his teeth").
    subject: Option<Mention>,
    /// Where the predicate starts (an auxiliary, a modal, "did not"), and
    /// the main verb with its lemma.
    pred: usize,
    verb: usize,
    lemma: String,
    negated: bool,
    /// "on Wednesday", "by the fall", as written.
    time: Option<String>,
    /// The connective that introduced this clause, if any.
    link: Option<String>,
    /// The sequence marker it opened with ("then", "later"), if any.
    marker: Option<String>,
}

/// A noun phrase the passage mentions.
#[derive(Clone, Debug)]
struct Mention {
    /// As written, capitalised where it is a name ("his grandmother", "Mia").
    text: String,
    head: String,
    pronoun: bool,
    plural: bool,
    gender: Option<Gender>,
    /// Can be "he" or "she": a name, a gendered noun, or an animate noun.
    personal: bool,
    /// Can be "it".
    thing: bool,
}

#[derive(Clone, Debug)]
pub(super) struct Prose {
    sentences: Vec<String>,
    events: Vec<Event>,
    /// For each event, what its subject refers to (resolved).
    referents: Vec<Option<Mention>>,
}

const CONNECTIVES: &[&str] = &["because", "so", "until", "when", "while", "after", "before", "since", "and", "but"];
const MARKERS: &[&str] = &["first", "next", "then", "finally", "last", "later", "afterwards", "also", "soon", "suddenly"];
const TIME_NOUNS: &[&str] = &[
    "spring", "summer", "fall", "autumn", "winter", "morning", "afternoon", "evening", "night", "noon",
    "midnight", "monday", "tuesday", "wednesday", "thursday", "friday", "saturday", "sunday", "january",
    "february", "march", "april", "may", "june", "july", "august", "september", "october", "november",
    "december", "day", "days", "week", "weeks", "month", "months", "year", "years", "weekend", "today",
    "tomorrow", "yesterday", "dawn", "dusk", "sunrise", "sunset", "breakfast", "lunch", "dinner",
];
/// Day and month names, written with a capital.
const CALENDAR_NAMES: &[&str] = &[
    "monday", "tuesday", "wednesday", "thursday", "friday", "saturday", "sunday", "january", "february", "march",
    "april", "may", "june", "july", "august", "september", "october", "november", "december",
];
const CLOCK: &[&str] = &["one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten", "eleven", "twelve", "noon", "midnight", "dawn", "dusk"];
/// Places said as a single word after the verb ("waited outside").
const PLACE_ADVERBS: &[&str] = &["outside", "inside", "home", "upstairs", "downstairs", "outdoors", "indoors", "abroad", "there", "here", "nearby", "downtown"];
const PLACE: &[&str] = &["to", "at", "in", "into", "near", "on", "under", "behind", "inside", "from", "across", "through", "up", "onto", "over", "around", "along", "beside", "toward", "towards"];
const DURATION: &[&str] = &["second", "minute", "hour", "day", "week", "month", "year", "while", "night", "afternoon", "morning", "evening", "summer", "winter"];
const FREQUENCY: &[&str] = &["always", "often", "usually", "sometimes", "daily", "weekly", "monthly", "yearly", "nightly", "rarely", "never", "twice", "once"];
const COLLECTIVE: &[&str] = &["class", "team", "family", "group", "crowd", "audience", "band", "club", "crew", "staff", "people"];
const PRONOUNS: &[&str] = &["he", "she", "it", "they", "him", "her", "them"];

fn finite(t: &WordType) -> bool {
    matches!(t, WordType::VerbPast | WordType::VerbSg | WordType::VerbPl | WordType::VerbBe | WordType::Auxiliary)
}

fn nounish(t: &WordType) -> bool {
    matches!(t, WordType::NounSg | WordType::NounPl | WordType::ProperNoun)
}

fn capital(s: &str) -> String {
    let mut c = s.chars();
    c.next().map(|f| f.to_uppercase().collect::<String>() + c.as_str()).unwrap_or_default()
}

fn mention(words: &[String], tags: &[WordType], lo: usize, head: usize) -> Mention {
    let w = &words[head];
    let pronoun = PRONOUNS.contains(&w.as_str());
    let text = (lo..=head)
        .map(|i| if tags[i] == WordType::ProperNoun || words[i] == "i" { capital(&words[i]) } else { words[i].clone() })
        .collect::<Vec<_>>()
        .join(" ");
    let name = tags[head] == WordType::ProperNoun || matches!(w.as_str(), "i" | "we");
    let gender = if pronoun {
        match w.as_str() {
            "he" | "him" => Some(Gender::Male),
            "she" | "her" => Some(Gender::Female),
            _ => None,
        }
    } else {
        gender_of(w)
    };
    let singular = w.strip_suffix('s').unwrap_or(w);
    let animate = name
        || gender.is_some()
        || matches!(animacy(w).or_else(|| animacy(singular)), Some(Animacy::Animate))
        || matches!(get_semantic_field(singular), SemanticField::Human | SemanticField::Animal | SemanticField::Family);
    let human = name || gender.is_some() || matches!(get_semantic_field(singular), SemanticField::Human | SemanticField::Family);
    Mention {
        text,
        head: w.clone(),
        pronoun,
        plural: tags[head] == WordType::NounPl || w == "they" || w == "them",
        gender,
        personal: animate,
        thing: !human,
    }
}

/// The noun phrases of a span, as (start, head) pairs.
fn phrases(words: &[String], tags: &[WordType], lo: usize, hi: usize) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    let mut i = lo;
    while i < hi {
        // "I"/"we" are the speakers — a fixed referent, like a name, never
        // resolved: "Yesterday I walked to the harbor." has a subject.
        let speaker = matches!(words[i].as_str(), "i" | "we") && tags[i] == WordType::PronounSubj;
        if speaker || PRONOUNS.contains(&words[i].as_str()) && matches!(tags[i], WordType::PronounSubj | WordType::PronounObj | WordType::PronounSg3) {
            out.push((i, i));
            i += 1;
            continue;
        }
        let start = i;
        let mut j = i;
        while j < hi && matches!(tags[j], WordType::Determiner | WordType::Adjective | WordType::Number | WordType::Ordinal) {
            j += 1;
        }
        let mut head = None;
        while j < hi && nounish(&tags[j]) {
            head = Some(j);
            j += 1;
        }
        match head {
            // A time word ("on Monday", "in the spring") is never what a
            // pronoun stands for, and a day's name would otherwise pass for
            // a person's.
            Some(h) if TIME_NOUNS.contains(&words[h].as_str()) => i = j,
            Some(h) => {
                out.push((start, h));
                i = j;
            }
            None => i += 1,
        }
    }
    out
}

impl Prose {
    /// Read a passage. Claimed only when at least one sentence yields an
    /// event with a subject; the caller decides whether a passage is due.
    pub(super) fn parse(raw: &str, v: &Validator) -> Option<Self> {
        if raw.contains('?') || raw.len() > 4096 {
            return None;
        }
        let sentences: Vec<String> = split_sentences(raw).into_iter().map(|s| s.trim().to_string()).collect();
        let mut events: Vec<Event> = Vec::new();
        for (si, sentence) in sentences.iter().enumerate() {
            let body = sentence.trim_end_matches(['.', '!']);
            let mut fronted_time: Option<String> = None;
            for chunk in body.split(',').map(str::trim).filter(|c| !c.is_empty()) {
                let d = v.validate(chunk);
                let (words, tags) = (d.words.clone(), d.tags.clone());
                if words.len() != tags.len() {
                    continue;
                }
                for (lo, hi, link) in Self::segments(&words, &tags) {
                    match Self::event(v, si, &words[lo..hi], &tags[lo..hi], link, &events) {
                        Some(mut e) => {
                            if e.time.is_none() {
                                e.time = fronted_time.take();
                            }
                            events.push(e);
                        }
                        // "In the spring", "After three months" on their own.
                        None => fronted_time = Self::time_phrase(&words[lo..hi], &tags[lo..hi]).or(fronted_time),
                    }
                }
            }
        }
        if events.iter().all(|e| e.subject.is_none()) {
            return None;
        }
        let mut prose = Self { sentences, events, referents: Vec::new() };
        // In order, so a pronoun can rest on an earlier pronoun's referent
        // ("Next, she added… Then she poured…").
        for i in 0..prose.events.len() {
            let r = prose.resolve_subject(i);
            prose.referents.push(r);
        }
        Some(prose)
    }

    /// A third-person STORY: past-tense clauses in at least two sentences,
    /// and nobody speaking or spoken to. Such text is a passage to read even
    /// when no specialised reader claims it ("The dog chased the cat up a
    /// tree. The cat stayed there…" was logged as the user's own events).
    /// First-person narration and chat ("My sister moved. She…") stay what
    /// they were, statements for memory.
    pub(super) fn is_narrative(&self) -> bool {
        const PERSONAL: &[&str] = &["i", "me", "my", "mine", "we", "us", "our", "ours", "you", "your", "yours", "i'm", "i've", "we're"];
        let spoken = self.sentences.iter().any(|s| {
            s.split(|c: char| !c.is_alphabetic() && c != '\'').any(|w| PERSONAL.contains(&w.to_lowercase().as_str()))
        });
        let mut told: Vec<usize> = self.events.iter().filter(|e| e.tags[e.verb] == WordType::VerbPast).map(|e| e.sentence).collect();
        let past = told.len();
        told.dedup();
        !spoken && past >= 2 && told.len() >= 2
    }

    /// Split a chunk at connectives that begin a new clause.
    fn segments(words: &[String], tags: &[WordType]) -> Vec<(usize, usize, Option<String>)> {
        let mut out = Vec::new();
        let mut start = 0;
        let mut link: Option<String> = None;
        if words.first().is_some_and(|w| CONNECTIVES.contains(&w.as_str()) && w != "and" && w != "but") {
            link = Some(words[0].clone());
            start = 1;
        }
        for i in start + 1..words.len() {
            let w = words[i].as_str();
            if !CONNECTIVES.contains(&w) || i + 1 >= words.len() {
                continue;
            }
            let rest = &tags[i + 1..];
            let opens_clause = matches!(rest[0], WordType::PronounSubj | WordType::Determiner | WordType::ProperNoun | WordType::NounSg | WordType::NounPl)
                && rest.iter().any(finite);
            // "woke up AND brushed his teeth": a verb straight after "and".
            let opens_predicate = matches!(w, "and" | "but") && matches!(rest[0], WordType::VerbPast | WordType::VerbSg | WordType::VerbPl);
            // "and" between two nouns ("her coat, her hat and her mittens")
            // is not a clause boundary unless what follows has its own verb
            // before the next noun phrase ends.
            if (opens_clause && (w != "and" || tags[..i].iter().any(finite))) || opens_predicate {
                out.push((start, i, link.take()));
                link = Some(w.to_string());
                start = i + 1;
            }
        }
        out.push((start, words.len(), link));
        out
    }

    fn time_phrase(words: &[String], tags: &[WordType]) -> Option<String> {
        // A clock time: "at nine", "at 9", "at eight o'clock".
        let clock = (0..words.len().saturating_sub(1)).find(|&i| {
            words[i] == "at" && (CLOCK.contains(&words[i + 1].as_str()) || words[i + 1].chars().all(|c| c.is_ascii_digit() || c == ':'))
        });
        if let Some(i) = clock {
            let end = if words.get(i + 2).is_some_and(|w| matches!(w.as_str(), "o'clock" | "am" | "pm")) { i + 3 } else { i + 2 };
            return Some(words[i..end].join(" "));
        }
        let p = words.iter().position(|w| TIME_NOUNS.contains(&w.as_str()))?;
        let start = (0..p).rev().find(|&i| tags[i] == WordType::Preposition)?;
        // Only a phrase that is all preposition + determiners/numbers + noun.
        (start + 1..p)
            .all(|i| matches!(tags[i], WordType::Determiner | WordType::Number | WordType::Adjective | WordType::Ordinal))
            .then(|| words[start..=p].join(" "))
    }

    fn event(v: &Validator, sentence: usize, words: &[String], tags: &[WordType], link: Option<String>, before: &[Event]) -> Option<Event> {
        let mut lo = 0;
        let marker = words.first().filter(|w| MARKERS.contains(&w.as_str())).cloned();
        while lo < words.len() && (MARKERS.contains(&words[lo].as_str()) || (words[lo] == "after" && words.get(lo + 1).is_some_and(|w| w == "that"))) {
            lo += if words[lo] == "after" { 2 } else { 1 };
        }
        // A fronted time phrase: "In the summer it grew", "On Wednesday she".
        let mut time = None;
        if lo < words.len() && tags[lo] == WordType::Preposition {
            if let Some(p) = (lo + 1..words.len().min(lo + 5)).find(|&i| TIME_NOUNS.contains(&words[i].as_str())) {
                time = Some(words[lo..=p].join(" "));
                lo = p + 1;
            }
        }
        let mut first_verb = (lo..words.len()).find(|&i| finite(&tags[i]) || (tags[i] == WordType::VerbBase && i > lo))?;
        // "Customers WHO CAME in the afternoon FOUND a sign": a relative
        // clause on the subject has its own verb; the clause's verb is the
        // next finite one after it, and the subject ends at the relativiser.
        let mut subject_end = first_verb;
        if first_verb > lo + 1
            && matches!(words[first_verb - 1].as_str(), "who" | "which" | "that")
            && nounish(&tags[first_verb - 2])
        {
            if let Some(main) = (first_verb + 1..words.len()).find(|&i| finite(&tags[i])) {
                subject_end = first_verb - 1;
                first_verb = main;
            }
        }
        // The main verb: past auxiliaries, "did not", modals.
        let mut verb = first_verb;
        let mut negated = false;
        while verb + 1 < words.len()
            && (matches!(tags[verb], WordType::Auxiliary)
                || matches!(words[verb].as_str(), "did" | "does" | "do" | "had" | "has" | "have" | "was" | "were" | "is" | "are")
                    && (words[verb + 1] == "not" || matches!(tags[verb + 1], WordType::VerbPast | WordType::VerbBase | WordType::VerbPl | WordType::VerbIng)))
        {
            if words[verb + 1] == "not" {
                negated = true;
                verb += 1;
            }
            if verb + 1 < words.len() && matches!(tags[verb + 1], WordType::VerbPast | WordType::VerbBase | WordType::VerbPl | WordType::VerbIng | WordType::VerbSg) {
                verb += 1;
            } else {
                break;
            }
        }
        let subject = phrases(words, tags, lo, subject_end).last().map(|&(s, h)| {
            let mut m = mention(words, tags, s, h);
            // "Tom and Ana", "the dog and the cat": a coordinated subject is
            // plural.
            if words[lo..subject_end].iter().any(|w| w == "and") {
                m.plural = true;
                m.text = words[lo..subject_end].iter().map(|w| capital_if_name(v, w)).collect::<Vec<_>>().join(" ");
            }
            m
        });
        let subject = subject.or_else(|| {
            // VP coordination inherits the previous clause's subject.
            (link.as_deref() == Some("and") || link.as_deref() == Some("but")).then(|| before.last().and_then(|e| e.subject.clone())).flatten()
        });
        if subject.is_none() && link.is_none() && lo == 0 {
            return None;
        }
        let lemma = verb_lemma(v.lexicon, &words[verb], &tags[verb]);
        let time = time.or_else(|| Self::time_phrase(&words[verb..], &tags[verb..]));
        Some(Event { sentence, words: words.to_vec(), tags: tags.to_vec(), subject, pred: first_verb, verb, lemma, negated, time, link, marker })
    }

    /// Every mention an event makes, subject first.
    fn mentions(&self, i: usize) -> Vec<Mention> {
        let e = &self.events[i];
        let mut out: Vec<Mention> = e.subject.iter().cloned().collect();
        for (s, h) in phrases(&e.words, &e.tags, e.verb + 1, e.words.len()) {
            out.push(mention(&e.words, &e.tags, s, h));
        }
        out
    }

    /// Agreement, with a NAME's gender either binding (`strict`) or waived.
    ///
    /// A name's gender is a census CONVENTION, not a fact — `who` already says
    /// "assuming … is a girl's name". So when NOTHING agrees strictly, the
    /// convention yields: in "Sam is happy. She smiled." the only person there
    /// is Sam, and "she" is the text telling us which Sam. A lexical gender
    /// ("the man", "his mother") is never waived, and a name is recognised by
    /// its capital, which a common noun in mid-sentence does not carry.
    fn agrees_as(pronoun: &Mention, m: &Mention, strict: bool) -> bool {
        if m.pronoun {
            return false;
        }
        let named = m.text.starts_with(char::is_uppercase);
        match pronoun.head.as_str() {
            "they" | "them" => m.plural || COLLECTIVE.contains(&m.head.as_str()),
            "it" => !m.plural && m.thing,
            "he" | "him" | "she" | "her" => {
                !m.plural
                    && m.personal
                    && (m.gender.is_none() || m.gender == pronoun.gender || (!strict && named))
            }
            _ => false,
        }
    }

    /// The candidates for a pronoun subject of event `i`: agreeing mentions
    /// in the same sentence before it, else in the sentence before.
    fn candidates(&self, i: usize) -> Vec<Mention> {
        let Some(p) = &self.events[i].subject else { return Vec::new() };
        if !p.pronoun {
            return vec![p.clone()];
        }
        let here = self.events[i].sentence;
        for scope in [here, here.saturating_sub(1)] {
            let mut found: Vec<Mention> = Vec::new();
            for strict in [true, false] {
                for j in (0..i).filter(|&j| self.events[j].sentence == scope) {
                    // An earlier pronoun subject stands for what IT resolved to.
                    let ms = self.mentions(j).into_iter().enumerate().filter_map(|(k, m)| {
                        if k == 0 && m.pronoun { self.referents.get(j).cloned().flatten() } else { Some(m) }
                    });
                    for m in ms.filter(|m| Self::agrees_as(p, m, strict)) {
                        if !found.iter().any(|f| f.head == m.head) {
                            found.push(m);
                        }
                    }
                }
                if !found.is_empty() {
                    break;
                }
            }
            // "he" and "she" default to people: with a person and an animal
            // both agreeing ("Leo fed the cat. Then he…"), the person.
            if matches!(p.head.as_str(), "he" | "she" | "him" | "her") && found.iter().any(|m| !m.thing) {
                found.retain(|m| !m.thing);
            }
            // Across a sentence boundary a subject pronoun continues the last
            // sentence's subject ("First the children saw the lions. Then
            // they saw the bears.") — the strong default of English
            // narrative. NOT within a sentence, where meaning decides ("the
            // dog chased the cat until it climbed a tree") and this reader
            // admits it cannot tell.
            if scope != here && found.len() > 1 {
                let previous = (0..i).rev().find(|&j| self.events[j].sentence == scope).and_then(|j| {
                    let first = (0..=j).find(|&k| self.events[k].sentence == scope)?;
                    self.referents.get(first).cloned().flatten().or_else(|| self.events[first].subject.clone())
                });
                if let Some(subject) = previous.filter(|s| found.iter().any(|m| m.head == s.head)) {
                    return vec![subject];
                }
            }
            if !found.is_empty() {
                return found;
            }
            if scope == 0 {
                break;
            }
        }
        Vec::new()
    }

    fn resolve_subject(&self, i: usize) -> Option<Mention> {
        let c = self.candidates(i);
        (c.len() == 1).then(|| c[0].clone())
    }

    /// Content words of a predicate, for matching a question to an event.
    fn content(words: &[String]) -> Vec<&str> {
        const STOP: &[&str] = &["the", "a", "an", "his", "her", "their", "its", "to", "of", "in", "on", "at", "for", "with", "into", "and", "my", "your", "our", "some", "two", "very", "them", "him", "it", "me", "us"];
        words.iter().map(String::as_str).filter(|w| !STOP.contains(w)).collect()
    }

    /// The event a question's clause describes: same verb lemma, and every
    /// content word of the question's predicate present in the event's.
    fn find(&self, v: &Validator, subject: Option<&str>, clause: &[String]) -> Option<usize> {
        // The question's clause is a fragment ("turn brown"), and tagged
        // alone its verb can read as a noun; its first word with a VERB
        // reading is the verb, whatever the tagger picked.
        let words: Vec<String> = clause.iter().map(|w| w.to_lowercase()).collect();
        const VERBS: [WordType; 5] = [WordType::VerbBe, WordType::VerbPast, WordType::VerbSg, WordType::VerbPl, WordType::VerbBase];
        let verb_tag = |w: &str| VERBS.iter().find(|t| v.lexicon.has_type(w, t)).cloned();
        let first = (0..words.len()).find(|&i| !matches!(words[i].as_str(), "did" | "does" | "do" | "not") && verb_tag(&words[i]).is_some())?;
        // The verb, or past an auxiliary to the main verb as `event` does
        // ("had worked"). Every step is a candidate, because the passage's
        // tagger may have read the next word otherwise: "it was bored" is
        // `be` + adjective there, while bored also reads as the verb bore.
        const AUX: &[&str] = &["had", "has", "have", "was", "were", "is", "are", "am", "been", "be", "could", "would", "can", "will", "should", "might", "must"];
        let mut candidates = vec![first];
        let mut vi = first;
        while AUX.contains(&words[vi].as_str()) {
            match (vi + 1..words.len()).find(|&j| words[j] != "not") {
                Some(j) if verb_tag(&words[j]).is_some() => {
                    vi = j;
                    candidates.push(j);
                }
                _ => break,
            }
        }
        let negated = words.iter().any(|w| w == "not");
        candidates.into_iter().rev().find_map(|vi| {
            let lemma = verb_lemma(v.lexicon, &words[vi], &verb_tag(&words[vi])?);
            let wanted: Vec<&str> = Self::content(&words[vi + 1..]);
            self.events.iter().enumerate().position(|(i, e)| {
                let theirs: Vec<String> = e.words[e.verb + 1..].iter().map(|w| w.trim_end_matches('s').to_string()).collect();
                e.lemma == lemma
                    && e.negated == negated
                    && wanted.iter().all(|w| theirs.iter().any(|t| t == w.trim_end_matches('s')))
                    && subject.is_none_or(|s| self.is_subject(i, s))
            })
        })
    }

    /// Does event `i`'s subject (resolved) match the phrase `s`?
    fn is_subject(&self, i: usize, s: &str) -> bool {
        // "when did HE plant them": the question's pronoun names whoever the
        // event's subject is, if that agrees (number, gender, animacy).
        if PRONOUNS.contains(&s) {
            let p = mention(&[s.to_string()], &[WordType::PronounSubj], 0, 0);
            let e = self.events[i].subject.as_ref();
            return e.is_some_and(|m| m.head == s)
                || self.referents[i].as_ref().or(e).is_some_and(|m| Self::agrees_as(&p, m, false));
        }
        let s = s.trim_start_matches("the ");
        let head = s.rsplit(' ').next().unwrap_or(s);
        let m = self.referents[i].as_ref().or(self.events[i].subject.as_ref());
        m.is_some_and(|m| m.head == head || m.head.trim_end_matches('s') == head.trim_end_matches('s'))
    }

    fn told(&self, i: usize) -> String {
        let e = &self.events[i];
        let who = self.referents[i].as_ref().or(e.subject.as_ref()).map(|m| m.text.clone()).unwrap_or_default();
        let rest = e.words[e.pred..].join(" ");
        capital(format!("{who} {rest}").trim())
    }

    fn sentence_of(&self, i: usize) -> String {
        self.sentences[self.events[i].sentence].clone()
    }

    pub(super) fn answer(&self, v: &Validator, q: &str) -> Option<(String, String)> {
        let q = q.trim().trim_end_matches('?').trim().to_lowercase();
        if std::env::var_os("LEXI_PROSE_TRACE").is_some() {
            for (i, e) in self.events.iter().enumerate() {
                eprintln!(
                    "PROSE {i} s{} link={:?} subj={:?} -> {:?} verb={}({}) neg={} time={:?} | {}",
                    e.sentence, e.link, e.subject.as_ref().map(|m| &m.text),
                    self.referents[i].as_ref().map(|m| &m.text), e.words[e.verb], e.lemma, e.negated, e.time, e.words.join(" ")
                );
            }
            eprintln!("PROSE Q {q:?}");
        }
        let words: Vec<String> = q.split_whitespace().map(str::to_string).collect();
        if q.contains("mostly about") || q.contains("main idea") || q == "what is the story about" || q == "what is the passage about" {
            return self.main_idea();
        }
        // "What happened first?" — the telling order IS story order here.
        if matches!(q.as_str(), "what happened first" | "what happened at the beginning" | "what happened at the start") {
            let i = (0..self.events.len()).next()?;
            return Some((format!("{}.", self.told(i)), self.sentence_of(i)));
        }
        if matches!(q.as_str(), "what happened last" | "what happened at the end" | "how did it end") {
            let i = self.events.len().checked_sub(1)?;
            return Some((format!("{}.", self.told(i)), self.sentence_of(i)));
        }
        if let Some(answer) = self.refers(&q) {
            return Some(answer);
        }
        if let Some(answer) = self.beneficiary(v, &q) {
            return Some(answer);
        }
        if let Some(rest) = q.strip_prefix("who ") {
            return self.who(v, rest);
        }
        // "What chased the cat?" — a subject question, as "who" is for people.
        if let Some(rest) = q.strip_prefix("what ") {
            let first = rest.split_whitespace().next().unwrap_or("");
            let finite_verb = [WordType::VerbPast, WordType::VerbSg].iter().any(|t| v.lexicon.has_type(first, t));
            if finite_verb && !matches!(first, "did" | "does" | "do" | "was" | "were" | "is" | "are" | "has" | "had" | "happened") {
                return self.who(v, rest);
            }
        }
        if let Some(rest) = q.strip_prefix("when did ").or_else(|| q.strip_prefix("when does ")) {
            let (_, _, i) = self.do_question(v, rest)?;
            if let Some(time) = self.events[i].time.clone() {
                // Months and days keep their capital: "In December."
                let time = time.split(' ').map(|w| if CALENDAR_NAMES.contains(&w) { capital(w) } else { w.to_string() });
                return Some((format!("{}.", capital(&time.collect::<Vec<_>>().join(" "))), self.sentence_of(i)));
            }
            // No time phrase, but told in sequence ("Then it climbed down"):
            // it happened after the event before it — and when that event
            // lasted "until" something, after THAT ("hid there until the fox
            // left. Then it came out": after the fox left).
            let e = &self.events[i];
            if i > 0 && matches!(e.marker.as_deref(), Some("then" | "next" | "later" | "afterwards" | "finally")) {
                let p = &self.events[i - 1];
                let after = match p.words.iter().skip(p.verb + 1).position(|w| w == "until") {
                    Some(k) if k + p.verb + 2 < p.words.len() => p.words[k + p.verb + 2..].join(" "),
                    _ => lower_first(&self.told(i - 1)),
                };
                return Some((
                    format!("After {after}."),
                    format!("{} {}", self.sentence_of(i - 1), self.sentence_of(i)),
                ));
            }
            return None;
        }
        if let Some(rest) = q.strip_prefix("how long did ").or_else(|| q.strip_prefix("how long does ")) {
            return self.duration(v, rest);
        }
        if let Some(rest) = q.strip_prefix("how often did ").or_else(|| q.strip_prefix("how often does ")) {
            return self.frequency(v, rest);
        }
        if let Some(rest) = q.strip_prefix("how many ") {
            return self.how_many(v, rest);
        }
        if let Some(rest) = q.strip_prefix("what did ") {
            return self.sequence(v, rest);
        }
        // "Where did Tom walk?" — the place phrase after the event's verb.
        if let Some(rest) = q.strip_prefix("where did ").or_else(|| q.strip_prefix("where does ")) {
            return self.place(v, rest);
        }
        if let Some(rest) = q.strip_prefix("why did ") {
            return self.why(v, rest);
        }
        if matches!(words.first().map(String::as_str), Some("was" | "were" | "did" | "is" | "are" | "does")) {
            if let Some(answer) = signs::answer(&self.sentences, &q) {
                return Some(answer);
            }
        }
        if let Some(rest) = q.strip_prefix("did ") {
            return self.yes_no(v, rest);
        }
        None
    }

    /// "Who does she refer to?", "What does “it” refer to?": every clause
    /// with that pronoun as its subject, and what each resolved to. One
    /// referent throughout is the answer; several are said as ambiguous.
    fn refers(&self, q: &str) -> Option<(String, String)> {
        let rest = q.strip_prefix("who does ").or_else(|| q.strip_prefix("what does "))?;
        let pronoun = rest.strip_suffix(" refer to")?.trim_matches(|c: char| !c.is_alphabetic());
        if !PRONOUNS.contains(&pronoun) {
            return None;
        }
        let uses: Vec<usize> = (0..self.events.len())
            .filter(|&i| self.events[i].subject.as_ref().is_some_and(|m| m.pronoun && m.head == pronoun))
            .collect();
        let &first = uses.first()?;
        let mut found: Vec<Mention> = Vec::new();
        for &i in &uses {
            for m in self.candidates(i) {
                if !found.iter().any(|f| f.head == m.head) {
                    found.push(m);
                }
            }
        }
        let evidence = uses.iter().map(|&i| self.sentence_of(i)).collect::<Vec<_>>().join(" ");
        match found.as_slice() {
            [] => None,
            [one] => Some((format!("{}.", capital(&one.text)), format!("{evidence} — \"{pronoun}\" can only mean {}.", one.text))),
            many => Some((
                format!("I can't tell — \"{pronoun}\" could be {}.", many.iter().map(|m| m.text.as_str()).collect::<Vec<_>>().join(" or ")),
                self.sentence_of(first),
            )),
        }
    }

    /// "Who was the cake for?", "Who did Priya bake a cake for?": the "for"
    /// phrase of the event whose object it is. "for her grandmother's
    /// birthday" names the grandmother: the person is the possessor.
    fn beneficiary(&self, v: &Validator, q: &str) -> Option<(String, String)> {
        let rest = q.strip_prefix("who ")?.strip_suffix(" for")?;
        let i = if let Some(thing) = rest.strip_prefix("was ").or_else(|| rest.strip_prefix("is ")) {
            let head = thing.rsplit(' ').next()?;
            self.events.iter().position(|e| {
                let f = e.words.iter().position(|w| w == "for");
                f.is_some_and(|f| e.words[e.verb + 1..f].iter().any(|w| w == head))
            })?
        } else {
            let rest = rest.strip_prefix("did ").or_else(|| rest.strip_prefix("does "))?;
            self.do_question(v, rest)?.2
        };
        let e = &self.events[i];
        let f = (e.verb + 1..e.words.len()).find(|&k| e.words[k] == "for")?;
        // The phrase runs to the next preposition or connective. Read by
        // shape: "her" there is a determiner, not the pronoun.
        let end = (f + 1..e.words.len())
            .find(|&k| matches!(e.tags[k], WordType::Preposition | WordType::Conjunction))
            .unwrap_or(e.words.len());
        if end == f + 1 {
            return None;
        }
        let whose = (f + 1..end).find(|&k| e.words[k] == "'s" || e.words[k].ends_with("'s"));
        let who = match whose {
            Some(k) if e.words[k] == "'s" => e.words[f + 1..k].join(" "),
            Some(k) => format!("{} {}", e.words[f + 1..k].join(" "), e.words[k].trim_end_matches("'s")).trim().to_string(),
            None => e.words[f + 1..end].join(" "),
        };
        if TIME_NOUNS.contains(&who.rsplit(' ').next().unwrap_or("")) {
            return None;
        }
        Some((format!("{}.", capital(&who)), self.sentence_of(i)))
    }

    /// "Where did she wait?": the place phrase after the verb, or a place
    /// adverb ("outside", "home"). "there" is the place named before it.
    /// A trailing "first" asks for the earliest such event, which `find`
    /// already returns.
    fn place(&self, v: &Validator, rest: &str) -> Option<(String, String)> {
        let rest = rest.strip_suffix(" first").unwrap_or(rest);
        let Some((_, _, i)) = self.do_question(v, rest) else {
            return self.moved_object(rest);
        };
        let place = self.place_of(i)?;
        if place == "there" {
            let (earlier, j) = (0..i).rev().find_map(|j| self.place_of(j).filter(|p| p != "there").map(|p| (p, j)))?;
            return Some((format!("{}.", capital(&earlier)), format!("{} {}", self.sentence_of(j), self.sentence_of(i))));
        }
        Some((format!("{}.", capital(&place)), self.sentence_of(i)))
    }

    /// "Where did the cat go?" over "The dog chased the cat up a tree.":
    /// the cat went nowhere as a subject, but it is the object of a clause
    /// with a direction ("up a tree", "into the barn"), which is where it went.
    fn moved_object(&self, rest: &str) -> Option<(String, String)> {
        let who = rest.strip_suffix(" go")?;
        let head = who.rsplit(' ').next()?;
        (0..self.events.len()).rev().find_map(|i| {
            let e = &self.events[i];
            let &(_, h) = phrases(&e.words, &e.tags, e.verb + 1, e.words.len()).first()?;
            if e.words[h] != head || e.tags.get(h + 1) != Some(&WordType::Preposition) {
                return None;
            }
            if !matches!(e.words[h + 1].as_str(), "up" | "down" | "into" | "onto" | "to" | "across" | "over" | "out" | "through" | "toward" | "towards") {
                return None;
            }
            let place = self.place_of(i)?;
            Some((format!("{}.", capital(&place)), self.sentence_of(i)))
        })
    }

    fn place_of(&self, i: usize) -> Option<String> {
        let e = &self.events[i];
        let p = (e.verb + 1..e.words.len()).find(|&k| {
            PLACE.contains(&e.words[k].as_str()) && e.tags[k] == WordType::Preposition
                // "at nine" is a time, not a place.
                && !(e.words[k] == "at" && e.words.get(k + 1).is_some_and(|w| CLOCK.contains(&w.as_str())))
                || PLACE_ADVERBS.contains(&e.words[k].as_str())
        })?;
        if PLACE_ADVERBS.contains(&e.words[p].as_str()) {
            return Some(e.words[p].clone());
        }
        // To the end of the phrase: the next preposition or connective.
        let end = (p + 1..e.words.len())
            .find(|&k| matches!(e.tags[k], WordType::Preposition | WordType::Conjunction) && k > p + 1)
            .unwrap_or(e.words.len());
        // A duration or a time is not where.
        let phrase = &e.words[p..end];
        if phrase.iter().any(|w| TIME_NOUNS.contains(&w.as_str())) {
            return None;
        }
        Some(phrase.join(" "))
    }

    /// "How long did she wait?": "for an hour", "for three days".
    fn duration(&self, v: &Validator, rest: &str) -> Option<(String, String)> {
        let (_, _, i) = self.do_question(v, rest)?;
        let e = &self.events[i];
        let f = (e.verb + 1..e.words.len()).find(|&k| {
            e.words[k] == "for"
                && (k + 1..e.words.len().min(k + 4)).any(|j| DURATION.contains(&e.words[j].trim_end_matches('s')))
        })?;
        let end = (f + 1..e.words.len()).find(|&j| DURATION.contains(&e.words[j].trim_end_matches('s')))?;
        Some((format!("{}.", capital(&e.words[f..=end].join(" "))), self.sentence_of(i)))
    }

    /// "How often did he pick tomatoes?": "every morning", "twice a week".
    fn frequency(&self, v: &Validator, rest: &str) -> Option<(String, String)> {
        let (_, _, i) = self.do_question(v, rest)?;
        let e = &self.events[i];
        if let Some(k) = (e.verb + 1..e.words.len()).find(|&k| matches!(e.words[k].as_str(), "every" | "each")) {
            let end = (k + 1..e.words.len()).find(|&j| TIME_NOUNS.contains(&e.words[j].as_str()))?;
            return Some((format!("{}.", capital(&e.words[k..=end].join(" "))), self.sentence_of(i)));
        }
        let k = (e.pred..e.words.len()).find(|&k| FREQUENCY.contains(&e.words[k].as_str()))?;
        Some((format!("{}.", capital(&e.words[k])), self.sentence_of(i)))
    }

    /// "How many slices did her grandmother eat?": the number counting that
    /// noun in the event. Nothing is counted that the event does not state.
    fn how_many(&self, v: &Validator, rest: &str) -> Option<(String, String)> {
        let (noun, clause) = rest.split_once(" did ").or_else(|| rest.split_once(" does "))?;
        let noun = noun.rsplit(' ').next()?;
        let (_, _, i) = self.do_question(v, clause)?;
        let e = &self.events[i];
        if !Self::same_relations(clause, e) {
            return None;
        }
        let n = (e.verb + 1..e.words.len()).find(|&k| e.words[k].trim_end_matches('s') == noun.trim_end_matches('s'))?;
        let count = (e.verb + 1..n).rev().find(|&k| matches!(e.tags[k], WordType::Number) || e.words[k].chars().all(|c| c.is_ascii_digit()))?;
        // Only the numeral directly counting it ("two slices", "two big slices").
        if !(count + 1..n).all(|k| e.tags[k] == WordType::Adjective) {
            return None;
        }
        Some((format!("{}.", capital(&e.words[count])), self.sentence_of(i)))
    }

    /// `find` matches content words only, so "AT the bridge" would match an
    /// event "NEAR the bridge". A count or a Yes is a claim about THAT
    /// event: every relation the question names must be the event's own.
    fn same_relations(question: &str, e: &Event) -> bool {
        const RELATIONS: &[&str] = &["at", "near", "in", "on", "by", "under", "behind", "beside", "inside", "from", "with", "into", "onto", "over", "across", "through", "before", "after"];
        question.split_whitespace().filter(|w| RELATIONS.contains(w)).all(|w| e.words.iter().any(|x| x == w))
    }

    /// "Did Leah wait outside?": Yes when an event says so. No is earned
    /// only by the passage saying it did NOT — never read from absence.
    fn yes_no(&self, v: &Validator, rest: &str) -> Option<(String, String)> {
        if let Some((_, _, i)) = self.do_question(v, rest) {
            if !Self::same_relations(rest, &self.events[i]) {
                return None;
            }
            return Some((format!("Yes, {}.", lower_first(&self.told(i))), self.sentence_of(i)));
        }
        let words: Vec<&str> = rest.split_whitespace().collect();
        let negated = (1..words.len()).find_map(|k| {
            let clause: Vec<String> = std::iter::once("not").chain(words[k..].iter().copied()).map(str::to_string).collect();
            let subject = words[..k].join(" ");
            self.find(v, Some(&subject), &clause)
        })?;
        Some((format!("No, {}.", lower_first(&self.told(negated))), self.sentence_of(negated)))
    }

    /// "the students arrive late" -> ("the students", [arrive, late]): the
    /// subject of a do-question is everything before its base verb. The
    /// question's own tagging is not trusted for where that is — "did the
    /// LEAVES turn brown" can read `leaves` as the verb — so every split at a
    /// word with a verb reading is tried, and the first that names an event
    /// in the passage wins.
    fn do_question(&self, v: &Validator, rest: &str) -> Option<(String, Vec<String>, usize)> {
        let words: Vec<String> = rest.split_whitespace().map(str::to_string).collect();
        (1..words.len()).find_map(|k| {
            let verbish = [WordType::VerbBase, WordType::VerbPl, WordType::VerbPast]
                .iter()
                .any(|t| v.lexicon.has_type(&words[k], t));
            if !verbish {
                return None;
            }
            let subject = words[..k].join(" ");
            let clause = words[k..].to_vec();
            let i = self.find(v, Some(&subject), &clause)?;
            Some((subject, clause, i))
        })
    }

    fn who(&self, v: &Validator, rest: &str) -> Option<(String, String)> {
        let clause: Vec<String> = rest.split_whitespace().map(str::to_string).collect();
        let i = self.find(v, None, &clause)?;
        let e = &self.events[i];
        let subject = e.subject.as_ref()?;
        if !subject.pronoun {
            return Some((format!("{}.", capital(&subject.text)), self.sentence_of(i)));
        }
        let c = self.candidates(i);
        match c.as_slice() {
            [one] => {
                let assumed = match (one.gender, one.text.chars().next().is_some_and(char::is_uppercase)) {
                    // The pronoun overrode the name's convention: there is
                    // nothing to assume, the text said which.
                    (Some(g), true) if Some(g) != subject.gender => String::new(),
                    (Some(g), true) => format!(" (assuming {} is a {}'s name)", one.text, if g == Gender::Female { "girl" } else { "boy" }),
                    _ => String::new(),
                };
                Some((
                    format!("{}.", capital(&one.text)),
                    format!("{} — \"{}\" can only mean {}{assumed}.", self.sentence_of(i), subject.head, one.text),
                ))
            }
            [] => None,
            many => Some((
                format!(
                    "I can't tell — \"{}\" could be {}.",
                    subject.head,
                    many.iter().map(|m| m.text.as_str()).collect::<Vec<_>>().join(" or ")
                ),
                self.sentence_of(i),
            )),
        }
    }

    fn sequence(&self, v: &Validator, rest: &str) -> Option<(String, String)> {
        // "ana do after she added the eggs" / "tom do before he ate breakfast"
        for (sep, forward) in [(" do after ", true), (" do before ", false)] {
            if let Some((who, anchor)) = rest.split_once(sep) {
                let anchor: Vec<String> = anchor.split_whitespace().map(str::to_string).collect();
                let a = self.find(v, None, &anchor)?;
                let pick = if forward {
                    (a + 1..self.events.len()).find(|&j| self.is_subject(j, who))
                } else {
                    (0..a).rev().find(|&j| self.is_subject(j, who))
                };
                let j = pick?;
                return Some((format!("{}.", self.told(j)), format!("{} {}", self.sentence_of(a.min(j)), self.sentence_of(a.max(j)))));
            }
        }
        // "the class see first" / "rosa read last"
        let words: Vec<&str> = rest.split_whitespace().collect();
        let (last, body) = words.split_last()?;
        let order = match *last {
            "first" => true,
            "last" => false,
            // "what did lily plant" — the object of the event itself.
            _ => {
                let (_, _, j) = self.do_question(v, rest)?;
                let e = &self.events[j];
                let found = phrases(&e.words, &e.tags, e.verb + 1, e.words.len());
                let &(s0, mut h) = found.first()?;
                let _ = &found;
                // "grew tomatoes AND peppers": a coordinated object is one
                // answer — the first conjunct alone leaves half of it out.
                // By shape, not by phrase: "peppers" can read as a verb in
                // the clause's own tagging. Through "and" to the next
                // determiner, preposition or time word.
                while e.words.get(h + 1).is_some_and(|w| w == "and") && h + 2 < e.words.len() {
                    let mut k = h + 2;
                    while k < e.words.len()
                        && !matches!(e.tags[k], WordType::Preposition | WordType::Conjunction)
                        && !(k > h + 2 && e.tags[k] == WordType::Determiner)
                        && !TIME_NOUNS.contains(&e.words[k].as_str())
                    {
                        k += 1;
                    }
                    if k == h + 2 {
                        break;
                    }
                    h = k - 1;
                }
                let object = e.words[s0..=h].join(" ");
                return Some((format!("{}.", capital(&object)), self.sentence_of(j)));
            }
        };
        let (subject, _, found) = self.do_question(v, &body.join(" "))?;
        let lemma = self.events[found].lemma.clone();
        let mut hits = (0..self.events.len()).filter(|&j| self.events[j].lemma == lemma && self.is_subject(j, &subject));
        let j = if order { hits.next()? } else { hits.last()? };
        let e = &self.events[j];
        let object = phrases(&e.words, &e.tags, e.verb + 1, e.words.len()).first().map(|&(s, h)| e.words[s..=h].join(" "))?;
        Some((format!("{}.", capital(&object)), self.sentence_of(j)))
    }

    fn why(&self, v: &Validator, rest: &str) -> Option<(String, String)> {
        let (_, _, i) = self.do_question(v, rest)?;
        let e = &self.events[i];
        // A stated cause in the same sentence.
        let next = self.events.get(i + 1).filter(|n| n.sentence == e.sentence);
        if next.is_some_and(|n| matches!(n.link.as_deref(), Some("because" | "since"))) {
            return Some((format!("Because {}.", self.told(i + 1).to_lowercase_first()), self.sentence_of(i)));
        }
        if matches!(e.link.as_deref(), Some("because" | "since")) && i > 0 {
            // The question named the cause clause itself; nothing to add.
            return None;
        }
        // "Leah arrived late, so she waited outside": a "so" clause is the
        // result, and the clause before it is the stated cause.
        if e.link.as_deref() == Some("so") && i > 0 && self.events[i - 1].sentence == e.sentence {
            return Some((format!("Because {}.", lower_first(&self.told(i - 1))), self.sentence_of(i)));
        }
        let purpose = next.filter(|n| n.link.as_deref() == Some("so")).map(|_| self.told(i + 1));
        // "flooded after a week of heavy rain": an AFTER phrase on the event.
        let after = e.words.iter().position(|w| w == "after").filter(|&p| p > e.verb).map(|p| e.words[p + 1..].join(" "));
        // The event's own AFTER phrase is the closer cause; only without one
        // do the passage's earlier events stand in.
        let (cause, evidence) = if let Some(a) = after {
            (format!("of {a}"), format!("Nothing says why outright, so what it came after is read as the cause: {}", self.sentences[e.sentence]))
        } else {
            let first = self.events.iter().position(|x| x.sentence == 0)?;
            if e.sentence == 0 {
                return None;
            }
            let chain = (0..=e.sentence).map(|s| self.sentences[s].as_str()).collect::<Vec<_>>().join(" ");
            (self.told(first), format!("Nothing says why outright, so the earlier events are read as causes: {chain}"))
        };
        let mut reply = format!("Probably because {}.", lower_first(&cause));
        if let Some(p) = purpose {
            reply.push_str(&format!(" That was so {}.", lower_first(&p)));
        }
        Some((reply, evidence))
    }

    fn main_idea(&self) -> Option<(String, String)> {
        let first = self.events.first()?;
        let topic = first.subject.clone()?;
        if self.sentences.len() < 2 {
            return None;
        }
        // The topic must come back: by name anywhere in a later sentence
        // ("Without bees, …" has no verb and so no event), or as a pronoun
        // that resolves to it.
        let stem = topic.head.trim_end_matches('s');
        let named = self.sentences[1..].iter().any(|s| {
            s.split(|c: char| !c.is_alphabetic()).any(|w| w.to_lowercase().trim_end_matches('s') == stem)
        });
        let returns = named
            || (1..self.events.len()).any(|i| {
                self.events[i].sentence > 0 && self.referents[i].as_ref().is_some_and(|m| m.head == topic.head)
            });
        if !returns {
            return None;
        }
        let evidence = format!("The first sentence is about {}, and the passage keeps coming back to it: {}", topic.text, self.sentences.join(" "));
        if topic.personal && !topic.thing {
            // A passage about a person is about what they did.
            return Some((format!("It is mostly about how {}.", lower_first(&self.told(0))), evidence));
        }
        Some((format!("It is mostly about {}.", topic.text), evidence))
    }
}

fn lower_first(s: &str) -> String {
    // Keep a name's capital: only lowercase a leading article or pronoun.
    let mut it = s.splitn(2, ' ');
    let first = it.next().unwrap_or("");
    let rest = it.next().map(|r| format!(" {r}")).unwrap_or_default();
    let lowered = if matches!(first, "The" | "A" | "An" | "His" | "Her" | "Their" | "Its" | "He" | "She" | "They" | "It" | "Many" | "Some") {
        first.to_lowercase()
    } else {
        first.to_string()
    };
    format!("{lowered}{rest}")
}

trait LowerFirst {
    fn to_lowercase_first(&self) -> String;
}

impl LowerFirst for String {
    fn to_lowercase_first(&self) -> String {
        lower_first(self)
    }
}

fn capital_if_name(v: &Validator, w: &str) -> String {
    if v.lexicon.has_type(w, &WordType::ProperNoun) && !v.lexicon.has_type(w, &WordType::NounSg) {
        capital(w)
    } else {
        w.to_string()
    }
}
