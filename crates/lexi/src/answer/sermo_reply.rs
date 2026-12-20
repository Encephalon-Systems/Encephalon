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

use super::speech::{plan_of, Plan};

/// How many replies Sermo proposes, and how long one may be (tokens).
const WIDTH: usize = 4;
const MAX_TOKENS: usize = 32;
/// The least mean log-probability per token a reply may have: below it the
/// model is guessing, whatever the guards say. Set on the held-out set
/// (experiments/sermo/README.md).
pub(super) const FLOOR: f32 = -1.6;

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
const FAREWELL: &[&str] = &["bye", "goodbye", "later", "night", "farewell", "off", "leaving", "go", "care", "heading"];
const INTRODUCTION: &[&str] = &["i'm", "am", "name", "name's", "call", "called"];
/// Feeling words a reply may only use if the user used them (or a synonym).
const FEELING_WORDS: &[&str] = &[
    "happy", "sad", "excited", "worried", "tired", "upset", "angry", "nervous", "anxious", "scared",
    "proud", "glad", "thrilled", "afraid", "lonely", "bored", "stressed", "frustrated", "depressed",
    "disappointed", "jealous", "hurt", "sick", "exhausted", "miserable",
];

/// The user used `word`, or a thesaurus synonym of it.
fn named(input_words: &[String], word: &str) -> bool {
    if input_words.iter().any(|w| w == word) {
        return true;
    }
    let synonyms = lexicon_grammaticae::lexicon::thesaurus::synonyms(word);
    input_words.iter().any(|w| synonyms.iter().any(|s| s == w))
}

/// A plan fits the turn: its slots come from what the user said, its
/// polarity matches, and greetings, thanks and farewells answer only those.
pub(super) fn plan_fits(input: &str, plan: &Plan) -> bool {
    let ws = words(input);
    let has = |s: &str| ws.iter().any(|w| w == &s.to_lowercase());
    let negative = has_any(&ws, NEGATIVE);
    match plan {
        Plan::AskAbout { activity, name, .. } => has(activity) && name.as_deref().is_none_or(has) && !negative,
        Plan::MeetAndAskPractice { name, activity } => {
            has(name) && has(activity) && has_any(&ws, INTRODUCTION) && !negative
        }
        Plan::MeetAndAskHow { name } => has(name) && has_any(&ws, INTRODUCTION),
        Plan::StateLikes { name, activity } => has(name) && has(activity) && input.contains('?'),
        Plan::AskShared { name, activity, .. } | Plan::AskBothAbout { name, activity } => {
            has(name) && has(activity) && !negative
        }
        Plan::AskHowItWent { activity } | Plan::AskWhatMadeYouTry { activity } => has(activity) && !negative,
        Plan::AskRather => negative,
        Plan::GreetAndAskHow => has_any(&ws, GREETING),
        Plan::Welcome => has_any(&ws, THANKS),
        Plan::Farewell => has_any(&ws, FAREWELL) && !input.contains('?'),
        Plan::AskWhatKind { thing } => has(thing) && !negative,
        Plan::AskHowWas { event } => has(event),
        Plan::GladToHear => !negative && !input.contains('?'),
        Plan::GoodNews => !negative && !input.contains('?'),
        Plan::AskFeelingAbout { feeling } => named(&ws, feeling),
        Plan::AskWhatHappened | Plan::OfferBreak | Plan::AskWhatYouDid { .. } => !input.contains('?'),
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
    has_any(ws, ANAPHORS)
        || ws.iter().filter(|w| content(w)).any(|w| {
            input_words.iter().filter(|i| content(i)).any(|i| i == w || (w.len() >= 4 && i.len() >= 4 && stem(i) == stem(w)))
        })
}

/// Free text passes when Lexi could honestly say it about this turn.
pub(super) fn free_text_fits(input: &str, text: &str, validator: &Validator) -> bool {
    let ws = words(text);
    let input_words = words(input);
    if ws.is_empty() || ws.len() > 30 || !text.ends_with(['.', '!', '?']) {
        return false;
    }
    if text.to_lowercase().trim_end_matches(['.', '!', '?']) == input.to_lowercase().trim().trim_end_matches(['.', '!', '?']) {
        return false; // parroting
    }
    if !engages(&input_words, &ws) {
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
    if has_any(&ws, &["hi", "hello", "hey", "goodbye", "bye"]) && !has_any(&input_words, GREETING) && !has_any(&input_words, FAREWELL) {
        return false;
    }
    let sentences = lexicon_grammaticae::utils::split_sentences(text);
    if sentences.is_empty() || sentences.len() > 2 || text.matches('?').count() > 1 {
        return false;
    }
    for s in &sentences {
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
    validator: &Validator,
) -> Option<Spoken> {
    let model = crate::sermo::model()?;
    let prompt = model.prompt(previous, input);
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
        if stock.is_some_and(super::conversation::is_farewell) {
            continue;
        }
        if free_text_fits(input, &c.text, validator) {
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
    }

    #[test]
    fn free_text_keeps_to_what_the_user_said() {
        let v = validator();
        let ok = |input: &str, text: &str| free_text_fits(input, text, &v);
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
    }
}
