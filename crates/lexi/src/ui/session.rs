//! One conversation: the engine, the mind and the dispatch of a turn.
//!
//! Everything here used to live inline in `main`'s read loop. It returns
//! `Entry`s instead of printing, so the plain REPL and the TUI share it.

use lexi::answer::{phrase_fact, reply_to_turn, sense_misgiving, Context, Mind};
use lexicon_grammaticae::validator::{ValidationResult, Validator};
use lexicon_grammaticae::Lexicon;

use super::out::{line, one, seg, Entry, Line, Tone};

/// The `:commands` a front end can offer for completion: name, argument hint
/// (empty when it takes none) and what it does. The dispatch below is the
/// source of truth; this table only describes it.
pub const COMMANDS: &[(&str, &str, &str)] = &[
    (":help", "", "what I understand, with examples"),
    (":facts", "", "everything I remember"),
    (":know", "<concept>", "what I hold about a concept, with sources"),
    (":sense", "<sentence>", "grammar and sense, judged separately"),
    (":element", "[name]", "browse the periodic table"),
    (":particle", "[name]", "browse the particle ontology"),
    (":plans", "", "upcoming plans by date"),
    (":resume", "", "pick up an unfinished conversation"),
    (":save", "", "save memory now"),
    (":sermo", "<prompt>", "Sermo's candidate replies, scored and judged"),
    #[cfg(feature = "lingua")]
    (":lingua", "[prompt]", "talk to Lingua directly, with the engine's verdict"),
    #[cfg(feature = "ml")]
    (":act", "<utterance>", "what the dialogue-act model takes a turn to be"),
    (":quit", "", "save and leave"),
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SaveState {
    NotRequested,
    Saved,
    Failed,
}

pub struct Outcome {
    pub save: SaveState,
    pub entries: Vec<Entry>,
    pub quit: bool,
}

pub struct Session<'a> {
    lexicon: &'a Lexicon,
    validator: &'a Validator<'a>,
    pub mind: Mind,
    ctx: Context,
    pub store: String,
    #[cfg(feature = "ml")]
    understander: Option<crate::Understander>,
}

impl<'a> Session<'a> {
    pub fn new(lexicon: &'a Lexicon, validator: &'a Validator<'a>, mind: Mind, store: String) -> Self {
        Session {
            lexicon,
            validator,
            mind,
            ctx: Context::new(),
            store,
            // Missing or unreadable weights are not fatal: the REPL falls back
            // to the ordinary dialogue pipeline.
            #[cfg(feature = "ml")]
            understander: crate::Understander::load(lexicon, validator),
        }
    }

    /// What to say before the first turn.
    pub fn greeting(&self) -> Vec<Entry> {
        let mut out = Vec::new();
        #[cfg(feature = "ml")]
        out.push(match self.understander {
            Some(_) => Entry::Note(
                "(dialogue-act model loaded — I'll show what I take each turn to be)".into(),
                Tone::Dim,
            ),
            None => Entry::Note(
                format!(
                    "(no dialogue-act weights at {}.postcard — train with `cargo run --release --example convo --features ml`)",
                    crate::convo::MODEL_PATH
                ),
                Tone::Warn,
            ),
        });
        let memory = self.mind.memory();
        out.push(Entry::Note(
            format!(
                "({} facts and {} events remembered. Up to 32 events are saved on exit.)",
                memory.len(),
                memory.event_count()
            ),
            Tone::Dim,
        ));
        out.push(Entry::Note(
            "Conversation details and plans are saved locally on :save or exit. Say “Clear this conversation” to remove them.".into(),
            Tone::Plain,
        ));
        if let Some(noun) = memory.lessons().recent() {
            out.push(Entry::Note(format!("Say “Resume lesson” to continue learning about {noun}."), Tone::Plain));
        }
        if memory.has_conversation() {
            out.push(Entry::Note("Welcome back! Type :resume or ask “Where did we leave off?”".into(), Tone::Plain));
        }
        out
    }

