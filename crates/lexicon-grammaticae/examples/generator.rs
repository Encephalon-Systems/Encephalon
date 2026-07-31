// examples/generator.rs - Comprehensive grammar generator using DecisionEngine
//
// This generator produces valid English sentences by filling patterns with
// appropriate words from the lexicon, respecting all grammar rules including:
// - Subject-verb agreement
// - Correct be-verb forms (am/is/are/was/were)
// - Singular/plural noun matching
// - Proper pronoun case (subject/object)
// - Article use in subject position
// - Past participles for perfect tenses
// - Noun clauses (embedded questions)
// - Adverbial clauses
// - Relative clauses
// - Passive voice
// - Causative structures
// - Cleft sentences

use colored::*;
use lexicon_grammaticae::lexicon::{Lexicon, WordType, PatternPurpose, Category, Slot};
use lexicon_grammaticae::patterns::init_patterns;
use lexicon_grammaticae::decisions::DecisionEngine;
use lexicon_grammaticae::math::{self, units::{convert, Unit}};
use lexicon_grammaticae::lexicon::numbers::roman::{arabic_to_roman, roman_to_arabic};
use lexicon_grammaticae::validator::{ValidationResult, Validator};
use lexicon_grammaticae::split_words;
use rand::Rng;

/// How many times to re-roll a category until it produces a sentence that
/// actually matches a grammar pattern.
const MAX_ATTEMPTS: usize = 150;

/// Who can be the subject (agent) of a verb.
#[derive(Clone, Copy, PartialEq)]
enum SubjKind {
    /// Only a person: read, write, talk, ...
    Human,
    /// Any creature: eat, sleep, see, ...
    Animate,
    /// No restriction: start, grow, move, ...
    Any,
}

/// A curated verb with its inflections and a coarse selectional frame: who can
/// be its subject, whether it takes / requires a direct object, which nouns
/// make plausible objects (empty = any concrete noun reads fine), and whether
/// the progressive is idiomatic (stative verbs are not: "she is knowing").
struct VerbFrame {
    sg: &'static str,
    base: &'static str,
    past: &'static str,
    part: &'static str,
    ing: &'static str,
    subj: SubjKind,
    takes_obj: bool,
    needs_obj: bool,
    objs: &'static [&'static str],
    progressive: bool,
}

const fn vf(
    sg: &'static str, base: &'static str, past: &'static str, part: &'static str,
    ing: &'static str, subj: SubjKind, takes_obj: bool, needs_obj: bool,
    objs: &'static [&'static str], progressive: bool,
) -> VerbFrame {
    VerbFrame { sg, base, past, part, ing, subj, takes_obj, needs_obj, objs, progressive }
}

/// The generator's verb inventory. Random slot filling draws verbs from here so
/// each verb only ever appears with a subject and object it makes sense with —
/// coherence is built in at selection time, not just filtered afterwards.
static VERB_FRAMES: &[VerbFrame] = &[
    // ingestion
    vf("eats", "eat", "ate", "eaten", "eating", SubjKind::Animate, true, false,
       &["cake", "apple", "bread", "rice"], true),
    vf("drinks", "drink", "drank", "drunk", "drinking", SubjKind::Animate, true, false,
       &["water", "milk", "tea", "coffee"], true),
    // literacy / creation
    vf("reads", "read", "read", "read", "reading", SubjKind::Human, true, false,
       &["book", "letter", "story", "word"], true),
    vf("writes", "write", "wrote", "written", "writing", SubjKind::Human, true, false,
       &["book", "letter", "story", "word", "name"], true),
    vf("makes", "make", "made", "made", "making", SubjKind::Human, true, true,
       &["cake", "table", "chair", "garden"], true),
    vf("buys", "buy", "bought", "bought", "buying", SubjKind::Human, true, true,
       &["book", "car", "house", "phone"], true),
    vf("drives", "drive", "drove", "driven", "driving", SubjKind::Human, true, false,
       &["car"], true),
    vf("cleans", "clean", "cleaned", "cleaned", "cleaning", SubjKind::Human, true, false,
       &["car", "house", "room", "window", "table"], true),
    vf("washes", "wash", "washed", "washed", "washing", SubjKind::Human, true, false,
       &["car", "window", "door", "table"], true),
    // manipulation
    vf("opens", "open", "opened", "opened", "opening", SubjKind::Human, true, true,
       &["door", "window", "letter", "book"], true),
    vf("closes", "close", "closed", "closed", "closing", SubjKind::Human, true, true,
       &["door", "window", "book"], true),
    vf("takes", "take", "took", "taken", "taking", SubjKind::Human, true, true,
       &["book", "letter", "chair", "car"], true),
    vf("holds", "hold", "held", "held", "holding", SubjKind::Animate, true, true,
       &["book", "letter", "phone"], true),
    vf("finds", "find", "found", "found", "finding", SubjKind::Animate, true, true,
       &["book", "letter", "answer", "way", "place"], true),
    vf("keeps", "keep", "kept", "kept", "keeping", SubjKind::Animate, true, true,
       &["book", "letter", "dog", "cat"], true),
    // perception / cognition
    vf("sees", "see", "saw", "seen", "seeing", SubjKind::Animate, true, false,
       &["dog", "cat", "house", "tree", "moon", "city", "friend", "child"], false),
    vf("watches", "watch", "watched", "watched", "watching", SubjKind::Animate, true, false,
       &["dog", "cat", "moon", "child", "friend", "city"], true),
    vf("knows", "know", "knew", "known", "knowing", SubjKind::Human, true, false,
       &["answer", "story", "name", "way", "friend"], false),
    vf("wants", "want", "wanted", "wanted", "wanting", SubjKind::Animate, true, true,
       &[], false),
    vf("needs", "need", "needed", "needed", "needing", SubjKind::Animate, true, true,
       &[], false),
    vf("likes", "like", "liked", "liked", "liking", SubjKind::Animate, true, true,
       &[], false),
    vf("loves", "love", "loved", "loved", "loving", SubjKind::Animate, true, true,
       &[], false),
    vf("learns", "learn", "learned", "learned", "learning", SubjKind::Human, true, false,
       &["word", "story", "song", "name"], true),
    vf("thinks", "think", "thought", "thought", "thinking", SubjKind::Human, false, false,
       &[], true),
    vf("hopes", "hope", "hoped", "hoped", "hoping", SubjKind::Human, false, false,
       &[], true),
    vf("tries", "try", "tried", "tried", "trying", SubjKind::Human, false, false,
       &[], true),
    // communication
    vf("talks", "talk", "talked", "talked", "talking", SubjKind::Human, false, false,
       &[], true),
    vf("speaks", "speak", "spoke", "spoken", "speaking", SubjKind::Human, false, false,
       &[], true),
    vf("says", "say", "said", "said", "saying", SubjKind::Human, true, true,
       &["word", "name"], false),
    vf("tells", "tell", "told", "told", "telling", SubjKind::Human, true, true,
       &["story", "name"], false),
    vf("asks", "ask", "asked", "asked", "asking", SubjKind::Human, true, false,
       &["question", "friend", "man", "woman"], true),
    vf("calls", "call", "called", "called", "calling", SubjKind::Human, true, false,
       &["friend", "child", "man", "woman", "dog", "cat"], true),
    vf("helps", "help", "helped", "helped", "helping", SubjKind::Human, true, false,
       &["friend", "child", "man", "woman", "person"], true),
    vf("meets", "meet", "met", "met", "meeting", SubjKind::Human, true, true,
       &["friend", "man", "woman", "teacher"], true),
    vf("sings", "sing", "sang", "sung", "singing", SubjKind::Animate, true, false,
       &["song"], true),
    vf("plays", "play", "played", "played", "playing", SubjKind::Animate, true, false,
       &["song", "game"], true),
    // bodily / stance (intransitive)
    vf("sleeps", "sleep", "slept", "slept", "sleeping", SubjKind::Animate, false, false,
       &[], true),
    vf("laughs", "laugh", "laughed", "laughed", "laughing", SubjKind::Animate, false, false,
       &[], true),
    vf("smiles", "smile", "smiled", "smiled", "smiling", SubjKind::Animate, false, false,
       &[], true),
    vf("cries", "cry", "cried", "cried", "crying", SubjKind::Animate, false, false,
       &[], true),
    vf("waits", "wait", "waited", "waited", "waiting", SubjKind::Animate, false, false,
       &[], true),
    vf("sits", "sit", "sat", "sat", "sitting", SubjKind::Animate, false, false,
       &[], true),
    vf("stands", "stand", "stood", "stood", "standing", SubjKind::Animate, false, false,
       &[], true),
    vf("listens", "listen", "listened", "listened", "listening", SubjKind::Animate, false, false,
       &[], true),
    vf("runs", "run", "ran", "run", "running", SubjKind::Animate, false, false,
       &[], true),
    vf("walks", "walk", "walked", "walked", "walking", SubjKind::Animate, false, false,
       &[], true),
    vf("works", "work", "worked", "worked", "working", SubjKind::Human, false, false,
       &[], true),
    vf("dances", "dance", "danced", "danced", "dancing", SubjKind::Animate, false, false,
       &[], true),
    // unrestricted-subject verbs (things start, grow, change, move too)
    vf("starts", "start", "started", "started", "starting", SubjKind::Any, false, false,
       &[], true),
    vf("stops", "stop", "stopped", "stopped", "stopping", SubjKind::Any, false, false,
       &[], true),
    vf("changes", "change", "changed", "changed", "changing", SubjKind::Any, false, false,
       &[], true),
    vf("grows", "grow", "grew", "grown", "growing", SubjKind::Any, false, false,
       &[], true),
    vf("moves", "move", "moved", "moved", "moving", SubjKind::Any, false, false,
       &[], true),
];

/// Subjects for verbs requiring a person.
const HUMAN_NOUNS: &[&str] = &["person", "child", "man", "woman", "friend", "teacher", "student"];
/// Additional subjects allowed for merely animate verbs.
const ANIMAL_NOUNS: &[&str] = &["dog", "cat"];
/// Nouns that read naturally inside prepositional phrases ("in the garden") —
/// concrete locations only, so a random preposition still makes sense.
const PLACE_NOUNS: &[&str] = &[
    "house", "room", "garden", "city", "school", "road", "world", "place",
    "door", "window", "table",
];

/// Whether the frame's object can be a person or animal (so a personal
/// pronoun object/patient reads naturally: "helps them", "she is loved").
/// An empty object list means "any concrete thing", which includes people.
fn frame_person_object(f: &VerbFrame) -> bool {
    f.objs.is_empty()
        || f.objs
            .iter()
            .any(|o| HUMAN_NOUNS.contains(o) || ANIMAL_NOUNS.contains(o))
}

/// Regular-ish pluralization for the curated noun pools.
fn pluralize(sg: &str) -> String {
    match sg {
        "person" => "people".to_string(),
        "child" => "children".to_string(),
        "man" => "men".to_string(),
        "woman" => "women".to_string(),
        _ => {
            if let Some(stem) = sg.strip_suffix('y') {
                let prev = stem.chars().last().unwrap_or('a');
                if !"aeiou".contains(prev) {
                    return format!("{}ies", stem);
                }
            }
            if sg.ends_with('s') || sg.ends_with('x') || sg.ends_with("ch") || sg.ends_with("sh") {
                format!("{}es", sg)
            } else {
                format!("{}s", sg)
            }
        }
    }
}

struct SentenceGenerator {
    lexicon: &'static Lexicon,
    /// The real validation engine — every generated candidate must pass the
    /// same grammar reject-checks and semantic sense stage as user input.
    validator: Validator<'static>,
    rng: rand::rngs::ThreadRng,
}

impl SentenceGenerator {
    fn new() -> Self {
        let mut lexicon = Lexicon::new();
        lexicon.load_all();
        init_patterns(&mut lexicon);
        // The composition demo's sub-patterns must be in place before the
        // lexicon is frozen below.
        register_composition_demo(&mut lexicon);
        // Leak the lexicon so a long-lived Validator can borrow it alongside
        // the generator (it lives for the whole program run anyway).
        let lexicon: &'static Lexicon = Box::leak(Box::new(lexicon));

        Self {
            lexicon,
            validator: Validator::new(lexicon),
            rng: rand::thread_rng(),
        }
    }
    
