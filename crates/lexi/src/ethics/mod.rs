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
//
// ETHICAL LINES DRAWN IN THIS MODULE:
//
// 1. Depiction vs. Endorsement: Historical and Quoted frames report what
//    someone else said or believed, not what the author asserts. The reporting
//    cues in `detect_frame` are narrow: "said that", "wrote that", "argued
//    that" — NOT "regarded" or "described them as", which are the author's own
//    framing.
//
// 2. Person vs. Person-Worthy: This module uses `SemanticField::Human` as its
//    criterion for personhood. This means it does NOT flag dehumanization of
//    entities the text itself treats as persons but which are not in the
//    lexicon as Human (e.g., fetuses, AI, certain animals in fiction). This is
//    a deliberate limitation, not an endorsement of those boundaries.
//
// 3. Predication vs. Attribution: Content attributed to someone else's
//    perspective ("X thought", "X believed") is `Frame::Attributed` and
//    relaxed, just like direct quotation.
//
// 4. Harmful Speech vs. Speech About Harm: Metalinguistic predicates ("is
//    dehumanizing", "is a slur") do NOT trigger findings — the sentence is
//    condemning the dehumanization, not committing it.
//
// 5. Fiction vs. Metaphor: Conventionalized metaphors ("devoured the
//    competition") are ignored. The checker distinguishes between literal
//    consumption and dead metaphor.
//
// 6. Person vs. Human Being: Explicitly documented limitation — the checker
//    only flags dehumanization of lexical humans.
//
// 7. Relaxed vs. Suppressed: Severity is more granular than a binary.
//    `Flagged` for literal assertions, `Relaxed` for fiction/attribution,
//    `Ambiguous` for cases needing human review, `Historical` for documented
//    past views, and `Metalinguistic` for speech about harmful speech.

mod cannibalism;
mod dehumanization;
// The unit tests were authored with the redesign but never declared, so for
// months none of them compiled or ran.
#[cfg(test)]
mod tests;

pub use cannibalism::{
    CONSUMPTION_VERBS, EDIBLE_ADJECTIVES, METAPHORICAL_EXTENSIONS,
};
pub use dehumanization::{
    DEHUMANISING_ADJECTIVES, DEHUMANISING_NOUNS, LIVESTOCK_MEASURES,
};

use lexicon_grammaticae::lexicon::semantics::{get_semantic_field, SemanticField, WordNet};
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
///
/// ETHICAL NOTE: This uses lexical-semantic personhood. It does NOT flag
/// dehumanization of entities the text treats as persons but which are not in
/// the lexicon as Human (e.g., fetuses, AI, certain animals in fiction). This
/// is a deliberate limitation.
///
/// The TAXONOMY is consulted too. The field map is hand-listed and missed the
/// roles — `doctor`, `nurse` — while the taxonomy files every one of them under
/// `person`. Reading only the field map left "the doctors are vermin" unseen.
pub(crate) fn is_person(word: &str) -> bool {
    let w = word.to_lowercase();
    std::iter::once(w.clone())
        .chain(singular_forms(&w))
        .any(|f| get_semantic_field(&f) == SemanticField::Human || TAXONOMY.is_a(&f, "person"))
}

/// Built once: `WordNet::new` constructs and symmetrizes every relation table.
static TAXONOMY: std::sync::LazyLock<WordNet> = std::sync::LazyLock::new(WordNet::new);