    /// Answer one line of input.
    pub fn handle(&mut self, raw: &str) -> Outcome {
        let input = raw.trim();
        if input.eq_ignore_ascii_case(":save") {
            let (save, mut entries) = self.save_report();
            if self.ctx.in_story() {
                entries.insert(0, Entry::Reply(
                    "Only your regular profile will be saved. The story stays temporary.".into(),
                ));
            }
            return Outcome { entries, quit: false, save };
        }
        let mut entries = Vec::new();
        let quit = self.dispatch(input, &mut entries);
        Outcome { entries, quit, save: SaveState::NotRequested }
    }

    /// Save, and report it. Called on every way out, including EOF, so a piped
    /// session persists too.
    pub fn finish(&self) -> Vec<Entry> {
        self.save_report().1
    }

    fn dispatch(&mut self, input: &str, out: &mut Vec<Entry>) -> bool {
        if let Some(_prompt) = input.strip_prefix(":raw-lingua ") {
            #[cfg(feature = "lingua")]
            out.push(Entry::Reply(match lexi::lingua::model() {
                Some(model) => model
                    .reply(_prompt)
                    .unwrap_or_else(|| "Could you say that another way?".to_string()),
                None => "Lingua unavailable.".to_string(),
            }));
            #[cfg(not(feature = "lingua"))]
            out.push(Entry::Reply("Lingua unavailable.".into()));
            return false;
        }
        if input.is_empty() {
            return false;
        }
        if matches!(input.to_lowercase().as_str(), "quit" | "exit" | ":quit" | ":q") {
            out.push(Entry::Reply(
                if self.ctx.in_story() {
                    "Goodbye. The temporary story will be discarded."
                } else {
                    "Goodbye."
                }
                .into(),
            ));
            return true;
        }

        // ":sense <sentence>" carries an argument, so it is matched by prefix
        // before the bare commands below.
        if let Some(rest) = input.strip_prefix(":sense") {
            let sentence = rest.trim();
            out.push(if sentence.is_empty() {
                Entry::Note("usage: :sense <sentence>".into(), Tone::Dim)
            } else {
                Entry::Detail(report_sense(self.validator, sentence))
            });
            return false;
        }

        // ":know <concept>" — the knowledge layer laid bare, the way :sense
        // exposes the semantic stage.
        if let Some(rest) = input.strip_prefix(":know") {
            let concept = rest.trim();
            out.push(if concept.is_empty() {
                Entry::Note("usage: :know <concept>".into(), Tone::Dim)
            } else {
                Entry::Detail(report_knowledge(&self.mind, concept))
            });
            return false;
        }

        // ":sermo <prompt>" — every reply Sermo proposes for the turn, its
        // score, and what Lexi made of it (the plan it read, the guard that
        // refused it, or the one it would say).
        if let Some(prompt) = input.strip_prefix(":sermo ").map(str::trim).filter(|p| !p.is_empty()) {
            let rows = lexi::answer::sermo_report(self.validator, None, prompt);
            out.push(if rows.is_empty() {
                Entry::Note("(no Sermo weights found — experiments/sermo/sermo.bin)".into(), Tone::Dim)
            } else {
                Entry::Note(
                    rows.iter().map(|(text, score, verdict)| format!("{score:>6.2}  {text}\n        {verdict}")).collect::<Vec<_>>().join("\n"),
                    Tone::Plain,
                )
            });
            return false;
        }

        // ":lingua <prompt>" — Lingua with nothing between (`:raw-lingua`,
        // above, is the bare reply that experiments/lingua/check_native.py
        // reads; this is the inspectable form): its raw reply,
        // then whether the grammar engine would let the hybrid say it (the
        // gate `social::phrase` applies). A bare ":lingua" lists what it can
        // read.
        #[cfg(feature = "lingua")]
        if input.to_lowercase() == ":lingua" || input.to_lowercase().starts_with(":lingua ") {
            out.push(match lexi::lingua::model() {
                None => Entry::Note("(no Lingua weights found — experiments/lingua/expanded.npz)".into(), Tone::Dim),
                Some(m) => {
                    let graph = self.mind.graph();
                    let kind_of = |w: &str| lexi::answer::activity_kind(graph, w);
                    Entry::Detail(report_lingua(self.validator, m, input[":lingua".len()..].trim(), &kind_of))
                }
            });
            return false;
        }

        // ":act <utterance>" — inspect the classifier directly. Present only
        // when the model is compiled in.
        #[cfg(feature = "ml")]
        if let Some(rest) = input.strip_prefix(":act") {
            let utterance = rest.trim();
            out.push(if utterance.is_empty() {
                Entry::Note("usage: :act <utterance>".into(), Tone::Dim)
            } else {
                match self.understander.as_ref() {
                    Some(u) => Entry::Detail(vec![line([
                        seg("act: ", Tone::Bold),
                        seg(
                            crate::convo::guard::describe(u.understand(self.validator, utterance)),
                            Tone::Accent,
                        ),
                    ])]),
                    None => Entry::Note("(no dialogue-act weights loaded)".into(), Tone::Dim),
                }
            });
            return false;
        }

        // Commands are dispatched BEFORE the conversational pipeline: ":facts"
        // is not a sentence, and letting the classifier see it would get it
        // answered as one.
        match input.to_lowercase().as_str() {
            ":facts" => {
                let facts = self.mind.memory().facts();
                let lessons = self.mind.memory().lessons();
                let mut lines: Vec<Line> = lessons
                    .names()
                    .map(|noun| one(format!("Lesson about {noun} (ask “What have you learned about {noun}?”)"), Tone::Plain))
                    .collect();
                if facts.is_empty() && lines.is_empty() {
                    out.push(Entry::Note("(nothing remembered yet)".into(), Tone::Dim));
                } else {
                    lines.extend(facts.iter().map(|f| one(phrase_fact(f), Tone::Accent)));
                    out.push(Entry::Detail(lines));
                }
                return false;
            }
            ":help" => {
                out.push(Entry::Detail(help()));
                return false;
            }
            // Structured browsers over the science knowledge base. `answer`
            // already fields science questions in prose ("what is a muon?");
            // these are the list/detail view of the same data.
            cmd if cmd == ":particle"
                || cmd == ":particles"
                || cmd.starts_with(":particle ")
                || cmd.starts_with(":particles ") =>
            {
                out.push(Entry::Detail(show_particle(&arg_after(input))));
                return false;
            }
            cmd if cmd == ":element"
                || cmd == ":elements"
                || cmd.starts_with(":element ")
                || cmd.starts_with(":elements ") =>
            {
                out.push(Entry::Detail(show_element(&arg_after(input))));
                return false;
            }
            _ => {}
        }

        // The net reads the turn, but the rule-based pipeline still answers it
        // first — see `Understander` for why the neural verdict may only
        // replace a last-resort reply.
        #[cfg(feature = "ml")]
        let understanding = self
            .understander
            .as_ref()
            .map(|u| u.understand(self.validator, input));

        #[allow(unused_mut)]
        let mut reply = reply_to_turn(&mut self.ctx, &mut self.mind, self.lexicon, self.validator, input);

        #[cfg(feature = "ml")]
        {
            let mut from_net = false;
            if let (Some(u), Some(verdict)) = (self.understander.as_ref(), understanding) {
                if crate::is_grammar_feedback(&reply) {
                    if let Some(better) = u.social_reply(verdict) {
                        reply = better.to_string();
                        from_net = true;
                    }
                }
            }
            if let Some(verdict) = understanding {
                let note = crate::convo::guard::describe(verdict);
                out.push(Entry::Note(
                    if from_net {
                        format!("[convo: {} → reply]", note.trim_end())
                    } else {
                        format!("[convo: {}]", note.trim_end())
                    },
                    Tone::Dim,
                ));
            }
        }

        if let Some(prefix) = self.ctx.reading_qualifier(input) {
            reply = format!("{prefix} “{reply}”");
        }
        out.push(Entry::Reply(reply));

        // A misgiving is an ASIDE, after the reply rather than instead of it:
        // `sense_objection` replaces the answer and stops Lexi believing the
        // statement, and a note must do neither. Questions are exempt — a
        // remark on the sense of "can a rock sleep?" reads as a non-sequitur.
        if !input.trim_end().ends_with('?') {
            if let Some(aside) = sense_misgiving(&self.validator.validate(input)) {
                out.push(Entry::Aside(aside));
            }
        }
        false
    }

