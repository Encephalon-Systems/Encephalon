//! What Sermo may say, and how Lexi checks it.
//!
//! Sermo proposes replies (beam search, best first). Each is either
//!
//! * a PLAN — one of the replies `speech::plan_of` reads back — which the
//!   grammar engine then WRITES from the plan, as with Lingua; or
//! * FREE TEXT, which Sermo wrote itself. It is said only if every sentence
//!   validates in the grammar engine and it passes the guards below: no
//!   name, number or unknown word the user did not use, no life of Lexi's own
//!   ("my wife", "I went"), no feeling the user did not name, and no greeting
//!   or farewell unless that was the turn.
//!
//! Either way the reply must keep the KIND of turn (`social::keeps_the_move`)
//! and is attributed in "why?". The first candidate that passes is said;
//! if none does, the rules' reply stands.

use lexicon_grammaticae::lexicon::WordType;
use lexicon_grammaticae::validator::ValidationResult;
use lexicon_grammaticae::Validator;

use super::speech::{plan_of, Plan, TEMPLATES};

/// How many replies Sermo proposes, and how long one may be (tokens).
const WIDTH: usize = 4;
const MAX_TOKENS: usize = 32;
/// The least mean log-probability per token a reply may have: below it the
/// model is guessing, whatever the guards say. Set on the held-out set
/// (experiments/sermo/README.md).
pub(super) const FLOOR: f32 = -1.6;

/// The least mean log-probability per token a PLAN reply may have when Sermo
/// scores it against the turn, for a plan that carries none of the turn's
/// words; each slot filled from the turn lowers it by `SLOT_CREDIT`. A rare
/// name ("Imogen") drags the mean down without making the reply any less
/// right, and `plan_fits` has already checked those words against the turn.
/// Set on the held-out set (experiments/sermo/README.md).
pub(super) const PLAN_FLOOR: f32 = -2.5;
pub(super) const SLOT_CREDIT: f32 = 1.25;

/// Every plan reply that could answer this turn: each template filled with
/// the turn's own words (a capitalised word as the person, any other word as
/// the activity, event or feeling), read back by `plan_of`, and kept only if
/// it fits the turn. Sermo then chooses among them by likelihood.
pub(super) fn plan_candidates(input: &str, stock: Option<&str>, validator: &Validator) -> Vec<(String, Plan, usize)> {
    // The engine reads the slots: a proper noun is a person (or a
    // capitalised word that does not open a sentence), and a noun or an -ing
    // word is a thing — never a time word or a function word.
    let mut people: Vec<String> = Vec::new();
    let mut things: Vec<String> = Vec::new();
    for sentence in lexicon_grammaticae::utils::split_sentences(input) {
        let raw: Vec<&str> = sentence
            .split(|c: char| !c.is_alphanumeric() && c != '\'' && c != '\u{2019}')
            .filter(|w| !w.is_empty())
            .collect();
        let details = validator.validate(&sentence);
        for (i, w) in raw.iter().enumerate() {
            let tag = details.words.iter().position(|x| x == &w.to_lowercase()).and_then(|j| details.tags.get(j));
            let capital = w.chars().next().is_some_and(char::is_uppercase) && *w != "I" && !w.contains(['\'', '\u{2019}']);
            let before_and = raw.get(i + 1).is_some_and(|n| n.eq_ignore_ascii_case("and"));
            if capital && (tag == Some(&WordType::ProperNoun) || i > 0 || before_and) && !people.iter().any(|p| p == w) {
                people.push((*w).to_string());
            }
        }
        for (w, t) in details.words.iter().zip(&details.tags) {
            if (matches!(t, WordType::NounSg | WordType::NounPl | WordType::VerbIng)
                || super::speech::FEELINGS.contains(&w.as_str()))
                && w.len() >= 3
                && !w.contains('\'')
                && !STOP.contains(&w.as_str())
                && !TIME.contains(&w.as_str())
                && !people.iter().any(|p| p.to_lowercase() == *w)
                && !things.contains(w)
            {
                things.push(w.clone());
            }
        }
    }
    let mut out: Vec<(String, Plan, usize)> = Vec::new();
    for template in TEMPLATES {
        let ps: Vec<Option<&str>> = if template.contains("{P}") { people.iter().map(|p| Some(p.as_str())).collect() } else { vec![None] };
        let hs: Vec<Option<&str>> = if template.contains("{H}") { things.iter().map(|h| Some(h.as_str())).collect() } else { vec![None] };
        for p in &ps {
            for h in &hs {
                let mut text = template.to_string();
                if let Some(p) = p {
                    text = text.replace("{P}", p);
                }
                if let Some(h) = h {
                    text = text.replace("{H}", h);
                }
                let Some(plan) = plan_of(&text) else { continue };
                if stock.is_some_and(|s| !super::social::keeps_the_move(s, &plan)) {
                    continue;
                }
                if plan_fits(input, &plan) && super::social::names_the_feeling(input, &plan) && !out.iter().any(|(t, ..)| *t == text) {
                    let slots = usize::from(p.is_some()) + usize::from(h.is_some());
                    out.push((text, plan, slots));
                }
            }
        }
    }
    out
}

