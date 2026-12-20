//! Short narratives about changes of plan and linked events. Keep the evidence in the conversation,
//! separate from remembered facts and autobiographical events.
mod causes;
mod observations;
mod graph;
mod handoffs;
mod sales;
mod clues;
mod document;
mod comparisons;
mod perspective;
fn cap(text: &str) -> String {
    let mut chars = text.chars();
    chars
        .next()
        .map(|first| first.to_uppercase().collect::<String>() + chars.as_str())
        .unwrap_or_default()
}
mod locations;
mod logic;
mod prose;
mod quantities;
mod fractions;
pub(super) mod sharing;

pub(super) fn count_question(text: &str, question: &str) -> bool {
    // "how much" asks a count of money ("…spend 12, how much do I have
    // left?"); without it the premises were answered as chat first.
    (question.starts_with("how many ") || question.starts_with("how much "))
        && !question.starts_with("how many days until ")
        && text.split(|c: char| !c.is_alphanumeric())
            .any(|word| quantities::number(&word.to_lowercase()).is_some())
}
mod vocabulary;
mod world;
use super::{Validator, events::Events};

/// A passage as read: the specialised reader that recognised it, if any, and
/// the tolerant world model of the same text. The specialised readers are
/// all-or-nothing and each has a few question frames; the world model reads
/// what it can of any story about people, places and things. A question goes
/// to the specialised reader first and falls back to the world model, so a
/// story claimed by one reader is not unanswerable just because that reader
/// has no frame for counting, giving or story-time order.
#[derive(Clone, Debug)]
pub(super) struct Passage {
    pub(super) source: String,
    sales: Option<sales::Sales>,
    scene: Option<graph::Scene>,
    reader: Option<Reader>,
    movements: Option<Events>,
    world: Option<world::World>,
    prose: Option<prose::Prose>,
    logic: Option<logic::Logic>,
    quantities: Option<quantities::Quantities>,
}

mod continuity;
pub(super) use continuity::{premises, grouped_count};

/// Answer a question about text no reader claimed as a passage — the last
/// statement turn — with the prose reader alone.
pub(super) fn read_prose(raw: &str, v: &Validator, q: &str) -> Option<(String, String)> {
    sales::Sales::parse(raw, v)
        .and_then(|s| s.answer(q))
        .or_else(|| causes::Chain::parse(raw).and_then(|mut chain| chain.answer(q)))
        .or_else(|| clues::answer(v, &sentences(raw), q))
        .or_else(|| quantities::Quantities::parse(raw, v)?.answer(v, q))
        .or_else(|| logic::Logic::parse(raw, v)?.answer(v, q))
        .or_else(|| prose::Prose::parse(raw, v)?.answer(v, q))
}

fn sentences(raw: &str) -> Vec<String> {
    lexicon_grammaticae::utils::split_sentences(raw).into_iter().map(|s| s.trim().to_string()).collect()
}

#[derive(Clone, Debug)]
enum Reader {
    Handoffs(Box<handoffs::Story>),
    Observation(Box<observations::Observation>),
    Document(document::Document),
    Plan(Plan),
    Perspective(perspective::Perspective),
    Motivation(super::goals::Motives),
    Mystery(causes::Mystery),
    Chain(causes::Chain),
    Order(comparisons::Comparisons),
    Locations(locations::Locations),
    Story(Events),
    Vocabulary(vocabulary::Vocabulary),
}

/// The longest passage Lexi keeps: a long article, not a book.
pub const MAX_PASSAGE: usize = 512 * 1024;

pub(super) fn explicit_passage(raw: &str) -> Option<&str> {
    let (label, text) = raw.split_once(':')?;
    label.trim().eq_ignore_ascii_case("read passage").then(|| text.trim())
}

