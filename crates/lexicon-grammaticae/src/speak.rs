//! The engine as a WRITER: a sentence from a description of what to say.
//!
//! A caller (Lexi, or a language model planning a reply) states the content —
//! who, which verb, what tense, statement, question or command, the object,
//! a preposition, an infinitive that follows — and the engine supplies the
//! English: verb forms from the same tables that register them, agreement,
//! pronoun case, do-support, inversion and punctuation. [`say`] then judges
//! every sentence with the validator and returns nothing rather than a
//! sentence the engine itself would reject.
//!
//! Nothing here chooses WHAT to say; that is the caller's. Nothing in the
//! caller decides HOW it is said; that is this module's.

use crate::lexicon::{inflect, VerbForm};
use crate::validator::{ValidationResult, Validator};

/// A noun phrase.
#[derive(Clone, Debug, PartialEq)]
pub enum Np {
    I,
    You,
    He,
    She,
    It,
    We,
    They,
    /// A person's name: third person singular, written as given.
    Name(String),
    /// A thing, written as given ("a break", "rowing"): third singular.
    Thing(String),
    /// "you and Ada": coordinated, plural.
    And(Box<Np>, Box<Np>),
}

impl Np {
    pub fn and(self, other: Np) -> Np {
        Np::And(Box::new(self), Box::new(other))
    }

    /// (person, plural)
    fn agreement(&self) -> (u8, bool) {
        match self {
            Np::I => (1, false),
            Np::We => (1, true),
            Np::You => (2, true),
            Np::They | Np::And(..) => (3, true),
            _ => (3, false),
        }
    }

    fn subject(&self) -> String {
        match self {
            Np::I => "I".into(),
            Np::You => "you".into(),
            Np::He => "he".into(),
            Np::She => "she".into(),
            Np::It => "it".into(),
            Np::We => "we".into(),
            Np::They => "they".into(),
            Np::Name(n) | Np::Thing(n) => n.clone(),
            // The first person goes last: "Ada and I".
            Np::And(a, b) if **a == Np::I => format!("{} and I", b.subject()),
            Np::And(a, b) => format!("{} and {}", a.subject(), b.subject()),
        }
    }

    fn object(&self) -> String {
        match self {
            Np::I => "me".into(),
            Np::He => "him".into(),
            Np::She => "her".into(),
            Np::We => "us".into(),
            Np::They => "them".into(),
            Np::And(a, b) if **a == Np::I => format!("{} and me", b.object()),
            Np::And(a, b) => format!("{} and {}", a.object(), b.object()),
            other => other.subject(),
        }
    }
}

/// How a following verb attaches: "want TO try", "made you WANT".
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Infinitive {
    To,
    Bare,
}

/// A verb phrase: the verb's lemma and what follows it.
#[derive(Clone, Debug, PartialEq)]
pub struct Vp {
    pub verb: String,
    pub object: Option<Np>,
    /// A predicate word after "be" ("excited", "welcome").
    pub complement: Option<String>,
    /// A preposition and its object; no object strands the preposition
    /// ("What are you excited ABOUT?").
    pub pp: Option<(String, Option<Np>)>,
    /// A closing adverb ("soon").
    pub adverb: Option<String>,
    pub then: Option<(Infinitive, Box<Vp>)>,
}

impl Vp {
    pub fn new(verb: &str) -> Vp {
        Vp { verb: verb.to_lowercase(), object: None, complement: None, pp: None, adverb: None, then: None }
    }
    pub fn object(mut self, np: Np) -> Vp {
        self.object = Some(np);
        self
    }
    pub fn complement(mut self, word: &str) -> Vp {
        self.complement = Some(word.into());
        self
    }
    pub fn pp(mut self, prep: &str, np: Option<Np>) -> Vp {
        self.pp = Some((prep.into(), np));
        self
    }
    pub fn adverb(mut self, word: &str) -> Vp {
        self.adverb = Some(word.into());
        self
    }
    pub fn then(mut self, how: Infinitive, vp: Vp) -> Vp {
        self.then = Some((how, Box::new(vp)));
        self
    }

