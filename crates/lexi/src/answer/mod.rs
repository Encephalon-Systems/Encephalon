// answer/mod.rs - Lexi's content-answering and conversation engine.
//
// Lexi is primarily a grammar validator. This module gives it a second job:
// holding a conversation. Rules govern memory and facts. Lingua supports dialogue.
//
//   * `reply`       — the high-level entry: always returns something to say,
//                     orchestrating chit-chat, knowledge-base answers,
//                     reflective follow-ups, and grammar feedback.
//   * `answer`      — just the knowledge-base lookups (math / science /
//                     dictionary); returns None for non-queries.
//   * `acknowledge` — a one-line reaction to a validated (non-query) sentence.
//
// See `examples/lexi_chat.rs` for a conversational REPL built on `reply`.

pub(crate) mod events;
mod knowledge;
mod semantica;
mod navigation;
mod options;
mod practical;
mod goals;
mod calendar;
mod exposure;
mod learning;
mod scenarios;
mod realize;
mod reading;
pub use reading::MAX_PASSAGE;
mod needs;
mod signs;
mod clarify;
mod inference;
mod context;
mod conditions;
mod conversation;
mod social;
mod speech;
pub(crate) mod speaker;
mod sermo_reply;
#[doc(hidden)]
pub mod eternity;
mod subjects;
mod plans;
mod dispatch;
mod review;
pub mod dictionary;
mod math;
mod science;
mod text;

pub use context::Context;
mod story;
mod turns;
pub use turns::reply_to_turn;
pub(crate) use context::Checkpoint;

mod recall;
mod verb_facts;
pub mod mind;
mod thinking;

pub use mind::Mind;
pub use recall::phrase_fact;

use lexicon_grammaticae::lexicon::Lexicon;
use lexicon_grammaticae::validator::{ValidationDetails, ValidationResult, Validator};

/// Strip a leading wrapper (a politeness/command prefix in `recall`, a question
/// prefix in `thinking`), returning the payload with punctuation trimmed.
///
/// Shared by `recall` and `thinking`, which had byte-identical private copies.
/// They must agree: `recall` decides what gets STORED and `thinking` decides
/// what gets LOOKED UP, so a prefix stripped by one and not the other files a
/// fact under a key the other can never ask for.
fn after<'a>(s: &'a str, prefixes: &[&str]) -> Option<&'a str> {
    for p in prefixes {
        if let Some(rest) = s.strip_prefix(p) {
            return Some(rest.trim().trim_end_matches(['.', '!', '?']).trim());
        }
    }
    None
}

/// Drop a leading article, so "a gizmo" reaches the concept `gizmo`.
///
/// Same reason as `after`: without this a taught fact is filed under a subject
/// nobody ever asks about — "remember that a gizmo is a dog" would store
/// "a gizmo", and "is a gizmo an animal?" resolves to the bare concept and
/// would miss it entirely.
fn bare(s: &str) -> &str {
    for a in ["a ", "an ", "the "] {
        if let Some(rest) = s.strip_prefix(a) {
            return rest.trim();
        }
    }
    s.trim()
}

fn mentions(text: &str, subject: &str) -> bool {
    let target:Vec<_>=subject.split_whitespace().collect();
    !target.is_empty() && text.to_lowercase().split_whitespace().collect::<Vec<_>>()
        .windows(target.len()).any(|words| words==target)
}

/// The full conversational turn: given a user `input`, always return Lexi's
/// reply. Resolution order:
///   1. social small talk (greetings, thanks, identity, ...)
///   2. a knowledge-base answer (arithmetic, science fact, definition)
///   3. for a grammatical first-person statement, a reflective follow-up
///   4. otherwise, grammar feedback (acknowledge a valid sentence, or report
///      that it didn't parse)
pub fn reply(lexicon: &Lexicon, validator: &Validator, input: &str) -> String {
    reply_in_context(&mut Context::new(), lexicon, validator, input)
}

/// The conversational turn, with memory of what came before.
///
/// A REPL keeps one `Context` for the session and calls this instead of
/// [`reply`], which makes follow-up turns work: "tell me more about it", "and a
/// cat", "an antonym" all depend on the previous turn and are meaningless
/// without it. The context resolves such a turn by rewriting it into the
/// self-contained query the pipeline below already handles, so every knowledge
/// base gains follow-up support at once. See `answer::context`.
/// A conversational turn that can also READ and WRITE long-term memory.
///
/// Wraps [`reply_in_context`]: a turn carrying an explicit memory cue
/// ("remember that ...", "what do you know about ...", "forget ...") is handled
/// against the store, and everything else falls through to the ordinary
/// pipeline unchanged. Kept as a separate entry point so existing callers that
/// have no memory to offer keep working untouched.
///
/// The caller owns persistence: load the store at start-up and save it at exit
/// (see `memory::load` / `memory::save`), so a REPL decides where its memory
/// lives and whether to keep it at all.
/// The fullest conversational turn: memory, concepts, reasoning and planning.
///
/// Order matters. Memory routes run FIRST because they are explicit commands
/// ("remember that ...", "forget ..."), and a teach turn must not be answered
/// as a question. Reasoning and planning come next, then the ordinary pipeline.
///
/// Teaching goes through `Mind::learn`, so a fact taught mid-conversation is
/// immediately available to reasoning in the SAME session rather than only
/// after a reload.
/// Sermo's own reply to `input` (after Lexi's `previous` reply), exactly as
/// Lexi would speak it, with no rules in front of it. For evaluation only:
/// `examples/evaluate_sermo.rs`.
pub fn model_reply(validator: &Validator, previous: Option<&str>, input: &str) -> Option<String> {
    social::model_alone(input, previous, validator)
}

/// Sermo's candidates for a turn, scored and judged (`:sermo` in the REPL).
pub fn sermo_report(validator: &Validator, previous: Option<&str>, input: &str) -> Vec<(String, f32, String)> {
    sermo_reply::report(input, previous, validator)
}

pub fn reply_with_mind(
    ctx: &mut Context,
    mind: &mut Mind,
    lexicon: &Lexicon,
    validator: &Validator,
    input: &str,
) -> String {
    // What Lexi said BEFORE this turn: the context Sermo reads ("Beth."
    // after "Do you mean Alice or Beth?" is an answer, not an introduction).
    let previous = ctx.lexi_said.clone();
    let reply = reply_inner(ctx, mind, lexicon, validator, input, previous.as_deref());
    ctx.lexi_said = Some(reply.clone());
    reply
}

