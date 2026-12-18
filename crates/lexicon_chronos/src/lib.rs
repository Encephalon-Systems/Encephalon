//! Local calendar dates, independent of a particular dialogue engine.
//! Pass a reference date explicitly so rollovers are deterministic in tests.
pub use chrono::NaiveDate as Date;
use chrono::{Datelike, Days, Local};
use serde::{Deserialize, Serialize};

pub fn today() -> Date {
    Local::now().date_naive()
}

pub const WEEK: [&str; 7] = [
    "monday",
    "tuesday",
    "wednesday",
    "thursday",
    "friday",
    "saturday",
    "sunday",
];

pub fn weekday(date: Date, name: &str, future: bool) -> Option<Date> {
    let target = WEEK.iter().position(|&w| w == name)? as i64;
    let delta = target - date.weekday().num_days_from_monday() as i64;
    if future {
        date.checked_add_days(Days::new(delta.rem_euclid(7) as u64))
    } else {
        date.checked_sub_days(Days::new((-delta).rem_euclid(7) as u64))
    }
}

/// The first occurrence is strictly after the anchor, even on the same weekday.
pub fn weekly_after(anchor: Date, name: &str, count: usize) -> Option<Vec<Date>> {
    if !(1..=12).contains(&count) {
        return None;
    }
    let first = weekday(anchor.succ_opt()?, name, true)?;
    (0..count)
        .map(|i| first.checked_add_days(Days::new(7 * i as u64)))
        .collect()
}

fn interval(phrase: &str) -> Option<Days> {
    interval_days(phrase).map(Days::new)
}

fn interval_days(phrase: &str) -> Option<u64> {
    let (count, unit) = phrase.split_once(' ')?;
    let names = [
        "zero", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten",
        "eleven", "twelve", "thirteen", "fourteen",
    ];
    let n = match count {
        "a" => 1,
        _ => count
            .parse::<u64>()
            .ok()
            .or_else(|| names.iter().position(|&w| w == count).map(|i| i as u64))?,
    };
    Some(match unit {
        "day" | "days" => n,
        "week" | "weeks" => n.checked_mul(7)?,
        _ => return None,
    })
}

/// Interpret a relative change against the existing appointment.
pub fn shift(date: Date, change: &str) -> Option<Date> {
    if let Some(span) = change.strip_suffix(" earlier") {
        date.checked_sub_days(interval(span)?)
    } else {
        date.checked_add_days(interval(change.strip_suffix(" later")?)?)
    }
}

