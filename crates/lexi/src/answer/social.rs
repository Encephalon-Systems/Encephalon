//! Lexi decides the dialogue act and owns all state. The language model
//! (Sermo: `speaker.rs`, `sermo_reply.rs`) receives only the
//! turn and what Lexi last said. Reject changes to participants, polarity or
//! question.

use lexicon_grammaticae::Validator;

pub(super) fn activity(word: &str) -> bool {
    include_str!("../../../../experiments/sermo/activities.txt")
        .split_whitespace()
        .any(|w| w == word)
}

/// The replies that mean the rules found nothing to SAY: the grammar-only
/// acknowledgements, and the neutral "tell me more" a first-person remark gets
/// when no reflection fits ("I tried rowing today").
fn is_silence(reply: &str) -> bool {
    super::is_last_resort(reply) || reply == "Tell me more about that."
}

/// Overriding a stock reply rewords the turn; it must not change what KIND
/// of turn it is. A farewell is answered only by a farewell ("Bye for now."
/// once became "What did you see?"), and a greeting, welcome or goodbye never
/// stands in for anything else.
pub(super) fn keeps_the_move(stock: &str, plan: &super::speech::Plan) -> bool {
    use super::speech::Plan;
    if super::conversation::is_farewell(stock) {
        return matches!(plan, Plan::Farewell);
    }
    // An introduction is a greeting too: "Beth." answering "Do you mean
    // Alice or Beth?" became "Nice to meet you, Beth. How are you?" — Lingua
    // sees the turn alone, not the question it answers.
    !matches!(
        plan,
        Plan::Farewell | Plan::Welcome | Plan::GreetAndAskHow | Plan::MeetAndAskHow { .. } | Plan::MeetAndAskPractice { .. }
    )
}

/// A question about a FEELING must be about the one the user named: "I feel
/// sad today." was answered "What are you happy about?". The feeling, or a
/// thesaurus synonym of it, has to be a word of the input.
pub(super) fn names_the_feeling(input: &str, plan: &super::speech::Plan) -> bool {
    let super::speech::Plan::AskFeelingAbout { feeling } = plan else { return true };
    let lower = input.to_lowercase();
    let words: Vec<&str> = lower.split(|c: char| !c.is_alphabetic()).filter(|w| !w.is_empty()).collect();
    let mut accepted = lexicon_grammaticae::lexicon::thesaurus::synonyms(feeling);
    accepted.push(feeling.clone());
    words.iter().any(|w| accepted.iter().any(|a| a == w))
}

/// STOCK replies: the rules did reply, but from a template rather than from
/// anything they worked out — an echo of what was stored, a reflection frame,
/// a farewell, a goal dialogue's opening question. These Lingua may override,
/// so Lexi sounds less mechanical (the user's decision, 2026-12-19). Answers,
/// readings, arithmetic, and every admission of not knowing stay the rules'.
/// The fact behind an echo is stored whichever reply is said.
///
/// NOT the event echo ("Got it. Beth put the ball in the box."): it says how
/// the rules READ the event — who "she" was, what "it" was — and confirms the
/// answer to a clarification, which Lingua cannot see.
fn is_stock(reply: &str) -> bool {
    reply == "I follow, though some words are unfamiliar."
        || reply.starts_with("Noted: ")
        || super::conversation::is_template_reflection(reply)
        || super::conversation::is_farewell(reply)
}

