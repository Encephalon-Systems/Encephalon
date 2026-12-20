//! The last resort for a multiple-choice question about a passage: when no
//! rule proves a choice, pick the one the passage's own words support best.
//!
//! The core is the sliding-window-plus-distance baseline for passage-based
//! multiple choice (Richardson et al., MCTest, 2013): each choice is scored
//! by the densest stretch of the passage containing the question's and the
//! choice's words, each weighted by how rare it is in this passage, less a
//! penalty when the question's words and the choice's words lie far apart.
//! Three things adapt it to test questions:
//! - "paragraph 6 of Emma", "lines 9–15": only those paragraphs or lines
//!   are searched, in the document the title names;
//! - a choice's words also match their thesaurus synonyms, at half weight
//!   (a quarter for a synonym's synonym), since options paraphrase;
//! - when the choices are themselves quotations from the passage, each is
//!   compared with the question's claim instead, which the passage cannot
//!   tell apart.
//!
//! It reads overlap, not meaning: the result is a guess, and is said as one.
use std::collections::{HashMap, HashSet};

/// Words that carry no evidence of their own.
const STOP: &[&str] = &[
    "a", "about", "above", "after", "again", "all", "also", "am", "an", "and", "any", "are",
    "as", "at", "be", "because", "been", "before", "being", "best", "both", "but", "by", "can",
    "could", "did", "do", "does", "doing", "during", "each", "for", "from", "had", "has",
    "have", "having", "he", "her", "here", "hers", "him", "his", "how", "i", "if", "in",
    "into", "is", "it", "its", "just", "may", "me", "might", "more", "most", "much", "must",
    "my", "no", "nor", "not", "of", "on", "once", "one", "only", "or", "other", "our", "out",
    "over", "own", "same", "she", "should", "so", "some", "such", "than", "that", "the",
    "their", "them", "then", "there", "these", "they", "this", "those", "through", "to",
    "too", "under", "until", "up", "us", "very", "was", "we", "were", "what", "when", "where",
    "which", "while", "who", "whom", "why", "will", "with", "would", "you", "your",
    // The question's own frame names no evidence.
    "author", "authors", "passage", "paragraph", "paragraphs", "article", "articles",
    "story", "poem", "poems", "excerpt", "excerpts", "sentence", "sentences", "line", "lines",
    "statement", "word", "words", "phrase", "detail", "details", "text", "reader", "readers",
    "mainly", "probably", "likely", "describes", "describe", "explain", "explains", "suggest",
    "suggests", "support", "supports", "according", "based", "read",
    "following", "claim", "idea", "evidence", "answer", "part", "box", "speaker",
];

/// A crude stem: enough that "dropped" meets "drop" and "stories" meets
/// "story". Both sides go through it, so it only needs to be consistent.
fn stem(w: &str) -> String {
    let w = w.trim_end_matches("'s").trim_end_matches('\'');
    let n = w.len();
    let cut = |suffix: &str, keep: usize| n > suffix.len() + keep && w.ends_with(suffix);
    let mut s = if n == 4 && w.ends_with("sed") {
        // "used" is "use"; too short for the general rule.
        w[..3].to_owned()
    } else if cut("ies", 2) {
        format!("{}y", &w[..n - 3])
    } else if cut("ing", 3) {
        w[..n - 3].to_owned()
    } else if cut("ed", 3) {
        w[..n - 2].to_owned()
    } else if cut("ly", 3) {
        w[..n - 2].to_owned()
    } else if cut("es", 3) && !w.ends_with("ses") {
        w[..n - 2].to_owned()
    } else if cut("s", 2) && !w.ends_with("ss") && !w.ends_with("us") {
        w[..n - 1].to_owned()
    } else {
        w.to_owned()
    };
    // "dropp(ed)" -> "drop", "runn(ing)" -> "run".
    let b = s.as_bytes();
    if s.len() >= 4 && b[s.len() - 1] == b[s.len() - 2] && !b"aeioulsz".contains(&b[s.len() - 1]) {
        s.pop();
    }
    // "smil(ing)" and "smile" both reduce to "smil".
    if s.len() >= 4 && s.ends_with('e') {
        s.pop();
    }
    // "us(ed)" is "use", not the pronoun.
    if s.len() <= 2 && w.len() > s.len() {
        s.push('e');
    }
    s
}

fn words(text: &str) -> impl Iterator<Item = String> + '_ {
    text.split(|c: char| !(c.is_alphanumeric() || c == '\'' || c == '’'))
        .map(|w| w.replace('’', "'").to_lowercase())
        .filter(|w| !w.is_empty() && w != "'")
}

fn tokens(text: &str) -> Vec<String> {
    words(text).map(|w| stem(&w)).collect()
}

fn stop() -> HashSet<String> {
    STOP.iter().map(|w| stem(w)).collect()
}

