// src/convo/data.rs - Build a labeled dialogue-act dataset (read-only).
//
// Each dialogue act has a family of templates. We synthesise utterances from
// them and label every utterance with the act that generated it (template-
// grounded supervision — the conventional way to bootstrap an intent model).
// The social acts use small hand-curated cue-phrase lists with light decoration
// for variety; the content acts (question / statement) fill slots from the live
// Lexicon, so any vocabulary growth automatically widens the distribution.
//
// Nothing here mutates engine state: we only READ the Lexicon (for content
// words) and the Validator's tagger (for POS features in features.rs).

use lexicon_grammaticae::{Lexicon, Validator, WordType};
use rand::seq::SliceRandom;
use rand::Rng;

use super::features::{encode, FEATURE_DIM};
use super::{act_id, Act, NUM_ACTS};

/// One encoded example: feature vector `x` and act label `y`.
#[derive(Clone)]
pub struct Sample {
    pub x: Vec<f32>,
    pub y: i64,
}

/// A train/validation split plus per-class counts (for the trainer's report).
pub struct Dataset {
    pub train: Vec<Sample>,
    pub val: Vec<Sample>,
    pub feature_dim: usize,
    pub per_class: [usize; NUM_ACTS],
}

// ---- content-word pools drawn from the live lexicon ----

struct Vocab {
    adj: Vec<String>,
    noun_sg: Vec<String>,
    noun_pl: Vec<String>,
    verb_past: Vec<String>,
    verb_base: Vec<String>,
    verb_pl: Vec<String>,
    prep: Vec<String>,
}

// Fallbacks if the lexicon yields nothing for a category (never happens in
// practice, but keeps the synthesiser total).
const ADJ: &[&str] = &["big", "small", "red", "happy", "old"];
const NOUN_SG: &[&str] = &["dog", "cat", "house", "boy", "tree"];
const NOUN_PL: &[&str] = &["dogs", "cats", "houses", "trees"];
const VERB_PAST: &[&str] = &["barked", "ran", "saw", "ate", "jumped"];
const VERB_BASE: &[&str] = &["run", "eat", "see", "jump", "sleep"];
const VERB_PL: &[&str] = &["run", "eat", "see", "like"];
const PREP: &[&str] = &["in", "on", "near", "under"];

impl Vocab {
    const POOL_CAP: usize = 300;

    fn from_lexicon<R: Rng>(lex: &Lexicon, rng: &mut R) -> Self {
        let draw = |t: WordType, fallback: &[&str], rng: &mut R| -> Vec<String> {
            let mut v: Vec<String> = lex
                .list_words_by_type(&t)
                .into_iter()
                .filter(|w| {
                    let n = w.chars().count();
                    (2..=12).contains(&n) && w.chars().all(|c| c.is_ascii_lowercase())
                })
                .collect();
            if v.is_empty() {
                return fallback.iter().map(|s| s.to_string()).collect();
            }
            v.shuffle(rng);
            v.truncate(Self::POOL_CAP);
            v
        };
        Vocab {
            adj: draw(WordType::Adjective, ADJ, rng),
            noun_sg: draw(WordType::NounSg, NOUN_SG, rng),
            noun_pl: draw(WordType::NounPl, NOUN_PL, rng),
            verb_past: draw(WordType::VerbPast, VERB_PAST, rng),
            verb_base: draw(WordType::VerbBase, VERB_BASE, rng),
            verb_pl: draw(WordType::VerbPl, VERB_PL, rng),
            prep: draw(WordType::Preposition, PREP, rng),
        }
    }
}

fn pick<'a, R: Rng>(pool: &'a [String], rng: &mut R) -> &'a str {
    pool.choose(rng).map(|s| s.as_str()).unwrap_or("thing")
}

// ---- social cue phrases (closed sets, lightly decorated) ----