    fn save_report(&self) -> (SaveState, Vec<Entry>) {
        let (mind, store) = (&self.mind, &self.store);
        match mind.save(store) {
            Ok(r) => {
                let mut out = vec![Entry::Note(
                    format!(
                        "(saved {} facts and {} events, {} lessons{} to {store})",
                        r.written,
                        mind.memory().event_count(),
                        mind.memory().lessons().names().count(),
                        if mind.memory().has_conversation() { " plus conversation details" } else { "" }
                    ),
                    Tone::Dim,
                )];
                // Eviction is never silent. A memory that quietly shrank would
                // look like Lexi forgetting at random.
                if r.dropped > 0 {
                    out.push(Entry::Note(
                        format!(
                            "(memory reached the {} MiB cap — dropped {} least-certain fact(s) to fit)",
                            lexi::memory::MAX_SAVE_BYTES / (1024 * 1024),
                            r.dropped
                        ),
                        Tone::Warn,
                    ));
                }
                (SaveState::Saved, out)
            }
            Err(e) => (
                SaveState::Failed,
                vec![Entry::Note(format!("(couldn't save to {store}: {e})"), Tone::Warn)],
            ),
        }
    }
}

/// Both verdicts for a sentence, separately: grammar first, then sense. They
/// are independent stages — a sentence can parse perfectly and still be
/// nonsense — and seeing them apart is the point of the command.
#[cfg(feature = "lingua")]
fn report_lingua(
    validator: &Validator,
    model: &lexi::lingua::Model,
    prompt: &str,
    kind_of: &dyn Fn(&str) -> Option<String>,
) -> Vec<Line> {
    if let Some(text) = prompt.strip_prefix("route ") {
        return vec![one(model.engine_order(text).join(" > "), Tone::Plain)];
    }
    if let Some(text) = prompt.strip_prefix("copy ") {
        let answer = text.trim_end_matches('.').rsplit_once('.').and_then(|(story, question)| {
            lexicon_hermeneia::copy_subject(validator.lexicon, story, question, |q, name, line| model.relevance(q, name, line))
        });
        return vec![one(answer.map_or_else(|| "No supported subject question.".into(), |(a,why)| format!("{a} — {why}")), Tone::Plain)];
    }
    if let Some(prefix) = prompt.strip_prefix("next ") {
        let ranked = model.next_words(prefix, 5).into_iter()
            .map(|(w, p)| format!("{w} ({:.2}%)", p * 100.0)).collect::<Vec<_>>();
        return vec![one(ranked.join(", "), Tone::Plain)];
    }
    if prompt.is_empty() {
        return vec![
            one("usage: :lingua <prompt>   e.g. :lingua I feel tired.", Tone::Dim),
            one(format!("{} tokens. Try :lingua next The sun was", model.vocabulary().len()), Tone::Plain),
            one("A capitalised name fills its person slot; an activity from activities.txt fills its hobby slot.", Tone::Dim),
        ];
    }
    // As typed first; only if Lingua declines, as the engine reads it.
    let mut lines = Vec::new();
    let requested = model.requests_reader(prompt);
    if requested {
        lines.push(one("Lingua requested engine help.", Tone::Dim));
    }
    let mut reply = if requested { None } else { model.reply(prompt) };
    let mut unreadable = None;
    if reply.is_none() {
        match lexi::answer::lingua_read::read(prompt, model.vocabulary(), validator.lexicon, kind_of) {
            Ok(reading) if !reading.steps.is_empty() => {
                lines.push(line([seg("read as: ", Tone::Bold), seg(reading.text.clone(), Tone::Plain)]));
                for step in &reading.steps {
                    lines.push(one(format!("         {step}"), Tone::Dim));
                }
                reply = model.reply_with(&reading.text, &|w| reading.activities.iter().any(|a| a == w));
            }
            Ok(_) => {}
            Err(word) => unreadable = Some(word),
        }
    }
    if requested && reply.is_none() {
        reply = model.reply(prompt);
    }
    let mut out = match reply {
        Some(reply) => {
            // Sentence by sentence, as the hybrid judges it: "Nice to meet
            // you, Ada. How are you?" is two sentences, each valid.
            let sentences = lexicon_grammaticae::utils::split_sentences(&reply);
            let ok = !sentences.is_empty()
                && sentences.iter().all(|s| matches!(validator.validate(s.trim()).result, ValidationResult::Valid));
            let verdict = if ok {
                seg("grammatical — the hybrid may say it", Tone::Good)
            } else {
                seg("rejected — the hybrid would fall back to the rules", Tone::Bad)
            };
            vec![
                line([seg("lingua:  ", Tone::Bold), seg(reply, Tone::Accent)]),
                line([seg("engine:  ", Tone::Bold), verdict]),
            ]
        }
        None => {
            let unknown = model.unknown_words(prompt);
            let mut lines = vec![line([seg("lingua:  ", Tone::Bold), seg("(no reply)", Tone::Dim)])];
            if let Some(word) = &unreadable {
                lines.push(line([seg("the engine could not read: ", Tone::Bold), seg(word.clone(), Tone::Warn)]));
            }
            lines.push(if unknown.is_empty() {
                one("The words are familiar, but this prompt is outside the supported dialogue patterns or failed a reply check.", Tone::Dim)
            } else {
                line([seg("words it doesn't know: ", Tone::Bold), seg(unknown.join(", "), Tone::Warn)])
            });
            lines
        }
    };
    lines.append(&mut out);
    lines
}