/// The plans Sermo would say, best first: the fitting plans that carry the
/// MOST of the turn (slots filled from its words: "Did you and Ada enjoy
/// rowing?" over "What did you see?") come first, each tier ordered by
/// Sermo's mean log-probability, keeping only those above the tier's floor.
/// Mean log-probability alone prefers the generic reply.
pub(super) fn chosen_plans(
    model: &crate::sermo::Model,
    prompt: &[u32],
    input: &str,
    stock: Option<&str>,
    validator: &Validator,
) -> Vec<(String, Plan, f32)> {
    let candidates = plan_candidates(input, stock, validator);
    let trace = std::env::var_os("LEXI_SERMO_TRACE").is_some();
    let mut out = Vec::new();
    for tier in (0..=2usize).rev() {
        let this: Vec<(String, Plan, usize)> = candidates.iter().filter(|c| c.2 == tier).cloned().collect();
        if this.is_empty() {
            continue;
        }
        let texts: Vec<&str> = this.iter().map(|(t, ..)| t.as_str()).collect();
        let Some(scores) = model.score_all(prompt, &texts) else { return out };
        let floor = PLAN_FLOOR - SLOT_CREDIT * tier as f32;
        let mut kept: Vec<(String, Plan, f32)> = Vec::new();
        for ((text, plan, _), score) in this.into_iter().zip(scores) {
            if trace {
                eprintln!("sermo plan [{tier}] {score:7.3}  {text}");
            }
            if score >= floor {
                kept.push((text, plan, score));
            }
        }
        kept.sort_by(|a, b| b.2.total_cmp(&a.2));
        out.extend(kept);
    }
    out
}

/// What Sermo said, ready to speak.
pub(super) struct Spoken {
    pub text: String,
    /// The plan it chose, or None for free text.
    pub plan: Option<Plan>,
}

fn words(text: &str) -> Vec<String> {
    text.to_lowercase()
        .replace('\u{2019}', "'")
        .split(|c: char| !c.is_alphanumeric() && c != '\'')
        .filter(|w| !w.is_empty())
        .map(str::to_owned)
        .collect()
}

fn has_any(ws: &[String], list: &[&str]) -> bool {
    ws.iter().any(|w| list.contains(&w.as_str()))
}

const NEGATIVE: &[&str] = &["not", "don't", "doesn't", "didn't", "never", "dislike", "hate", "can't", "cannot", "bores", "boring", "isn't", "no"];
const GREETING: &[&str] = &["hi", "hello", "hey", "hiya", "howdy", "morning", "evening", "afternoon", "greetings"];
const THANKS: &[&str] = &["thanks", "thank", "cheers", "appreciate", "grateful"];
const FAREWELL: &[&str] = &["bye", "goodbye", "later", "night", "farewell", "off", "leaving", "care", "heading"];
const INTRODUCTION: &[&str] = &["i'm", "am", "name", "name's", "call", "called"];
/// Feeling words a reply may only use if the user used them (or a synonym).
const FEELING_WORDS: &[&str] = &[
    "happy", "sad", "excited", "worried", "tired", "upset", "angry", "nervous", "anxious", "scared",
    "proud", "glad", "thrilled", "afraid", "lonely", "bored", "stressed", "frustrated", "depressed",
    "disappointed", "jealous", "hurt", "sick", "exhausted", "miserable",
];

/// Signs that the turn brought bad news: sympathy needs one, and cheer must
/// not answer one. (Small and explicit, like the readers' sign tables.)
const TROUBLE: &[&str] = &[
    "sad", "worried", "tired", "upset", "angry", "nervous", "anxious", "scared", "afraid", "lonely",
    "bored", "stressed", "frustrated", "depressed", "disappointed", "jealous", "hurt", "sick",
    "exhausted", "miserable", "shattered", "awful", "terrible", "bad", "worse", "worst", "lost",
    "broke", "broken", "failed", "fail", "died", "ill", "injured", "missed", "problem", "trouble",
    "keeps", "busy", "late", "hard", "difficult", "pain", "cold", "flu", "fired",
];
/// How a free sentence that is not a question may open: a reaction.
const REACTIONS: &[&str] = &[
    "that", "that's", "sounds", "oh", "wow", "nice", "great", "congratulations", "good", "what", "how", "aw",
    "ouch", "lovely", "cool", "awesome", "alright", "ok", "okay", "well", "ah",
];
/// Cheerful words that must not answer bad news.
const CHEER: &[&str] = &["great", "glad", "awesome", "cool", "fun", "wonderful", "amazing", "congratulations", "nice", "exciting"];