const GREETING: &[&str] = &[
    "hello", "hi", "hey", "hiya", "howdy", "greetings", "yo", "good morning",
    "good afternoon", "good evening", "morning", "evening", "hey there", "hello there",
];
const FAREWELL: &[&str] = &[
    "goodbye", "bye", "bye bye", "see you", "see you later", "see ya", "farewell",
    "good night", "take care", "catch you later", "until next time", "so long",
    "later", "i am off", "got to go",
];
const THANKS: &[&str] = &[
    "thank you", "thanks", "thanks a lot", "thank you so much", "many thanks",
    "thanks a bunch", "much appreciated", "i appreciate it", "thank you very much",
    "cheers", "thanks so much", "thanks again",
];
const WELLBEING: &[&str] = &[
    "how are you", "how are you doing", "how is it going", "how do you do",
    "how have you been", "are you okay", "how are things", "how is everything",
    "are you doing well", "how are you today", "hope you are well", "how is your day",
];
const IDENTITY: &[&str] = &[
    "who are you", "what is your name", "what are you", "tell me about yourself",
    "what should i call you", "who am i talking to", "are you a robot",
    "what kind of program are you", "do you have a name", "introduce yourself",
    "what is your purpose", "are you human",
];
const CAPABILITY: &[&str] = &[
    "what can you do", "can you help me", "what do you do", "how can you help",
    "what are you able to do", "can you help", "what features do you have",
    "help me", "i need help", "what can you help with", "are you able to help",
    "what can i ask you",
];
const AFFIRM: &[&str] = &[
    "yes", "yeah", "yep", "yup", "sure", "of course", "absolutely", "definitely",
    "okay", "ok", "sounds good", "that is correct", "indeed", "i agree", "certainly",
    "right", "correct", "for sure", "no problem", "you are right",
];
const NEGATE: &[&str] = &[
    "no", "nope", "nah", "not really", "i do not think so", "no thanks",
    "no thank you", "absolutely not", "definitely not", "never", "i disagree",
    "that is wrong", "not now", "no way", "i do not agree", "certainly not",
    "not at all", "i am afraid not",
];

const LEAD: &[&str] = &["", "", "", "oh", "well"];
const ADDRESS: &[&str] = &["", "", "", "there", "friend", "lexi"];

/// Decorate a social core phrase with an optional lead and trailing address.
fn decorate_social<R: Rng>(core: &str, rng: &mut R) -> String {
    let lead = *LEAD.choose(rng).unwrap();
    // Avoid a double "there" (e.g. "hey there" + "there").
    let trail = if core.ends_with("there") {
        ""
    } else {
        *ADDRESS.choose(rng).unwrap()
    };
    let mut parts: Vec<&str> = Vec::new();
    if !lead.is_empty() {
        parts.push(lead);
    }
    parts.push(core);
    if !trail.is_empty() {
        parts.push(trail);
    }
    parts.join(" ")
}

const Q_TEMPLATES: &[&str] = &[
    "what is a {ns}",
    "what is the {ns}",
    "what is {ns}",
    "where is the {ns}",
    "where are the {np}",
    "what does {ns} mean",
    "what does the {ns} {vb}",
    "is the {ns} {adj}",
    "are the {np} {adj}",
    "does the {ns} {vb}",
    "can a {ns} {vb}",
    "what color is the {ns}",
    "how {adj} is the {ns}",
    "who {vpast} the {ns}",
    "why is the {ns} {adj}",
    "when did the {ns} {vb}",
];

const S_TEMPLATES: &[&str] = &[
    "the {ns} {vpast}",
    "the {adj} {ns} {vpast}",
    "i like {np}",
    "i have a {ns}",
    "the {ns} is {adj}",
    "the {np} are {adj}",
    "the {np} {vpl}",
    "she {vpast} the {ns}",
    "he {vpast} a {adj} {ns}",
    "i saw a {ns}",
    "we {vpl} the {np}",
    "the {ns} {vpast} {prep} the {ns}",
    "my {ns} is {adj}",
    "they {vpast} {prep} the {ns}",
    // Pronoun-subject copulars with a personal tail — absent from the original
    // set, so "it is soothing to me" was read as THANKS (89%) instead of a
    // statement.
    "it is {adj}",
    "it is {adj} to me",
    "that is {adj} to me",
    "it was {adj} for me",
    "this {ns} is {adj} to me",
];

