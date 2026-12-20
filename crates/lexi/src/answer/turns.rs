//! A TURN is not a SENTENCE — the `lexi` side of the rule `lexi_test` learned
//! first (`lexi_test::split_turn`).
//!
//! What a person types in one go routinely holds several moves: a greeting and
//! an introduction ("Hello! My name is Sam."), or a story and the question
//! about it ("Mary went to the kitchen. … Where is the apple?"). The pipeline
//! behind `reply_with_mind` answers ONE move per call — the passage readers
//! claim a statement turn, the question frames claim a question turn — so a
//! turn holding both was claimed by neither and judged as one long string.
//!
//! The split is deliberately conservative, because it runs on every turn and a
//! splitter that fragments ordinary input is worse than the bug it fixes:
//!
//! - a single sentence is passed through untouched;
//! - leading SOCIAL sentences (greetings, thanks) are answered on their own;
//! - a trailing QUESTION is split from the statements before it, and those
//!   statements stay TOGETHER, because a passage is read as a whole;
//! - anything else is passed through whole, exactly as before.

use lexicon_grammaticae::utils::split_sentences;
use lexicon_grammaticae::validator::Validator;
use lexicon_grammaticae::Lexicon;

use super::{conversation, is_interrogative, normalize, reply_with_mind, Context, Mind};

