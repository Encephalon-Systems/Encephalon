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

/// "Do you remember me?" and its kin: questions about what memory holds of
/// the USER, answered by `Context::about_user` and never by a reader.
const REMEMBER_ME: &[&str] = &[
    "do you remember me",
    "do you know me",
    "do you remember who i am",
    "remember me",
];
use super::text;

/// What the conversation is currently "about". Cheap to clone; a REPL keeps one
/// of these for the session.
#[derive(Debug, Clone, Default)]
pub struct Context {
    // One disposable thread. The outer context and its pending prompts stay untouched.
    pub(super) detour: Option<Box<Context>>,
    pub(super) side_topics: std::collections::BTreeMap<String, Box<Context>>,
    pub(super) active_side: Option<String>,
    pub(super) lesson: lexicon_disciplina::Session,
    residence: Option<String>,
    /// The person the last learned statement was about, as typed ("Sofia",
    /// or "my neighbour"), so "She loves drawing horses." can be filed
    /// about them.
    pub(super) last_person: Option<String>,
    pub(super) recent_subjects: std::collections::BTreeMap<&'static str, String>,
    pub(super) plans: lexicon_dialogos::Plans,
    pub(super) people: lexicon_dialogos::People,
    pub(super) recent_plan: Option<String>,
    premises: String,
    exercise: super::conditions::Exercise,
    map: lexicon_cosmos::navigation::Map,
    pub(super) story: Option<Box<super::story::Story>>,
    pub(super) passage: Option<super::reading::Passage>,
    /// The last statement turn no reader claimed as a passage, kept so a
    /// question can ask about what was just said ("Carlos gave Mia a book
    /// because she liked to read." — "Who liked to read?"). One sentence is
    /// never a passage, but it is still something the user said.
    said: Option<String>,
    pub(super) agenda: lexicon_chronos::Agenda,
    pub(super) review: Option<[crate::memory::Fact; 2]>,
    pub(super) paused_learning: Option<super::learning::Clarification>,
    pub(super) paused_plan: bool,
    pub(super) choose_plan: bool,
    pub(super) learning: Option<super::learning::Clarification>,
    pub(super) check_in: Option<String>,
    scenario: Option<super::scenarios::DropScenario>,
    support: Option<Support>,
    pub(super) checkpoint: Checkpoint,
    pub(super) events: super::events::Events,

    /// The last subject successfully looked up ("volcano", "happy", "helium").
    pub(super) topics: lexicon_dialogos::Topics,
    /// The last thesaurus relation asked for, so a bare "an antonym" can follow
    /// "a synonym for happy".
    relation: Option<Relation>,
    // Session only. Never persist the transcript in long-term memory.
    last_question: Option<String>,
    pub(super) last_reply: Option<String>,
    /// Every reply Lexi gave, the last one: Sermo's context for the next
    /// turn. (`last_reply` is only what follow-ups may refer back to.)
    pub(super) lexi_said: Option<String>,
    pub(super) explanation: Option<String>,
    pub(super) confidence: Option<lexicon_logos::evidence::Basis>,
    exposure: Option<super::exposure::Scenario>,
    pub(super) previous: Vec<String>,
    /// Questions nothing could answer, this conversation (`dont_know`).
    pub(super) misses: usize,
    related_index: usize,
    choice: Option<super::clarify::Choice>,
}

#[derive(Clone, Debug, PartialEq)]
enum Support { Choosing, Listening }

/// Pronouns and pro-forms that can stand in for the current topic.
const PRO_FORMS: &[&str] = &[
    "it", "its", "that", "this", "they", "them", "those", "these", "one",
];

/// Turns asking for more of the same, with no new content of their own.
const ELABORATIONS: &[&str] = &[
    "tell me more",
    "more",
    "go on",
    "continue",
    "anything else",
    "what else",
    "tell me more about it",
    "say more",
];

/// Only structured conversational state crosses a restart. Passages, raw turns,
/// explanations and live pronoun bindings remain in Context.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub(crate) struct Checkpoint {
    goal: Option<super::goals::Dialogue>,
    pub(super) small_talk: super::conversation::SmallTalk,
    event: Option<super::events::Bookmark>,
}

impl Checkpoint {
    pub(crate) fn valid(&self, events: usize) -> bool {
        self.small_talk.valid() && self.event.is_none_or(|bookmark| bookmark.index < events)
    }
}

impl Context {
    pub(super) fn restore(&mut self, memory: &crate::memory::LongTermMemory) {
        self.events.sync(&memory.episodes);
        if self.agenda != memory.agenda {
            self.agenda = memory.agenda.clone();
            self.check_in = None;
        }
        if self.checkpoint != memory.checkpoint {
            self.checkpoint = memory.checkpoint.clone();
        }
    }

