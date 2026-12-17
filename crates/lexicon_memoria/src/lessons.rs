//! Bounded, user-taught knowledge kept outside the general concept graph.
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, PartialOrd, Ord)]
pub enum Field {
    Definition,
    Diet,
    Habitat,
    Purpose,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Claim {
    pub value: String,
    pub source: String,
    pub learned_at: i64,
    pub tentative: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Lesson {
    entries: BTreeMap<Field, Vec<Claim>>,
}

impl Lesson {
    pub fn current(&self, field: Field) -> Option<&Claim> {
        self.entries.get(&field)?.last()
    }
    pub fn history(&self, field: Field) -> &[Claim] {
        self.entries
            .get(&field)
            .map(Vec::as_slice)
            .unwrap_or_default()
    }
    pub fn fictional(&self) -> bool {
        self.current(Field::Definition)
            .is_some_and(|c| c.value.split_whitespace().any(|w| w == "fictional"))
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Notebook {
    lessons: BTreeMap<String, Lesson>,
    recent: Option<String>,
    #[serde(skip)]
    dirty: bool,
}

#[derive(Debug, PartialEq)]
pub enum Update {
    Stored,
    Duplicate,
    Conflict,
    Rejected,
}

pub fn phrase(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 100
        && s.split(' ')
            .all(|w| !w.is_empty() && w.chars().all(|c| c.is_ascii_lowercase()))
}

/// An on-demand view of current claims. Names are ordered by relevance.
/// References cannot outlive the notebook or survive an edit.
#[derive(Debug, Default)]
pub struct Evidence<'a> {
    pub confirmed: Vec<&'a str>,
    pub tentative: Vec<&'a str>,
}

impl Notebook {
    /// Only compare lessons with the same current definition. More shared
    /// confirmed attributes rank first. Alphabetical order resolves ties.
    pub fn related(&self, noun: &str) -> Vec<&str> {
        let Some(target) = self.get(noun) else {
            return Vec::new();
        };
        let Some(def) = target.current(Field::Definition).filter(|d| !d.tentative) else {
            return Vec::new();
        };
        let mut ranked = self
            .lessons
            .iter()
            .filter_map(|(name, lesson)| {
                let other = lesson.current(Field::Definition)?;
                if name == noun || other.tentative || def.value != other.value {
                    return None;
                }
                let overlap = [Field::Diet, Field::Habitat, Field::Purpose]
                    .into_iter()
                    .filter(
                        |&field| match (target.current(field), lesson.current(field)) {
                            (Some(a), Some(b)) => {
                                !a.tentative && !b.tentative && a.value == b.value
                            }
                            _ => false,
                        },
                    )
                    .count();
                Some((std::cmp::Reverse(overlap), name.as_str()))
            })
            .collect::<Vec<_>>();
        ranked.sort_unstable();
        ranked.into_iter().map(|(_, name)| name).collect()
    }

    /// Group evidence by value, counting each distinct lesson once. Never
    /// persist a derived claim that could outlive a correction or deletion.
    pub fn evidence(&self, noun: &str, field: Field) -> BTreeMap<&str, Evidence<'_>> {
        let mut groups = BTreeMap::new();
        for name in self.related(noun) {
            if let Some(c) = self.get(name).and_then(|l| l.current(field)) {
                let group = groups
                    .entry(c.value.as_str())
                    .or_insert_with(Evidence::default);
                if c.tentative {
                    group.tentative.push(name)
                } else {
                    group.confirmed.push(name)
                }
            }
        }
        groups
    }

    pub fn is_dirty(&self) -> bool {
        self.dirty
    }
    pub fn mark_clean(&mut self) {
        self.dirty = false;
    }

    pub fn get(&self, noun: &str) -> Option<&Lesson> {
        self.lessons.get(noun)
    }
    /// Classify from the current definition so corrections immediately move a lesson.
    pub fn by_fiction(&self, fictional: bool) -> impl Iterator<Item = &str> {
        self.lessons.iter().filter_map(move |(name, lesson)| {
            let definition = lesson.current(Field::Definition)?;
            (!definition.tentative && lesson.fictional() == fictional).then_some(name.as_str())
        })
    }
    pub fn names(&self) -> impl Iterator<Item = &str> {
        self.lessons.keys().map(String::as_str)
    }
    /// Find exact matches in current claims only. Keep uncertainty attached to each result.
    pub fn matching<'a>(
        &'a self,
        field: Field,
        value: &'a str,
    ) -> impl Iterator<Item = (&'a str, bool)> {
        self.lessons.iter().filter_map(move |(name, lesson)| {
            let claim = lesson.current(field)?;
            (claim.value == value).then_some((name.as_str(), claim.tentative))
        })
    }
    pub fn recent(&self) -> Option<&str> {
        self.recent.as_deref()
    }
    pub fn valid(&self) -> bool {
        self.lessons.len() <= 256
            && self.recent().is_none_or(|n| self.get(n).is_some())
            && self.lessons.iter().all(|(n, l)| {
                phrase(n)
                    && !n.contains(' ')
                    && l.current(Field::Definition).is_some()
                    && l.entries.values().all(|rows| {
                        !rows.is_empty()
                            && rows.len() <= 8
                            && rows.iter().all(|r| {
                                phrase(&r.value)
                                    && r.source.len() <= 256
                                    && !r.source.chars().any(char::is_control)
                            })
                    })
            })
    }
    pub fn teach(
        &mut self,
        noun: &str,
        field: Field,
        value: &str,
        source: &str,
        tentative: bool,
        correction: bool,
    ) -> Update {
        if !phrase(noun)
            || noun.contains(' ')
            || !phrase(value)
            || source.len() > 256
            || source.chars().any(char::is_control)
            || (self.get(noun).is_none()
                && (field != Field::Definition || self.lessons.len() >= 256))
        {
            return Update::Rejected;
        }
        let rows = self
            .lessons
            .entry(noun.into())
            .or_default()
            .entries
            .entry(field)
            .or_default();
        if let Some(old) = rows.last() {
            if old.value == value && (!old.tentative || tentative) {
                return Update::Duplicate;
            }
            if old.value != value && !correction {
                return Update::Conflict;
            }
        }
        if rows.len() == 8 {
            rows.remove(0);
        }
        rows.push(Claim {
            value: value.into(),
            source: source.into(),
            learned_at: super::now_secs(),
            tentative,
        });
        self.dirty = true;
        self.recent = Some(noun.into());
        Update::Stored
    }
    /// Removing a field erases its full revision chain.
    pub fn forget(&mut self, noun: &str, field: Field) -> bool {
        let removed = if field == Field::Definition {
            if self.recent() == Some(noun) {
                self.recent = None;
            }
            self.lessons.remove(noun).is_some()
        } else {
            self.lessons
                .get_mut(noun)
                .is_some_and(|l| l.entries.remove(&field).is_some())
        };
        self.dirty |= removed;
        removed
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn examples_are_ranked_and_consolidated_from_live_claims() {
        use Field::*;
        let mut b = Notebook::default();
        for n in ["target", "abc", "xyz", "maybe"] {
            b.teach(n, Definition, "fictional bird", "description", false, false);
            if n != "target" {
                b.teach(n, Diet, "seeds", "diet", n == "maybe", false);
            }
        }
        for n in ["target", "xyz"] {
            b.teach(n, Habitat, "woods", "habitat", false, false);
        }
        b.mark_clean();
        assert_eq!(
            b.evidence("target", Diet)["seeds"].confirmed,
            ["xyz", "abc"]
        );
        assert_eq!(b.evidence("target", Diet)["seeds"].tentative, ["maybe"]);
        assert!(!b.is_dirty());
        b.teach("xyz", Diet, "fruit", "correction", false, true);
        assert_eq!(b.evidence("target", Diet).len(), 2);
        b.forget("xyz", Definition);
        assert_eq!(b.evidence("target", Diet).len(), 1);
        b.teach("abc", Definition, "bird", "correction", false, true);
        assert!(b.evidence("target", Diet)["seeds"].confirmed.is_empty());
    }
    #[test]
    fn revisions_are_bounded_and_removal_is_complete() {
        let mut book = Notebook::default();
        let n = "glim";
        assert_eq!(
            book.teach(
                n,
                Field::Definition,
                "fictional animal",
                "lesson",
                false,
                false
            ),
            Update::Stored
        );
        for food in [
            "apples", "pears", "grapes", "figs", "grass", "moss", "leaves", "roots", "berries",
        ] {
            assert_eq!(
                book.teach(n, Field::Diet, food, food, false, true),
                Update::Stored
            );
        }
        assert!(book.valid());
        assert_eq!(book.get(n).unwrap().history(Field::Diet).len(), 8);
        book.mark_clean();
        assert_eq!(
            book.teach(n, Field::Diet, "berries", "repeat", false, false),
            Update::Duplicate
        );
        assert_eq!(
            book.teach(n, Field::Diet, "apples", "conflict", false, false),
            Update::Conflict
        );
        assert!(!book.is_dirty());
        assert!(book.forget(n, Field::Diet));
        assert!(book.get(n).unwrap().history(Field::Diet).is_empty());
        assert!(book.forget(n, Field::Definition));
        assert!(book.recent().is_none());
        assert!(book.get(n).is_none());
    }
}