/// Reply to everything the user typed in one turn.
pub fn reply_to_turn(
    ctx: &mut Context,
    mind: &mut Mind,
    lexicon: &Lexicon,
    validator: &Validator,
    input: &str,
) -> String {
    use lexicon_dialogos::Move;
    // A page or a document is read for its words, not its tags. The label
    // ("Read passage:") is kept; only what follows it is unmarked.
    let unmarked;
    let input = if lexicon_hermeneia::markup::has_markup(input) {
        unmarked = match input.split_once(':').filter(|(l, _)| l.trim().eq_ignore_ascii_case("read passage")) {
            Some((label, body)) => format!("{label}: {}", lexicon_hermeneia::markup::as_turn(body)),
            None => lexicon_hermeneia::markup::as_turn(input),
        };
        unmarked.as_str()
    } else {
        input
    };
    // A pasted article or page is too long to be a chat message: read it as
    // a passage. Judged as one sentence it took minutes, or was answered by
    // whichever small-talk phrase it happened to contain.
    let labelled;
    let input = if input.len() > 16384 && !input.contains(" (A) ") && super::reading::explicit_passage(input).is_none() {
        labelled = format!("Read passage: {input}");
        labelled.as_str()
    } else {
        input
    };
    let lower = normalize(input);
    if matches!(lower.as_str(), "how sure are you" | "how confident are you") {
        if let Some(basis) = ctx.confidence {
            return basis.explain();
        }
    }
    if !matches!(lower.as_str(), "why" | "how do you know" | "explain that") {
        ctx.confidence = None;
    }
    let control = lexicon_dialogos::classify(&lower);
    if !ctx.in_story() {
        if lower == "clear this conversation" {
            ctx.side_topics.clear();
            ctx.active_side = None;
        }
        if lower == "save thread" {
            let (Some(name), Some(side)) = (&ctx.active_side, &ctx.detour) else {
                return "Switch to a named thread first.".into();
            };
            return if mind.memory_mut().set_thread(name, Some(side.snapshot())) {
                format!("Saved a snapshot of {name}. Say “save thread” again to update it.")
            } else {
                "I couldn't save that thread. You can keep four saved threads.".into()
            };
        }
        if let Some(name) = lower.strip_prefix("forget saved thread ") {
            return if mind.memory_mut().set_thread(name, None) {
                format!("Removed the saved snapshot of {name}.")
            } else {
                "No saved thread by that name.".into()
            };
        }
        if lower == "list saved threads" {
            let names = mind.memory().threads.keys().cloned().collect::<Vec<_>>();
            return if names.is_empty() {
                "No saved threads.".into()
            } else {
                format!("Saved threads include {}.", names.join(", "))
            };
        }
        if lower == "list threads" {
            let mut names: Vec<_> = ctx.side_topics.keys().cloned().collect();
            names.extend(ctx.active_side.clone());
            names.sort();
            names.insert(0, "main".into());
            return format!("Conversation threads include {}.", names.join(", "));
        }
        if lower == "close thread" {
            if let Some(name) = ctx.active_side.take() {
                ctx.detour = None;
                return format!("Closed {name}. We're back in the main conversation.");
            }
            return "There is no active named thread to close.".into();
        }
        if let Some(name) = lexicon_dialogos::side_topic(&lower) {
            if ctx.detour.is_some() && ctx.active_side.is_none() {
                return "End the detour before switching threads.".into();
            }
            if name == "main" && ctx.active_side.is_none() {
                return "We're already in the main conversation.".into();
            }
            if name != "main" && ctx.active_side.as_deref() != Some(name)
                && !ctx.side_topics.contains_key(name)
                && ctx.side_topics.len() + usize::from(ctx.active_side.is_some()) >= 4
            {
                return "Four temporary threads are open. Switch to one and say “close thread” first.".into();
            }
            if let Some(old) = ctx.active_side.take() {
                if let Some(side) = ctx.detour.take() {
                    ctx.side_topics.insert(old, side);
                }
            }
            if name == "main" {
                return "We're back in the main conversation.".into();
            }
            let mut restored = false;
            let side = ctx
                .side_topics
                .remove(name)
                .or_else(|| {
                    let t = mind.memory().threads.get(name)?;
                    restored = true;
                    Some(Box::new(Context::from_snapshot(t, validator)))
                })
                .unwrap_or_default();
            ctx.active_side = Some(name.into());
            let prompt = side.last_reply.clone();
            ctx.detour = Some(side);
            if restored {
                if let Some(prompt) = prompt {
                    return format!("Restored {name}. {prompt}");
                }
                return format!("Restored {name}. Say “save thread” to keep changes.");
            }
            return format!("We're in the temporary thread {name}.");
        }
        if matches!(control, Move::Resume) {
            if let Some(name) = ctx.active_side.take() {
                if let Some(side) = ctx.detour.take() {
                    ctx.side_topics.insert(name, side);
                    return "We're back in the main conversation.".into();
                }
            }
        }
        match control {
            Move::Pause if ctx.detour.is_some() => {
                return "We're already on a detour. Say “end detour” to return.".into();
            }
            Move::Pause => {
                ctx.detour = Some(Box::new(Context::new()));
                return "I'll hold our place. This detour is temporary. Say “end detour” to return.".into();
            }
            Move::Resume if ctx.detour.take().is_some() => {
                let reminder = ctx
                    .lesson
                    .pending_prompt(mind.memory().lessons())
                    .or_else(|| ctx.pending_prompt())
                    .or_else(|| ctx.topic().map(|n| format!("We were discussing {n}.")))
                    .unwrap_or_else(|| "Where would you like to pick up?".into());
                return format!("We're back. {reminder}");
            }
            Move::Resume => return "There's no paused conversation.".into(),
            Move::RepeatPrompt if ctx.detour.is_none() => {
                if let Some(prompt) = ctx.lesson.pending_prompt(mind.memory().lessons()) {
                    return prompt;
                }
            }
            _ => {}
        }
        if lower == "clear this conversation" {
            ctx.detour = None;
        } else if let Some(side) = ctx.detour.as_deref_mut() {
            if lower.starts_with("remember ")
                || lower.starts_with("forget ")
                || lower.starts_with(':')
            {
                return "End the detour before changing your saved conversation.".into();
            }
            // This route has no mutable access to Mind. Dropping the side
            // context discards its questions, claims, focus and explanations.
            return super::reply_in_context(side, lexicon, validator, input);
        }
    }
    // Keep the options together even when the stem ends in a question mark.
    if let Some(reply) = ctx.multiple_choice(input, validator, mind) {
        return reply;
    }
    if let Some(target) = grammar_check_request(input) {
        return judge_sentence(validator, &target);
    }
    if let Some(story) = conditional_word_problem(input) {
        return reply_to_turn(ctx, mind, lexicon, validator, &story);
    }
    let parts: Vec<String> = split_sentences(input)
        .into_iter()
        .flat_map(|p| split_greeting(&p))
        .map(|p| without_lead_in(&p))
        .flat_map(|p| split_introduction(&p))
        .collect();
    if parts.len() < 2 {
        if let Move::Aside(q) = control {
            // A side question gets no mutable access to the active profile.
            let mut scratch = Context::new();
            if let Some(topic) = ctx.topic() {
                scratch.set_topic(topic);
            }
            return super::reply_in_context(&mut scratch, lexicon, validator, &format!("{q}?"));
        }
        // One part, but rewritten (a lead-in peeled): answer what remains.
        if let [only] = parts.as_slice() {
            if split_sentences(input).first().is_some_and(|s| s.trim() != only.trim()) {
                return reply_with_mind(ctx, mind, lexicon, validator, only);
            }
        }
        return reply_with_mind(ctx, mind, lexicon, validator, input);
    }

    let mut replies = Vec::new();
    let mut rest: &[String] = &parts;

    // "Hello! My name is Sam." — the greeting is a move of its own. When more
    // follows, only its first sentence is kept ("Hello!"), since the canned
    // invitation to ask something reads oddly before an answer.
    while rest.len() > 1 && is_social(&rest[0]) {
        let reply = reply_with_mind(ctx, mind, lexicon, validator, &rest[0]);
        replies.push(first_sentence(&reply).to_string());
        rest = &rest[1..];
    }
    // "Can you help me with some math? What is 15 percent of 80?" — the
    // request is answered by answering what follows it. Replying to it alone
    // printed the help text and dropped the question.
    while rest.len() > 1 && is_help_request(&rest[0]) {
        rest = &rest[1..];
    }
    // An introduction is a move of its own as well: "I'm Priya. I work as a
    // nurse." must not be read as a two-sentence passage about Priya.
    while rest.len() > 1 && is_introduction(&rest[0]) {
        replies.push(reply_with_mind(ctx, mind, lexicon, validator, &rest[0]));
        rest = &rest[1..];
    }

    // "I'm a teacher. I live in Chicago." — statements ABOUT THE SPEAKER are
    // facts to keep, one each, not a passage to read: glued together they
    // drew "Why are you a teacher. you live in chicago?" and neither was kept.
    if rest.len() > 1 && rest.iter().all(|p| about_speaker(p)) {
        for p in rest {
            replies.push(reply_with_mind(ctx, mind, lexicon, validator, p));
        }
        return replies.join("\n");
    }
    let asks = |s: &String| is_interrogative(&normalize(s), s);
    match rest.split_last() {
        Some((question, passage))
            if !passage.is_empty() && asks(question) && !passage.iter().any(asks) =>
        {
            let setup = passage.join(" ");
            // Resolve self-contained questions before the statement handler can
            // save an exercise as a personal fact or a transfer as a real event.
            let whole = format!("{setup} {question}");
            if super::reading::count_question(&setup, &normalize(question))
                || super::social::reading_slots(&whole).is_some()
            {
                replies.push(reply_with_mind(ctx, mind, lexicon, validator, &whole));
                return replies.join("\n");
            }
            let read = reply_with_mind(ctx, mind, lexicon, validator, &setup);
            if !is_acknowledgement(&read) {
                replies.push(read);
            }
            replies.push(reply_with_mind(ctx, mind, lexicon, validator, question));
        }
        _ => replies.push(reply_with_mind(ctx, mind, lexicon, validator, &rest.join(" "))),
    }
    replies.join("\n")
}