impl Passage {
    pub(super) fn extract(&self, q: &str) -> Option<(String,String)> {
        if !["summarize ", "sum up ", "give me a summary", "what is the passage about",
            "show evidence for ", "show me evidence for ", "which sentences mention ", "look for ", "focus on "]
            .iter().any(|prefix| q.starts_with(prefix)) { return None; }
        if matches!(self.reader, Some(Reader::Plan(_))) { return None; }
        let text = explicit_passage(&self.source).unwrap_or(&self.source);
        lexicon_disciplina::extract::extract(&sentences(text), q)
    }

    pub fn parse(raw: &str, v: &Validator) -> Option<Self> {
        if raw.len() > MAX_PASSAGE || raw.ends_with('?') {
            return None;
        }
        // Past 16 KB the readers' cost grows too fast to run them, but an
        // explicit long passage (a whole article or story) is still kept:
        // multiple-choice questions are answered over it by the cheap
        // evidence, elimination and guess steps.
        if raw.len() > 16384 {
            return explicit_passage(raw).is_some().then(|| Self {
                reader: None,
                source: raw.into(),
                sales: None,
                scene: None,
                movements: None,
                world: None,
                logic: None,
                prose: None,
                quantities: None,
            });
        }
        if let Some(doc) = document::Document::parse(raw) {
            return Some(Self {
                reader: Some(Reader::Document(doc)),
                source: raw.into(),
                sales: None,
                scene: None,
                movements: None,
                world: None,
                logic: None,
                prose: None,
                quantities: None,
            });
        }
        if raw.contains('?') { return None; }
        let connected = handoffs::Story::parse(raw)
            .map(|s| Reader::Handoffs(Box::new(s)))
            .or_else(|| {
                if raw.len() <= 4096 && !raw.trim_end_matches('.').contains('.')
                    && raw.matches(" caused ").count() + raw.matches(" led to ").count() >= 2 {
                    causes::Chain::parse(raw).map(Reader::Chain)
                } else { None }
            });
        if connected.is_none() && !raw.trim_end_matches('.').contains('.') { return None; }
        // The specialised readers are all-or-nothing over the whole text, so
        // they keep their old 4 KiB cap; only the tolerant reader, which reads
        // one sentence at a time, takes a longer story.
        let reader = if raw.len() > 4096 { None } else { connected.or_else(|| Reader::parse(raw, v)) };
        let movements = Events::movements(raw);
        let sales = sales::Sales::parse(raw, v);
        let scene = graph::Scene::parse(raw);
        let world = world::World::parse(raw, v);
        let logic = logic::Logic::parse(raw, v);
        let prose = prose::Prose::parse(raw, v);
        // A set of premises can be a passage even without movement or events.
        (sales.is_some()
            || scene.is_some()
            || movements.is_some()
            || reader.is_some()
            || world.is_some()
            || logic.as_ref().is_some_and(logic::Logic::is_passage)
            || prose.as_ref().is_some_and(prose::Prose::is_narrative))
        .then(|| Self {
            source: raw.into(),
            sales,
            reader,
            movements,
            world,
            logic,
            scene,
            prose,
            quantities: quantities::Quantities::parse(raw, v),
        })
    }

    pub(super) fn is_sale(&self) -> bool {
        self.sales.is_some()
    }

    pub(super) fn is_document(&self) -> bool {
        matches!(self.reader, Some(Reader::Document(_)))
    }

    pub fn pending_handoff(&self) -> Option<&str> {
        let Reader::Handoffs(story) = self.reader.as_ref()? else { return None };
        story.pending()
    }

    pub fn restore_handoff(&mut self, q: &str) -> Option<String> {
        let Reader::Handoffs(story) = self.reader.as_mut()? else { return None };
        let (prompt, _) = story.ask(q)?;
        story.pending().map(|_| prompt)
    }

    pub fn clarify_handoff(&mut self, q: &str) -> Option<(String, String)> {
        let Reader::Handoffs(story) = self.reader.as_mut()? else { return None };
        let reply = story.clarify(q)?;
        self.source = story.text();
        Some(reply)
    }

