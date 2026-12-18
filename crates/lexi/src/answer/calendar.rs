//! Date and appointment language. Chronos owns dates and plan state.
use lexicon_chronos::{Agenda, Date, resolve};

/// Translate relative moves to the same form used for named appointments.
pub(super) fn reschedule(s: &str, recent: Option<&str>, agenda: &Agenda) -> Option<String> {
    let rest = super::after(s, &["push ", "move ", "bring "])?;
    let (target, span, direction) = if s.starts_with("bring ") {
        let (target, span) = rest.split_once(" forward ")?;
        (target, span, "earlier")
    } else if let Some((target, span)) = rest.split_once(" back ") {
        (target, span, "later")
    } else {
        let (target, span) = rest.split_once(' ')?;
        if target != "it" || !s.starts_with("move ") {
            return None;
        }
        (target, span, "")
    };
    let title = if target == "it" {
        recent?.to_lowercase()
    } else {
        target.strip_prefix("my ")?.to_owned()
    };
    let span = span.strip_prefix("by ").unwrap_or(span);
    let change = format!("{span} {direction}");
    let change = change.trim();
    let plan = agenda.plans().iter().find(|p| p.matches_title(&title))?;
    lexicon_chronos::shift(plan.date()?, change)?;
    Some(format!("move my {title} {change}"))
}

fn label(day: Date) -> String {
    day.format("%A, %Y-%m-%d").to_string()
}

fn split_date<'a>(s: &'a str, today: Date) -> Option<(&'a str, Date)> {
    s.match_indices(' ').find_map(|(i, _)| {
        let day = resolve(today, &s[i + 1..].to_lowercase())?;
        let title = s[..i].trim_end_matches(" for").trim();
        if title.is_empty()
            || title.len() > 100
            || !title
                .chars()
                .all(|c| c.is_alphabetic() || matches!(c, ' ' | '-' | '\''))
            || title.to_lowercase().split_whitespace().any(|w| {
                matches!(
                    w,
                    "if" | "maybe"
                        | "not"
                        | "no"
                        | "or"
                        | "and"
                        | "unless"
                        | "on"
                        | "would"
                        | "might"
                        | "could"
                        | "probably"
                        | "is"
                        | "was"
                        | "cancelled"
                        | "canceled"
                )
            })
        {
            return None;
        }
        Some((title, day))
    })
}

pub(super) fn check_in(agenda: &mut Agenda, today: Date) -> Option<(String, String)> {
    let plan = agenda.follow_up(today)?;
    let date = plan.date()?;
    let when = if date.succ_opt() == Some(today) {
        "yesterday".into()
    } else {
        format!("on {}", label(date))
    };
    Some((
        plan.title.clone(),
        format!(
            "You mentioned your {} was planned for {when}. How did it go?",
            plan.title
        ),
    ))
}