    /// Everything after the verb itself.
    fn rest(&self) -> Vec<String> {
        let mut out = Vec::new();
        if let Some(o) = &self.object {
            out.push(o.object());
        }
        if let Some(c) = &self.complement {
            out.push(c.clone());
        }
        if let Some((how, vp)) = &self.then {
            if *how == Infinitive::To {
                out.push("to".into());
            }
            out.push(vp.verb.clone());
            out.extend(vp.rest());
        }
        if let Some((p, np)) = &self.pp {
            out.push(p.clone());
            if let Some(np) = np {
                out.push(np.object());
            }
        }
        if let Some(a) = &self.adverb {
            out.push(a.clone());
        }
        out
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Tense {
    Present,
    Past,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Mood {
    Statement,
    YesNo,
    /// A wh-question. `subject` is true when the wh-word IS the subject
    /// ("What happened?"); otherwise the caller leaves the questioned part
    /// out of the verb phrase.
    Wh { word: String, subject: bool },
    Imperative,
}

/// One clause to write.
#[derive(Clone, Debug, PartialEq)]
pub struct Clause {
    pub subject: Np,
    pub vp: Vp,
    pub tense: Tense,
    pub mood: Mood,
    pub modal: Option<String>,
    /// An adverb before the main verb ("would you RATHER do").
    pub pre_adverb: Option<String>,
    pub negative: bool,
    /// Ends with "!" rather than "." (questions always end with "?").
    pub exclaim: bool,
    /// Pronoun + be contracted: "You're".
    pub contract: bool,
    /// The person addressed, after a comma at the end.
    pub vocative: Option<String>,
}

impl Clause {
    pub fn new(subject: Np, vp: Vp) -> Clause {
        Clause {
            subject,
            vp,
            tense: Tense::Present,
            mood: Mood::Statement,
            modal: None,
            pre_adverb: None,
            negative: false,
            exclaim: false,
            contract: false,
            vocative: None,
        }
    }
    pub fn past(mut self) -> Clause {
        self.tense = Tense::Past;
        self
    }
    pub fn yes_no(mut self) -> Clause {
        self.mood = Mood::YesNo;
        self
    }
    pub fn wh(mut self, word: &str) -> Clause {
        self.mood = Mood::Wh { word: word.into(), subject: false };
        self
    }
    pub fn wh_subject(mut self, word: &str) -> Clause {
        self.mood = Mood::Wh { word: word.into(), subject: true };
        self
    }
    pub fn imperative(mut self) -> Clause {
        self.mood = Mood::Imperative;
        self
    }
    pub fn modal(mut self, m: &str) -> Clause {
        self.modal = Some(m.into());
        self
    }
    pub fn pre_adverb(mut self, a: &str) -> Clause {
        self.pre_adverb = Some(a.into());
        self
    }
    pub fn negative(mut self) -> Clause {
        self.negative = true;
        self
    }
    pub fn exclaim(mut self) -> Clause {
        self.exclaim = true;
        self
    }
    pub fn contract(mut self) -> Clause {
        self.contract = true;
        self
    }
    pub fn vocative(mut self, name: &str) -> Clause {
        self.vocative = Some(name.into());
        self
    }
}

/// Fixed expressions English uses whole, which no clause rule produces.
#[derive(Clone, Debug, PartialEq)]
pub enum Formula {
    Hello,
    Goodbye,
    /// "Nice to meet you", with the person addressed.
    NiceToMeetYou(Option<String>),
}

#[derive(Clone, Debug, PartialEq)]
pub enum Part {
    Formula(Formula),
    Clause(Clause),
}

/// The form of "be" for a subject.
fn be(subject: &Np, tense: Tense) -> &'static str {
    match (tense, subject.agreement()) {
        (Tense::Present, (1, false)) => "am",
        (Tense::Present, (3, false)) => "is",
        (Tense::Present, _) => "are",
        (Tense::Past, (1 | 3, false)) => "was",
        (Tense::Past, _) => "were",
    }
}

/// A finite form of `verb` agreeing with `subject`.
fn finite(verb: &str, subject: &Np, tense: Tense) -> String {
    if verb == "be" {
        return be(subject, tense).into();
    }
    match (tense, subject.agreement()) {
        (Tense::Past, _) => inflect(verb, VerbForm::Past),
        (Tense::Present, (3, false)) => inflect(verb, VerbForm::Sg3),
        _ => inflect(verb, VerbForm::Base),
    }
}

fn capitalize(s: &str) -> String {
    let mut c = s.chars();
    c.next().map_or_else(String::new, |f| f.to_uppercase().chain(c).collect())
}

/// One clause as a sentence.
pub fn clause(c: &Clause) -> String {
    let subj = c.subject.subject();
    let main = &c.vp.verb;
    let is_be = main == "be";
    let rest = c.vp.rest();
    let pre: Vec<String> = c.pre_adverb.iter().cloned().collect();
    let mut words: Vec<String> = Vec::new();
    // The operator: a modal, "be" itself, or do-support where English needs
    // one (questions and negatives of an ordinary verb).
    let question = matches!(&c.mood, Mood::YesNo | Mood::Wh { subject: false, .. });
    let needs_operator = c.modal.is_some() || is_be || question || c.negative;
    let (operator, verb) = if let Some(m) = &c.modal {
        (Some(m.clone()), Some(main.clone()))
    } else if is_be {
        (Some(finite("be", &c.subject, c.tense)), None)
    } else if needs_operator {
        (Some(finite("do", &c.subject, c.tense)), Some(main.clone()))
    } else {
        (None, Some(finite(main, &c.subject, c.tense)))
    };
    let not = c.negative.then(|| "not".to_owned());
    match &c.mood {
        Mood::Imperative => {
            words.push(main.clone());
            words.extend(rest);
        }
        Mood::Wh { word, subject: true } => {
            // The wh-word is the subject: third singular, no inversion.
            let it = Np::It;
            words.push(word.clone());
            match (&c.modal, is_be) {
                (Some(m), _) => words.extend([m.clone(), main.clone()]),
                (None, true) => words.push(be(&it, c.tense).into()),
                (None, false) => words.push(finite(main, &it, c.tense)),
            }
            words.extend(rest);
        }
        Mood::YesNo | Mood::Wh { .. } => {
            if let Mood::Wh { word, .. } = &c.mood {
                words.push(word.clone());
            }
            words.extend(operator);
            words.extend(not);
            words.push(subj);
            words.extend(pre);
            words.extend(verb);
            words.extend(rest);
        }
        Mood::Statement => {
            if c.contract && is_be && !c.negative && c.modal.is_none() {
                let op = operator.unwrap_or_default();
                let short = match op.as_str() {
                    "am" => "'m",
                    "is" => "'s",
                    "are" => "'re",
                    _ => "",
                };
                words.push(if short.is_empty() { format!("{subj} {op}") } else { format!("{subj}{short}") });
            } else {
                words.push(subj);
                words.extend(operator);
                words.extend(not);
            }
            words.extend(pre);
            words.extend(verb);
            words.extend(rest);
        }
    }
    let mut s = capitalize(&words.join(" "));
    if let Some(v) = &c.vocative {
        s.push_str(", ");
        s.push_str(v);
    }
    let end = match (&c.mood, c.exclaim) {
        (Mood::YesNo | Mood::Wh { .. }, _) => '?',
        (_, true) => '!',
        _ => '.',
    };
    s.push(end);
    s
}

fn formula(f: &Formula) -> String {
    match f {
        Formula::Hello => "Hello!".into(),
        Formula::Goodbye => "Goodbye!".into(),
        Formula::NiceToMeetYou(None) => "Nice to meet you.".into(),
        Formula::NiceToMeetYou(Some(n)) => format!("Nice to meet you, {n}."),
    }
}

/// The parts as text, sentence after sentence. Unchecked: see [`say`].
pub fn write(parts: &[Part]) -> String {
    parts
        .iter()
        .map(|p| match p {
            Part::Formula(f) => formula(f),
            Part::Clause(c) => clause(c),
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// Write the parts and judge each sentence; None if the engine rejects any.
pub fn say(validator: &Validator, parts: &[Part]) -> Option<String> {
    let text = write(parts);
    let sentences = crate::utils::split_sentences(&text);
    (!sentences.is_empty()
        && sentences.iter().all(|s| matches!(validator.validate(s.trim()).result, ValidationResult::Valid)))
    .then_some(text)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn name(n: &str) -> Np {
        Np::Name(n.into())
    }
    fn thing(t: &str) -> Np {
        Np::Thing(t.into())
    }

    #[test]
    fn verbs_agree_and_inflect_from_the_tables() {
        assert_eq!(clause(&Clause::new(name("Ada"), Vp::new("like").object(thing("rowing")))), "Ada likes rowing.");
        assert_eq!(clause(&Clause::new(Np::They, Vp::new("go")).past()), "They went.");
        assert_eq!(clause(&Clause::new(Np::She, Vp::new("watch").object(Np::They))), "She watches them.");
        assert_eq!(clause(&Clause::new(Np::I, Vp::new("study").object(thing("trees"))).past()), "I studied trees.");
        assert_eq!(clause(&Clause::new(Np::I, Vp::new("be").complement("tired"))), "I am tired.");
        assert_eq!(clause(&Clause::new(Np::You, Vp::new("be").complement("welcome")).contract().exclaim()), "You're welcome!");
        assert_eq!(clause(&Clause::new(Np::He, Vp::new("like").object(thing("tea"))).negative()), "He does not like tea.");
    }

    #[test]
    fn questions_invert_and_take_do_support() {
        let c = Clause::new(Np::You, Vp::new("like").pp("about", Some(thing("rowing")))).wh("what").vocative("Ada");
        assert_eq!(clause(&c), "What do you like about rowing, Ada?");
        let c = Clause::new(Np::You.and(name("Ada")), Vp::new("enjoy").object(thing("rowing"))).past().yes_no();
        assert_eq!(clause(&c), "Did you and Ada enjoy rowing?");
        assert_eq!(clause(&Clause::new(thing("rowing"), Vp::new("go")).past().wh("how")), "How did rowing go?");
        assert_eq!(clause(&Clause::new(Np::It, Vp::new("happen")).past().wh_subject("what")), "What happened?");
        let c = Clause::new(Np::You, Vp::new("be").complement("excited").pp("about", None)).wh("what");
        assert_eq!(clause(&c), "What are you excited about?");
        let c = Clause::new(Np::You, Vp::new("like").then(Infinitive::To, Vp::new("take").object(thing("a break")))).modal("would").yes_no();
        assert_eq!(clause(&c), "Would you like to take a break?");
        let c = Clause::new(Np::You, Vp::new("do")).modal("would").pre_adverb("rather").wh("what");
        assert_eq!(clause(&c), "What would you rather do?");
        let want = Vp::new("want").then(Infinitive::To, Vp::new("try").object(thing("rowing")));
        let c = Clause::new(Np::It, Vp::new("make").object(Np::You).then(Infinitive::Bare, want)).past().wh_subject("what");
        assert_eq!(clause(&c), "What made you want to try rowing?");
        let c = Clause::new(Np::You, Vp::new("see").object(Np::You).adverb("soon")).imperative();
        assert_eq!(clause(&c), "See you soon.");
        assert_eq!(clause(&Clause::new(Np::I.and(name("Ada")), Vp::new("like").object(thing("tea")))), "Ada and I like tea.");
    }

    #[test]
    fn the_engine_refuses_what_it_would_reject() {
        let mut lex = crate::Lexicon::new();
        lex.load_all();
        crate::init_patterns(&mut lex);
        let v = Validator::new(&lex);
        let good = [Part::Formula(Formula::Hello), Part::Clause(Clause::new(Np::You, Vp::new("be").complement("how")).wh("how"))];
        // "How are you how?" is not English; the checker says so.
        assert!(say(&v, &good).is_none());
        let good = [Part::Formula(Formula::Hello), Part::Clause(Clause::new(Np::You, Vp::new("be")).wh("how"))];
        assert_eq!(say(&v, &good).as_deref(), Some("Hello! How are you?"));
    }
}