fn content(text: &str) -> Vec<String> {
    let stop = stop();
    tokens(text).into_iter().filter(|w| !stop.contains(w)).collect()
}

/// A choice's stems with their weight factors: its own words 1, their
/// synonyms 1/2, the synonyms' synonyms 1/4.
fn expanded(choice: &str) -> HashMap<String, f64> {
    let stop = stop();
    let mut out: HashMap<String, f64> = HashMap::new();
    let mut put = |w: &str, f: f64| {
        for s in tokens(w) {
            if !stop.contains(&s) {
                let e = out.entry(s).or_insert(0.);
                *e = e.max(f);
            }
        }
    };
    for w in words(choice) {
        if stop.contains(&stem(&w)) {
            continue;
        }
        put(&w, 1.);
        for s in lexicon_grammaticae::thesaurus::synonyms(&w) {
            put(&s, 0.5);
            for t in lexicon_grammaticae::thesaurus::synonyms(&s) {
                put(&t, 0.25);
            }
        }
    }
    out
}

/// The question sentence itself: the stem's last sentence, without the box
/// or the quotation that may come before it.
fn asked(stem: &str) -> &str {
    let s = stem.trim_end();
    let body = s.strip_suffix('?').unwrap_or(s);
    let start = body
        .rfind(['.', '!', '?', '”', '"'])
        .map_or(0, |i| i + body[i..].chars().next().map_or(1, char::len_utf8));
    s[start..].trim()
}

/// The question asks for the choice that does NOT fit.
pub fn negative(q: &str) -> bool {
    let q = asked(q).to_lowercase();
    let q = format!(" {q} ");
    [" except", " not ", " least ", "not true", "not supported", "false", "does not", "do not"]
        .iter()
        .any(|k| q.contains(k))
}

/// One document of a passage: its heading (title, byline) and its numbered
/// paragraphs or lines, as (number, text).
struct Document {
    heading: String,
    parts: Vec<(u32, String)>,
}

/// Split a passage at its paragraph numbers ("… her. 6 That said, Alma
/// suffered.") or poem line numbers (5, 10, 15 …). Numbering that restarts
/// at 1 begins another document.
fn documents(passage: &str) -> Vec<Document> {
    let toks: Vec<&str> = passage.split_whitespace().collect();
    let mut docs: Vec<Document> = vec![Document { heading: String::new(), parts: vec![] }];
    let mut last = 0u32;
    let mut step = 1u32;
    let mut current: Option<String> = None;
    for (i, t) in toks.iter().enumerate() {
        let next = toks.get(i + 1).copied().unwrap_or("");
        let starts = next.chars().next().is_some_and(|c| c.is_uppercase() || "“\"‘'(—[".contains(c));
        let n = t.parse::<u32>().ok().filter(|_| t.len() <= 3 && !next.is_empty());
        let marker = match n {
            Some(1) if starts => Some((1, 1)),
            Some(5) if last == 0 || (step == 1 && last != 4) => Some((5, 5)),
            Some(v) if step == 1 && v == last + 1 && starts && last > 0 => Some((v, 1)),
            Some(v) if step == 5 && v == last + 5 => Some((v, 5)),
            _ => None,
        };
        // A 5 that is really the fifth paragraph is caught above by last == 4.
        let marker = marker.filter(|&(v, s)| !(v == 5 && s == 5 && last == 4));
        if let Some((v, s)) = marker {
            let doc = docs.last_mut().unwrap();
            if let Some(text) = current.take() {
                doc.parts.push((last, text));
            }
            let restart = v == 1 || (v == 5 && s == 5 && step == 1 && last > 0);
            if restart && !docs.last().unwrap().parts.is_empty() {
                // Nothing marks where the last paragraph ends and the next
                // title begins: the next document's heading is the text just
                // before its first number, where its title and byline are.
                let before = &docs.last().unwrap().parts.last().unwrap().1;
                let cut = before.char_indices().rev().nth(300).map_or(0, |(i, _)| i);
                docs.push(Document { heading: before[cut..].to_owned(), parts: vec![] });
            }
            last = v;
            step = s;
            current = Some(String::new());
            continue;
        }
        match current.as_mut() {
            Some(text) => {
                text.push_str(t);
                text.push(' ');
            }
            None => {
                let heading = &mut docs.last_mut().unwrap().heading;
                heading.push_str(t);
                heading.push(' ');
            }
        }
    }
    if let Some(text) = current {
        docs.last_mut().unwrap().parts.push((last, text));
    }
    // A poem's text before line 5 is its first lines: keep it as line 1.
    for d in &mut docs {
        if d.parts.first().is_some_and(|p| p.0 == 5) {
            // The heading holds the intro, the title and lines 1–4 together;
            // lines 1–4 cannot be told apart from the title, so they stay in
            // the heading and a reference to them searches the heading too.
            let h = d.heading.clone();
            d.parts.insert(0, (1, h));
        }
    }
    docs
}