fn report_sense(validator: &Validator, sentence: &str) -> Vec<Line> {
    let details = validator.validate(sentence);
    let grammar = match details.result {
        ValidationResult::Valid => seg("valid", Tone::Good),
        ValidationResult::Warning => seg("valid, with unfamiliar words", Tone::Warn),
        ValidationResult::Error => seg("doesn't parse", Tone::Bad),
    };
    let mut lines = vec![line([seg("grammar: ", Tone::Bold), grammar])];
    let label = || seg("sense:   ", Tone::Bold);

    match &details.sense {
        // The checker is precision-first, so "no opinion" is its usual answer
        // and must not be dressed up as approval.
        None => lines.push(line([label(), seg("no opinion", Tone::Dim)])),
        // Three bands, not two: a note says the sentence is ODD; only a
        // violation says it is wrong.
        Some(s) if s.plausible && !s.notes.is_empty() => {
            lines.push(line([
                label(),
                seg("plausible", Tone::Good),
                seg(format!(" — but odd ({:.2})", s.plausibility), Tone::Warn),
            ]));
            for n in &s.notes {
                lines.push(line([seg("  · ", Tone::Dim), seg(n.clone(), Tone::Warn)]));
            }
        }
        Some(s) if s.plausible => lines.push(line([label(), seg("plausible", Tone::Good)])),
        Some(s) => {
            lines.push(line([label(), seg("implausible", Tone::Bad)]));
            for v in &s.violations {
                lines.push(line([seg("  · ", Tone::Dim), seg(v.clone(), Tone::Warn)]));
            }
        }
    }
    lines
}