    pub fn topic(&self) -> Option<String> {
        match &self.reader {
            Some(Reader::Plan(p)) => Some(p.name.clone()),
            Some(Reader::Order(_)) => Some("the comparisons".into()),
            Some(Reader::Story(s)) => s.topic(),
            Some(Reader::Handoffs(_) | Reader::Observation(_) | Reader::Vocabulary(_) | Reader::Document(_)) => Some("the passage".into()),
            Some(Reader::Perspective(_) | Reader::Mystery(_) | Reader::Motivation(_) | Reader::Chain(_) | Reader::Locations(_)) | None => Some("the story".into()),
        }
    }

    pub fn answer(&mut self, v: &Validator, raw: &str, q: &str) -> Option<(String, String)> {
        let source = explicit_passage(&self.source).unwrap_or(&self.source);
        if let Some(answer) = lexicon_hermeneia::explain_cause(v.lexicon, source, q) {
            return Some(answer);
        }
        if let Some(text) = explicit_passage(&self.source) {
            if let Some(answer) = lexicon_hermeneia::copy_subject(v.lexicon, text, q, |_q, _name, _line| {
                #[cfg(feature = "lingua")]
                if let Some(model) = crate::lingua::model() { return model.relevance(_q, _name, _line); }
                0.0
            }) { return Some(answer); }
            if let Some(a) = lexicon_hermeneia::interpret(v.lexicon, text, q) {
                let reply = if q.starts_with("how ") && q.ends_with(" feel") {
                    format!("Most likely {}.", a.text)
                } else if let Some(goal) = a.text.strip_prefix("To ").filter(|_| q.starts_with("why did ")) {format!("Possibly to {goal}.")}
                    else {format!("{}.",a.text.trim_end_matches('.'))};
                return Some((reply,a.reason));
            }
            let bare = lexicon_hermeneia::strip_lead_in(q);
            if bare.starts_with("why did ") || bare.starts_with("why does ") {
                return Some((
                    "I couldn't establish a single reason from the passage.".into(),
                    "I need a cause linked to that event. Nearby events alone don't establish why it happened.".into(),
                ));
            }
        }
        if let Some(answer) = self.sales.as_ref().and_then(|s| s.answer(q)) {
            return Some(answer);
        }
        if let Some(answer) = self.scene.as_ref().and_then(|scene| scene.answer(q)) {
            return Some(answer);
        }
        if let Some(answer) = self.logic.as_mut().and_then(|l| l.pronoun_question(v, q)) {
            return Some(answer);
        }
        // The handoff reader checks continuity before the location reader
        // can answer from the last movement alone.
        if let Some(Reader::Handoffs(story)) = &mut self.reader {
            if let Some(answer) = story.ask(q) { return Some(answer); }
        }
        if let Some(answer) = self.movements.as_mut().and_then(|events| events.position(raw, q)) {
            return Some(answer);
        }
        self.reader
            .as_mut()
            .and_then(|r| r.answer(v, raw, q))
            // An unknown word asked about: what the passage around it says.
            .or_else(|| clues::answer(v, &sentences(raw), q))
            // Counting with numerals is the ledger's; bAbI's counting has
            // none, so the two never compete.
            .or_else(|| self.quantities.as_ref().and_then(|n| n.answer(v, q)))
            // The world model before logic: it reads story TIME ("Mary is in
            // the hallway. Mary journeyed to the kitchen."), where the logic
            // reader's facts are timeless.
            .or_else(|| self.world.as_mut().and_then(|w| w.answer(q)))
            .or_else(|| self.logic.as_ref().and_then(|l| l.answer(v, q)))
            .or_else(|| self.prose.as_ref().and_then(|p| p.answer(v, q)))
    }
}