pub(super) fn respond(
    agenda: &mut Agenda,
    recent: &mut Option<String>,
    today: Date,
    raw: &str,
    s: &str,
) -> Option<String> {
    if let Some((a, b)) = s.strip_prefix("how many days between my ")
        .and_then(|rest| rest.split_once(" and my ")) {
        let Some((first, second)) = agenda.scheduled_date(a).zip(agenda.scheduled_date(b)) else {
            return Some("I need dates for both plans.".into());
        };
        let gap = (second - first).num_days();
        if gap == 0 { return Some("Both plans are on the same day.".into()); }
        let (early, late) = if gap > 0 {(a,b)} else {(b,a)};
        let days = gap.abs();
        let unit = if days == 1 {"day"} else {"days"};
        return Some(format!("Your {early} is {days} {unit} before your {late}."));
    }
    if let Some((days, title)) = s.strip_prefix("how many ")
        .and_then(|rest| rest.split_once(" before my ")) {
        let name = days.strip_suffix('s')?;
        if lexicon_chronos::WEEK.contains(&name) {
            let Some(n) = agenda.weekdays_before(today, name, title) else {
                return Some(format!("I don't have a date for your {title}."));
            };
            return Some(format!("{n} between today and your {title}, excluding both dates."));
        }
    }
    use lexicon_chronos::TimeRange;
    if let Some(range) = s.strip_prefix("how long from ").or_else(|| s.strip_prefix("how many minutes from ")) {
        return Some(format!("{} minutes.", TimeRange::parse(range)?.minutes()));
    }
    if let Some(ranges) = s.strip_prefix("how much do ").or_else(|| s.strip_prefix("do "))
        .and_then(|s| s.strip_suffix(" overlap")) {
        let (a, b) = ranges.split_once(" and ")?;
        let minutes = TimeRange::parse(a)?.overlap(TimeRange::parse(b)?);
        return Some(if minutes == 0 {
            "No, those times do not overlap.".into()
        } else {
            format!("They overlap for {minutes} minutes.")
        });
    }
    if let Some(rest) = s
        .strip_prefix("when are the next ")
        .or_else(|| s.strip_prefix("what are the next "))
    {
        let (count, rest) = rest.split_once(' ')?;
        let count = match count {
            "two" => 2,
            "three" => 3,
            "four" => 4,
            _ => count.parse().ok()?,
        };
        let (days, anchor) = rest.split_once(" after ").unwrap_or((rest, "today"));
        let anchor = resolve(today, anchor)?;
        let dates = lexicon_chronos::weekly_after(anchor, days.strip_suffix('s')?, count)?;
        return Some(format!(
            "After {}, the dates are {}.",
            label(anchor),
            dates.into_iter().map(label).collect::<Vec<_>>().join(", ")
        ));
    }
    // "Do you know what time it is?" / "Can you tell me what day it is?" —
    // the embedded forms ask the same thing.
    let direct = ["do you know ", "can you tell me ", "could you tell me ", "tell me "]
        .iter()
        .find_map(|w| s.strip_prefix(w))
        .map(|q| match q {
            "what time it is" => "what time is it",
            "what day it is" | "what day it is today" => "what day is it",
            "what the date is" | "what today's date is" | "what the date is today" => "what is today's date",
            other => other,
        })
        .unwrap_or(s);
    if matches!(
        direct,
        "what day is it" | "what's today's date" | "what is today's date" | "what day is it today"
            | "what is the date" | "what's the date" | "what is the date today" | "what's the date today"
    ) {
        return Some(format!("Today is {}.", label(today)));
    }
    if matches!(direct, "what time is it" | "what's the time" | "what is the time" | "what time is it now") {
        let now = chrono::Local::now();
        return Some(format!("It's {} on {}.", now.format("%-I:%M %p"), label(today)));
    }
    if let Some(day) = s
        .strip_prefix("what day is ")
        .or_else(|| s.strip_prefix("what date is "))
        .and_then(|d| resolve(today, d))
    {
        return Some(format!("{}.", label(day)));
    }
    if matches!(
        s,
        "what are my plans" | "what's coming up" | "what do i have planned" | ":plans"
    ) {
        let entries: Vec<_> = agenda
            .plans()
            .iter()
            .filter_map(|p| {
                let day = p.date()?;
                (day >= today).then(|| format!("{} on {}", p.title, label(day)))
            })
            .collect();
        return Some(if entries.is_empty() {
            "I have no upcoming plans recorded for you.".into()
        } else {
            format!("Your upcoming plans include {}.", entries.join(", "))
        });
    }
    if let Some(title) = super::after(
        s,
        &[
            "when is my ",
            "when's my ",
            "how many days until my ",
            "how long until my ",
        ],
    ) {
        let plan = agenda.plans().iter().find(|p| p.matches_title(title))?;
        let title = &plan.title;
        let date = plan.date()?;
        let n = (date - today).num_days();
        let when = match n {
            -1 => "yesterday".into(),
            0 => "today".into(),
            1 => "tomorrow".into(),
            n if n < 0 => format!("{} days ago", -n),
            n => format!("in {n} days"),
        };
        let tense = if n < 0 { "was" } else { "is" };
        return Some(format!(
            "Your {title} {tense} scheduled for {} ({when}).",
            label(date)
        ));
    }
    // "What do I need to do tomorrow?" — one day's plans and reminders.
    if let Some(day) = super::after(
        s,
        &[
            "what do i need to do ",
            "what do i have to do ",
            "what should i do ",
            "what am i doing ",
            "what am i supposed to do ",
            "what do i have planned for ",
            "what are my plans for ",
            "what do i have ",
            "what's on ",
            "what is on ",
        ],
    )
    .and_then(|d| resolve(today, d))
    {
        let due: Vec<String> = agenda
            .plans()
            .iter()
            .filter(|p| p.date() == Some(day))
            // The title is in the user's words ("call my mom"); said back, it
            // is "call your mom", as the confirmation already said it.
            .map(|p| super::conversation::swap_person(&p.title))
            .collect();
        return Some(if due.is_empty() {
            format!("I don't have anything noted for {}.", label(day))
        } else {
            format!("On {}: {}.", label(day), due.join("; "))
        });
    }
    // "Remind me to call John tomorrow." — a reminder is a plan whose title
    // is the task. The title keeps the user's capitals ("call John"), so it
    // is recovered from the raw turn rather than the lowercased one.
    let requests = [
        "remind me to ",
        "please remind me to ",
        "can you remind me to ",
    ];
    if let Some(prefix) = requests.iter().find(|p| s.starts_with(**p)) {
        if raw.contains('?') && (!prefix.starts_with("can you ") || !raw.trim_end().ends_with('?'))
        {
            return None;
        }
        // Slice the original text before lowercasing. Unicode case conversion
        // can change byte lengths, and the task may repeat part of the prefix.
        let rest = raw
            .trim()
            .get(prefix.len()..)?
            .trim_end_matches(['.', '!', '?', ' ']);
        let (shown, date) = split_date(rest, today)?;
        if date < today {
            return Some("That date has already passed. Which future date did you mean?".into());
        }
        if !agenda.schedule(shown, date) {
            return Some("I couldn't add that reminder. Try removing an older plan first.".into());
        }
        return Some(format!(
            "I'll remind you to {} on {}.",
            super::conversation::swap_person(shown),
            label(date)
        ));
    }
    if raw.contains('?') {
        return None;
    }
    if let Some(title) = super::after(
        s,
        &[
            "cancel my reminder to ",
            "cancel the reminder to ",
            "cancel my ",
            "i cancelled my ",
            "i canceled my ",
        ],
    ) {
        return Some(if agenda.remove(|t| t.to_lowercase() == title) {
            format!("I removed your {title} from my notes.")
        } else {
            format!("I don't have a {title} in my notes.")
        });
    }
    if s.starts_with("my name is ") {
        return None;
    }
    if s.starts_with("i have ")
        || s.starts_with("my ")
        || s.starts_with("schedule my ")
        || s.starts_with("move my ")
    {
        let last = s.split_whitespace().last()?;
        if last.bytes().all(|b| b.is_ascii_digit() || b == b'-')
            && last.matches('-').count() == 2
            && resolve(today, last).is_none()
        {
            return Some("That date isn't valid. Could you use YYYY-MM-DD?".into());
        }
    }
    let movement = s.strip_prefix("move my ").and_then(|rest| {
        agenda.plans().iter().find_map(|plan| {
            let change = rest
                .strip_prefix(&plan.title.to_lowercase())?
                .strip_prefix(' ')?;
            let date = lexicon_chronos::shift(plan.date()?, change)?;
            Some((plan.title.clone(), date))
        })
    });
    let (title, date) = if let Some(moved) = movement {
        moved
    } else if let Some(rest) = s.strip_prefix("my ").and_then(|s| s.split_once(" is ")) {
        split_date(&format!("{} {}", rest.0, rest.1), today).map(|(n, d)| (n.to_string(), d))?
    } else {
        let rest = super::after(
            s,
            &[
                "i have a ",
                "i have an ",
                "i've got a ",
                "i've got an ",
                "i'm taking my ",
                "i am taking my ",
                "schedule my ",
                "move my ",
            ],
        )?;
        let (title, date) = split_date(rest, today)?;
        (title.trim_end_matches(" to").to_string(), date)
    };
    let title = if s.starts_with("move my ") {
        let Some(plan) = agenda.plans().iter().find(|p| p.matches_title(&title)) else {
            return Some(format!("I don't have a {title} to move."));
        };
        plan.title.clone()
    } else {
        title
    };
    if date < today {
        return Some("That date has already passed. Which future date did you mean?".into());
    }
    if !agenda.schedule(&title, date) {
        return Some("I couldn't add that plan. Try removing an older one first.".into());
    }
    *recent = Some(title.clone());
    Some(format!("I'll remember your {title} on {}.", label(date)))
}