/// The references in a question: (kind is lines, numbers, title text).
fn references(stem: &str) -> Vec<(bool, Vec<u32>, String)> {
    let toks: Vec<&str> = stem.split_whitespace().collect();
    let mut out = Vec::new();
    let mut i = 0;
    while i < toks.len() {
        let w = toks[i].to_lowercase();
        let lines = w.starts_with("line");
        if !(w.starts_with("paragraph") || lines) {
            i += 1;
            continue;
        }
        let mut nums = Vec::new();
        let mut range = false;
        let mut j = i + 1;
        while j < toks.len() {
            let t = toks[j].trim_matches(|c: char| c == ',' || c == '(' || c == ')' || c == '?' || c == '.');
            let parts: Vec<&str> = t.split(['–', '-']).collect();
            if parts.iter().all(|p| p.parse::<u32>().is_ok()) && !t.is_empty() {
                let ns: Vec<u32> = parts.iter().map(|p| p.parse().unwrap()).collect();
                if parts.len() == 2 {
                    nums.extend(ns[0]..=ns[1]);
                } else if range {
                    if let Some(&a) = nums.last() {
                        nums.extend(a + 1..=ns[0]);
                    }
                } else {
                    nums.push(ns[0]);
                }
                range = false;
            } else if matches!(t, "through" | "to" | "–" | "-") && !nums.is_empty() {
                range = true;
            } else if t != "and" || nums.is_empty() {
                break;
            }
            j += 1;
        }
        if nums.is_empty() {
            i += 1;
            continue;
        }
        // "… of The Signature of All Things," / "… of “He Needs to Be a Kid,”"
        let mut title = String::new();
        if toks.get(j).is_some_and(|t| *t == "of" || *t == "in") {
            let mut k = j + 1;
            while k < toks.len() {
                let t = toks[k];
                let low = t.to_lowercase();
                if (low.starts_with("paragraph") || low.starts_with("line") || low == "and" || low == "in" || low == "is" || low == "what" || low == "which" || low == "how")
                    && !title.is_empty()
                {
                    break;
                }
                title.push_str(t);
                title.push(' ');
                if t.ends_with(',') || t.ends_with('?') || t.ends_with('.') || t.ends_with(",”") || t.ends_with("”") && k > j + 1 {
                    break;
                }
                k += 1;
            }
        }
        out.push((lines, nums, clean(&title)));
        i = j;
    }
    out
}