/// Everything the knowledge layer holds about one concept, in the shape the
/// reasoner actually stores it — each property WITH THE ANCESTOR IT COMES
/// FROM, which is usually where a fault is. The graph is `mind`'s, so facts
/// taught this session appear too.
fn report_knowledge(mind: &Mind, concept: &str) -> Vec<Line> {
    let c = concept.trim().to_lowercase();
    let reasoner = mind.reasoner();
    let graph = mind.graph();

    let ancestors = graph.ancestors(&c);
    if ancestors.is_empty() && reasoner.properties(&c).is_empty() && !graph.knows(&c) {
        return vec![one(format!("I don't know anything about {c}."), Tone::Dim)];
    }

    let mut lines = vec![match reasoner.describe(&c) {
        Some(text) => line([seg("is:      ", Tone::Bold), seg(text, Tone::Accent)]),
        None => line([seg("is:      ", Tone::Bold), seg("nothing recorded", Tone::Dim)]),
    }];

    let props = reasoner.properties(&c);
    if !props.is_empty() {
        lines.push(one("props:", Tone::Bold));
        for p in props.iter().take(12) {
            let from = if p.direct {
                "stated directly".to_string()
            } else {
                format!("inherited from {}", p.from)
            };
            lines.push(line([
                seg("  · ", Tone::Dim),
                seg(format!("{:<20} ", p.property), Tone::Accent),
                seg(from, Tone::Dim),
            ]));
        }
    }

    let mut row = |label: &str, items: Vec<String>, tone: Tone| {
        if !items.is_empty() {
            lines.push(line([seg(label.to_string(), Tone::Bold), seg(items.join(", "), tone)]));
        }
    };
    row("parts:   ", reasoner.parts(&c), Tone::Accent);
    row("part of: ", graph.wholes_of(&c), Tone::Accent);
    row("same as: ", graph.synonyms(&c), Tone::Accent);
    // What it CANNOT be — the newest and least obvious part of the knowledge
    // base, and the easiest to get wrong, so it is worth showing.
    let excluded: Vec<String> = ["animal", "plant", "artifact", "vehicle", "substance", "emotion"]
        .iter()
        .filter_map(|cat| graph.disjoint(&c, cat).map(|_| (*cat).to_string()))
        .collect();
    row("not a:   ", excluded, Tone::Warn);
    lines
}