/// "Can you help me with some math?" / "I need help with a word." — a request
/// whose content is the next sentence.
fn is_help_request(sentence: &str) -> bool {
    let lower = normalize(sentence);
    lower.split_whitespace().count() <= 8
        && ["can you help", "could you help", "would you help", "will you help", "i need help",
            "help me"]
            .iter()
            .any(|p| lower.starts_with(p))
}

/// "Is this sentence correct: me and him went to the store?" — the sentence
/// after the colon is the thing to judge, not a question to answer. Without
/// this the whole turn was taken for a question nothing could answer.
fn grammar_check_request(input: &str) -> Option<String> {
    // 'Is "The childrens are playing." correct?' — the quoted sentence sits
    // INSIDE the question.
    if let Some(inner) = quoted_inside_check(input) {
        return finish_target(inner, true);
    }
    let (head, target) = input.split_once(':')?;
    let head = normalize(head);
    // A polite opener asks the same thing: "Can you check this sentence: …".
    let head = ["can you ", "could you ", "would you ", "please "]
        .iter()
        .find_map(|p| head.strip_prefix(p))
        .unwrap_or(&head)
        .trim_end_matches(" please")
        .trim()
        .to_string();
    let asks = ["is this sentence correct", "is this correct", "is this grammatical",
        "is this sentence grammatical", "is this right", "is this sentence right",
        "check this sentence", "check this", "is it correct to say", "is it grammatical to say",
        "check this sentence for me", "check this for me", "check my sentence", "check my grammar"];
    if !asks.iter().any(|a| head == *a) {
        return None;
    }
    // The question mark belongs to the REQUEST: it sits outside the quotes
    // (`"…"?`) or, unquoted, at the end. A quoted question keeps its own.
    let quote = |c: char| matches!(c, '"' | '“' | '”' | '\'');
    let mut target = target.trim();
    if target.strip_suffix('?').is_some_and(|t| t.ends_with(quote)) {
        target = &target[..target.len() - 1];
    }
    let quoted = target.starts_with(quote) || target.ends_with(quote);
    finish_target(target, quoted)
}