/// THE HYBRID SEAM. The rules answer first; only when they had nothing to
/// say, or only a STOCK reply (`is_stock`) or a goal dialogue's opening
/// question (`goal_opener`; the caller then drops the goal), does Sermo
/// speak (`sermo_reply::propose`): it picks a plan that the grammar engine
/// writes, or writes a reply that must pass every guard and validate
/// sentence by sentence. It can change the wording of a turn but never what
/// it is about.
///
/// Returns the reply to use and, when Sermo wrote it, the explanation "why?"
/// gives — a model's sentence is never passed off as a rule's.
pub(super) fn phrase(
    input: &str,
    previous: Option<&str>,
    rules: String,
    validator: &Validator,
    goal_opener: bool,
) -> (String, Option<String>) {
    let silent = is_silence(&rules);
    if !silent && !goal_opener && !is_stock(&rules) {
        return (rules, None);
    }
    {
        let lead = if silent {
            "My rules had nothing to say to that".to_string()
        } else {
            format!("My rules had only a stock reply (“{rules}”)")
        };
        let stock = (!silent).then_some(rules.as_str());
        return match super::sermo_reply::propose(input, previous, stock, !goal_opener, validator) {
            Some(spoken) => {
                let why = match &spoken.plan {
                    Some(plan) => format!(
                        "{lead}, so Sermo, my language model, chose the reply: to {}. I checked that it keeps your \
                         names, activities and yes-or-no. My grammar engine wrote the sentence and accepted every \
                         part of it; my fallback was “{rules}”",
                        plan.describe()
                    ),
                    None => format!(
                        "{lead}, so Sermo, my language model, wrote the reply itself. My grammar engine accepted \
                         every sentence of it, and I checked that it uses no name, number or unfamiliar word you \
                         didn't, claims no life of my own, and names no feeling you didn't; my fallback was “{rules}”"
                    ),
                };
                (spoken.text, Some(why))
            }
            None => (rules, None),
        };
    }
}

/// Sermo's reply to a turn as Lexi would speak it, with no rules in front
/// (examples/evaluate_sermo.rs).
pub(super) fn model_alone(input: &str, previous: Option<&str>, validator: &Validator) -> Option<String> {
    super::sermo_reply::propose(input, previous, None, true, validator).map(|s| s.text)
}

#[cfg(test)]
fn grammatical(validator: &Validator, reply: &str) -> bool {
    let sentences = lexicon_grammaticae::utils::split_sentences(reply);
    !sentences.is_empty()
        && sentences.iter().all(|s| {
            matches!(validator.validate(s.trim()).result, lexicon_grammaticae::validator::ValidationResult::Valid)
        })
}

pub(super) fn interest(item: &str, name: Option<&str>) -> String {
    use super::speech::{write, Plan};
    let plain = Plan::AskAbout { verb: "like".into(), activity: item.into(), name: None };
    if !activity(item) {
        return write(&plain);
    }
    // The language model chooses the verb; the engine writes the question.
    if let Some(verb) = super::speaker::interest_verb(item, name) {
        return write(&Plan::AskAbout { verb: verb.into(), activity: item.into(), name: name.map(str::to_owned) });
    }
    write(&plain)
}

pub(super) fn alternative(item: &str) -> String {
    if activity(item) {
        if let Some(plan) = super::speaker::alternative_question(item).and_then(super::speech::plan_of) {
            return super::speech::write(&plan);
        }
    }
    use lexicon_grammaticae::speak::{write, Clause, Np, Part, Vp};
    let prefer = Vp::new("prefer").pp("instead of", Some(Np::Thing(item.into())));
    write(&[Part::Clause(Clause::new(Np::You, prefer).modal("would").wh("what"))])
}

fn name(s: &str) -> bool {
    s.starts_with(char::is_uppercase)
        && s.len() <= 40
        && s.chars().all(char::is_alphabetic)
        && !matches!(s, "We" | "He" | "She" | "It" | "They" | "You" | "I")
}

pub(super) fn outing(raw: &str) -> Option<(String, String)> {
    let text = raw.trim_end_matches(['.', '!']);
    let (verb, person) = text
        .strip_prefix("I went out ")
        .or_else(|| text.strip_prefix("I went "))
        .or_else(|| text.strip_prefix("I tried "))
        .and_then(|s| s.split_once(" with "))
        .or_else(|| text.split_once(" and I went out ").or_else(|| text.split_once(" and I went ")).or_else(|| text.split_once(" and I tried ")).map(|(p, v)| (v, p)))?;
    if !name(person) || !activity(verb) {
        return None;
    }
    Some((person.into(), verb.into()))
}