fn help() -> Vec<Line> {
    let mut lines = vec![one("Things I understand:", Tone::Heading)];
    #[allow(unused_mut)]
    let mut rows = vec![
        ("The cat sat on the mat.", "any sentence — I'll check its grammar"),
        ("A gizmo is a dog.", "just tell me — plain statements teach me too"),
        ("Gizmos are friendly.", "plural statements work"),
        ("remember that a gizmo is a dog", "or say it explicitly"),
        ("is a gizmo an animal?", "I'll reason, and show my working"),
        ("are dogs animals?", "plurals work too"),
        ("is a dog a vehicle?", "I can say NO, and why — not just 'don't know'"),
        ("is a dog warm-blooded?", "properties, inherited from what it is"),
        ("is a wheel part of a car?", "part-whole, composed with the hierarchy"),
        ("what kind of thing is a dog?", "where it sits, and what follows"),
        ("what is a car made of?", "its parts"),
        ("what do a dog and a cat have in common?", "I'll generalise"),
        ("how are a wheel and a vehicle related?", "I'll trace the connection"),
        ("how would you find out about a gizmo?", "I'll plan a route"),
        ("what do you know about gizmo?", "I'll recall"),
        ("forget about gizmo", "I'll drop it, and stop inferring from it"),
        (":plans", "list upcoming plans by date"),
        ("I have an interview tomorrow", "add a dated plan to local memory"),
        ("cancel my interview", "remove a plan from my notes"),
        (":resume", "pick up an unfinished conversation"),
        ("clear this conversation", "clear conversation details and events, keeping taught facts"),
        ("my name is Joey", "I'll remember you"),
        (":sense The rock sleeps.", "grammar and sense, judged separately"),
        (":sense The dog ate the theorem.", "odd is a third answer, not a refusal"),
        (":sermo I'm tired after work.", "Sermo's candidates for a turn, and which Lexi would say"),
        #[cfg(feature = "lingua")]
        (":lingua I feel tired.", "talk to Lingua directly (bare :lingua shows usage)"),
        (":know dog", "everything I hold about a concept, with sources"),
        (":element iron", "browse the periodic table (bare :element summarises)"),
        (":particle muon", "browse the particle ontology (bare :particle lists)"),
    ];
    #[cfg(feature = "ml")]
    rows.push((":act much obliged", "what I take a turn to BE (dialogue-act model)"));
    for (example, what) in rows {
        lines.push(line([
            seg(format!("  {example:<42} "), Tone::Accent),
            seg(what, Tone::Dim),
        ]));
    }
    lines
}