/// `Is "…" correct?` / `Is "…" grammatical?` — the quoted sentence.
fn quoted_inside_check(input: &str) -> Option<&str> {
    let t = input.trim();
    let rest = t.strip_prefix("Is ").or_else(|| t.strip_prefix("is "))?;
    let rest = rest.trim_end_matches('?').trim_end();
    let quote = |c: char| matches!(c, '"' | '“' | '”');
    let rest = ["correct", "grammatical", "right", "proper english", "good english"]
        .iter()
        .find_map(|w| rest.strip_suffix(w))?
        .trim_end();
    (rest.starts_with(quote) && rest.ends_with(quote) && rest.chars().count() > 2).then(|| rest.trim_matches(quote))
}

fn finish_target(target: &str, quoted: bool) -> Option<String> {
    let quote = |c: char| matches!(c, '"' | '“' | '”' | '\'');
    let mut target = target.trim_matches(quote).trim();
    if !quoted {
        target = target.strip_suffix('?').unwrap_or(target).trim();
    }
    if target.split_whitespace().count() < 2 {
        return None;
    }
    let mut chars = target.chars();
    let first = chars.next()?;
    let body: String = first.to_uppercase().chain(chars).collect();
    Some(if body.ends_with(['.', '!', '?']) { body } else { format!("{body}.") })
}

/// The verdict on a sentence the user asked about, in the validator's words.
fn judge_sentence(validator: &Validator, sentence: &str) -> String {
    use lexicon_grammaticae::validator::ValidationResult;
    let details = validator.validate(sentence);
    if matches!(details.result, ValidationResult::Valid) {
        return format!("Yes — “{sentence}” is grammatical.");
    }
    if let Some(why) = details.words.iter().find_map(|w| super::double_plural(w)) {
        return format!("No — {why}");
    }
    match super::explain_reject(&details.grammar_issues) {
        Some(why) => format!("No. {why}"),
        None => format!("No — “{sentence}” doesn't parse as a grammatical sentence."),
    }
}

/// "If I have 12 apples and give 5 to my sister, how many do I have left?" —
/// a word problem told in ONE sentence. The ledger reader reads a passage,
/// so the condition becomes its sentences ("I have 12 apples. I give 5 to my
/// sister.") and the question follows. Only for a pronoun subject, whose
/// coordinated verbs share it, and only before how many/how much.
fn conditional_word_problem(input: &str) -> Option<String> {
    let body = input.trim();
    let rest = body.strip_prefix("If ").or_else(|| body.strip_prefix("if "))?;
    let (condition, question) = rest.split_once(", ")?;
    let q = question.trim();
    if !(q.starts_with("how many") || q.starts_with("how much")) || !q.ends_with('?') {
        return None;
    }
    let subject = condition.split_whitespace().next()?;
    if !matches!(subject, "I" | "we" | "you" | "he" | "she" | "they") {
        return None;
    }
    let mut sentences = Vec::new();
    for (k, part) in condition.split(" and ").enumerate() {
        let part = part.trim();
        let first = part.split_whitespace().next()?;
        let starts_with_subject = matches!(first, "I" | "we" | "you" | "he" | "she" | "they");
        let clause = if k == 0 || starts_with_subject { part.to_string() } else { format!("{subject} {part}") };
        let mut chars = clause.chars();
        let c = chars.next()?;
        sentences.push(format!("{}{}.", c.to_uppercase(), chars.as_str()));
    }
    let mut chars = q.chars();
    let c = chars.next()?;
    Some(format!("{} {}{}", sentences.join(" "), c.to_uppercase(), chars.as_str()))
}

/// A self-DESCRIPTION: "I'm a teacher.", "I live in Chicago.", "My sister
/// is a doctor." Not narration — "I went to the store. I bought milk." is
/// still read as one passage.
fn about_speaker(sentence: &str) -> bool {
    let t = sentence.trim();
    !t.ends_with('?')
        && ["I'm ", "I’m ", "I am ", "I live ", "I work ", "I come from ", "I was born ", "My "]
            .iter()
            .any(|p| t.starts_with(p))
}

/// "I forgot to tell you, Hiro has two daughters." — a lead-in says only
/// that something follows; what follows is the statement. Kept whole, it
/// was answered "Tell me more about that." and the fact was lost. Not
/// "actually," — that marks a CORRECTION, which the event reader needs.
fn without_lead_in(sentence: &str) -> String {
    const LEAD_INS: &[&str] = &[
        "i forgot to tell you", "i forgot to mention", "by the way", "btw", "oh",
        "also", "one more thing", "oh by the way", "guess what",
    ];
    let Some((head, rest)) = sentence.split_once(", ") else { return sentence.to_string() };
    if !LEAD_INS.contains(&normalize(head).as_str()) || rest.split_whitespace().count() < 2 {
        return sentence.to_string();
    }
    let mut c = rest.chars();
    c.next().map(|f| f.to_uppercase().chain(c).collect()).unwrap_or_default()
}