/// Expand one `{..}`-slotted template against the vocab.
fn fill<R: Rng>(tmpl: &str, vocab: &Vocab, rng: &mut R) -> String {
    let mut out = String::with_capacity(tmpl.len() + 16);
    let mut rest = tmpl;
    while let Some(open) = rest.find('{') {
        out.push_str(&rest[..open]);
        let close = rest[open..].find('}').map(|i| open + i).unwrap_or(rest.len());
        let key = &rest[open + 1..close];
        let word = match key {
            "ns" => pick(&vocab.noun_sg, rng),
            "np" => pick(&vocab.noun_pl, rng),
            "adj" => pick(&vocab.adj, rng),
            "vpast" => pick(&vocab.verb_past, rng),
            "vb" => pick(&vocab.verb_base, rng),
            "vpl" => pick(&vocab.verb_pl, rng),
            "prep" => pick(&vocab.prep, rng),
            _ => "thing",
        };
        out.push_str(word);
        rest = &rest[(close + 1).min(rest.len())..];
    }
    out.push_str(rest);
    out
}

/// Generate a single utterance for `act`.
fn generate<R: Rng>(act: Act, vocab: &Vocab, rng: &mut R) -> String {
    let social = |list: &[&str], rng: &mut R| decorate_social(list.choose(rng).unwrap(), rng);
    match act {
        Act::Greeting => social(GREETING, rng),
        Act::Farewell => social(FAREWELL, rng),
        Act::Thanks => social(THANKS, rng),
        Act::Wellbeing => social(WELLBEING, rng),
        Act::Identity => social(IDENTITY, rng),
        Act::Capability => social(CAPABILITY, rng),
        Act::Affirm => social(AFFIRM, rng),
        Act::Negate => social(NEGATE, rng),
        Act::Question => {
            let s = fill(Q_TEMPLATES.choose(rng).unwrap(), vocab, rng);
            // Teach the question-mark cue on roughly half of questions.
            if rng.gen_bool(0.5) {
                format!("{s} ?")
            } else {
                s
            }
        }
        Act::Statement => fill(S_TEMPLATES.choose(rng).unwrap(), vocab, rng),
    }
}

/// Build the encoded, split dataset. `per_class` is the target number of unique
/// utterances to synthesise for each act.
pub fn build(
    validator: &Validator,
    lexicon: &Lexicon,
    per_class: usize,
    val_fraction: f64,
) -> Dataset {
    let mut rng = rand::thread_rng();
    let vocab = Vocab::from_lexicon(lexicon, &mut rng);

    let mut all: Vec<Sample> = Vec::new();
    let mut counts = [0usize; NUM_ACTS];

    for &act in super::ACTS.iter() {
        let id = act_id(act);
        let mut seen = std::collections::HashSet::new();
        let max_attempts = per_class * 12;
        let mut attempts = 0;
        while seen.len() < per_class && attempts < max_attempts {
            attempts += 1;
            let s = generate(act, &vocab, &mut rng);
            let norm = s.split_whitespace().collect::<Vec<_>>().join(" ");
            if norm.is_empty() || !seen.insert(norm.clone()) {
                continue;
            }
            let tokens: Vec<String> = norm.split_whitespace().map(|w| w.to_string()).collect();
            let tags = validator.get_tags(&norm);
            all.push(Sample {
                x: encode(&tokens, &tags),
                y: id as i64,
            });
            counts[id] += 1;
        }
    }

    all.shuffle(&mut rng);
    let val_n = ((all.len() as f64) * val_fraction) as usize;
    let val = all.split_off(all.len() - val_n.min(all.len()));

    Dataset {
        train: all,
        val,
        feature_dim: FEATURE_DIM,
        per_class: counts,
    }
}