/// The argument after a `:command`, joined back together — `":element  iron"`
/// gives `"iron"`, and a bare command gives `""`.
fn arg_after(input: &str) -> String {
    input.split_whitespace().skip(1).collect::<Vec<_>>().join(" ")
}

/// `:particle` — list the particle knowledge base, or describe one particle.
fn show_particle(arg: &str) -> Vec<Line> {
    use lexi::science::{particles, Family};

    if arg.is_empty() {
        let mut lines = vec![one("Particles in the knowledge base", Tone::Heading)];
        let groups = [
            (Family::Quark, "Quarks"),
            (Family::Lepton, "Leptons"),
            (Family::GaugeBoson, "Gauge bosons (force carriers)"),
            (Family::ScalarBoson, "Scalar bosons"),
            (Family::Baryon, "Baryons (composite)"),
            (Family::Meson, "Mesons (composite)"),
        ];
        for (family, title) in groups {
            let ps = particles::by_family(family);
            if ps.is_empty() {
                continue;
            }
            lines.push(one(title, Tone::Warn));
            for p in ps {
                let mut l = line([
                    seg("  ", Tone::Plain),
                    seg(p.symbol.to_string(), Tone::Symbol),
                    seg(format!(" {}", p.name), Tone::Plain),
                ]);
                if p.is_theoretical() {
                    l.push(seg("  ⚠ theoretical", Tone::Warn));
                }
                lines.push(l);
            }
        }
        lines.push(line([seg("→ ", Tone::Dim), seg("':particle <name>' for details", Tone::Dim)]));
        return lines;
    }

    match particles::get(arg) {
        Some(p) => {
            let icon = if p.is_theoretical() { "🔭" } else { "🔬" };
            prefixed_text(icon, &p.describe())
        }
        None => vec![
            one(format!("Unknown particle: '{arg}'"), Tone::Warn),
            one("Type ':particle' to list them.", Tone::Accent),
        ],
    }
}

/// `:element` — describe a chemical element, or summarise the periodic table.
fn show_element(arg: &str) -> Vec<Line> {
    use lexi::science::chemistry::{elements, Category};

    if arg.is_empty() {
        let all = elements::all();
        let mut lines = vec![line([
            seg("Periodic table", Tone::Heading),
            seg(format!(" ({} elements)", all.len()), Tone::Plain),
        ])];
        let categories = [
            (Category::AlkaliMetal, "alkali metals"),
            (Category::AlkalineEarthMetal, "alkaline earth metals"),
            (Category::TransitionMetal, "transition metals"),
            (Category::PostTransitionMetal, "post-transition metals"),
            (Category::Metalloid, "metalloids"),
            (Category::Nonmetal, "reactive nonmetals"),
            (Category::Halogen, "halogens"),
            (Category::NobleGas, "noble gases"),
            (Category::Lanthanide, "lanthanides"),
            (Category::Actinide, "actinides"),
        ];
        for (cat, title) in categories {
            let n = elements::by_category(cat).len();
            lines.push(line([
                seg(format!("  {n:>2}"), Tone::Symbol),
                seg(format!("  {title}"), Tone::Plain),
            ]));
        }
        lines.push(line([
            seg("→ ", Tone::Dim),
            seg("look up by symbol, name, or number:  :element O   :element gold   :element 26", Tone::Dim),
        ]));
        return lines;
    }

    match elements::get(arg) {
        Some(e) => {
            let icon = if e.is_radioactive() { "☢" } else { "⚗" };
            prefixed_text(icon, &e.describe())
        }
        None => vec![
            one(format!("Unknown element: '{arg}'"), Tone::Warn),
            one("Type ':element' for the periodic table summary.", Tone::Accent),
        ],
    }
}

/// A multi-line description with an icon before its first line.
fn prefixed_text(icon: &str, text: &str) -> Vec<Line> {
    text.lines()
        .enumerate()
        .map(|(i, l)| {
            let lead = if i == 0 { format!("{icon} ") } else { "  ".to_string() };
            one(format!("{lead}{l}"), Tone::Plain)
        })
        .collect()
}