fn reply_inner(
    ctx: &mut Context,
    mind: &mut Mind,
    lexicon: &Lexicon,
    validator: &Validator,
    input: &str,
    previous: Option<&str>,
) -> String {
    use lexicon_grammaticae::rephrase::{active_voice, direct_question, ordered_actions};
    // "Bye, Lexi!" / "Lexi, what is a wolf?" — Lexi's own name, used to
    // address it, changes nothing about the turn. Left in, "Bye, Lexi!" was
    // judged as a sentence and refused, and "Goodnight, Lexi!" was not a
    // goodbye.
    let unaddressed = without_address(input);
    let input = unaddressed.as_deref().unwrap_or(input);
    // The safeguards: a request to act online is declined by rule, before
    // anything (Sermo included) could take it up (crate::safeguards).
    if crate::safeguards::online_request(input) {
        return crate::safeguards::DECLINED.to_string();
    }
    // "What's the weather like?" asks for a DESCRIPTION of the weather; the
    // dictionary read its last word and defined "like".
    if let Some(thing) = described(input) {
        if matches!(thing.as_str(), "the weather" | "weather" | "it outside" | "the weather today" | "the weather outside") {
            return "I can't see the weather from here — I don't have a window or a forecast. What's it like where you are?".into();
        }
        return reply_with_mind(ctx, mind, lexicon, validator, &format!("What is {thing}?"));
    }
    // "The weather is nice today, isn't it?" — a remark that invites
    // agreement, which Lexi cannot honestly give: it cannot see outside.
    // ("I can't answer that one" read as a refusal to chat.)
    let low = normalize(input);
    if low.starts_with("the weather is ") || low.starts_with("it's a nice day") || low.starts_with("it is a nice day") {
        let tagged = input.trim_end().ends_with('?');
        return if tagged {
            "I can't see outside, so I'll take your word for it.".into()
        } else {
            "I can't see outside, but thanks for telling me.".into()
        };
    }
    let rewritten = lexicon_grammaticae::rephrase::trailing_reason(input)
        .filter(|s| semantica::transfer(s, validator).is_some())
        .or_else(|| direct_question(input)).or_else(|| active_voice(input)).or_else(|| {
        ordered_actions(input).filter(|story| events::Events::movements(story).is_some())
    });
    let input = rewritten.as_deref().unwrap_or(input);
    // 'What does "ubiquitous" mean?' — a quoted MENTION of one word is the
    // word. Left quoted it reached the dictionary as `"ubiquitous"` and had
    // no entry. A quoted SENTENCE ("Is this correct: "…"?") is left alone.
    let unquoted = unquote_single_words(input);
    let input = unquoted.as_deref().unwrap_or(input);
    // A dislike is answered by small talk, which runs before memory is ever
    // consulted, so it is REMEMBERED here, first.
    if recall::note_dislike(mind.memory_mut(), &normalize(input)) {
        mind.resync();
    }
    ctx.restore(mind.memory());
    let pending_plan = std::mem::take(&mut ctx.plans.pending);
    if pending_plan { ctx.paused_plan = true; }
    // Story turns must also bypass pending learning and post-turn teaching.
    if let Some(reply) = story::respond(&mut ctx.story, validator, input) {
        return reply;
    }
    let lower = normalize(input);
    if let Some(reply) = review::respond(ctx, mind, if input.contains('?') { "" } else { &lower }) {
        if let Some(goal) = ctx.learning.take() { ctx.paused_learning = Some(goal); }
        ctx.last_reply = Some(reply.clone());
        ctx.explanation = None;
        return reply;
    }
    if lower.starts_with("tell me about ") || lower.starts_with("describe ")
        || matches!(lower.as_str(), "say that another way" | "rephrase that") {
        let join = speaker::fact_join() == Some("and");
        if let Some(reply) = ctx.lesson.describe(mind.memory().lessons(), input, join) {
            ctx.learning = None;
            return reply;
        }
    }
    if let Some(reply) = ctx.lesson.respond(&mut mind.memory_mut().lessons, input,
        |noun| lexicon.get_types(noun).is_none() && knowledge::properties("noun_kind", noun).is_empty())
    {
        ctx.learning = None;
        return reply;
    }
    if let Some(goal) = ctx.learning.take() {
        if let Some((reply, next)) = goal.clone().respond(input, mind) {
            ctx.learning = next;
            return reply;
        }
        ctx.paused_learning = Some(goal);
    }
    if let Some(question) = ctx.people.question(&lower, person_agrees) {
        let reply = match question {
            Err(prompt) => Some(prompt),
            Ok(query) => verb_facts::answer(validator, mind.memory(), &normalize(&query), &query),
        };
        if let Some(reply) = reply {
            ctx.last_reply = Some(reply.clone());
            ctx.explanation = None;
            return reply;
        }
    }
    let previous_reason = ctx.explanation.take();
    if let Some(reply) = dispatch::respond(ctx, input, &lower, pending_plan) {
        ctx.last_reply = Some(reply.clone());
        return reply;
    }
    ctx.explanation = previous_reason;
    if !input.contains('?') {
        if let Some((noun, kind)) = lexicon_semantica::noun_clue(&lower) {
            if lexicon.get_types(noun).is_none() && !mind.graph().knows(noun)
                && knowledge::properties("noun_kind", noun).is_empty()
            {
                if let Some(kind) = kind {
                    ctx.learning = Some(learning::Clarification::Confirm(noun.into(), kind.into()));
                    return format!("Should I remember that {noun} is a type of {kind}?");
                }
                ctx.learning = Some(learning::Clarification::Unknown(noun.into()));
                return format!("What kind of thing is a {noun}?");
            }
        }
    }
    let reply = ctx.turn(input, validator, |ctx, lower| {
        if let Some(reply) = knowledge::respond(ctx, lower) { return reply; }
        if let Some(reply) = ctx.about_user(lower,mind.memory()) {return reply;}
        if let Some(command) = ctx.sense_teaching(lower) {
            let command = match command {
                Ok(command) => command,
                Err(prompt) => return prompt,
            };
            if let Some(reply) = recall::respond_with_original(mind.memory_mut(), &command, &command) {
                mind.resync();
                return reply;
            }
        }
        if let Some(reply) = ctx.sense_follow_up(lower, Some(mind.graph())) {
            return reply;
        }
        // Memory commands first — see the note above.
        let before = mind.memory().len();
        if let Some(r) = recall::respond_with_original(mind.memory_mut(), lower, input) {
            // A teach or forget turn changed memory; the graph is derived from it,
            // so bring it back into step. resync is cheap relative to a reply and
            // cannot drift, unlike unpicking individual edges.
            if mind.memory().len() != before || mind.memory().is_dirty() {
                mind.resync();
            }
            return r;
        }
        if let Some(r) = how_old(mind.memory(), lower, input) {
            return r;
        }
        if let Some(r) = verb_facts::who_does(validator, mind.memory(), lower) {
            return r;
        }
        // "What does Priya grow?" / "Does Elena like jazz?" — from memory.
        if let Some(r) = verb_facts::answer(validator, mind.memory(), lower, input) {
            return r;
        }
        // "Is Jupiter bigger than Mars?" from comparisons told turn by turn.
        if let Some((r, why)) = reading::compare_from_memory(mind.memory().facts(), lower) {
            ctx.explanation = Some(why);
            return r;
        }
        // "How many pets do I have?" from possessions told turn by turn.
        if let Some((r, why)) = reading::count_from_memory(validator, mind.memory().facts(), lower) {
            ctx.explanation = Some(why);
            return r;
        }

        // Resolve the subject only for simple predicate questions. Never
        // rewrite a statement that might subsequently enter long-term memory.
        let resolved = lower.strip_prefix("is it ").and_then(|predicate| {
            let topic = ctx.topic()?;
            if topic.contains(char::is_whitespace) || predicate.is_empty() {
                return None;
            }
            Some(format!("is {topic} {predicate}"))
        });
        if let Some(r) = thinking::respond(ctx, mind, resolved.as_deref().unwrap_or(lower)) {
            if let Some(why) = ctx.explanation.take() {
                ctx.explanation = Some(with_names(&why, mind.memory()));
            }
            return with_names(&with_subject_article(&r, mind.memory()), mind.memory());
        }

        // Ordinary statements teach too. Telling Lexi "A gizmo is a dog." and
        // having it answer "Noted — a valid statement." then deny all knowledge of
        // gizmos on the very next turn is the least intelligent thing it does: the
        // reply even claims to have noted something it discarded. Learning here,
        // rather than only from "remember that ...", is what lets a conversation
        // accumulate.
        if let Some(r) = learn_from_statement(ctx, mind, validator, input, lower) {
            return r;
        }

        answer_turn(ctx, lexicon, validator, input, lower, Some(mind.memory()), Some(mind.graph()))
    });
    let (reply, phrased) = if let Some((answer, why)) = subjects::respond(ctx, input, &reply) {
        (answer, Some(why))
    } else {
        // A goal dialogue that opened this turn asks its first question; if
        // Sermo says something else instead, that question was never asked,
        // so the goal must not wait for its answer.
        let goal_opener = ctx.asks_goal_question(&reply);
        let (reply, why) = social::phrase(input, previous, reply, validator, goal_opener);
        if goal_opener && why.is_some() {
            ctx.drop_goal();
        }
        (reply, why)
    };
    if let Some(why) = phrased {
        ctx.explanation = Some(why);
        ctx.last_reply = Some(reply.clone());
    }
    mind.memory_mut()
        .set_conversation(&ctx.events.records, &ctx.checkpoint, &ctx.agenda);
    if let Some(noun) = after(&normalize(input), &["i bought a ", "i bought an "]) {
        if ctx.events.topic().as_deref() == Some(noun)
            && !input.contains('?')
            && noun.len() <= 40
            && noun.chars().all(char::is_alphabetic)
            && lexicon.get_types(noun).is_none()
            && !mind.graph().knows(noun)
            && knowledge::properties("noun_kind", noun).is_empty()
        {
            ctx.learning = Some(learning::Clarification::Unknown(noun.into()));
            return format!("{reply} I'm not familiar with “{noun}”. What kind of thing is it?");
        }
    }
    reply
}

