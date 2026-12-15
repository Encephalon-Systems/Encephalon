//! The grade-5 benchmark: how well Lexi reads and reasons, measured per SKILL.
//!
//! The target is "English and logic comparable to a 5th grader", which is only
//! a goal once it is a number. Items come from two sources in ONE format:
//!
//! - **bAbI** (Weston et al., 2015) — the 20 toy reasoning tasks, 1k test
//!   split. Fetched by `make babi`, never committed; see [`BABI_PATH`].
//! - **authored items** — the reading skills bAbI does not touch (main idea,
//!   cause, inference, word meaning from context). Same [`Item`] shape.
//!
//! Each item is a FRESH conversation: Lexi reads the passage, then is asked
//! the question. Nothing carries over, so one item cannot help another.
//!
//! Scoring is strict on purpose — see [`judge`]. A sentence-length reply that
//! merely CONTAINS the gold word would reward hedging ("the kitchen or the
//! bathroom"), so a reply that also names another answer from the same task
//! is wrong. The per-task failures are kept, not just the rate: as with the
//! agreement arm, the aggregate is the least useful output.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use serde::Deserialize;

/// Where `make babi` puts the test split (gitignored, like model weights).
pub const BABI_PATH: &str = "data/babi/babi_test.jsonl";

/// The bAbI file's location inside this crate, independent of the CWD.
pub fn babi_path() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join(BABI_PATH)
}

/// The authored items, committed with the crate (unlike bAbI).
pub fn authored_path() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("benchmarks/grade5.jsonl")
}

/// The 20 bAbI task names, indexed by task number - 1.
pub const BABI_TASKS: [&str; 20] = [
    "single supporting fact",
    "two supporting facts",
    "three supporting facts",
    "two argument relations",
    "three argument relations",
    "yes/no questions",
    "counting",
    "lists/sets",
    "simple negation",
    "indefinite knowledge",
    "basic coreference",
    "conjunction",
    "compound coreference",
    "time reasoning",
    "basic deduction",
    "basic induction",
    "positional reasoning",
    "size reasoning",
    "path finding",
    "agent's motivations",
];

/// One question about one passage.
#[derive(Debug, Clone, Deserialize)]
pub struct Item {
    /// Everything Lexi reads before the question, one sentence per line.
    pub passage: String,
    pub question: String,
    /// The gold answer: one word, a comma list (bAbI task 8) or a space-
    /// separated path (task 19).
    pub answer: String,
    /// bAbI task number (1-20), or 0 for an authored item.
    #[serde(default)]
    pub task: u32,
    /// The skill an AUTHORED item measures ("main idea", "syllogism", ...).
    /// bAbI items leave it empty and are labelled by task.
    #[serde(default)]
    pub skill: String,
    /// The wrong answers a hedging reply might name. When given, these replace
    /// the task-wide answer vocabulary in [`judge`]: a hand-written item's
    /// neighbours do not share one closed answer set the way bAbI's do, and a
    /// correct reply may legitimately contain another item's gold word.
    #[serde(default)]
    pub distractors: Vec<String>,
}

impl Item {
    /// What the item is scored under: the skill, or the bAbI task's name.
    pub fn label(&self) -> String {
        if !self.skill.is_empty() {
            self.skill.clone()
        } else if (1..=20).contains(&self.task) {
            format!("bAbI {:>2} {}", self.task, BABI_TASKS[self.task as usize - 1])
        } else {
            format!("task {}", self.task)
        }
    }

    /// The words a correct reply must contain, lowercased — the FIRST
    /// alternative's, for building answer vocabularies.
    pub fn gold(&self) -> Vec<String> {
        self.alternatives().into_iter().next().unwrap_or_default()
    }

    /// Acceptable answers. `answer` may list alternatives separated by `|`
    /// ("saving|saved|money") because English has several right words for
    /// most authored answers; bAbI's answers never contain one.
    pub fn alternatives(&self) -> Vec<Vec<String>> {
        self.answer.split('|').map(words).filter(|w| !w.is_empty()).collect()
    }