/// The user used `word`, or a thesaurus synonym of it.
fn named(input_words: &[String], word: &str) -> bool {
    if input_words.iter().any(|w| w == word) {
        return true;
    }
    let synonyms = lexicon_grammaticae::lexicon::thesaurus::synonyms(word);
    input_words.iter().any(|w| synonyms.iter().any(|s| s == w))
}

/// Cues that say what a turn is about, so a plan answers only its own kind
/// of turn ("What did you learn?" needs a lesson, not any statement).
/// -ing words that name a thing or an event, not a doing.
const ING_NOUNS: &[&str] = &[
    "wedding", "meeting", "morning", "evening", "building", "ceiling", "ring", "king", "thing", "string",
    "spring", "wing", "sibling", "pudding", "earring", "clothing", "lightning", "feeling", "evening",
    "painting", "booking", "filling", "icing", "stuffing", "dumpling", "railing", "awning", "sling",
];
/// Time words are never a plan's activity or event ("How did today go?").
const TIME: &[&str] = &[
    "today", "tonight", "yesterday", "tomorrow", "morning", "evening", "afternoon", "night", "weekend",
    "week", "day", "days", "time", "monday", "tuesday", "wednesday", "thursday", "friday", "saturday",
    "sunday", "someday", "lately", "moment",
    // -ing words that are not an activity ("How did feeling go?").
    "feeling", "going", "doing", "getting", "being", "having", "trying", "thinking", "looking",
    "something", "nothing", "anything", "everything", "thing",
];
const LIKING: &[&str] = &["like", "likes", "love", "loves", "enjoy", "enjoys", "into", "adore", "crazy", "favourite", "favorite", "fan", "passionate"];
const DID: &[&str] = &["went", "tried", "did", "today", "yesterday", "earlier", "gave", "morning", "last"];
const WANTING: &[&str] = &["want", "wants", "would", "i'd", "someday", "hope", "wish", "learn", "start", "planning"];
const WEARY: &[&str] = &["tired", "exhausted", "shattered", "sleepy", "drained", "worn", "weary", "busy"];
const GOOD_NEWS: &[&str] = &["aced", "passed", "won", "promoted", "engaged", "accepted", "finished", "graduated", "guess", "finally", "hired"];
const FINE: &[&str] = &["good", "fine", "great", "well", "better", "okay", "ok", "alright", "happy", "glad"];
const LESSON: &[&str] = &["class", "school", "lesson", "learned", "learnt", "studied", "covered", "lecture", "course", "taught"];
const READING: &[&str] = &["read", "book", "article", "novel", "story", "reading"];
const SAW: &[&str] = &["saw", "visited", "watched", "museum", "zoo", "trip", "gallery", "went"];