pub fn resolve(today: Date, phrase: &str) -> Option<Date> {
    let phrase = phrase.strip_prefix("on ").unwrap_or(phrase);
    let days = match phrase {
        "today" | "tonight" => 0,
        "tomorrow" => 1,
        "the day after tomorrow" => 2,
        "next week" => 7,
        _ if phrase.starts_with("next ") => return weekday(today.succ_opt()?, &phrase[5..], true),
        _ if phrase.starts_with("in ") => {
            return today.checked_add_days(interval(&phrase[3..])?);
        }
        _ => {
            return weekday(today, phrase, true)
                .or_else(|| Date::parse_from_str(phrase, "%Y-%m-%d").ok());
        }
    };
    today.checked_add_days(Days::new(days))
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Plan {
    pub title: String,
    day: i32,
    asked: bool,
}

impl Plan {
    pub fn date(&self) -> Option<Date> {
        Date::from_num_days_from_ce_opt(self.day)
    }

    pub fn matches_title(&self, title: &str) -> bool {
        self.title.to_lowercase() == title.to_lowercase()
    }
}

#[derive(Default, Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Agenda(Vec<Plan>);

impl Agenda {
    pub fn scheduled_date(&self, title: &str) -> Option<Date> {
        self.0.iter().find(|p| p.matches_title(title))?.date()
    }

    /// Both boundaries are exclusive. Count by weeks without materializing a calendar.
    pub fn weekdays_before(&self, today: Date, name: &str, title: &str) -> Option<i64> {
        let deadline = self.scheduled_date(title)?;
        let first = weekday(today.succ_opt()?, name, true)?;
        let days = (deadline - first).num_days();
        Some(if days <= 0 { 0 } else { 1 + (days - 1) / 7 })
    }

    pub fn plans(&self) -> &[Plan] {
        &self.0
    }

    pub fn valid(&self) -> bool {
        self.0.len() <= 32
            && self
                .0
                .iter()
                .all(|p| p.date().is_some() && !p.title.is_empty() && p.title.len() <= 100)
    }

    pub fn schedule(&mut self, title: &str, date: Date) -> bool {
        if title.is_empty()
            || title.len() > 100
            || (self.0.len() >= 32 && !self.0.iter().any(|p| p.matches_title(title)))
        {
            return false;
        }
        self.0.retain(|p| !p.matches_title(title));
        self.0.push(Plan {
            title: title.into(),
            day: date.num_days_from_ce(),
            asked: false,
        });
        self.0.sort_by_key(|p| p.day);
        true
    }

    pub fn remove(&mut self, matches: impl Fn(&str) -> bool) -> bool {
        let n = self.0.len();
        self.0.retain(|p| !matches(&p.title));
        self.0.len() != n
    }

    /// Follow up once, after the planned day. Never infer that it happened.
    pub fn follow_up(&mut self, now: Date) -> Option<&Plan> {
        let plan = self
            .0
            .iter_mut()
            .rev()
            .find(|p| !p.asked && p.day < now.num_days_from_ce())?;
        plan.asked = true;
        Some(plan)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn appointment_shifts() {
        let day = Date::from_ymd_opt(2028, 3, 1).unwrap();
        assert_eq!(
            shift(day, "one day earlier"),
            Date::from_ymd_opt(2028, 2, 29)
        );
        assert_eq!(shift(day, "two weeks later"), resolve(day, "in 14 days"));
        assert_eq!(shift(day, "18446744073709551615 weeks later"), None);
        assert_eq!(shift(Date::MIN, "a day earlier"), None);
        assert_eq!(shift(day, "a few days later"), None);
    }

    #[test]
    fn calendar_boundaries() {
        let wed = Date::from_ymd_opt(2024, 2, 28).unwrap();
        assert_eq!(
            resolve(wed, "on thursday").unwrap().to_string(),
            "2024-02-29"
        );
        assert_eq!(resolve(wed, "wednesday"), Some(wed));
        assert_eq!(resolve(wed, "next wednesday"), resolve(wed, "in 7 days"));
        assert_eq!(
            weekday(wed, "sunday", false).unwrap().to_string(),
            "2024-02-25"
        );
        assert_eq!(resolve(wed, "2025-02-29"), None);
        assert_eq!(resolve(wed, "in 18446744073709551615 weeks"), None);
    }
    #[test]
    fn one_prompt_per_plan() {
        let day = Date::from_ymd_opt(2025, 12, 31).unwrap();
        let mut agenda = Agenda::default();
        agenda.schedule("exam", day);
        assert!(agenda.follow_up(day).is_none());
        let next = day.succ_opt().unwrap();
        assert_eq!(agenda.follow_up(next).unwrap().title, "exam");
        assert!(agenda.follow_up(next).is_none());
        agenda.schedule("exam", next);
        assert_eq!(agenda.plans().len(), 1);
        assert!(agenda.remove(|s| s == "exam"));
        assert!(agenda.follow_up(next.succ_opt().unwrap()).is_none());
    }
}

#[cfg(test)]
mod calendar_sweep {
    use super::*;

    #[test]
    fn a_thousand_calendar_dates_across_months_and_leap_years() {
        let start = Date::from_ymd_opt(2023, 1, 1).unwrap();
        for today in start.iter_days().take(1000) {
            for name in WEEK {
                let next = resolve(today, name).unwrap();
                let previous = weekday(today, name, false).unwrap();
                assert_eq!(next.format("%A").to_string().to_lowercase(), name);
                assert_eq!(previous.format("%A").to_string().to_lowercase(), name);
                assert!((0..7).contains(&(next - today).num_days()));
                assert!((0..7).contains(&(today - previous).num_days()));
                let strict = resolve(today, &format!("next {name}")).unwrap();
                assert_eq!(strict.format("%A").to_string().to_lowercase(), name);
                assert!((1..=7).contains(&(strict - today).num_days()));
            }
        }
    }
}

/// Half-open local time range on one day. Never guess an overnight rollover.
#[derive(Clone, Copy, Debug)]
pub struct TimeRange {
    start: chrono::NaiveTime,
    end: chrono::NaiveTime,
}

impl TimeRange {
    pub fn parse(s: &str) -> Option<Self> {
        let (start, end) = s.split_once(" to ")?;
        let parse = |t: &str| chrono::NaiveTime::parse_from_str(t, "%H:%M").ok();
        let (start, end) = (parse(start)?, parse(end)?);
        (end > start).then_some(Self { start, end })
    }

    pub fn minutes(self) -> i64 {
        (self.end - self.start).num_minutes()
    }

    pub fn overlap(self, other: Self) -> i64 {
        (self.end.min(other.end) - self.start.max(other.start))
            .num_minutes()
            .max(0)
    }
}

#[test]
fn recurrence_excludes_both_endpoints_and_tracks_edits() {
    let start = Date::from_ymd_opt(2024, 2, 26).unwrap();
    let mut agenda = Agenda::default();
    assert!(agenda.schedule("exam", start + Days::new(14)));
    assert_eq!(agenda.weekdays_before(start, "monday", "exam"), Some(1));
    assert!(agenda.schedule("exam", start + Days::new(15)));
    assert_eq!(agenda.weekdays_before(start, "monday", "exam"), Some(2));
    assert!(agenda.remove(|s| s == "exam"));
    assert_eq!(agenda.weekdays_before(start, "monday", "exam"), None);
}

/// Resolve a narrative interval without inventing a calendar date.
pub fn weekday_later(anchor: &str, phrase: &str) -> Option<&'static str> {
    let index = WEEK.iter().position(|&day| day == anchor)?;
    let days = match phrase {
        "the next day" | "the following day" => 1,
        other => interval_days(other.strip_suffix(" later").or_else(|| other.strip_prefix("after "))?)?,
    };
    Some(WEEK[(index + (days % 7) as usize) % 7])
}

#[test]
fn story_week_boundary() {
    assert_eq!(weekday_later("saturday", "two days later"), Some("monday"));
    assert_eq!(weekday_later("sunday", "the next day"), Some("monday"));
    assert_eq!(weekday_later("yesterday", "the next day"), None);
    assert_eq!(weekday_later("monday", "two days earlier"), None);
}