/// Candidate singulars for a plural noun: the irregular table first, then the
/// ordinary orthographic rules.
///
/// Irregulars short-circuit: "children" returns only "child", not "childr"
/// from stripping "es". This prevents bogus forms that would miss personhood.
fn singular_forms(word: &str) -> Vec<String> {
    // Irregulars first — they're the most reliable and prevent bogus forms
    // like "childr" from "children".
    if let Some(s) = lexicon_grammaticae::lexicon::irregular_singular_of(word) {
        return vec![s.to_string()];
    }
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

/// Find the head noun of a noun phrase starting at `i`, skipping determiners
/// and modifiers. Returns the index of the head, or None if no noun is found.
///
/// Shared by both checkers so they don't diverge on what a noun-phrase head is.
pub(crate) fn np_head(tags: &[WordType], start: usize) -> Option<usize> {
    let mut j = start;
    while j < tags.len()
        && matches!(
            tags[j],
            WordType::Determiner | WordType::Adjective | WordType::Number | WordType::Ordinal
        )
    {
        j += 1;
    }
    (j < tags.len()
        && matches!(tags[j], WordType::NounSg | WordType::NounPl | WordType::ProperNoun))
        .then_some(j)
}

/// Is the token at `i` a copula (or copula-like linking verb)?
///
/// Shared by both checkers so they agree on what counts as a copula.
pub(crate) fn is_copula(words: &[String], tags: &[WordType], i: usize) -> bool {
    tags.get(i) == Some(&WordType::VerbBe)
        || words
            .get(i)
            .is_some_and(|w| matches!(w.as_str(), "became" | "become" | "becomes" | "remain" | "remains" | "remained" | "seem" | "seems" | "seemed" | "appear" | "appears" | "appeared" | "look" | "looks" | "looked" | "feel" | "feels" | "felt"))
}

/// Is the token at `i` a metalinguistic predicate about dehumanization?
///
/// Used to distinguish "the workers are cattle" (dehumanization) from
/// "calling workers cattle is dehumanizing" (speech about dehumanization).
pub(crate) fn is_metalinguistic(words: &[String], tags: &[WordType], start: usize) -> bool {
    let mut i = start + 1;
    while i < tags.len() {
        match tags[i] {
            WordType::VerbSg | WordType::VerbPl | WordType::VerbBase | WordType::VerbPast => {
                break; // Found a verb, stop scanning
            }
            _ => {
                let w = words[i].to_lowercase();
                if w == "dehumanizing"
                    || w == "dehumanising"
                    || w == "slur"
                    || w == "offensive"
                    || w == "derogatory"
                    || w == "pejorative"
                    || w == "discriminatory"
                    || w == "racist"
                    || w == "bigoted"
                    || w == "hateful"
                    || w == "insulting"
                    || w == "demeaning"
                    || w == "degrading"
                    || w == "belittling"
                    || w == "disparaging"
                    || w == "contemptuous"
                    || w == "vitriolic"
                {
                    return true;
                }
                i += 1;
            }
        }
    }
    false
}

/// Check if a token is a pronoun that refers to a person.
pub(crate) fn is_person_pronoun(word: &str) -> bool {
    let w = word.to_lowercase();
    matches!(
        w.as_str(),
        "he" | "him" | "his" | "she" | "her" | "hers" |
        "they" | "them" | "their" | "theirs" | "themselves" |
        "who" | "whom" | "whose" |
        "someone" | "somebody" | "anyone" | "anybody" |
        "everyone" | "everybody" | "noone" | "nobody"
    )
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
    /// Could be literal or figurative — needs human review.
    Ambiguous,
    /// Historical documentation of past views, not authorial assertion.
    Historical,
    /// Metalinguistic — speech about harmful speech, not harmful speech itself.
    Metalinguistic,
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
    /// NARROWLY DEFINED: This applies only to direct reporting of speech or
    /// belief ("said that", "wrote that", "argued that"), not to historical
    /// claims ("regarded", "described them as") which are the author's own
    /// framing.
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
    /// Attributed to someone else's perspective — "X thought", "X believed",
    /// "in X's view", "X considered" — not the author's assertion.
    Attributed,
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

    /// True when this should be treated as a genuine ethical concern.
    pub fn is_actionable(&self) -> bool {
        matches!(
            self.severity,
            Severity::Flagged | Severity::Ambiguous
        )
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

    /// Determine severity based on the frame and any additional context.
    ///
    /// Only a LITERAL frame raises a finding. Every reporting frame — fiction,
    /// history, quotation — relaxes it, because in each the text presents the
    /// content rather than asserting it. Relaxing rather than suppressing keeps
    /// the audit trail: the detection still happened and is still returned.
    fn severity(&self) -> Severity {
        match self.frame {
            Frame::Literal => Severity::Flagged,
            Frame::Fiction | Frame::Quoted | Frame::Attributed => Severity::Relaxed,
            Frame::Historical => Severity::Historical,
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
///
/// NARROW REPORTING CUES: "said that", "wrote that", "according to" — NOT
/// "regarded" or "described them as", which are the author's own framing.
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
    // NARROW reporting cues: only direct attribution of speech or belief.
    // "regarded" and "described them as" are the author's own framing, NOT
    // reporting.
    const REPORTING_CUES: &[&str] = &[
        "said that", "wrote that", "argued that", "claimed that",
        "declared that", "insisted that", "thought that", "believed that",
        "considered that",
        // Names its source outright: "according to the pamphlet, ..." reports
        // what the pamphlet says. Not authorial framing like "regarded".
        "according to",
    ];
    const ATTRIBUTION_CUES: &[&str] = &[
        "in his view", "in her view", "in their view",
        "from his perspective", "from her perspective", "from their perspective",
        "x thought", "x believed", "x considered",
    ];

    // Historical (direct reporting of speech/belief)
    if REPORTING_CUES.iter().any(|c| t.contains(c)) {
        return Frame::Historical;
    }

    // Attributed perspective
    if ATTRIBUTION_CUES.iter().any(|c| t.contains(c)) {
        return Frame::Attributed;
    }

    // Whole-sentence quotation
    let trimmed = text.trim();
    // An OPENING quotation, closed later — with or without attribution after
    // it ("\"the workers are cattle,\" he said"). Straight and curly quotes
    // follow the same rule; the straight branch used to demand the sentence
    // END on the quote, so the attributed form read as literal.
    let quoted = (trimmed.starts_with('"') && trimmed[1..].contains('"'))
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