/// A plan fits the turn: its slots come from what the user said, its
/// polarity matches, and greetings, thanks and farewells answer only those.
pub(super) fn plan_fits(input: &str, plan: &Plan) -> bool {
    let ws = words(input);
    let has = |s: &str| ws.iter().any(|w| w == &s.to_lowercase());
    let negative = has_any(&ws, NEGATIVE);
    // A plan that asks the user about THEMSELVES needs a turn about them:
    // "Sofia loves drawing horses." is not "What kind of horses do YOU like?".
    let about_user = has_any(&ws, &["i", "i'm", "i've", "i'd", "i'll", "me", "my", "we", "we're", "our", "us"]);
    let addresses_user = !matches!(
        plan,
        Plan::StateLikes { .. }
            | Plan::GreetAndAskHow
            | Plan::Welcome
            | Plan::Farewell
            | Plan::MeetAndAskHow { .. }
            | Plan::MeetAndAskPractice { .. }
    );
    if addresses_user && !about_user {
        return false;
    }
    // Plans that ask about the past do not fit a plan for the future ("my
    // trip to Lisbon next week").
    let future = has_any(&ws, &["next", "tomorrow", "will", "going", "soon", "upcoming", "planning"]);
    // An activity is a doing ("rowing"), not a thing ("folks") or an -ing
    // noun ("wedding").
    let doing = |a: &str| {
        has(a) && (super::social::activity(a) || (a.ends_with("ing") && !ING_NOUNS.contains(&a)))
    };
    // "Ada and I", "me and Ada": the person did it WITH the user.
    let lower = input.to_lowercase();
    let with_user = |n: &str| {
        let n = n.to_lowercase();
        [format!("{n} and i "), format!("{n} and me"), format!("and {n} "), format!("with {n}")]
            .iter()
            .any(|p| lower.contains(p.as_str()) || lower.trim_end_matches(['.', '!', '?']).ends_with(p.trim_end()))
    };
    match plan {
        // Calling the user by name needs them to have given it.
        Plan::AskAbout { activity, name, .. } => {
            has(activity)
                && name.as_deref().is_none_or(|n| has(n) && has_any(&ws, INTRODUCTION))
                && has_any(&ws, LIKING)
                && !negative
        }
        Plan::MeetAndAskPractice { name, activity } => {
            has(name) && doing(activity) && has_any(&ws, INTRODUCTION) && has_any(&ws, LIKING) && !negative
        }
        Plan::MeetAndAskHow { name } => has(name) && has_any(&ws, INTRODUCTION),
        Plan::StateLikes { name, activity } => has(name) && has(activity) && input.contains('?') && has_any(&ws, LIKING),
        Plan::AskShared { name, activity, .. } => {
            !future && doing(activity) && with_user(name) && has_any(&ws, DID) && !negative
        }
        Plan::AskBothAbout { name, activity } => doing(activity) && with_user(name) && has_any(&ws, LIKING) && !negative,
        Plan::AskHowItWent { activity } => !future && doing(activity) && has_any(&ws, DID) && !has_any(&ws, WANTING) && !negative,
        Plan::AskWhatMadeYouTry { activity } => doing(activity) && has_any(&ws, WANTING) && !negative,
        // A dislike, not any negation ("I'm not sure what to cook").
        Plan::AskRather => {
            negative && (has_any(&ws, LIKING) || has_any(&ws, &["dislike", "hate", "bores", "boring", "bored"]))
        }
        Plan::GreetAndAskHow => has_any(&ws, GREETING),
        // Thanks for help, not "thanks for asking".
        Plan::Welcome => has_any(&ws, THANKS) && !has("asking"),
        Plan::Farewell => (has_any(&ws, FAREWELL) || lower.contains("see you")) && !input.contains('?'),
        Plan::AskWhatKind { thing } => has(thing) && !thing.ends_with("ing") && has_any(&ws, LIKING) && !negative,
        // An event the user was AT: "went to a wedding", "at the party",
        // "my exam", "had a party" — not one they baked croissants FOR.
        Plan::AskHowWas { event } => {
            has_any(&ws, DID)
                && !future
                && (ws.windows(3).any(|p| {
                    matches!(p[0].as_str(), "to" | "at" | "had" | "attended")
                        && matches!(p[1].as_str(), "a" | "an" | "the" | "my" | "our")
                        && p[2] == *event
                }) || ws.windows(2).any(|p| matches!(p[0].as_str(), "my" | "our") && p[1] == *event))
        }
        Plan::GladToHear => has_any(&ws, FINE) && !negative && !has_any(&ws, TROUBLE) && !input.contains('?'),
        Plan::GoodNews => has_any(&ws, GOOD_NEWS) && !negative && !input.contains('?'),
        // Not when the turn already says what about ("thrilled about my trip").
        // ("nervous about tomorrow" still asks: a time is not a what).
        Plan::AskFeelingAbout { feeling } => {
            named(&ws, feeling)
                && !has("because")
                && !ws.windows(2).any(|p| p[0] == "about" && !TIME.contains(&p[1].as_str()))
        }
        // Weariness gets the offer of a break instead.
        Plan::AskWhatHappened => {
            // Trouble, or a negated good ("I don't feel good"); a bare "not"
            // is no trouble ("I'm not sure what to cook").
            (has_any(&ws, TROUBLE) || (negative && has_any(&ws, FINE))) && !has_any(&ws, WEARY) && !input.contains('?')
        }
        Plan::OfferBreak => has_any(&ws, WEARY) && !input.contains('?'),
        Plan::AskWhatYouDid { verb } => {
            let cue = match verb.as_str() {
                "learn" => LESSON,
                "read" if has_any(&ws, DID) || has("about") => READING,
                "read" => return false,
                _ => SAW,
            };
            has_any(&ws, cue) && !future && !input.contains('?')
        }
    }
}