    pub(super) fn snapshot(&self) -> crate::memory::Thread {
        crate::memory::Thread {
            records: self.events.records.clone(),
            checkpoint: self.checkpoint.clone(),
            agenda: self.agenda.clone(),
            passage: self.passage.as_ref().map(|p| p.source.clone()),
            pending_handoff: self.passage.as_ref().and_then(|p| p.pending_handoff()).map(str::to_owned),
            topic: self.topic().map(String::from),
        }
    }

    pub(super) fn from_snapshot(t: &crate::memory::Thread, v: &super::Validator) -> Self {
        let mut ctx = Self::new();
        ctx.events.sync(&t.records);
        ctx.checkpoint = t.checkpoint.clone();
        ctx.agenda = t.agenda.clone();
        if let Some(b) = ctx.checkpoint.event {
            ctx.events.resume(b);
        }
        if let Some(topic) = &t.topic {
            ctx.set_topic(topic);
        }
        ctx.passage = t
            .passage
            .as_deref()
            .and_then(|s| super::reading::Passage::parse(s, v));
        if let (Some(p), Some(q)) = (&mut ctx.passage, &t.pending_handoff) {
            ctx.last_reply = p.restore_handoff(q);
        }
        ctx
    }

    fn resume(&mut self) -> Option<String> {
        if let Some(goal) = &self.checkpoint.goal {
            return Some(goal.question());
        }
        if let Some(bookmark) = self.checkpoint.event {
            return self.events.resume(bookmark);
        }
        self.checkpoint.small_talk.resume().or_else(|| {
            super::calendar::respond(
                &mut self.agenda,
                &mut None,
                lexicon_chronos::today(),
                ":plans",
                ":plans",
            )
            .filter(|_| !self.agenda.plans().is_empty())
        })
    }

    pub(super) fn document_choice(&mut self, v: &super::Validator, q: &str) -> Option<(String,String)> {
        self.passage.as_mut().filter(|p| p.is_document())?.answer(v, q, q)
    }