pub(super) fn outing_question(person: &str, verb: &str) -> String {
    use lexicon_grammaticae::speak::{write, Clause, Np, Part, Vp};
    let fallback = || {
        let how = Vp::new("be").pp("with", Some(Np::Name(person.into())));
        write(&[Part::Clause(Clause::new(Np::Thing(verb.into()), how).past().wh("how"))])
    };
    if !(name(person) && activity(verb)) {
        return fallback();
    }
    // The language model chooses the verb, or the reply; the engine writes
    // the question.
    if let Some(word) = super::speaker::shared_activity_verb(person, verb) {
        let plan = super::speech::Plan::AskShared { verb: word.into(), name: person.into(), activity: verb.into() };
        return super::speech::write(&plan);
    }
    fallback()
}

/// Bind the question to explicit facts. Never infer an activity from recency
/// alone.
#[derive(Debug, PartialEq)]
pub(super) enum Reading<'a> {
    Unique(&'a str, String, &'a str),
    Ambiguous,
}

pub(super) fn reading_slots(raw: &str) -> Option<Reading<'_>> {
    let (setup, question) = raw.rsplit_once(". ")?;
    let q = super::normalize(question);
    let q = [
        "could you tell me ",
        "can you tell me ",
        "do you know ",
        "please tell me ",
    ]
    .iter()
    .find_map(|prefix| q.strip_prefix(prefix))
    .unwrap_or(&q);
    let mut selected = None;
    for fact in setup.split(". ") {
        let (person, item) = fact.split_once(" likes ").or_else(|| {
            let (item, owner) = fact.split_once(" is ")?;
            Some((
                owner
                    .strip_suffix("'s favorite sport")
                    .or_else(|| owner.strip_suffix("'s favourite sport"))?,
                item,
            ))
        })?;
        let item = item.to_lowercase();
        if !name(person) || !activity(&item) {
            return None;
        }
        let who = person.to_lowercase();
        if q == "who likes it"
            || q == format!("who likes {item}")
            || q == format!("what does {who} like")
            || q == format!("what {who} likes")
            || q == format!("which activity does {who} like")
        {
            selected = Some(match selected {
                None => Reading::Unique(person, item, fact),
                Some(Reading::Unique(p, ref a, _)) if p == person && a == &item => {
                    Reading::Unique(person, item, fact)
                }
                _ => Reading::Ambiguous,
            });
        }
    }
    selected
}

pub(super) fn reading(raw: &str) -> Option<(String, String)> {
    let Reading::Unique(person, item, fact) = reading_slots(raw)? else {
        return Some((
            "More than one statement fits. Which person or activity do you mean?".into(),
            "I found multiple matching statements in the passage.".into(),
        ));
    };
    // The answer alone; the passage's words are the evidence ("why?").
    Some((format!("{person} likes {item}."), format!("The passage says “{fact}.”")))
}

#[cfg(test)]
mod tests {
    use super::grammatical;
    use lexicon_grammaticae::{init_patterns, Lexicon, Validator};

    /// The check on a model's reply: every sentence must validate. Both
    /// directions, so a gate that always said yes (or no) fails.
    #[test]
    fn model_replies_are_judged_sentence_by_sentence() {
        let mut lex = Lexicon::new();
        lex.load_all();
        init_patterns(&mut lex);
        let v = Validator::new(&lex);
        assert!(grammatical(&v, "Nice to meet you, Ada. How often do you practice rowing?"));
        assert!(grammatical(&v, "Did you and Ada enjoy rowing?"));
        // One bad sentence sinks the reply, wherever it sits.
        assert!(!grammatical(&v, "Nice to meet you, Ada. How often does you practice rowing?"));
        assert!(!grammatical(&v, "Did you and Ada enjoyed rowing?"));
        assert!(!grammatical(&v, ""));
    }
}