/// "I" may only think, hope, see, understand… — never claim a life
/// ("I went", "I love dogs"). "I'm" may only be sorry, glad or sure.
const I_MAY: &[&str] = &["hope", "think", "see", "understand", "agree", "wonder", "imagine", "bet", "guess", "am"];
const I_AM_MAY: &[&str] = &["sorry", "glad", "happy", "not", "sure", "afraid"];
const PERSONA: &[&str] = &["my", "mine", "our", "ours", "we", "we're", "we've", "we'll", "us", "myself", "ourselves", "i've", "i'll", "i'd"];

/// Words that refer back to what the user said ("That sounds tiring.").
const ANAPHORS: &[&str] = &["it", "that", "this", "those", "these", "they", "them", "he", "she", "him", "her", "there", "it's", "that's"];
/// Words too common to show a reply engages with the turn.
const STOP: &[&str] = &[
    "the", "a", "an", "and", "or", "but", "to", "of", "in", "on", "at", "for", "with", "is", "are", "was",
    "were", "be", "do", "does", "did", "you", "your", "i", "i'm", "me", "my", "what", "how", "why", "so",
    "very", "really", "just", "today", "have", "has", "had", "not", "about", "like", "get", "got",
];

/// The reply ENGAGES with the turn: it shares a content word with it (or
/// the stem of one: "bake" / "baked"), or refers back to it. A reply that
/// could follow anything ("What do you like?", "How are you?") is a guess.
fn engages(input_words: &[String], ws: &[String]) -> bool {
    let stem = |w: &str| w.chars().take(4).collect::<String>();
    let content = |w: &String| w.len() > 2 && !STOP.contains(&w.as_str());
    // "this"/"that" engage only a turn with something to refer to ("See
    // you!" -> "Wow, this is amazing!" refers to nothing).
    (has_any(ws, ANAPHORS) && input_words.len() >= 4)
        || ws.iter().filter(|w| content(w)).any(|w| {
            input_words.iter().filter(|i| content(i)).any(|i| i == w || (w.len() >= 4 && i.len() >= 4 && stem(i) == stem(w)))
        })
}

/// Questions that only ask the user to GO ON ("What happened?", "What's
/// up?", "What did you see?", "What do you mean?") engage any turn: they
/// claim nothing and invent nothing. A closed list, so a question that
/// could follow anything ("How are you?", "What do you like?") is still a
/// guess, and none presumes trouble ("What's wrong?").
const GO_ON_OPENERS: &[&str] = &["what", "what's", "how"];
const GO_ON_WORDS: &[&str] = &[
    "happened", "happen", "did", "do", "does", "you", "see", "mean", "is", "was", "it", "that", "going", "on", "up",
    "so", "then", "next", "the",
];

/// `text` is one short question asking the user to go on, perhaps after a
/// bare reaction ("Oh, cool. What did you see?").
fn asks_to_go_on(text: &str) -> bool {
    let sentences = lexicon_grammaticae::utils::split_sentences(text);
    let Some((question, before)) = sentences.split_last() else { return false };
    let qw = words(question);
    text.matches('?').count() == 1
        && question.trim_end().ends_with('?')
        && before.iter().all(|s| words(s).iter().all(|w| REACTIONS.contains(&w.as_str()) || CHEER.contains(&w.as_str())))
        && qw.len() <= 5
        && qw.first().is_some_and(|w| GO_ON_OPENERS.contains(&w.as_str()))
        && qw[1..].iter().all(|w| GO_ON_WORDS.contains(&w.as_str()))
}

/// Free text passes when Lexi could honestly say it about this turn: its
/// words pass every guard, and the engine reads each sentence as English
/// that names, counts and coins nothing the user did not.
pub(super) fn free_text_fits(input: &str, text: &str, validator: &Validator) -> bool {
    free_text_guard(input, text) && free_text_reads(input, text, validator)
}