impl super::Context {
    pub(super) fn calendar_turn(
        &mut self,
        input: &str,
        lower: &str,
        today: Date,
    ) -> Option<String> {
        if matches!(
            lower,
            "hello"
                | "hi"
                | "hey"
                | "hello lexi"
                | "hello, lexi"
                | ":resume"
                | "where did we leave off"
        ) {
            if let Some((title, question)) = super::calendar::check_in(&mut self.agenda, today) {
                self.check_in = Some(title);
                return Some(question);
            }
        }
        if let Some(title) = self.check_in.take() {
            let reply=match lower{
                "it went well"|"great"|"i passed"|"it was great"=>Some(format!("I'm glad to hear that! What went well with your {title}?")),
                "i failed"|"it went badly"|"not well"=>Some("I'm sorry it was difficult. Would you like to talk about it or plan a next step?".into()),
                "it was cancelled"|"it was canceled"=>Some("Thanks for letting me know. I'll remove it from my notes.".into()),
                _=>None,
            };
            if let Some(reply) = reply {
                self.agenda.remove(|t| t == title);
                return Some(reply);
            }
        }
        if let Some(reply) = super::calendar::respond(
            &mut self.agenda,
            &mut self.recent_plan,
            today,
            input.trim(),
            lower,
        ) {
            if lower.contains("interview") && lower.starts_with("i have ") {
                if let Some(prompt) = self.checkpoint.small_talk.respond(input.trim(), lower) {
                    return Some(format!("{reply} {prompt}"));
                }
            }
            return Some(reply);
        }

        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::answer::Context;
    #[test]
    fn follow_up_after_restart() {
        let monday = Date::from_ymd_opt(2026, 1, 5).unwrap();
        let friday = resolve(monday, "friday").unwrap();
        let mut ctx = Context::new();
        let plan = "i'm taking my driving test on thursday";
        assert!(
            ctx.calendar_turn(plan, plan, monday)
                .unwrap()
                .contains("2026-01-08")
        );
        let mut ctx = Context::new_with_agenda_for_test(&ctx.agenda);
        let q = ctx.calendar_turn("Hello!", "hello", friday).unwrap();
        assert!(q.contains("driving test") && q.contains("yesterday"));
        let mut restarted = Context::new_with_agenda_for_test(&ctx.agenda);
        assert!(restarted.calendar_turn("Hello", "hello", friday).is_none());
        assert!(
            ctx.calendar_turn("I passed!", "i passed", friday)
                .unwrap()
                .contains("glad")
        );
        assert!(ctx.agenda.plans().is_empty());
    }
    impl Context {
        fn new_with_agenda_for_test(agenda: &Agenda) -> Self {
            let mut ctx = Self::new();
            ctx.agenda = postcard::from_bytes(&postcard::to_allocvec(agenda).unwrap()).unwrap();
            ctx
        }
    }
}

/// Count only full sessions strictly between today and the current deadline.
pub(super) fn practice_time(agenda: &Agenda, today: Date, q: &str) -> Option<(String,String)> {
    let body = q.strip_prefix("how many minutes will i spend ")?;
    let (activity, schedule) = body.split_once(" from ")?;
    if !super::social::activity(activity) {return None;}
    let (range, schedule) = schedule.split_once(" every ")?;
    let (weekday, title) = schedule.split_once(" before my ")?;
    let duration = lexicon_chronos::TimeRange::parse(range)?.minutes();
    if !lexicon_chronos::WEEK.contains(&weekday) {return None;}
    let Some(deadline) = agenda.scheduled_date(title) else {
        return Some((format!("When is your {title}?"),"I need the deadline to count sessions.".into()));
    };
    let count = agenda.weekdays_before(today, weekday, title)?;
    let minutes = duration.checked_mul(count)?;
    let day = super::events::cap(weekday);
    Some((format!("You'd spend {minutes} minutes {activity}."),format!("Counting each {day} after {today} and before {deadline}, excluding both dates, gives {count} × {duration} minutes = {minutes} minutes.")))
}
