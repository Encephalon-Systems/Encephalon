// answer/context.rs - conversational memory across turns.
//
// The rest of `answer` is a pure function of the current input, which makes
// every follow-up turn fail: after "what is a volcano", the natural next things
// to say are "tell me more about it", "and a mountain?", "an antonym" — and a
// stateless engine answers all three with "Noted — a valid statement."
//
// This module holds the small amount of state that fixes that, and resolves a
// context-dependent turn by REWRITING it into the self-contained query the
// existing pipeline already knows how to answer. Rewriting rather than adding a
// parallel answer path means every KB (dictionary, science, thesaurus) gets
// follow-up support at once, and there is exactly one place where an answer is
// produced.
//
// Deliberately narrow: a rewrite only happens when the turn cannot stand on its
// own AND the context supplies the missing piece. Anything self-contained is
// passed through untouched, so adding context can never change how a complete
// sentence is handled.

use super::dictionary::Relation;
use super::text;

/// What the conversation is currently "about". Cheap to clone; a REPL keeps one
/// of these for the session.
#[derive(Debug, Clone, Default)]
pub struct Context {
    /// The last subject successfully looked up ("volcano", "happy", "helium").
    topic: Option<String>,
    /// The last thesaurus relation asked for, so a bare "an antonym" can follow
    /// "a synonym for happy".
    relation: Option<Relation>,
}

/// Pronouns and pro-forms that can stand in for the current topic.
const PRO_FORMS: &[&str] = &["it", "its", "that", "this", "they", "them", "those", "these", "one"];

/// Turns asking for more of the same, with no new content of their own.
const ELABORATIONS: &[&str] = &[
    "tell me more", "more", "go on", "continue", "anything else",
    "what else", "tell me more about it", "say more",
];

impl Context {
    pub fn new() -> Self {
        Self::default()
    }

    /// The current topic, if any.
    pub fn topic(&self) -> Option<&str> {
        self.topic.as_deref()
    }

    /// Record the subject of a successful answer.
    pub fn set_topic(&mut self, topic: impl Into<String>) {
        let t = topic.into();
        if !t.is_empty() {
            self.topic = Some(t);
        }
    }

    pub fn set_relation(&mut self, rel: Relation) {
        self.relation = Some(rel);
    }

    /// Forget everything (a REPL may expose this as ":reset").
    pub fn clear(&mut self) {
        self.topic = None;
        self.relation = None;
    }

    /// Answer a question about the CONVERSATION rather than about the world:
    /// "what are we talking about", "what did I just ask".
    ///
    /// Kept separate from [`resolve`] because the reply is produced here rather
    /// than delegated to a knowledge base — there is nothing to look up. Before
    /// this existed these went to the dictionary, and "what are we talking
    /// about" left the target "we talking about", whose last word is "about", so
    /// Lexi confidently defined the adverb.
    pub fn meta_reply(&self, lower: &str) -> Option<String> {
        if !is_meta_question(lower) {
            return None;
        }
        Some(match self.topic.as_deref() {
            Some(t) => format!("We were talking about \"{t}\"."),
            None => "We haven't settled on a topic yet — ask me about a word, a \
                     number, an element or a particle."
                .to_string(),
        })
    }

    /// Rewrite a context-dependent turn into a self-contained one, or return
    /// None to leave it alone. `lower` must already be normalized (lowercased,
    /// trailing sentence punctuation removed).
    pub fn resolve(&self, lower: &str) -> Option<String> {
        let topic = self.topic.as_deref()?;

        // 1. A bare relation request: "an antonym", "synonyms", "the opposite".
        //    The frame is present but the target is missing, so supply the topic.
        if let Some(rel) = bare_relation(lower) {
            let word = match rel {
                Relation::Synonym => "synonyms",
                Relation::Antonym => "antonyms",
            };
            return Some(format!("{word} for {topic}"));
        }

        // 2. Elaboration: "tell me more", "go on".
        if ELABORATIONS.contains(&lower) {
            return Some(format!("tell me about {topic}"));
        }

        // 3. A query whose TARGET is a pro-form: "tell me more about it",
        //    "what is it", "what does that mean". Substitute the topic.
        if let Some(target) = text::query_target(lower) {
            if PRO_FORMS.contains(&target.as_str()) {
                return Some(format!("tell me about {topic}"));
            }
        }

        // 4. A bare continuation naming a NEW subject: "and a cat", "what about
        //    mercury", "how about courage". The topic is not reused as the
        //    subject here — it only licenses reading the fragment as a query at
        //    all, since these are answers-shaped only in context.
        if let Some(rest) = continuation_target(lower) {
            return Some(format!("what is {rest}"));
        }

        None
    }
}