/// The guards on the words alone (Aeterna's port has exactly these).
pub(super) fn free_text_guard(input: &str, text: &str) -> bool {
    let ws = words(text);
    let input_words = words(input);
    if ws.is_empty() || ws.len() > 30 || !text.ends_with(['.', '!', '?']) {
        return false;
    }
    if text.to_lowercase().trim_end_matches(['.', '!', '?']) == input.to_lowercase().trim().trim_end_matches(['.', '!', '?']) {
        return false; // parroting
    }
    if !engages(&input_words, &ws) && !asks_to_go_on(text) {
        return false;
    }
    // No claims: each sentence asks, or reacts ("That sounds hard.", "I'm
    // sorry to hear that."). A statement of fact from the model would be a
    // fact nobody checked ("Yes, they are very friendly dogs.").
    for sentence in lexicon_grammaticae::utils::split_sentences(text) {
        let sw = words(&sentence);
        let reacts = sentence.trim_end().ends_with('?')
            || sw.first().is_some_and(|w| REACTIONS.contains(&w.as_str()))
            // A greeting answers a greeting ("Hey!" to "Hey, I'm home.").
            || (sw.first().is_some_and(|w| matches!(w.as_str(), "hi" | "hello" | "hey")) && has_any(&input_words, GREETING))
            || (sw.first().is_some_and(|w| w == "i" || w == "i'm") && sw.get(1).is_some_and(|w| I_AM_MAY.contains(&w.as_str()) || I_MAY.contains(&w.as_str())));
        if !reacts {
            return false;
        }
    }
    // Lexi cannot see or hear the user ("You look it.", "You sound tired.").
    if ws.windows(2).any(|p| p[0] == "you" && matches!(p[1].as_str(), "look" | "looked" | "seem" | "sound" | "sounded")) {
        return false;
    }
    // Never challenge the user for what they did ("Why did you do that?").
    if ws.first().is_some_and(|w| w == "why") && ws.get(2).is_some_and(|w| w == "you") {
        return false;
    }
    // No life of its own.
    if has_any(&ws, PERSONA) {
        return false;
    }
    for (i, w) in ws.iter().enumerate() {
        let next = ws.get(i + 1).map(String::as_str).unwrap_or("");
        match w.as_str() {
            "i" if !I_MAY.contains(&next) => return false,
            "i'm" if !I_AM_MAY.contains(&next) => return false,
            "i" if next == "am" && !I_AM_MAY.contains(&ws.get(i + 2).map(String::as_str).unwrap_or("")) => return false,
            _ => {}
        }
    }
    // No feeling, greeting, thanks or farewell the turn did not bring.
    for w in &ws {
        if FEELING_WORDS.contains(&w.as_str()) && !named(&input_words, w) {
            return false;
        }
    }
    // Sympathy answers trouble; cheer never does.
    let trouble = has_any(&input_words, TROUBLE) || has_any(&input_words, NEGATIVE);
    if has_any(&ws, &["sorry"]) != trouble && (has_any(&ws, &["sorry"]) || has_any(&ws, CHEER)) {
        return false;
    }
    if has_any(&ws, &["hi", "hello", "hey", "goodbye", "bye"]) && !has_any(&input_words, GREETING) && !has_any(&input_words, FAREWELL) {
        return false;
    }
    let sentences = lexicon_grammaticae::utils::split_sentences(text);
    !(sentences.is_empty() || sentences.len() > 2 || text.matches('?').count() > 1)
}

/// The engine's reading of each sentence: valid, and with no name, number
/// or unknown word the user did not say.
fn free_text_reads(input: &str, text: &str, validator: &Validator) -> bool {
    let input_words = words(input);
    for s in &lexicon_grammaticae::utils::split_sentences(text) {
        let d = validator.validate(s.trim());
        if !matches!(d.result, ValidationResult::Valid) {
            return false;
        }
        for (w, t) in d.words.iter().zip(&d.tags) {
            let lw = w.to_lowercase();
            let used = input_words.contains(&lw);
            match t {
                // A name, a number, or a word the dictionary does not know:
                // only if the user said it (Sermo must not invent facts).
                WordType::ProperNoun | WordType::Number | WordType::Ordinal | WordType::Unknown if !used => {
                    if !(matches!(t, WordType::ProperNoun) && lw == "i") {
                        return false;
                    }
                }
                _ => {}
            }
        }
        // A capitalised word mid-sentence is a name whatever its tag.
        for (i, w) in s.split_whitespace().enumerate() {
            let bare: String = w.chars().filter(|c| c.is_alphanumeric()).collect();
            if i > 0 && bare.starts_with(char::is_uppercase) && bare != "I" && !input_words.contains(&bare.to_lowercase()) {
                return false;
            }
        }
    }
    true
}

/// Ask Sermo for a reply to `input`, after Lexi's `previous` reply. `stock`
/// is the rules' reply when it was a stock one Sermo may replace (None when
/// the rules were silent): then the reply must keep its move.
pub(super) fn propose(
    input: &str,
    previous: Option<&str>,
    stock: Option<&str>,
    // False when the stock reply opens a goal dialogue ("Do you already have
    // water?"): a plan may still replace it (the goal is then dropped, as for
    // Lingua), but free text never does — it would lose the goal for words
    // that answer nothing.
    free_text: bool,
    validator: &Validator,
) -> Option<Spoken> {
    propose_with(crate::sermo::model()?, input, previous, stock, free_text, validator)
}