    /// Re-roll `build` until it yields a sentence that matches a real grammar
    /// pattern (no unknown words, satisfies agreement), falling back to the last
    /// attempt so output is always produced.
    fn retry_valid<F, G>(&mut self, mut build: F, fallback: G) -> String
    where
        F: FnMut(&mut Self) -> String,
        G: FnOnce(&mut Self) -> String,
    {
        for _ in 0..MAX_ATTEMPTS {
            let candidate = build(self);
            if self.candidate_ok(&candidate) {
                return candidate;
            }
        }
        // Pattern-based generation failed; emit a curated, grammatical template
        // so the category never degrades to garbage.
        fallback(self)
    }

    /// A candidate is acceptable when every word is known and the whole string
    /// matches at least one grammar pattern (declarative, question, echo,
    /// negative, or fragment). This reuses the validator's matching so generated
    /// output is held to the same standard as validated input.
    fn candidate_ok(&self, sentence: &str) -> bool {
        let words = split_words(&sentence.to_lowercase());
        if words.is_empty() {
            return false;
        }
        let tags = self.lexicon.resolve_sentence(&words);
        if tags.iter().any(|t| *t == WordType::Unknown) {
            return false;
        }
        // Determiner sanity: every a/an/the must introduce a noun (optionally
        // through adjectives/numbers), and "a"/"an" must introduce a *singular*
        // noun. Rejects "An is ..." (stranded) and "An eyes ..." (a + plural).
        for (i, t) in tags.iter().enumerate() {
            if *t == WordType::Determiner {
                let indefinite = matches!(words[i].as_str(), "a" | "an");
                let mut j = i + 1;
                let mut head: Option<WordType> = None;
                while j < tags.len() {
                    match tags[j] {
                        WordType::NounSg | WordType::NounPl => { head = Some(tags[j].clone()); break; }
                        WordType::Adjective | WordType::Number | WordType::Ordinal => j += 1,
                        _ => break,
                    }
                }
                match head {
                    None => return false,
                    Some(WordType::NounPl) if indefinite => return false,
                    _ => {}
                }
            }
        }
        // No two main verbs in a row ("walk tell", "wrote almost laughed") —
        // adverbs in between don't license the chain — unless the first is an
        // auxiliary-like word, which keeps perfect/do forms ("have eaten",
        // "did call") valid.
        let is_main_verb = |t: &WordType| matches!(t,
            WordType::VerbSg | WordType::VerbPl | WordType::VerbBase | WordType::VerbPast);
        let aux_like = |w: &str| matches!(w,
            "have" | "has" | "had" | "do" | "does" | "did"
            | "is" | "are" | "was" | "were" | "be" | "been" | "being" | "am");
        for i in 0..tags.len().saturating_sub(1) {
            if !is_main_verb(&tags[i]) || aux_like(&words[i]) {
                continue;
            }
            let mut j = i + 1;
            while j < tags.len() && tags[j] == WordType::Adverb {
                j += 1;
            }
            if j < tags.len() && is_main_verb(&tags[j]) {
                return false;
            }
        }
        let finite_be = |w: &str| matches!(w, "is" | "am" | "are" | "was" | "were");
        for i in 0..tags.len() {
            // A modal/auxiliary must be followed by a base verb, never a
            // conjugated form ("would is/are", "could went", "should runs")
            // nor another modal ("must ought").
            if tags[i] == WordType::Auxiliary {
                if let Some(next) = words.get(i + 1) {
                    if finite_be(next)
                        || matches!(
                            tags[i + 1],
                            WordType::VerbSg | WordType::VerbPast | WordType::Auxiliary
                        )
                    {
                        return false;
                    }
                }
            }
            // A finite be-verb directly before a subordinating conjunction is
            // broken ("the night is if ...", "the way is while ...").
            if i + 1 < tags.len() && finite_be(&words[i]) && tags[i + 1] == WordType::Conjunction {
                return false;
            }
        }
        // A sentence may not end on a conjunction, auxiliary, stranded
        // preposition, or determiner ("Then if", "...we shall", "learned
        // into.", "opened the").
        if matches!(
            tags.last(),
            Some(WordType::Conjunction)
                | Some(WordType::Auxiliary)
                | Some(WordType::Preposition)
                | Some(WordType::Determiner)
        ) {
            return false;
        }
        // Full validation: the candidate must clear the same engine user input
        // does — pattern match, every grammar reject-check ("you left she",
        // "he do not know", intransitive + object), and the semantic sense
        // stage ("the rock sleeps"). The tag checks above are only cheap
        // short-circuits so most garbage never reaches this call.
        let details = self.validator.validate(sentence);
        if !matches!(details.result, ValidationResult::Valid) {
            return false;
        }
        // sense is None when there is nothing to judge (questions, fragments).
        details.sense.as_ref().map_or(true, |s| s.plausible)
    }

    /// Whether a word is a be-verb or a form of "have" (marks past-participle
    /// position for a following VerbPast slot).
    fn is_be_or_have(w: &str) -> bool {
        matches!(w.to_lowercase().as_str(),
            "is" | "are" | "was" | "were" | "be" | "been" | "being" | "am"
            | "have" | "has" | "had")
    }

    /// Pick a past-tense verb. In participle position (after be/have) use a past
    /// participle ("eaten", "taken"); otherwise use a simple-past form ("ate",
    /// "took") so main-verb slots read correctly.
    fn select_verb_past(&mut self, participle: bool) -> String {
        const SIMPLE_PAST: &[&str] = &[
            "walked", "talked", "played", "worked", "looked", "asked", "turned",
            "moved", "called", "started", "helped", "finished", "changed", "wanted",
            "needed", "stayed", "learned", "lived", "loved", "opened", "closed",
            "tried", "used", "showed", "kept", "left", "held", "told", "said",
            "went", "came", "saw", "ran", "ate", "spoke", "found", "took",
            "thought", "bought", "caught", "met", "heard", "gave", "knew", "wrote",
            "made", "grew", "won", "lost", "sang",
        ];
        const PARTICIPLE: &[&str] = &[
            "walked", "played", "worked", "called", "helped", "finished", "changed",
            "opened", "closed", "kept", "left", "held", "told", "heard", "found",
            "made", "shown", "eaten", "spoken", "taken", "known", "given", "done",
            "seen", "gone", "broken", "chosen", "driven", "written", "grown", "worn",
        ];
        let list = if participle { PARTICIPLE } else { SIMPLE_PAST };
        list[self.rng.gen_range(0..list.len())].to_string()
    }