impl Reader {
    fn parse(raw: &str, v: &Validator) -> Option<Self> {
        if let Some(pair) = observations::Observation::parse(raw, v) { return Some(Self::Observation(Box::new(pair))); }
        if !raw.starts_with("I ") && !raw.starts_with("You ") {
            if let Some(motives) = super::goals::Motives::parse(raw) {
                return Some(Self::Motivation(motives));
            }
        }
        if let Some(world) = perspective::Perspective::parse(raw) {
            return Some(Self::Perspective(world));
        }
        if let Some(guess) = causes::Mystery::parse(raw) {
            return Some(Self::Mystery(guess));
        }
        if let Some(scene) = locations::Locations::parse(raw) {
            return Some(Self::Locations(scene));
        }
        if let Some(order) = comparisons::Comparisons::parse(raw) {
            return Some(Self::Order(order));
        }
        if let Some(plan) = Plan::parse(raw, v) {
            return Some(Self::Plan(plan));
        }
        if let Some(words) = vocabulary::Vocabulary::parse(raw) {
            return Some(Self::Vocabulary(words));
        }
        Self::story(raw, v).or_else(|| causes::Chain::parse(raw).map(Self::Chain))
    }
    fn story(raw: &str, v: &Validator) -> Option<Self> {
        // Parse transactionally. Never add story events to the user's saved timeline.
        let mut story = Events::default();
        for sentence in raw.split_terminator('.').map(str::trim) {
            let before = story.records.len();
            story.respond(v, sentence, &super::normalize(sentence))?;
            if story.records.len() != before + 1 {
                return None;
            }
        }
        (story.records.len() >= 2).then_some(Self::Story(story))
    }

    fn answer(&mut self, v: &Validator, raw: &str, q: &str) -> Option<(String, String)> {
        match self {
            Self::Observation(pair) => pair.answer(q),
            Self::Handoffs(_) => None, // already checked before movement replay
            Self::Document(doc) => doc.answer(q),
            Self::Plan(p) => p.answer(q),
            Self::Perspective(world) => world.answer(q),
            Self::Motivation(m) => m.answer(q),
            Self::Mystery(m) => m.answer(q),
            Self::Chain(c) => c.answer(q),
            Self::Order(order) => order.answer(q),
            Self::Locations(scene) => scene.answer(q),
            Self::Vocabulary(words) => words.answer(q),
            Self::Story(s) if s.is_followup(q) => {
                let reply = s.respond(v, raw, q)?;
                let evidence = s
                    .explanation()
                    .unwrap_or_else(|| "I need to know which event you mean.".into());
                Some((reply, evidence))
            }
            Self::Story(_) => None,
        }
    }
}

#[derive(Clone, Debug)]
pub(super) struct Plan {
    name: String,
    pronoun: String,
    plan: String,
    destination: Option<String>,
    actions: Vec<(String, String)>,
    reason: Option<String>,
    rain: bool,
    evidence: String,
}

fn content(text: &str) -> Vec<&str> {
    text.split_whitespace()
        .filter(|w| !matches!(*w, "a" | "an" | "the" | "her" | "his" | "their" | "instead"))
        .collect()
}

fn matches_action(question: &str, base: &str, phrase: &str) -> bool {
    let terms = content(question);
    let words = content(phrase);
    let Some((verb, rest)) = terms.split_first() else {
        return false;
    };
    (*verb == base || (*verb == "take" && base == "grab"))
        && (rest.is_empty() || words.get(1..).is_some_and(|w| w.starts_with(rest)))
}