/// `propose` with the model given (the Eternity oracle passes a weight file).
pub(super) fn propose_with(
    model: &crate::sermo::Model,
    input: &str,
    previous: Option<&str>,
    stock: Option<&str>,
    free_text: bool,
    validator: &Validator,
) -> Option<Spoken> {
    let prompt = model.prompt(previous, input);
    // First the plans: Sermo picks the likeliest that fits, and the engine
    // writes it.
    for (_, plan, _) in chosen_plans(model, &prompt, input, stock, validator) {
        if let Some(text) = lexicon_grammaticae::speak::say(validator, &plan.parts()) {
            return Some(Spoken { text, plan: Some(plan) });
        }
    }
    // Where no plan fits, its own words, guarded.
    let candidates = model.replies(&prompt, WIDTH, MAX_TOKENS);
    for c in candidates {
        if c.score < FLOOR {
            break;
        }
        if let Some(plan) = plan_of(&c.text) {
            if stock.is_some_and(|s| !super::social::keeps_the_move(s, &plan)) {
                continue;
            }
            if !plan_fits(input, &plan) || !super::social::names_the_feeling(input, &plan) {
                continue;
            }
            if let Some(text) = lexicon_grammaticae::speak::say(validator, &plan.parts()) {
                return Some(Spoken { text, plan: Some(plan) });
            }
            continue;
        }
        // Free text never replaces a farewell, and replaces other stock
        // replies only when it is not itself a greeting.
        // Nor does it replace the echo of what Lexi just learned ("Noted:
        // you have two mothers."), or answer a question: an answer is the
        // rules' to work out, never a guess.
        if !free_text
            || stock.is_some_and(|s| super::conversation::is_farewell(s) || s.starts_with("Noted: "))
            || input.contains('?')
        {
            continue;
        }
        // Replacing a stock reply, it keeps every name or place of the
        // user's that the stock reply kept ("…my trip to Lisbon…").
        let keeps_names = stock.is_none_or(|s| {
            input
                .split(|ch: char| !ch.is_alphanumeric())
                .skip(1)
                .filter(|w| w.chars().next().is_some_and(char::is_uppercase) && *w != "I")
                .all(|w| !s.contains(w) || c.text.contains(w))
        });
        if keeps_names && free_text_fits(input, &c.text, validator) {
            return Some(Spoken { text: c.text, plan: None });
        }
    }
    None
}