/// Learn a fact asserted by an ordinary declarative sentence, returning the
/// acknowledgement, or None to leave the turn to the normal pipeline.
///
/// Deliberately narrow, because everything it accepts is written to long-term
/// memory and shown by `:facts`. A turn has to clear four gates:
///
///   1. it must be an ASSERTION — not a question, and not a first-person
///      conversational remark ("I like cats" is chat, not a fact to file);
///   2. it must parse into a subject-relation-object fact whose subject is a
///      real topic, not a pronoun or deictic ("that is interesting" would
///      otherwise be filed under "that");
///   3. it must be GRAMMATICAL — the engine's own verdict, so malformed input
///      cannot poison memory;
///   4. it must make SENSE — the semantic checker gets a veto, so "the rock is
///      hungry" is objected to rather than believed.
///
/// Gate 4 is why this sits downstream of the sense work: an engine that learns
/// whatever it is told is credulous, not smart.
fn learn_from_statement(
    ctx: &mut Context,
    mind: &mut Mind,
    validator: &Validator,
    input: &str,
    lower: &str,
) -> Option<String> {
    if is_interrogative(lower, input) || input.trim_end().ends_with('?') {
        return None;
    }
    // "Yesterday I baked forty croissants." — a fronted time phrase hid the
    // deed (only "I + past verb" opens one) and the turn was forgotten. Move
    // it to the end, where the deed parser keeps it with the object, and
    // learn that.
    for lead in ["yesterday", "today", "last night", "last week", "this morning", "this afternoon", "this evening", "earlier today"] {
        let typed = input.trim_start();
        let Some(rest) = lower.strip_prefix(lead) else { continue };
        let rest = rest.trim_start_matches(',').trim_start();
        if !rest.starts_with("i ") {
            break;
        }
        let typed_rest = typed[lead.len()..].trim_start_matches(',').trim_start();
        let body = typed_rest.trim_end_matches(['.', '!']);
        let mark = &typed_rest[body.len()..];
        let moved = format!("{body} {lead}{mark}");
        let moved_lower = normalize(&moved);
        return learn_from_statement(ctx, mind, validator, &moved, &moved_lower);
    }
    // A fact is ONE sentence. "Tom has 30 dollars. He spends 12." was filed
    // as the single fact "Tom has 30 dollars. he spends 12" — the object ran
    // across the boundary — and a word problem's premises are not facts to
    // keep anyway: the count is stale the moment it changes.
    if lexicon_grammaticae::utils::split_sentences(input).len() > 1 {
        return None;
    }
    // First-person talk belongs to the reflective route ("I like cats" is chat,
    // and "I am ..." is the naming route's or the reflector's) — EXCEPT
    // possession, which is a plain fact about the speaker: "I have two mothers"
    // used to draw "Tell me more about that." and be forgotten.
    let first_person_fact = lower.starts_with("i have ") || lower.starts_with("i've got ")
        || verb_facts::is_first_person_deed(validator, lower);
    if (lower.starts_with("i ") || lower.starts_with("i'm ")) && !first_person_fact {
        return None;
    }
    // "My granddaughter Sofia is seven. She loves drawing horses." — the
    // pronoun is the person just talked about, when the gender agrees.
    // Rewritten and learned as "Sofia loves …", so the echo shows the
    // reading ("Noted: Sofia loves drawing horses.").
    if let Some((pronoun, rest)) = lower.split_once(' ').filter(|(p, _)| matches!(*p, "he" | "she")) {
        let who = ctx.last_person.clone()?;
        if person_agrees(&who, pronoun) {
            let typed_rest = input.trim_start().split_once(' ').map_or(rest, |(_, r)| r).to_string();
            let rewritten = format!("{who} {typed_rest}");
            let rewritten_lower = normalize(&rewritten);
            return learn_from_statement(ctx, mind, validator, &rewritten, &rewritten_lower);
        }
        return None;
    }

    // The possessive parser must go first, exactly as it does on the explicit
    // "remember that ..." route. Without it "my mother's name is Jovetta" fell
    // to the generic " is " form and was filed as a PROPERTY of the phrase "my
    // mother's name" — so "what is my mother's name?", which looks up "my
    // mother", found nothing and answered "I don't know my mother's name".
    // "My sister Elena is a doctor." — an appositive NAME inside the subject.
    // Filed whole, "my sister elena" was a subject nobody asks about: neither
    // "What does my sister do?" nor "Who is Elena?" could reach it. Keep the
    // naming, then learn the rest about "my sister".
    let finite = |w: &str| {
        use lexicon_grammaticae::lexicon::WordType::{VerbPast, VerbSg};
        let lex = validator.lexicon;
        lex.has_type(w, &VerbSg) || lex.has_type(w, &VerbPast)
    };
    if let Some((naming, rest_input)) = recall::split_appositive_name(lower, input, &finite) {
        let named = recall::store_and_report(mind.memory_mut(), naming, input);
        mind.resync();
        let rest_lower = normalize(&rest_input);
        let more = learn_from_statement(ctx, mind, validator, &rest_input, &rest_lower);
        return Some(match more {
            Some(r) => format!("{named}\n{r}"),
            None => named,
        });
    }
    // A comparison first: the generic " is " form would file "bigger than
    // earth" as a property and then refuse it as too long.
    // A comparison that CONTRADICTS what was told is said so, not stored:
    // "Everest is taller than Fuji." after "Fuji is taller than Everest."
    if let Some(f) = reading::comparison_fact(input) {
        if let crate::memory::Relation::Other(rel) = &f.relation {
            let adj = rel.trim_start_matches("is ").trim_end_matches(" than");
            let question = format!("is {} {adj} than {}", f.object, f.subject);
            if let Some((reply, why)) = reading::compare_from_memory(mind.memory().facts(), &question) {
                if reply.starts_with("Yes") {
                    ctx.explanation = Some(why.clone());
                    // Name the way out: "Forget X." drops what was told
                    // about X, and the comparison can then be told again.
                    let first = why.split(" is ").next().unwrap_or("").trim();
                    return Some(format!(
                        "That contradicts what you told me: {why} If that was a mistake, say “Forget {first}.” and tell me again."
                    ));
                }
            }
        }
    }
    let fact = reading::comparison_fact(input)
        .or_else(|| recall::parse_possessive_name(lower, input))
        .or_else(|| recall::parse_fact(lower))
        .or_else(|| verb_facts::parse(validator, input, &taught_names(mind.memory())))
        .or_else(|| verb_facts::parse_dislike(input, &taught_names(mind.memory())))?;
    if !is_learnable_subject(&fact.subject) || !is_learnable_object(&fact) {
        return None;
    }

    let details = validator.validate(input);
    if !matches!(details.result, ValidationResult::Valid) {
        return None;
    }
    if let Some(objection) = sense_objection_in(&details, input, Some(mind.memory())) {
        // Say why it was not believed, rather than silently declining to learn.
        return Some(objection);
    }

    // The resolver already decided which words are names; pass that along so
    // the echo can restore their capitals even sentence-initially.
    // A comparison's two sides are capitalised by construction (the reader
    // takes no other), so both are names for the echo.
    let compared: Vec<String> = match &fact.relation {
        crate::memory::Relation::Other(r) if r.starts_with("is ") && r.ends_with(" than") => {
            vec![fact.subject.clone(), fact.object.clone()]
        }
        _ => Vec::new(),
    };
    let proper: Vec<String> = details
        .words
        .iter()
        .zip(details.tags.iter())
        .filter(|(_, t)| matches!(t, lexicon_grammaticae::lexicon::WordType::ProperNoun))
        .map(|(w, _)| w.to_lowercase())
        // A taught name is a name even where the resolver read the word:
        // "Biscuit likes to chase squirrels." echoed "biscuit likes…".
        .chain(mind.memory().facts().iter()
            .filter(|f| f.relation == crate::memory::Relation::HasName)
            .map(|f| f.object.to_lowercase())
            .filter(|n| input.split_whitespace().any(|w| {
                w.trim_matches(|c: char| !c.is_alphanumeric()).eq_ignore_ascii_case(n)
                    && w.starts_with(char::is_uppercase)
            })))
        .chain(compared)
        .collect();

    // Through Mind::learn, so the concept graph gains the edge and the very next
    // turn can REASON over what was just said.
    let report =
        recall::store_and_report_tagged(mind.memory_mut(), fact.clone(), input, &proper);
    mind.resync();
    // Who a following "he"/"she" means: the person this fact is about, by
    // the name they were given if they have one.
    ctx.last_person = (fact.subject != recall::USER)
        .then(|| {
            let named = mind.memory().recall_one(&fact.subject, &crate::memory::Relation::HasName).map(|n| n.object.clone());
            let is_name = proper.contains(&fact.subject);
            match named {
                Some(n) => Some(n),
                None if is_name => Some(title_case_name(&fact.subject)),
                None if fact.subject.starts_with("my ")
                    && needs::wordnet().is_a(fact.subject.rsplit(' ').next().unwrap_or(""), "person") =>
                {
                    Some(fact.subject.clone())
                }
                None => None,
            }
        })
        .flatten();
    if let Some(person) = &ctx.last_person {
        ctx.people.mention(person);
    }
    if fact.relation == crate::memory::Relation::IsA {
        ctx.set_topic(fact.subject);
    }
    Some(report)
}