impl Plan {
    fn parse(raw: &str, v: &Validator) -> Option<Self> {
        let mut sentences = raw.split_terminator('.').map(str::trim);
        let (name, first) = sentences.next()?.split_once(' ')?;
        if !name.starts_with(char::is_uppercase) || !name.chars().all(char::is_alphabetic) {
            return None;
        }
        let first = first.to_lowercase();
        let plan = ["wanted to ", "planned to ", "intended to ", "hoped to "]
            .iter()
            .find_map(|p| first.strip_prefix(p))?;
        let rest: Vec<_> = sentences.collect();
        let (last, middle) = rest.split_last()?;
        // Only resolve a pronoun across a weather observation or a
        // continuation by the same actor. Another participant can change focus.
        let last = last.to_lowercase();
        let (subject, result) = last.split_once(' ')?;
        if !matches!(subject, "she" | "he" | "they") && subject != name.to_lowercase() {
            return None;
        }
        if middle.iter().any(|s| {
            let line = s.to_lowercase();
            !line.starts_with("it was ")
                && !line.starts_with(&format!("{subject} "))
                && !line.starts_with(&format!("when {subject} "))
        }) {
            return None;
        }
        let (result, reason) = result
            .split_once(" because ")
            .map_or((result, None), |(a, b)| (a, Some(b.to_string())));
        let result = result.strip_suffix(" instead")?;
        let mut actions = Vec::new();
        for phrase in result.split(" and ") {
            let first = phrase.split_whitespace().next()?;
            let details = v.validate(&format!("{name} {phrase}."));
            let clauses = details.clauses(v.lexicon);
            let clause = clauses.first()?;
            if details.is_negative || details.words.get(clause.predicate)? != first {
                return None;
            }
            actions.push((clause.lemma.clone(), phrase.to_owned()));
        }
        let rain = middle.iter().map(|s| s.to_lowercase()).any(|s| {
            (s.starts_with("it was raining") || s.contains(" noticed that it was raining"))
                && !s.contains("not ")
                && !s.contains("stopped")
        });
        let destination = plan.split_once(' ').and_then(|(_, tail)| {
            tail.strip_prefix("to ")
                .or_else(|| tail.split_once(" to ").map(|(_, place)| place))
        });
        Some(Self {
            name: name.to_owned(),
            pronoun: subject.to_owned(),
            plan: plan.into(),
            destination: destination.map(str::to_owned),
            actions,
            reason,
            rain,
            evidence: raw.into(),
        })
    }

    pub fn answer(&self, q: &str) -> Option<(String, String)> {
        let name = &self.name;
        let plan = &self.plan;
        let actor = |s: &str| s.eq_ignore_ascii_case(name) || s == self.pronoun;
        let (_, actual) = self.actions.last()?;
        let reply = if matches!(
            q,
            "what was the main idea"
                | "what is the main idea"
                | "summarize the story"
                | "summarize the passage"
        ) {
            format!("{name} planned to {plan}, but {actual} instead.")
        } else if let Some(word) = q
            .strip_prefix("who does ")
            .and_then(|s| s.strip_suffix(" refer to"))
        {
            if word.trim_matches(['“', '”', '"', '\'']) != self.pronoun {
                return None;
            }
            format!("{name}.")
        } else if let Some(goal) = [
            "who wanted to ",
            "who planned to ",
            "who intended to ",
            "who hoped to ",
        ]
        .iter()
        .find_map(|p| q.strip_prefix(p))
        {
            if !matches_action(goal, plan.split_whitespace().next()?, plan) {
                return None;
            }
            format!("{name}.")
        } else if let Some(who) = q
            .strip_prefix("where was ")
            .and_then(|x| x.strip_suffix(" going"))
        {
            if !actor(who) {
                return None;
            }
            format!("{name} was heading to {}.", self.destination.as_ref()?)
        } else {
            let (kind, question) = ["why did ", "what did ", "did "]
                .iter()
                .find_map(|p| q.strip_prefix(p).map(|x| (*p, x)))?;
            let (who, action) = question.split_once(' ')?;
            if !actor(who) {
                return None;
            }
            let done = self
                .actions
                .iter()
                .find(|(base, text)| matches_action(action, base, text));
            let intended = matches_action(action, plan.split_whitespace().next()?, plan);
            match (kind, done) {
                ("what did ", _) if action == "do instead" => format!("{name} {actual}."),
                ("did ", Some((_, text))) => format!("Yes, {name} {text}."),
                ("did ", None) if intended => format!("No, {name} {actual} instead."),
                ("why did ", Some((_, text))) => {
                    if let Some(reason) = self.reason.as_ref().filter(|_| text == actual) {
                        format!("{name} {text} because {reason}.")
                    } else if self.rain && content(text).contains(&"umbrella") {
                        "Probably to stay dry in the rain. The passage doesn't say so directly."
                            .into()
                    } else if self.rain
                        && text == actual
                        && (self
                            .actions
                            .iter()
                            .any(|(_, a)| content(a).contains(&"umbrella"))
                            || matches!(
                                actual.as_str(),
                                "stayed inside" | "stayed home" | "went indoors"
                            ))
                    {
                        "Probably because it was raining. The passage doesn't state the reason."
                            .into()
                    } else {
                        "The passage doesn't say why.".into()
                    }
                }
                ("did ", None) | ("why did ", None) => "The passage doesn't say.".into(),
                _ => return None,
            }
        };
        Some((reply, format!("The passage says “{}”", self.evidence)))
    }
}