/// Every candidate Sermo proposed for a turn, with its score and what Lexi
/// made of it — the `:sermo` diagnostic.
pub(super) fn report(input: &str, previous: Option<&str>, validator: &Validator) -> Vec<(String, f32, String)> {
    let Some(model) = crate::sermo::model() else { return Vec::new() };
    let prompt = model.prompt(previous, input);
    let mut out = Vec::new();
    let mut chosen = false;
    for c in model.replies(&prompt, WIDTH, MAX_TOKENS) {
        let verdict = if c.score < FLOOR {
            "below the confidence floor".to_string()
        } else if let Some(plan) = plan_of(&c.text) {
            if !plan_fits(input, &plan) || !super::social::names_the_feeling(input, &plan) {
                format!("plan ({}) does not fit the turn", plan.describe())
            } else if lexicon_grammaticae::speak::say(validator, &plan.parts()).is_none() {
                "plan the engine would not write".to_string()
            } else if chosen {
                format!("plan ({}), not needed", plan.describe())
            } else {
                chosen = true;
                format!("SAID: plan ({}), written by the engine", plan.describe())
            }
        } else if !free_text_fits(input, &c.text, validator) {
            "free text, refused by a guard".to_string()
        } else if chosen {
            "free text, not needed".to_string()
        } else {
            chosen = true;
            "SAID: free text, past every guard".to_string()
        };
        out.push((c.text, c.score, verdict));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use lexicon_grammaticae::{init_patterns, Lexicon};

    fn validator() -> Validator<'static> {
        let mut lex = Lexicon::new();
        lex.load_all();
        init_patterns(&mut lex);
        Validator::new(Box::leak(Box::new(lex)))
    }

    #[test]
    fn plans_take_their_slots_and_polarity_from_the_turn() {
        let ask = |a: &str| Plan::AskAbout { verb: "like".into(), activity: a.into(), name: None };
        assert!(plan_fits("I love rowing.", &ask("rowing")));
        assert!(!plan_fits("I love rowing.", &ask("skating")), "an activity the user never named");
        assert!(!plan_fits("I don't like rowing.", &ask("rowing")), "enthusiasm for a dislike");
        assert!(plan_fits("I don't like rowing.", &Plan::AskRather));
        assert!(!plan_fits("I like rowing.", &Plan::AskRather));
        // "Beth." answering a clarification is not an introduction.
        assert!(!plan_fits("Beth.", &Plan::MeetAndAskHow { name: "Beth".into() }));
        assert!(plan_fits("Hi, I'm Beth.", &Plan::MeetAndAskHow { name: "Beth".into() }));
        assert!(!plan_fits("What is a volcano?", &Plan::GreetAndAskHow));
        assert!(!plan_fits("Thanks!", &Plan::Farewell));
        assert!(plan_fits("I feel anxious.", &Plan::AskFeelingAbout { feeling: "anxious".into() }));
        assert!(!plan_fits("I feel sad.", &Plan::AskFeelingAbout { feeling: "happy".into() }));
        // A question naming a name and a noun is not about liking ("What is
        // the capital of France?" was answered "France likes capital.").
        let likes = |n: &str, a: &str| Plan::StateLikes { name: n.into(), activity: a.into() };
        assert!(!plan_fits("What is the capital of France?", &likes("France", "capital")));
        assert!(plan_fits("Does Ada like jazz?", &likes("Ada", "jazz")));
    }

    #[test]
    fn free_text_keeps_to_what_the_user_said() {
        let v = validator();
        let ok = |input: &str, text: &str| free_text_fits(input, text, &v);
        assert!(!ok("I baked bread for the first time.", "Why did you do that?"));
        assert!(!ok("I'm thirsty.", "Yeah, you look it. What do you want?"));
        assert!(!ok("Gizmos are dogs.", "Yes, they are very friendly dogs. Do you like dogs?"));
        assert!(!ok("See you!", "Wow, this is amazing!"));
        // Sympathy answers trouble, and cheer never does.
        assert!(!ok("Guess what, I aced my maths test!", "I'm sorry to hear that."));
        assert!(!ok("I failed my maths test.", "That's great! What did you study?"));
        assert!(ok("I failed my maths test.", "I'm sorry to hear that. What happened?"));
        assert!(ok("My cat keeps waking me up at night.", "That sounds tiring. Does your cat sleep during the day?"));
        // Invented names, numbers, a life of its own, a feeling never named.
        assert!(!ok("My cat keeps waking me up.", "Maybe Bella is hungry."), "invented name");
        assert!(!ok("I baked bread.", "I baked 12 loaves last week."), "a life of its own");
        assert!(!ok("I baked bread.", "My mother bakes bread too."), "a family of its own");
        assert!(!ok("Work was busy today.", "Why are you so angry?"), "a feeling never named");
        assert!(!ok("Work was busy today.", "Hello! How are you?"), "a greeting out of nowhere");
        assert!(!ok("Work was busy today.", "Work was busy today."), "parroting");
        // A sympathetic "I" is fine; an ability, a refusal or a taste is not.
        assert!(ok("Work was busy today.", "I hope you can rest after work."));
        assert!(!ok("Do you ever get bored?", "I don't know."), "not engaged, and a claim");
        // A reply that could follow anything is a guess.
        assert!(!ok("My cat keeps waking me up at night.", "How are you?"));
        assert!(!ok("I'm learning to play the piano.", "What do you like?"));
        assert!(ok("I'm learning to play the piano.", "How long have you been playing the piano?"));
        // ...but asking the user to go on engages any turn.
        assert!(ok("I tried rowing today.", "What happened?"));
        assert!(ok("We visited the museum.", "Wow. What did you see?"));
        assert!(ok("Hey, I need to talk to you about something.", "What is it?"));
        assert!(ok("I am Ada.", "What does that mean?"));
        // The rule itself, apart from the validator (which still refuses
        // "Oh, cool.", "What's up?" and "What do you mean?").
        assert!(asks_to_go_on("Oh, cool. What did you see?"));
        assert!(asks_to_go_on("What's up?"));
        assert!(!asks_to_go_on("How are you?"));
        assert!(!asks_to_go_on("What do you like?"));
        assert!(!asks_to_go_on("Oh, I see. What happened?"), "a reaction with a claim of its own");
        assert!(!ok("I won the race!", "What's wrong?"), "presumes trouble");
        assert!(!ok("I went rowing with Ada today.", "Why?"), "not on the list");
        assert!(!ok("I tried rowing today.", "What happened? What did you see?"), "one question");
        assert!(!ok("I tried rowing today.", "What happened to your boat?"), "a word of its own");
        // A greeting answers a greeting, and only a greeting.
        assert!(ok("Hey, I'm home from work.", "Hey! How was your day?"));
        assert!(!ok("I'm home from work.", "Hey! How was your day?"), "a greeting out of nowhere");
    }
}