/// "Hey Lexi, I'm Marcus." — a greeting set off by a comma is a move of its
/// own. The turn splitter cuts only at sentence ends, so the whole sentence
/// was answered as a greeting and the name was lost.
fn split_greeting(sentence: &str) -> Vec<String> {
    let keep = || vec![sentence.to_string()];
    let Some((head, rest)) = sentence.split_once(", ") else { return keep() };
    let h = normalize(head);
    let greeting = ["hello", "hi", "hey", "hiya", "howdy", "good morning", "good afternoon",
        "good evening", "greetings"];
    let words: Vec<&str> = h.split_whitespace().collect();
    let is_greeting = greeting.iter().any(|g| {
        h == *g || h.strip_prefix(g).is_some_and(|r| {
            r.starts_with(' ') && r.split_whitespace().count() == 1 && words.len() <= 3
        })
    });
    if !is_greeting || rest.split_whitespace().count() < 2 {
        return keep();
    }
    vec![format!("{head}!"), rest.to_string()]
}

/// "I'm Priya and I work as a nurse." is two moves: an introduction, and a
/// statement about the user. The introduction handler reads only a few
/// follow-ups after the name (an interest, "how are you"), and gave up on the
/// whole turn for any other. Split it into "I'm Priya." + "I work as a
/// nurse.", unless the second clause is an interest ("and I like painting"),
/// which the introduction already answers as one.
fn split_introduction(sentence: &str) -> Vec<String> {
    let keep = || vec![sentence.to_string()];
    // "and I'm a teacher" as well as "and I work as…": the contraction kept
    // the turn whole, and it was answered "Why are you Ada and I'm a
    // teacher?".
    let Some((intro, rest, subject)) = [(" and I'm ", "I'm"), (" and I’m ", "I’m"), (" and I ", "I")]
        .iter()
        .find_map(|(sep, subj)| sentence.split_once(sep).map(|(a, b)| (a, b, *subj)))
    else {
        return keep();
    };
    let name = ["I'm ", "I’m ", "I am "].iter().find_map(|p| intro.strip_prefix(p));
    // A name ("I'm Priya") or an occupation ("I'm a teacher and I live in
    // Chicago" — the residence was lost with the whole turn).
    let Some(name) = name.filter(|n| {
        (n.starts_with(char::is_uppercase) && n.chars().all(char::is_alphabetic))
            || ((n.starts_with("a ") || n.starts_with("an "))
                && n.split_whitespace().count() <= 3
                && n.chars().all(|c| c.is_alphabetic() || c == ' '))
    }) else {
        return keep();
    };
    let verb = rest.split_whitespace().next().unwrap_or("");
    if subject == "I" && matches!(verb, "like" | "enjoy" | "love") {
        return keep();
    }
    let end = if rest.ends_with(['.', '!', '?']) { "" } else { "." };
    vec![format!("I'm {name}."), format!("{subject} {rest}{end}")]
}

/// "I'm Priya." / "My name is Sam." / "Call me Jo." — one capitalised name.
fn is_introduction(sentence: &str) -> bool {
    let body = sentence.trim().trim_end_matches(['.', '!']);
    ["I'm ", "I’m ", "I am ", "My name is ", "my name is ", "Call me "]
        .iter()
        .find_map(|p| body.strip_prefix(p))
        .is_some_and(|n| n.starts_with(char::is_uppercase) && n.chars().all(char::is_alphabetic))
}

/// A short social formula: what `conversation::respond` recognises, capped at a
/// few words so an ordinary sentence that merely STARTS with "hi" or "yes" is
/// never peeled off.
fn is_social(sentence: &str) -> bool {
    let lower = normalize(sentence);
    lower.split_whitespace().count() <= 3 && conversation::respond(&lower).is_some()
}

/// The replies that only say a statement was taken in. Before a question they
/// add nothing — the answer itself shows the passage was read.
fn is_acknowledgement(reply: &str) -> bool {
    reply.starts_with("I've read the passage")
        || matches!(reply, "Noted — a valid statement." | "Understood." | "Got it.")
}

fn first_sentence(reply: &str) -> &str {
    match reply.find(['!', '.', '?']) {
        Some(i) => &reply[..=i],
        None => reply,
    }
}