fn clean(s: &str) -> String {
    s.chars()
        .filter(|c| c.is_alphanumeric() || *c == ' ')
        .collect::<String>()
        .to_lowercase()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

/// The text a question points at, or None for the whole passage.
fn located(passage: &str, stem: &str) -> Option<String> {
    let refs = references(stem);
    if refs.is_empty() {
        return None;
    }
    let docs = documents(passage);
    let mut out = String::new();
    for (lines, nums, title) in &refs {
        let chosen: Vec<&Document> = {
            let named: Vec<&Document> = docs
                .iter()
                .filter(|d| !title.is_empty() && clean(&d.heading).contains(title.as_str()))
                .collect();
            if named.is_empty() { docs.iter().collect() } else { named }
        };
        for d in chosen {
            for &n in nums {
                // Lines are numbered every 5: line 12 lies in the part from 10.
                let key = if *lines { d.parts.iter().map(|p| p.0).filter(|&k| k <= n).max() } else { Some(n) };
                if let Some(text) = key.and_then(|k| d.parts.iter().find(|p| p.0 == k)) {
                    if !out.contains(text.1.as_str()) {
                        out.push_str(&text.1);
                    }
                }
            }
        }
    }
    (!out.trim().is_empty()).then_some(out)
}

/// The sliding window plus distance score of each choice over `area`, with
/// word weights from the whole passage.
fn window_scores(passage: &str, area: &str, question: &str, choices: &[&str]) -> Vec<f64> {
    let all = tokens(passage);
    let mut count: HashMap<&str, usize> = HashMap::new();
    for w in &all {
        *count.entry(w.as_str()).or_default() += 1;
    }
    let weight = |w: &str| count.get(w).map_or(0.5, |&c| (1. + 1. / c as f64).ln());
    let p = tokens(area);
    let q: HashSet<String> = content(question).into_iter().collect();
    let len = p.len().max(2) as f64;
    choices
        .iter()
        .map(|choice| {
            let a = expanded(choice);
            let factor = |w: &str| {
                if q.contains(w) { 1. } else { a.get(w).copied().unwrap_or(0.) }
            };
            let size = q.len() + content(choice).len();
            let size = size.clamp(1, p.len().max(1));
            let mut best = 0.;
            let mut sum: f64 = 0.;
            for (j, w) in p.iter().enumerate() {
                sum += factor(w) * weight(w);
                if j >= size {
                    sum -= factor(&p[j - size]) * weight(&p[j - size]);
                }
                best = f64::max(best, sum);
            }
            let qs: Vec<usize> = (0..p.len()).filter(|&j| q.contains(&p[j])).collect();
            let as_: Vec<usize> = (0..p.len()).filter(|&j| !q.contains(&p[j]) && a.contains_key(&p[j])).collect();
            let distance = if qs.is_empty() || as_.is_empty() {
                1.
            } else {
                let mut d = usize::MAX;
                let (mut i, mut k) = (0, 0);
                while i < qs.len() && k < as_.len() {
                    d = d.min(qs[i].abs_diff(as_[k]));
                    if qs[i] < as_[k] { i += 1 } else { k += 1 }
                }
                d as f64 / (len - 1.)
            };
            best - distance
        })
        .collect()
}

/// The choices are quotations from the passage ("Which detail best
/// supports …"): every one is found there, so compare each with the claim
/// the question makes instead.
fn quotations(passage: &str, choices: &[&str]) -> bool {
    // “…” (paragraph 9): a quotation by its form.
    if choices.iter().all(|c| {
        let c = c.trim();
        (c.starts_with('“') || c.starts_with('"')) && (c.ends_with('”') || c.ends_with('"') || c.ends_with(')'))
    }) {
        return true;
    }
    let p: HashSet<String> = tokens(passage).into_iter().collect();
    choices
        .iter()
        .filter(|c| {
            let w = content(c);
            w.len() >= 4 && w.iter().filter(|s| p.contains(*s)).count() * 10 >= w.len() * 9
        })
        .count()
        >= choices.len().saturating_sub(1).max(2)
}

/// What a quotation must support: "the idea that X", "suggests that X",
/// a quoted phrase, else the question sentence; titles named in quotation
/// marks are removed, since every quotation comes from the titled text.
fn claim(question: &str) -> String {
    let q = asked(question);
    let low = q.to_lowercase();
    for lead in ["the idea that ", "suggests that ", "shows that ", "the claim that ", "illustrates ", "describes ", "explains ", "suggests ", "supports the idea "] {
        if let Some(i) = low.find(lead) {
            return strip_titles(&q[i + lead.len()..]);
        }
    }
    strip_titles(q)
}

fn strip_titles(s: &str) -> String {
    let mut out = String::new();
    let mut inside = false;
    for c in s.chars() {
        match c {
            '“' => inside = true,
            '”' => inside = false,
            _ if !inside => out.push(c),
            _ => {}
        }
    }
    // A quoted phrase that is not a title is the claim itself: keep it.
    if out.split_whitespace().count() <= 3 { s.to_owned() } else { out }
}

/// "(paragraph 9)" names where a quotation is, not what it says.
fn uncited(choice: &str) -> &str {
    match choice.rfind("(paragraph").or_else(|| choice.rfind("(line")) {
        Some(i) => &choice[..i],
        None => choice,
    }
}

/// A stem for meaning: "reused" meets "use".
fn root(w: &str) -> String {
    match w.strip_prefix("re").filter(|r| r.len() >= 2 && w.len() >= 4) {
        Some(r) if r.len() == 2 => format!("{r}e"),
        Some(r) => r.to_owned(),
        None => w.to_owned(),
    }
}

/// A tone the question names, as a sentiment direction: +1 for an
/// optimistic or hopeful tone, -1 for a critical or bleak one.
fn tone_direction(question: &str) -> Option<f64> {
    let q = asked(question).to_lowercase();
    if !(q.contains("tone") || q.contains("mood") || q.contains("attitude")) {
        return None;
    }
    let feel = lexicon_grammaticae::SentimentAnalyzer::new();
    let sum: f32 = words(&q).map(|w| feel.analyze_word(&w)).sum();
    const UP: &[&str] = &["optimistic", "hopeful", "positive", "upbeat", "enthusiastic", "encouraging", "celebratory", "admiring"];
    const DOWN: &[&str] = &["pessimistic", "critical", "negative", "bleak", "somber", "gloomy", "ominous", "disapproving", "worried", "urgent"];
    if words(&q).any(|w| UP.contains(&w.as_str())) || sum > 0. {
        Some(1.)
    } else if words(&q).any(|w| DOWN.contains(&w.as_str())) || sum < 0. {
        Some(-1.)
    } else {
        None
    }
}

fn claim_scores(passage: &str, question: &str, choices: &[&str]) -> Vec<f64> {
    let all = tokens(passage);
    let mut count: HashMap<&str, usize> = HashMap::new();
    for w in &all {
        *count.entry(w.as_str()).or_default() += 1;
    }
    let weight = |w: &str| count.get(w).map_or(0.5, |&c| (1. + 1. / c as f64).ln());
    let claim: HashMap<String, f64> = expanded(&claim(question))
        .into_iter()
        .map(|(w, f)| (root(&w), f))
        .collect();
    let tone = tone_direction(question);
    let feel = lexicon_grammaticae::SentimentAnalyzer::new();
    choices
        .iter()
        .map(|choice| {
            let text = uncited(choice);
            let own: HashSet<String> = content(text).iter().map(|w| root(w)).collect();
            let n = own.len().max(1) as f64;
            let overlap = own.iter().map(|w| claim.get(w).copied().unwrap_or(0.) * weight(w)).sum::<f64>() / n.sqrt();
            // A named tone is decided by the quotation's feeling first.
            let feeling = tone.map_or(0., |d| d * words(text).map(|w| f64::from(feel.analyze_word(&w))).sum::<f64>());
            10. * feeling + overlap
        })
        .collect()
}

/// A word and its inflectional bases: "enriching" -> enrich, "reliably" ->
/// reliable, so the thesaurus finds whichever form it lists.
fn variants(w: &str) -> Vec<String> {
    let mut out = vec![w.to_owned()];
    for (suffix, repl) in [("ing", ""), ("ing", "e"), ("ed", ""), ("ed", "e"), ("ly", ""), ("ably", "able"), ("ibly", "ible"), ("ily", "y"), ("s", ""), ("es", "")] {
        if let Some(b) = w.strip_suffix(suffix) {
            if b.len() >= 3 {
                out.push(format!("{b}{repl}"));
            }
        }
    }
    out
}

/// The word's synonyms (over all its forms) and its definitions' content
/// stems.
fn senses(w: &str) -> (HashSet<String>, HashSet<String>) {
    let (mut syn, mut def) = (HashSet::new(), HashSet::new());
    for v in variants(w) {
        for s in lexicon_grammaticae::thesaurus::synonyms(&v) {
            syn.extend(tokens(&s));
        }
        for (_, d) in lexicon_grammaticae::thesaurus::define(&v) {
            def.extend(content(&d));
        }
    }
    (syn, def)
}

/// "What does the word enriching mean …": how closely each choice's words
/// relate to the target in the thesaurus. None when no choice relates.
fn vocabulary_scores(question: &str, choices: &[&str]) -> Option<Vec<f64>> {
    let q = asked(question).to_lowercase();
    // "the word commemorate most likely mean": the word after "the word".
    let named = q.split_once("the word ").and_then(|(_, t)| {
        let w = t.split_whitespace().next()?.trim_matches(['“', '”', '"', ',', '?', '.']);
        (!w.is_empty() && w.chars().all(char::is_alphabetic)).then(|| w.to_owned())
    });
    let target = match named {
        Some(w) => w,
        None => crate::vocabulary::target(&q)?.to_owned(),
    };
    let mine: HashSet<String> = variants(&target).iter().map(|v| stem(v)).collect();
    let (syn, def) = senses(&target);
    let mut second = HashSet::new();
    for s in &syn {
        second.extend(senses(s).0);
    }
    let scores: Vec<f64> = choices
        .iter()
        .map(|c| {
            content(c)
                .iter()
                .map(|o| {
                    let (osyn, odef) = senses(o);
                    if syn.contains(o) || osyn.iter().any(|x| mine.contains(x)) {
                        3.
                    } else if def.contains(o) || odef.iter().any(|x| mine.contains(x)) {
                        2.5
                    } else if second.contains(o) {
                        1.5
                    } else if def.iter().any(|d| odef.contains(d) || osyn.contains(d)) {
                        1.
                    } else {
                        0.
                    }
                })
                .fold(0., f64::max)
        })
        .collect();
    scores.iter().any(|&x| x > 0.).then_some(scores)
}

/// Short attribute choices ("sarcastic", "anxious but determined"): how
/// much the referenced text says the same, in the choice's words or their
/// synonyms, and whether its feeling points the same way. The question's own
/// words are left out: every choice would share them.
fn attribute_scores(passage: &str, question: &str, choices: &[&str]) -> Option<Vec<f64>> {
    if !choices.iter().all(|c| (1..=3).contains(&content(c).len())) {
        return None;
    }
    let area = located(passage, question).unwrap_or_else(|| passage.to_owned());
    let all = tokens(passage);
    let mut count: HashMap<&str, usize> = HashMap::new();
    for w in &all {
        *count.entry(w.as_str()).or_default() += 1;
    }
    let weight = |w: &str| count.get(w).map_or(0.5, |&c| (1. + 1. / c as f64).ln());
    let feel = lexicon_grammaticae::SentimentAnalyzer::new();
    let area_words: Vec<String> = words(&area).collect();
    let mood: f64 = area_words.iter().map(|w| f64::from(feel.analyze_word(w))).sum();
    let area_tokens = tokens(&area);
    Some(
        choices
            .iter()
            .map(|c| {
                let own = content(c);
                let e = expanded(c);
                let said: f64 = area_tokens.iter().map(|t| e.get(t).copied().unwrap_or(0.) * weight(t)).sum();
                let polarity: f64 = words(c).map(|w| f64::from(feel.analyze_word(&w))).sum();
                let agree = if polarity * mood > 0. { 0.5 } else if polarity * mood < 0. { -0.5 } else { 0. };
                said / own.len() as f64 + agree
            })
            .collect(),
    )
}

/// Each choice's score; higher is better supported.
pub fn scores(passage: &str, question: &str, choices: &[&str]) -> Vec<f64> {
    if let Some(v) = vocabulary_scores(question, choices) {
        // Ties between equally related choices fall to the passage.
        let w = window_scores(passage, passage, question, choices);
        return v.iter().zip(&w).map(|(a, b)| a + 1e-3 * b).collect();
    }
    if quotations(passage, choices) {
        // Where each quotation sits relative to the question breaks ties.
        let near = window_scores(passage, passage, question, choices);
        return claim_scores(passage, question, choices)
            .iter()
            .zip(&near)
            .map(|(c, w)| c + 1e-6 * w)
            .collect();
    }
    if let Some(a) = attribute_scores(passage, question, choices) {
        let w = window_scores(passage, passage, question, choices);
        return a.iter().zip(&w).map(|(x, y)| x + 1e-3 * y).collect();
    }
    let whole = window_scores(passage, passage, question, choices);
    match located(passage, question) {
        // The located text decides; the whole passage breaks its ties.
        Some(area) => window_scores(passage, &area, question, choices)
            .iter()
            .zip(&whole)
            .map(|(l, w)| l + 0.1 * w)
            .collect(),
        None => whole,
    }
}

/// The choice to guess among `candidates` (indices into `choices`), and why.
/// None only when nothing distinguishes them.
/// Why a choice was ruled out before any guess.
#[derive(Debug, Clone, PartialEq)]
pub enum Ruled {
    /// A passage sentence says the same thing with the other polarity.
    Contradicted(String),
    /// It names someone or something the passage never mentions.
    Stranger(String),
    /// An absolute word ("only", "never") the passage never uses.
    Absolute(String),
}

impl Ruled {
    fn say(&self) -> String {
        match self {
            Ruled::Contradicted(s) => format!("the passage says otherwise: “{s}”"),
            Ruled::Stranger(w) => format!("it names {w}, who is not in the passage"),
            Ruled::Absolute(w) => format!("it says “{w}”, which the passage never claims"),
        }
    }
}

const NEGATORS: &[&str] = &["not", "never", "no", "nobody", "nothing", "neither", "nor", "cannot", "without"];
const ABSOLUTES: &[&str] = &["always", "never", "only", "completely", "entirely", "totally", "impossible", "everyone", "nobody", "nothing", "forever", "solely", "all"];

fn negated(text: &str) -> bool {
    text.split(|c: char| !(c.is_alphanumeric() || c == '\'' || c == '’'))
        .any(|w| {
            let w = w.to_lowercase();
            NEGATORS.contains(&w.as_str()) || w.ends_with("n't") || w.ends_with("n’t")
        })
}

fn sentences(text: &str) -> Vec<&str> {
    text.split_inclusive(['.', '!', '?']).map(str::trim).filter(|s| s.split_whitespace().count() >= 3).collect()
}

/// The reasons, if any, to rule out one choice before guessing.
pub fn rule_out(passage: &str, question: &str, choice: &str) -> Option<Ruled> {
    let text = uncited(choice);
    let own: HashSet<String> = content(text).into_iter().collect();
    if own.is_empty() {
        return None;
    }
    let known: HashSet<String> = words(passage).chain(words(question)).collect();
    // A name the passage never mentions: a capitalised word past the first.
    for (k, w) in text.split_whitespace().enumerate() {
        let bare = w.trim_matches(|c: char| !c.is_alphanumeric());
        let capital = bare.chars().next().is_some_and(char::is_uppercase) && bare.len() > 1;
        if k > 0 && capital && bare != "I" && !bare.chars().all(char::is_uppercase) {
            let low = bare.to_lowercase();
            let low = low.trim_end_matches("’s").trim_end_matches("'s");
            if !known.contains(low) && !known.contains(&format!("{low}s")) {
                return Some(Ruled::Stranger(bare.to_owned()));
            }
        }
    }
    let choice_words: Vec<String> = words(text).collect();
    for a in ABSOLUTES {
        if choice_words.iter().any(|w| w == a) && !known.contains(*a) {
            return Some(Ruled::Absolute((*a).to_owned()));
        }
    }
    // Same claim, other polarity: most of the choice's content in one
    // sentence, and exactly one of the two negated.
    let neg = negated(text);
    for s in sentences(passage) {
        let theirs: HashSet<String> = content(s).into_iter().collect();
        let shared = own.intersection(&theirs).count();
        if own.len() >= 2 && shared * 3 >= own.len() * 2 && negated(s) != neg {
            return Some(Ruled::Contradicted(s.to_owned()));
        }
    }
    None
}

/// A considered answer: the pick, why, and whether it was reached by ruling
/// out every other choice rather than by comparing wording.
#[derive(Debug, Clone)]
pub struct Thought {
    pub index: usize,
    pub why: String,
    pub by_elimination: bool,
}

/// Think before guessing: rule out what the passage contradicts or never
/// mentions, answer by elimination when one choice is left, and otherwise
/// guess among the survivors. A NOT/EXCEPT question is not ruled on, since
/// there the choice that does not fit is the answer.
pub fn think(passage: &str, question: &str, choices: &[&str], candidates: &[usize]) -> Option<Thought> {
    let mut ruled = Vec::new();
    if !negative(question) {
        for &i in candidates {
            if let Some(r) = rule_out(passage, question, choices[i]) {
                ruled.push((i, r));
            }
        }
    }
    let left: Vec<usize> = candidates.iter().copied().filter(|i| !ruled.iter().any(|(j, _)| j == i)).collect();
    // Ruling out everything is a sign the checks are wrong, not the choices.
    let (left, ruled) = if left.is_empty() { (candidates.to_vec(), Vec::new()) } else { (left, ruled) };
    let notes: Vec<String> = ruled.iter().map(|(i, r)| format!("{} is out: {}.", (b'A' + *i as u8) as char, r.say())).collect();
    if let [only] = left.as_slice() {
        if !ruled.is_empty() {
            return Some(Thought {
                index: *only,
                why: format!("{} That leaves {}.", notes.join(" "), (b'A' + *only as u8) as char),
                by_elimination: true,
            });
        }
    }
    let (index, why) = guess(passage, question, choices, &left)?;
    let why = if notes.is_empty() { why } else { format!("{} {why}", notes.join(" ")) };
    Some(Thought { index, why, by_elimination: false })
}

pub fn guess(passage: &str, question: &str, choices: &[&str], candidates: &[usize]) -> Option<(usize, String)> {
    let s = scores(passage, question, choices);
    let neg = negative(question);
    let distinct: HashSet<&str> = candidates.iter().map(|&i| choices[i].trim()).collect();
    if distinct.len() < 2 {
        return None;
    }
    // When the passage cannot tell the choices apart, the most specific one
    // (the most content words) is the better guess; then the earlier one.
    let size = |i: usize| content(choices[i]).len();
    let tied = candidates.iter().all(|&i| s[i] == s[candidates[0]]);
    let pick = candidates.iter().copied().max_by(|&i, &j| {
        let (a, b) = if neg { (-s[i], -s[j]) } else { (s[i], s[j]) };
        a.total_cmp(&b).then(size(i).cmp(&size(j))).then(j.cmp(&i))
    })?;
    let shown: Vec<String> = candidates
        .iter()
        .map(|&i| format!("{} {:.2}", (b'A' + i as u8) as char, s[i]))
        .collect();
    Some((
        pick,
        format!(
            "No rule proved a choice, so I compared how much of the passage's distinctive wording \
             each choice shares with the question{}{} ({}). This measures overlap, not meaning.",
            if located(passage, question).is_some() { ", in the paragraphs it names" } else { "" },
            if neg { ", and took the weakest, since the question asks what does not fit" } else { "" },
            shown.join(", ")
        ) + if tied { " The scores tied, so I took the most specific choice." } else { "" },
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stems_meet() {
        assert_eq!(stem("dropped"), stem("drop"));
        assert_eq!(stem("stories"), stem("story"));
        assert_eq!(stem("smiling"), stem("smile"));
        assert_eq!(stem("running"), stem("run"));
        assert_eq!(stem("used"), "use");
        assert_eq!(root(&stem("reused")), "use");
    }

    #[test]
    fn the_supported_choice_wins_and_a_negative_question_flips() {
        let p = "Maya trained every morning before school. She wanted to win the race. \
                 On the day of the race it rained, but Maya ran anyway and finished first.";
        let c = ["She finished first in the race.", "She stayed home because of the rain.", "She sold her bicycle."];
        let all = [0, 1, 2];
        assert_eq!(guess(p, "What happened at the race?", &c, &all).unwrap().0, 0);
        assert_eq!(guess(p, "Which of these did NOT happen?", &c, &all).unwrap().0, 2);
    }

    #[test]
    fn identical_choices_are_not_guessed_and_a_tie_takes_the_most_specific() {
        assert!(guess("A cat sat.", "What sat?", &["dog", "dog"], &[0, 1]).is_none());
        let (i, why) = guess("A cat sat.", "What sat?", &["a dog", "a brown dog barking"], &[0, 1]).unwrap();
        assert_eq!(i, 1);
        assert!(why.contains("tied"));
    }

    #[test]
    fn paragraphs_and_documents() {
        let p = "Intro. First Story by A. Writer 1 One day Ann woke. 2 She ran to the sea. \
                 Second Story by B. Writer 1 Bob slept. 2 He dreamed of rockets.";
        let d = documents(p);
        assert_eq!(d.len(), 2);
        assert_eq!(d[0].parts.len(), 2);
        assert!(d[1].heading.contains("Second Story"));
        assert_eq!(located(p, "In paragraph 2 of Second Story, what did Bob do?").unwrap().trim(), "He dreamed of rockets.");
        // The next document's title cannot be told from the paragraph's end.
        assert!(located(p, "Based on paragraph 2 of First Story, where did Ann go?").unwrap().starts_with("She ran to the sea."));
        // An ordinary number is not a paragraph: "only 9 years" is lowercase after.
        assert_eq!(documents("Title 1 He is only 2 years old. 2 Then he grew.")[0].parts.len(), 2);
    }

    #[test]
    fn only_the_question_sentence_decides_negation() {
        assert!(!negative("Read the sentence in the box. They did not know how. What does the word reliably mean?"));
        assert!(negative("Which of these is NOT a reason he left?"));
        assert!(negative("All of these happen EXCEPT"));
    }

    #[test]
    fn quotations_meet_the_claim_and_a_named_tone() {
        let p = "1 We wipe our noses with tissues, tossing them after a single use. 2 Waste is costly. \
                 3 I know that glass has been used once, I say. Maybe we could use it too. \
                 4 The last decade was the warmest on record. 5 It barely scratches the surface of how heroic these organisms could be.";
        let c = ["“I know that glass has been used once.” (paragraph 3)", "“Waste is costly.” (paragraph 2)", "“We wipe our noses with tissues.” (paragraph 1)"];
        assert_eq!(guess(p, "Which sentence best suggests that Auggie is familiar with the idea that old items can be reused?", &c, &[0, 1, 2]).unwrap().0, 0);
        let c = ["“The last decade was the warmest on record.” (paragraph 4)", "“It barely scratches the surface of how heroic these organisms could be.” (paragraph 5)", "“Waste is costly.” (paragraph 2)"];
        assert_eq!(guess(p, "Which sentence best contributes to the optimistic tone of the article?", &c, &[0, 1, 2]).unwrap().0, 1);
    }

    #[test]
    fn thinking_rules_out_with_reasons_and_answers_by_elimination() {
        let p = "Maya did not win the race. She trained with her brother Leo every morning, and some days she ran in the rain.";
        let q = "What can the reader conclude about Maya?";
        assert!(matches!(rule_out(p, q, "Maya won the race."), Some(Ruled::Contradicted(_))));
        assert!(matches!(rule_out(p, q, "She trained with Carlos."), Some(Ruled::Stranger(_))));
        assert!(matches!(rule_out(p, q, "She always ran in the rain."), Some(Ruled::Absolute(_))));
        // Controls: a name the passage has, and an absolute word it uses.
        assert_eq!(rule_out(p, q, "She trained with Leo."), None);
        assert_eq!(rule_out("Everyone ran every morning.", q, "Everyone trained."), None);
        let c = ["Maya won the race.", "She trained with Carlos.", "She worked hard to improve.", "She always ran in the rain."];
        let t = think(p, q, &c, &[0, 1, 2, 3]).unwrap();
        assert_eq!(t.index, 2);
        assert!(t.by_elimination && t.why.contains("A is out") && t.why.contains("Carlos"), "{}", t.why);
        // A NOT question is not ruled on: the choice that does not fit is the answer.
        let t = think(p, "Which of these is NOT true of Maya?", &c, &[0, 1, 2, 3]).unwrap();
        assert!(!t.by_elimination);
    }

    #[test]
    fn vocabulary_uses_the_thesaurus() {
        let c = ["fixing", "improving", "explaining", "researching"];
        assert_eq!(guess("They found it enriching.", "What does the word enriching mean as it is used in paragraph 60?", &c, &[0, 1, 2, 3]).unwrap().0, 1);
        let c = ["doubtful", "hopeless", "confused", "disappointed"];
        assert_eq!(guess("Some were skeptical.", "What is the most likely meaning of the word skeptical as it is used in paragraph 4?", &c, &[0, 1, 2, 3]).unwrap().0, 0);
    }

    #[test]
    fn references_parse() {
        let r = references("Based on paragraphs 6 and 7 of The Signature of All Things, what is the reason?");
        assert_eq!(r[0].1, vec![6, 7]);
        assert_eq!(r[0].2, "the signature of all things");
        let r = references("Based on lines 9–15 of “Ndakinna,” which phrase best supports the idea?");
        assert!(r[0].0);
        assert_eq!(r[0].1, (9..=15).collect::<Vec<_>>());
        assert_eq!(r[0].2, "ndakinna");
    }
}