    /// Judged on the reply's LEADING word: yes/no/maybe questions, and "how
    /// many" questions, whose answer is a number. Anywhere in the reply is
    /// too lenient for both — a count of "one" otherwise matches Lexi's
    /// refusal "I can't answer that one", and did, 24 times in 50.
    fn is_polar(&self) -> bool {
        matches!(self.answer.to_lowercase().as_str(), "yes" | "no" | "maybe")
            || self.question.to_lowercase().starts_with("how many ")
    }
}

/// Load a JSONL file of [`Item`]s. Lines that fail to parse are an error, not
/// a skip: a silently shorter benchmark reports a better score.
pub fn load(path: &Path) -> Result<Vec<Item>, String> {
    let text = std::fs::read_to_string(path).map_err(|e| {
        format!("{}: {e}. Run `make babi` to fetch the bAbI test split.", path.display())
    })?;
    text.lines()
        .enumerate()
        .filter(|(_, l)| !l.trim().is_empty())
        .map(|(n, l)| {
            serde_json::from_str(l).map_err(|e| format!("{}:{}: {e}", path.display(), n + 1))
        })
        .collect()
}

/// Lowercased alphabetic words of `s`.
fn words(s: &str) -> Vec<String> {
    s.split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .map(str::to_lowercase)
        .collect()
}

/// Every gold word any item of each task uses — the "other answers" a hedging
/// reply could name.
pub fn answer_vocabulary(items: &[Item]) -> BTreeMap<String, BTreeSet<String>> {
    let mut vocab: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for item in items {
        vocab.entry(item.label()).or_default().extend(item.gold());
    }
    vocab
}

/// Is `reply` a correct answer to `item`?
///
/// - polar (yes/no/maybe): the reply's FIRST word must be the gold word;
/// - otherwise: the reply contains every gold word as a whole word AND names
///   no other word from the task's answer vocabulary.
pub fn judge(item: &Item, reply: &str, vocab: &BTreeSet<String>) -> bool {
    let said = words(reply);
    let gold = item.gold();
    if item.is_polar() {
        return said.first() == gold.first();
    }
    let said_set: BTreeSet<&String> = said.iter().collect();
    let explicit: BTreeSet<String> = item.distractors.iter().flat_map(|d| words(d)).collect();
    let wrong = if item.distractors.is_empty() { vocab } else { &explicit };
    let accepted: BTreeSet<String> = item.alternatives().into_iter().flatten().collect();
    item.alternatives().iter().any(|alt| alt.iter().all(|g| said_set.contains(g)))
        && !wrong
            .iter()
            .any(|v| !accepted.contains(v) && said_set.contains(v))
}

/// One item that failed, with what Lexi actually said.
#[derive(Debug, Clone)]
pub struct Failure {
    pub item: Item,
    pub reply: String,
}

/// Per-task results.
#[derive(Debug, Default, Clone)]
pub struct TaskScore {
    pub passed: usize,
    pub total: usize,
    /// Items whose reply passed but which ALSO pass with no passage at all —
    /// the control. Not counted in `passed`: the reply shows no evidence of
    /// reading (Lexi's refusal "I can't answer that ONE" matches the gold
    /// answer "one"; a dictionary may define a word without its context).
    pub blind: usize,
    pub failures: Vec<Failure>,
    /// Time spent inside `ask` for this task — bAbI stories differ in length
    /// by an order of magnitude, so the cost is per task, not per item.
    pub elapsed: std::time::Duration,
}

impl TaskScore {
    pub fn rate(&self) -> f64 {
        if self.total == 0 { 0.0 } else { self.passed as f64 / self.total as f64 }
    }
}