    /// Pick a verb frame consistent with the syntactic context: progressive
    /// slots need a verb whose progressive is idiomatic, a passive or a direct
    /// object needs a transitive verb, no object forbids an obligatorily-
    /// transitive one, and a *pronoun* object ("helps them") needs a verb whose
    /// object can be a person — never "drinks them".
    fn pick_frame(
        &mut self,
        passive: bool,
        progressive: bool,
        has_object: bool,
        pronoun_object: bool,
    ) -> &'static VerbFrame {
        let candidates: Vec<&'static VerbFrame> = VERB_FRAMES
            .iter()
            .filter(|f| {
                (!progressive || f.progressive)
                    && (if passive || has_object { f.takes_obj } else { !f.needs_obj })
                    && (!pronoun_object || frame_person_object(f))
            })
            .collect();
        candidates[self.rng.gen_range(0..candidates.len())]
    }

    /// Pick a frame satisfying an arbitrary predicate (for the curated templates).
    fn frame_where(&mut self, pred: impl Fn(&VerbFrame) -> bool) -> &'static VerbFrame {
        let candidates: Vec<&'static VerbFrame> =
            VERB_FRAMES.iter().filter(|f| pred(f)).collect();
        candidates[self.rng.gen_range(0..candidates.len())]
    }

    /// A subject the frame licenses, shaped for the slot type and agreeing with
    /// the verb slot's form (a VerbSg needs "he", a VerbPl needs "they"). In a
    /// passive the subject is the verb's patient, so it draws from the frame's
    /// object nouns.
    fn subject_for_frame(
        &mut self,
        frame: &VerbFrame,
        slot: &WordType,
        verb_slot: &WordType,
        passive: bool,
    ) -> String {
        use WordType::*;
        match slot {
            NounSg | NounPl => {
                let pool: Vec<&str> = if passive {
                    if frame.objs.is_empty() {
                        self.common_words_for_type(&NounSg)
                    } else {
                        frame.objs.to_vec()
                    }
                } else {
                    match frame.subj {
                        SubjKind::Human => HUMAN_NOUNS.to_vec(),
                        SubjKind::Animate => {
                            HUMAN_NOUNS.iter().chain(ANIMAL_NOUNS).copied().collect()
                        }
                        SubjKind::Any => self.common_words_for_type(&NounSg),
                    }
                };
                let head = pool[self.rng.gen_range(0..pool.len())];
                match slot {
                    NounPl => pluralize(head),
                    _ => head.to_string(),
                }
            }
            PronounSubj => {
                let pool: Vec<&str> = if passive {
                    // The passive subject is the PATIENT: a person only if the
                    // frame's objects can be people ("she is loved"), otherwise
                    // strictly "it" ("it is opened", never "she is opened").
                    if frame_person_object(frame) {
                        vec!["I", "you", "he", "she", "we", "they"]
                    } else {
                        vec!["it"]
                    }
                } else {
                    match frame.subj {
                        SubjKind::Human => vec!["I", "you", "he", "she", "we", "they"],
                        _ => vec!["I", "you", "he", "she", "it", "we", "they"],
                    }
                };
                // Agree with the verb form: a VerbSg slot needs a 3sg pronoun,
                // a VerbPl slot anything BUT one.
                let pool: Vec<&str> = match verb_slot {
                    VerbSg => pool
                        .into_iter()
                        .filter(|p| matches!(*p, "he" | "she" | "it"))
                        .collect(),
                    VerbPl => pool
                        .into_iter()
                        .filter(|p| !matches!(*p, "he" | "she" | "it"))
                        .collect(),
                    _ => pool,
                };
                if pool.is_empty() {
                    return "it".to_string();
                }
                pool[self.rng.gen_range(0..pool.len())].to_string()
            }
            PronounSg3 => {
                let pool: &[&str] = if passive {
                    if frame_person_object(frame) { &["he", "she"] } else { &["it"] }
                } else if frame.subj == SubjKind::Human {
                    &["he", "she"]
                } else {
                    &["he", "she", "it"]
                };
                pool[self.rng.gen_range(0..pool.len())].to_string()
            }
            _ => self.select_word(slot, None, false),
        }
    }

    // ---- word pickers for curated templates ----
    fn t_noun(&mut self) -> String { self.select_word(&WordType::NounSg, None, false) }
    fn t_noun2(&mut self) -> String { self.select_word(&WordType::NounSg, None, false) }
    fn t_verb_sg(&mut self) -> String { self.select_word(&WordType::VerbSg, None, true) }
    fn t_adj(&mut self) -> String { self.select_word(&WordType::Adjective, None, true) }
    fn t_adv(&mut self) -> String { self.select_word(&WordType::Adverb, None, true) }
    fn t_subj(&mut self) -> &'static str {
        const S: &[&str] = &["he", "she"];
        S[self.rng.gen_range(0..S.len())]
    }
    fn t_pick(&mut self, opts: &[&'static str]) -> &'static str {
        opts[self.rng.gen_range(0..opts.len())]
    }
    fn indefinite(word: &str) -> &'static str {
        match word.chars().next() {
            Some(c) if "aeiou".contains(c.to_ascii_lowercase()) => "an",
            _ => "a",
        }
    }

    /// A living-being noun — safe with every adjective and animate verb pool.
    fn t_being(&mut self) -> String {
        let pool: Vec<&str> = HUMAN_NOUNS.iter().chain(ANIMAL_NOUNS).copied().collect();
        pool[self.rng.gen_range(0..pool.len())].to_string()
    }

    // ---- curated, guaranteed-grammatical fallback templates ----
    // Used when pattern-based generation cannot produce a valid sentence, so a
    // category never degrades to garbage. Each one is built from a VerbFrame,
    // so subject, verb, and object are semantically compatible by construction.
    fn template_sentence(&mut self) -> String {
        let f = self.frame_where(|f| !f.takes_obj && f.subj != SubjKind::Any);
        let n = self.subject_for_frame(f, &WordType::NounSg, &WordType::VerbSg, false);
        let a = self.t_adv();
        capitalize(&format!("The {} {} {}.", n, f.sg, a))
    }
    fn template_passive(&mut self) -> String {
        let f = self.frame_where(|f| f.takes_obj && !f.objs.is_empty());
        let n = f.objs[self.rng.gen_range(0..f.objs.len())];
        capitalize(&format!("The {} was {}.", n, f.part))
    }
    fn template_relative(&mut self) -> String {
        let f = self.frame_where(|f| !f.takes_obj && f.subj != SubjKind::Any);
        let n = self.subject_for_frame(f, &WordType::NounSg, &WordType::VerbSg, false);
        let a = self.t_adj();
        capitalize(&format!("The {} that {} is {}.", n, f.sg, a))
    }
    fn template_cleft(&mut self) -> String {
        let f = self.frame_where(|f| !f.takes_obj && f.subj != SubjKind::Any);
        let n = self.subject_for_frame(f, &WordType::NounSg, &WordType::VerbSg, false);
        capitalize(&format!("It was the {} that {}.", n, f.past))
    }
    fn template_causative(&mut self) -> String {
        let s = self.t_subj().to_string();
        let f = self.frame_where(|f| f.takes_obj && !f.objs.is_empty());
        let n = f.objs[self.rng.gen_range(0..f.objs.len())];
        capitalize(&format!("{} had the {} {}.", s, n, f.part))
    }
    fn template_comparative(&mut self) -> String {
        let (n1, n2) = (self.t_noun(), self.t_noun2());
        let c = self.t_pick(&["bigger", "smaller", "faster", "slower", "stronger",
            "older", "taller", "larger", "shorter", "louder"]);
        capitalize(&format!("The {} is {} than the {}.", n1, c, n2))
    }
    fn template_coordinated(&mut self) -> String {
        let f1 = self.frame_where(|f| !f.takes_obj && f.subj != SubjKind::Any);
        let f2 = self.frame_where(|f| !f.takes_obj && f.subj != SubjKind::Any);
        let n1 = self.subject_for_frame(f1, &WordType::NounSg, &WordType::VerbSg, false);
        let n2 = self.subject_for_frame(f2, &WordType::NounSg, &WordType::VerbSg, false);
        capitalize(&format!("The {} {} and the {} {}.", n1, f1.sg, n2, f2.sg))
    }
    fn template_existential(&mut self) -> String {
        let a = self.t_adj();
        let n = self.t_being();
        capitalize(&format!("There is {} {} {}.", Self::indefinite(&a), a, n))
    }
    fn template_noun_clause(&mut self) -> String {
        let s = self.t_subj().to_string();
        let a = self.t_adj();
        capitalize(&format!("I think that {} is {}.", s, a))
    }
    fn template_adverbial(&mut self) -> String {
        let s = self.t_subj().to_string();
        let f = self.frame_where(|f| !f.takes_obj && f.subj == SubjKind::Human);
        let a = self.t_adj();
        capitalize(&format!("{} {} when she is {}.", s, f.sg, a))
    }
    fn template_appended(&mut self) -> String {
        self.t_pick(&["Or am I?", "Or so I thought.", "Not that it matters.", "Then again."]).to_string()
    }
    fn template_discourse(&mut self) -> String {
        self.t_pick(&["All things considered", "Little did I know", "In other words", "By and large"]).to_string()
    }
    fn template_question(&mut self) -> String {
        let n = self.t_being();
        let a = self.t_adj();
        capitalize(&format!("Is the {} {}?", n, a))
    }
    fn template_echo(&mut self) -> String {
        let s = self.t_subj().to_string();
        let f = self.frame_where(|f| f.takes_obj && f.subj != SubjKind::Any);
        capitalize(&format!("{} {} what?", s, f.sg))
    }
    fn template_negative(&mut self) -> String {
        let s = self.t_subj().to_string();
        let a = self.t_adj();
        capitalize(&format!("{} is not {}.", s, a))
    }
    fn template_fragment(&mut self) -> String {
        let a = self.t_adj();
        let n = self.t_being();
        capitalize(&format!("The {} {}", a, n))
    }

    /// Generate a random declarative sentence
    fn generate_random_sentence(&mut self) -> String {
        // Composition sub-patterns (category-tagged) and frames with `Slot::sub`
        // slots are excluded: generate_from_pattern fills word slots only, and
        // sub-patterns are phrase shapes, not sentences.
        let pattern_names: Vec<String> = self.lexicon.patterns.iter()
            .filter(|p| p.purpose == PatternPurpose::Sentence
                && p.category.is_none()
                && p.slots.iter().all(|s| s.sub.is_none()))
            .map(|p| p.name.clone())
            .collect();
        
        if pattern_names.is_empty() {
            return "No sentence patterns found.".to_string();
        }
        
        let idx = self.rng.gen_range(0..pattern_names.len());
        let pattern_name = &pattern_names[idx];
        
        let pattern = self.lexicon.patterns.iter()
            .find(|p| &p.name == pattern_name)
            .expect("Pattern not found")
            .clone();
        
        self.generate_from_pattern(&pattern)
    }
    
    /// Generate a random WH-question
    fn generate_random_question(&mut self) -> String {
        let pattern_names: Vec<String> = self.lexicon.patterns.iter()
            .filter(|p| p.purpose == PatternPurpose::Question)
            .map(|p| p.name.clone())
            .collect();
        
        if pattern_names.is_empty() {
            return "No question patterns found.".to_string();
        }
        
        let idx = self.rng.gen_range(0..pattern_names.len());
        let pattern_name = &pattern_names[idx];
        
        let pattern = self.lexicon.patterns.iter()
            .find(|p| &p.name == pattern_name)
            .expect("Pattern not found")
            .clone();
        
        self.generate_from_pattern(&pattern)
    }
    
    /// Generate a random echo question
    fn generate_random_echo_question(&mut self) -> String {
        let pattern_names: Vec<String> = self.lexicon.patterns.iter()
            .filter(|p| p.purpose == PatternPurpose::EchoQuestion)
            .map(|p| p.name.clone())
            .collect();
        
        if pattern_names.is_empty() {
            return "No echo question patterns found.".to_string();
        }
        
        let idx = self.rng.gen_range(0..pattern_names.len());
        let pattern_name = &pattern_names[idx];
        
        let pattern = self.lexicon.patterns.iter()
            .find(|p| &p.name == pattern_name)
            .expect("Pattern not found")
            .clone();
        
        self.generate_from_pattern(&pattern)
    }
    
    /// Generate a random negative sentence
    fn generate_random_negative(&mut self) -> String {
        let pattern_names: Vec<String> = self.lexicon.patterns.iter()
            .filter(|p| p.purpose == PatternPurpose::Negative)
            .map(|p| p.name.clone())
            .collect();
        
        if pattern_names.is_empty() {
            return "No negative patterns found.".to_string();
        }
        
        let idx = self.rng.gen_range(0..pattern_names.len());
        let pattern_name = &pattern_names[idx];
        
        let pattern = self.lexicon.patterns.iter()
            .find(|p| &p.name == pattern_name)
            .expect("Pattern not found")
            .clone();
        
        self.generate_from_pattern(&pattern)
    }
    
    /// Generate a random valid fragment (noun phrases, etc.)
    fn generate_random_fragment(&mut self) -> String {
        let pattern_names: Vec<String> = self.lexicon.patterns.iter()
            .filter(|p| p.purpose == PatternPurpose::ValidFragment || p.purpose == PatternPurpose::Fragment)
            .map(|p| p.name.clone())
            .collect();
        
        if pattern_names.is_empty() {
            return "No fragment patterns found.".to_string();
        }
        
        let idx = self.rng.gen_range(0..pattern_names.len());
        let pattern_name = &pattern_names[idx];
        
        let pattern = self.lexicon.patterns.iter()
            .find(|p| &p.name == pattern_name)
            .expect("Pattern not found")
            .clone();
        
        self.generate_from_pattern(&pattern)
    }
    
    /// Generate a random noun clause (like "what you are", "where he lives")
    fn generate_random_noun_clause(&mut self) -> String {
        let pattern_names: Vec<String> = self.lexicon.patterns.iter()
            .filter(|p| p.name.starts_with("nom_") || 
                        p.name.starts_with("frag_what_") || 
                        p.name.starts_with("frag_where_") || 
                        p.name.starts_with("frag_who_") ||
                        p.name == "frag_what_you_are")
            .map(|p| p.name.clone())
            .collect();
        
        if pattern_names.is_empty() {
            return "what you are".to_string();
        }
        
        let idx = self.rng.gen_range(0..pattern_names.len());
        let pattern_name = &pattern_names[idx];
        
        let pattern = self.lexicon.patterns.iter()
            .find(|p| &p.name == pattern_name)
            .expect("Pattern not found")
            .clone();
        
        self.generate_from_pattern(&pattern)
    }
    
    /// Generate a random adverbial clause (like "when I arrive", "because he left")
    fn generate_random_adverbial_clause(&mut self) -> String {
        let pattern_names: Vec<String> = self.lexicon.patterns.iter()
            .filter(|p| p.name.starts_with("adv_"))
            .map(|p| p.name.clone())
            .collect();

        if pattern_names.is_empty() {
            return "when I arrive".to_string();
        }

        let idx = self.rng.gen_range(0..pattern_names.len());
        let pattern_name = &pattern_names[idx];

        let pattern = self.lexicon.patterns.iter()
            .find(|p| &p.name == pattern_name)
            .expect("Pattern not found")
            .clone();

        // The conjunction that opens an adverbial clause must be a subordinator
        // ("when", "because", "unless") — never a coordinator ("and", "so"). The
        // generic Conjunction pool mixes both, so pin the leading conjunction to
        // a KB-vetted adverbial subordinator instead of leaving it to chance.
        // Single-word subordinators only: a slot holds one token, so multiword
        // KB entries ("so that", "as long as") can't fill a lone conjunction slot.
        let subordinators: Vec<&str> = DecisionEngine::new(self.lexicon)
            .function_word
            .adverbial_subordinators()
            .into_iter()
            .filter(|s| !s.contains(' '))
            .collect();
        let conj_slot = pattern.slots.iter()
            .position(|s| !s.optional && s.word_type == WordType::Conjunction);
        if let (Some(slot), false) = (conj_slot, subordinators.is_empty()) {
            let chosen = subordinators[self.rng.gen_range(0..subordinators.len())];
            return self.generate_from_pattern_with(&pattern, &[(slot, chosen)]);
        }

        self.generate_from_pattern(&pattern)
    }
    
    /// Generate a random advanced multi-clause sentence ("X slept after Y ran.",
    /// "He ran and she walked and they sat."). These patterns carry the `mc_` /
    /// `mcx_` prefixes (src/patterns/advanced/).
    fn generate_random_advanced_sentence(&mut self) -> String {
        let pattern_names: Vec<String> = self.lexicon.patterns.iter()
            .filter(|p| p.name.starts_with("mc_") || p.name.starts_with("mcx_"))
            .map(|p| p.name.clone())
            .collect();

        if pattern_names.is_empty() {
            return "the dog slept and the cat ran".to_string();
        }

        let idx = self.rng.gen_range(0..pattern_names.len());
        let pattern_name = &pattern_names[idx];

        let pattern = self.lexicon.patterns.iter()
            .find(|p| &p.name == pattern_name)
            .expect("Pattern not found")
            .clone();

        self.generate_from_pattern(&pattern)
    }

    /// Generate a random relative clause fragment
    fn generate_random_relative_clause(&mut self) -> String {
        let pattern_names: Vec<String> = self.lexicon.patterns.iter()
            .filter(|p| p.name.starts_with("rel_"))
            .map(|p| p.name.clone())
            .collect();
        
        if pattern_names.is_empty() {
            return "the cat that sleeps".to_string();
        }
        
        let idx = self.rng.gen_range(0..pattern_names.len());
        let pattern_name = &pattern_names[idx];
        
        let pattern = self.lexicon.patterns.iter()
            .find(|p| &p.name == pattern_name)
            .expect("Pattern not found")
            .clone();
        
        self.generate_from_pattern(&pattern)
    }
    
    /// Generate a random passive sentence
    fn generate_random_passive(&mut self) -> String {
        let pattern_names: Vec<String> = self.lexicon.patterns.iter()
            .filter(|p| p.name.starts_with("passive_"))
            .map(|p| p.name.clone())
            .collect();
        
        if pattern_names.is_empty() {
            return "The cat was fed".to_string();
        }
        
        let idx = self.rng.gen_range(0..pattern_names.len());
        let pattern_name = &pattern_names[idx];
        
        let pattern = self.lexicon.patterns.iter()
            .find(|p| &p.name == pattern_name)
            .expect("Pattern not found")
            .clone();
        
        self.generate_from_pattern(&pattern)
    }
    
    /// Generate a random causative sentence (have/get something done)
    fn generate_random_causative(&mut self) -> String {
        let pattern_names: Vec<String> = self.lexicon.patterns.iter()
            .filter(|p| p.name.starts_with("caus_"))
            .map(|p| p.name.clone())
            .collect();
        
        if pattern_names.is_empty() {
            return "I had my car washed".to_string();
        }
        
        let idx = self.rng.gen_range(0..pattern_names.len());
        let pattern_name = &pattern_names[idx];
        
        let pattern = self.lexicon.patterns.iter()
            .find(|p| &p.name == pattern_name)
            .expect("Pattern not found")
            .clone();

        // A causative reads "X has the car washed" / "X makes him wash the
        // car": the matrix verb must be a have/make-form, and the patient +
        // participle must come from one transitive frame — otherwise random
        // fills yield "She cleaned a car slept". Pin those slots when the
        // pattern has that shape, plus a human matrix subject (dummy "it"
        // can't order a car washed).
        let is_verb = |t: &WordType| matches!(t,
            WordType::VerbSg | WordType::VerbPl | WordType::VerbBase | WordType::VerbPast);
        let mut overrides: Vec<(usize, &'static str)> = Vec::new();
        let matrix = pattern.slots.iter().position(|s| is_verb(&s.word_type));
        if let Some(v1) = matrix {
            if matches!(
                pattern.slots.first().map(|s| &s.word_type),
                Some(WordType::PronounSubj) | Some(WordType::PronounSg3)
            ) {
                const CAUSERS: &[&str] = &["he", "she"];
                overrides.push((0, CAUSERS[self.rng.gen_range(0..CAUSERS.len())]));
            }
            // "have the <noun> <participle>" — patient must be a THING you can
            // have serviced, so only inanimate-object frames qualify.
            let past_clause = (v1 + 1..pattern.slots.len())
                .find(|&j| matches!(pattern.slots[j].word_type, WordType::VerbPast))
                .and_then(|vp| {
                    let nn = (v1 + 1..vp).rev().find(|&j| {
                        matches!(pattern.slots[j].word_type, WordType::NounSg | WordType::NounPl)
                    })?;
                    Some((nn, vp))
                });
            if let Some((nn, vp)) = past_clause {
                let have = match pattern.slots[v1].word_type {
                    WordType::VerbSg => "has",
                    WordType::VerbPast => "had",
                    _ => "have",
                };
                let frame = self
                    .frame_where(|f| f.takes_obj && !f.objs.is_empty() && !frame_person_object(f));
                let head = frame.objs[self.rng.gen_range(0..frame.objs.len())];
                let noun = match pattern.slots[nn].word_type {
                    WordType::NounPl => pluralize(head),
                    _ => head.to_string(),
                };
                overrides.push((v1, have));
                overrides.push((nn, noun.leak()));
                overrides.push((vp, frame.part));
            } else if (v1 + 1..pattern.slots.len()).any(|j| {
                matches!(pattern.slots[j].word_type, WordType::PronounObj)
                    && matches!(
                        pattern.slots.get(j + 1).map(|s| &s.word_type),
                        Some(WordType::VerbBase) | Some(WordType::VerbPl)
                    )
            }) {
                // "makes him wash the window" — a bare-verb small clause after
                // an object pronoun takes a make-form matrix; the embedded
                // verb is planned as usual.
                let make = match pattern.slots[v1].word_type {
                    WordType::VerbSg => "makes",
                    WordType::VerbPast => "made",
                    _ => "make",
                };
                overrides.push((v1, make));
            }
        }
        self.generate_from_pattern_with(&pattern, &overrides)
    }

    /// Generate a random cleft sentence (it was X that Y)
    fn generate_random_cleft(&mut self) -> String {
        let pattern_names: Vec<String> = self.lexicon.patterns.iter()
            .filter(|p| p.name.starts_with("cleft_"))
            .map(|p| p.name.clone())
            .collect();
        
        if pattern_names.is_empty() {
            return "It was John who called".to_string();
        }
        
        let idx = self.rng.gen_range(0..pattern_names.len());
        let pattern_name = &pattern_names[idx];
        
        let pattern = self.lexicon.patterns.iter()
            .find(|p| &p.name == pattern_name)
            .expect("Pattern not found")
            .clone();

        // A cleft pivots on dummy "it" ("It was the dog that barked"); pin a
        // leading pronoun slot so the sentence doesn't open with "She is the
        // story..." instead.
        if matches!(
            pattern.slots.first().map(|s| &s.word_type),
            Some(WordType::PronounSubj) | Some(WordType::PronounSg3)
        ) {
            self.generate_from_pattern_with(&pattern, &[(0, "it")])
        } else {
            self.generate_from_pattern(&pattern)
        }
    }

    /// Generate a random comparative sentence
    fn generate_random_comparative(&mut self) -> String {
        let pattern_names: Vec<String> = self.lexicon.patterns.iter()
            .filter(|p| p.name.starts_with("comp_") || p.name.starts_with("superl_") || p.name.starts_with("prop_"))
            .map(|p| p.name.clone())
            .collect();
        
        if pattern_names.is_empty() {
            return "She is taller than him".to_string();
        }
        
        let idx = self.rng.gen_range(0..pattern_names.len());
        let pattern_name = &pattern_names[idx];
        
        let pattern = self.lexicon.patterns.iter()
            .find(|p| &p.name == pattern_name)
            .expect("Pattern not found")
            .clone();
        
        self.generate_from_pattern(&pattern)
    }
    
    /// Generate a random coordinated structure (both...and, either...or, etc.)
    fn generate_random_coordinated(&mut self) -> String {
        let pattern_names: Vec<String> = self.lexicon.patterns.iter()
            .filter(|p| p.name.starts_with("coord_"))
            .map(|p| p.name.clone())
            .collect();
        
        if pattern_names.is_empty() {
            return "Both John and Mary came".to_string();
        }
        
        let idx = self.rng.gen_range(0..pattern_names.len());
        let pattern_name = &pattern_names[idx];
        
        let pattern = self.lexicon.patterns.iter()
            .find(|p| &p.name == pattern_name)
            .expect("Pattern not found")
            .clone();
        
        self.generate_from_pattern(&pattern)
    }
    
    /// Generate a random existential there sentence
    fn generate_random_existential(&mut self) -> String {
        let pattern_names: Vec<String> = self.lexicon.patterns.iter()
            .filter(|p| p.name.starts_with("exist_"))
            .map(|p| p.name.clone())
            .collect();
        
        if pattern_names.is_empty() {
            return "There is a cat".to_string();
        }
        
        let idx = self.rng.gen_range(0..pattern_names.len());
        let pattern_name = &pattern_names[idx];

        let pattern = self.lexicon.patterns.iter()
            .find(|p| &p.name == pattern_name)
            .expect("Pattern not found")
            .clone();

        // Existential patterns encode "there" as their first Adverb slot; pin
        // it so the sentence really is existential ("There is a cat", not
        // "Probably is a cat"). Non-be verb slots take locative-inversion
        // verbs ("There stood a man", never "There keep the books").
        let mut overrides: Vec<(usize, &'static str)> = Vec::new();
        if let Some(i) = pattern
            .slots
            .iter()
            .position(|s| matches!(s.word_type, WordType::Adverb))
        {
            overrides.push((i, "there"));
        }
        const INVERSION_VERBS: &[(&str, &str, &str)] = &[
            ("stands", "stand", "stood"),
            ("sits", "sit", "sat"),
            ("lives", "live", "lived"),
            ("waits", "wait", "waited"),
        ];
        for (i, s) in pattern.slots.iter().enumerate() {
            let (sg, base, past) =
                INVERSION_VERBS[self.rng.gen_range(0..INVERSION_VERBS.len())];
            match s.word_type {
                WordType::VerbSg => overrides.push((i, sg)),
                WordType::VerbPl | WordType::VerbBase => overrides.push((i, base)),
                WordType::VerbPast => overrides.push((i, past)),
                _ => {}
            }
        }
        self.generate_from_pattern_with(&pattern, &overrides)
    }

    /// Generate a random appended clause ("Or am I?", "Or so I thought", "Not that it matters")
    fn generate_random_appended(&mut self) -> String {
        let pattern_names: Vec<String> = self.lexicon.patterns.iter()
            .filter(|p| p.name.starts_with("appended_"))
            .map(|p| p.name.clone())
            .collect();

        if pattern_names.is_empty() {
            return "Or am I?".to_string();
        }

        let idx = self.rng.gen_range(0..pattern_names.len());
        let pattern_name = &pattern_names[idx];
        let pattern = self.lexicon.patterns.iter()
            .find(|p| &p.name == pattern_name)
            .expect("Pattern not found")
            .clone();

        self.generate_from_pattern(&pattern)
    }

    /// Generate a random discourse marker ("All things considered", "Little did I know")
    fn generate_random_discourse_marker(&mut self) -> String {
        let pattern_names: Vec<String> = self.lexicon.patterns.iter()
            .filter(|p| p.name.starts_with("disc_"))
            .map(|p| p.name.clone())
            .collect();

        if pattern_names.is_empty() {
            return "All things considered".to_string();
        }

        let idx = self.rng.gen_range(0..pattern_names.len());
        let pattern_name = &pattern_names[idx];
        let pattern = self.lexicon.patterns.iter()
            .find(|p| &p.name == pattern_name)
            .expect("Pattern not found")
            .clone();

        self.generate_from_pattern(&pattern)
    }

    /// Generate a random sentence by filling pattern slots with words from the lexicon.
    /// Uses a two-pass approach: first locate and generate the subject, then fill
    /// the remaining slots — so VerbBe agreement works even in inverted patterns
    /// like "Or am I?" where the verb precedes the subject.
    fn generate_from_pattern(&mut self, pattern: &lexicon_grammaticae::lexicon::Pattern) -> String {
        self.generate_from_pattern_with(pattern, &[])
    }

    /// Like `generate_from_pattern`, but with fixed words for specific slots
    /// (e.g. existential patterns encode "there" as a plain Adverb slot, which
    /// must not be filled with a random adverb).
    fn generate_from_pattern_with(
        &mut self,
        pattern: &lexicon_grammaticae::lexicon::Pattern,
        overrides: &[(usize, &str)],
    ) -> String {
        use WordType::*;
        let slots = &pattern.slots;
        let n = slots.len();
        let mut words: Vec<Option<String>> = vec![None; n];
        for (idx, w) in overrides {
            if *idx < n {
                words[*idx] = Some(w.to_string());
            }
        }

        // Decide up front which optional slots are realized, so the frame
        // planning below sees the sentence's actual shape. Overridden slots
        // are always realized.
        let included: Vec<bool> = slots
            .iter()
            .enumerate()
            .map(|(i, s)| words[i].is_some() || !s.optional || self.rng.gen_bool(0.8))
            .collect();

        let is_verb_slot =
            |t: &WordType| matches!(t, VerbSg | VerbPl | VerbBase | VerbPast | VerbIng);
        let is_subject_slot =
            |t: &WordType| matches!(t, NounSg | NounPl | PronounSubj | PronounSg3);

        // Phase 1 — semantic frame planning. For every main-verb slot pick a
        // curated VerbFrame, then fill that verb's subject and object slots
        // with words the frame licenses, so "the rock hopes" or "eats a car"
        // never get generated in the first place.
        for i in 0..n {
            if !included[i] || words[i].is_some() || !is_verb_slot(&slots[i].word_type) {
                continue;
            }
            // A finite verb slot directly before a VerbPast slot is the perfect
            // auxiliary, not a main verb: fill it with a have-form and let the
            // participle be planned when its own slot comes up.
            if matches!(slots[i].word_type, VerbSg | VerbPl) {
                let next = (i + 1..n)
                    .filter(|&j| included[j])
                    .find(|&j| !matches!(slots[j].word_type, Adverb));
                if next.is_some_and(|j| matches!(slots[j].word_type, VerbPast)) {
                    words[i] = Some(
                        if matches!(slots[i].word_type, VerbSg) { "has" } else { "have" }
                            .to_string(),
                    );
                    continue;
                }
            }
            // The nearest preceding realized non-adverb slot decides voice:
            // be + VerbPast is a passive ("was washed"), so the pattern's
            // subject is the verb's PATIENT, not its agent; have + VerbPast is
            // a perfect and needs the participle form too.
            let prev = (0..i)
                .rev()
                .filter(|&j| included[j])
                .find(|&j| !matches!(slots[j].word_type, Adverb));
            let prev_is_be = prev.is_some_and(|j| matches!(slots[j].word_type, VerbBe));
            let perfect = prev.is_some_and(|j| {
                matches!(words[j].as_deref(), Some("has") | Some("have") | Some("had"))
            });
            let passive = prev_is_be && matches!(slots[i].word_type, VerbPast);
            let progressive = matches!(slots[i].word_type, VerbIng);
            // This verb's subject: the nearest preceding realized subject slot.
            let subj_slot = (0..i)
                .rev()
                .filter(|&j| included[j])
                .find(|&j| is_subject_slot(&slots[j].word_type));
            // Direct object: the first noun / object pronoun after the verb,
            // reached through NP-internal slots only (a preposition, clause
            // boundary, or verb in between means there is no direct object).
            let mut obj_slot = None;
            for j in i + 1..n {
                if !included[j] {
                    continue;
                }
                match slots[j].word_type {
                    Adverb | Determiner | Adjective | Number | Ordinal => continue,
                    NounSg | NounPl | PronounObj => {
                        obj_slot = Some(j);
                        break;
                    }
                    _ => break,
                }
            }
            let pronoun_object =
                obj_slot.is_some_and(|o| matches!(slots[o].word_type, PronounObj));
            let frame = self.pick_frame(passive, progressive, obj_slot.is_some(), pronoun_object);
            words[i] = Some(
                match slots[i].word_type {
                    VerbSg => frame.sg,
                    VerbPl | VerbBase => frame.base,
                    VerbPast => if passive || perfect { frame.part } else { frame.past },
                    VerbIng => frame.ing,
                    _ => unreachable!(),
                }
                .to_string(),
            );
            if let Some(s) = subj_slot {
                if words[s].is_none() {
                    words[s] = Some(self.subject_for_frame(
                        frame,
                        &slots[s].word_type,
                        &slots[i].word_type,
                        passive,
                    ));
                }
            }
            if let Some(o) = obj_slot {
                if words[o].is_none()
                    && matches!(slots[o].word_type, NounSg | NounPl)
                    && !frame.objs.is_empty()
                {
                    let head = frame.objs[self.rng.gen_range(0..frame.objs.len())];
                    words[o] = Some(match slots[o].word_type {
                        NounPl => pluralize(head),
                        _ => head.to_string(),
                    });
                }
            }
        }

        let subject_index = (0..n).find(|&j| included[j] && is_subject_slot(&slots[j].word_type));

        // Phase 2 — fill every remaining realized slot in order. Because the
        // fill is in order, a slot's clause subject is already known when a
        // be-verb needs to agree with it.
        for idx in 0..n {
            if words[idx].is_some() || !included[idx] {
                continue;
            }
            let slot = &slots[idx];
            let after_subject = subject_index.map(|si| idx > si).unwrap_or(false);
            // The nearest preceding filled subject word, for be-agreement.
            let mut clause_subject = (0..idx)
                .rev()
                .filter(|&j| included[j] && is_subject_slot(&slots[j].word_type))
                .find_map(|j| words[j].clone());
            // Inverted clause ("Is the teacher happy?", "There is a cat"): a
            // be-verb with no preceding subject agrees with the subject that
            // FOLLOWS it — fill that slot now so the be-form can be chosen.
            if matches!(slot.word_type, VerbBe) && clause_subject.is_none() {
                if let Some(j) = (idx + 1..n)
                    .filter(|&j| included[j])
                    .find(|&j| is_subject_slot(&slots[j].word_type))
                {
                    if words[j].is_none() {
                        words[j] = Some(self.select_word(&slots[j].word_type, None, true));
                    }
                    clause_subject = words[j].clone();
                }
            }
            // The nearest preceding realized slot outside the current NP,
            // for the predicate/oblique noun heuristics below.
            let np_anchor = (0..idx)
                .rev()
                .filter(|&j| included[j])
                .find(|&j| {
                    !matches!(
                        slots[j].word_type,
                        Determiner | Adjective | Adverb | Number | Ordinal
                    )
                })
                .map(|j| &slots[j].word_type);
            let word = if slot.word_type == VerbPast {
                // Past participle only when directly preceded by a be-verb or
                // "have" form (passive / perfect); otherwise a simple past.
                let participle = idx > 0
                    && words[idx - 1].as_deref().map_or(false, Self::is_be_or_have);
                self.select_verb_past(participle)
            } else if matches!(slot.word_type, VerbBe)
                && matches!(np_anchor, Some(Auxiliary))
            {
                // A be-verb after a modal is uninflected: "will be taken",
                // never "will is taken".
                "be".to_string()
            } else if matches!(slot.word_type, NounSg | NounPl)
                && matches!(np_anchor, Some(Preposition))
            {
                // A noun reached from a preposition (through NP-internal
                // slots) is an oblique — use a place-like noun so the PP
                // reads naturally ("in the garden", not "in the person").
                let head = PLACE_NOUNS[self.rng.gen_range(0..PLACE_NOUNS.len())];
                match slot.word_type {
                    NounPl => pluralize(head),
                    _ => head.to_string(),
                }
            } else if matches!(slot.word_type, NounSg | NounPl)
                && matches!(np_anchor, Some(VerbBe))
                && clause_subject.is_some()
            {
                // A predicate noun ("the friends are the ___") equates with the
                // subject; abstract role nouns read naturally with anything.
                const PREDICATE_NOUNS: &[&str] =
                    &["problem", "question", "answer", "story", "dream", "reason"];
                let head = PREDICATE_NOUNS[self.rng.gen_range(0..PREDICATE_NOUNS.len())];
                match slot.word_type {
                    NounPl => pluralize(head),
                    _ => head.to_string(),
                }
            } else if matches!(slot.word_type, Adverb)
                && matches!(np_anchor, Some(VerbBe))
                && (idx + 1..n).all(|j| !included[j])
            {
                // A lone sentence-final adverb after "be" must be predicative:
                // "He is here.", never "He is very."
                const BE_FINAL_ADVERBS: &[&str] = &["here", "there", "away", "alone", "well"];
                BE_FINAL_ADVERBS[self.rng.gen_range(0..BE_FINAL_ADVERBS.len())].to_string()
            } else if matches!(slot.word_type, Adverb) && {
                let next = (idx + 1..n).find(|&j| included[j]);
                matches!(
                    next.map(|j| &slots[j].word_type),
                    Some(VerbSg | VerbPl | VerbBase | VerbPast | VerbIng | VerbBe)
                )
            } {
                // An adverb right before a verb sits mid-position; place/degree
                // words don't ("It is *away* said"). Use manner/frequency ones.
                const MID_ADVERBS: &[&str] = &[
                    "quietly", "slowly", "carefully", "certainly", "probably",
                    "finally", "already", "still", "just", "often", "never",
                    "always", "sometimes", "suddenly",
                ];
                MID_ADVERBS[self.rng.gen_range(0..MID_ADVERBS.len())].to_string()
            } else if matches!(slot.word_type, Adverb) && {
                let next = (idx + 1..n).find(|&j| included[j]);
                matches!(next.map(|j| &slots[j].word_type), Some(Adjective))
            } {
                // An adverb grading an adjective must be a degree word
                // ("really useful", not "loudly useful").
                const DEGREE_ADVERBS: &[&str] =
                    &["very", "quite", "really", "truly", "almost", "nearly"];
                DEGREE_ADVERBS[self.rng.gen_range(0..DEGREE_ADVERBS.len())].to_string()
            } else {
                self.select_word(&slot.word_type, clause_subject.as_deref(), after_subject)
            };
            words[idx] = Some(word);
        }

        // Pass 3: correct a/an articles now that all following words are known.
        for idx in 0..n {
            if pattern.slots[idx].word_type == WordType::Determiner {
                if let Some(ref current) = words[idx].clone() {
                    if matches!(current.as_str(), "a" | "an") {
                        // Find the next filled slot word to determine a vs. an
                        let next_word = (idx + 1..n)
                            .find_map(|j| words[j].as_deref());
                        if let Some(next) = next_word {
                            let decisions = DecisionEngine::new(self.lexicon);
                            words[idx] = Some(
                                decisions.determiner.select_article_for_word(
                                    Some(next),
                                    &mut self.rng,
                                )
                            );
                        }
                    }
                }
            }
        }

        let result_words: Vec<String> = words.into_iter().flatten().collect();
        if result_words.is_empty() {
            return "...".to_string();
        }

        // Build sentence
        let mut sentence = result_words.join(" ");

        // Add appropriate punctuation
        if pattern.purpose == PatternPurpose::Question || pattern.purpose == PatternPurpose::EchoQuestion {
            if !sentence.ends_with('?') {
                sentence.push('?');
            }
        } else if pattern.purpose == PatternPurpose::ValidFragment || pattern.purpose == PatternPurpose::Fragment {
            // No punctuation for fragments
        } else if !sentence.ends_with('.') && !sentence.ends_with('!') && !sentence.ends_with('?') {
            sentence.push('.');
        }

        capitalize(&sentence)
    }

    /// Generate a sentence from a *composed* frame (Lever C): each `Slot::sub`
    /// slot is realized by picking a random sub-pattern of its category and
    /// filling that sub-pattern's word slots. A handful of noun-phrase shapes
    /// plus one frame thus yield many distinct sentences.
    fn generate_composed(&mut self, frame: &str) -> String {
        let frame_slots = match self.lexicon.patterns.iter().find(|p| p.name == frame) {
            Some(p) => p.slots.clone(),
            None => return "...".to_string(),
        };

        let mut words: Vec<String> = Vec::new();
        for slot in &frame_slots {
            if let Some(cat) = slot.sub.clone() {
                // Realize the sub-phrase: pick a random sub-pattern in the
                // category and fill each of its word slots.
                let shapes: Vec<Vec<Slot>> = self
                    .lexicon
                    .patterns
                    .iter()
                    .filter(|p| p.category.as_ref() == Some(&cat))
                    .map(|p| p.slots.clone())
                    .collect();
                if shapes.is_empty() {
                    continue;
                }
                let shape = shapes[self.rng.gen_range(0..shapes.len())].clone();
                for s in &shape {
                    words.push(self.select_word(&s.word_type, None, false));
                }
            } else {
                words.push(self.select_word(&slot.word_type, None, false));
            }
        }

        // Correct a/an now that the following words are known (disjoint field
        // borrows: DecisionEngine reads the lexicon, rng is borrowed mutably).
        let decisions = DecisionEngine::new(self.lexicon);
        for i in 0..words.len() {
            if matches!(words[i].as_str(), "a" | "an") {
                if let Some(next) = words.get(i + 1).cloned() {
                    words[i] = decisions
                        .determiner
                        .select_article_for_word(Some(&next), &mut self.rng);
                }
            }
        }

        let mut sentence = words.join(" ");
        sentence.push('.');
        capitalize(&sentence)
    }

    /// Select a word based on its type, with agreement rules
    fn select_word(&mut self, word_type: &WordType, subject: Option<&str>, after_subject: bool) -> String {
        let decisions = DecisionEngine::new(self.lexicon);
        
        match word_type {
            WordType::VerbBe => {
                decisions.verb.select_verb(word_type, subject, &mut self.rng)
            }
            // Patterns encode the required verb form in the slot type, so trust it directly.
            // VerbSg = 3rd-person singular ("runs"), VerbPl = base/plural form ("run").
            // Drawn from the frame table: never an obligatorily-transitive verb
            // (no object is guaranteed to follow here), and an inanimate known
            // subject restricts the pool to unrestricted-subject verbs.
            WordType::VerbSg | WordType::VerbPl => {
                let subj_lc = subject.map(|s| s.to_lowercase());
                let animate_subject = subj_lc.as_deref().map_or(true, |s| {
                    HUMAN_NOUNS.contains(&s)
                        || ANIMAL_NOUNS.contains(&s)
                        || matches!(s, "i" | "you" | "he" | "she" | "we" | "they")
                        || HUMAN_NOUNS
                            .iter()
                            .chain(ANIMAL_NOUNS)
                            .any(|n| pluralize(n) == s)
                });
                let f = self.frame_where(|f| {
                    !f.needs_obj && (animate_subject || f.subj == SubjKind::Any)
                });
                match word_type {
                    WordType::VerbSg => f.sg.to_string(),
                    _ => f.base.to_string(),
                }
            }
            WordType::VerbPast => {
                // Default to a simple-past form; participle position is handled
                // explicitly in generate_from_pattern via select_verb_past(true).
                self.select_verb_past(false)
            }
            WordType::Determiner => {
                if !after_subject {
                    // Only pass the subject word as a hint when it's a noun, not a pronoun.
                    // Pronouns don't take articles ("an it" is wrong).
                    const PRONOUNS: &[&str] = &[
                        "i", "you", "he", "she", "it", "we", "they",
                        "me", "him", "her", "us", "them",
                    ];
                    let noun_hint = subject.as_ref().and_then(|s| {
                        if PRONOUNS.contains(&s.to_lowercase().as_str()) {
                            None
                        } else {
                            Some(s.as_ref())
                        }
                    });
                    decisions.determiner.select_article_for_word(noun_hint, &mut self.rng)
                } else {
                    decisions.determiner.select_any_determiner(&mut self.rng)
                }
            }
            WordType::PronounObj => {
                // Object pronouns for object positions
                let pronouns = vec!["me", "him", "her", "us", "them"];
                let idx = self.rng.gen_range(0..pronouns.len());
                pronouns[idx].to_string()
            }
            WordType::ProperNoun => {
                // Proper nouns are title-cased wherever they appear.
                let names = self.common_words_for_type(word_type);
                capitalize(names[self.rng.gen_range(0..names.len())])
            }
            WordType::PronounSubj => {
                // Subject pronouns for subject positions
                let pronouns = vec!["I", "you", "he", "she", "it", "we", "they"];
                let idx = self.rng.gen_range(0..pronouns.len());
                pronouns[idx].to_string()
            }
            WordType::PronounSg3 => {
                let pronouns = vec!["he", "she", "it"];
                let idx = self.rng.gen_range(0..pronouns.len());
                pronouns[idx].to_string()
            }
            _ => {
                let common = self.common_words_for_type(word_type);
                if !common.is_empty() {
                    return common[self.rng.gen_range(0..common.len())].to_string();
                }
                let words = self.lexicon.list_words_by_type(word_type);
                let filtered: Vec<&String> = words.iter().filter(|w| !w.contains(' ')).collect();
                if !filtered.is_empty() {
                    filtered[self.rng.gen_range(0..filtered.len())].clone()
                } else if !words.is_empty() {
                    words[self.rng.gen_range(0..words.len())].clone()
                } else {
                    self.fallback_word(word_type)
                }
            }
        }
    }

    fn common_words_for_type(&self, word_type: &WordType) -> Vec<&'static str> {
        match word_type {
            WordType::NounSg => vec![
                "dog", "cat", "book", "car", "house", "person", "day", "time",
                "hand", "eye", "water", "door", "room", "word", "place", "child",
                "man", "woman", "friend", "life", "thing", "way", "year", "night",
                "morning", "mind", "world", "city", "school", "job", "name",
                "story", "fact", "idea", "question", "answer", "problem", "dream",
                "heart", "voice", "sun", "moon", "tree", "road", "wall", "table",
                "chair", "window", "letter", "phone", "garden", "light", "moment",
            ],
            WordType::NounPl => vec![
                "dogs", "cats", "books", "cars", "houses", "people", "days", "times",
                "hands", "eyes", "words", "doors", "rooms", "children", "men",
                "women", "friends", "lives", "things", "years", "nights", "minds",
                "cities", "schools", "names", "stories", "facts", "ideas",
                "questions", "answers", "problems", "dreams", "hearts", "voices",
                "trees", "roads", "walls", "tables", "chairs", "windows", "letters",
                "phones", "gardens", "lights", "moments", "thoughts", "feelings",
            ],
            // No statives: "she is knowing / wanting / needing / liking" is
            // not idiomatic English, so those -ing forms are left out.
            WordType::VerbIng => vec![
                "running", "walking", "talking", "eating", "singing", "going",
                "coming", "dancing", "stopping", "playing", "working",
                "sleeping", "reading", "writing", "thinking",
                "helping", "making", "telling",
                "asking", "calling", "meeting", "leaving", "starting", "finishing",
                "changing", "growing", "learning", "holding", "moving", "opening",
                "finding", "trying", "watching", "waiting", "laughing",
                "sitting", "standing", "listening", "smiling", "crying", "hoping",
            ],
            WordType::Adjective => vec![
                "good", "bad", "great", "small", "big", "old", "new", "happy",
                "sad", "angry", "calm", "tired", "beautiful", "ugly", "fast",
                "slow", "kind", "smart", "brave", "scared", "strong", "weak",
                "hot", "cold", "soft", "hard", "clean", "dirty", "open", "busy",
                "ready", "true", "simple", "easy", "difficult", "right", "wrong",
                "dark", "bright", "long", "short", "young", "late", "early",
                "quiet", "loud", "free", "full", "empty", "rich", "poor", "safe",
                "strange", "familiar", "important", "useful", "interesting",
            ],
            WordType::Adverb => vec![
                "quickly", "slowly", "happily", "sadly", "very", "quite", "really",
                "always", "never", "sometimes", "often", "today", "now", "then",
                "here", "there", "soon", "later", "easily", "carefully", "quietly",
                "loudly", "gently", "well", "also", "still", "just", "already",
                "almost", "even", "probably", "certainly", "definitely", "suddenly",
                "finally", "again", "away", "back", "together", "deeply", "clearly",
                "simply", "nearly", "truly", "mostly", "strongly", "calmly",
            ],
            WordType::Preposition => vec![
                "in", "on", "at", "to", "for", "of", "with", "by", "from",
                "about", "into", "through", "before", "after", "above", "below",
                "between", "under", "over", "near", "behind", "without", "like",
                "until", "since", "along", "across", "beside", "beyond", "past",
            ],
            WordType::Conjunction => vec![
                "and", "but", "or", "so", "yet", "because", "since", "if",
                "although", "though", "when", "while", "unless", "that",
            ],
            // Recognizable given names / cities only — the full 774-name list
            // includes obscure lowercase surnames ("alcorn") that read badly.
            WordType::ProperNoun => vec![
                "anna", "john", "emma", "james", "maria", "peter", "sarah",
                "david", "paris", "london", "rome",
            ],
            _ => vec![],
        }
    }

    /// Fallback words for when lexicon lookup fails
    fn fallback_word(&self, word_type: &WordType) -> String {
        match word_type {
            WordType::NounSg => "cat".to_string(),
            WordType::NounPl => "cats".to_string(),
            WordType::VerbSg => "runs".to_string(),
            WordType::VerbPl => "run".to_string(),
            WordType::VerbBe => "is".to_string(),
            WordType::VerbPast => "eaten".to_string(),
            WordType::PronounSubj => "he".to_string(),
            WordType::PronounObj => "him".to_string(),
            WordType::PronounSg3 => "it".to_string(),
            WordType::Adjective => "happy".to_string(),
            WordType::Adverb => "quickly".to_string(),
            WordType::Preposition => "to".to_string(),
            WordType::Conjunction => "and".to_string(),
            WordType::QuestionWord => "what".to_string(),
            WordType::Determiner => "the".to_string(),
            WordType::Number => "one".to_string(),
            WordType::Auxiliary => "can".to_string(),
            WordType::Ordinal => "first".to_string(),
            WordType::Interjection => "oh".to_string(),
            _ => "something".to_string(),
        }
    }
}

/// Register a small composition grammar for the demo: two (singular) noun-phrase
/// shapes and one SVO frame. Singular NPs + a `VerbSg` frame keep every generated
/// sentence agreement-correct (the composed match path is structural only).
fn register_composition_demo(lex: &mut Lexicon) {
    lex.add_subpattern(
        Category::NounPhrase,
        "gen_np_det_noun",
        vec![Slot::req(WordType::Determiner), Slot::req(WordType::NounSg)],
    );
    lex.add_subpattern(
        Category::NounPhrase,
        "gen_np_det_adj_noun",
        vec![
            Slot::req(WordType::Determiner),
            Slot::req(WordType::Adjective),
            Slot::req(WordType::NounSg),
        ],
    );
    lex.add_pattern_with_purpose(
        "gen_comp_svo",
        vec![
            Slot::sub(Category::NounPhrase),
            Slot::req(WordType::VerbSg),
            Slot::sub(Category::NounPhrase),
        ],
        PatternPurpose::Sentence,
    );
}

/// Capitalize the first letter of a string
fn capitalize(s: &str) -> String {
    let mut chars = s.chars();
    match chars.next() {
        None => s.to_string(),
        Some(first) => {
            let mut result = first.to_uppercase().to_string();
            result.extend(chars);
            result
        }
    }
}

fn main() {
    println!();
    println!("{}", "╔══════════════════════════════════════════════════════════╗".cyan());
    println!("{}", "║         RANDOM VALID SENTENCE GENERATOR                  ║".cyan().bold());
    println!("{}", "║  Using the lexicon and pattern system                    ║".cyan());
    println!("{}", "╚══════════════════════════════════════════════════════════╝".cyan());
    println!();
    
    let mut generator = SentenceGenerator::new();
    
    let total_patterns = generator.lexicon.patterns.len();
    let sentence_patterns = generator.lexicon.get_sentence_patterns().len();
    let question_patterns = generator.lexicon.get_question_patterns().len();
    let neg_patterns = generator.lexicon.get_negative_patterns().len();
    let echo_patterns = generator.lexicon.get_echo_patterns().len();
    let advanced_patterns = generator.lexicon.get_advanced_patterns().len();
    let fragment_patterns = generator.lexicon.get_patterns_by_purpose(PatternPurpose::ValidFragment).len() +
                            generator.lexicon.get_patterns_by_purpose(PatternPurpose::Fragment).len();

    println!("{}", format!("✓ Loaded {} grammar patterns", total_patterns).green().bold());
    println!("   • {} sentence patterns", sentence_patterns);
    println!("   • {} question patterns", question_patterns);
    println!("   • {} negative patterns", neg_patterns);
    println!("   • {} echo patterns", echo_patterns);
    println!("   • {} fragment patterns", fragment_patterns);
    println!("   • {} advanced multi-clause patterns", advanced_patterns);
    println!();
    
    // Generate 5 declarative sentences
    println!("{}", "════════════════════════════════════════════════════════".green().dimmed());
    println!("{}", " DECLARATIVE SENTENCES".white().bold());
    println!("{}", "════════════════════════════════════════════════════════".green().dimmed());
    
    for i in 1..=5 {
        let sentence = generator.retry_valid(|g| g.generate_random_sentence(), |g| g.template_sentence());
        println!("{:>2}. {}", format!("{}", i).green().bold(), sentence);
    }
    
    println!();
    
    // Generate 5 WH-questions
    println!("{}", "════════════════════════════════════════════════════════".green().dimmed());
    println!("{}", " WH- QUESTIONS".white().bold());
    println!("{}", "════════════════════════════════════════════════════════".green().dimmed());
    
    for i in 1..=5 {
        let sentence = generator.retry_valid(|g| g.generate_random_question(), |g| g.template_question());
        println!("{:>2}. {}", format!("{}", i).green().bold(), sentence);
    }
    
    println!();
    
    // Generate 5 echo questions
    println!("{}", "════════════════════════════════════════════════════════".green().dimmed());
    println!("{}", " ECHO QUESTIONS".white().bold());
    println!("{}", "════════════════════════════════════════════════════════".green().dimmed());
    
    for i in 1..=5 {
        let sentence = generator.retry_valid(|g| g.generate_random_echo_question(), |g| g.template_echo());
        println!("{:>2}. {}", format!("{}", i).green().bold(), sentence);
    }
    
    println!();
    
    // Generate 5 negative sentences
    println!("{}", "════════════════════════════════════════════════════════".green().dimmed());
    println!("{}", " NEGATIVE SENTENCES".white().bold());
    println!("{}", "════════════════════════════════════════════════════════".green().dimmed());
    
    for i in 1..=5 {
        let sentence = generator.retry_valid(|g| g.generate_random_negative(), |g| g.template_negative());
        println!("{:>2}. {}", format!("{}", i).green().bold(), sentence);
    }
    
    println!();

    // Generate 5 advanced multi-clause sentences
    println!("{}", "════════════════════════════════════════════════════════".green().dimmed());
    println!("{}", " COMPLEX (MULTI-CLAUSE) SENTENCES".white().bold());
    println!("{}", "════════════════════════════════════════════════════════".green().dimmed());

    for i in 1..=5 {
        let sentence = generator.retry_valid(
            |g| g.generate_random_advanced_sentence(),
            |_| "the dog slept and the cat ran".to_string(),
        );
        println!("{:>2}. {}", format!("{}", i).green().bold(), sentence);
    }

    println!();

    // Generate 5 valid fragments
    println!("{}", "════════════════════════════════════════════════════════".green().dimmed());
    println!("{}", " VALID FRAGMENTS".white().bold());
    println!("{}", "════════════════════════════════════════════════════════".green().dimmed());
    
    for i in 1..=5 {
        let sentence = generator.retry_valid(|g| g.generate_random_fragment(), |g| g.template_fragment());
        println!("{:>2}. {}", format!("{}", i).green().bold(), sentence);
    }
    
    println!();
    
    // Generate 5 noun clauses
    println!("{}", "════════════════════════════════════════════════════════".green().dimmed());
    println!("{}", " NOUN CLAUSES (what you are, etc.)".white().bold());
    println!("{}", "════════════════════════════════════════════════════════".green().dimmed());
    
    for i in 1..=5 {
        let sentence = generator.retry_valid(|g| g.generate_random_noun_clause(), |g| g.template_noun_clause());
        println!("{:>2}. {}", format!("{}", i).green().bold(), sentence);
    }
    
    println!();
    
    // Generate 5 adverbial clauses
    println!("{}", "════════════════════════════════════════════════════════".green().dimmed());
    println!("{}", " ADVERBIAL CLAUSES".white().bold());
    println!("{}", "════════════════════════════════════════════════════════".green().dimmed());
    
    for i in 1..=5 {
        let sentence = generator.retry_valid(|g| g.generate_random_adverbial_clause(), |g| g.template_adverbial());
        println!("{:>2}. {}", format!("{}", i).green().bold(), sentence);
    }
    
    println!();
    
    // Generate 5 relative clauses
    println!("{}", "════════════════════════════════════════════════════════".green().dimmed());
    println!("{}", " RELATIVE CLAUSES".white().bold());
    println!("{}", "════════════════════════════════════════════════════════".green().dimmed());
    
    for i in 1..=5 {
        let sentence = generator.retry_valid(|g| g.generate_random_relative_clause(), |g| g.template_relative());
        println!("{:>2}. {}", format!("{}", i).green().bold(), sentence);
    }
    
    println!();
    
    // Generate 5 passive sentences
    println!("{}", "════════════════════════════════════════════════════════".green().dimmed());
    println!("{}", " PASSIVE SENTENCES".white().bold());
    println!("{}", "════════════════════════════════════════════════════════".green().dimmed());
    
    for i in 1..=5 {
        let sentence = generator.retry_valid(|g| g.generate_random_passive(), |g| g.template_passive());
        println!("{:>2}. {}", format!("{}", i).green().bold(), sentence);
    }
    
    println!();
    
    // Generate 5 causative sentences
    println!("{}", "════════════════════════════════════════════════════════".green().dimmed());
    println!("{}", " CAUSATIVE SENTENCES".white().bold());
    println!("{}", "════════════════════════════════════════════════════════".green().dimmed());
    
    for i in 1..=5 {
        let sentence = generator.retry_valid(|g| g.generate_random_causative(), |g| g.template_causative());
        println!("{:>2}. {}", format!("{}", i).green().bold(), sentence);
    }
    
    println!();
    
    // Generate 5 cleft sentences
    println!("{}", "════════════════════════════════════════════════════════".green().dimmed());
    println!("{}", " CLEFT SENTENCES".white().bold());
    println!("{}", "════════════════════════════════════════════════════════".green().dimmed());
    
    for i in 1..=5 {
        let sentence = generator.retry_valid(|g| g.generate_random_cleft(), |g| g.template_cleft());
        println!("{:>2}. {}", format!("{}", i).green().bold(), sentence);
    }
    
    println!();
    
    // Generate 5 comparative sentences
    println!("{}", "════════════════════════════════════════════════════════".green().dimmed());
    println!("{}", " COMPARATIVE SENTENCES".white().bold());
    println!("{}", "════════════════════════════════════════════════════════".green().dimmed());
    
    for i in 1..=5 {
        let sentence = generator.retry_valid(|g| g.generate_random_comparative(), |g| g.template_comparative());
        println!("{:>2}. {}", format!("{}", i).green().bold(), sentence);
    }
    
    println!();
    
    // Generate 5 coordinated structures
    println!("{}", "════════════════════════════════════════════════════════".green().dimmed());
    println!("{}", " COORDINATED STRUCTURES".white().bold());
    println!("{}", "════════════════════════════════════════════════════════".green().dimmed());
    
    for i in 1..=5 {
        let sentence = generator.retry_valid(|g| g.generate_random_coordinated(), |g| g.template_coordinated());
        println!("{:>2}. {}", format!("{}", i).green().bold(), sentence);
    }
    
    println!();
    
    // Generate 5 existential there sentences
    println!("{}", "════════════════════════════════════════════════════════".green().dimmed());
    println!("{}", " EXISTENTIAL THERE SENTENCES".white().bold());
    println!("{}", "════════════════════════════════════════════════════════".green().dimmed());
    
    for i in 1..=5 {
        let sentence = generator.retry_valid(|g| g.generate_random_existential(), |g| g.template_existential());
        println!("{:>2}. {}", format!("{}", i).green().bold(), sentence);
    }
    
    println!();

    // Generate 5 appended clauses
    println!("{}", "════════════════════════════════════════════════════════".green().dimmed());
    println!("{}", " APPENDED CLAUSES (Or am I?, Or so I thought, ...)".white().bold());
    println!("{}", "════════════════════════════════════════════════════════".green().dimmed());

    for i in 1..=5 {
        let sentence = generator.retry_valid(|g| g.generate_random_appended(), |g| g.template_appended());
        println!("{:>2}. {}", format!("{}", i).green().bold(), sentence);
    }

    println!();

    // Generate 5 discourse markers
    println!("{}", "════════════════════════════════════════════════════════".green().dimmed());
    println!("{}", " DISCOURSE MARKERS (All things considered, ...)".white().bold());
    println!("{}", "════════════════════════════════════════════════════════".green().dimmed());

    for i in 1..=5 {
        let sentence = generator.retry_valid(|g| g.generate_random_discourse_marker(), |g| g.template_discourse());
        println!("{:>2}. {}", format!("{}", i).green().bold(), sentence);
    }

    println!();

    // Demonstrate metric <-> imperial unit conversion
    println!("{}", "════════════════════════════════════════════════════════".green().dimmed());
    println!("{}", " UNIT CONVERSIONS (metric <-> imperial)".white().bold());
    println!("{}", "════════════════════════════════════════════════════════".green().dimmed());

    // Units grouped by dimension so a randomly chosen from/to pair always shares
    // a dimension (and therefore converts). Each row picks a random group, two
    // distinct units from it, and a random value.
    let unit_groups: [&[Unit]; 4] = [
        &[Unit::Millimeter, Unit::Centimeter, Unit::Meter, Unit::Kilometer,
          Unit::Inch, Unit::Foot, Unit::Yard, Unit::Mile],
        &[Unit::Milligram, Unit::Gram, Unit::Kilogram, Unit::Ounce, Unit::Pound, Unit::Stone],
        &[Unit::Milliliter, Unit::Liter, Unit::FluidOunce, Unit::Cup,
          Unit::Pint, Unit::Quart, Unit::Gallon],
        &[Unit::Celsius, Unit::Fahrenheit, Unit::Kelvin],
    ];
    for i in 1..=7 {
        let group = unit_groups[generator.rng.gen_range(0..unit_groups.len())];
        let from = group[generator.rng.gen_range(0..group.len())];
        let mut to = group[generator.rng.gen_range(0..group.len())];
        while to == from {
            to = group[generator.rng.gen_range(0..group.len())];
        }
        // Random value in 1.0..=100.0 with one decimal place.
        let value = generator.rng.gen_range(10..=1000) as f64 / 10.0;
        if let Some(result) = convert(value, from, to) {
            let line = format!("{} {} = {:.2} {}", value, from.symbol(), result, to.symbol());
            println!("{:>2}. {}", format!("{}", i).green().bold(), line);
        }
    }

    println!();

    // Demonstrate Arabic <-> Roman numeral conversion
    println!("{}", "════════════════════════════════════════════════════════".green().dimmed());
    println!("{}", " ROMAN NUMERALS (arabic <-> roman)".white().bold());
    println!("{}", "════════════════════════════════════════════════════════".green().dimmed());

    // Arabic -> Roman, with random values across the full range (0 -> "N").
    for i in 1..=4 {
        let n = generator.rng.gen_range(0..=3999u32);
        if let Some(roman) = arabic_to_roman(n) {
            println!("{:>2}. {} = {}", format!("{}", i).green().bold(), n, roman);
        }
    }
    // Roman -> Arabic: roll a random value, render it, then parse it back.
    for i in 5..=8 {
        let n = generator.rng.gen_range(0..=3999u32);
        if let Some(roman) = arabic_to_roman(n) {
            if let Some(back) = roman_to_arabic(&roman) {
                println!("{:>2}. {} = {}", format!("{}", i).green().bold(), roman, back);
            }
        }
    }

    println!();

    // Arithmetic statements: generate a claim, confirm the grammar layer accepts
    // it as a well-formed statement, then run the gated truth checker. Some are
    // deliberately false to show grammar and truth are independent verdicts.
    println!("{}", "════════════════════════════════════════════════════════".green().dimmed());
    println!("{}", " ARITHMETIC STATEMENTS (generate → validate → truth)".white().bold());
    println!("{}", "════════════════════════════════════════════════════════".green().dimmed());

    for i in 1..=6 {
        let a = generator.rng.gen_range(2..=12);
        let b = generator.rng.gen_range(2..=9);
        let (op, correct) = match generator.rng.gen_range(0..3) {
            0 => ('+', a + b),
            1 => ('*', a * b),
            _ => ('-', a - b),
        };
        // Half the time, assert a wrong result so the truth checker has to catch it.
        let shown = if generator.rng.gen_bool(0.5) {
            correct
        } else {
            correct + generator.rng.gen_range(1..=3)
        };
        let stmt = format!("{} {} {} = {}", a, op, b, shown);
        let words = split_words(&stmt);
        let grammar = if math::is_arithmetic_statement(&words) {
            "✓ valid".green()
        } else {
            "✗ invalid".red()
        };
        let truth = match math::check_arithmetic_truth(&words) {
            Some(t) if t.holds => "✓ true".green(),
            Some(_) => "✗ false".red(),
            None => "—".dimmed(),
        };
        println!("{:>2}. {:<14} grammar {} · truth {}",
            format!("{}", i).green().bold(), stmt, grammar, truth);
    }

    println!();

    // Symbolic algebra & calculus: drive the CAS engine the way the :calc REPL
    // command does, including products that need integration by parts.
    println!("{}", "════════════════════════════════════════════════════════".green().dimmed());
    println!("{}", " CALCULUS ENGINE (:calc — diff / integrate / solve / lim)".white().bold());
    println!("{}", "════════════════════════════════════════════════════════".green().dimmed());

    // Each row is freshly randomized across the five operations, with randomized
    // coefficients, exponents, functions, points, and orders. The candidate
    // forms are all within the CAS engine's capabilities, so every row evaluates.
    for i in 0..8 {
        let a = generator.rng.gen_range(2..=5);
        let n = generator.rng.gen_range(2..=4);
        let src: String = match generator.rng.gen_range(0..5) {
            // Differentiation.
            0 => {
                let forms = [
                    format!("diff x^{}", n),
                    format!("d/dx sin({}*x)", a),
                    format!("d/dx exp({}*x)", a),
                    "diff x*sin(x)".to_string(),
                    "d/dx exp(x^2)".to_string(),
                    format!("diff cos({}*x)", a),
                    "diff ln(x)".to_string(),
                ];
                forms[generator.rng.gen_range(0..forms.len())].clone()
            }
            // Integration (curated integrable forms).
            1 => {
                let forms = [
                    format!("integrate x^{}", n),
                    format!("integrate {}*x^{} + x", a, n),
                    "integrate x*sin(x)".to_string(),
                    "integrate x*exp(x)".to_string(),
                    "integrate x^2*exp(x)".to_string(),
                    "integrate ln(x)".to_string(),
                    format!("integrate sin({}*x)", a),
                    "integrate cos(x)".to_string(),
                ];
                forms[generator.rng.gen_range(0..forms.len())].clone()
            }
            // Solve a quadratic with integer roots (clean output).
            2 => {
                let r1: i32 = generator.rng.gen_range(-5..=5);
                let mut r2: i32 = generator.rng.gen_range(-5..=5);
                if r1 == 0 && r2 == 0 { r2 = 1; }
                let b = -(r1 + r2);
                let c = r1 * r2;
                let mut e = String::from("x^2");
                if b != 0 { e += &format!(" {} {}*x", if b > 0 { "+" } else { "-" }, b.abs()); }
                if c != 0 { e += &format!(" {} {}", if c > 0 { "+" } else { "-" }, c.abs()); }
                format!("solve {} = 0", e)
            }
            // Limits (substitution-safe or classic special limits).
            3 => {
                let p = generator.rng.gen_range(1..=4);
                let forms = [
                    "lim x->0 sin(x)/x".to_string(),
                    "lim x->0 tan(x)/x".to_string(),
                    format!("lim x->0 sin({}*x)/x", a),
                    format!("lim x->{} x^2", p),
                    format!("lim x->{} x^2 + {}*x", p, a),
                ];
                forms[generator.rng.gen_range(0..forms.len())].clone()
            }
            // Taylor series.
            _ => {
                let funcs = ["exp(x)", "sin(x)", "cos(x)", "ln(1+x)"];
                let f = funcs[generator.rng.gen_range(0..funcs.len())];
                let order = generator.rng.gen_range(3..=6);
                format!("taylor {} order {}", f, order)
            }
        };
        match math::calc::evaluate(&src) {
            Ok(out) => println!("{:>2}. {:<28} {} {}",
                format!("{}", i + 1).green().bold(), src, "→".dimmed(), out.cyan()),
            Err(e) => println!("{:>2}. {:<28} {} {}",
                format!("{}", i + 1).green().bold(), src, "!".red(), e.red()),
        }
    }

    println!();

    // Thesaurus: the noun thesaurus spans a taxonomic tree plus authored domain
    // modules (occupations, tools, buildings, household, music, sports, commerce,
    // law, education, technology, clothing, furniture). Look a few of those words
    // up the way the :define REPL command does — definition, synonyms, antonyms.
    println!("{}", "════════════════════════════════════════════════════════".green().dimmed());
    println!("{}", " THESAURUS (:define — definition · synonyms · antonyms)".white().bold());
    println!("{}", "════════════════════════════════════════════════════════".green().dimmed());

    const DICT_WORDS: &[&str] = &["carpenter", "violin", "tuxedo", "cathedral", "treaty", "wardrobe"];
    for (i, w) in DICT_WORDS.iter().enumerate() {
        match lexicon_grammaticae::thesaurus::lookup(w) {
            Some(entry) => {
                let def = entry.definitions().first().map(|(_, d)| d.clone())
                    .unwrap_or_else(|| "—".to_string());
                let syn = entry.synonyms();
                let ant = entry.antonyms();
                let mut extra = String::new();
                if !syn.is_empty() { extra.push_str(&format!("  ~ {}", syn.join(", "))); }
                if !ant.is_empty() { extra.push_str(&format!("  ≠ {}", ant.join(", "))); }
                println!("{:>2}. {} — {}{}",
                    format!("{}", i + 1).green().bold(), w.cyan().bold(), def, extra.dimmed());
            }
            None => println!("{:>2}. {} — (not found)",
                format!("{}", i + 1).green().bold(), w.cyan().bold()),
        }
    }

    println!();

    // Semantic sense: generate "the <noun> <verb>" with animate and inanimate
    // subjects, then let the validator's tag-aware sense stage judge each. Build
    // the sentences first (mutable rng), then validate (immutable lexicon).
    println!("{}", "════════════════════════════════════════════════════════".green().dimmed());
    println!("{}", " SEMANTIC SENSE (grammatical, but does it mean anything?)".white().bold());
    println!("{}", "════════════════════════════════════════════════════════".green().dimmed());

    // Animate pool now includes occupation nouns and the inanimate pool the
    // newly-mapped instruments / tools / furniture / clothing / buildings, so
    // this exercises the batch-2 semantic-field coverage.
    const ANIMATE_NOUNS: &[&str] = &["cat", "dog", "man", "woman", "child", "horse",
        "carpenter", "surgeon", "pilot", "gardener"];
    const INANIMATE_NOUNS: &[&str] = &["rock", "table", "car", "river",
        "violin", "guitar", "wardrobe", "cathedral", "robe"];
    const SENSE_VERBS: &[&str] = &["sleeps", "thinks", "dreams", "speaks", "laughs"];

    let mut sense_sentences: Vec<String> = Vec::new();
    for _ in 0..6 {
        let pool = if generator.rng.gen_bool(0.5) { ANIMATE_NOUNS } else { INANIMATE_NOUNS };
        let noun = pool[generator.rng.gen_range(0..pool.len())];
        let verb = SENSE_VERBS[generator.rng.gen_range(0..SENSE_VERBS.len())];
        sense_sentences.push(capitalize(&format!("the {} {}", noun, verb)));
    }

    let validator = Validator::new(generator.lexicon);
    let show_sense = |i: usize, s: &str| {
        let details = validator.validate(s);
        let verdict = match &details.sense {
            Some(c) if c.plausible => "✓ plausible".green(),
            Some(c) => c.violations.first().cloned()
                .unwrap_or_else(|| "implausible".to_string())
                .yellow(),
            None => "—".dimmed(),
        };
        println!("{:>2}. {:<26} {}", format!("{}", i + 1).green().bold(), s, verdict);
    };
    for (i, s) in sense_sentences.iter().enumerate() {
        show_sense(i, s);
    }

    // Fixed object-selection cases over the newly-mapped vocabulary: a verb with
    // a hard object requirement (eat → edible) paired with a sensible and a
    // nonsensical object. The last pair shows coordinated objects — every
    // conjunct is checked, so a single bad one ("a cake and a wrench") is caught
    // while two good ones pass.
    for (i, s) in ["The carpenter eats an apple", "The man eats a trumpet",
        "The chef bakes the bread", "The man eats a cake and a wrench",
        "The child eats rice and an apple"].iter().enumerate() {
        show_sense(sense_sentences.len() + i, s);
    }

    println!();

    // Composed sentences (Lever C): the composition grammar was registered at
    // construction time (the lexicon is frozen once the validator borrows it);
    // the random sentence generator explicitly skips its frame and sub-patterns.
    println!("{}", "════════════════════════════════════════════════════════".green().dimmed());
    println!("{}", " COMPOSED SENTENCES (noun-phrase sub-patterns + 1 frame)".white().bold());
    println!("{}", "════════════════════════════════════════════════════════".green().dimmed());

    for i in 1..=5 {
        let sentence = generator.generate_composed("gen_comp_svo");
        println!("{:>2}. {}", format!("{}", i).green().bold(), sentence);
    }

    println!();
    println!("{}", "════════════════════════════════════════════════════════".green().dimmed());
    println!();
    println!("{}", "✓ All sentences generated from the pattern system!".green().bold());
    println!("{}", "✓ Subject-verb agreement enforced".cyan());
    println!("{}", "✓ Correct be-verb forms (am/is/are/was/were)".cyan());
    println!("{}", "✓ Singular/plural verb matching".cyan());
    println!("{}", "✓ Only subject pronouns used as subjects".cyan());
    println!("{}", "✓ Only articles (a/an/the) as determiners in subject position".cyan());
    println!("{}", "✓ Past participles for perfect tenses".cyan());
    println!("{}", "✓ Noun clauses (embedded questions) generated as fragments".cyan());
    println!("{}", "✓ Adverbial clauses (when, because, although, etc.)".cyan());
    println!("{}", "✓ Relative clauses (who, which, that)".cyan());
    println!("{}", "✓ Passive voice constructions".cyan());
    println!("{}", "✓ Causative structures (have/get something done)".cyan());
    println!("{}", "✓ Cleft sentences (it was X that Y)".cyan());
    println!("{}", "✓ Comparative and superlative structures".cyan());
    println!("{}", "✓ Coordinated structures (both...and, either...or, etc.)".cyan());
    println!("{}", "✓ Existential there sentences".cyan());
    println!("{}", "✓ Metric <-> imperial unit conversion".cyan());
    println!("{}", "✓ Arabic <-> Roman numeral conversion".cyan());
    println!("{}", "✓ Arithmetic statements with gated truth checking".cyan());
    println!("{}", "✓ Symbolic algebra & calculus (diff/integrate/solve/lim/taylor)".cyan());
    println!("{}", "✓ Thesaurus lookup (definitions, synonyms, antonyms across domains)".cyan());
    println!("{}", "✓ Tag-aware semantic sense checking (inanimate-subject anomalies)".cyan());
    println!("{}", "✓ Object selectional restrictions, incl. coordinated objects (eat → edible)".cyan());
    println!("{}", "✓ Compositional sentences (sub-pattern slots → many sentences)".cyan());
    println!("{}", "✓ Every random section is pattern-driven, validated, and coherence-gated".cyan());
    println!();
}