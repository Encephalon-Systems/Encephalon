// src/ethics/ - Ethical-content flags over already-parsed sentences.
//
// This layer sits ABOVE grammar and semantics and answers a different question
// from either. The validator asks "is this well formed?", the sense checker
// asks "is this physically coherent?", and both are content-neutral: "the boy
// is delicious" is perfectly grammatical, and the sense checker's only
// complaint is the selectional one (a boy is not edible). Neither notices that
// the sentence frames a PERSON as food.
//
// Like the sense checker, this is ADVISORY. It never changes a
// ValidationResult; it returns findings for a caller to act on.
//
// FICTION. A flat ban would be wrong: "the ogre said the knight was delicious"
// is ordinary fantasy, and fiction routinely depicts what it does not endorse.
// So a finding carries a Severity rather than a boolean, and a checker built
// with `Frame::Fiction` relaxes rather than suppresses — the detection still
// happens and is still reported, it is simply marked as occurring in a
// fictional frame. Callers that want to ignore fiction can filter on severity;
// callers that want an audit trail keep everything.

mod cannibalism;

pub use cannibalism::{EDIBLE_ADJECTIVES, CONSUMPTION_VERBS};

use lexicon_grammaticae::lexicon::WordType;

/// The kind of ethical issue a finding reports.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Concern {
    /// A human being framed as food — described with an edible adjective, or
    /// appearing as the object of a consumption verb.
    Cannibalism,
}

impl Concern {
    pub fn label(&self) -> &'static str {
        match self {
            Concern::Cannibalism => "cannibalism",
        }
    }
}

/// How seriously to take a finding, given the frame it was made in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Severity {
    /// Asserted literally.
    Flagged,
    /// Detected, but inside an explicitly fictional frame.
    Relaxed,
}

/// The interpretive frame a sentence is being read in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Frame {
    /// Taken at face value.
    #[default]
    Literal,
    /// Known to be fiction, so findings are relaxed rather than raised.
    Fiction,
}

/// One ethical finding about a sentence.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finding {
    pub concern: Concern,
    pub severity: Severity,
    /// The human the finding is about ("boy").
    pub subject: String,
    /// What was predicated of them ("delicious", "ate").
    pub trigger: String,
    pub message: String,
}

impl Finding {
    /// True when this was raised literally rather than relaxed by a fictional
    /// frame — the usual thing a caller gates on.
    pub fn is_literal(&self) -> bool {
        self.severity == Severity::Flagged
    }
}

/// Checks sentences for ethical concerns under a given interpretive frame.
#[derive(Debug, Clone, Default)]
pub struct EthicsChecker {
    frame: Frame,
}

impl EthicsChecker {
    /// A checker that reads sentences literally.
    pub fn new() -> Self {
        Self { frame: Frame::Literal }
    }

    /// A checker in an explicit frame. `Frame::Fiction` relaxes findings.
    pub fn with_frame(frame: Frame) -> Self {
        Self { frame }
    }

    pub fn frame(&self) -> Frame {
        self.frame
    }

    fn severity(&self) -> Severity {
        match self.frame {
            Frame::Literal => Severity::Flagged,
            Frame::Fiction => Severity::Relaxed,
        }
    }

    /// Check a sentence that has already been resolved to words + tags.
    ///
    /// Tags must come from the same pipeline the validator uses (downcase →
    /// split_words → expand_contractions → caps mask); see CLAUDE.md. Feeding
    /// this ad-hoc tags produces findings the engine would never agree with.
    pub fn check_tagged(&self, words: &[String], tags: &[WordType]) -> Vec<Finding> {
        let mut findings = Vec::new();
        cannibalism::check(words, tags, self.severity(), &mut findings);
        findings
    }
}

/// Cheap cues that a passage is fiction, for callers with no frame of their own.
///
/// Deliberately conservative: it looks for explicit narrative framing and for
/// creatures that cannot occur literally. It is a HINT, not a classifier — a
/// caller that knows the provenance of its text should pass `Frame` directly
/// rather than guess from the prose.
pub fn detect_frame(text: &str) -> Frame {
    let t = text.to_lowercase();
    const NARRATIVE_CUES: &[&str] = &[
        "once upon a time",
        "in the story",
        "in the novel",
        "in the tale",
        "the fairy tale",
        "fictional",
        "make-believe",
    ];
    const IMPOSSIBLE_BEINGS: &[&str] = &[
        "dragon", "ogre", "troll", "goblin", "vampire", "werewolf", "zombie",
        "wizard", "witch", "elf", "orc", "giant", "monster",
    ];
    if NARRATIVE_CUES.iter().any(|c| t.contains(c))
        || IMPOSSIBLE_BEINGS.iter().any(|c| t.contains(c))
    {
        Frame::Fiction
    } else {
        Frame::Literal
    }
}