/// Run `ask(passage, question) -> reply` over `items`, at most `per_task`
/// items from each task (the FIRST ones, so a run is reproducible).
///
/// A pass counts only when the same question asked with an EMPTY passage
/// fails — otherwise it lands in `blind`. `ask` must therefore accept "".
pub fn run(
    items: &[Item],
    per_task: usize,
    mut ask: impl FnMut(&str, &str) -> String,
) -> BTreeMap<String, TaskScore> {
    let vocab = answer_vocabulary(items);
    let mut scores: BTreeMap<String, TaskScore> = BTreeMap::new();
    let mut blind: BTreeMap<String, String> = BTreeMap::new();
    for item in items {
        let score = scores.entry(item.label()).or_default();
        if score.total >= per_task {
            continue;
        }
        let passage = item.passage.split('\n').map(str::trim).filter(|s| !s.is_empty())
            .collect::<Vec<_>>()
            .join(" ");
        let t = std::time::Instant::now();
        let reply = ask(&passage, &item.question);
        score.elapsed += t.elapsed();
        score.total += 1;
        let wrong = &vocab[&item.label()];
        if !judge(item, &reply, wrong) {
            score.failures.push(Failure { item: item.clone(), reply });
            continue;
        }
        // The CONTROL: the same question with no passage. Questions repeat
        // heavily in bAbI ("Where is John?"), so the blind reply is cached.
        let blind_reply = blind
            .entry(item.question.clone())
            .or_insert_with(|| ask("", &item.question))
            .clone();
        if judge(item, &blind_reply, wrong) {
            score.blind += 1;
        } else {
            score.passed += 1;
        }
    }
    scores
}