    /// Keep presentation separate from the verbatim selected option.
    pub fn reading_qualifier(&self, input:&str) -> Option<&'static str> {
        if self.last_question.as_deref() != Some(input) || !input.contains(" (A) ") {
            return None;
        }
        self.confidence?.qualifier()
    }

    pub(super) fn multiple_choice(&mut self, raw: &str, v: &super::Validator, mind: &super::Mind) -> Option<String> {
        if self.story.is_some() { return None; }
        let (reply, reason) = super::options::solve(self, raw, v, mind)?;
        self.explanation = Some(reason);
        self.last_question = Some(raw.to_string());
        self.last_reply = Some(reply.clone());
        Some(reply)
    }

    // Keep a word problem available for follow-up questions only in this session.
    fn read_problem(&mut self, validator: &super::Validator, input: &str) -> Option<String> {
        let (setup, question) = match input.rsplit_once(". ") {
            Some(pair) => pair,
            None if self.passage.is_none() => (self.said.as_deref()?.trim_end_matches('.'), input),
            None => return None,
        };
        let q = super::normalize(question);
        if !super::reading::count_question(setup, &q) {
            return None;
        }
        let problem = format!("{}. {q}", super::normalize(setup));
        if let Some(mut passage) =
            super::reading::Passage::parse(setup, validator).filter(|p| p.is_sale())
        {
            let (answer, why) = passage.answer(validator, question, &q)?;
            self.passage = Some(passage);
            self.explanation = Some(why);
            return Some(answer);
        }
        let (answer, evidence) = super::reading::sharing::answer(setup, &q)
            .or_else(|| super::reading::grouped_count(validator, &problem))
            .or_else(|| super::reading::read_prose(setup, validator, &q))
            .unwrap_or_else(|| (
                if input.contains(". ") {
                    "The passage doesn't say enough to decide.".into()
                } else {
                    "Our conversation doesn't say enough to decide.".into()
                },
                "I couldn't establish the requested count from those statements.".into(),
            ));
        self.premises.clear();
        self.passage = None;
        self.said = Some(setup.to_owned());
        self.explanation = Some(evidence);
        self.events.end_focus();
        self.checkpoint.small_talk.end_follow_up();
        Some(answer)
    }

    /// The current hypothetical conversation is excluded from saved memory.
    pub fn in_story(&self) -> bool {
        self.story.is_some()
    }

    pub fn new() -> Self {
        Self::default()
    }

    /// Is `reply` the question a pending goal dialogue is waiting on?
    pub(super) fn asks_goal_question(&self, reply: &str) -> bool {
        self.checkpoint.goal.as_ref().is_some_and(|g| g.question() == reply)
    }

    /// Forget the pending goal dialogue: its question was never asked.
    pub(super) fn drop_goal(&mut self) {
        self.checkpoint.goal = None;
    }

    /// The current topic, if any.
    pub fn topic(&self) -> Option<&str> {
        self.topics.current()
    }

    /// Record the subject of a successful answer.
    pub fn set_topic(&mut self, topic: impl Into<String>) {
        let t = topic.into();
        if !t.is_empty() {
            self.choice = None;
            self.related_index = 0;
            self.topics.mention(t);
            self.relation = None;
        }
    }

    pub fn set_relation(&mut self, rel: Relation) {
        self.relation = Some(rel);
    }

    /// Forget everything (a REPL may expose this as ":reset").
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub(super) fn ask_meaning(&mut self, word: String, choice: super::clarify::Choice) -> String {
        self.set_topic(word);
        let question = choice.prompt();
        self.choice = Some(choice);
        question
    }

    pub(super) fn pending_prompt(&self) -> Option<String> {
        if let Some(prompt) = self.exposure.as_ref().and_then(|s| s.prompt()) { return Some(prompt.into()); }
        self.events.choices()
            .or_else(|| self.choice.as_ref().map(|c| c.prompt()))
            .or_else(|| self.checkpoint.goal.as_ref().map(|goal| goal.question()))
            .or_else(|| self.checkpoint.small_talk.repeat_prompt())
    }

    pub(super) fn select_meaning(&mut self, label: &str) -> Option<String> {
        self.choice.as_mut()?.answer(label)
    }

    // Keep a volunteered place local to this conversation.
    fn residence_turn(&mut self, input: &str, q: &str) -> Option<String> {
        let query = q.strip_suffix(" now").unwrap_or(q);
        if matches!(query, "where do i live" | "which city do i live in" | "what city do i live in"
            | "which town do i live in" | "what town do i live in" | "where am i living") {
            return Some(self.residence.as_ref().map(|p| format!("You told me you live in {p}."))
                .unwrap_or_else(|| "I don't know where you live.".into()));
        }
        if matches!(q,"forget my city" | "forget where i live" | "forget my location") && !input.contains('?') {
            self.residence = None;
            return Some("I've cleared your location from this conversation.".into());
        }
        let statement = q.strip_prefix("actually, ").or_else(|| q.strip_prefix("correction: ")).unwrap_or(q);
        let place = super::after(statement, &["i live in ", "i now live in ", "i moved to "])?;
        let raw = input.trim().trim_end_matches(['.', '!']);
        // "I live in a small town near the sea." — a DESCRIPTION, not a
        // name, is still where the user lives.
        if (place.starts_with("a ") || place.starts_with("an ")) && place.split_whitespace().count() <= 8 {
            let place = place.trim_end_matches(['.', '!']).to_string();
            self.residence = Some(place.clone());
            return Some(format!("I'll remember that you live in {place} for this conversation."));
        }
        let name = raw.get(raw.len().checked_sub(place.len())?..)?;
        if name.to_lowercase() != place || place.len() > 64 || name.split_whitespace().count() > 4
            || !name.split(' ').all(|part| part.starts_with(char::is_uppercase)
                && part.chars().all(|c| c.is_alphabetic() || c == '-' || c == '\'')) {
            return None;
        }
        self.residence = Some(name.to_owned());
        Some(format!("I'll remember that you live in {name} for this conversation."))
    }

    /// Record one ordinary turn, regardless of which answer route handled it.
    /// Reviewing a turn must not overwrite it.
    pub(super) fn turn(
        &mut self,
        input: &str,
        validator: &super::Validator,
        respond: impl FnOnce(&mut Self, &str) -> String,
    ) -> String {
        let lower = super::normalize(input);
        if let Some((answer, why)) = self.passage.as_mut().and_then(|p| p.clarify_handoff(&lower)) {
            self.explanation = Some(why);
            self.last_reply = Some(answer.clone());
            return answer;
        }
        if let Some((answer, why)) = super::exposure::respond(&mut self.exposure, &lower, input.contains('?')) {
            self.explanation = Some(why);
            self.last_reply = Some(answer.clone());
            return answer;
        }
        if let Some(expr) = lower
            .strip_prefix("what is ")
            .or_else(|| lower.strip_prefix("calculate "))
        {
            if let Some((ratio, base)) = expr.split_once(" of ") {
                let fraction = ratio
                    .strip_suffix('%')
                    .or_else(|| ratio.strip_suffix(" percent"))
                    .map(|n| (n, "100"))
                    .or_else(|| ratio.split_once('/'));
                if let Some((a, b)) = fraction {
                    if let (Some(value), Some(n), Some(d)) = (
                        lexicon_semantica::number(base),
                        lexicon_semantica::number(a),
                        lexicon_semantica::number(b),
                    ) {
                        if let Some(answer) = lexicon_arithmetica::scale(value, n, d) {
                            self.explanation = Some(format!("{value} × {n} / {d} = {answer}."));
                            if ratio.ends_with('%') || ratio.ends_with(" percent") {
                                return format!("{ratio} of {base} = {answer}");
                            }
                            return format!("{answer}.");
                        }
                    }
                }
            }
        }
        if lower.starts_with("continue passage: ") {
            let Some(current) = self.passage.as_ref() else {
                return "Which passage should I continue?".into();
            };
            let extra = input.split_once(':').unwrap().1.trim();
            let joined = format!("{}. {}", current.source.trim_end_matches('.'), extra);
            let Some(next) =
                super::reading::Passage::parse(&joined, validator).filter(|_| !extra.is_empty())
            else {
                return "I couldn't add that paragraph. The original passage is still open.".into();
            };
            self.passage = Some(next);
            self.explanation = None;
            return "I've added that paragraph to the passage.".into();
        }
        let recent_plan = self.recent_plan.take();
        if let Some((answer, evidence)) = self.exercise.respond(input).or_else(|| super::navigation::respond(&mut self.map, input)) {
            self.explanation = Some(evidence);
            self.last_reply = Some(answer.clone());
            if super::is_interrogative(&lower, input) {
                self.last_question = Some(input.to_owned());
            }
            return answer;
        }
        if !super::is_interrogative(&lower, input) {
            self.exercise = Default::default();
        }
        use lexicon_dialogos::Move;
        match lexicon_dialogos::classify(&lower) {
            Move::ListTopics => return self.topics.menu(),
            Move::RepeatOptions => {
                return self
                    .events
                    .choices()
                    .or_else(|| self.choice.as_ref().map(|c| c.prompt()))
                    .unwrap_or_else(|| "There are no choices waiting.".into());
            }
            Move::CancelChoice if self.events.choices().is_some() || self.choice.is_some() => {
                self.events.end_focus();
                self.choice = None;
                self.explanation = None;
                return "Okay, I've cancelled that question.".into();
            }
            Move::Recap(name) => {
                let topic = if matches!(name, "it" | "that") {
                    self.topic()
                } else {
                    self.topics.previous(Some(name))
                };
                if let Some((noun, relation)) =
                    topic.and_then(|n| Some((n.to_owned(), self.topics.relation(n)?)))
                {
                    if let Some(reply) = super::knowledge::revisit(self, &noun, relation) {
                        self.last_reply = Some(reply.clone());
                        return reply;
                    }
                }
            }
            Move::Parallel(name) if self.choice.is_none() && self.events.choices().is_none() => {
                if let Some(relation) = self.topic().and_then(|n| self.topics.relation(n)) {
                    if let Some(reply) = super::knowledge::revisit(self, name, relation) {
                        self.last_reply = Some(reply.clone());
                        self.last_question = Some(input.to_owned());
                        return reply;
                    }
                }
            }
            Move::RepeatPrompt => {
                return self
                    .pending_prompt()
                    .unwrap_or_else(|| "I don't have a question waiting for you.".into());
            }
            Move::Return(name) => {
                let follow = name.and_then(|n| n.split_once(", ")).filter(|(_, q)| {
                    matches!(
                        q.split_whitespace().next(),
                        Some(
                            "what"
                                | "where"
                                | "when"
                                | "how"
                                | "which"
                                | "who"
                                | "why"
                                | "does"
                                | "is"
                        )
                    )
                });
                let name = follow.map(|(n, _)| n).or(name);
                let Some(topic) = self.topics.previous(name).map(str::to_owned) else {
                    return format!("Which earlier topic did you mean? {}", self.topics.menu());
                };
                self.events.refocus(&topic);
                self.passage = None;
                self.said = None;
                self.premises.clear();
                self.explanation = None;
                self.set_topic(&topic);
                if let Some((_, q)) = follow {
                    return self.turn(&format!("{q}?"), validator, respond);
                }
                return format!("Back to {topic}. What would you like to know?");
            }
            Move::Change => {
                self.choice = None;
                self.map = Default::default();
                self.topics.clear();
                self.events.end_focus();
                self.checkpoint.small_talk.end_follow_up();
                self.checkpoint.event = None;
                self.checkpoint.goal = None;
                self.passage = None;
                self.said = None;
                self.premises.clear();
                self.explanation = None;
                return "What would you like to discuss?".into();
            }
            _ => {}
        }
        let mut lower = lower.replace('’', "'");
        if !input.contains('?') {
            if let Some(rest) = lower.strip_prefix("actually, ").or_else(|| lower.strip_prefix("no, ")) {
                if rest.starts_with("my name is ") || rest.starts_with("call me ") {
                    lower = rest.to_owned();
                }
            }
        }
        if matches!(
            lower.as_str(),
            "what was my name again"
                | "what was my name"
                | "what is my name again"
                | "what's my name again"
        ) {
            lower = "what is my name".into();
        }
        let listening = self.support.take();
        if listening.is_some()
            && matches!(
                lower.as_str(),
                "help me" | "help me think" | "advice" | "give me advice" | "a next step"
            )
        {
            return "Let's start with one thing you can change. What's the most pressing problem?"
                .into();
        }
        if (listening.is_some() && matches!(lower.as_str(), "listen" | "just listen"))
            || matches!(
                lower.as_str(),
                "i just need to vent"
                    | "i just want to vent"
                    | "please just listen"
                    | "i just need someone to listen"
            )
        {
            self.support = Some(Support::Listening);
            return "I'm listening. What's been happening?".into();
        }
        if !input.contains('?') {
            if let Some(feeling) = super::after(&lower, &["i feel ", "i'm feeling ", "i'm "]) {
                if matches!(
                    feeling.split_whitespace().next(),
                    Some("frustrated" | "disappointed" | "overwhelmed" | "discouraged" | "lonely")
                ) {
                    return if listening == Some(Support::Listening) {
                        "That sounds hard. What part has been weighing on you most?".into()
                    } else {
                        self.support = Some(Support::Choosing);
                        "That sounds hard. Would you like me to listen or help you think through a next step?".into()
                    };
                }
            }
        }
        if let Some((reply, reason)) = super::scenarios::respond(&mut self.scenario, &lower) {
            self.explanation = Some(reason);
            return reply;
        }
        if !matches!(lower.as_str(), "why" | "how do you know" | "why is that") {
            self.scenario = None;
        }
        if let Some(reply) = self.residence_turn(input, &lower) {
            return reply;
        }
        let today = lexicon_chronos::today();
        if recent_plan.is_none() && ["push it back ", "bring it forward "].iter().any(|p| lower.starts_with(p)) {
            return "Which plan do you want to move?".into();
        }
        if let Some(change) = super::calendar::reschedule(&lower, recent_plan.as_deref(), &self.agenda) {
            if input.trim_end().ends_with('?') {
                return "Please name the plan and the change you want.".into();
            }
            lower = change;
        }
        if let Some((reply,why)) = super::calendar::practice_time(&self.agenda, today, &lower) {
            self.explanation = Some(why);
            return reply;
        }
        if let Some(reply) = self.calendar_turn(input, &lower, today) {
            return reply;
        }
        if lower == "clear this conversation" {
            self.clear();
            return "I've cleared this conversation. Saved facts are unchanged.".into();
        }
        match lower.as_str() {
            ":resume" | "resume our conversation" | "where did we leave off" | "what were we talking about last time" | "let's pick up where we left off" => {
                return self.resume().unwrap_or_else(|| "I don't have a conversation to resume yet.".into());
            }
            "hi" | "hello" | "hey" | "hi lexi" | "hello lexi" | "hello, lexi" if self.checkpoint != Checkpoint::default() => {
                return "Hello! We can pick up where we left off or start something new.".into();
            }
            _ => {}
        }
        if let Some(reply) = self.meta_reply(&lower) {
            return reply;
        }
        let reason = self.explanation.take();
        if let Some(reply) = self
            .choice
            .as_mut()
            .and_then(|choice| choice.answer(&lower))
        {
            self.previous.clear();
            self.last_reply = Some(reply.clone());
            return reply;
        }
        let extended = if super::is_interrogative(&lower, input) || input.contains('?') {
            None
        } else {
            super::reading::premises(&mut self.premises, input, validator, false)
        };
        let mut reply = if matches!(
            lower.as_str(),
            "the other one" | "i meant the other one" | "no, i meant the other one"
        ) {
            "Which word would you like me to clarify?".into()
        } else if matches!(
            lower.as_str(),
            "why" | "why is that" | "how do you know" | "explain that"
        ) {
            reason.unwrap_or_else(|| "Which claim would you like me to explain?".into())
        } else if let Some((reply, evidence)) = super::social::reading(input.trim()) {
            self.checkpoint.small_talk.end_follow_up();
            self.explanation = Some(evidence);
            reply
        } else if let Some((answer, evidence)) = self.passage.is_none()
            .then(|| self.events.transferred(validator,&lower)).flatten() {
            self.explanation=Some(evidence);
            answer
        } else if let Some(reply) = self.read_problem(validator, input) {
            reply
        } else if let Some(reply) = super::inference::analyze(validator, &lower) {
            reply
        } else {
            let continuation=self.checkpoint.goal.as_mut().and_then(|g|g.respond(&lower));
            if continuation.as_ref().is_none_or(|(_,finished)|*finished){
                self.checkpoint.goal=None;
            }
            if let Some((reply,_))=continuation {
                reply
            }else if let Some(goal)=super::goals::Dialogue::start(&lower){
                self.passage=None;
                self.events.end_focus();
                self.checkpoint.small_talk.end_follow_up();
                self.set_topic("your plan");
                let question=goal.question();
                self.checkpoint.goal=Some(goal);
                question
            }else if let Some(passage) = extended.or_else(|| super::reading::Passage::parse(input.trim(), validator)) {
                self.checkpoint.small_talk.end_follow_up();
                self.events.end_focus();
                if let Some(topic) = passage.topic() {
                    self.set_topic(topic);
                }
                self.passage = Some(passage);
                "I've read the passage. What would you like to know?".into()
            } else if let Some((reply, evidence)) = self.passage
                .as_mut()
                .and_then(|p| p.answer(validator, input.trim(), &lower))
            {
                self.explanation = Some(evidence);
                reply
            } else if let Some((reply, evidence)) = self
                .said
                .as_deref()
                // A question about the USER is for memory, not the last
                // statement: over "My name is Maya.", "do you know who I am"
                // was read as "who is the subject?" and answered "My name."
                .filter(|_| self.passage.is_none() && super::is_interrogative(&lower, input.trim()) && !REMEMBER_ME.contains(&lower.as_str()))
                // The object tracker knows more than the last statement: with
                // a key in the bag and another in the jar, "Where did she put
                // the key?" is ITS question ("which one?"), not "In the jar."
                .filter(|_| !(lower.starts_with("where ") && self.events.tracks_objects()))
                .and_then(|said| {
                    if let Some(answer) = lexicon_hermeneia::explain_cause(validator.lexicon, said, &lower) {
                        return Some(answer);
                    }
                    // The reader works on folded words: give back the capitals
                    // the statement was typed with ("My best friend amara.").
                    super::reading::read_prose(said, validator, &lower)
                        .map(|(r, e)| (super::with_typed_capitals(&r, said), e))
                })
            {
                self.explanation = Some(evidence);
                reply
            } else {
                // A question that missed need not end a reading session: one
                // unanswerable question used to drop the passage, and every
                // later question about it went unanswered. A statement still
                // ends it.
                if !input.trim_end().ends_with('?') && !super::is_interrogative(&lower, input.trim()) {
                    self.passage = None;
                }
                if let Some((reply, evidence)) = self.events.spatial_question(&lower).or_else(|| self.events.previous_position(&lower)) {
                    self.explanation = Some(evidence);
                    reply
                } else if let Some(reply) = self.events.respond(validator, input.trim(), &lower) {
                    self.checkpoint.small_talk.end_follow_up();
                    if let Some(topic) = self.events.topic() {
                        self.set_topic(topic);
                    }
                    self.explanation = self.events.explanation();
                    reply
                } else if let Some(reply) = self.checkpoint.small_talk.respond(input.trim(), &lower) {
                    self.choice = None;
                    // "I love Paris." echoed "…about paris?" from the lowercased turn.
                    super::with_typed_capitals(&reply, input)
                } else {
                    respond(self, &lower)
                }
            }
        };
        self.checkpoint.event = self.events.bookmark();
        let asked = super::is_interrogative(&lower, input.trim());
        if !asked {
            self.said = self.passage.is_none().then(|| input.trim().to_string());
        }
        self.previous = if asked {
            Vec::new()
        } else {
            super::inference::cues(&lower)
        };
        if lower == "forget that event" {
            self.topics.clear();
            self.last_question = None;
            self.previous.clear();
        } else if let Some(rest) = super::after(
            &lower,
            &["forget everything about ", "forget about ", "forget "],
        ) {
            let subject = super::bare(rest);
            if matches!(subject, "me" | "myself" | "user" | "everything") {
                self.clear();
            } else {
                self.checkpoint.event = None;
                let removed = self.agenda.remove(|t|super::mentions(t,subject.strip_prefix("my ").unwrap_or(subject))) | self.events.forget(subject) | self.checkpoint.small_talk.forget(subject);
                self.choice = None;
                self.explanation = None;
                self.previous.clear();
                self.topics.clear();
                self.relation = None;
                self.last_question = None;
                if removed {
                    reply.push_str(" I cleared related details from this conversation.");
                }
            }
        } else if super::is_interrogative(&lower, input.trim())
            || text::query_target(&lower).is_some()
            || text::thesaurus_query(&lower).is_some()
        {
            self.last_question = Some(input.trim().to_owned());
        }
        self.last_reply = Some(reply.clone());
        reply
    }

    /// The name the user introduced themselves by, as small talk heard it.
    pub(super) fn introduced_name(&self) -> Option<String> {
        self.checkpoint.small_talk.introduction().map(str::to_owned)
    }

    pub(super) fn about_user(
        &self,
        lower: &str,
        memory: &crate::memory::LongTermMemory,
    ) -> Option<String> {
        // "Do you remember me?" asks what MEMORY holds about the user, so it is
        // answered from memory. It used to reach the faculty answer in
        // `conversation::respond` ("No — I don't remember across turns"),
        // which denied knowing someone Lexi had just named.
        // The name is in MEMORY ("My name is Tomás.") or in this
        // conversation ("I'm Tomás.", kept with the conversation so "Clear
        // this conversation." forgets it). "What is my name?" read both;
        // these read only memory and denied an introduction.
        // The LATEST name wins: "My name is …" clears the introduction, so
        // an introduction that is still there came after any stored name.
        // Reading memory first answered "Do you know my name?" with Joey
        // after "My name is Joey." and then "I am Sam.", while "What is my
        // name?" said Sam.
        let name = self.introduced_name().or_else(|| {
            memory.recall_one("user", &crate::memory::Relation::HasName).map(|f| f.object.clone())
        });
        if REMEMBER_ME.contains(&lower) {
            return Some(match name {
                Some(n) => format!("Yes — you're {n}."),
                None => "Not yet — you haven't told me your name. Tell me and I'll remember it.".to_string(),
            });
        }
        if matches!(lower, "do you remember my name" | "do you know my name" | "remember my name") {
            if let Some(n) = name {
                return Some(format!("You're {n}."));
            }
        }
        if !matches!(
            lower,
            "what do you remember about me" | "what do you know about me"
        ) {
            return None;
        }
        let facts: Vec<_> = memory
            .recall("user")
            .iter()
            .take(5)
            .map(|f| super::phrase_fact(f))
            .collect();
        if let Some(preference) = self.checkpoint.small_talk.preference() {
            let prefix = if facts.is_empty() {
                String::new()
            } else {
                format!("I remember that {}. ", facts.join(" and "))
            };
            return Some(prefix + &preference);
        }
        None
    }

    /// Bind explicit teaching to the selected node, never to the pronoun.
    pub(super) fn sense_teaching(&self, lower: &str) -> Option<Result<String, String>> {
        let choice = self.choice.as_ref()?;
        let predicate = lower.strip_prefix("remember that it is ")?;
        Some(match choice.node() {
            Some(node) => Ok(format!("remember that {node} is {predicate}")),
            None => Err(choice.prompt()),
        })
    }

    pub(super) fn sense_follow_up(
        &mut self,
        lower: &str,
        graph: Option<&crate::concepts::ConceptGraph>,
    ) -> Option<String> {
        use super::inference::BASE;
        let choice = self.choice.take()?;
        let reply = choice.follow_up(
            lower,
            ELABORATIONS.contains(&lower),
            graph.unwrap_or_else(|| &BASE),
            self,
        )?;
        self.choice = Some(choice);
        Some(reply)
    }

    /// Keep the proof for one follow-up, without having to parse the printed answer.
    pub(super) fn verdict(&mut self, verdict: crate::reasoning::Verdict) -> String {
        use crate::reasoning::Verdict;
        match &verdict {
            Verdict::Yes(e) => self.set_topic(e.subject.clone()),
            Verdict::No(c) => self.set_topic(c.subject.clone()),
            Verdict::Unknown => {}
        }
        self.sense_verdict(verdict)
    }

    // A selected sense retains the conversational topic (the word).
    pub(super) fn sense_verdict(&mut self, verdict: crate::reasoning::Verdict) -> String {
        use crate::reasoning::Verdict;
        let reply = verdict.explain();
        self.explanation = Some(match verdict {
            Verdict::Yes(e) => e.explain_steps(),
            Verdict::No(c) => {
                format!("Because {}.", c.reason)
            }
            Verdict::Unknown => "I don't have enough evidence to confirm or rule that out.".into(),
        });
        reply
    }

    /// Walk dictionary links without moving the focus away from the original word.
    pub(super) fn elaborate(
        &mut self,
        lex: &lexicon_grammaticae::Lexicon,
        lower: &str,
    ) -> Option<String> {
        if !ELABORATIONS.contains(&lower) {
            return None;
        }
        let Some(topic) = self.topics.current() else {
            return Some("What would you like to hear more about?".into());
        };
        if let Some(entry) = lex.lookup(topic) {
            let links = entry
                .hyponyms
                .iter()
                .map(|w| ("narrower", w))
                .chain(entry.hypernyms.iter().map(|w| ("broader", w)));
            for (index, (kind, word)) in links.enumerate().skip(self.related_index) {
                self.related_index = index + 1;
                if word == topic {
                    continue;
                }
                if let Some((_, gloss)) = lex
                    .define(word)
                    .into_iter()
                    .find(|(_, gloss)| !lexicon_grammaticae::lexicon::thesaurus::is_placeholder_gloss(word, gloss))
                {
                    let gloss = gloss.trim_end_matches('.');
                    return Some(format!(
                        "A {kind} term for “{topic}” is “{word}”, meaning {gloss}."
                    ));
                }
            }
        }
        Some(format!(
            "That's all I have on “{topic}” for now. What aspect interests you?"
        ))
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
        match lower.trim() {
            "repeat that" | "say that again" | "what did you just say" => {
                return Some(
                    self.last_reply
                        .clone()
                        .unwrap_or_else(|| "I haven't said anything yet.".into()),
                );
            }
            "what did i just ask" | "what did i ask" | "what was my question" => {
                return Some(self.last_question.as_ref().map_or_else(
                    || "You haven't asked a question yet.".into(),
                    |q| format!("You asked: {q}"),
                ));
            }
            "what are we talking about"
            | "what were we talking about"
            | "what is the topic"
            | "what's the topic"
            | "what are we discussing" => {}
            _ => return None,
        }
        Some(match self.topics.current() {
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
        let topic = self.topics.current()?;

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
        let reference = ["tell me more about ", "say more about ", "can you tell me more about "]
            .iter()
            .find_map(|prefix| lower.strip_prefix(prefix));
        if ELABORATIONS.contains(&lower)
            || matches!(reference, Some("it" | "them" | "this" | "that" | "those" | "these"))
        {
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
            if !rest.contains(' ') {
                match self.relation {
                    Some(Relation::Synonym) => return Some(format!("synonyms for {rest}")),
                    Some(Relation::Antonym) => return Some(format!("antonyms for {rest}")),
                    None => {}
                }
            }
            return Some(format!("what is {rest}"));
        }

        None
    }
}

/// A relation frame with no target attached ("an antonym", "the opposite").
fn bare_relation(lower: &str) -> Option<Relation> {
    let s = lower.trim();
    let syn = [
        "a synonym",
        "synonym",
        "synonyms",
        "another word",
        "other words",
        "some synonyms",
        "any synonyms",
    ];
    let ant = [
        "an antonym",
        "antonym",
        "antonyms",
        "the opposite",
        "opposite",
        "some antonyms",
        "any antonyms",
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
        assert_eq!(
            c.resolve("an antonym").as_deref(),
            Some("antonyms for happy")
        );
        assert_eq!(c.resolve("synonyms").as_deref(), Some("synonyms for happy"));
    }

    #[test]
    fn pro_forms_and_elaboration_resolve_to_the_topic() {
        let c = ctx("volcano");
        for prompt in ["tell me more about them", "say more about that", "can you tell me more about those"] {
            assert_eq!(c.resolve(prompt).as_deref(), Some("tell me about volcano"));
        }
        assert_ne!(c.resolve("tell me more about those lakes").as_deref(), Some("tell me about volcano"));
        assert_eq!(
            c.resolve("tell me more").as_deref(),
            Some("tell me about volcano")
        );
        assert_eq!(
            c.resolve("what is it").as_deref(),
            Some("tell me about volcano")
        );
    }

    #[test]
    fn a_continuation_names_a_new_subject() {
        let c = ctx("dog");
        // `clean_target` strips the article, so the rewrite is bare — which is
        // what the definition lookup wants anyway.
        assert_eq!(c.resolve("and a cat").as_deref(), Some("what is cat"));
        assert_eq!(
            c.resolve("what about courage").as_deref(),
            Some("what is courage")
        );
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
        assert!(
            Context::new()
                .meta_reply("what are we talking about")
                .is_some_and(|r| r.contains("haven't settled"))
        );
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
