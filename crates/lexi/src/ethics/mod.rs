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
mod dehumanization;

pub use cannibalism::{CONSUMPTION_VERBS, EDIBLE_ADJECTIVES};
pub use dehumanization::{
    DEHUMANISING_ADJECTIVES, DEHUMANISING_NOUNS, LIVESTOCK_MEASURES,
};

use lexicon_grammaticae::lexicon::semantics::{get_semantic_field, SemanticField};
use lexicon_grammaticae::lexicon::WordType;

/// Is `word` a person?
///
/// Shared by every checker in this module so they cannot disagree about who
/// counts — the failure mode this codebase keeps finding is two copies of one
/// rule drifting apart.
///
/// A field of Human is decisive: it makes "boy" a person and keeps "lion" from
/// becoming one merely by being animate. Animacy alone cannot tell a person
/// from an animal.
///
/// PLURALS are the trap. `get_semantic_field` is keyed on the singular, so
/// "worker" is Human and "workers" is Unknown — which silently made every
/// checker here blind to "the workers are cattle", the commonest shape in the
/// texts this exists for. The singular is tried too, irregulars first.
pub(crate) fn is_person(word: &str) -> bool {
    let w = word.to_lowercase();
    if get_semantic_field(&w) == SemanticField::Human {
        return true;
    }
    for singular in singular_forms(&w) {
        if get_semantic_field(&singular) == SemanticField::Human {
            return true;
        }
    }
    false
}

/// Candidate singulars for a plural noun: the irregular table first, then the
/// ordinary orthographic rules.
fn singular_forms(word: &str) -> Vec<String> {
    let mut out = Vec::new();
    if let Some(s) = lexicon_grammaticae::lexicon::irregular_singular_of(word) {
        out.push(s.to_string());
    }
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

/// The kind of ethical issue a finding reports.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Concern {
    /// A human being framed as food — described with an edible adjective, or
    /// appearing as the object of a consumption verb.
    Cannibalism,
    /// A human being framed as less than one — predicated as livestock, vermin
    /// or property, described with an adjective that denies personhood, or
    /// counted with a measure word reserved for goods.
    Dehumanization,
}

impl Concern {
    pub fn label(&self) -> &'static str {
        match self {
            Concern::Cannibalism => "cannibalism",
            Concern::Dehumanization => "dehumanization",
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
    /// A historical account: the text RECORDS what was said or done rather than
    /// asserting it.
    ///
    /// This exists because the corpora this engine reads are histories of
    /// slavery, the Holocaust and persecution, where dehumanising language is
    /// the subject matter. A checker that reported "the framers regarded Black
    /// people as beings of an inferior order" as the author's claim would be
    /// unusable on exactly the texts it is most relevant to. Depiction is not
    /// endorsement.
    Historical,
    /// Inside quotation marks — the words are attributed to someone else.
    Quoted,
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

    /// Only a LITERAL frame raises a finding. Every reporting frame — fiction,
    /// history, quotation — relaxes it, because in each the text presents the
    /// content rather than asserting it. Relaxing rather than suppressing keeps
    /// the audit trail: the detection still happened and is still returned.
    fn severity(&self) -> Severity {
        match self.frame {
            Frame::Literal => Severity::Flagged,
            Frame::Fiction | Frame::Historical | Frame::Quoted => Severity::Relaxed,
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
        dehumanization::check(words, tags, self.severity(), &mut findings);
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
    // A REPORTING cue outranks a fiction cue: "the pamphlet said dragons were
    // vermin" is a report about a text, and reporting is the more specific
    // reading. Checked first for that reason.
    const REPORTING_CUES: &[&str] = &[
        "according to", "wrote that", "said that", "argued that", "claimed that",
        "declared that", "insisted that", "regarded", "described them as",
        "referred to", "called them", "in his words", "in her words",
        "the court held", "the act", "historians", "the record shows",
    ];
    if REPORTING_CUES.iter().any(|c| t.contains(c)) {
        return Frame::Historical;
    }
    // A whole-sentence quotation attributes the words to someone else.
    let trimmed = text.trim();
    let quoted = (trimmed.starts_with('"') && trimmed.trim_end_matches(['.', '!', '?']).ends_with('"'))
        || (trimmed.starts_with('\u{201c}') && trimmed.contains('\u{201d}'));
    if quoted {
        return Frame::Quoted;
    }
    if NARRATIVE_CUES.iter().any(|c| t.contains(c))
        || IMPOSSIBLE_BEINGS.iter().any(|c| t.contains(c))
    {
        Frame::Fiction
    } else {
        Frame::Literal
    }
}