/// Whether "he"/"she" can stand for `who` — a name by its census gender, a
/// role ("my granddaughter") by its lexical one; unmarked agrees with both.
fn person_agrees(who: &str, pronoun: &str) -> bool {
    use lexicon_grammaticae::lexicon::gender::Gender;
    let head = who.rsplit(' ').next().unwrap_or(who).to_lowercase();
    match lexicon_grammaticae::lexicon::gender::gender_of(&head) {
        Some(Gender::Female) => pronoun == "she",
        Some(Gender::Male) => pronoun == "he",
        None => true,
    }
}

fn title_case_name(s: &str) -> String {
    s.split(' ')
        .map(|w| {
            let mut c = w.chars();
            c.next().map(|f| f.to_uppercase().chain(c).collect::<String>()).unwrap_or_default()
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// An age property, "three years old" / "6 months old": a standing fact,
/// though it is three words. Returns it as given.
fn age_of(object: &str) -> Option<&str> {
    let w: Vec<&str> = object.split_whitespace().collect();
    let unit = ["year", "years", "month", "months", "week", "weeks", "day", "days"];
    (w.len() == 3 && unit.contains(&w[1]) && w[2] == "old").then_some(object)
}

/// "How old is Mochi?" / "How old is my cat?", from a remembered age —
/// under the name or the role it names.
fn how_old(memory: &crate::memory::LongTermMemory, lower: &str, original: &str) -> Option<String> {
    let who = lower.trim_end_matches(['?', '.']).strip_prefix("how old is ")?.trim();
    let who = who.replacen("your ", "my ", 1);
    let key = recall::resolve_named(memory, &who);
    let age = [key.as_str(), who.as_str()].iter().find_map(|k| {
        memory.recall(k).into_iter().find(|f| {
            f.relation == crate::memory::Relation::HasProperty && age_of(&f.object).is_some()
        })
    })?;
    let said = original
        .split_whitespace()
        .last()
        .map(|w| w.trim_matches(|c: char| !c.is_alphanumeric()))
        .filter(|w| w.starts_with(char::is_uppercase))
        .map(str::to_string)
        .unwrap_or_else(|| recall::speak_of(&key));
    let mut c = said.chars();
    let opening: String = c.next().map(|f| f.to_uppercase().chain(c).collect::<String>()).unwrap_or_default();
    Some(format!("{opening} is {}.", age.object))
}

/// A reasoning reply speaks of concepts, which are lowercase — and a taught
/// NAME is one now ("Yes — mochi is a cat"; "a mochi is a cat, and nothing
/// is both…"). Put the name's capital back and take off the article that
/// a concept gets and a name never does.
/// "Yes — dolphin is a mammal." -> "Yes — a dolphin is a mammal." A
/// one-step reasoning answer opens on the bare stored subject, because the
/// reasoning crate cannot tell a common noun from a person ("sam is tall").
/// Here it can: a lowercase word the shipped TAXONOMY files under a parent,
/// and that the user has not taught as a name, is a common noun.
fn with_subject_article(reply: &str, memory: &crate::memory::LongTermMemory) -> String {
    for lead in ["Yes — ", "No — "] {
        let Some(rest) = reply.strip_prefix(lead) else { continue };
        let Some((word, tail)) = rest.split_once(' ') else { continue };
        if !tail.starts_with("is ")
            || !word.chars().all(|c| c.is_ascii_lowercase())
            || matches!(word, "a" | "an" | "the" | "you" | "it" | "this" | "that")
            || needs::wordnet().get_hypernyms(word).is_empty()
            || taught_names(memory).iter().any(|n| n == word)
            || lexicon_grammaticae::lexicon::is_mass_noun(word)
        {
            continue;
        }
        let article = if lexicon_grammaticae::utils::starts_with_vowel_sound(word) { "an" } else { "a" };
        return format!("{lead}{article} {rest}");
    }
    reply.to_string()
}

fn with_names(reply: &str, memory: &crate::memory::LongTermMemory) -> String {
    let mut out = reply.to_string();
    for f in memory.facts().iter().filter(|f| f.relation == crate::memory::Relation::HasName) {
        let name = &f.object;
        if !name.starts_with(char::is_uppercase) {
            continue;
        }
        let lower = name.to_lowercase();
        let words: Vec<String> = out.split(' ').map(str::to_string).collect();
        let mut fixed: Vec<String> = Vec::new();
        for w in words {
            let core = w.trim_matches(|c: char| !c.is_alphanumeric());
            if core == lower {
                // "a mochi is a cat" -> "Mochi is a cat": a name takes no
                // article, and it carries its own capital where it opens.
                if fixed.last().is_some_and(|p| matches!(p.as_str(), "a" | "an" | "A" | "An")) {
                    fixed.pop();
                }
                fixed.push(w.replacen(core, name, 1));
            } else {
                fixed.push(w);
            }
        }
        out = fixed.join(" ");
    }
    out
}

/// The names the user has taught ("My brother Hiro…"), lowercased.
fn taught_names(memory: &crate::memory::LongTermMemory) -> Vec<String> {
    memory
        .facts()
        .iter()
        .filter(|f| f.relation == crate::memory::Relation::HasName)
        .map(|f| f.object.to_lowercase())
        .collect()
}

/// Whether a parsed subject is a topic worth filing under. Pronouns and
/// deictics are not: "that is interesting" is a remark about the conversation,
/// and filing it under "that" produces a memory full of junk.
fn is_learnable_subject(subject: &str) -> bool {
    const NOT_TOPICS: &[&str] = &[
        "i", "you", "he", "she", "it", "we", "they", "this", "that", "these",
        "those", "there", "here", "who", "what", "which", "everything",
        "something", "anything", "nothing", "everyone", "someone", "anyone",
        "no one", "one", "all", "some", "none", "the answer", "the point",
    ];
    !subject.is_empty()
        && !NOT_TOPICS.contains(&subject)
        && subject.chars().any(|c| c.is_alphabetic())
        // A whole clause is not a topic.
        && subject.split_whitespace().count() <= 3
}

/// Whether the predicate is a fact worth filing rather than a passing remark.
///
/// The bare " is " form is the loose one — it catches "the cat is on the mat",
/// which is true but is a location at a moment, not a standing property. A
/// property is kept only when it is a single word ("a gizmo is red"); the
/// structural relations (is-a, part-of, likes) are trusted as they are.
fn is_learnable_object(fact: &crate::memory::Fact) -> bool {
    if fact.object.is_empty() {
        return false;
    }
    match fact.relation {
        crate::memory::Relation::HasProperty => {
            fact.object.split_whitespace().count() == 1 || age_of(&fact.object).is_some()
        }
        _ => true,
    }
}

pub fn reply_with_memory(
    ctx: &mut Context,
    memory: &mut crate::memory::LongTermMemory,
    lexicon: &Lexicon,
    validator: &Validator,
    input: &str,
) -> String {
    ctx.restore(memory);
    if let Some(reply) = story::respond(&mut ctx.story, validator, input) {
        return reply;
    }
    let reply = ctx.turn(input, validator, |ctx, lower| {
        if let Some(reply) = ctx.sense_follow_up(lower, None) {
            return reply;
        }
        if let Some(reply) = ctx.about_user(lower,memory) {return reply;}
        // The UNTOUCHED input goes through too, so a name keeps its capitalisation
        // on this path exactly as it does via reply_with_mind.
        if let Some(r) = recall::respond_with_original(memory, lower, input) {
            return r;
        }
        answer_turn(ctx, lexicon, validator, input, lower, Some(memory), None)
    });
    memory.set_conversation(&ctx.events.records, &ctx.checkpoint, &ctx.agenda);
    reply
}

pub fn reply_in_context(
    ctx: &mut Context,
    lexicon: &Lexicon,
    validator: &Validator,
    input: &str,
) -> String {
    if let Some(reply) = story::respond(&mut ctx.story, validator, input) {
        return reply;
    }
    ctx.turn(input, validator, |ctx, lower| {
        knowledge::respond(ctx, lower)
            .or_else(|| ctx.sense_follow_up(lower, None))
            .unwrap_or_else(|| answer_turn(ctx, lexicon, validator, input, lower, None, None))
    })
}

fn answer_turn(
    ctx: &mut Context,
    lexicon: &Lexicon,
    validator: &Validator,
    input: &str,
    raw_lower: &str,
    memory: Option<&crate::memory::LongTermMemory>,
    graph: Option<&crate::concepts::ConceptGraph>,
) -> String {
    if let Some(reply) = inference::example(ctx, lexicon, graph, validator, raw_lower) {
        return reply;
    }
    // Rewrite only when the turn cannot stand on its own; a self-contained
    // input is passed through untouched.
    if let Some(reply) = ctx.elaborate(lexicon, raw_lower) {
        return reply;
    }
    let rewritten = ctx.resolve(raw_lower);
    let input = rewritten.as_deref().unwrap_or(input);
    let lower = normalize(input);

    if let Some(r) = conversation::respond(&lower) {
        return r;
    }
    // Use explicitly learned categories before a generic dictionary gloss.
    // Attribute them to the speaker, keeping the dictionary itself unchanged.
    if let (Some(store), Some(target)) = (memory, text::query_target(&lower)) {
        let facts = store.recall_relation(&target, &crate::memory::Relation::IsA);
        if !facts.is_empty() {
            ctx.set_topic(target);
            let claims: Vec<_> = facts.iter().take(5).map(|f| phrase_fact(f)).collect();
            return format!("You told me that {}.", claims.join(" and "));
        }
    }
    let target = text::query_target(&lower)
        .or_else(|| (!lower.contains(char::is_whitespace)).then(|| lower.clone()));
    if let Some(word) = target {
        if !matches!(lower.as_str(), "what is a can" | "what's a can") {
            if let Some(reply) = inference::lookup(ctx, lexicon, graph, &word) {
                return reply;
            }
        }
        if let Some(choice) = clarify::Choice::lookup(lexicon, &word, lower.starts_with("define ")) {
            if word == "can" && matches!(lower.as_str(), "what is a can" | "what's a can") {
                let prompt = ctx.ask_meaning(word, choice);
                return ctx.select_meaning("container").unwrap_or(prompt);
            }
            return ctx.ask_meaning(word, choice);
        }
    }
    // "What is a wolf?" — a short explanation, with the full dictionary entry
    // kept as the evidence for "why?". "define …" asks for the entry itself,
    // and the science tables keep their own answers.
    if !lower.starts_with("define ") {
        let target = text::query_target(&lower)
            .or_else(|| (!lower.contains(char::is_whitespace)).then(|| lower.clone()));
        // A phrase too: "a brown bear" is explained as a kind of bear
        // (`dictionary::explain` declines a phrase that is not one).
        if let Some(word) = target.filter(|w| !w.is_empty() && w.chars().all(|c| c.is_alphabetic() || c == '-' || c == ' ')) {
            if science::try_science(&word).is_none() {
                // "tell me about whales" → whale, as the fallback below does.
                let explained = dictionary::explain(lexicon, validator, &word, graph).or_else(|| {
                    singular_candidates(&word)
                        .into_iter()
                        .find_map(|sg| dictionary::explain(lexicon, validator, &sg, graph))
                });
                if let Some((short, full)) = explained {
                    remember_subject(ctx, &lower);
                    ctx.explanation = Some(full);
                    return short;
                }
            }
        }
    }
    if let Some(r) = answer(lexicon, input) {
        remember_subject(ctx, &lower);
        return r;
    }

    // Recognised as a factual/definitional question, but no knowledge-base hit:
    // say so plainly instead of falling through to grammar feedback (which would
    // wrongly critique the phrasing of a perfectly clear question). Restricted to
    // single-word topics so a trailing clause doesn't masquerade as a topic.
    if let Some(target) = text::query_target(&lower) {
        if !target.contains(' ') {
            // A plural mention should hit the singular entry ("tell me about
            // dogs" → dog) before giving up.
            for singular in singular_candidates(&target) {
                if !lexicon.define(&singular).is_empty() {
                    if let Some(r) = answer(lexicon, &lower.replace(&target, &singular)) {
                        ctx.set_topic(singular);
                        return r;
                    }
                }
            }
            return format!("I don't have an entry for \"{}\" yet.", target);
        }
        // A COORDINATED request where only some conjuncts are known ("define
        // courage and bravery" — "bravery" is a thesaurus synonym but not a
        // headword). Name what is missing instead of falling through to grammar
        // feedback, which would complain about the phrasing of a perfectly clear
        // request.
        let missing: Vec<String> = target
            .split(" and ")
            .flat_map(|p| p.split(" or "))
            .filter_map(text::clean_target)
            .filter(|t| !t.contains(' ') && lexicon.define(t).is_empty())
            .collect();
        if !missing.is_empty() {
            return format!(
                "I don't have an entry for {} yet.",
                missing
                    .iter()
                    .map(|m| format!("\"{m}\""))
                    .collect::<Vec<_>>()
                    .join(" or ")
            );
        }
    }

    let details = validator.validate(input);
    match details.result {
        ValidationResult::Valid | ValidationResult::Warning => {
            // The sense stage has an opinion about some grammatical sentences —
            // the subject can't perform the action, the object can't undergo it,
            // the recipient can't receive. Answering "Noted — a valid statement."
            // to "the rock sleeps" throws away the one thing this engine knows
            // that a parser alone does not.
            //
            // Statements only: an objection to a QUESTION reads as a
            // non-sequitur ("can a rock sleep?" is a sensible thing to ask), and
            // it comes before the reflective follow-up because an incoherent
            // claim is worth more than "Why do you like that?".
            if !is_interrogative(&lower, input) {
                if let Some(objection) = sense_objection_in(&details, input, memory) {
                    return objection;
                }
            }
            // An invented form ("I goed…", "the childrens…") is a mistake to
            // name, not an unfamiliar word — and it must be named BEFORE the
            // reflective follow-up, which answered "I goed to the store." with
            // "Tell me more about that." while "Yesterday I goed…" was corrected.
            if details.result == ValidationResult::Warning {
                if let Some(reply) = nonword_correction(&details) {
                    return reply;
                }
            }
            if let Some(follow_up) = conversation::reflect(without_aside(&lower)) {
                return with_typed_capitals(&follow_up, input);
            }
            // A QUESTION that reached this point is one no knowledge base could
            // answer. Replying "Noted — a valid statement." to it answers a
            // question with a remark about grammar, and does not even get the
            // sentence type right. Say plainly that the information is missing,
            // and name what IS available.
            //
            // The topic is only mentioned when the question actually REFERS to
            // it — see `refers_to_topic`. Anchoring every unanswerable question
            // to whatever was last discussed produced confidently absurd turns:
            // after "what is a chicken", asking "do you have the ability to
            // reason?" replied "I don't have that information about chicken".
            if is_interrogative(&lower, input) {
                // A passage LABEL ("the comparisons", "the story") names a
                // reader, not a thing "it" can point at; and a conditional
                // question names its own antecedent ("If a train leaves at
                // 3 pm …, when does IT arrive?" was answered about "the
                // comparisons" read two turns before).
                const LABELS: &[&str] = &["the comparisons", "the passage", "the story", "your plan"];
                let own_antecedent = lower.starts_with("if ");
                let topic = ctx
                    .topic()
                    .filter(|t| !own_antecedent && !LABELS.contains(t) && refers_to_topic(&lower, t))
                    .map(str::to_owned);
                return match topic {
                    Some(t) => format!("I don't know that about {t}. I could tell you what \"{t}\" means, though."),
                    None => dont_know(ctx),
                };
            }
            if details.result == ValidationResult::Warning {
                if let Some(reply) = name_unfamiliar(&details) {
                    return reply;
                }
            }
            acknowledge(&details.result, input)
                .unwrap_or_else(|| "Understood.".to_string())
        }
        ValidationResult::Error => {
            // An unparseable turn that is clearly a question gets the same
            // honest treatment rather than a grammar complaint — "who won the
            // world cup" is perfectly clear English this engine simply cannot
            // answer, and criticising its phrasing is wrong.
            if is_interrogative(&lower, input) {
                return dont_know(ctx);
            }
            // Several sentences reach the validator as ONE string (split_words
            // drops the full stops), so "Sam is happy. She smiled." was judged
            // as a single run-on and rejected. Judge each sentence on its own,
            // and when one fails, say WHICH — "that doesn't parse" about three
            // sentences leaves the user guessing.
            let sentences = lexicon_grammaticae::utils::split_sentences(input);
            if sentences.len() > 1 {
                let failed: Vec<&String> = sentences
                    .iter()
                    .filter(|s| validator.validate(s).result == ValidationResult::Error)
                    .collect();
                return match failed.as_slice() {
                    [] => acknowledge(&ValidationResult::Valid, input)
                        .unwrap_or_else(|| "Understood.".to_string()),
                    [one] => match explain_reject(&validator.validate(one).grammar_issues) {
                        Some(why) => format!("I followed most of that, but in “{}”: {why}", one.trim()),
                        None => format!(
                            "I followed most of that, but “{}” doesn't parse as a grammatical sentence.",
                            one.trim()
                        ),
                    },
                    _ => format!(
                        "{} of those {} sentences don't parse, starting with “{}”.",
                        failed.len(),
                        sentences.len(),
                        failed[0].trim()
                    ),
                };
            }
            // The validator often knows WHAT is wrong ("'him' is an object
            // pronoun used as the subject") and offers a correction. Saying only
            // "that doesn't parse" threw both away.
            if let Some(reply) = explain_reject(&details.grammar_issues) {
                return reply;
            }
            "Hmm — that doesn't parse as a grammatical sentence. Try rephrasing it?".to_string()
        }
    }
}

/// A reject explained in the validator's own words: the first diagnosis, then
/// its suggested correction when there is one. None when it gave no reason.
pub(super) fn explain_reject(issues: &[String]) -> Option<String> {
    let (fixes, reasons): (Vec<&String>, Vec<&String>) =
        issues.iter().partition(|i| i.starts_with("Did you mean"));
    let reason = reasons.first()?;
    let mut reply = format!("That doesn't look right: {}.", reason.trim_end_matches('.'));
    if let Some(fix) = fixes.first() {
        reply.push(' ');
        reply.push_str(fix);
    }
    Some(reply)
}

/// "“childrens” isn't a word — “children” is already plural."
pub(super) fn double_plural(word: &str) -> Option<String> {
    let plural = lexicon_grammaticae::lexicon::correct_double_plural(word)?;
    Some(format!("“{word}” isn't a word — “{plural}” is already plural."))
}

/// "I follow, though some words are unfamiliar." — but WHICH. The words the
/// resolver could not tag, in sentence order, at most three.
fn unknown_words(details: &lexicon_grammaticae::validator::ValidationDetails) -> Vec<&str> {
    let mut unknown: Vec<&str> = Vec::new();
    for (w, t) in details.words.iter().zip(&details.tags) {
        if *t == lexicon_grammaticae::lexicon::WordType::Unknown && !unknown.contains(&w.as_str()) {
            unknown.push(w);
        }
    }
    unknown
}

/// An unknown word that is an INVENTED form of a known one — an invented past
/// ("goed") or a double plural ("childrens") — named with its real form.
fn nonword_correction(details: &lexicon_grammaticae::validator::ValidationDetails) -> Option<String> {
    let unknown = unknown_words(details);
    if let Some((w, (base, past))) = unknown
        .iter()
        .find_map(|w| lexicon_grammaticae::lexicon::correct_invented_past(w).map(|c| (*w, c)))
    {
        return Some(format!("“{w}” isn't a word — the past of “{base}” is “{past}”."));
    }
    unknown.iter().find_map(|w| double_plural(w))
}

fn name_unfamiliar(details: &lexicon_grammaticae::validator::ValidationDetails) -> Option<String> {
    if let Some(why) = nonword_correction(details) {
        return Some(why);
    }
    let unknown = unknown_words(details);
    let quoted: Vec<String> = unknown.iter().take(3).map(|w| format!("“{w}”")).collect();
    match quoted.as_slice() {
        [] => None,
        [one] => Some(format!("I follow, though I don't know the word {one}.")),
        many => Some(format!(
            "I follow, though I don't know the words {}.",
            many.join(", ")
        )),
    }
}

/// Whether a question is actually ABOUT the current topic: it either names the
/// topic outright, or refers back with a pro-form. Without this test the
/// unanswerable-question reply anchors to whatever was last looked up, however
/// unrelated the question is.
fn refers_to_topic(lower: &str, topic: &str) -> bool {
    const PRO_FORMS: &[&str] = &[
        "it", "its", "it's", "that", "this", "they", "them", "those", "these", "one",
    ];
    lower
        .split_whitespace()
        .map(|w| w.trim_matches(|c: char| !c.is_alphanumeric() && c != '\''))
        .any(|w| w == topic || PRO_FORMS.contains(&w))
}

/// Whether the turn is a question — by sentence-initial interrogative word or
/// subject-auxiliary inversion, not merely by a trailing "?". Users routinely
/// drop the question mark in chat, and the engine was treating those as
/// statements.
fn is_interrogative(lower: &str, raw: &str) -> bool {
    if raw.trim_end().ends_with('?') {
        return true;
    }
    // An EXCLAMATIVE opens on a wh-word too: "What a beautiful day it is!",
    // "How kind of you!". It was answered as an unanswerable question about
    // whatever the last topic was. "What a/an" never asks anything; any other
    // wh-opener ending in "!" is exclaiming, not asking.
    if lower.starts_with("what a ") || lower.starts_with("what an ") || raw.trim_end().ends_with('!') {
        return false;
    }
    // A modal followed immediately by a finite predicate is a name
    // here ("Will is a pilot", "May has a dog"). Explicit question
    // punctuation still takes priority above.
    let mut words = lower.split_whitespace();
    if matches!(words.next(), Some("will" | "may"))
        && matches!(words.next(), Some("is" | "was" | "has" | "had" | "does" | "did"))
    {
        return false;
    }
    // An inverted CONDITIONAL is a statement: "Had I known, I would have
    // come.", "Were it true, …", "Should you need help, …" — the inversion
    // opens a clause that a comma then closes. It was answered "That parses
    // fine, but I can't answer it."
    if matches!(lower.split_whitespace().next(), Some("had" | "were" | "should"))
        && raw.contains(',')
        && raw.trim_end().ends_with('.')
    {
        return false;
    }
    const OPENERS: &[&str] = &[
        "who", "what", "when", "where", "why", "how", "which", "whose", "whom",
        "is", "are", "was", "were", "am", "do", "does", "did", "can", "could",
        "will", "would", "should", "shall", "may", "might", "has", "have", "had",
    ];
    lower
        .split_whitespace()
        .next()
        .is_some_and(|w| OPENERS.contains(&w))
}

/// Try to answer `input` from the knowledge bases. Returns the reply text, or
/// None when the input isn't a recognised query this engine can answer.
/// Singular candidates for a plural surface form ("dogs" → dog, "stories" →
/// story), most-specific rule first. Empty when the word doesn't look plural.
fn singular_candidates(word: &str) -> Vec<String> {
    let mut out = Vec::new();
    if let Some(stem) = word.strip_suffix("ies") {
        out.push(format!("{stem}y"));
    }
    if let Some(stem) = word.strip_suffix("es") {
        out.push(stem.to_string());
    }
    if let Some(stem) = word.strip_suffix('s') {
        out.push(stem.to_string());
    }
    out
}

/// The part of [`answer`] the engine COMPUTES rather than looks up: arithmetic,
/// algebra, calculus, and the truth of a numeric claim.
///
/// Split out because the two kinds of answer deserve different treatment by a
/// caller that also has a language model. A computed answer is EXACT — the CAS
/// derived it — so it is the answer, and asking a model to paraphrase it can
/// only make it worse. A looked-up answer is prose, and a model phrasing it is
/// an improvement. See `lexi_test::tools`.
///
/// Deliberately takes no `Lexicon`: nothing on this path consults one, and
/// requiring it would suggest the result depends on the vocabulary loaded.
pub fn computed(input: &str) -> Option<String> {
    let lower = normalize(input);
    if lower.is_empty() {
        return None;
    }
    math::try_math(&lower)
}

pub fn answer(lexicon: &Lexicon, input: &str) -> Option<String> {
    let lower = normalize(input);
    if lower.is_empty() {
        return None;
    }

    // 1. Arithmetic / algebra. Shared with `computed`, which is this step alone.
    if let Some(ans) = math::try_math(&lower) {
        return Some(ans);
    }

    // 2. Synonyms / antonyms ("a synonym for happy", "the opposite of bold").
    if let Some((rel, target)) = text::thesaurus_query(&lower) {
        return Some(dictionary::relation_answer(lexicon, rel, &target));
    }

    // 3. A BARE topic word: "courage", "helium". In a conversation a lone
    //    content word is a lookup request, and it is not a sentence either — the
    //    old reply, "Noted — a valid statement.", was wrong on both counts.
    //    Social one-word turns ("hello", "thanks", "ok") never reach here; they
    //    are answered by `conversation::respond` first.
    if !lower.contains(char::is_whitespace) {
        if let Some(ans) = science::try_science(&lower) {
            return Some(ans);
        }
        if let Some(ans) = dictionary::try_definition(lexicon, &lower) {
            return Some(ans);
        }
    }

    // 4. Factual / definitional.
    if let Some(target) = text::query_target(&lower) {
        if let Some(ans) = lookup_one(lexicon, &target) {
            return Some(ans);
        }
        // A COORDINATED query asks about several things at once: "what is a dog
        // and a cat", "define courage and bravery". Answering only the last one
        // — which is what the head-word rule did before the noun-phrase guard —
        // silently drops half the question, so answer every conjunct that
        // resolves.
        if let Some(ans) = lookup_coordinated(lexicon, &target) {
            return Some(ans);
        }
    }
    None
}

/// A single subject looked up in either knowledge base.
fn lookup_one(lexicon: &Lexicon, target: &str) -> Option<String> {
    science::try_science(target).or_else(|| dictionary::try_definition(lexicon, target))
}

/// Answer a coordinated query by looking up each conjunct. Returns None unless
/// at least two conjuncts resolve, so a phrase that merely contains "and" is
/// not mistaken for a list.
fn lookup_coordinated(lexicon: &Lexicon, target: &str) -> Option<String> {
    let parts: Vec<&str> = target
        .split(|_c| false)
        .flat_map(|s| s.split(" and "))
        .flat_map(|s| s.split(" or "))
        .collect();
    if parts.len() < 2 {
        return None;
    }
    let answers: Vec<String> = parts
        .iter()
        .filter_map(|p| text::clean_target(p))
        .filter_map(|t| lookup_one(lexicon, &t))
        .collect();
    if answers.len() < 2 {
        return None;
    }
    Some(answers.join("\n\n"))
}

/// Record what the just-answered turn was ABOUT, so the next turn can refer
/// back to it with "it", "an antonym", or a bare continuation. Both query shapes
/// are checked, since a thesaurus question ("a synonym for happy") sets the
/// topic just as a definitional one does.
fn remember_subject(ctx: &mut Context, lower: &str) {
    if let Some((rel, target)) = text::thesaurus_query(lower) {
        ctx.set_topic(target);
        ctx.set_relation(rel);
        return;
    }
    if let Some(target) = text::query_target(lower) {
        ctx.set_topic(target);
        return;
    }
    // A BARE topic word carries no frame for the extractors to match, but it is
    // just as much the subject of the turn ("courage" -> topic "courage").
    if !lower.contains(char::is_whitespace) {
        ctx.set_topic(lower);
    }
}

/// A short conversational acknowledgment for a validated (non-query) sentence.
/// Returns None for errors — the validator already explains those.
/// Lexi's wording for a SEMANTIC objection to a sentence that parsed cleanly.
///
/// Grammar and sense are separate verdicts — the sentence really is well formed,
/// so the reply says so before objecting, rather than implying it was bad
/// English. Returns None whenever the checker has no opinion, which is its usual
/// state: it is deliberately precision-first, so silence means "nothing I can
/// concretely fault", not "this is fine".
pub fn sense_objection(details: &ValidationDetails) -> Option<String> {
    let sense = details.sense.as_ref()?;
    if sense.plausible || sense.violations.is_empty() {
        return None;
    }
    let mut reasons: Vec<&str> = Vec::new();
    for v in &sense.violations {
        // The same clause can be faulted twice over (subject AND object); saying
        // it once is enough.
        if !reasons.contains(&v.as_str()) {
            reasons.push(v);
        }
    }
    Some(format!(
        "That's grammatical, but it doesn't add up: {}.",
        join_clauses(&reasons)
    ))
}

/// [`sense_objection`], unless the word it faults is a NAME the user taught.
/// "I have a dog named Biscuit." then "Biscuit likes to chase squirrels."
/// drew "'biscuit' (inanimate) can't 'like'": the checker reads the word, and
/// the word is a food. A taught name says which thing it is, so an objection
/// about the word is about the wrong thing and is withheld.
pub fn sense_objection_in(
    details: &ValidationDetails,
    input: &str,
    memory: Option<&crate::memory::LongTermMemory>,
) -> Option<String> {
    let objection = sense_objection(details)?;
    let sense = details.sense.as_ref()?;
    // Written AS a name — capitalised where it was typed — so "The biscuit
    // likes to sing." is still about the food.
    let as_name = |name: &str| {
        input.split(|c: char| !c.is_alphanumeric() && c != '\'')
            .any(|w| w.eq_ignore_ascii_case(name) && w.starts_with(char::is_uppercase))
    };
    let taught = |v: &String| {
        memory.is_some_and(|m| {
            m.facts().iter().any(|f| {
                f.relation == crate::memory::Relation::HasName
                    && v.contains(&format!("'{}'", f.object.to_lowercase()))
                    && as_name(&f.object)
            })
        })
    };
    (!sense.violations.iter().any(taught)).then_some(objection)
}

/// A soft aside for a sentence the checker finds ODD but not wrong — the
/// `notes` the coherence stage attaches when it will not object.
///
/// Deliberately NOT part of [`sense_objection`], and never returned in its
/// place. An objection REPLACES the reply and stops Lexi believing the
/// statement; a misgiving must do neither, or the distinction the checker works
/// to maintain — odd is not wrong — is thrown away at the last moment. "The dog
/// ate the theorem." is still learned, still answered, and merely remarked on.
///
/// The `!plausible` guard is belt-and-braces: notes and violations are
/// currently disjoint by construction (a note is only attached where the hard
/// check stayed silent), so no sentence has both today. It is here so that
/// stops being an accident if a future check ever attaches both.
pub fn sense_misgiving(details: &ValidationDetails) -> Option<String> {
    let sense = details.sense.as_ref()?;
    if !sense.plausible || sense.notes.is_empty() {
        return None;
    }
    let mut reasons: Vec<&str> = Vec::new();
    for n in &sense.notes {
        if !reasons.contains(&n.as_str()) {
            reasons.push(n);
        }
    }
    Some(format!("Odd, but I'll take it: {}.", join_clauses(&reasons)))
}

/// "a", "a and b", "a, b and c" — for stitching violations into one sentence.
fn join_clauses(parts: &[&str]) -> String {
    match parts {
        [] => String::new(),
        [one] => one.to_string(),
        [rest @ .., last] => format!("{} and {}", rest.join(", "), last),
    }
}

/// Whether `reply` is a LAST RESORT: the rule pipeline recognised nothing and
/// could only remark that the input was grammatical. Those are the turns the
/// hybrid hands to Lingua (`social::phrase`). The unfamiliar-words reply is
/// deliberately absent — unknown words are exactly where a model's guess is
/// worth least — and so is the parse failure, since an ungrammatical turn is
/// answered about its grammar.
/// A question nothing could answer. Plainly said, and the list of what Lexi
/// CAN do only the first time in a conversation — repeated on every miss, it
/// read like an error message. Later misses vary the wording.
fn dont_know(ctx: &mut Context) -> String {
    ctx.misses += 1;
    match ctx.misses {
        1 => "I don't know that one. I'm best with arithmetic, word meanings, the periodic table and particle physics.".into(),
        n => ["I'm afraid I don't know.", "I don't know that one.", "That one is beyond me, I'm afraid."][n % 3].into(),
    }
}

pub fn is_last_resort(reply: &str) -> bool {
    matches!(
        reply,
        "Noted — a valid statement." | "That's a well-formed question." | "A valid exclamation!" | "Understood."
    )
}

pub fn acknowledge(result: &ValidationResult, input: &str) -> Option<String> {
    let tail = input.trim_end();
    let is_question = tail.ends_with('?');
    let is_exclamation = tail.ends_with('!');
    match result {
        ValidationResult::Valid if is_question => Some("That's a well-formed question.".to_string()),
        ValidationResult::Valid if is_exclamation => Some("A valid exclamation!".to_string()),
        ValidationResult::Valid => Some("Noted — a valid statement.".to_string()),
        ValidationResult::Warning => {
            Some("I follow, though some words are unfamiliar.".to_string())
        }
        ValidationResult::Error => None,
    }
}

/// Lowercase and drop trailing sentence punctuation for matching.
/// The kind that makes `w` an activity in the concept graph ("sport"),
/// taught facts included: "Archery is a sport." makes archery one.
pub fn activity_kind(graph: &crate::concepts::ConceptGraph, w: &str) -> Option<String> {
    const KINDS: &[&str] = &["sport", "game", "hobby", "activity", "pastime", "recreation", "exercise"];
    graph.ancestors(w).into_iter().find(|a| KINDS.contains(&a.as_str()))
}

/// The turn with a vocative "Lexi" taken out, or None if there is none.
fn without_address(input: &str) -> Option<String> {
    let t = input.trim();
    let end = t.trim_end_matches(['.', '!', '?']);
    let mark = &t[end.len()..];
    for tail in [", Lexi", ", lexi"] {
        if let Some(rest) = end.strip_suffix(tail) {
            if !rest.trim().is_empty() {
                return Some(format!("{}{mark}", rest.trim_end()));
            }
        }
    }
    for head in ["Lexi, ", "lexi, "] {
        if let Some(rest) = t.strip_prefix(head) {
            if !rest.trim().is_empty() {
                let mut c = rest.chars();
                return c.next().map(|f| f.to_uppercase().chain(c).collect());
            }
        }
    }
    None
}

/// "What is X like?" / "What's X like?" -> X. Not "what does it look like"
/// or "what would you like" — only the copula frame, and X must be a noun
/// phrase of at most four words.
fn described(input: &str) -> Option<String> {
    let lower = normalize(input).replace("what's ", "what is ");
    let x = lower.strip_prefix("what is ")?.trim_end_matches(['?', '.']).strip_suffix(" like")?.trim();
    (!x.is_empty() && x.split_whitespace().count() <= 4).then(|| x.to_string())
}

/// "I'm worn out, honestly." — a trailing comment on the SPEAKER'S candour
/// is not part of what they are. Echoed, it became "Why are you worn out,
/// honestly?", which reads as Lexi doubting them.
fn without_aside(lower: &str) -> &str {
    const ASIDES: &[&str] = &[
        "honestly", "frankly", "seriously", "actually", "truthfully", "basically",
        "literally", "though", "anyway", "i guess", "i think", "to be honest",
    ];
    let t = lower.trim_end_matches(['.', '!']);
    ASIDES
        .iter()
        .find_map(|a| t.strip_suffix(a).and_then(|r| r.trim_end().strip_suffix(',')))
        .map(str::trim_end)
        .unwrap_or(lower)
}

/// Put back the capitals the user typed mid-sentence ("my trip to Lisbon"):
/// echoes are built from the lowercased turn and came back as "lisbon".
/// The first word of the input carries a sentence capital, not a name's, so
/// it is not evidence.
fn with_typed_capitals(reply: &str, input: &str) -> String {
    let clean = |w: &str| w.trim_matches(|c: char| !c.is_alphanumeric()).to_string();
    // A capital that only opens a sentence says nothing about the word:
    // "The cat stayed there." must not turn a later "the cat" into "The cat".
    let tokens: Vec<&str> = input.split_whitespace().collect();
    let capitals: Vec<String> = (1..tokens.len())
        .filter(|&i| !tokens[i - 1].ends_with(['.', '!', '?']))
        .map(|i| clean(tokens[i]))
        .filter(|w| w.starts_with(char::is_uppercase) && w != "I")
        .collect();
    reply
        .split(' ')
        .map(|w| {
            let core = clean(w);
            match capitals.iter().find(|c| c.eq_ignore_ascii_case(&core) && **c != core) {
                Some(c) => w.replacen(&core, c, 1),
                None => w.to_string(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// Strip quotation marks that wrap a single word: `"big"`, `“big”`, `'big'`.
/// None when there is nothing to strip.
fn unquote_single_words(input: &str) -> Option<String> {
    let quote = |c: char| matches!(c, '"' | '“' | '”' | '\'' | '‘' | '’');
    let mut changed = false;
    let out: Vec<String> = input
        .split(' ')
        .map(|tok| {
            let core = tok.trim_end_matches(|c: char| matches!(c, '?' | '.' | '!' | ','));
            let tail = &tok[core.len()..];
            let first = core.chars().next();
            let last = core.chars().last();
            if core.chars().count() > 2
                && first.is_some_and(quote)
                && last.is_some_and(quote)
                && core.chars().filter(|c| quote(*c)).count() == 2
            {
                let inner: String = core.chars().skip(1).take(core.chars().count() - 2).collect();
                if inner.chars().all(|c| c.is_alphabetic() || c == '-') {
                    changed = true;
                    return format!("{inner}{tail}");
                }
            }
            tok.to_string()
        })
        .collect();
    changed.then(|| out.join(" "))
}

fn normalize(input: &str) -> String {
    input
        .trim()
        .trim_end_matches(['?', '.', '!', ' '])
        .trim()
        .to_lowercase()
}

#[cfg(test)]
mod computed_tests {
    use super::*;

    /// `computed` is a WINDOW onto `answer`, not a second implementation. If the
    /// two ever disagree, a caller routing on `computed` gets one answer and a
    /// caller routing on `answer` gets another for the same question — which is
    /// exactly the sort of split that makes a tool layer untrustworthy.
    #[test]
    fn everything_computed_is_what_answer_would_have_said() {
        let lexicon = Lexicon::new();
        for q in [
            "2 + 2",
            "What is 2 + 2?",
            "12 times 12",
            "sqrt(16)",
            "derivative of x^2",
            "solve x + 3 = 7",
            "2 + 2 = 5",
        ] {
            let c = computed(q).unwrap_or_else(|| panic!("{q:?} should compute"));
            assert_eq!(Some(c), answer(&lexicon, q), "{q:?}");
        }
    }

    /// A definition is not a computation. Routing a lookup through the exact
    /// path would hand the model's job to a prose template.
    #[test]
    fn a_lookup_is_not_computed() {
        for q in ["What is a dog?", "helium", "a synonym for happy", "hello"] {
            assert_eq!(computed(q), None, "{q:?}");
        }
    }
}