/// "Jupiter is bigger than Earth." as a FACT to keep: subject, relation
/// "is bigger than", object. Only the shapes the comparisons reader reads.
pub(super) fn comparison_fact(input: &str) -> Option<crate::memory::Fact> {
    let line = input.trim().trim_end_matches(['.', '!']);
    comparisons::Comparisons::parse(&format!("{line}."))?;
    let (a, word, b) = comparisons::Comparisons::sides(line)?;
    Some(crate::memory::Fact::new(
        &a,
        crate::memory::Relation::Other(format!("is {} than", word.to_lowercase())),
        &b,
    ))
}

/// A comparison question answered from comparisons taught in SEPARATE turns:
/// the remembered facts are read as one passage by the same transitive,
/// evidence-carrying reader a passage uses. Returns (reply, evidence).
/// "How many pets do I have?" answered from possessions told in EARLIER
/// turns ("I have two cats and a dog."). The quantity reader only saw the
/// last statement, so a count asked later was unanswerable. The remembered
/// "has" facts are replayed as a passage through the same ledger, which
/// already sums a question's kind over the owner's counts.
pub(super) fn count_from_memory(v: &Validator, facts: &[crate::memory::Fact], question: &str) -> Option<(String, String)> {
    let q = question.trim().to_lowercase();
    if !q.starts_with("how many ") || !q.trim_end_matches('?').ends_with(" have") {
        return None;
    }
    let text: Vec<String> = facts
        .iter()
        .filter(|f| matches!(&f.relation, crate::memory::Relation::Other(r) if r == "has"))
        .filter_map(|f| {
            if f.subject == super::recall::USER {
                Some(format!("I have {}.", f.object))
            } else if !f.subject.contains(' ') {
                let mut c = f.subject.chars();
                let name: String = c.next()?.to_uppercase().chain(c).collect();
                Some(format!("{name} has {}.", f.object))
            } else {
                None
            }
        })
        .collect();
    if text.is_empty() {
        return None;
    }
    quantities::Quantities::parse(&text.join(" "), v)?.answer(v, &q)
}

pub(super) fn compare_from_memory(facts: &[crate::memory::Fact], question: &str) -> Option<(String, String)> {
    // Each word of a side: "mount fuji" -> "Mount Fuji".
    let cap = |s: &str| {
        s.split(' ')
            .map(|w| {
                let mut c = w.chars();
                c.next().map_or(String::new(), |f| f.to_uppercase().chain(c).collect::<String>())
            })
            .collect::<Vec<_>>()
            .join(" ")
    };
    let text: Vec<String> = facts
        .iter()
        .filter_map(|f| match &f.relation {
            crate::memory::Relation::Other(r) => {
                let adj = r.strip_prefix("is ")?.strip_suffix(" than")?;
                Some(format!("{} is {adj} than {}.", cap(&f.subject), cap(&f.object)))
            }
            _ => None,
        })
        .collect();
    if text.is_empty() {
        return None;
    }
    let order = comparisons::Comparisons::parse(&text.join(" "))?;
    let q = question.trim().trim_end_matches('?').to_lowercase();
    let (reply, why) = order.answer(&q)?;
    let reply = if reply.starts_with("The passage doesn't say") {
        "I don't know — what you've told me doesn't settle it.".to_string()
    } else if reply.starts_with("The comparisons conflict") {
        "What you've told me conflicts, so I can't say.".to_string()
    } else {
        reply
    };
    Some((reply, why))
}