/// A question about the conversation rather than about the world.
fn is_meta_question(lower: &str) -> bool {
    const METAS: &[&str] = &[
        "what are we talking about", "what were we talking about",
        "what did i just ask", "what did i ask", "what was my question",
        "what is the topic", "what's the topic", "what are we discussing",
        "repeat that", "say that again", "what did you just say",
    ];
    METAS.contains(&lower.trim())
}

/// A relation frame with no target attached ("an antonym", "the opposite").
fn bare_relation(lower: &str) -> Option<Relation> {
    let s = lower.trim();
    let syn = [
        "a synonym", "synonym", "synonyms", "another word", "other words",
        "some synonyms", "any synonyms",
    ];
    let ant = [
        "an antonym", "antonym", "antonyms", "the opposite", "opposite",
        "some antonyms", "any antonyms",
    ];
    if syn.contains(&s) {
        return Some(Relation::Synonym);
    }
    if ant.contains(&s) {
        return Some(Relation::Antonym);
    }
    None
}

/// The new subject of a bare continuation ("and a cat" -> "a cat"), or None.
/// Requires something to follow the connective, and rejects anything with a
/// finite-looking clause in it so a real sentence ("and the dog barked") is not
/// mistaken for a fragment.
fn continuation_target(lower: &str) -> Option<String> {
    const LEADS: &[&str] = &["and ", "what about ", "how about ", "or ", "also "];
    let rest = LEADS
        .iter()
        .find_map(|lead| lower.strip_prefix(lead))?
        .trim();
    if rest.is_empty() || rest.split_whitespace().count() > 3 {
        return None;
    }
    text::clean_target(rest)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ctx(topic: &str) -> Context {
        let mut c = Context::new();
        c.set_topic(topic);
        c
    }

    #[test]
    fn empty_context_never_rewrites() {
        // With nothing to refer back to, every turn must pass through untouched.
        let c = Context::new();
        for s in ["an antonym", "tell me more", "and a cat", "what is it"] {
            assert_eq!(c.resolve(s), None, "{s:?} with no topic");
        }
    }

    #[test]
    fn bare_relation_takes_the_current_topic() {
        let c = ctx("happy");
        assert_eq!(c.resolve("an antonym").as_deref(), Some("antonyms for happy"));
        assert_eq!(c.resolve("synonyms").as_deref(), Some("synonyms for happy"));
    }

    #[test]
    fn pro_forms_and_elaboration_resolve_to_the_topic() {
        let c = ctx("volcano");
        assert_eq!(c.resolve("tell me more").as_deref(), Some("tell me about volcano"));
        assert_eq!(c.resolve("what is it").as_deref(), Some("tell me about volcano"));
    }

    #[test]
    fn a_continuation_names_a_new_subject() {
        let c = ctx("dog");
        // `clean_target` strips the article, so the rewrite is bare — which is
        // what the definition lookup wants anyway.
        assert_eq!(c.resolve("and a cat").as_deref(), Some("what is cat"));
        assert_eq!(c.resolve("what about courage").as_deref(), Some("what is courage"));
    }

    #[test]
    fn a_question_only_anchors_to_a_topic_it_refers_to() {
        // Regression: after "what is a chicken", asking "do you have the ability
        // to reason?" replied "I don't have that information about chicken".
        // `refers_to_topic` (in mod.rs) gates that; here we pin the context side
        // — an unrelated question must not be rewritten either.
        let c = ctx("chicken");
        assert_eq!(c.resolve("do you have the ability to reason"), None);
        assert_eq!(c.resolve("who won the world cup"), None);
    }

    #[test]
    fn meta_questions_report_the_topic() {
        let c = ctx("volcano");
        assert_eq!(
            c.meta_reply("what are we talking about").as_deref(),
            Some("We were talking about \"volcano\"."),
        );
        // With no topic yet it must still answer, not look anything up: this
        // used to reach the dictionary, where the target "we talking about"
        // resolved to its last word and Lexi defined the adverb "about".
        assert!(Context::new()
            .meta_reply("what are we talking about")
            .is_some_and(|r| r.contains("haven't settled")));
        // Not a meta question.
        assert_eq!(c.meta_reply("what is a dog"), None);
    }

    #[test]
    fn self_contained_turns_are_left_alone() {
        // The whole design rests on this: context must not change how a complete
        // sentence or an explicit query is handled.
        let c = ctx("dog");
        for s in [
            "what is a volcano",
            "the cat sat on the mat",
            "hello",
            "i am happy",
            "and the dog barked at the mailman today",
        ] {
            assert_eq!(c.resolve(s), None, "{s:?} should pass through");
        }
    }
}