/// Lexi as the reader: a fresh `Context` and `Mind` per item, the passage
/// read first, then the question — exactly the path `tests/reading.rs` uses.
pub fn ask_lexi(
    lexicon: &lexicon_grammaticae::Lexicon,
    validator: &lexicon_grammaticae::Validator,
    passage: &str,
    question: &str,
) -> String {
    use lexi::answer::{reply_with_mind, Context, Mind};
    let (mut ctx, mut mind) = (Context::new(), Mind::new());
    reply_with_mind(&mut ctx, &mut mind, lexicon, validator, passage);
    reply_with_mind(&mut ctx, &mut mind, lexicon, validator, question)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(answer: &str, task: u32) -> Item {
        Item {
            // Non-empty: `run` asks the control with an EMPTY passage, and a
            // stub tells the two apart by exactly that.
            passage: "A story.".into(),
            question: String::new(),
            answer: answer.into(),
            task,
            skill: String::new(),
            distractors: Vec::new(),
        }
    }

    fn vocab(words: &[&str]) -> BTreeSet<String> {
        words.iter().map(|w| w.to_string()).collect()
    }

    #[test]
    fn a_reply_naming_the_answer_passes() {
        let v = vocab(&["kitchen", "bathroom", "garden"]);
        assert!(judge(&item("kitchen", 1), "John is in the kitchen.", &v));
    }

    /// The reason scoring is strict: containment alone rewards hedging.
    #[test]
    fn a_hedge_naming_another_answer_fails() {
        let v = vocab(&["kitchen", "bathroom", "garden"]);
        assert!(!judge(&item("kitchen", 1), "The kitchen or the bathroom.", &v));
        assert!(!judge(&item("kitchen", 1), "I don't know.", &v));
    }

    /// A polar reply can contain both words ("Yes — though no one saw him"),
    /// so containment cannot judge it; the leading word decides.
    #[test]
    fn polar_answers_are_judged_on_the_leading_word() {
        let v = vocab(&["yes", "no"]);
        assert!(judge(&item("no", 6), "No, he went to the garden.", &v));
        assert!(!judge(&item("no", 6), "Yes — though no one saw him.", &v));
    }

    /// A count is judged on its leading word too: a refusal that happens to
    /// contain the number ("I can't answer that one") is not a count.
    #[test]
    fn counts_are_judged_on_the_leading_word() {
        let v = vocab(&["none", "one", "two"]);
        let count = |answer: &str| Item { question: "How many objects is Mary carrying?".into(), ..item(answer, 7) };
        assert!(judge(&count("one"), "One — Mary is carrying the milk.", &v));
        assert!(!judge(&count("one"), "I can't answer that one.", &v));
        assert!(!judge(&count("two"), "One — though two were dropped.", &v));
    }

    #[test]
    fn list_answers_need_every_member() {
        let v = vocab(&["apple", "football", "milk", "nothing"]);
        assert!(judge(&item("apple,football", 8), "He has the apple and the football.", &v));
        assert!(!judge(&item("apple,football", 8), "He has the apple.", &v));
    }

    #[test]
    fn whole_words_only() {
        // "hall" must not be found inside "hallway".
        let v = vocab(&["hall", "hallway"]);
        assert!(!judge(&item("hall", 1), "She is in the hallway.", &v));
    }

    /// An authored item judges hedging against ITS distractors only, so a
    /// word that is another item's answer does not count against it.
    #[test]
    fn explicit_distractors_replace_the_task_vocabulary() {
        let mut it = item("rain", 0);
        it.skill = "cause and effect".into();
        it.distractors = vec!["snow".into()];
        let vocab = vocab(&["rain", "school", "snow"]);
        assert!(judge(&it, "Because of the rain, she walked to school.", &vocab));
        assert!(!judge(&it, "The rain or the snow.", &vocab));
    }

    #[test]
    fn any_listed_alternative_is_accepted() {
        let mut it = item("saving|saved|money", 0);
        it.skill = "main idea".into();
        it.distractors = vec!["candy".into()];
        let none = BTreeSet::new();
        assert!(judge(&it, "Maya saved her allowance.", &none));
        assert!(judge(&it, "It is about money.", &none));
        assert!(!judge(&it, "It is about candy and money.", &none));
        assert!(!judge(&it, "It is about a telescope.", &none));
    }

    #[test]
    fn run_caps_each_task_and_keeps_failures() {
        let items: Vec<Item> = (0..5).map(|_| item("kitchen", 1)).chain([item("no", 6)]).collect();
        let scores = run(&items, 3, |p, _| {
            if p.is_empty() { "I can't say.".to_string() } else { "the kitchen".to_string() }
        });
        let one = &scores[&item("kitchen", 1).label()];
        assert_eq!(one.total, 3);
        assert_eq!(one.passed, 3);
        assert_eq!(scores[&item("no", 6).label()].failures.len(), 1);
    }

    /// The control: a reply that passes WITHOUT the passage is not reading.
    /// This is the "I can't answer that one" vs gold "one" case.
    #[test]
    fn a_pass_the_bare_question_also_earns_is_blind_not_passed() {
        let items = vec![item("one", 7)];
        let scores = run(&items, 10, |_, _| "I can't answer that one.".to_string());
        let s = &scores[&item("one", 7).label()];
        assert_eq!((s.passed, s.blind, s.failures.len()), (0, 1, 0));
    }

    /// A word-meaning item measures CONTEXT only if no shortcut passes it.
    /// Echoing the passage must fail — so its distractors are words of its
    /// own passage — and the plain answer must pass. The third shortcut,
    /// the dictionary, is what the blind control catches at run time.
    #[test]
    fn word_meaning_items_cannot_be_passed_by_echoing_the_passage() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("benchmarks/grade5.jsonl");
        let items: Vec<Item> = load(&path).unwrap().into_iter().filter(|i| i.skill.contains("word meaning")).collect();
        assert!(items.len() >= 10, "too few to trust: {}", items.len());
        let none = BTreeSet::new();
        for it in &items {
            assert!(!judge(it, &it.passage, &none), "the passage alone passes: {}", it.question);
            let plain = format!("It means {}.", it.answer.split('|').next().unwrap());
            assert!(judge(it, &plain, &none), "the gold answer fails: {}", it.question);
        }
    }
}
