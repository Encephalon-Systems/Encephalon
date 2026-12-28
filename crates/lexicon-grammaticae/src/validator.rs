// src/validator.rs - Grammar validation logic with article error detection

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use crate::utils::{split_words, downcase_atom, expand_contractions};
use crate::lexicon::semantics::{SemanticAnalyzer, SemanticResult, CoherenceResult};

pub use crate::lexicon::semantics::Sentiment;

#[derive(Debug, Clone, PartialEq)]
pub enum ValidationResult {
    Valid,
    Warning,
    Error,
}

#[derive(Debug, Clone)]
pub struct ValidationDetails {
    pub result: ValidationResult,
    pub words: Vec<String>,
    pub tags: Vec<WordType>,
    pub matched_patterns: Vec<String>,
    pub is_question: bool,
    pub is_negative: bool,
    pub is_exclamation: bool,
    pub complexity: f64,
    pub duration_ms: u128,
    pub semantic: Option<SemanticResult>,
    /// Tag-aware semantic "sense" verdict. Populated only for grammatically
    /// valid sentences with a subject + action verb to judge; None otherwise
    /// (the truth/sense stage is gated behind grammar validation).
    pub sense: Option<CoherenceResult>,
    pub grammar_issues: Vec<String>,
    /// The clause-recursion work budget (`CLAUSE_BUDGET`) ran out, so some
    /// analyses were never tried. Only ever costs an ACCEPT — every route it
    /// cuts short is accept-only — so an `Error` with this set means "too
    /// costly to analyse as one sentence", not "ungrammatical". Callers that
    /// handed over several sentences at once should split and retry.
    pub budget_exhausted: bool,
}

pub struct Validator<'a> {
    pub lexicon: &'a Lexicon,
    semantic_analyzer: Option<SemanticAnalyzer>,
}

// Keep the capitalization guard alive through resolution and any fallback clauses.
fn prepare_sentence(sentence: &str) -> (Vec<String>, crate::lexicon::CapsHintGuard) {
    let words = expand_contractions(split_words(&downcase_atom(sentence)));
    (words, crate::lexicon::CapsHintGuard::install_for(sentence))
}

/// Resolve words and contextual tags using the validator's preprocessing.
pub fn resolve_like_validator(lex: &Lexicon, sentence: &str) -> (Vec<String>, Vec<WordType>) {
    let (words, _caps) = prepare_sentence(sentence);
    let tags = lex.resolve_sentence(&words);
    (words, tags)
}

thread_local! {
    /// Memo for `clause_is_valid_depth`, cleared at the start of each top-level
    /// `clause_is_valid`. Keyed on the word string (depth-independent — see the
    /// strictly-shorter invariant on `MAX_CLAUSE_DEPTH`). Without it the recursive
    /// peels (participial, reduced-relative, coordination) revalidate the same
    /// overlapping sub-slices exponentially.
    static CLAUSE_MEMO: std::cell::RefCell<std::collections::HashMap<String, bool>> =
        std::cell::RefCell::new(std::collections::HashMap::new());
    /// Memo MISSES in the current `validate()` — the distinct sub-analyses
    /// actually computed. See `CLAUSE_BUDGET`.
    static CLAUSE_WORK: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    /// Words the whole sentence's resolution read as NAMES that the lexicon
    /// does not know ("Kenji"). A clause re-judged on its own is re-resolved
    /// lowercase, with no capitals to go on, so "kenji" came back Unknown
    /// there — and "I'm Kenji and I'm a nurse." rejected while the "Sam"
    /// twin validated with identical tags. `clause_is_valid` reads these as
    /// a registered name instead. Set per `validate` and restored after it,
    /// because `validate` re-enters itself.
    static NAME_STANDINS: std::cell::RefCell<Vec<String>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// Restores the enclosing `validate`'s name stand-ins on drop.
struct StandinGuard(Vec<String>);
impl Drop for StandinGuard {
    fn drop(&mut self) {
        let previous = std::mem::take(&mut self.0);
        NAME_STANDINS.with(|n| *n.borrow_mut() = previous);
    }
}

/// Inflected comparative and superlative adjective forms. Module-level so the
/// double-comparative check and the proportional-correlative check share one
/// list rather than drifting apart.
const COMPARATIVE_FORMS: &[&str] = &[
        "better", "worse", "farther", "further", "elder", "taller", "shorter",
        "faster", "slower", "bigger", "smaller", "larger", "older", "younger",
        "newer", "longer", "stronger", "weaker", "higher", "lower", "nicer",
        "wider", "deeper", "cheaper", "richer", "poorer", "happier", "easier",
        "earlier", "later", "greater", "lesser", "fewer", "hotter", "colder",
        "warmer", "cooler", "harder", "softer", "lighter", "heavier", "darker",
        "brighter", "cleaner", "dirtier", "safer", "closer", "nearer",
        "simpler", "smarter", "louder", "quieter", "kinder", "prettier",
        "uglier", "luckier", "funnier", "busier", "healthier", "wealthier",
        "wiser", "braver", "calmer", "slower", "quicker", "thicker", "thinner",
        "tighter", "looser", "sadder", "angrier",
    ];
const SUPERLATIVE_FORMS: &[&str] = &[
        "best", "worst", "farthest", "furthest", "eldest", "tallest",
        "shortest", "fastest", "slowest", "biggest", "smallest", "largest",
        "oldest", "youngest", "newest", "longest", "strongest", "weakest",
        "highest", "lowest", "nicest", "widest", "deepest", "cheapest",
        "richest", "poorest", "happiest", "easiest", "earliest", "latest",
        "greatest", "least", "hottest", "coldest", "warmest", "coolest",
        "hardest", "softest", "lightest", "heaviest", "darkest", "brightest",
        "cleanest", "dirtiest", "safest", "closest", "nearest", "simplest",
        "smartest", "loudest", "quietest", "kindest", "prettiest", "ugliest",
        "luckiest", "funniest", "busiest", "healthiest", "wealthiest",
        "wisest", "bravest", "calmest", "quickest", "thickest", "thinnest",
        "tightest", "loosest", "saddest", "angriest",
    ];

impl<'a> Validator<'a> {
    pub fn new(lexicon: &'a Lexicon) -> Self {
        let semantic_analyzer = Some(SemanticAnalyzer::new(lexicon.clone()));
        
        Self {
            lexicon,
            semantic_analyzer,
        }
    }
    
    /// Validate a sentence and return detailed results
    /// Split a word sequence on top-level coordinating conjunctions
    /// ("and"/"but"/"or"). Returns the clauses only when there are at least two
    /// non-empty ones (no leading/trailing/doubled conjunction).
    fn split_coordination(words: &[String]) -> Option<Vec<Vec<String>>> {
        let is_coord = |w: &str| matches!(w, "and" | "but" | "or" | "nor");
        if !words.iter().any(|w| is_coord(w)) {
            return None;
        }
        let mut clauses: Vec<Vec<String>> = Vec::new();
        let mut current: Vec<String> = Vec::new();
        for w in words {
            if is_coord(w) {
                if current.is_empty() {
                    return None; // leading or doubled conjunction
                }
                clauses.push(std::mem::take(&mut current));
            } else {
                current.push(w.clone());
            }
        }
        if current.is_empty() {
            return None; // trailing conjunction
        }
        clauses.push(current);
        if clauses.len() >= 2 { Some(clauses) } else { None }
    }

    /// Subordinators that introduce a trailing adverbial clause. Shared by the
    /// top-level `validate` split and the recursive `clause_is_valid` so the two
    /// agree on what counts as subordination.
    const SUBORDINATORS: [&'static str; 14] = [
        "because", "since", "although", "though", "while", "when",
        "if", "unless", "whereas", "as", "before",
        // also tag as prepositions but introduce a finite adverbial clause
        // ("the dog slept after the cat ran"); listed here so the word-based
        // subordination split handles them precisely, instead of the POS-only
        // "clause Preposition clause" pattern that also accepted any preposition
        // ("…slept by the cat ran").
        "after", "until", "once",
    ];

    /// Verbs that take an embedded QUESTION as their complement ("does not say
    /// where the koala lives", "I wonder whether it matters"), every form.
    /// Gated on the WORD: a slot names a tag, and most verbs cannot do this
    /// ("*He ate where she lives" is an adjunct reading at best).
    const QUESTION_COMPLEMENT_VERBS: &'static [&'static str] = &[
        "say", "says", "said", "saying", "know", "knows", "knew", "known", "knowing",
        "tell", "tells", "told", "telling", "ask", "asks", "asked", "asking",
        "wonder", "wonders", "wondered", "wondering", "show", "shows", "showed", "shown",
        "explain", "explains", "explained", "explaining", "decide", "decides", "decided",
        "remember", "remembers", "remembered", "forget", "forgets", "forgot", "forgotten",
        "check", "checks", "checked", "see", "sees", "saw", "seen", "learn", "learns",
        "learned", "learnt", "understand", "understands", "understood", "mention",
        "mentions", "mentioned", "state", "states", "stated", "reveal", "reveals",
        "revealed", "determine", "determines", "determined", "indicate", "indicates",
        "indicated", "specify", "specifies", "specified", "record", "records", "recorded",
        "doubt", "doubts", "doubted", "matter", "matters", "mattered",
    ];

    /// Words that open an embedded question whose body is a COMPLETE clause.
    /// what/who/which are left out: their body has a gap ("what he eats"),
    /// and they already read as a free-relative object.
    const EMBEDDED_QUESTION_OPENERS: &'static [&'static str] =
        &["where", "when", "why", "how", "whether", "if"];

    /// Split "HEAD where|whether|… BODY" where HEAD ends in a question-taking
    /// verb, optionally followed by one object pronoun ("tell us where").
    fn split_embedded_question(words: &[String]) -> Option<(&[String], &[String])> {
        let object = |w: &str| matches!(w, "me" | "us" | "you" | "him" | "her" | "them" | "it");
        for split in 2..words.len().saturating_sub(1) {
            if !Self::EMBEDDED_QUESTION_OPENERS.contains(&words[split].as_str()) {
                continue;
            }
            let verb_at = |i: usize| Self::QUESTION_COMPLEMENT_VERBS.contains(&words[i].to_lowercase().as_str());
            if verb_at(split - 1) || (object(&words[split - 1]) && verb_at(split - 2)) {
                return Some((&words[..split], &words[split + 1..]));
            }
        }
        None
    }

    /// Split "HEAD what|who BODY" as `split_embedded_question` does: HEAD ends
    /// in a question-taking verb, optionally with one object pronoun ("told me
    /// what happened"). BODY is a clause with a gap where the wh-word was.
    fn split_embedded_wh_gap(words: &[String]) -> Option<(&[String], &[String])> {
        let object = |w: &str| matches!(w, "me" | "us" | "you" | "him" | "her" | "them" | "it");
        for split in 1..words.len().saturating_sub(1) {
            if !matches!(words[split].as_str(), "what" | "who") {
                continue;
            }
            let verb_at = |i: usize| Self::QUESTION_COMPLEMENT_VERBS.contains(&words[i].to_lowercase().as_str());
            if verb_at(split - 1) || (split >= 2 && object(&words[split - 1]) && verb_at(split - 2)) {
                return Some((&words[..split], &words[split + 1..]));
            }
        }
        None
    }

    /// Split a clause at its FIRST trailing subordinator into (main, subordinate)
    /// bodies, or `None` when there is no usable subordinator. Mirrors the scan
    /// `validate` performs inline; factored out so the recursive validator can
    /// reuse it.
    fn split_trailing_subordination(words: &[String]) -> Option<(&[String], &[String])> {
        if words.len() < 4 {
            return None;
        }
        for split in 1..(words.len() - 1) {
            if Self::SUBORDINATORS.contains(&words[split].as_str()) {
                return Some((&words[..split], &words[(split + 1)..]));
            }
        }
        None
    }

    /// Hard ceiling on recursion depth, a belt-and-braces guard against
    /// pathological cost on absurdly long input. Real recursion terminates well
    /// before this because every recursive call is on a STRICTLY SHORTER word
    /// sequence (every peel/split removes ≥1 token; the "they"-restored conjunct
    /// is shorter than the whole). `clause_is_valid` passes `words.len()+1` so the
    /// depth limit never trips before the length naturally bottoms out — which is
    /// what makes the memo (keyed on the word string alone, ignoring depth) sound.
    const MAX_CLAUSE_DEPTH: usize = 60;

    /// Ceiling on DISTINCT clause analyses per `validate()`.
    ///
    /// The memo makes repeats free, but the peels BUILD new strings — the
    /// participial peel splices every span after every noun+participle site,
    /// and each splice is re-peeled — so the number of distinct strings, not
    /// repeats, grows exponentially with the number of sites. A 12-sentence
    /// story handed over as one input made 40,000+ of them and took 24 s;
    /// each extra sentence roughly doubled it.
    ///
    /// Sized from measurement: over 1,093 sentences of real prose the worst
    /// needed 184 (median 6, p99 96), so 4,000 sits ~22x above anything real
    /// and caps the pathological case near a second. Exhaustion only ever
    /// costs an accept (every route it cuts is accept-only) and is reported
    /// on the result as `budget_exhausted`, never hidden.
    const CLAUSE_BUDGET: usize = 4_000;

    /// Whether a clause stands alone as a valid declarative or negative sentence.
    /// Recurses through coordination ("X and Y") and trailing subordination
    /// ("X because Y") so an arbitrarily long/nested clause is accepted whenever
    /// each of its constituent clauses is — not only when a single enumerated
    /// pattern happens to span the whole thing. This is what lets the engine
    /// parse longer, more deeply combined sentences.
    fn clause_is_valid(&self, words: &[String]) -> bool {
        // The memo persists for the whole `validate()` (cleared once at its start),
        // so the MANY clause_is_valid calls a single sentence makes — coordination,
        // trailing-adjunct, the comma subset search (up to 2^n), quotation, the
        // relative-clause splits — share results on overlapping sub-slices instead
        // of recomputing from scratch. Sound because the key is the depth-
        // independent word-string and every recursive call is strictly shorter.
        let depth = (words.len() + 1).min(Self::MAX_CLAUSE_DEPTH);
        self.clause_is_valid_depth(words, depth)
    }

    fn clause_is_valid_depth(&self, words: &[String], depth: usize) -> bool {
        if depth == 0 {
            return false;
        }
        // An unknown NAME of the whole sentence is judged as a known one.
        let standins = NAME_STANDINS.with(|n| n.borrow().clone());
        let mapped: Vec<String>;
        let words = if standins.is_empty() || !words.iter().any(|w| standins.contains(&w.to_lowercase())) {
            words
        } else {
            mapped = words
                .iter()
                .map(|w| if standins.contains(&w.to_lowercase()) { "mary".to_string() } else { w.clone() })
                .collect();
            &mapped[..]
        };
        let key = words.join("\u{1}");
        if let Some(v) = CLAUSE_MEMO.with(|m| m.borrow().get(&key).copied()) {
            return v;
        }
        // Out of budget: answer "not shown valid" WITHOUT memoizing, so the
        // verdict is never cached as though it were a real analysis.
        let work = CLAUSE_WORK.with(|w| { let n = w.get(); w.set(n + 1); n });
        if work >= Self::CLAUSE_BUDGET {
            return false;
        }
        let result = self.clause_is_valid_inner(words, depth);
        CLAUSE_MEMO.with(|m| m.borrow_mut().insert(key, result));
        result
    }

    fn clause_is_valid_inner(&self, words: &[String], depth: usize) -> bool {
        // Base case: a single clause spanned by one pattern. A flat pattern is
        // POS-only, so it can wave through a string that a hard grammatical
        // constraint forbids (an intransitive verb with a direct object, two
        // finite verbs run together, a preposition + subject pronoun). `validate`
        // applies those reject checks at the top level; apply them here too so a
        // peel that reduces to such a string ("they slept in the dog ran" →
        // "they slept the dog ran", matching a causative pattern) is not rescued.
        if (!self.lexicon.match_sentence_pattern(words).is_empty()
            || !self.lexicon.match_negative_pattern(words).is_empty())
            && !self.violates_hard_constraint(words)
        {
            return true;
        }
        if depth == 0 {
            return false;
        }
        // A trailing TIME phrase ("…last night", "…next week", "…every
        // evening", "…this morning") is an adjunct like a PP: "I saw him last
        // night." rejected while "I saw him yesterday." passed. Accept-only:
        // the head must be a valid clause by itself.
        const TIME_HEADS: &[&str] = &["night", "week", "month", "year", "summer", "winter", "spring",
            "autumn", "fall", "weekend", "morning", "evening", "afternoon", "time", "day",
            "monday", "tuesday", "wednesday", "thursday", "friday", "saturday", "sunday"];
        let n = words.len();
        if n >= 4
            && matches!(words[n - 2].to_lowercase().as_str(), "last" | "next" | "this" | "every" | "that")
            && TIME_HEADS.contains(&words[n - 1].to_lowercase().as_str())
            && self.clause_is_valid_depth(&words[..n - 2], depth - 1)
        {
            return true;
        }
        // A coordination of valid clauses ("X and Y and Z").
        if let Some(clauses) = Self::split_coordination(words) {
            if clauses
                .iter()
                .all(|c| self.clause_is_valid_depth(c, depth - 1))
            {
                return true;
            }
            // Shared-subject predicate coordination ("She wrote books and taught
            // school", "Isabella experienced an awakening and joined the church"):
            // the first conjunct is a full clause, and each later conjunct is a
            // bare predicate that only stands alone once the shared subject is
            // restored. Re-test the verb-initial later conjuncts with a neutral
            // subject prepended; "they" agrees with the past tense that dominates
            // such coordinations, so this can accept but not falsely reject much.
            if clauses.len() >= 2 && self.clause_is_valid_depth(&clauses[0], depth - 1) {
                // Try both a plural ("they") and a singular ("he") restored
                // subject — a singular-subject serial predicate ("he thrived…, was
                // elected president, and was valedictorian") needs the singular so
                // the verb agreement ("was") holds.
                let restore_subject = |c: &[String]| -> bool {
                    for pron in ["they", "he"] {
                        let mut probe = Vec::with_capacity(c.len() + 1);
                        probe.push(pron.to_string());
                        probe.extend_from_slice(c);
                        if self.clause_is_valid_depth(&probe, depth - 1) {
                            return true;
                        }
                    }
                    false
                };
                if clauses[1..].iter().all(|c| restore_subject(c)) {
                    return true;
                }
            }
            // Binary coordination split. "A and B and C" mixes phrase- and
            // clause-level coordination ("served as a minister and an educator AND
            // remained a figure" = "[served as a minister and an educator]" +
            // "[remained a figure]"); splitting on every "and" at once leaves a
            // stray fragment ("an educator"). Try each coordinator as the single
            // primary split: the left recurses (absorbing any nested phrase-level
            // coordination), the right is a clause or a shared-subject predicate.
            for k in 1..words.len().saturating_sub(1) {
                if matches!(words[k].as_str(), "and" | "but" | "or" | "nor")
                    && self.clause_is_valid_depth(&words[..k], depth - 1)
                {
                    let right = &words[k + 1..];
                    if self.clause_is_valid_depth(right, depth - 1) {
                        return true;
                    }
                    for pron in ["they", "he"] {
                        let mut probe = vec![pron.to_string()];
                        probe.extend_from_slice(right);
                        if self.clause_is_valid_depth(&probe, depth - 1) {
                            return true;
                        }
                    }
                }
            }
        }
        // A coordinated noun-phrase subject ("Courage, faith, and resourcefulness
        // have made her famous", "Lincoln and Douglass met"): the commas are
        // dropped, fusing the list into one run before the verb. Find the first
        // finite verb; if everything before it is noun-phrase material containing a
        // coordinating conjunction, and the token right before the verb is a noun
        // head (so the conjunction is not stranded against the verb), collapse the
        // whole subject to a plural "they" and re-check. Guards keep "the dog and
        // ran" out (conjunction adjacent to the verb fails the head-before-verb
        // test). Accept-only.
        {
            let tags = self.lexicon.resolve_sentence(words);
            // Include VerbBase: many intransitive present-plural verbs tag base
            // ("the drafts differ", "the dog and the cats differ") and would
            // otherwise leave the coordinated subject with no predicate to find.
            let is_finite = |t: &WordType| matches!(t,
                WordType::VerbSg | WordType::VerbPl | WordType::VerbBe
                | WordType::Auxiliary | WordType::VerbPast | WordType::VerbBase);
            if let Some(f) = tags.iter().position(is_finite) {
                let np_const = |t: &WordType| matches!(t,
                    WordType::NounSg | WordType::NounPl | WordType::ProperNoun
                    | WordType::Determiner | WordType::Adjective | WordType::Number
                    | WordType::Ordinal | WordType::Conjunction | WordType::Preposition
                    | WordType::PronounObj);
                let run = &tags[..f];
                // Subject pronouns are conjuncts too: "He and I went home",
                // "John and I", "You and I are friends" all used to reject,
                // because a pronoun was neither NP material nor a head. A run
                // with a subject pronoun must hold no OBJECT pronoun, so "Me and
                // he went" (mixed case) is not collapsed into "they went".
                let has_subj_pron = run.iter().any(|t| matches!(t, WordType::PronounSubj));
                let conjunct = |t: &WordType| np_const(t)
                    || (has_subj_pron && matches!(t, WordType::PronounSubj));
                if f >= 3
                    && run.iter().all(conjunct)
                    && !(has_subj_pron && run.iter().any(|t| matches!(t, WordType::PronounObj)))
                    && run.iter().any(|t| matches!(t, WordType::Conjunction))
                    && matches!(tags[f - 1],
                        WordType::NounSg | WordType::NounPl | WordType::ProperNoun
                        | WordType::PronounSubj)
                {
                    let mut probe = vec!["they".to_string()];
                    probe.extend_from_slice(&words[f..]);
                    if self.clause_is_valid_depth(&probe, depth - 1) {
                        return true;
                    }
                }
                // Apposition subject: a title/role + proper-name pile-up ("the
                // abolitionist Frederick Douglass advised presidents", "Nazi jurist
                // Roland Freisler considered…"). Everything before the verb is NP
                // material with NO conjunction, contains a proper noun AND a common
                // noun (the role), and ends in a name head. Collapse to a singular
                // "he" and re-check. (A bare "President Abraham Lincoln" already
                // matches a flat title-name pattern; this rescues the determiner /
                // multi-role variants those patterns miss.)
                let run = &tags[..f];
                if f >= 3
                    && run.iter().all(np_const)
                    && !run.iter().any(|t| matches!(t, WordType::Conjunction))
                    && run.iter().any(|t| matches!(t, WordType::ProperNoun))
                    && run.iter().any(|t| matches!(t, WordType::NounSg | WordType::NounPl))
                    && matches!(tags[f - 1], WordType::ProperNoun)
                {
                    let mut probe = vec!["he".to_string()];
                    probe.extend_from_slice(&words[f..]);
                    if self.clause_is_valid_depth(&probe, depth - 1) {
                        return true;
                    }
                }
                // General subject normalization. Countless flat frames exist only
                // for a pronoun subject ("they can help people" ✓ but "the man can
                // help people" ✗, likewise object-complement, modal-object, etc.).
                // When the whole pre-verb span is a plain subject noun phrase
                // (determiner/adjective/noun/number, no conjunction or preposition)
                // ending in a noun head, replace it with a number-matched pronoun
                // ("he"/"they") and re-check — collapsing the recurring subject-type
                // asymmetry in one move. Accept-only; the predicate must still be a
                // valid clause with the pronoun subject.
                // The span may also carry a postmodifying prepositional phrase
                // ("the rights OF black Americans were denied", "members OF his
                // family were sold", "the leader of the movement spoke") and a
                // possessive determiner. Number is taken from the FIRST noun (the
                // head), not the last token (which may be the PP object).
                let subj_np = |t: &WordType| matches!(t,
                    WordType::Determiner | WordType::Adjective | WordType::NounSg
                    | WordType::NounPl | WordType::ProperNoun | WordType::Number
                    | WordType::Ordinal | WordType::Preposition | WordType::PronounObj
                    // A pre-nominal adverb-tagged modifier ("EARLY life", "FORMER
                    // slave", "LATE husband") that is really adjectival.
                    | WordType::Adverb);
                let head = tags[..f].iter()
                    .find(|t| matches!(t, WordType::NounSg | WordType::NounPl
                        | WordType::ProperNoun));
                // f >= 1 so a single proper-noun or bare-noun subject is normalized
                // too ("Henson resolved to escape" → "he resolved to escape");
                // pronoun subjects are excluded by subj_np and already validate.
                if f >= 1
                    && tags[..f].iter().all(subj_np)
                    && head.is_some()
                {
                    let pron = if matches!(head, Some(WordType::NounPl))
                        { "they" } else { "he" };
                    let mut probe = vec![pron.to_string()];
                    probe.extend_from_slice(&words[f..]);
                    if self.clause_is_valid_depth(&probe, depth - 1) {
                        return true;
                    }
                }
            }
        }
        // Relative-clause subject headed by a demonstrative/quantifier ("Those who
        // rise through terror will be consumed", "All who heard him were moved",
        // "Many that came stayed"): a pronoun-like head (those/these/all/many/…)
        // plus a who/that/which relative form the subject; the matrix predicate
        // begins at a later finite verb. For each finite-verb position, replace the
        // whole subject relative with "they" and re-check the matrix. Accept-only.
        if words.len() >= 4
            && matches!(words[0].as_str(),
                "those" | "these" | "all" | "many" | "some" | "few" | "most"
                | "several" | "others" | "anyone")
            && matches!(words[1].as_str(), "who" | "that" | "which")
        {
            let tags = self.lexicon.resolve_sentence(words);
            for q in 3..words.len() {
                if matches!(tags[q], WordType::Auxiliary | WordType::VerbBe
                    | WordType::VerbPast | WordType::VerbSg | WordType::VerbPl)
                {
                    let mut probe = vec!["they".to_string()];
                    probe.extend_from_slice(&words[q..]);
                    if self.clause_is_valid_depth(&probe, depth - 1) {
                        return true;
                    }
                }
            }
        }
        // Bare mass/abstract-noun subject ("Slavery was still legal", "Freedom
        // requires sacrifice", "Justice is love"): many flat frames assume a
        // determiner-headed subject, so an article-less common-noun subject (mass
        // and abstract nouns, ubiquitous in this corpus) finds no pattern. Prepend
        // a determiner and re-check. Also map a sentence-initial indefinite pronoun
        // ("Something is happening", "Everyone agreed") to "it". Accept-only; both
        // only ever rescue a clause whose predicate is otherwise valid.
        {
            let tags = self.lexicon.resolve_sentence(words);
            const INDEF: &[&str] = &[
                "something", "someone", "somebody", "anything", "anyone", "anybody",
                "everything", "everyone", "everybody", "nothing", "nobody",
            ];
            // A sentence-initial indefinite pronoun ("Something is happening",
            // "Everyone agreed") → "it".
            if INDEF.contains(&words[0].as_str()) {
                let mut probe = vec!["it".to_string()];
                probe.extend_from_slice(&words[1..]);
                if self.clause_is_valid_depth(&probe, depth - 1) {
                    return true;
                }
            } else if matches!(tags.first(), Some(WordType::NounSg | WordType::NounPl)) {
                let mut probe = vec!["the".to_string()];
                probe.extend_from_slice(words);
                if self.clause_is_valid_depth(&probe, depth - 1) {
                    return true;
                }
            }
            // Gerund subject ("Suffering can educate", "Reading broadens the mind",
            // "Fighting changed him"): a sentence-initial -ing form followed by a
            // finite verb or modal is the clause subject. Replace it with "it" and
            // re-check (a leading participial phrase — "Having escaped, he…" — is
            // handled by the participial peel and is not directly before a finite
            // verb, so it is untouched).
            if matches!(tags.first(), Some(WordType::VerbIng))
                && matches!(tags.get(1), Some(WordType::Auxiliary | WordType::VerbSg
                    | WordType::VerbPl | WordType::VerbBe | WordType::VerbPast))
            {
                let mut probe = vec!["it".to_string()];
                probe.extend_from_slice(&words[1..]);
                if self.clause_is_valid_depth(&probe, depth - 1) {
                    return true;
                }
            }
        }
        // Partitive phrase ("one of the greatest speeches", "many of the
        // reformers", "most of his life"): the "<head> of <NP>" partitive is a
        // single noun phrase, but a flat object frame can't span it. Replace the
        // whole partitive with a plural pronoun and re-check — "delivered one of
        // the greatest speeches" → "delivered them". Common in biography ("one of
        // the most …"). Accept-only.
        {
            let tags = self.lexicon.resolve_sentence(words);
            const PARTITIVES: &[&str] = &[
                "one", "some", "many", "most", "all", "none", "each", "several",
                "few", "both", "dozens", "hundreds", "thousands", "millions",
                "part", "members", "number", "handful", "any", "much",
            ];
            for k in 1..words.len().saturating_sub(1) {
                if words[k] != "of" || !PARTITIVES.contains(&words[k - 1].as_str()) {
                    continue;
                }
                // Extend over the post-"of" noun phrase, one constituent at a
                // time (a determiner/adjective/number alone is not an `is_np_tail`
                // by itself — that needs a head — so test constituents directly).
                let np_const = |t: &WordType| matches!(t,
                    WordType::Determiner | WordType::Adjective | WordType::NounSg
                    | WordType::NounPl | WordType::ProperNoun | WordType::Number
                    | WordType::Ordinal | WordType::PronounObj | WordType::Adverb);
                let mut e = k + 1;
                while e < words.len() && np_const(&tags[e]) {
                    e += 1;
                }
                if e > k + 1 {
                    let mut probe: Vec<String> = words[..k - 1].to_vec();
                    probe.push("them".to_string());
                    probe.extend_from_slice(&words[e..]);
                    if probe.len() >= 2 && probe.len() < words.len()
                        && self.clause_is_valid_depth(&probe, depth - 1)
                    {
                        return true;
                    }
                }
            }
        }
        // Existential "there" with a bare-noun complement ("There is hope",
        // "There were many", "There will be neither rest nor tranquility"): the
        // copula's complement is often an article-less noun the flat existential
        // frames miss. Accept when "there" is followed by a be/aux/adverb run and
        // the remainder is a verb-free noun phrase containing a noun head.
        if words.len() >= 3 && words[0] == "there" {
            let tags = self.lexicon.resolve_sentence(words);
            let mut m = 1;
            while m < words.len() && matches!(tags[m],
                WordType::VerbBe | WordType::Auxiliary | WordType::Adverb) {
                m += 1;
            }
            if m > 1 && m < words.len()
                && Self::is_np_tail(&tags[m..])
                && tags[m..].iter().any(|t| matches!(t,
                    WordType::NounSg | WordType::NounPl | WordType::ProperNoun)) {
                return true;
            }
        }
        // Perfect aspect ("he had escaped slavery", "they have made her famous",
        // "he had been sealed inside a crate", "she has become famous"): the flat
        // patterns don't cover auxiliary have/has/had + past participle. Reduce the
        // perfect to a simple past by dropping the auxiliary (and an intervening
        // "been"/adverb/negator) before the participle, then re-check — "had
        // escaped" → "escaped", "had been sealed" → "sealed". Accept-only.
        {
            let tags = self.lexicon.resolve_sentence(words);
            for k in 0..words.len().saturating_sub(1) {
                if !matches!(words[k].as_str(), "have" | "has" | "had") {
                    continue;
                }
                // The auxiliary must be tagged verbal here (not a possessive "had").
                if !matches!(tags[k], WordType::Auxiliary | WordType::VerbPl
                    | WordType::VerbSg | WordType::VerbPast | WordType::VerbBe) {
                    continue;
                }
                // Skip a "been" and any adverb/negator between aux and participle.
                let mut drop_to = k + 1;
                while drop_to < words.len()
                    && (matches!(words[drop_to].as_str(),
                        "been" | "not" | "never" | "also" | "long" | "already"
                        | "since" | "recently" | "soon" | "just" | "then")
                        || matches!(tags[drop_to], WordType::Adverb))
                {
                    drop_to += 1;
                }
                // The next content word must be a participle for this to be perfect.
                if drop_to < words.len() && matches!(tags[drop_to], WordType::VerbPast) {
                    let mut spliced: Vec<String> = words[..k].to_vec();
                    spliced.extend_from_slice(&words[drop_to..]);
                    if spliced.len() >= 2
                        && self.clause_is_valid_depth(&spliced, depth - 1)
                    {
                        return true;
                    }
                }
            }
        }
        // Modal passive with a negator/adverb ("they should not be conflated",
        // "the law would not be repealed", "it must never be forgotten"): a modal
        // auxiliary + optional negator/adverb + be/been + past participle. The flat
        // patterns cover the affirmative ("should be conflated") but an intervening
        // "not"/adverb breaks them. Drop the modal, the negator/adverb, and be/been,
        // leaving the participle, then re-check ("they should not be conflated" →
        // "they conflated"). Accept-only and self-guarding (the remainder revalidates).
        {
            const MODALS: &[&str] = &[
                "will", "would", "shall", "should", "can", "could",
                "may", "might", "must",
            ];
            let tags = self.lexicon.resolve_sentence(words);
            for k in 0..words.len().saturating_sub(2) {
                if !(matches!(tags[k], WordType::Auxiliary)
                    && MODALS.contains(&words[k].as_str()))
                {
                    continue;
                }
                let skip_adv = |mut j: usize| {
                    while j < words.len()
                        && (matches!(words[j].as_str(), "not" | "never")
                            || matches!(tags[j], WordType::Adverb))
                    {
                        j += 1;
                    }
                    j
                };
                let mut j = skip_adv(k + 1);
                if j < words.len() && matches!(words[j].as_str(), "be" | "been") {
                    j = skip_adv(j + 1);
                    if j < words.len() && matches!(tags[j], WordType::VerbPast) {
                        let mut spliced: Vec<String> = words[..k].to_vec();
                        spliced.extend_from_slice(&words[j..]);
                        if spliced.len() >= 2
                            && self.clause_is_valid_depth(&spliced, depth - 1)
                        {
                            return true;
                        }
                    }
                }
            }
        }
        // A contiguous run of sentence-medial adverbs sitting between the subject
        // (or an auxiliary/modal) and the verb ("they ALSO exposed him", "he LATER
        // became a judge", "she could SOMETIMES watch", "she ALSO FAMOUSLY
        // challenged"). Adverbs are optional but break the flatter verb-frame
        // patterns. Drop the WHOLE run in one splice and re-check ONCE — peeling
        // per-adverb with recursion blew up on adverb-dense long sentences.
        // Accept-only, self-guarding. The run is anchored on the left by a subject
        // or auxiliary (not another adverb, so we start at the run's head).
        {
            let tags = self.lexicon.resolve_sentence(words);
            let left_anchor = |t: &WordType| matches!(t,
                WordType::PronounSubj | WordType::PronounSg3 | WordType::NounSg
                | WordType::NounPl | WordType::ProperNoun | WordType::Auxiliary);
            let is_verbal = |t: &WordType| matches!(t,
                WordType::VerbSg | WordType::VerbPl | WordType::VerbBase
                | WordType::VerbPast | WordType::VerbBe | WordType::Auxiliary);
            // Only the adverb run between the subject and the clause's FIRST verb
            // matters; scanning past that verb makes the peel fire on every
            // post-verbal adverb of a long sentence, each spawning a full
            // re-validation (a 15x slowdown on 40-word prose). Embedded clauses
            // reach their own subject-verb gap through recursion, so stop at the
            // first main verb.
            for i in 1..words.len().saturating_sub(1) {
                if matches!(tags[i], WordType::VerbSg | WordType::VerbPl
                    | WordType::VerbBase | WordType::VerbPast | WordType::VerbBe)
                {
                    break; // reached the verb; no pre-verbal adverb run found
                }
                if !matches!(tags[i], WordType::Adverb) || !left_anchor(&tags[i - 1]) {
                    continue;
                }
                let mut j = i;
                while j < words.len() && matches!(tags[j], WordType::Adverb) {
                    j += 1;
                }
                if j < words.len() && is_verbal(&tags[j]) {
                    let mut spliced: Vec<String> = words[..i].to_vec();
                    spliced.extend_from_slice(&words[j..]);
                    if spliced.len() >= 2
                        && self.clause_is_valid_depth(&spliced, depth - 1)
                    {
                        return true;
                    }
                }
                break; // one pre-verbal run is enough
            }
        }
        // Emphatic reflexive intensifier ("Calhoun was HIMSELF a planter", "the
        // king HIMSELF led the army", "he HIMSELF wrote it"). Unlike a reflexive
        // OBJECT ("he hurt himself"), an intensifier sits right after the subject
        // or the copula and is not clause-final; it is optional. Drop it and
        // re-check. The prev-token gate (subject or "be", never a lexical verb)
        // keeps a true reflexive object ("hurt himself", "gave himself a gift")
        // untouched. Accept-only, self-guarding; break bounds the cost.
        {
            const REFLEX: &[&str] = &[
                "himself", "herself", "themselves", "itself", "myself",
                "ourselves", "yourself", "yourselves", "oneself",
            ];
            let tags = self.lexicon.resolve_sentence(words);
            for i in 1..words.len().saturating_sub(1) {
                if REFLEX.contains(&words[i].as_str())
                    && matches!(tags[i - 1],
                        WordType::PronounSubj | WordType::PronounSg3 | WordType::NounSg
                        | WordType::NounPl | WordType::ProperNoun | WordType::VerbBe)
                {
                    let mut spliced: Vec<String> = words[..i].to_vec();
                    spliced.extend_from_slice(&words[i + 1..]);
                    if spliced.len() >= 2
                        && self.clause_is_valid_depth(&spliced, depth - 1)
                    {
                        return true;
                    }
                    break;
                }
            }
        }
        // A main clause followed by a trailing subordinate clause ("X because Y"),
        // either half of which may itself be coordinated/subordinated.
        if let Some((head, tail)) = Self::split_trailing_subordination(words) {
            if self.clause_is_valid_depth(head, depth - 1)
                && self.clause_is_valid_depth(tail, depth - 1)
            {
                return true;
            }
        }
        // A FRONTED subordinate clause ("When the war ended, the soldiers
        // returned home", "Though his life was short, his work endured"): a
        // sentence-initial subordinator, then the subordinate-clause body, then
        // the main clause. The comma is dropped by the reader, so we search for
        // the split point where both halves stand alone as valid clauses. A bare
        // reduced clause ("While imprisoned, …" = a single past participle or
        // adjective right after the subordinator) is also accepted.
        if words.len() >= 4
            && (Self::SUBORDINATORS.contains(&words[0].as_str()) || words[0] == "after")
        {
            let tags = self.lexicon.resolve_sentence(words);
            for k in 2..words.len() - 1 {
                let head_ok = self.clause_is_valid_depth(&words[1..k], depth - 1)
                    || (k == 2 && matches!(tags[1],
                        WordType::VerbPast | WordType::VerbIng | WordType::Adjective));
                if head_ok && self.clause_is_valid_depth(&words[k..], depth - 1) {
                    return true;
                }
            }
        }
        // An intransitive phrasal verb closes with a particle ("the men walked in",
        // "she sat down", "they stood up"). The particle tags as a preposition, so a
        // plain clause pattern misses it; strip a clause-final particle from a closed
        // set and re-check the remainder, which ends in the verb. The set is
        // particles only (not prepositions like "with"/"near"), so a genuinely
        // stranded preposition stays rejected.
        if words.len() >= 3 {
            const PARTICLES: &[&str] = &[
                "in", "out", "up", "down", "on", "off", "away", "back", "over",
                "along", "around", "through", "apart", "aside", "forward",
            ];
            if let Some(last) = words.last() {
                if PARTICLES.contains(&last.to_lowercase().as_str())
                    && self.clause_is_valid_depth(&words[..words.len() - 1], depth - 1)
                {
                    return true;
                }
            }
        }
        // Prepositional adjuncts wrapped around a clause. Peel a clause-final PP
        // ("he died in Boston in 1830", "she escaped through Maryland into
        // Virginia") or a sentence-initial PP ("In 1830 he died.", "From a
        // peephole she watched.") — a preposition plus a verb-free noun-phrase
        // tail — and re-check the remaining clause, which recurses to strip
        // further adjuncts. The remainder must itself be a valid clause, so this
        // only ever extends an already-grammatical clause.
        if words.len() >= 4 {
            let tags = self.lexicon.resolve_sentence(words);
            // Trailing: strip a clause-final PP, keep the head.
            for k in (1..words.len() - 1).rev() {
                if matches!(tags[k], WordType::Preposition)
                    && Self::is_np_tail(&tags[k + 1..])
                    && self.clause_is_valid_depth(&words[..k], depth - 1)
                {
                    return true;
                }
            }
            // Leading: strip a sentence-initial PP (words[0..k]), keep the tail.
            if matches!(tags[0], WordType::Preposition) {
                for k in 2..words.len() - 1 {
                    if Self::is_np_tail(&tags[1..k])
                        && self.clause_is_valid_depth(&words[k..], depth - 1)
                    {
                        return true;
                    }
                }
                // Locative / PP inversion ("Among her best-known poems is a
                // powerful protest against slavery", "Among them was a leader"):
                // a fronted "preposition + noun phrase" + copula + the notional
                // subject. The leading-PP peel above can't rescue this because
                // the remainder ("is a powerful protest…") has no subject. So
                // reorder to canonical "<subject NP> <copula> <PP>" and re-check.
                // The pre-copula span between the preposition and the copula must
                // be a verb-free noun phrase (no pronoun subject), which is the
                // inversion signature and keeps a plain "In 1830 he was free" out.
                // Accept-only and self-guarding (the reorder must itself validate).
                for c in 2..words.len() - 1 {
                    if matches!(tags[c], WordType::VerbBe)
                        && Self::is_np_tail(&tags[1..c])
                    {
                        let mut probe: Vec<String> = words[c + 1..].to_vec();
                        probe.push(words[c].clone());
                        probe.extend_from_slice(&words[..c]);
                        if self.clause_is_valid_depth(&probe, depth - 1) {
                            return true;
                        }
                        break;
                    }
                }
            }
            // Fronted "as" + noun-phrase adjunct ("As a young man he traveled and
            // lived in various places", "As a boy he was sent to Baltimore"): a
            // sentence-initial "as" + a verb-free noun phrase naming a role or life
            // stage, then the main clause. Distinct from subordinator "as" + clause
            // (handled elsewhere) in that the adjunct carries no verb. Find the
            // split where the noun phrase ends and a valid clause begins, mirroring
            // the leading-PP peel. Accept-only.
            if words[0] == "as" {
                for k in 2..words.len() - 1 {
                    if Self::is_np_tail(&tags[1..k])
                        && self.clause_is_valid_depth(&words[k..], depth - 1)
                    {
                        return true;
                    }
                }
            }
            // Fronted bare noun-phrase time adjunct ("That same year she committed
            // herself to the cause", "The next morning he left", "Every day they
            // marched"): a sentence-initial verb-free noun phrase headed by a
            // temporal noun, then the main clause. The comma is dropped by the
            // reader, so split where a valid clause begins and the peeled span is a
            // noun phrase containing a time-noun head. Gating to temporal heads
            // keeps a genuine subject noun phrase from being eaten; self-guarding
            // because the remaining clause must stand on its own.
            {
                const TIME_NOUNS: &[&str] = &[
                    "year", "years", "morning", "afternoon", "evening", "night",
                    "nights", "day", "days", "week", "weeks", "month", "months",
                    "summer", "winter", "spring", "fall", "autumn", "decade",
                    "decades", "era", "time", "moment", "period", "century",
                    "season", "hour", "hours", "dawn", "dusk", "midnight",
                ];
                for k in 2..words.len() - 1 {
                    if Self::is_np_tail(&tags[..k])
                        && words[..k].iter().any(|w| TIME_NOUNS.contains(&w.as_str()))
                        && self.clause_is_valid_depth(&words[k..], depth - 1)
                    {
                        return true;
                    }
                }
            }
            // A finite (tensed) verb that could not belong to a non-finite
            // participial phrase — present/aux forms. Past forms are EXCLUDED
            // because past participles inside participial phrases tag VerbPast
            // ("issuing revised and expanded editions", "a woman named Nancy").
            let is_finite_tensed = |t: &WordType| matches!(t,
                WordType::VerbSg | WordType::VerbPl
                | WordType::VerbBe | WordType::Auxiliary);
            // Whether a tag span still carries a verb that can head a predicate —
            // any tensed form, INCLUDING simple past ("the man hired yesterday
            // quit"). A peel that removes a participial / infinitival *modifier*
            // must leave one of these behind; if it doesn't, the phrase it removed
            // was the clause's only verb (its real predicate), not a modifier —
            // so "the dog barked" must not be reduced to the verbless "the dog".
            let has_predicate_verb = |span: &[WordType]| span.iter().any(|t| matches!(t,
                WordType::VerbSg | WordType::VerbPl | WordType::VerbBe
                | WordType::Auxiliary | WordType::VerbPast | WordType::VerbBase));
            // Trailing participial adjunct ("She became a teacher, opening schools
            // for children.", "He pressed forward, issuing revised editions."):
            // peel a clause-final phrase that opens with an -ing participle and
            // carries no finite (present/aux) verb, then re-check the head clause.
            for k in 2..words.len() - 1 {
                if matches!(tags[k], WordType::VerbIng)
                    && !tags[k + 1..].iter().any(is_finite_tensed)
                    && self.clause_is_valid_depth(&words[..k], depth - 1)
                {
                    return true;
                }
            }
            // Leading participial / absolute phrase ("Orphaned at a young age, she
            // was raised by an aunt.", "Born into slavery, he escaped north.",
            // "Writing from prison, King argued…"): a sentence-initial past or
            // present participle heads a non-finite phrase (no finite present/aux
            // verb) up to some split, after which a full clause follows.
            if matches!(tags[0], WordType::VerbPast | WordType::VerbIng) {
                for k in 2..words.len() - 1 {
                    if !tags[..k].iter().any(is_finite_tensed)
                        && self.clause_is_valid_depth(&words[k..], depth - 1)
                    {
                        return true;
                    }
                }
            }
            // Trailing coordinated noun phrase ("raised by an aunt and uncle",
            // "promoted freedom and equality", "served as a minister and
            // educator"): a conjunction whose entire remainder is a verb-free noun
            // phrase, with the part before it a valid clause. Peels the "and <NP>"
            // so a coordinated final object/complement no longer blocks the clause.
            for c in (2..words.len() - 1).rev() {
                if matches!(tags[c], WordType::Conjunction)
                    && Self::is_np_tail(&tags[c + 1..])
                    && self.clause_is_valid_depth(&words[..c], depth - 1)
                {
                    return true;
                }
            }
            // Trailing coordinated prepositional phrase ("a record of slavery AND
            // of the precarious condition", "for the rights AND for the education",
            // "in religion AND in philosophy"): a conjunction followed by a second
            // preposition-headed phrase, with the part before it a valid clause.
            for c in (2..words.len() - 1).rev() {
                if matches!(tags[c], WordType::Conjunction)
                    && matches!(tags.get(c + 1), Some(WordType::Preposition))
                    && Self::is_np_tail(&tags[c + 2..])
                    && self.clause_is_valid_depth(&words[..c], depth - 1)
                {
                    return true;
                }
            }
            // Trailing coordinated infinitive / verb phrase ("wanted to free the
            // slaves AND to educate them", "pressed Lincoln to make peace AND to
            // enlist soldiers", "fought to win AND to be free"): a conjunction
            // followed by a "to"+verb infinitive (no finite verb in the conjunct),
            // with the part before it a valid clause. Peel the coordinated conjunct.
            for c in (2..words.len() - 2).rev() {
                if !matches!(tags[c], WordType::Conjunction) || words[c + 1] != "to" {
                    continue;
                }
                let is_finite = |t: &WordType| matches!(t,
                    WordType::VerbSg | WordType::VerbPl | WordType::VerbBe
                    | WordType::Auxiliary);
                if matches!(tags[c + 2], WordType::VerbBase)
                    && !tags[c + 1..].iter().any(is_finite)
                    && self.clause_is_valid_depth(&words[..c], depth - 1)
                {
                    return true;
                }
            }
            // Fronted infinitive purpose clause ("To secure freedom, they fought
            // hard", "To escape slavery, he fled north"): a sentence-initial
            // "to"+verb infinitive phrase up to the main-clause subject, then a full
            // clause. Split where the matrix subject + finite verb begins.
            if words[0] == "to" && matches!(tags.get(1), Some(WordType::VerbBase)) {
                for k in 3..words.len() - 1 {
                    if matches!(tags[k],
                        WordType::PronounSubj | WordType::PronounSg3
                        | WordType::ProperNoun | WordType::Determiner
                        | WordType::NounSg | WordType::NounPl)
                        && self.clause_is_valid_depth(&words[k..], depth - 1)
                    {
                        return true;
                    }
                }
            }
            // Reduced relative / participial post-modifier on a noun ("a woman
            // named Nancy", "barriers facing testimony", "an injury sustained in
            // his youth", "members of his family sold away"): a participle right
            // after a noun heads a phrase modifying it. Splice the phrase out and
            // re-check the clause; the phrase runs from the participle up to (not
            // past) the next finite present/aux verb, and every cut in that range
            // is tried so a following main clause is preserved. Removing the real
            // predicate instead leaves a verbless remainder that cannot validate,
            // so this only ever drops a genuine modifier.
            for k in 1..words.len() {
                if !matches!(tags[k], WordType::VerbPast | WordType::VerbIng) {
                    continue;
                }
                if !matches!(tags[k - 1],
                    WordType::NounSg | WordType::NounPl | WordType::ProperNoun) {
                    continue;
                }
                // A past-tense verb taking its own object pronoun ("survivors
                // bisected IT", "the dog chased THEM") is a finite ACTIVE verb — the
                // clause's predicate, not a passive reduced relative. Peeling it
                // would wrongly reduce "survivors bisected it … are embodying" to
                // "survivors are embodying". (A real reduced relative is passive and
                // objectless: "a woman called Nancy".)
                if matches!(tags[k], WordType::VerbPast)
                    && matches!(tags.get(k + 1), Some(WordType::PronounObj))
                {
                    continue;
                }
                // A past-participle reduced relative is PASSIVE, so its verb must
                // be able to head a passive. Two forms cannot, and betray a stray
                // finite verb wrongly read as a modifier:
                //   * a simple-past-only strong form ("the dog RAN", "the men
                //     SANG") — the participle would be "run"/"sung", not "ran"/
                //     "sang"; the tagger conflates them as VerbPast.
                //   * a strictly intransitive verb ("the cat SLEPT", "she SNORED")
                //     — no object to promote, so no passive.
                // Either way this VerbPast is the clause's own predicate, not a
                // reduced relative ("they walked by the cat slept" stays rejected).
                if matches!(tags[k], WordType::VerbPast)
                    && (crate::lexicon::is_simple_past_only(&words[k])
                        || crate::lexicon::intransitive_prep(&words[k]).is_some())
                {
                    continue;
                }
                let mut m = k + 1;
                while m < words.len() && !is_finite_tensed(&tags[m]) {
                    m += 1;
                }
                for end in (k + 1)..=m {
                    // The remainder must keep its own predicate verb; otherwise the
                    // participle being peeled was the clause's only verb, not a
                    // reduced relative ("the dog barked" ↛ verbless "the dog").
                    if !has_predicate_verb(&tags[..k]) && !has_predicate_verb(&tags[end..]) {
                        continue;
                    }
                    let mut spliced: Vec<String> = words[..k].to_vec();
                    spliced.extend_from_slice(&words[end..]);
                    if spliced.len() >= 2
                        && self.clause_is_valid_depth(&spliced, depth - 1)
                    {
                        return true;
                    }
                }
            }
            // Infinitive postmodifier on a noun ("the first woman to edit a
            // newspaper", "the right to resist oppression", "an effort to secure
            // freedom", "his refusal to comply"): a "to" + base-verb phrase right
            // after a noun is an infinitival relative modifying it. Splice the
            // phrase out (from "to" up to the next finite present/aux verb, trying
            // each cut) and re-check. Accept-only: the remainder must itself be a
            // valid clause, so dropping a genuine complement instead (where the
            // matrix needs it) just fails this branch rather than mis-accepting.
            for k in 1..words.len().saturating_sub(1) {
                if words[k] != "to" || !matches!(tags[k + 1], WordType::VerbBase) {
                    continue;
                }
                if !matches!(tags[k - 1],
                    WordType::NounSg | WordType::NounPl | WordType::ProperNoun) {
                    continue;
                }
                let mut m = k + 2;
                while m < words.len() && !is_finite_tensed(&tags[m]) {
                    m += 1;
                }
                for end in (k + 2)..=m {
                    // Same guard as the participial peel: don't strip the clause's
                    // only verb ("the dog to run" ↛ verbless "the dog").
                    if !has_predicate_verb(&tags[..k]) && !has_predicate_verb(&tags[end..]) {
                        continue;
                    }
                    let mut spliced: Vec<String> = words[..k].to_vec();
                    spliced.extend_from_slice(&words[end..]);
                    if spliced.len() >= 2
                        && self.clause_is_valid_depth(&spliced, depth - 1)
                    {
                        return true;
                    }
                }
            }
            // Trailing connector + noun phrase ("a writer as well as a speaker",
            // "abolitionists including Douglass", "leaders such as King"): a
            // multi-word coordinator/exemplifier whose entire remainder is a
            // verb-free noun phrase, with the part before it a valid clause. Peels
            // the connector phrase the way "and <NP>" is peeled above.
            const CONNECTORS: &[&[&str]] = &[
                &["as", "well", "as"], &["including"], &["such", "as"],
                &["along", "with"], &["together", "with"], &["rather", "than"],
                // Bare "as" + NP: an equative/role complement ("remembered her AS
                // a pioneer", "regarded him AS a hero", "served AS a minister").
                // The verb-free NP requirement keeps the subordinator "as" (which
                // is followed by a clause: "as the war ended") out.
                &["as"],
            ];
            for conn in CONNECTORS {
                for c in 1..words.len() {
                    if c + conn.len() >= words.len() { break; }
                    if words[c..].iter().zip(conn.iter()).take(conn.len())
                        .all(|(w, p)| w == p)
                        && Self::is_np_tail(&tags[c + conn.len()..])
                        && self.clause_is_valid_depth(&words[..c], depth - 1)
                    {
                        return true;
                    }
                }
            }
            // Finite complement / relative clause. A clause-final subordinate
            // clause introduced by complementiser "that" ("Still recognized that
            // the records were a resource", "she became convinced that God had
            // called her") or a relativiser who/which/that/whom/whose/where
            // ("a cabinetmaker who had seen…", "the records [that] he preserved")
            // — split at the marker; the matrix before it must be a valid clause
            // (a transitive matrix takes the clause as its object, approximated by
            // appending a dummy "it"), and the body after it must itself be a
            // valid clause. The relativiser stays attached to its clause so the
            // resolver's subject-relative rule can tag it.
            for p in 2..words.len() - 1 {
                let w = words[p].as_str();
                // "that" is a complementiser even when the resolver tagged it a
                // determiner (before an adjective: "insisted that gay people…") or
                // a subject pronoun (subject relative: "law that degrades…"); the
                // clause re-checks below guard against a wrong split.
                let is_that = w == "that"
                    && matches!(tags[p],
                        WordType::Conjunction | WordType::Determiner | WordType::PronounSubj);
                let is_rel = matches!(w, "who" | "whom" | "whose" | "which" | "where")
                    && matches!(tags[p - 1],
                        WordType::NounSg | WordType::NounPl | WordType::ProperNoun);
                if is_that {
                    let body = &words[p + 1..];
                    if self.clause_is_valid_depth(body, depth - 1) {
                        let mut matrix = words[..p].to_vec();
                        if self.clause_is_valid_depth(&matrix, depth - 1) {
                            return true;
                        }
                        matrix.push("it".to_string());
                        if self.clause_is_valid_depth(&matrix, depth - 1) {
                            return true;
                        }
                    }
                }
                // Relative clause with a SUBJECT or OBJECT gap. Applies to a
                // relativiser after a noun — who/whom/which/where, and "that" used
                // as a relativiser ("the law that Congress passed"). For each
                // possible end q of the relative body words[p+1..q]:
                //   * subject gap ("the man who led the march"): the relativiser is
                //     the subject, so re-express the body with a pronoun subject
                //     ("they led the march").
                //   * object gap ("the law that Congress passed"): the body has its
                //     own subject and the GAP is the object, so append a dummy
                //     object ("Congress passed it").
                // then splice the relative out and re-check the matrix.
                let after_noun = matches!(tags[p - 1],
                    WordType::NounSg | WordType::NounPl | WordType::ProperNoun);
                let gap_rel = is_rel
                    || (is_that && after_noun)
                    || (after_noun && matches!(words[p].as_str(), "whom" | "which"));
                if gap_rel {
                    for q in (p + 2)..=words.len() {
                        // The matrix resumes with its (finite) verb after the
                        // relative clause, so only split where words[q] starts the
                        // matrix predicate — O(n) candidate splits, not O(n²).
                        if q < words.len() && !matches!(tags[q],
                            WordType::VerbSg | WordType::VerbPl | WordType::VerbPast
                            | WordType::VerbBe | WordType::Auxiliary) {
                            continue;
                        }
                        // subject-gap reading — try a plural ("they led the
                        // march") AND a singular ("it degrades personality")
                        // pronoun so a 3sg relative verb agreeing with a singular
                        // head ("a law that degrades…") is not rejected on number.
                        let mut subj = vec!["they".to_string()];
                        subj.extend_from_slice(&words[p + 1..q]);
                        let mut subj_sg = vec!["it".to_string()];
                        subj_sg.extend_from_slice(&words[p + 1..q]);
                        // object-gap reading
                        let body_ok = (subj.len() >= 2
                            && self.clause_is_valid_depth(&subj, depth - 1))
                            || (subj_sg.len() >= 2
                                && self.clause_is_valid_depth(&subj_sg, depth - 1))
                            || object_gap_fillings(&words[p + 1..q], &tags[p + 1..q])
                                .any(|obj| self.clause_is_valid_depth(&obj, depth - 1));
                        if !body_ok {
                            continue;
                        }
                        let mut matrix = words[..p].to_vec();
                        matrix.extend_from_slice(&words[q..]);
                        if self.clause_is_valid_depth(&matrix, depth - 1) {
                            return true;
                        }
                    }
                }
            }
            // Reduced (contact) object relative — no relativiser ("the book she
            // wrote sold widely", "the people he led found freedom", "the speech
            // [that] he delivered"). A head noun directly followed by a NEW clause
            // subject (a subject pronoun or a proper noun) begins an object-gap
            // relative whose object is the head. For each end q, the body
            // words[p..q] + a dummy object must be a valid clause and the matrix
            // (head + words[q..]) must validate. Object gap only (a reduced subject
            // relative is ungrammatical), and the new subject must differ from an
            // apposition (a determiner-less proper name right after a role noun is
            // handled by the apposition collapse, which the matrix re-check covers).
            for p in 2..words.len().saturating_sub(1) {
                if !matches!(tags[p - 1],
                    WordType::NounSg | WordType::NounPl | WordType::ProperNoun) {
                    continue;
                }
                if !matches!(tags[p],
                    WordType::PronounSubj | WordType::PronounSg3 | WordType::ProperNoun) {
                    continue;
                }
                for q in (p + 2)..=words.len() {
                    // Only split where the matrix predicate (a finite verb) resumes.
                    if q < words.len() && !matches!(tags[q],
                        WordType::VerbSg | WordType::VerbPl | WordType::VerbPast
                        | WordType::VerbBe | WordType::Auxiliary) {
                        continue;
                    }
                    if !object_gap_fillings(&words[p..q], &tags[p..q])
                        .any(|body| self.clause_is_valid_depth(&body, depth - 1))
                    {
                        continue;
                    }
                    let mut matrix = words[..p].to_vec();
                    matrix.extend_from_slice(&words[q..]);
                    if matrix.len() >= 2 && self.clause_is_valid_depth(&matrix, depth - 1) {
                        return true;
                    }
                }
            }
            // Zero-"that" complement clause ("he believed slavery was wrong", "she
            // knew the war would end", "they hoped he would win", "Congress ruled
            // the law was void"): a clause-taking verb directly followed by an
            // embedded clause with no complementiser. Split right after the verb;
            // the matrix (subject + verb + a dummy "it" object) and the embedded
            // clause must each validate. Gated to a set of complement-taking verbs
            // so it does not fire on a plain transitive ("he saw the dog"); O(n).
            const CLAUSE_VERBS: &[&str] = &[
                "believed", "believes", "believe", "knew", "knows", "know",
                "thought", "thinks", "think", "said", "says", "say", "hoped",
                "hopes", "hope", "felt", "feels", "feel", "realized", "realizes",
                "realize", "argued", "argues", "argue", "claimed", "claims",
                "claim", "insisted", "insists", "recognized", "recognizes",
                "recognize", "decided", "decides", "heard", "hears", "showed",
                "shows", "found", "finds", "suggested", "suggests", "maintained",
                "maintains", "declared", "declares", "assumed", "assumes",
                "asserted", "asserts", "understood", "understands", "agreed",
                "agrees", "remembered", "remembers", "supposed", "supposes",
                "feared", "fears", "wished", "discovered", "discovers", "concluded",
                "concludes", "proved", "proves", "explained", "explains", "revealed",
                "reveals", "stated", "states", "noted", "notes", "reported",
                "reports", "added", "adds", "held", "holds", "ruled", "rules",
                "announced", "announces", "confirmed", "confirms", "denied",
                "denies", "admitted", "admits", "observed", "observes", "warned",
                "warns", "predicted", "predicts", "learned", "learns", "wrote",
                "writes", "ensured", "ensures", "feels",
            ];
            for k in 1..words.len().saturating_sub(2) {
                if !CLAUSE_VERBS.contains(&words[k].as_str())
                    || !matches!(tags[k], WordType::VerbPast | WordType::VerbSg
                        | WordType::VerbPl | WordType::VerbBase)
                {
                    continue;
                }
                if !matches!(tags[k + 1],
                    WordType::PronounSubj | WordType::PronounSg3 | WordType::ProperNoun
                    | WordType::Determiner | WordType::NounSg | WordType::NounPl) {
                    continue;
                }
                if !self.clause_is_valid_depth(&words[k + 1..], depth - 1) {
                    continue;
                }
                let mut matrix = words[..k + 1].to_vec();
                matrix.push("it".to_string());
                if self.clause_is_valid_depth(&matrix, depth - 1) {
                    return true;
                }
            }
            // Phrasal-verb particle mid-clause ("grew up working the land", "set
            // up a school", "carried out the plan", "passed down the story"): a
            // particle directly after a verb with material following. Splice the
            // particle out and re-check — the bare verb keeps the clause's shape.
            const MID_PARTICLES: &[&str] = &[
                "up", "out", "down", "off", "away", "back", "over", "in", "on",
                "around", "along", "forward",
            ];
            for k in 1..words.len() - 1 {
                if MID_PARTICLES.contains(&words[k].as_str())
                    && matches!(tags[k], WordType::Adverb | WordType::Preposition)
                    && matches!(tags[k - 1], WordType::VerbPast | WordType::VerbBase
                        | WordType::VerbPl | WordType::VerbSg | WordType::VerbIng)
                {
                    let mut spliced: Vec<String> = words[..k].to_vec();
                    spliced.extend_from_slice(&words[k + 1..]);
                    if self.clause_is_valid_depth(&spliced, depth - 1) {
                        return true;
                    }
                }
            }
            // Mid-clause adverbial idiom ("he AS GOOD AS admitted it", "they ALL
            // BUT abandoned the plan", "it MORE OR LESS works"): a fixed
            // multi-word hedge modifying the verb. Splice the idiom out and
            // re-check the bare clause. Word-anchored (an exact fixed span), so
            // it cannot swallow arbitrary material.
            const MID_IDIOMS: &[&[&str]] = &[
                &["as", "good", "as"], &["all", "but"], &["more", "or", "less"],
            ];
            for idiom in MID_IDIOMS {
                for k in 1..words.len().saturating_sub(idiom.len()) {
                    if words[k..k + idiom.len()].iter()
                        .zip(idiom.iter())
                        .all(|(w, p)| w.eq_ignore_ascii_case(p))
                    {
                        let mut spliced: Vec<String> = words[..k].to_vec();
                        spliced.extend_from_slice(&words[k + idiom.len()..]);
                        if spliced.len() >= 2
                            && self.clause_is_valid_depth(&spliced, depth - 1)
                        {
                            return true;
                        }
                    }
                }
            }
            // Object-complement / depictive adjective ("made the community
            // self-sufficient", "declared the law unconstitutional", "found him
            // guilty", "he was born free", "they were raised poor"): a clause
            // ending in a predicate adjective on the object or on a passive
            // participle. Drop the final adjective and re-check the remaining
            // clause. Accept-only and self-guarding: a copular "the cake is
            // delicious" reduces to "the cake is", which is not a valid clause, so
            // only genuine object-complement / depictive clauses are rescued.
            if matches!(tags[tags.len() - 1], WordType::Adjective)
                && matches!(tags[tags.len() - 2],
                    WordType::NounSg | WordType::NounPl | WordType::ProperNoun
                    | WordType::PronounObj | WordType::VerbPast)
                && self.clause_is_valid_depth(&words[..words.len() - 1], depth - 1)
            {
                return true;
            }
            // Measure phrase before a dimension adjective ("he was 77 years old",
            // "the wall was ten feet high"): a "<number> <plural-noun>" measure
            // modifies a final predicate adjective. The flat measure frame matches
            // a spelled cardinal but a digit number slips through, so splice out the
            // "<number> <plural-noun>" and re-check ("he was old"). Accept-only.
            if tags.len() >= 4
                && matches!(tags[tags.len() - 1], WordType::Adjective)
                && matches!(tags[tags.len() - 2], WordType::NounPl)
                && matches!(tags[tags.len() - 3], WordType::Number)
            {
                let mut spliced: Vec<String> = words[..words.len() - 3].to_vec();
                spliced.push(words[words.len() - 1].clone());
                if spliced.len() >= 2 && self.clause_is_valid_depth(&spliced, depth - 1) {
                    return true;
                }
            }
            // Passive object-complement with a retained predicate noun ("he was
            // elected president", "she was named chairman", "he was made leader",
            // "he was appointed the first director"): the passive of an
            // elect/name/make object-complement keeps a bare predicate nominal that
            // no passive frame spans. If the clause contains a "be" and ends in a
            // (optionally determined/adjective-modified) noun right after a past
            // participle, drop that predicate nominal and re-check the bare passive
            // ("he was elected"). Accept-only.
            if words.len() >= 3
                && tags.iter().any(|t| matches!(t, WordType::VerbBe))
            {
                let last = words.len() - 1;
                if matches!(tags[last], WordType::NounSg | WordType::NounPl) {
                    // Skip back over an optional adjective and determiner.
                    let mut j = last;
                    if j > 0 && matches!(tags[j - 1], WordType::Adjective) { j -= 1; }
                    if j > 0 && matches!(tags[j - 1], WordType::Determiner) { j -= 1; }
                    if j > 0 && matches!(tags[j - 1], WordType::VerbPast)
                        && self.clause_is_valid_depth(&words[..j], depth - 1)
                    {
                        return true;
                    }
                }
            }
            // "not (only/just) X but (also) Y" / "not as X but as Y" correlative
            // ("a speaker not only for abolition but for education", "remembered
            // not as a hero but as a villain"): drop the "not … but" span, leaving
            // the second conjunct ("a speaker for education", "remembered as a
            // villain"), and re-check. Accept-only.
            for k in 1..words.len().saturating_sub(2) {
                if words[k] != "not" {
                    continue;
                }
                if let Some(rel_m) = words[k + 1..].iter().position(|w| w == "but") {
                    let m = k + 1 + rel_m;
                    let mut spliced: Vec<String> = words[..k].to_vec();
                    spliced.extend_from_slice(&words[m + 1..]);
                    if spliced.len() >= 2 && self.clause_is_valid_depth(&spliced, depth - 1) {
                        return true;
                    }
                }
            }
            // Trailing infinitival complement ("they were forced TO witness the
            // event", "he was made TO confess", "she was the first TO arrive", "they
            // fought TO win"): a "to"+base-verb infinitive closing the clause is a
            // complement/adjunct on what precedes. Drop from "to" to the end and
            // re-check the head clause ("they were forced"). Accept-only.
            for k in 1..words.len().saturating_sub(1) {
                if words[k] == "to"
                    && matches!(tags.get(k + 1), Some(WordType::VerbBase | WordType::VerbPl))
                    && self.clause_is_valid_depth(&words[..k], depth - 1)
                {
                    return true;
                }
            }
            // Sentence-initial coordinating conjunction ("And that is all it is
            // about", "But we go up together", "So the struggle continued", "Yet he
            // persevered"): spoken and informal prose constantly opens a sentence
            // with a coordinator joining it to the previous one. Drop a leading
            // and/but/so/or/yet/nor and re-check the remainder. Accept-only.
            if words.len() >= 3
                && matches!(words[0].as_str(),
                    "and" | "but" | "so" | "or" | "yet" | "nor")
                && self.clause_is_valid_depth(&words[1..], depth - 1)
            {
                return true;
            }
            // Trailing adverb ("he is happy to join you TODAY", "they marched ON",
            // "she succeeded EVENTUALLY", "he spoke THEN"): a clause-final adverb is
            // an adjunct on the whole clause. Drop it and re-check. Accept-only.
            if words.len() >= 3 && matches!(tags[words.len() - 1], WordType::Adverb)
                && self.clause_is_valid_depth(&words[..words.len() - 1], depth - 1)
            {
                return true;
            }
            // Split infinitive ("declined to formally endorse it", "wanted to
            // greatly improve conditions", "promised to never surrender"): an
            // adverb wedged between the infinitive marker "to" and its base verb.
            // Drop the adverb and re-check so the "to"+verb infinitive is contiguous.
            for k in 1..words.len() - 1 {
                if words[k - 1] == "to"
                    && matches!(tags[k], WordType::Adverb)
                    && matches!(tags[k + 1], WordType::VerbBase | WordType::VerbPl)
                {
                    let mut spliced: Vec<String> = words[..k].to_vec();
                    spliced.extend_from_slice(&words[k + 1..]);
                    if self.clause_is_valid_depth(&spliced, depth - 1) {
                        return true;
                    }
                }
            }
            // Trailing "to" + gerund adjunct ("devoted her life to caring for the
            // poor", "committed herself to ending slavery"): the preposition "to"
            // with a gerundial object closes the clause. Peel it (no finite verb in
            // the tail) and re-check the head. Accept-only.
            for k in 2..words.len().saturating_sub(1) {
                if words[k] == "to"
                    && matches!(tags[k + 1], WordType::VerbIng)
                    && !tags[k + 1..].iter().any(|t| matches!(t,
                        WordType::VerbSg | WordType::VerbPl | WordType::VerbBe
                        | WordType::Auxiliary))
                    && self.clause_is_valid_depth(&words[..k], depth - 1)
                {
                    return true;
                }
            }
            // Stacked attributive adjectives ("a free-born African American
            // abolitionist", "a prominent national figure"): some flat patterns
            // admit only one pre-nominal adjective, so a second stacked adjective
            // blocks the clause. Drop one of two adjacent adjectives (inside an NP,
            // i.e. preceded by a determiner/adjective/preposition/copula) and
            // re-check; recursion peels stacks of three or more. Accept-only.
            for k in 1..words.len().saturating_sub(1) {
                if matches!(tags[k], WordType::Adjective)
                    && matches!(tags[k + 1], WordType::Adjective)
                    && matches!(tags[k - 1],
                        WordType::Determiner | WordType::Adjective
                        | WordType::Preposition | WordType::VerbBe)
                {
                    let mut spliced: Vec<String> = words[..k].to_vec();
                    spliced.extend_from_slice(&words[k + 1..]);
                    if self.clause_is_valid_depth(&spliced, depth - 1) {
                        return true;
                    }
                }
            }
            // Possessive modifier inside a noun phrase ("a bachelor's degree", "a
            // master's degree", "the nation's history", "a mother's love"): a
            // possessive determiner (the 's clitic, tagged Determiner) sitting
            // between an outer determiner/adjective and the head noun is a modifier
            // of that head. Drop it ("a bachelor's degree" → "a degree") and
            // re-check — two stacked determiners otherwise match no flat NP.
            for k in 1..words.len() - 1 {
                if matches!(tags[k], WordType::Determiner)
                    && (words[k].ends_with("'s") || words[k].ends_with("\u{2019}s"))
                    && matches!(tags[k - 1], WordType::Determiner | WordType::Adjective)
                    && matches!(tags[k + 1], WordType::NounSg | WordType::NounPl
                        | WordType::Adjective)
                {
                    let mut spliced: Vec<String> = words[..k].to_vec();
                    spliced.extend_from_slice(&words[k + 1..]);
                    if self.clause_is_valid_depth(&spliced, depth - 1) {
                        return true;
                    }
                }
            }
            // Free relative as a nominal ("in what is now Ontario", "did what they
            // wanted", "what he believed was true"): a "what"/"whatever" not at the
            // sentence start, after a preposition or verb, heads a free relative
            // clause that functions as a noun phrase. Replace "what" + its clause
            // body (which must validate as a clause) with a placeholder "it" and
            // re-check; try each body end.
            for k in 1..words.len().saturating_sub(2) {
                if !matches!(words[k].as_str(), "what" | "whatever")
                    || !matches!(tags[k - 1],
                        WordType::Preposition | WordType::VerbPast | WordType::VerbSg
                        | WordType::VerbPl | WordType::VerbBase | WordType::VerbBe) {
                    continue;
                }
                for q in (k + 2)..=words.len() {
                    // body = the free-relative clause after "what"; it has a gap
                    // (subject or object), so try both a "they"-subject and an
                    // "it"-object filling, like the relative handling.
                    let mut subj_it = vec!["it".to_string()];
                    subj_it.extend_from_slice(&words[k + 1..q]);
                    let mut objb = words[k + 1..q].to_vec();
                    objb.push("it".to_string());
                    let body_ok = self.clause_is_valid_depth(&words[k + 1..q], depth - 1)
                        || (subj_it.len() >= 2 && self.clause_is_valid_depth(&subj_it, depth - 1))
                        || self.clause_is_valid_depth(&objb, depth - 1);
                    if !body_ok {
                        continue;
                    }
                    let mut probe: Vec<String> = words[..k].to_vec();
                    probe.push("it".to_string());
                    probe.extend_from_slice(&words[q..]);
                    if self.clause_is_valid_depth(&probe, depth - 1) {
                        return true;
                    }
                }
            }
            // Noun-noun compound modifier ("a leg injury", "the tobacco factory",
            // "the slave power", "the lecture circuit"): a noun directly before
            // another noun, inside a noun phrase (preceded by a determiner or
            // adjective), is an attributive modifier of the head. Drop the
            // modifier noun and re-check the clause. Done in the fallback (not the
            // resolver) so it never perturbs flat-pattern tagging or the catalogue
            // ratchet, only rescues an otherwise-grammatical clause.
            for k in 1..words.len() - 1 {
                if matches!(tags[k], WordType::NounSg | WordType::NounPl | WordType::ProperNoun)
                    && matches!(tags[k + 1], WordType::NounSg | WordType::NounPl)
                    && matches!(tags[k - 1],
                        WordType::Determiner | WordType::Adjective
                        | WordType::Preposition | WordType::VerbPast
                        | WordType::VerbBase | WordType::VerbSg | WordType::VerbPl)
                {
                    let mut spliced: Vec<String> = words[..k].to_vec();
                    spliced.extend_from_slice(&words[k + 1..]);
                    if self.clause_is_valid_depth(&spliced, depth - 1) {
                        return true;
                    }
                }
            }
        }
        false
    }

    /// Whether `tags` form a non-empty prepositional-object noun phrase: only
    /// noun-phrase constituents (determiner, adjective, noun, proper noun,
    /// number, object pronoun), with no verb, conjunction, or clause material —
    /// so stripping it as a trailing adjunct cannot swallow a second clause.
    /// Replace each *balanced* quoted span (text between a pair of quote marks)
    /// with the placeholder noun "thing", drop a stray unpaired quote, and return
    /// the rewritten sentence — or None if there are fewer than two quote marks.
    /// Lets the quotation fallback in `validate` treat a quoted title/aside as a
    /// droppable appositive noun and a quoted complement as a filled noun slot.
    fn quote_normalized(s: &str) -> Option<String> {
        let is_q = |c: char| matches!(c, '"' | '\u{201c}' | '\u{201d}' | '\u{201e}' | '\u{201f}');
        let total = s.chars().filter(|c| is_q(*c)).count();
        if total < 2 {
            return None;
        }
        let paired_limit = (total / 2) * 2; // ignore a trailing odd quote
        let mut out = String::new();
        let mut seen = 0usize;
        let mut in_quote = false;
        for c in s.chars() {
            if is_q(c) {
                seen += 1;
                if seen <= paired_limit {
                    if !in_quote {
                        in_quote = true;
                        out.push_str(" thing ");
                    } else {
                        in_quote = false;
                    }
                }
                // a stray unpaired quote is simply dropped
            } else if !in_quote {
                out.push(c);
            }
        }
        Some(out)
    }

    fn is_np_tail(tags: &[WordType]) -> bool {
        if tags.is_empty() {
            return false;
        }
        // Plain noun-phrase constituents (determiner, modifiers, nominal heads, and
        // a degree/measure adverb like "nearly two decades", "about thirty people").
        let np_tok = |t: &WordType| matches!(t,
            WordType::Determiner | WordType::Adjective | WordType::NounSg
            | WordType::NounPl | WordType::ProperNoun | WordType::Number
            | WordType::Ordinal | WordType::PronounObj | WordType::Adverb);
        let np_head = |t: &WordType| matches!(t,
            WordType::NounSg | WordType::NounPl | WordType::ProperNoun
            | WordType::Number | WordType::PronounObj);
        // A gerund phrase ("leading the people", "giving instructions", "breaking
        // laws") is nominal: the VerbIng heads it and the rest is plain NP material.
        // Restricting the gerund to the HEAD (not anywhere in the span) keeps the
        // adjunct peels that call this from matching far more spans than needed.
        if matches!(tags[0], WordType::VerbIng) {
            return tags[1..].iter().all(np_tok);
        }
        tags.iter().any(np_head) && tags.iter().all(np_tok)
    }

    /// Whether a comma-delimited sentence is valid: some subset of the segments,
    /// concatenated in order, forms a valid clause and every dropped segment is
    /// an adjunct. See the `comma_structure` fallback in `validate` for the cases
    /// this captures. Bounded to <=6 segments so the 2^n subset search stays cheap.
    fn comma_structure_valid(&self, segments: &[Vec<String>]) -> bool {
        let n = segments.len();
        if !(2..=8).contains(&n) {
            return false;
        }
        // Comma splice / asyndetic coordination of independent clauses ("You may
        // rejoice, I must mourn"; "I came, I saw, I conquered"; "Now is the time,
        // and the time is now"): every segment is itself a valid clause (or a
        // droppable adjunct), and at least two are full clauses.
        {
            let mut clause_count = 0usize;
            let all_ok = segments.iter().all(|seg| {
                if self.clause_is_valid(seg) { clause_count += 1; true }
                else { self.is_adjunct_segment(seg) }
            });
            if all_ok && clause_count >= 2 {
                return true;
            }
        }
        // Serial predicate coordination across commas ("He grew up working the
        // land, married Anne Hampton in 1829, and raised three children"): the
        // first segment is a full clause, and each later segment is either an
        // adjunct or a shared-subject predicate (re-tested with "they" prepended,
        // after stripping a leading coordinator).
        if self.clause_is_valid(&segments[0]) {
            let rest_ok = segments[1..].iter().all(|seg| {
                if self.is_adjunct_segment(seg) {
                    return true;
                }
                let body: &[String] = if seg.first()
                    .map_or(false, |w| matches!(w.as_str(), "and" | "or" | "but" | "nor"))
                {
                    &seg[1..]
                } else {
                    &seg[..]
                };
                let mut probe = vec!["they".to_string()];
                probe.extend_from_slice(body);
                probe.len() >= 2 && self.clause_is_valid(&probe)
            });
            if rest_ok {
                return true;
            }
        }
        for mask in 1u32..(1 << n) {
            let mut kept: Vec<String> = Vec::new();
            let mut drops_ok = true;
            for i in 0..n {
                if mask & (1 << i) != 0 {
                    kept.extend_from_slice(&segments[i]);
                } else if !self.is_adjunct_segment(&segments[i]) {
                    drops_ok = false;
                    break;
                }
            }
            if drops_ok && kept.len() >= 2 && self.clause_is_valid(&kept) {
                return true;
            }
        }
        false
    }

    /// Whether a comma segment is a droppable adjunct: a bare noun phrase, or a
    /// phrase opening with a preposition / coordinator / relativiser / participle
    /// / adverb (a PP, "and X", "where …", "named …", "however …"). These are the
    /// things a comma sets off around a main clause.
    fn is_adjunct_segment(&self, words: &[String]) -> bool {
        if words.is_empty() {
            return true;
        }
        // Parenthetical discourse markers ("You see, …", "You know, …", "I mean,
        // …", "Of course, …") are set off by commas and carry no clause content,
        // even though they contain a verb. Common in the speech corpora. Drop them.
        const DISCOURSE_MARKERS: &[&str] = &[
            "you see", "you know", "i mean", "i think", "i believe", "i suppose",
            "mind you", "of course", "in fact", "after all", "to be sure",
            "as you know", "you understand", "let me tell you",
        ];
        if DISCOURSE_MARKERS.contains(&words.join(" ").as_str()) {
            return true;
        }
        let tags = self.lexicon.resolve_sentence(words);
        if Self::is_np_tail(&tags) {
            return true;
        }
        // A segment with no verb of any kind cannot be an independent clause, so
        // it is a set-off modifier ("years later", "a powerful protest against
        // slavery", "the abolitionist lecture circuit").
        let has_verb = tags.iter().any(|t| matches!(t,
            WordType::VerbSg | WordType::VerbPl | WordType::VerbBase
            | WordType::VerbPast | WordType::VerbBe | WordType::VerbIng
            | WordType::Auxiliary));
        if !has_verb {
            return true;
        }
        // Appositive noun phrase that only LOOKS like a clause because of an
        // embedded gerund or relative clause ("an extraordinary achievement of
        // planning", "the same disease that had killed his daughter", "a refuge for
        // fugitives fleeing slavery"). If it opens with a determiner/adjective and
        // has no finite verb of its own — every finite verb, if any, sits inside a
        // relative clause introduced by a relativiser — it is an NP, so droppable.
        if matches!(tags[0], WordType::Determiner | WordType::Adjective) {
            let first_finite = tags.iter().position(|t| matches!(t,
                WordType::VerbSg | WordType::VerbPl | WordType::VerbPast
                | WordType::VerbBe));
            match first_finite {
                None => return true,
                Some(p) => {
                    let rel_before = words[..p].iter().any(|w| matches!(w.as_str(),
                        "that" | "which" | "who" | "whom" | "whose" | "where"
                        | "when"));
                    if rel_before {
                        return true;
                    }
                }
            }
        }
        let w0 = words[0].as_str();
        matches!(tags[0],
            WordType::Preposition | WordType::Conjunction | WordType::QuestionWord
            | WordType::VerbIng | WordType::VerbPast | WordType::Adverb)
            || Self::SUBORDINATORS.contains(&w0)
            || matches!(w0, "after" | "who" | "whom" | "whose" | "which"
                | "where" | "when" | "that" | "including" | "such" | "now")
    }

    /// The sentence with ONE pair of wrapping quotation marks or parentheses
    /// removed. Dialogue in prose arrives fully quoted — `"Did the dog bark?"` —
    /// which puts a mark on both ends, so `ends_with('?')` and the wh-initial
    /// test in `validate` both fail and the question stops being routed as one.
    /// `split_words` strips those marks, so the quoted form resolves to exactly
    /// the same tags as its bare twin and must get the same sentence type.
    ///
    /// Deliberately narrow. Only a WHOLE-sentence wrapper is stripped, and only
    /// when the mark occurs exactly twice, so `He asked, "What now?"` keeps its
    /// declarative type (it does not start with a quote) and `"A" and "B"` is
    /// left alone (four marks, not a wrapper).
    fn unwrap_wrapped(s: &str) -> &str {
        let t = s.trim();
        let mut it = t.chars();
        let (Some(first), Some(last)) = (it.next(), it.next_back()) else {
            return t;
        };
        let balanced = match (first, last) {
            ('"', '"') | ('\u{201c}', '\u{201d}') | ('\'', '\'') => {
                t.chars().filter(|c| *c == first || *c == last).count() == 2
            }
            ('(', ')') => {
                t.chars().filter(|c| *c == '(').count() == 1
                    && t.chars().filter(|c| *c == ')').count() == 1
            }
            _ => false,
        };
        if balanced {
            t[first.len_utf8()..t.len() - last.len_utf8()].trim()
        } else {
            t
        }
    }

    /// The ordinary declarative match chain: sentence patterns, then the two
    /// fragment tiers, then any non-error pattern. Shared by the plain
    /// declarative route and the negative route so a negated sentence cannot
    /// silently get a shorter chain than its affirmative twin.
    fn match_declarative_chain(&self, words: &[String]) -> Vec<String> {
        let s_matches = self.lexicon.match_sentence_pattern(words);
        if !s_matches.is_empty() {
            return s_matches;
        }
        let valid_fragment_matches =
            self.lexicon.match_pattern_by_purpose(words, PatternPurpose::ValidFragment);
        if !valid_fragment_matches.is_empty() {
            return valid_fragment_matches;
        }
        let fragment_matches =
            self.lexicon.match_pattern_by_purpose(words, PatternPurpose::Fragment);
        if !fragment_matches.is_empty() {
            return fragment_matches;
        }
        self.lexicon.match_non_error_pattern(words)
    }

    pub fn validate(&self, sentence: &str) -> ValidationDetails {
        let start = std::time::Instant::now();
        // One fresh clause memo per sentence, shared across all the fallback paths.
        CLAUSE_MEMO.with(|m| m.borrow_mut().clear());
        CLAUSE_WORK.with(|w| w.set(0));
        let (words, _caps) = prepare_sentence(sentence);

        if words.is_empty() {
            return ValidationDetails {
                result: ValidationResult::Error,
                words: vec![],
                tags: vec![],
                matched_patterns: vec![],
                is_question: false,
                is_negative: false,
                is_exclamation: false,
                complexity: 0.0,
                duration_ms: start.elapsed().as_millis(),
                semantic: None,
                sense: None,
                grammar_issues: vec!["Empty sentence".to_string()],
                budget_exhausted: false,
            };
        }

        // The sentence with a whole-sentence quote/paren wrapper removed. Hoisted
        // ABOVE the arithmetic early return so both exits read the sentence type
        // off the same string; when this lived below it, a quoted arithmetic
        // statement returned an is_exclamation computed from the raw text and so
        // disagreed with its unquoted twin.
        let trimmed = Self::unwrap_wrapped(sentence);

        // Arithmetic statements ("2 + 2 = 4", "two plus two equals four", or any
        // mix) are recognised directly. This bypasses POS tagging, which would
        // otherwise leave bare digits/operators as Unknown. We recognise against
        // the original-cased tokens, not the downcased ones, because canonical
        // Roman numerals ("VII", "XLII") are uppercase — downcasing them first
        // would hide them from the arithmetic recogniser. The original-cased
        // tokens are also what we store, so the downstream truth checker
        // (which re-reads `words`) sees the numerals as written.
        let raw_words = split_words(sentence);
        if crate::math::is_arithmetic_statement(&raw_words) {
            let tagged = self.lexicon.resolve_sentence(&words);
            let complexity = self.calculate_complexity(&raw_words, &tagged);
            return ValidationDetails {
                result: ValidationResult::Valid,
                words: raw_words,
                tags: tagged,
                matched_patterns: vec!["arithmetic_statement".to_string()],
                is_question: false,
                is_negative: false,
                is_exclamation: trimmed.ends_with('!'),
                complexity,
                duration_ms: start.elapsed().as_millis(),
                semantic: None,
                sense: None,
                grammar_issues: vec![],
                budget_exhausted: false,
            };
        }

        // Tag every word using whole-sentence context-aware resolution
        let tagged: Vec<WordType> = self.lexicon.resolve_sentence(&words);

        // Detect sentence type. `trimmed` is the unwrapped sentence, computed
        // above, so quoted dialogue keeps the type of the sentence it quotes.
        let has_question_mark = trimmed.ends_with('?');
        let lower_trimmed = trimmed.to_lowercase();
        
        let is_question_word_start = lower_trimmed.starts_with("what ") ||
                                      lower_trimmed.starts_with("where ") ||
                                      lower_trimmed.starts_with("when ") ||
                                      lower_trimmed.starts_with("why ") ||
                                      lower_trimmed.starts_with("who ") ||
                                      lower_trimmed.starts_with("whom ") ||
                                      lower_trimmed.starts_with("whose ") ||
                                      lower_trimmed.starts_with("which ") ||
                                      lower_trimmed.starts_with("how ") ||
                                      lower_trimmed.starts_with("what?") ||
                                      lower_trimmed.starts_with("where?") ||
                                      lower_trimmed.starts_with("when?") ||
                                      lower_trimmed.starts_with("why?") ||
                                      lower_trimmed.starts_with("who?") ||
                                      lower_trimmed.starts_with("how?") ||
                                      lower_trimmed == "what" ||
                                      lower_trimmed == "where" ||
                                      lower_trimmed == "when" ||
                                      lower_trimmed == "why" ||
                                      lower_trimmed == "who" ||
                                      lower_trimmed == "how";
        
        let is_question = has_question_mark || is_question_word_start;
        let is_exclamation = trimmed.ends_with('!');
        // Read the negators off the TOKENS, not the raw string. A raw
        // `contains(" not ")` needs a literal space on BOTH sides, so it misses
        // every sentence-final negator ("She is not.") and every negator glued
        // to punctuation — the same class of bug `check_article_errors` had.
        // `words` is already contraction-expanded, so "isn't" arrives as "not";
        // the `n't` test only covers a contraction expand_one does not list.
        let is_negative = words.iter().any(|w| {
            matches!(w.as_str(), "not" | "never" | "no" | "none" | "nothing" | "nobody")
                || w.ends_with("n't")
        });
        let is_short_input = words.len() <= 2;
        
        // Match patterns based on sentence type - prioritize fragments for short inputs
        let pattern_matches = if is_question {
            let q_matches = self.lexicon.match_question_pattern(&words);
            if !q_matches.is_empty() {
                q_matches
            } else {
                // Echo questions ("You went where?") keep the wh-word in situ, so
                // they are tagged as questions but only match EchoQuestion patterns.
                let echo = self.lexicon.match_echo_pattern(&words);
                if !echo.is_empty() {
                    echo
                } else {
                    // A wh-INITIAL DECLARATIVE — no question mark, routed here only
                    // by its opening word — may be a pseudo-cleft ("What he is is
                    // big.", "What they eat is what they eat."), which is a plain
                    // sentence with a free-relative subject. Try sentence patterns
                    // before falling back to fragments.
                    let s_matches = if !has_question_mark {
                        self.lexicon.match_sentence_pattern(&words)
                    } else {
                        vec![]
                    };
                    if !s_matches.is_empty() {
                        s_matches
                    } else {
                        // Short questions like "Why?" or "Who?" are valid fragments
                        let vf = self.lexicon.match_pattern_by_purpose(&words, PatternPurpose::ValidFragment);
                        if !vf.is_empty() { vf } else {
                            self.lexicon.match_pattern_by_purpose(&words, PatternPurpose::Fragment)
                        }
                    }
                }
            }
        } else if is_negative {
            // Negative patterns get first refusal, but a negated sentence is
            // still an ordinary sentence: fall through the SAME chain as a
            // declarative rather than dead-ending at match_sentence_pattern.
            // Dead-ending here cost every negated fragment its fragment routes,
            // which only stayed invisible while is_negative under-fired.
            let n_matches = self.lexicon.match_negative_pattern(&words);
            if !n_matches.is_empty() {
                n_matches
            } else {
                self.match_declarative_chain(&words)
            }
        } else if is_short_input {
            // For short inputs (1-2 words), try fragment patterns first
            let fragment_matches = self.lexicon.match_pattern_by_purpose(&words, PatternPurpose::ValidFragment);
            if !fragment_matches.is_empty() {
                fragment_matches
            } else {
                let regular_fragments = self.lexicon.match_pattern_by_purpose(&words, PatternPurpose::Fragment);
                if !regular_fragments.is_empty() {
                    regular_fragments
                } else {
                    // Then try sentence patterns
                    self.lexicon.match_sentence_pattern(&words)
                }
            }
        } else {
            // For longer inputs, try sentence patterns first
            self.match_declarative_chain(&words)
        };
        
        let has_unknowns = tagged.iter().any(|t| *t == WordType::Unknown);
        let standins: Vec<String> = words
            .iter()
            .zip(tagged.iter())
            .filter(|(w, t)| **t == WordType::ProperNoun && self.lexicon.get_types(&w.to_lowercase()).is_none())
            .map(|(w, _)| w.to_lowercase())
            .collect();
        let _standin_guard = StandinGuard(NAME_STANDINS.with(|n| std::mem::replace(&mut *n.borrow_mut(), standins)));
        let mut pattern_matches = pattern_matches;
        let mut has_match = !pattern_matches.is_empty();

        // Fixed formulae / frozen subjunctives. Non-compositional set phrases no
        // POS pattern can license: "God bless them" pairs a singular noun with a
        // PLURAL (subjunctive) verb, which the agreement walk correctly rejects
        // for ordinary sentences, and "long time no see" has no predicate at
        // all. Idioms are memorized forms, so match them lexically — an exact
        // set, plus subjunctive openers that may take an object noun phrase
        // ("God bless the child", "long live the king").
        if !has_match {
            const FORMULAE: &[&str] = &[
                "long time no see", "come to think of it", "heaven forbid",
                "god forbid", "be that as it may", "so far so good",
                "far be it from me", "suffice it to say", "perish the thought",
            ];
            const SUBJUNCTIVE_OPENERS: &[&str] = &[
                "god bless", "god save", "god help", "heaven help", "long live",
            ];
            let lower: Vec<String> = words.iter().map(|w| w.to_lowercase()).collect();
            let norm = lower.join(" ");
            let formula_hit = FORMULAE.contains(&norm.as_str())
                || SUBJUNCTIVE_OPENERS.iter().any(|p| {
                    let plen = p.split_whitespace().count();
                    // word-boundary prefix match, so "god blesses…" stays out
                    lower.len() >= plen
                        && lower[..plen].join(" ") == *p
                        && (lower.len() == plen || Self::is_np_tail(&tagged[plen..]))
                });
            if formula_hit {
                pattern_matches.push("fixed_formula".to_string());
                has_match = true;
            }
        }

        // Optative "may"-inversion ("May you live long.", "May the best team
        // win.", "May she rest in peace."): a blessing/wish fronts the modal
        // over the subject. Un-invert — move "may" back after the subject noun
        // phrase — and accept if some reordering is a valid clause ("you may
        // live long", "the best team may win"). Accept-only and self-guarding:
        // a non-optative "may"-initial string has no split whose reordering
        // validates. Skipped for questions ("May I help you?" keeps its
        // question route).
        if !has_match && !is_question && words.len() >= 3
            && words[0].eq_ignore_ascii_case("may")
        {
            for k in 2..words.len() {
                let mut probe: Vec<String> = words[1..k].to_vec();
                probe.push("may".to_string());
                probe.extend_from_slice(&words[k..]);
                if self.clause_is_valid(&probe) {
                    pattern_matches.push("optative_may".to_string());
                    has_match = true;
                    break;
                }
            }
            // Second prong: drop "may" and check the remainder directly ("may
            // you live long" → "you live long"), for shapes where re-inserting
            // the modal lands on a mis-tagged frame. Gated to base-form
            // remainders — a subjunctive wish is never past tense, so "may the
            // dog barked" stays rejected.
            if !has_match
                && !tagged[1..].iter().any(|t| matches!(t, WordType::VerbPast))
                && self.clause_is_valid(&words[1..])
            {
                pattern_matches.push("optative_may".to_string());
                has_match = true;
            }
        }

        // Coordination fallback: a sentence joined by "and"/"but"/"or" is valid
        // when each coordinated clause is itself a valid sentence
        // ("The dog runs and the cat sleeps."). Only applied when no single
        // pattern matched, so it can only accept, never reject.
        if !has_match && !is_question && !has_unknowns {
            if let Some(clauses) = Self::split_coordination(&words) {
                if clauses.iter().all(|c| self.clause_is_valid(c)) {
                    pattern_matches.push("coordinated_clauses".to_string());
                    has_match = true;
                }
            }
        }

        // A wh-word with ELSE: who else came, what else did he say. `else`
        // adds an exclusion, not a constituent, so the question is grammatical
        // exactly when it is without the word — judged by the question
        // patterns, whose agreement walk still applies to the rest. Accept-only.
        if !has_match && is_question && !has_unknowns && words.len() >= 3
            && tagged.first() == Some(&WordType::QuestionWord) && words[1] == "else"
        {
            let tail: Vec<String> = std::iter::once(words[0].clone()).chain(words[2..].iter().cloned()).collect();
            if !self.lexicon.match_question_pattern(&tail).is_empty() {
                pattern_matches.push("wh_else".to_string());
                has_match = true;
            }
        }

        // Sentence-initial coordinating conjunction ("But it is what it is.",
        // "And then we left.", "So we waited."). The conjunction links the
        // sentence to prior discourse; the remainder must stand alone as a valid
        // clause. Only applied when nothing else matched, so it can only accept.
        if !has_match && !has_unknowns && words.len() >= 2 {
            if matches!(words[0].as_str(), "and" | "but" | "or" | "so" | "yet") {
                let tail = &words[1..];
                if self.clause_is_valid(tail)
                    || !self.lexicon.match_question_pattern(tail).is_empty()
                {
                    pattern_matches.push("leading_conjunction".to_string());
                    has_match = true;
                }
            }
        }

        // Trailing adverbial subordination ("There is no need, because that is
        // what it is.", "I left when it rained."). A main clause followed by a
        // subordinator + clause. We split at the first subordinator after the
        // first word; both the head (main clause) and the tail (subordinate
        // clause body) must stand alone as valid clauses. Only applied when
        // nothing else matched, so it can only accept.
        if !has_match && !is_question && !has_unknowns && words.len() >= 4 {
            if let Some((head, tail)) = Self::split_trailing_subordination(&words) {
                if self.clause_is_valid(head) && self.clause_is_valid(tail) {
                    pattern_matches.push("trailing_subordination".to_string());
                    has_match = true;
                }
            }
        }

        // Embedded question ("The text does not say where the koala lives.",
        // "I wonder whether it matters."): a head ending in a question-taking
        // verb, then where/when/why/how/whether/if and a complete clause. Both
        // must stand alone. Accept-only.
        if !has_match && !is_question && !has_unknowns && words.len() >= 4 {
            if let Some((head, tail)) = Self::split_embedded_question(&words) {
                if self.clause_is_valid(head) && self.clause_is_valid(tail) {
                    pattern_matches.push("trailing_embedded_question".to_string());
                    has_match = true;
                }
            }
        }

        // An embedded wh-clause with a gap ("You told me what happened.",
        // "You haven't told me what your sister is called."): the head stands
        // alone, and the body is a clause once "something" fills the gap, as
        // its subject ("something happened") or at its end ("your sister is
        // called something"). Found in a conversation with Aeterna,
        // 2026-12-28. Accept-only.
        if !has_match && !is_question && !has_unknowns && words.len() >= 4 {
            if let Some((head, tail)) = Self::split_embedded_wh_gap(&words) {
                if self.clause_is_valid(head) {
                    let filler = "something".to_string();
                    let as_subject: Vec<String> = std::iter::once(filler.clone()).chain(tail.iter().cloned()).collect();
                    let at_end: Vec<String> = tail.iter().cloned().chain(std::iter::once(filler)).collect();
                    // The wh-word is the subject only when a verb follows it:
                    // "what happened", not "what the cats eats" (which
                    // "something the cats eats" would let through).
                    let verb_next = matches!(tagged.get(head.len() + 1),
                        Some(WordType::VerbPast | WordType::VerbSg | WordType::VerbBe | WordType::Auxiliary));
                    if (verb_next && self.clause_is_valid(&as_subject)) || self.clause_is_valid(&at_end) {
                        pattern_matches.push("embedded_wh_gap".to_string());
                        has_match = true;
                    }
                }
            }
        }

        // Bare compound predicate ("Its habitat is eucalyptus forest."): a
        // noun modifier right after the copula, with no determiner. Judged
        // without the modifier ("Its habitat is forest."). Gated on the WORD:
        // the modifier must have no verb reading, or a verb gloss rides it
        // ("Booze is drink alcohol heavily."). Accept-only. Not a pattern
        // slot: an optional noun before the head is filled greedily and
        // starved the head ("Astonishment is great surprise." stopped matching).
        if !has_match && !is_question && !has_unknowns && words.len() >= 4 {
            let verbal = |w: &str| {
                self.lexicon.get_types(&w.to_lowercase()).is_some_and(|ts| {
                    ts.iter().any(|t| matches!(t, WordType::VerbSg | WordType::VerbPl | WordType::VerbBase
                        | WordType::VerbPast | WordType::VerbIng))
                })
            };
            if let Some(k) = tagged.iter().position(|t| *t == WordType::VerbBe) {
                if k + 2 < words.len()
                    && tagged[k + 1] == WordType::NounSg
                    && matches!(tagged[k + 2], WordType::NounSg | WordType::NounPl)
                    && !verbal(&words[k + 1])
                {
                    let reduced: Vec<String> =
                        words.iter().enumerate().filter(|(i, _)| *i != k + 1).map(|(_, w)| w.clone()).collect();
                    if self.clause_is_valid(&reduced) {
                        pattern_matches.push("bare_compound_predicate".to_string());
                        has_match = true;
                    }
                }
            }
        }

        // Fronted adverbial subordinate clause ("When the war ended, the soldiers
        // returned home."). These open with when/while/as/though/... which also
        // open questions, so `is_question` is true and the question path above
        // found nothing — but a declarative fronted clause carries no "?". Gate
        // on the absence of a question mark (not on !is_question) so the
        // statement reading gets its chance; clause_is_valid does the leading-
        // subordination split. Accept-only.
        if !has_match && !has_unknowns && !has_question_mark && words.len() >= 4 {
            let fronted = Self::SUBORDINATORS.contains(&words[0].as_str())
                || words[0] == "after";
            if fronted && self.clause_is_valid(&words) {
                pattern_matches.push("fronted_subordination".to_string());
                has_match = true;
            }
        }

        // Trailing prepositional-adjunct fallback: a plain (non-coordinated,
        // non-subordinated) clause carrying one or more trailing PPs that no flat
        // pattern spans ("He died in Boston in 1830."). clause_is_valid peels the
        // adjuncts and re-checks the head. Only applied when nothing matched, so
        // it can only accept.
        if !has_match && !is_question && !has_unknowns && words.len() >= 4 {
            if self.clause_is_valid(&words) {
                pattern_matches.push("trailing_adjunct".to_string());
                has_match = true;
            }
        }

        // A TAG question: a statement + "isn't it?" / "don't you?" / "did
        // they?". Every one rejected — "You like tea, don't you?" expands to
        // [you, like, tea, do, not, you], which no frame spans, and the
        // positive "They left, did they?" no better. Peel the tag (operator,
        // optional "not", subject pronoun — agreeing with each other) and
        // accept when the head validates as a STATEMENT. Accept-only; the head
        // is judged by the whole validator, so its own errors still reject.
        if !has_match && is_question && !has_unknowns && words.len() >= 4 {
            if let Some(cut) = Self::tag_question_start(&words) {
                let head = Self::recapitalize(&words[..cut].to_vec());
                if self.is_valid(&format!("{head}.")) {
                    pattern_matches.push("tag_question".to_string());
                    has_match = true;
                }
            }
        }

        // The QUESTION twin of the fallback above, which is gated to statements
        // because `clause_is_valid` knows only statement patterns. "Did he give
        // it to her?", "Did you see it in the park?", "Did he put it there?"
        // and "Did he put the cup down?" all rejected while their heads ("Did
        // he give it?") validated: no question frame carries a trailing
        // adjunct. Peel up to three — a PP, an adverb, or a particle — and
        // accept when what is left matches a QUESTION pattern. Accept-only, and
        // every question check below still judges the WHOLE sentence, so "Did
        // he walked to the store?" is rejected exactly as "Did he walked?" is.
        // Three words is enough: "What happens next?" peels to "What happens".
        if !has_match && is_question && !has_unknowns && words.len() >= 3 {
            let mut end = words.len();
            for _ in 0..3 {
                match Self::trailing_adjunct_start(&words[..end], &tagged[..end]) {
                    Some(start) if start >= 2 => end = start,
                    _ => break,
                }
                if !self.lexicon.match_question_pattern(&words[..end]).is_empty() {
                    pattern_matches.push("question_trailing_adjunct".to_string());
                    has_match = true;
                    break;
                }
            }
        }

        // The QUESTION twin of trailing subordination: "What did Ana do after
        // she added the eggs?", "What did Tom do before he ate breakfast?".
        // The head is a question ("What did Ana do"), the tail an ordinary
        // clause; both must stand alone. Split at a subordinator past the
        // question's opening two words, so the wh-word or operator is never
        // taken for one. Accept-only, and the whole-sentence question checks
        // below still run.
        if !has_match && is_question && !has_unknowns && words.len() >= 5 {
            if let Some(split) = (2..words.len() - 2).find(|&k| Self::SUBORDINATORS.contains(&words[k].as_str())) {
                let (head, tail) = (&words[..split], &words[split + 1..]);
                if !self.lexicon.match_question_pattern(head).is_empty() && self.clause_is_valid(tail) {
                    pattern_matches.push("question_trailing_subordination".to_string());
                    has_match = true;
                }
            }
        }

        // Noun-phrase / title fragment. Section headings and captions are
        // verbless noun phrases ("Abolitionist Fame and Flight to England",
        // "Writing Incidents in the Life of a Slave Girl", "Freedom and Twelve
        // Years a Slave"). Accept when the sentence has no finite or base verb,
        // every token is a noun-phrase constituent (determiner, adjective, noun,
        // proper noun, number, ordinal, object pronoun, participle), it contains a
        // head noun, AND it contains a conjunction or preposition — the connector
        // requirement keeps a bare juxtaposition of two NPs ("the cat the dog",
        // a run-on) from being mistaken for a coordinated/PP-modified phrase.
        if !has_match && !is_question && !has_unknowns && words.len() >= 4 {
            use WordType::*;
            let np_only = tagged.iter().all(|t| matches!(t,
                Determiner | Adjective | NounSg | NounPl | ProperNoun | Number
                | Ordinal | Conjunction | Preposition | PronounObj
                | VerbIng | VerbPast));
            let has_head = tagged.iter().any(|t|
                matches!(t, NounSg | NounPl | ProperNoun));
            let has_connector = tagged.iter().any(|t|
                matches!(t, Conjunction | Preposition));
            // A real noun-phrase fragment/caption ends in a HEAD ("…Years a
            // Slave", "…Flight to England"), never a dangling determiner,
            // adjective, or coordinator. Requiring a nominal final token rejects
            // a finite clause with a stranded tail that only looks NP-shaped
            // because its past-tense verb tags VerbPast ("the dog barked but the",
            // "…transformed a phone or the").
            let ends_in_head = matches!(tagged.last(),
                Some(NounSg | NounPl | ProperNoun | PronounObj | Number | Ordinal));
            // A heading never OPENS on an object pronoun, and an object pronoun
            // directly before a past form is a clause with the wrong case on its
            // subject: "Me and him went to the park" was accepted as a "title"
            // because `went` tags VerbPast, which captions use for participles.
            let pronoun_clause = matches!(tagged.first(), Some(PronounObj))
                || tagged.windows(2).any(|w| w[0] == PronounObj && w[1] == VerbPast);
            if np_only && has_head && has_connector && ends_in_head && !pronoun_clause {
                pattern_matches.push("np_fragment".to_string());
                has_match = true;
            }
        }

        // Semicolon-joined independent clauses ("Forgiveness is not an occasional
        // act; it is a permanent attitude", "He was convicted; decades later he was
        // exonerated"). A semicolon separates full clauses, so split on it and
        // accept when every part is itself valid (each part may in turn use the
        // comma-structure path). Accept-only.
        if !has_match && !is_question && !has_unknowns && sentence.contains(';') {
            let parts: Vec<&str> = sentence.split(';').collect();
            if parts.len() >= 2 {
                let all_ok = parts.iter().all(|p| {
                    let pw = expand_contractions(split_words(&downcase_atom(p)));
                    if pw.len() < 2 { return false; }
                    self.clause_is_valid(&pw) || (p.contains(',') && {
                        let segs: Vec<Vec<String>> = p.split(',')
                            .map(|s| expand_contractions(split_words(&downcase_atom(s))))
                            .filter(|s| !s.is_empty())
                            .collect();
                        self.comma_structure_valid(&segs)
                    })
                });
                if all_ok {
                    pattern_matches.push("semicolon_clauses".to_string());
                    has_match = true;
                }
            }
        }

        // Set when a leading vocative is positively identified but the clause it
        // addresses does NOT validate. Such a sentence is exactly as good as its
        // tail, so this forces the reject instead of letting a looser fallback
        // pick it up — "Girl, you is my angel." was being waved through by the
        // trailing-adjunct path once the vocative rule made `girl` a noun.
        let mut vocative_bad_clause = false;

        // Leading VOCATIVE. A direct address is not a constituent of the clause
        // it prefixes — "Girl, you are my angel." is "you are my angel." spoken
        // to someone — so strip it and judge what remains. The resolver's VOC
        // rule already stops the vocative being read as an imperative verb; this
        // is the other half, because no POS pattern licenses address + clause.
        //
        // Deliberately NOT gated on `!is_question`, unlike the comma-structure
        // path below: "Son, what does it take?" is exactly this shape. Gated
        // instead on the first segment being a SHORT nominal — a vocative is a
        // name or a bare address noun ("Girl", "Doctor", "My friend"), never a
        // predication — so this cannot swallow a real clause. Accept-only.
        // Runs even when something has already matched, because the reject
        // direction has to OVERRIDE a looser fallback: the trailing-adjunct path
        // accepted "Girl, you is my angel." once the vocative rule made `girl` a
        // noun. The accept direction stays gated on `!has_match`.
        if !has_unknowns && sentence.contains(',') {
            if let Some((head, tail)) = sentence.split_once(',') {
                let head_words = expand_contractions(split_words(&downcase_atom(head)));
                let tail_words = expand_contractions(split_words(&downcase_atom(tail)));
                if !head_words.is_empty()
                    && head_words.len() <= 3
                    && tail_words.len() >= 2
                {
                    // Use the tags resolved for the WHOLE sentence, not a fresh
                    // resolve of the head alone: in isolation "girl" has no
                    // comma to key on and reverts to the verb reading it carries
                    // in verbs/sublexicon.rs, which is the very thing the VOC
                    // rule exists to correct.
                    let htags: &[WordType] = tagged
                        .get(..head_words.len())
                        .unwrap_or(&[]);
                    let nominal_only = !htags.is_empty() && htags.iter().all(|t| {
                        matches!(
                            t,
                            WordType::NounSg
                                | WordType::NounPl
                                | WordType::ProperNoun
                                | WordType::Determiner
                                | WordType::Adjective
                        )
                    });
                    let has_head_noun = htags.iter().any(|t| {
                        matches!(t, WordType::NounSg | WordType::NounPl | WordType::ProperNoun)
                    });
                    if nominal_only && has_head_noun {
                        // Judge the remainder with the FULL validator, not just
                        // the matchers. Pattern matching alone skips the
                        // agreement stage, and with the vocative still in the
                        // token list that stage pairs "girl" with "is" and is
                        // satisfied — so "Girl, you is my angel." validated
                        // while "You is my angel." did not. Re-validating the
                        // tail alone puts the real subject next to its verb.
                        //
                        // Re-entrant, but safely: this path is gated on nothing
                        // having matched AND a short nominal head, recursion
                        // strips one comma per level, and the nested call's
                        // hint guard RESTORES this sentence's masks when it
                        // returns, so everything after it still sees them.
                        let ok = self.is_valid(tail.trim());
                        if ok {
                            if !has_match {
                                pattern_matches.push("vocative_address".to_string());
                                has_match = true;
                            }
                        } else {
                            // Force the reject only where the vocative reading is
                            // unmistakable: ONE comma, a one- or two-word address,
                            // and a tail that opens with its own subject pronoun.
                            // An appositive fails all three — "Emmett Till, a boy
                            // from Chicago, was murdered." has two commas and a
                            // tail starting with a determiner — so this cannot
                            // reject the corpus's apposition-heavy prose.
                            let one_comma = sentence.matches(',').count() == 1;
                            let tail_subject_pronoun = tagged
                                .get(head_words.len())
                                .is_some_and(|t| matches!(t, WordType::PronounSubj));
                            if one_comma && head_words.len() <= 2 && tail_subject_pronoun {
                                vocative_bad_clause = true;
                            }
                        }
                    }
                }
            }
        }

        // Trailing VOCATIVE: "What do you like about rowing, Ada?" / "Nice to
        // meet you, my friend." The mirror of the leading case, and narrower,
        // because a short phrase after the last comma is far more often an
        // apposition or a list item than an address. The address must be one
        // or two proper nouns, or "my" + a noun; the clause before it must
        // validate ON ITS OWN, with the sentence's terminal mark restored so a
        // question is still judged as one. Accept-only.
        if !has_match && !has_unknowns {
            if let Some((head, tail)) = sentence.rsplit_once(',') {
                let tail_words = expand_contractions(split_words(&downcase_atom(tail)));
                let n = tagged.len();
                let k = tail_words.len();
                let ttags = if (1..=2).contains(&k) && k < n { &tagged[n - k..] } else { &[][..] };
                let address = !ttags.is_empty()
                    && (ttags.iter().all(|t| *t == WordType::ProperNoun)
                        || (k == 2
                            && tail_words[0] == "my"
                            && matches!(ttags[1], WordType::NounSg | WordType::NounPl)));
                if address {
                    let mark = sentence.trim_end().chars().last().filter(|c| matches!(c, '?' | '!' | '.'));
                    let clause = format!("{}{}", head.trim(), mark.map(String::from).unwrap_or_default());
                    if split_words(&clause).len() >= 2 && self.is_valid(&clause) {
                        pattern_matches.push("vocative_trailing".to_string());
                        has_match = true;
                    }
                }
            }
        }

        // A sentence OPENED by an interjection or a discourse word and a comma
        // ("Oh, cool.", "Oh, how was it?", "Well, how was it?"): the opener
        // carries no clause, so the rest is judged as a sentence of its own,
        // in full, questions included (the comma route below skips them). Found
        // by Eternity's port of the plan machinery: "Oh, how was it?" failed
        // while "How was it?" passed. Accept-only: the rest must validate alone.
        // A dash does what the comma does ("No — a whale is a mammal.", found
        // in a conversation with Aeterna, 2026-12-28).
        if !has_match {
            let opener_cut = [",", "—", "–", "--"]
                .iter()
                .filter_map(|sep| sentence.find(sep).map(|at| (at, at + sep.len())))
                .min();
            if let Some((cut, after)) = opener_cut {
                let head = expand_contractions(split_words(&downcase_atom(&sentence[..cut])));
                let rest = sentence[after..].trim();
                let opener = head.len() == 1
                    && (self.lexicon.resolve_sentence(&head).first() == Some(&WordType::Interjection)
                        || matches!(head[0].as_str(),
                            "well" | "so" | "okay" | "ok" | "yes" | "yeah" | "no" | "now"
                            | "alright" | "anyway" | "hmm"));
                if opener && !rest.is_empty() && matches!(self.validate(rest).result, ValidationResult::Valid) {
                    pattern_matches.push("interjection_lead".to_string());
                    has_match = true;
                }
            }
        }

        // A clause after sure/glad/afraid... with its "that" left out ("I'm
        // sure you'll have a great time." failed; "...sure THAT you'll..."
        // passed). Put the complementizer back, in the original text so names
        // keep their capitals, and judge that sentence. Accept-only.
        if !has_match {
            const TAKES_CLAUSE: &[&str] = &[
                "sure", "glad", "afraid", "certain", "happy", "sorry", "aware",
                "convinced", "confident", "positive", "worried", "surprised", "proud",
            ];
            let k = (1..words.len().saturating_sub(2)).find(|&k| {
                TAKES_CLAUSE.contains(&words[k].as_str())
                    && tagged[k] == WordType::Adjective
                    && matches!(tagged[k + 1], WordType::PronounSubj | WordType::PronounSg3)
                    && tagged[..k].contains(&WordType::VerbBe)
            });
            if let Some(k) = k {
                let needle = format!(" {} ", words[k]);
                if let Some(at) = sentence.to_lowercase().find(&needle) {
                    let cut = at + needle.len();
                    if sentence.is_char_boundary(cut) {
                        let with_that = format!("{}that {}", &sentence[..cut], &sentence[cut..]);
                        if matches!(self.validate(&with_that).result, ValidationResult::Valid) {
                            pattern_matches.push("zero_that".to_string());
                            has_match = true;
                        }
                    }
                }
            }
        }

        // Comma-delimited structure. The tokenizer strips commas, fusing
        // appositives, interrupting parentheticals, trailing relatives and serial
        // lists into one unparseable run. Re-split the RAW sentence on commas and
        // accept when some subset of the segments concatenates into a valid clause
        // while every DROPPED segment is an adjunct phrase. Covers "…led, years
        // later, to…" (drop the parenthetical), "…Washington, where she met
        // Lincoln" (drop the trailing relative), "Macon, Georgia" and "X, a
        // powerful protest…" (appositive), and "promoted abolition, emigration,
        // …, and X" (serial list). Accept-only, gated like the other fallbacks.
        if !has_match && !is_question && !has_unknowns && sentence.contains(',') {
            let segments: Vec<Vec<String>> = sentence
                .split(',')
                .map(|seg| expand_contractions(split_words(&downcase_atom(seg))))
                .filter(|s| !s.is_empty())
                .collect();
            if self.comma_structure_valid(&segments) {
                pattern_matches.push("comma_structure".to_string());
                has_match = true;
            }
        }

        // Embedded quotation. A quoted title/aside/complement is fused inline once
        // the tokenizer drops the quote marks ("…speeches, \"What to the Slave Is
        // the Fourth of July?,\" indicting…"). Replace each balanced quoted span
        // with a single placeholder noun ("thing") — so a quoted aside becomes a
        // droppable appositive and a quoted complement keeps its slot filled — then
        // validate the normalized sentence (whole-clause, and the comma-structure
        // path). Gated like the other fallbacks; only the rewritten sentence is
        // judged, so it can only accept. Done ONCE at top level (not in the
        // recursive descent) so it adds no search blow-up.
        if !has_match && !is_question {
            if let Some(norm) = Self::quote_normalized(sentence) {
                let nwords = expand_contractions(split_words(&downcase_atom(&norm)));
                if nwords.len() >= 3 {
                    let ntags = self.lexicon.resolve_sentence(&nwords);
                    let n_unknown = ntags.iter().any(|t| *t == WordType::Unknown);
                    if !n_unknown {
                        let ok = self.clause_is_valid(&nwords) || (norm.contains(',') && {
                            let segs: Vec<Vec<String>> = norm.split(',')
                                .map(|s| expand_contractions(split_words(&downcase_atom(s))))
                                .filter(|s| !s.is_empty())
                                .collect();
                            self.comma_structure_valid(&segs)
                        });
                        if ok {
                            pattern_matches.push("quotation".to_string());
                            has_match = true;
                        }
                    }
                }
            }
        }

        // Check article correctness
        let article_errors = Self::check_article_errors(&words);

        // Detect an intransitive verb used with a direct object. Only when the
        // sentence already matched a pattern and is not a question, so this can
        // only reject an otherwise-valid sentence (e.g. "A man smiles a cat").
        let intransitive_issue = if has_match && !is_question && !has_unknowns {
            Self::check_intransitive_object(&words, &tagged)
        } else {
            None
        };

        // Detect existential number disagreement ("There is many people"). Same
        // guard as above so it can only reject an otherwise-valid sentence.
        let existential_issue = if has_match && !is_question && !has_unknowns {
            Self::check_existential_agreement(&words, &tagged)
        } else {
            None
        };

        // Detect a modal followed by a finite verb ("could were ready") and a
        // subject pronoun used as an object ("chased they"). Same accept-only-
        // never guard as the checks above.
        let modal_issue = if has_match && !is_question && !has_unknowns {
            Self::check_modal_agreement(&words, &tagged)
        } else {
            None
        };
        let infinitive_issue = self.check_infinitive(&words, &tagged);
        let frame_issue = if has_match && !is_question && !has_unknowns {
            Self::check_function_word_frames(&words, &tagged)
        } else {
            None
        };
        let pronoun_issue = if has_match && !is_question && !has_unknowns {
            Self::check_pronoun_case(&words, &tagged)
        } else {
            None
        };
        let be_agreement_issue = if has_match && !has_unknowns {
            if is_question {
                // Two copular cases in questions; everything else about
                // questions is still out of scope for agreement here. The
                // second covers an EMBEDDED clause inside a question, where the
                // subject precedes its copula — see the comment on the check.
                Self::check_wh_copula_agreement(&words, &tagged)
                    .or_else(|| Self::check_inverted_copula_agreement(&words, &tagged))
                    .or_else(|| self.check_lexical_operator(&words, &tagged))
                    .or_else(|| Self::check_whom_subject(&words, &tagged))
                    .or_else(|| self.check_do_operator_past(&words, &tagged))
                    .or_else(|| self.check_perfect_operator_bare(&words, &tagged))
                    .or_else(|| Self::check_final_subordinator_pronoun(&words, &tagged))
                    .or_else(|| Self::check_embedded_copula_agreement(&words, &tagged))
            } else {
                Self::check_be_agreement(&words, &tagged)
            }
        } else {
            None
        };
        let prep_case_issue = if has_match && !is_question && !has_unknowns {
            Self::check_preposition_object_case(&words, &tagged)
        } else {
            None
        };
        let serial_verb_issue = if has_match && !is_question && !has_unknowns {
            Self::check_serial_finite_verbs(&words, &tagged)
                .or_else(|| Self::check_embedded_wh_subject_agreement(&words, &tagged))
        } else {
            None
        };
        let do_have_issue = if has_match && !is_question && !has_unknowns {
            Self::check_do_have_agreement(&words, &tagged)
                .or_else(|| Self::check_np_have_agreement(&words, &tagged))
                .or_else(|| self.check_declarative_perfect_bare(&words, &tagged))
        } else {
            None
        };
        let demonstrative_issue = if has_match && !is_question && !has_unknowns {
            Self::check_demonstrative_agreement(&words, &tagged)
        } else {
            None
        };
        let double_article_issue = if has_match && !is_question && !has_unknowns {
            Self::check_double_article(&words, &tagged)
        } else {
            None
        };
        let double_comparative_issue = if has_match && !is_question && !has_unknowns {
            Self::check_double_comparative(&words, &tagged)
        } else {
            None
        };
        let det_noun_number_issue = if has_match && !is_question && !has_unknowns {
            Self::check_det_noun_number(&words, &tagged)
        } else {
            None
        };
        let manner_adverb_issue = if has_match && !is_question && !has_unknowns {
            Self::check_manner_adverb_predicate(&words, &tagged)
        } else {
            None
        };
        let do_support_issue = if has_match && !has_unknowns {
            Self::check_do_support_main_verb(&words, &tagged)
        } else {
            None
        };
        let the_the_issue = if has_match && !is_question && !has_unknowns {
            self.check_the_the_correlative(&words, &tagged)
        } else {
            None
        };
        let stative_issue = if has_match && !has_unknowns {
            Self::check_stative_progressive(&words, &tagged)
        } else {
            None
        };
        let coord_agreement_issue = if has_match && !is_question && !has_unknowns {
            Self::check_coordinated_verb_agreement(&words, &tagged)
        } else {
            None
        };
        let perfect_participle_issue = if has_match && !is_question && !has_unknowns {
            Self::check_perfect_participle(&words, &tagged)
        } else {
            None
        };
        let bare_participle_issue = if has_match && !is_question && !has_unknowns {
            Self::check_bare_participle_past(&words, &tagged)
                .or_else(|| self.check_participle_without_auxiliary(&words, &tagged))
        } else {
            None
        };
        // Runs on a NON-match too: there it cannot change the verdict (the
        // sentence is already rejected), only say why — "Me and him went to
        // the park" matches no pattern once the fragment route stops taking it.
        let object_pronoun_subject_issue = if !is_question && !has_unknowns {
            Self::check_object_pronoun_subject(&words, &tagged)
                .or_else(|| Self::check_modal_of(&words, &tagged))
                .or_else(|| Self::check_their_theyre(&words, &tagged))
        } else {
            None
        };
        let pronoun_verb_issue = if has_match && !is_question && !has_unknowns {
            Self::check_pronoun_verb_agreement(&words, &tagged)
        } else {
            None
        };
        let relative_agreement_issue = if has_match && !is_question && !has_unknowns {
            Self::check_relative_agreement(&words, &tagged)
        } else {
            None
        };
        let partitive_issue = if has_match && !is_question && !has_unknowns {
            Self::check_partitive_agreement(&words, &tagged)
                .or_else(|| Self::check_imperative_subject_pronoun_object(&words, &tagged))
        } else {
            None
        };
        // Runs WITH unknowns on purpose: the non-word plural IS the unknown.
        let uncountable_issue = self.check_uncountable_plural(&words, &tagged);

        // Collect grammar issues
        let mut grammar_issues = Vec::new();
        for err in &article_errors {
            grammar_issues.push(err.clone());
        }
        if let Some((issue, suggestion)) = &intransitive_issue {
            grammar_issues.push(issue.clone());
            if let Some(s) = suggestion {
                grammar_issues.push(format!("Did you mean: \"{}\"?", s));
            }
        }
        if let Some((issue, suggestion)) = &existential_issue {
            grammar_issues.push(issue.clone());
            if let Some(s) = suggestion {
                grammar_issues.push(format!("Did you mean: \"{}\"?", s));
            }
        }
        for opt in [
            &modal_issue,
            &infinitive_issue,
            &frame_issue,
            &pronoun_issue,
            &be_agreement_issue,
            &prep_case_issue,
            &serial_verb_issue,
            &do_have_issue,
            &demonstrative_issue,
            &double_article_issue,
            &double_comparative_issue,
            &det_noun_number_issue,
            &manner_adverb_issue,
            &do_support_issue,
            &the_the_issue,
            &stative_issue,
            &coord_agreement_issue,
            &perfect_participle_issue,
            &bare_participle_issue,
            &object_pronoun_subject_issue,
            &pronoun_verb_issue,
            &relative_agreement_issue,
            &partitive_issue,
            &uncountable_issue,
        ] {
            if let Some((issue, suggestion)) = opt {
                grammar_issues.push(issue.clone());
                if let Some(s) = suggestion {
                    grammar_issues.push(format!("Did you mean: \"{}\"?", s));
                }
            }
        }

        // Determine the grammar verdict first. The semantic "sense" stage is
        // gated behind it: only a grammatically valid sentence is worth judging
        // for meaning, and semantic findings never bleed into grammar_issues.
        let grammar_result = if infinitive_issue.is_some() {
            ValidationResult::Error
        } else if uncountable_issue.is_some() {
            // An uncountable noun's -s plural is a known ERROR, not an
            // unfamiliar word: say so rather than "I don't know the word".
            ValidationResult::Error
        } else if !has_unknowns && has_match {
            if vocative_bad_clause
                || !article_errors.is_empty()
                || intransitive_issue.is_some()
                || existential_issue.is_some()
                || modal_issue.is_some()
                || frame_issue.is_some()
                || pronoun_issue.is_some()
                || be_agreement_issue.is_some()
                || prep_case_issue.is_some()
                || serial_verb_issue.is_some()
                || do_have_issue.is_some()
                || demonstrative_issue.is_some()
                || double_article_issue.is_some()
                || double_comparative_issue.is_some()
                || det_noun_number_issue.is_some()
                || manner_adverb_issue.is_some()
                || do_support_issue.is_some()
                || the_the_issue.is_some()
                || stative_issue.is_some()
                || coord_agreement_issue.is_some()
                || perfect_participle_issue.is_some()
                || bare_participle_issue.is_some()
                || object_pronoun_subject_issue.is_some()
                || pronoun_verb_issue.is_some()
                || relative_agreement_issue.is_some()
                || partitive_issue.is_some()
            {
                ValidationResult::Error
            } else {
                ValidationResult::Valid
            }
        } else if has_unknowns {
            ValidationResult::Warning
        } else {
            ValidationResult::Error
        };

        // A reject with no reason: say so when it is a subject that does not
        // agree with its verb ("The cats is sleeping."). The agreement checks
        // above run only when a pattern matched, and a disagreeing sentence
        // usually matches none — so the commonest learner error was refused
        // in silence. EXPLAIN-ONLY: it runs after the verdict, so it cannot
        // create a reject, and it speaks only if its correction validates.
        if grammar_result == ValidationResult::Error
            && grammar_issues.is_empty()
            && !is_question
            && !has_unknowns
        {
            if let Some((issue, fixed)) = self.explain_subject_agreement(&words, &tagged) {
                // Capitals as typed: "Tom and Ann were here", not "ann".
                // Mid-sentence only: the first word's capital is the sentence's.
                let typed: Vec<&str> = sentence.split_whitespace().skip(1).map(|w| w.trim_matches(|c: char| !c.is_alphanumeric())).collect();
                let recase = |t: &str| -> String {
                    t.split(' ')
                        .map(|piece| {
                            let w = piece.trim_matches(|c: char| !c.is_alphanumeric());
                            typed
                                .iter()
                                .find(|x| !w.is_empty() && x.eq_ignore_ascii_case(w) && **x != w && x.chars().next().is_some_and(char::is_uppercase))
                                .map_or(piece.to_string(), |x| piece.replacen(w, x, 1))
                        })
                        .collect::<Vec<_>>()
                        .join(" ")
                };
                let (issue, fixed) = (recase(&issue), recase(&fixed));
                if self.is_valid(&fixed) {
                    grammar_issues.push(issue);
                    grammar_issues.push(format!("Did you mean: \"{fixed}\"?"));
                }
            }
        }

        // A suggestion is built from the EXPANDED words, so "She don't like
        // coffee" was answered "She does not like coffee". Where the user
        // wrote a contraction, give it back contracted.
        if sentence.contains("n't") || sentence.contains("n’t") {
            for issue in grammar_issues.iter_mut() {
                if issue.starts_with("Did you mean") {
                    *issue = Self::recontract(issue);
                }
            }
        }

        // Semantic analysis. Sentiment is always computed (it is informative
        // even for imperfect input); the tag-aware sense check runs only once
        // grammar validation has passed.
        let mut sense = None;
        let semantic = if let Some(ref analyzer) = self.semantic_analyzer {
            if grammar_result == ValidationResult::Valid {
                sense = analyzer.coherence_tagged(&words, &tagged);
            }
            Some(analyzer.analyze(sentence))
        } else {
            None
        };

        let complexity = self.calculate_complexity(&words, &tagged);

        ValidationDetails {
            result: grammar_result,
            words,
            tags: tagged,
            matched_patterns: pattern_matches,
            is_question,
            is_negative,
            is_exclamation,
            complexity,
            duration_ms: start.elapsed().as_millis(),
            semantic,
            sense,
            grammar_issues,
            budget_exhausted: CLAUSE_WORK.with(|w| w.get()) >= Self::CLAUSE_BUDGET,
        }
    }
    
    /// Detect number disagreement in an existential "there is/are ..." clause,
    /// e.g. "There is many people" (→ "are") or "There are one cat" (→ "is").
    ///
    /// Returns `(issue, suggestion)` when the copula's number contradicts the
    /// post-verbal noun phrase. Only the immediate NP head is inspected, and
    /// coordinated NPs ("there is a cat and a dog") are left alone, so this can
    /// only reject clear mismatches — never an arguable one.
    fn check_existential_agreement(words: &[String], tags: &[WordType]) -> Option<(String, Option<String>)> {
        use WordType::*;
        if words.len() < 3 || !words[0].eq_ignore_ascii_case("there") {
            return None;
        }
        let verb = words[1].to_lowercase();
        let verb_plural = match verb.as_str() {
            "is" | "was" => false,
            "are" | "were" => true,
            _ => return None, // "there will be", "there has been", etc. — out of scope
        };

        // Coordination makes the notional number ambiguous ("there is a cat and a
        // dog" vs "there are a cat and a dog" are both attested) — don't judge it.
        if words[2..].iter().any(|w| matches!(w.to_lowercase().as_str(), "and" | "or")) {
            return None;
        }

        // Walk to the first decisive number signal in the noun phrase head.
        let mut np_plural: Option<bool> = None;
        for k in 2..words.len() {
            let w = words[k].to_lowercase();
            if matches!(w.as_str(),
                "many" | "several" | "few" | "both" | "various" | "numerous"
                | "multiple" | "these" | "those") {
                np_plural = Some(true);
                break;
            }
            if matches!(w.as_str(),
                "a" | "an" | "one" | "each" | "every" | "another" | "this" | "that") {
                np_plural = Some(false);
                break;
            }
            if tags[k] == Number {
                np_plural = Some(w != "one");
                break;
            }
            match tags[k] {
                NounPl => { np_plural = Some(true); break; }
                NounSg => { np_plural = Some(false); break; }
                _ => {}
            }
        }

        let np_plural = np_plural?;
        if np_plural == verb_plural {
            return None;
        }

        let corrected = match verb.as_str() {
            "is" => "are",
            "are" => "is",
            "was" => "were",
            "were" => "was",
            _ => return None,
        };
        let mut fixed = words.to_vec();
        fixed[1] = corrected.to_string();
        Some((
            format!(
                "existential 'there {}' disagrees in number with the noun phrase — use 'there {}'",
                verb, corrected
            ),
            Some(Self::recapitalize(&fixed)),
        ))
    }

    /// Whether `words` trips a hard, context-free grammatical constraint — an
    /// intransitive verb taking a direct object, two finite verbs run together, or
    /// a preposition followed by a subject pronoun. Used to stop the recursive
    /// clause checker's flat-pattern base case from accepting a POS-shaped but
    /// ungrammatical string that a peel produced. Mirrors the reject checks
    /// `validate` runs at the top level, so the two agree on what is grammatical.
    fn violates_hard_constraint(&self, words: &[String]) -> bool {
        let tags = self.lexicon.resolve_sentence(words);
        Self::check_intransitive_object(words, &tags).is_some()
            || Self::check_serial_finite_verbs(words, &tags).is_some()
            || Self::check_preposition_object_case(words, &tags).is_some()
            || Self::check_det_noun_number(words, &tags).is_some()
            || Self::check_perfect_participle(words, &tags).is_some()
            || Self::check_bare_participle_past(words, &tags).is_some()
            || Self::check_manner_adverb_predicate(words, &tags).is_some()
            || Self::check_do_support_main_verb(words, &tags).is_some()
            || self.check_the_the_correlative(words, &tags).is_some()
            || Self::check_stative_progressive(words, &tags).is_some()
            || Self::check_coordinated_verb_agreement(words, &tags).is_some()
    }

    /// Detect a bare direct object placed after a strictly intransitive verb,
    /// e.g. "A man smiles a cat" (should be "A man smiles at the cat").
    ///
    /// Returns `(issue, suggestion)` when found: `issue` explains the problem and
    /// `suggestion` is the corrected sentence (when a preposition can repair it).
    /// Only inspects sentences that otherwise matched a pattern, so it can only
    /// reject — never accept.
    fn check_intransitive_object(words: &[String], tags: &[WordType]) -> Option<(String, Option<String>)> {
        use WordType::*;
        let is_lexical_verb = |t: &WordType| matches!(t, VerbSg | VerbPl | VerbBase | VerbPast);
        let starts_object = |t: &WordType| matches!(t, Determiner | Adjective | NounSg | NounPl | PronounObj);

        for i in 0..tags.len() {
            if !is_lexical_verb(&tags[i]) {
                continue;
            }
            // Outer Some => verb is intransitive; inner is the introducing prep.
            let prep_opt = match crate::lexicon::intransitive_prep(&words[i]) {
                Some(p) => p,
                None => continue,
            };

            // Look at the next content token, allowing one intervening adverb
            // ("smiles slyly a cat").
            let mut j = i + 1;
            if j < tags.len() && tags[j] == Adverb {
                j += 1;
            }
            if j >= tags.len() || !starts_object(&tags[j]) {
                continue; // no bare object follows (a preposition here is fine)
            }

            // "that" after one of these verbs opens a clause ("argued that
            // Millbrook would wither", "hope that prices fall") or is a
            // demonstrative with a fine object ("argue that point"); it is
            // never the start of a forbidden direct object. Flagging it gave
            // "Did you mean 'hope for that prices fall'".
            if words[j] == "that" {
                continue;
            }

            // A duration/measure phrase is acceptable even after an intransitive
            // verb ("wait a minute", "slept eight hours"), so don't flag those.
            if Self::object_head_is_temporal(words, tags, j) {
                continue;
            }

            // A COMMA immediately before the candidate means it is not this
            // verb's object at all — English does not separate a verb from its
            // direct object with a comma. `split_words` strips commas, so the
            // token run alone cannot tell these apart, and `comma_mask` is what
            // carries the boundary through. Two constructions rely on it:
            //
            //   "Wait, my friend!"                    a trailing VOCATIVE, an
            //                                         address rather than an
            //                                         object
            //   "Because the cat slept, the dog       a fronted SUBORDINATE
            //    barked."                             clause, where the comma
            //                                         starts the MAIN clause
            //
            // The comma-less forms are untouched and still reject: "Wait my
            // friend!" really is an intransitive verb reaching for an object,
            // and standard English requires the comma in the fronted case too.
            if j > 0 && crate::lexicon::comma_after(j - 1, words.len()) {
                continue;
            }

            // A bare locative goal noun functions adverbially ("go home",
            // "walked downtown") — only the determiner-less noun reads that way,
            // so "go the home" would still be flagged.
            if Self::bare_locative_at(words, tags, j) {
                continue;
            }

            let verb = &words[i];
            return Some(match prep_opt {
                Some(prep) => {
                    let mut fixed = words.to_vec();
                    fixed.insert(i + 1, prep.to_string());
                    let suggestion = Self::recapitalize(&fixed);
                    (
                        format!(
                            "'{}' is intransitive — it takes a preposition (e.g. '{} {}') before an object, not a direct object",
                            verb, verb, prep
                        ),
                        Some(suggestion),
                    )
                }
                None => (
                    format!("'{}' is intransitive — it cannot take a direct object", verb),
                    None,
                ),
            });
        }
        None
    }

    /// Detect a modal auxiliary followed by a finite verb instead of the required
    /// base form, e.g. "the system could were ready" / "they can are running"
    /// (should be "could be" / "can be"). Only the high-precision cases are
    /// flagged — a finite be-form (is/am/are/was/were) or a 3rd-person -s verb
    /// after the modal — because those are never valid after a modal. Bare past
    /// forms are deliberately excluded: many base forms coincide with a past form
    /// ("could read", "could cut", "could put"), so flagging them would misfire.
    ///
    /// Returns `(issue, suggestion)`; only inspects sentences that otherwise
    /// matched a pattern, so it can only reject — never accept.
    fn check_modal_agreement(words: &[String], tags: &[WordType]) -> Option<(String, Option<String>)> {
        use WordType::*;
        const MODALS: &[&str] = &[
            "will", "would", "shall", "should", "can", "could", "may", "might", "must",
        ];
        for i in 0..words.len() {
            if tags[i] != Auxiliary || !MODALS.contains(&words[i].to_lowercase().as_str()) {
                continue;
            }
            // The first verb after the modal, skipping adverbs and negators
            // ("could not be", "would never run").
            let mut j = i + 1;
            while j < tags.len()
                && (tags[j] == Adverb || matches!(words[j].to_lowercase().as_str(), "not" | "never"))
            {
                j += 1;
            }
            if j >= tags.len() {
                continue;
            }
            let w = words[j].to_lowercase();
            let finite_be = matches!(w.as_str(), "am" | "is" | "are" | "was" | "were");
            if !finite_be && tags[j] != VerbSg {
                continue;
            }
            let base = if finite_be { "be".to_string() } else { Self::base_of_3sg(&w) };
            let mut fixed = words.to_vec();
            fixed[j] = base;
            return Some((
                format!(
                    "a modal ('{}') must be followed by the base form of the verb, not '{}'",
                    words[i].to_lowercase(),
                    w
                ),
                Some(Self::recapitalize(&fixed)),
            ));
        }
        None
    }

    /// Best-effort base form of a 3rd-person-singular verb, for a readable
    /// suggestion ("eats" → "eat", "tries" → "try", "watches" → "watch").
    fn base_of_3sg(w: &str) -> String {
        if let Some(stem) = w.strip_suffix("ies") {
            return format!("{stem}y");
        }
        for suf in ["sses", "shes", "ches", "xes", "zes", "oes"] {
            if let Some(stem) = w.strip_suffix(suf) {
                // keep the consonant cluster, drop only the "es"
                return format!("{stem}{}", &suf[..suf.len() - 2]);
            }
        }
        w.strip_suffix('s').unwrap_or(w).to_string()
    }

    /// Require an infinitive-selecting verb. A stranded preposition in
    /// "the person Mia spoke to was kind" must not trigger this check.
    fn check_infinitive(&self, words: &[String], tags: &[WordType]) -> Option<(String, Option<String>)> {
        for (i, pair) in words.windows(2).enumerate() {
            if !pair[1].eq_ignore_ascii_case("to")
                || !matches!(
                    pair[0].to_ascii_lowercase().as_str(),
                    "want" | "wants" | "wanted" | "hope" | "hopes" | "hoped"
                        | "plan" | "plans" | "planned" | "try" | "tries" | "tried"
                        | "decide" | "decides" | "decided" | "need" | "needs" | "needed"
                        | "expect" | "expects" | "expected" | "promise" | "promises" | "promised"
                        | "refuse" | "refuses" | "refused" | "ought"
                )
            {
                continue;
            }
            let mut j = i + 2;
            while j < words.len()
                && (tags[j] == WordType::Adverb || words[j].eq_ignore_ascii_case("not"))
            {
                j += 1;
            }
            let verb = words.get(j)?.to_ascii_lowercase();
            let base = match verb.as_str() {
                "am" | "is" | "are" | "was" | "were" | "been" | "being" => "be".into(),
                "did" | "does" | "done" | "doing" => "do".into(),
                "has" | "had" | "having" => "have".into(),
                "going" => "go".into(),
                _ if crate::lexicon::is_simple_past_only(&verb)
                    || crate::lexicon::is_participle_only(&verb) =>
                {
                    // "saw" and "found" also have independent base-verb readings.
                    if self.lexicon.has_type(&verb, &WordType::VerbBase)
                        || crate::lexicon::base_equals_past(&verb)
                    {
                        continue;
                    }
                    let Some(base) = crate::lexicon::base_of_irregular(&verb) else {
                        continue;
                    };
                    base.to_owned()
                }
                _ if tags[j] == WordType::VerbSg => Self::base_of_3sg(&verb),
                _ => continue,
            };
            let mut fixed = words.to_vec();
            fixed[j] = base;
            return Some((
                format!("Use the base form after infinitive 'to' instead of '{verb}'."),
                Some(Self::recapitalize(&fixed)),
            ));
        }
        None
    }

    /// KB-driven function-word frame check: consult the function-word knowledge
    /// base (`crate::function_words`) for the syntactic frame a closed-class word
    /// licenses, and reject a violation the pattern layer let through.
    ///
    /// Enforced here: the modal frame, in both directions, driven entirely by the
    /// KB's per-word `frame` rather than a hardcoded modal list:
    /// * A *bare*-infinitive modal (can/could/will/would/shall/should/may/might/
    ///   must) combines with a base verb directly and never with the infinitive
    ///   marker "to" — "you can to swim" / "it must to work" are rejected.
    /// * A *to*-infinitive modal ("ought") requires that "to" — "he ought go" is
    ///   rejected with the "to" restored ("he ought to go").
    ///
    /// The two rules are the same fact seen from opposite sides, and only the KB's
    /// frame distinguishes "can" (bare) from "ought" (to). Reject-only, like the
    /// sibling checks: only runs on a sentence that already matched a pattern, so
    /// it can reject but never accept.
    fn check_function_word_frames(words: &[String], tags: &[WordType]) -> Option<(String, Option<String>)> {
        use WordType::*;
        use crate::function_words as fw;
        for i in 0..words.len() {
            if tags[i] != Auxiliary {
                continue;
            }
            let lw = words[i].to_lowercase();
            let frame = match fw::get(&lw) {
                Some(e) if e.category == fw::Category::Modal => e.frame,
                _ => continue,
            };
            // The first contentful token after the modal, skipping adverbs and
            // negators ("could not to", "ought never to", "would really run").
            let mut j = i + 1;
            while j < tags.len()
                && (tags[j] == Adverb
                    || matches!(words[j].to_lowercase().as_str(), "not" | "never"))
            {
                j += 1;
            }
            if j >= tags.len() {
                continue;
            }
            let next = words[j].to_lowercase();
            match frame {
                // Bare-infinitive modal directly before "to": drop the stray marker.
                fw::Frame::BareInfinitive if next == "to" => {
                    let mut fixed = words.to_vec();
                    fixed.remove(j);
                    return Some((
                        format!(
                            "a modal ('{}') is followed directly by a base verb, not by 'to'",
                            lw
                        ),
                        Some(Self::recapitalize(&fixed)),
                    ));
                }
                // To-infinitive modal ("ought") before a bare verb: restore "to".
                fw::Frame::ToInfinitive
                    if next != "to"
                        && matches!(tags[j], VerbPl | VerbSg | VerbBase | VerbPast | VerbBe) =>
                {
                    let mut fixed = words.to_vec();
                    fixed.insert(j, "to".to_string());
                    return Some((
                        format!(
                            "'{}' takes a to-infinitive: '{} to {}'",
                            lw, lw, next
                        ),
                        Some(Self::recapitalize(&fixed)),
                    ));
                }
                _ => {}
            }
        }
        None
    }

    /// Detect a subject-form pronoun used as a verb's object, e.g.
    /// "the dog chased they" / "she saw he" (should be "them" / "him"). Only
    /// flagged when the pronoun is the final word, so a subject pronoun that
    /// heads a complement clause ("I think they left", "she knows he is tall") is
    /// never touched, and the copular "it is I" (VerbBe, not a lexical verb) is
    /// likewise exempt.
    ///
    /// Returns `(issue, suggestion)`; reject-only, like the sibling checks.
    fn check_pronoun_case(words: &[String], tags: &[WordType]) -> Option<(String, Option<String>)> {
        use WordType::*;
        if words.len() < 2 {
            return None;
        }
        // The object may be followed by ONE adjunct — an adverb or a time
        // phrase ("I saw she yesterday.", "…she last night.") — which hid it
        // from a check that read only the final word.
        let n = words.len();
        let low = |i: usize| words[i].to_lowercase();
        let last = if n >= 4
            && matches!(low(n - 2).as_str(), "last" | "next" | "this" | "every")
            && matches!(tags[n - 1], NounSg)
        {
            n - 3
        } else if n >= 3 && tags[n - 1] == Adverb && !matches!(low(n - 1).as_str(), "not" | "too" | "either") {
            n - 2
        } else {
            n - 1
        };
        let prev = last - 1;
        // A transitive verb in any non-copular form takes an object — including a
        // present participle ("chasing they" -> them). VerbBe is excluded so the
        // prescriptive copular "it is I" / "this is he" stays valid.
        let lexical_verb = matches!(tags[prev], VerbSg | VerbPl | VerbBase | VerbPast | VerbIng);
        if !lexical_verb {
            return None;
        }
        // Tag question / inversion: a clause-final subject pronoun right after a
        // form of do/have is the inverted SUBJECT, not an object ("they like
        // them, do they?", "he can cook, can he?" — with the comma dropped by
        // the reader). Modals and be-forms already pass (they tag Auxiliary /
        // VerbBe, not lexical), so the gap is exactly the do/have forms, which
        // tag as ordinary verbs.
        if matches!(words[prev].to_lowercase().as_str(),
            "do" | "does" | "did" | "have" | "has" | "had")
        {
            return None;
        }
        // Require a subject earlier in the same clause, so this is genuinely SVO
        // with the pronoun in object position. A trailing subject pronoun after a
        // verb with no preceding subject is subject-auxiliary inversion ("So do
        // I", "Neither do they"), where the pronoun is correctly the subject.
        let mut has_clause_subject = false;
        for k in (0..prev).rev() {
            if tags[k] == Conjunction
                || matches!(words[k].to_lowercase().as_str(), "so" | "neither" | "nor")
            {
                break; // clause boundary — stop before the previous clause / inverter
            }
            if matches!(tags[k], NounSg | NounPl | PronounSubj | PronounSg3) {
                has_clause_subject = true;
                break;
            }
        }
        if !has_clause_subject {
            return None;
        }
        let obj = match words[last].to_lowercase().as_str() {
            "i" => "me",
            "he" => "him",
            "she" => "her",
            "we" => "us",
            "they" => "them",
            _ => return None, // "it"/"you" are case-ambiguous; object pronouns are fine
        };
        let mut fixed = words.to_vec();
        fixed[last] = obj.to_string();
        Some((
            format!(
                "'{}' is a subject pronoun used as an object — use '{}'",
                words[last].to_lowercase(),
                obj
            ),
            Some(Self::recapitalize(&fixed)),
        ))
    }

    /// A preposition takes an object, so a *subject* pronoun right after it is
    /// wrong ("by they" → by them, "with he" → with him). This also rejects the
    /// ungrammatical "preposition + finite clause" strings the permissive
    /// clause-peeling heuristics would otherwise wave through ("survivors bisected
    /// it by they are embodying"). Subordinating conjunctions that merely *tag* as
    /// prepositions ("after"/"before"/"until"/… — the `SUBORDINATORS` list) DO
    /// take a clause, so a following subject pronoun is correct there ("after they
    /// ran") and is left alone. "it"/"you" are case-ambiguous and ignored.
    fn check_preposition_object_case(words: &[String], tags: &[WordType]) -> Option<(String, Option<String>)> {
        use WordType::*;
        for i in 0..tags.len().saturating_sub(1) {
            if !matches!(tags[i], Preposition) {
                continue;
            }
            let prep = words[i].to_lowercase();
            // Words that take a finite clause (subordinators / comparatives) and so
            // correctly precede a subject pronoun.
            // But only when a clause can follow: a subject pronoun ENDING the
            // sentence after after/before/until has no verb, so it is the
            // preposition's object ("He left after she." -> after her).
            // than/as stay exempt — "taller than she" is comparative ellipsis.
            let clause_follows = i + 2 < tags.len() || matches!(prep.as_str(), "than" | "as");
            if (Self::SUBORDINATORS.contains(&prep.as_str())
                || matches!(prep.as_str(), "than" | "after" | "before" | "until" | "once"))
                && clause_follows
            {
                continue;
            }
            let obj = match words[i + 1].to_lowercase().as_str() {
                "i" => "me",
                "he" => "him",
                "she" => "her",
                "we" => "us",
                "they" => "them",
                _ => continue,
            };
            let mut fixed = words.to_vec();
            fixed[i + 1] = obj.to_string();
            return Some((
                format!(
                    "'{}' takes an object pronoun, not the subject pronoun '{}' — use '{}'",
                    prep,
                    words[i + 1].to_lowercase(),
                    obj
                ),
                Some(Self::recapitalize(&fixed)),
            ));
        }
        None
    }

    /// Reject two finite verbs run together after a pronoun subject when the
    /// first is not an auxiliary that licenses the second — "they jumped slept",
    /// "she sang danced", "they walk jumped". A pronoun + finite verb + past
    /// participle is grammatical ONLY as a perfect ("they HAD jumped", "they HAVE
    /// jumped") or a get-passive ("they GOT married", "they GET distracted"); the
    /// auxiliary is the lexical hinge. But the POS-only pattern catalogue tags
    /// "had"/"got"/"have"/"has"/"get"/"gets" as ordinary verbs, so its perfect /
    /// get-passive patterns (`Pronoun Verb VerbPast`) also wave through two plain
    /// verbs in a row. A pronoun cannot host a reduced relative (unlike a noun:
    /// "the man hired quit"), so for a pronoun subject the auxiliary reading is the
    /// only grammatical one — reject when the first verb is not one of those
    /// auxiliaries. Restricted to a pronoun that heads its clause (sentence-initial
    /// or just after a coordinator) so a mid-clause pronoun is never misread.
    fn check_serial_finite_verbs(words: &[String], tags: &[WordType]) -> Option<(String, Option<String>)> {
        use WordType::*;
        // Verbs that legitimately fill the first slot, taking a following past
        // participle: perfect have/has/had and get-passive get/gets/got.
        const AUX: [&str; 6] = ["had", "have", "has", "got", "get", "gets"];
        const LINKING: [&str; 24] = ["seem", "seems", "seemed", "look", "looks", "looked",
            "appear", "appears", "appeared", "feel", "feels", "felt", "become", "becomes",
            "became", "remain", "remains", "remained", "stay", "stays", "stayed", "keep",
            "keeps", "kept"];
        for i in 0..tags.len().saturating_sub(2) {
            if !matches!(tags[i], PronounSubj | PronounSg3) {
                continue;
            }
            // Only when the pronoun actually heads the clause: at the start, or
            // immediately after a coordinator ("they ran and they jumped slept").
            if i != 0 && !matches!(tags[i - 1], Conjunction) {
                continue;
            }
            // first verb finite (present or past), second a past participle
            // (VerbPast) — directly, or across not/never ("She saw never
            // left.", which rode the past-perfect patterns that name "had" by
            // tag). A linking verb may take a negated participle-adjective
            // ("He seemed never satisfied"), and a comma marks a new clause
            // ("They left, never returned"), so neither is judged.
            let negated = matches!(words[i + 2].as_str(), "not" | "never")
                && tags.get(i + 3) == Some(&VerbPast)
                && !LINKING.contains(&words[i + 1].to_lowercase().as_str())
                && !crate::lexicon::comma_after(i + 1, words.len());
            if !matches!(tags[i + 1], VerbPl | VerbSg | VerbPast)
                || !(matches!(tags[i + 2], VerbPast) || negated)
            {
                continue;
            }
            if AUX.contains(&words[i + 1].to_lowercase().as_str()) {
                continue;
            }
            // Tag question, not a serial verb: the SECOND verb is a do-operator
            // sitting directly before a clause-final subject pronoun ("they left,
            // did they" → "they left did they"). The first verb is the statement;
            // the do-form is the tag. The pronoun-case check already treats this
            // exact shape as an inverted tag subject, so accept it here too.
            if matches!(words[i + 2].to_lowercase().as_str(), "do" | "does" | "did")
                && i + 3 == tags.len() - 1
                && matches!(tags[i + 3], PronounSubj | PronounSg3)
            {
                continue;
            }
            return Some((
                format!(
                    "'{} {}' runs two verbs together with no auxiliary — a perfect or \
                     passive needs an auxiliary like 'had', 'have', or 'got'",
                    words[i + 1].to_lowercase(),
                    words[i + 2].to_lowercase(),
                ),
                None,
            ));
        }
        None
    }

    /// Detect subject–copula number/person disagreement on a be-form, e.g.
    /// "they was frying" (→ were), "we is ready" (→ are), "I are late" (→ am),
    /// "she are happy" (→ is). Every be-form in the sentence is checked (so an
    /// error in a coordinated clause is caught) by walking back to its
    /// clause-local subject — the nearest preceding subject token, skipping
    /// adverbs and negators.
    ///
    /// Deliberately conservative — only unambiguous disagreements are flagged:
    ///   * a plural subject (we / they / a plural noun) with a singular be
    ///     (is / was),
    ///   * "I" with is / are,
    ///   * a 3rd-person-singular *pronoun* (he / she / it) with "are".
    /// Left alone: singular subject + "were" (subjunctive, "if I were"),
    /// singular *noun* + "are" (collective notional agreement, "the team are"),
    /// 2nd-person "you" (always are / were), and any be-form whose nearest
    /// preceding token is not a subject (e.g. inversion "tired was he", or a
    /// noun inside an intervening phrase). Reject-only, like the sibling checks.
    fn check_be_agreement(words: &[String], tags: &[WordType]) -> Option<(String, Option<String>)> {
        use WordType::*;
        enum Subj {
            First,
            ThirdSg,
            Plural,
            Other,
        }
        for i in 1..words.len() {
            let be = words[i].to_lowercase();
            if !matches!(be.as_str(), "am" | "is" | "are" | "was" | "were") {
                continue;
            }
            // The nearest preceding subject token, skipping adverbs / negators.
            // Anything else immediately before the be-form means no clean
            // subject (e.g. "essaying ... was", "tired was he") — skip it.
            let mut subj = None;
            for j in (0..i).rev() {
                if tags[j] == Adverb || matches!(words[j].to_lowercase().as_str(), "not" | "never") {
                    continue;
                }
                if matches!(tags[j], NounSg | NounPl | PronounSubj | PronounSg3) {
                    subj = Some(j);
                }
                break;
            }
            let Some(s) = subj else { continue };

            // A noun that is not the clause subject must not drive agreement. Scan
            // back over its noun phrase to the head's governor:
            //   * a gerund / infinitive ("Reading books is useful", "To fix bugs is
            //     hard") — the non-finite phrase is notionally singular;
            //   * a preposition ("the boy in men is big", "the men in the boy are
            //     big") — the noun is the object of a post-subject PP, while the real
            //     subject sits before the preposition.
            // In either case skip, so the modifier's number can't fake a disagreement.
            let mut governed = false;
            let mut k = s;
            while k > 0 {
                k -= 1;
                match tags[k] {
                    Determiner | Adjective | Number | Ordinal | Apostrophe | NounSg | NounPl => {
                        continue
                    }
                    VerbIng | VerbBase | Preposition => {
                        governed = true;
                        break;
                    }
                    _ => break,
                }
            }
            if governed {
                continue;
            }
            // The LAST conjunct of a coordinated subject is not the subject:
            // "You and I are friends" agrees with "you and I", which is plural,
            // and reading `I` alone demanded "You and i am friends".
            if s > 0 && matches!(words[s - 1].to_lowercase().as_str(), "and" | "or" | "nor") {
                continue;
            }

            let sw = words[s].to_lowercase();
            let kind = match sw.as_str() {
                "i" => Subj::First,
                "we" | "they" => Subj::Plural,
                "he" | "she" | "it" => Subj::ThirdSg,
                "you" => Subj::Other,
                _ => match tags[s] {
                    NounPl => Subj::Plural,
                    NounSg => Subj::ThirdSg,
                    _ => Subj::Other,
                },
            };
            let corrected = match (&kind, be.as_str()) {
                (Subj::Plural, "is") => "are",
                (Subj::Plural, "was") => "were",
                (Subj::First, "is") | (Subj::First, "are") => "am",
                // 3rd-sg + "are" only for pronouns; a singular noun may take
                // notional plural agreement ("the staff are"), so skip nouns.
                (Subj::ThirdSg, "are") if matches!(tags[s], PronounSg3) => "is",
                _ => continue,
            };
            let mut fixed = words.to_vec();
            fixed[i] = corrected.to_string();
            return Some((
                format!("subject '{sw}' disagrees with '{be}' — use '{corrected}'"),
                Some(Self::recapitalize(&fixed)),
            ));
        }
        None
    }

    /// Subject-verb agreement inside a wh-fronted COPULAR QUESTION:
    /// "What are I?", "Who is they?", "How am he?".
    ///
    /// `check_be_agreement` cannot see these. It is gated behind `!is_question`
    /// — for good reason, since in an inverted clause the subject follows the
    /// verb and its backwards scan would misfire — so every wh-copular question
    /// escaped agreement entirely. The pattern that matched them, `q_what_am_i`,
    /// is a bare `[QuestionWord, VerbBe, PronounSubj]` slot sequence, and slot
    /// patterns cannot express "these two must agree".
    ///
    /// Deliberately narrow: wh-word, be-form, PRONOUN subject, and that is the
    /// whole clause bar an optional trailing complement. Pronouns only, because
    /// a singular noun may take notional plural agreement ("What are the
    /// staff?"), and the subjunctive "were" is left alone throughout.
    ///
    /// Returns `(issue, suggestion)`; reject-only, like the sibling checks.
    /// Agreement between a FRONTED operator and the subject after it: "Is the
    /// dogs big?", "Are the dog big?", "Is they big?", "How does you go…",
    /// "What are the bathroom east of?". Same `!is_question` gap as the wh
    /// case, and slot patterns cannot say "these two must agree" — the
    /// pronoun cases leaked through `q_is_he_adj` for as long as it existed,
    /// and the noun-phrase cases arrived with `patterns/polar_copula.rs` and
    /// `patterns/compass_questions.rs`, whose negative probes caught them.
    ///
    /// The operator opens the sentence or follows one wh-word; it is a
    /// be-form or do/does ("did" carries no agreement). The subject is its
    /// right neighbour: a subject pronoun, or the LAST noun of the first noun
    /// run after any determiners, adjectives and numerals. Silent wherever
    /// number cannot be read, because a false reject of "Are the sheep
    /// white?" would be worse than the leak: invariant nouns (sheep, fish),
    /// an "or" coordination ("Is John or Mary here?"), and a possessive ("Is
    /// the dogs' food good?"). An "and" coordination is plural ("Are John and
    /// Mary here?", not "Is"). A wh-SUBJECT question ("What is west of the
    /// kitchen?") has no noun run after the operator, so it is never judged.
    fn check_inverted_copula_agreement(
        words: &[String],
        tags: &[WordType],
    ) -> Option<(String, Option<String>)> {
        use WordType::*;
        let mut op = usize::from(tags.first() == Some(&QuestionWord));
        // "What ELSE do they want?" — the operator follows the exclusion, and
        // in "How OFTEN does he…" it follows the wh-adverb.
        if op == 1 && (words.get(1).is_some_and(|w| w == "else") || tags.get(1) == Some(&Adverb)) {
            op = 2;
        }
        // "How many marbles DOES Max have?", "Which book IS she reading?" — the
        // operator follows a wh-PHRASE (patterns/social_questions.rs).
        let mut after_wh_phrase = false;
        if op == 1 && words.get(1).is_some_and(|w| w == "many" || w == "much") {
            op = 2;
        }
        // "How LONG has she been…", "How FAR have they gone?": a degree
        // adjective (social_questions `soc_perfhow`).
        if op == 1
            && words[0].eq_ignore_ascii_case("how")
            && words.get(1).is_some_and(|w| matches!(w.as_str(), "long" | "far"))
        {
            op = 2;
        }
        if op >= 1 && op + 1 < words.len() && matches!(tags[op], NounSg | NounPl) {
            op += 1;
            after_wh_phrase = true;
        }
        // "What kind OF MUSIC does she like?" — the wh-noun carries a PP; the
        // operator follows its object (social_questions `soc_whn_pp_do_v_`).
        if after_wh_phrase && tags.get(op) == Some(&Preposition) {
            let mut j = op + 1;
            while matches!(tags.get(j), Some(Determiner | Adjective)) {
                j += 1;
            }
            let start = j;
            while matches!(tags.get(j), Some(NounSg | NounPl)) {
                j += 1;
            }
            if j > start && j + 1 < words.len() {
                op = j;
            }
        }
        if words.len() < op + 2 {
            return None;
        }
        let verb = words[op].to_lowercase();
        // has/have agree exactly as does/do do ("Has they gone?" -> have);
        // had, like did, carries no number.
        let is_do = matches!(verb.as_str(), "do" | "does" | "has" | "have");
        if tags[op] != VerbBe && !is_do {
            return None;
        }
        // After a wh-phrase a be-form is inverted only before a progressive;
        // otherwise the phrase is the SUBJECT ("Which dogs are the best?") and
        // what follows is a predicate, which need not agree in number.
        if after_wh_phrase && !is_do && !tags[op + 1..].contains(&VerbIng) {
            return None;
        }
        let s = op + 1;
        // (plural, first person singular)
        let (plural, first) = match tags[s] {
            // "Do he and Ada like it?" — a coordinated subject is plural.
            PronounSubj | PronounSg3 if words.get(s + 1).is_some_and(|w| w == "and") => (true, false),
            PronounSubj | PronounSg3 => match words[s].to_lowercase().as_str() {
                "i" => (false, true),
                "he" | "she" | "it" => (false, false),
                "we" | "they" | "you" => (true, false),
                _ => return None,
            },
            _ => {
                let mut i = s;
                while i < words.len() && matches!(tags[i], Determiner | Adjective | Number | Ordinal) {
                    i += 1;
                }
                // "Are all OF the apples red?" — the partitive's head decides.
                if i > s && words.get(i).is_some_and(|w| w == "of") {
                    i += 1;
                    while i < words.len() && matches!(tags[i], Determiner | Adjective | Number | Ordinal) {
                        i += 1;
                    }
                }
                let start = i;
                while i < words.len() && matches!(tags[i], NounSg | NounPl | ProperNoun) {
                    i += 1;
                }
                if i == start {
                    return None;
                }
                let head = &words[i - 1];
                let next = words.get(i).map(|w| w.to_lowercase());
                if next.as_deref() == Some("and") {
                    // "John AND Mary" is plural whatever its conjuncts are.
                    (true, false)
                } else if crate::lexicon::nouns::is_invariant_noun(head)
                    || matches!(next.as_deref(), Some("or" | "nor"))
                    || tags.get(i) == Some(&Apostrophe)
                {
                    return None;
                } else {
                    (tags[i - 1] == NounPl, false)
                }
            }
        };
        let subject = words[s].to_lowercase();
        let corrected = match (is_do, plural, first, verb.as_str()) {
            (true, false, false, "do") => "does",
            (true, true, _, "does") | (true, _, true, "does") => "do",
            (true, false, false, "have") => "has",
            (true, true, _, "has") | (true, _, true, "has") => "have",
            (false, _, true, "is" | "are") => "am",
            (false, _, true, "were") => "was",
            (false, true, _, "is" | "am") => "are",
            (false, true, _, "was") => "were",
            (false, false, false, "are" | "am") => "is",
            (false, false, false, "were") => "was",
            _ => return None,
        };
        Some(Self::be_fix(words, op, &verb, &subject, corrected))
    }

    /// An ordinary verb fronted as if it were do-support: "Where went he
    /// go?", "What wanted she eat?". Question patterns name the operator by
    /// TAG (VerbPast/VerbSg/VerbPl), so every finite verb fits the slot and
    /// these validated through `q_wh_verbpast_sg3_verbpl` and its kin.
    ///
    /// Judged only where the reading is forced. After `he`/`she` a bare
    /// verb settles it: a finite clause there would carry -s ("Who said he
    /// LEFT?"), so the bare form can only be a main verb under an operator.
    /// After I/we/they/you the string MAY be a wh-subject + clause ("Who
    /// said they like it?"), but only if the fronted verb takes a clause —
    /// "What wanted they like?" has no such reading, since "want they like"
    /// is not English. So for those subjects the check fires unless the verb
    /// is in `CLAUSE_TAKERS`, or is a causative/perception verb that takes
    /// object + bare verb ("What made you leave?" — `you` is case-ambiguous).
    /// `come` is exempt for "How come he left?".
    fn check_lexical_operator(
        &self,
        words: &[String],
        tags: &[WordType],
    ) -> Option<(String, Option<String>)> {
        const CLAUSE_TAKERS: &[&str] = &[
            "say", "think", "know", "believe", "hope", "feel", "hear", "guess",
            "suppose", "wish", "claim", "mean", "show", "decide", "notice", "see",
            "find", "remember", "forget", "realize", "realise", "expect", "fear",
            "doubt", "assume", "imagine", "suggest", "insist", "admit", "deny",
            "argue", "agree", "announce", "explain", "promise", "report",
            "understand", "worry", "bet", "reckon", "swear", "learn", "discover",
            "prove", "predict", "recall", "reveal", "confirm", "warn", "tell",
        ];
        const OBJECT_BARE: &[&str] = &["make", "let", "have", "help", "watch", "bid"];
        use WordType::*;
        let mut op = usize::from(tags.first() == Some(&QuestionWord));
        if op == 1 && (words.get(1).is_some_and(|w| w == "else") || tags.get(1) == Some(&Adverb)) {
            op = 2;
        }
        let verb = words.get(op)?.to_lowercase();
        let subject = words.get(op + 1)?.to_lowercase();
        let operator_word = matches!(verb.as_str(),
            "do" | "does" | "did" | "have" | "has" | "had" | "come"
            | "can" | "could" | "will" | "would" | "shall" | "should"
            | "may" | "might" | "must" | "need" | "dare" | "ought");
        if operator_word
            || !matches!(tags[op], VerbPast | VerbSg | VerbPl)
            || !matches!(tags.get(op + 2), Some(VerbBase | VerbPl))
        {
            return None;
        }
        match subject.as_str() {
            "he" | "she" => {}
            "i" | "we" | "they" | "you" => {
                let lemma = crate::roles::verb_lemma(self.lexicon, &verb, &tags[op]);
                if CLAUSE_TAKERS.contains(&lemma.as_str()) || OBJECT_BARE.contains(&lemma.as_str()) {
                    return None;
                }
            }
            _ => return None,
        }
        let corrected = if tags[op] == VerbPast { "did" } else { "does" };
        let mut fixed = words.to_vec();
        fixed[op] = corrected.to_string();
        Some((
            format!("'{verb}' cannot invert with its subject — a question uses do-support ('{corrected} {subject} …')"),
            Some(Self::recapitalize(&fixed)),
        ))
    }

    /// An embedded `what` that is its clause's SUBJECT is singular: "Nobody
    /// knows what happens.", never "…what happen.", which validated. It is the
    /// subject when it sits right after a finite matrix verb and right before
    /// a verb; a plural/base form there, ending the clause (end, preposition,
    /// adverb, determiner, conjunction), is the agreement error. `who` is left
    /// alone — "I know who are coming" takes plural agreement from its
    /// referents — and so is a noun homograph read as a verb, because the
    /// clause must END after it ("I know what people like" is untouched: the
    /// word after `what` is a noun).
    fn check_embedded_wh_subject_agreement(
        words: &[String],
        tags: &[WordType],
    ) -> Option<(String, Option<String>)> {
        use WordType::*;
        for i in 1..words.len().saturating_sub(1) {
            if words[i] != "what"
                || !matches!(tags[i - 1], VerbSg | VerbPl | VerbPast | VerbBase)
                || !matches!(tags[i + 1], VerbPl | VerbBase)
            {
                continue;
            }
            let ends_clause = matches!(tags.get(i + 2),
                None | Some(Preposition | Adverb | Determiner | Conjunction));
            if !ends_clause {
                continue;
            }
            return Some((
                format!("'what' is the subject of '{}' and takes a singular verb", words[i + 1]),
                None,
            ));
        }
        None
    }

    /// `whom` is an OBJECT form, so it cannot be the subject of its own
    /// question: "Whom shall dance tonight?" needs `who`. It is the subject
    /// when a verb follows it with no subject of its own in between — a modal
    /// or other non-operator finite verb, then (for a modal) a bare verb. An
    /// operator that has a subject after it ("Whom did you see?", "Whom shall
    /// we invite?", "Whom is she meeting?") is the object question and fine.
    /// Before this nothing judged it: the sentence was rejected only because
    /// no pattern matched, which a new fallback could undo.
    fn check_whom_subject(words: &[String], tags: &[WordType]) -> Option<(String, Option<String>)> {
        use WordType::*;
        if words.first().map(|w| w.to_lowercase()).as_deref() != Some("whom") || words.len() < 2 {
            return None;
        }
        let w1 = words[1].to_lowercase();
        let operator = matches!(w1.as_str(),
            "do" | "does" | "did" | "have" | "has" | "had" | "is" | "are" | "was" | "were" | "am");
        let subject_follows = matches!(tags.get(2),
            Some(PronounSubj | PronounSg3 | PronounObj | Determiner | ProperNoun | NounSg | NounPl));
        let verb_subject = match tags[1] {
            Auxiliary => !operator && matches!(tags.get(2), Some(VerbBase | VerbPl)),
            VerbSg | VerbPast | VerbPl => !operator && !subject_follows,
            _ => false,
        };
        if !verb_subject {
            return None;
        }
        let mut fixed = words.to_vec();
        fixed[0] = "who".to_string();
        Some((
            "'whom' is an object form and cannot be the subject — use 'who'".to_string(),
            Some(Self::recapitalize(&fixed)),
        ))
    }

    /// Where a tag question's tag begins ("…, isn't it" -> is not it), when
    /// the last two or three words are operator + [not] + subject pronoun and
    /// the operator agrees with the pronoun. At least two words must precede.
    fn tag_question_start(words: &[String]) -> Option<usize> {
        let n = words.len();
        let low: Vec<String> = words.iter().map(|w| w.to_lowercase()).collect();
        let pron = low[n - 1].as_str();
        let neg = low[n - 2] == "not";
        let op_at = if neg { n.checked_sub(3)? } else { n - 2 };
        if op_at < 2 {
            return None;
        }
        let op = low[op_at].as_str();
        const MODALS: &[&str] = &["can", "could", "will", "would", "shall", "should", "may", "might", "must"];
        let singular = matches!(pron, "he" | "she" | "it");
        let plural = matches!(pron, "you" | "we" | "they");
        let agrees = match op {
            "is" | "was" | "does" | "has" => singular,
            "are" | "were" | "do" | "have" => plural || (pron == "i" && matches!(op, "do" | "have")),
            "am" => pron == "i",
            // "aren't I" is the one tag where "are" takes I.
            "did" | "had" => singular || plural || pron == "i",
            m if MODALS.contains(&m) => singular || plural || pron == "i",
            _ => false,
        } || (op == "are" && neg && pron == "i");
        agrees.then_some(op_at)
    }

    /// Where a trailing adjunct of `words` begins, if it ends on one: a
    /// particle or adverb as the last word ("…down?", "…there?"), or a
    /// preposition followed only by a noun phrase ("…to her?", "…in the
    /// park?"). A preposition with NOTHING after it is stranded ("What are you
    /// talking about?") and is part of the clause, so it is not an adjunct.
    fn trailing_adjunct_start(words: &[String], tags: &[WordType]) -> Option<usize> {
        use WordType::*;
        const PARTICLES: &[&str] = &[
            "up", "down", "out", "off", "away", "back", "over", "home", "there",
            "here", "together", "aside", "again", "first", "last",
        ];
        let n = words.len();
        if n == 0 {
            return None;
        }
        let last = words[n - 1].to_lowercase();
        if tags[n - 1] == Adverb || PARTICLES.contains(&last.as_str()) {
            return Some(n - 1);
        }
        // A preposition's object ENDS on its head, never on a modifier: "Are
        // these of the apples RED?" peeled "of the apples red" and accepted
        // "Are these".
        if matches!(tags[n - 1], Determiner | Adjective) {
            return None;
        }
        let mut k = n;
        while k > 0
            && (matches!(tags[k - 1], Determiner | Adjective | NounSg | NounPl | ProperNoun
                | PronounObj | Number | Ordinal | Apostrophe)
                || matches!(words[k - 1].to_lowercase().as_str(), "it" | "you"))
        {
            k -= 1;
        }
        (k > 0 && k < n && tags[k - 1] == Preposition).then(|| k - 1)
    }

    /// The main verb under a do-operator is BASE, because the operator carries
    /// the tense: "Did he walked?" validated, riding the "Had he walked?"
    /// inversion patterns, whose tags are identical. Judged only on a clear
    /// subject (a pronoun, a name, or a determiner phrase) and a past form with
    /// no base reading — the invariant pasts (put, hit, cut) are retagged BASE
    /// by resolver rule 2b, so they never reach here.
    fn check_do_operator_past(&self, words: &[String], tags: &[WordType]) -> Option<(String, Option<String>)> {
        use WordType::*;
        let mut k = usize::from(tags.first() == Some(&QuestionWord));
        if k == 1 && tags.get(1) == Some(&Adverb) {
            k = 2;
        }
        let op = words.get(k)?.to_lowercase();
        if !matches!(op.as_str(), "do" | "does" | "did") {
            return None;
        }
        let mut j = k + 1;
        match tags.get(j)? {
            PronounSubj | PronounSg3 | ProperNoun => {
                while tags.get(j) == Some(&ProperNoun) || j == k + 1 {
                    j += 1;
                }
            }
            Determiner => {
                j += 1;
                while matches!(tags.get(j), Some(Adjective | Number | Ordinal)) {
                    j += 1;
                }
                let head = j;
                while matches!(tags.get(j), Some(NounSg | NounPl)) {
                    j += 1;
                }
                if j == head {
                    return None;
                }
            }
            _ => return None,
        }
        if words.get(j).is_some_and(|w| w == "not") {
            j += 1;
        }
        let verb = words.get(j)?;
        if tags[j] != VerbPast
            || self.lexicon.has_type(verb, &VerbBase)
            || self.lexicon.has_type(verb, &VerbPl)
        {
            return None;
        }
        let base = crate::roles::verb_lemma(self.lexicon, verb, &VerbPast);
        if base == *verb {
            return None;
        }
        let mut fixed = words.to_vec();
        fixed[j] = base.clone();
        Some((
            format!("after '{op}' the main verb is base: '{base}', not '{verb}'"),
            Some(Self::recapitalize(&fixed)),
        ))
    }

    /// The question twin of the clause-final case in
    /// `check_preposition_object_case` (which runs on statements only): "What
    /// did Ana do after SHE?" ends on a subject pronoun with no verb for it,
    /// so after/before/until/since/once is a preposition and wants "her".
    fn check_final_subordinator_pronoun(words: &[String], tags: &[WordType]) -> Option<(String, Option<String>)> {
        let n = words.len();
        if n < 3 || tags[n - 2] != WordType::Preposition {
            return None;
        }
        let prep = words[n - 2].to_lowercase();
        if !matches!(prep.as_str(), "after" | "before" | "until" | "since" | "once") {
            return None;
        }
        Self::check_preposition_object_case(words, tags)
    }

    /// The verb after a fronted has/have/had and its subject is a PARTICIPLE:
    /// "Has he go?", "Where has John go?" and "Has the boy eat it?" validated,
    /// riding do-question patterns whose operator slot is any finite verb.
    /// Judged only on a clear subject and a verb-tagged bare form that is no
    /// participle at all (not -ed, not an irregular participle such as
    /// come/run/put, whose base and participle coincide).
    fn check_perfect_operator_bare(&self, words: &[String], tags: &[WordType]) -> Option<(String, Option<String>)> {
        use WordType::*;
        let mut k = usize::from(tags.first() == Some(&QuestionWord));
        if k == 1 && tags.get(1) == Some(&Adverb) {
            k = 2;
        }
        let op = words.get(k)?.to_lowercase();
        if !matches!(op.as_str(), "has" | "have" | "had") {
            return None;
        }
        let mut j = k + 1;
        match tags.get(j)? {
            PronounSubj | PronounSg3 | ProperNoun => {
                j += 1;
                while tags.get(j) == Some(&ProperNoun) {
                    j += 1;
                }
            }
            Determiner => {
                j += 1;
                while matches!(tags.get(j), Some(Adjective | Number | Ordinal)) {
                    j += 1;
                }
                let head = j;
                while matches!(tags.get(j), Some(NounSg | NounPl)) {
                    j += 1;
                }
                if j == head {
                    return None;
                }
            }
            _ => return None,
        }
        if words.get(j).is_some_and(|w| w == "not") {
            j += 1;
        }
        let verb = words.get(j)?.to_lowercase();
        if !matches!(tags[j], VerbBase | VerbPl)
            || verb.ends_with("ed")
            || crate::lexicon::is_irregular_participle(&verb)
        {
            return None;
        }
        let participle = crate::lexicon::participle_of_base(&verb);
        let fix = participle.map(|p| {
            let mut fixed = words.to_vec();
            fixed[j] = p.to_string();
            Self::recapitalize(&fixed)
        });
        Some((
            match participle {
                Some(p) => format!("after '{op}' the verb is a participle: '{p}', not '{verb}'"),
                None => format!("after '{op}' the verb is a participle, not the bare '{verb}'"),
            },
            fix,
        ))
    }

    fn be_fix(words: &[String], at: usize, be: &str, subject: &str, corrected: &str) -> (String, Option<String>) {
        let mut fixed = words.to_vec();
        fixed[at] = corrected.to_string();
        (
            format!("subject '{subject}' disagrees with '{be}' — use '{corrected}'"),
            Some(Self::recapitalize(&fixed)),
        )
    }

    fn check_wh_copula_agreement(
        words: &[String],
        tags: &[WordType],
    ) -> Option<(String, Option<String>)> {
        use WordType::*;
        if words.len() < 3 || tags[0] != QuestionWord || tags[1] != VerbBe {
            return None;
        }
        if !matches!(tags[2], PronounSubj | PronounSg3) {
            return None;
        }
        let be = words[1].to_lowercase();
        let subject = words[2].to_lowercase();
        let corrected = match (subject.as_str(), be.as_str()) {
            ("i", "is") | ("i", "are") => "am",
            ("i", "were") => "was",
            ("he" | "she" | "it", "am") | ("he" | "she" | "it", "are") => "is",
            ("he" | "she" | "it", "were") => "was",
            ("we" | "they" | "you", "am") | ("we" | "they" | "you", "is") => "are",
            // "was" with a plural subject. "you was" is dialectal but not
            // standard; "were" is the correction either way.
            ("we" | "they" | "you", "was") => "were",
            _ => return None,
        };
        let mut fixed = words.to_vec();
        fixed[1] = corrected.to_string();
        Some((
            format!("subject '{subject}' disagrees with '{be}' — use '{corrected}'"),
            Some(Self::recapitalize(&fixed)),
        ))
    }

    /// Subject-verb agreement for a copula inside an EMBEDDED clause, when the
    /// sentence as a whole is a question: "Do you know what my name are?".
    ///
    /// The same `!is_question` gate that hid wh-copular questions hides these,
    /// and for the same reason there is no slot pattern that could catch it —
    /// `[QuestionWord, Determiner, NounSg, VerbBe]` cannot say "these two must
    /// agree". Authoring the embedded-wh wave without this would have made
    /// "Do you know what my name are?" grammatical, which the negative probe
    /// caught before the patterns were committed.
    ///
    /// The signature that makes this safe is ORDER. In matrix inversion the
    /// copula comes first ("Are the dogs hungry?"); here the subject comes
    /// first and follows a wh-word, which only happens in an embedded clause.
    /// So the check requires wh + subject + be, in that order, and never fires
    /// on an inverted matrix clause.
    ///
    /// Returns `(issue, suggestion)`; reject-only, like the sibling checks.
    fn check_embedded_copula_agreement(
        words: &[String],
        tags: &[WordType],
    ) -> Option<(String, Option<String>)> {
        use WordType::*;
        for i in 0..tags.len() {
            if tags[i] != QuestionWord {
                continue;
            }
            // The subject NP between the wh-word and the copula: a pronoun, or
            // a determiner + optional modifiers + a head noun.
            let mut j = i + 1;
            let mut head: Option<(usize, bool)> = None; // (index, is_plural)
            while j < tags.len() {
                match tags[j] {
                    PronounSubj | PronounSg3 => {
                        head = Some((j, false));
                        j += 1;
                        break;
                    }
                    Determiner | Adjective | Number => j += 1,
                    NounSg | ProperNoun => {
                        head = Some((j, false));
                        j += 1;
                        break;
                    }
                    NounPl => {
                        head = Some((j, true));
                        j += 1;
                        break;
                    }
                    _ => break,
                }
            }
            let Some((h, plural)) = head else { continue };
            // The copula must come straight after the subject; anything else
            // between them is a different construction this check cannot judge.
            if j >= tags.len() || tags[j] != VerbBe {
                continue;
            }
            // A MATRIX wh-phrase with the be-form inverted before its own
            // subject: "Which books IS she reading?", "How many objects is
            // Daniel carrying?" — the noun is the fronted object, not the
            // copula's subject. Only a noun head, and only when a subject and
            // an -ing verb follow; a pronoun after the wh-word is the subject.
            if i == 0
                && matches!(tags[h], NounSg | NounPl)
                && matches!(tags.get(j + 1), Some(PronounSubj | PronounSg3 | ProperNoun | Determiner))
                && tags[j + 1..].contains(&VerbIng)
            {
                continue;
            }
            let be = words[j].to_lowercase();
            let subject = words[h].to_lowercase();
            // Pronouns carry person as well as number, so they use the fuller
            // table; a NOUN subject is judged on number alone, and only when
            // the determiner already forced it — a bare singular noun can take
            // notional plural agreement ("what the staff are").
            let corrected = match (subject.as_str(), be.as_str()) {
                ("i", "is") | ("i", "are") => "am",
                ("i", "were") => "was",
                ("he" | "she" | "it", "am") | ("he" | "she" | "it", "are") => "is",
                ("he" | "she" | "it", "were") => "was",
                ("we" | "they" | "you", "am") | ("we" | "they" | "you", "is") => "are",
                ("we" | "they" | "you", "was") => "were",
                _ if matches!(tags[h], NounSg | ProperNoun) && matches!(be.as_str(), "are") => "is",
                _ if plural && matches!(be.as_str(), "is" | "am") => "are",
                _ => continue,
            };
            let mut fixed = words.to_vec();
            fixed[j] = corrected.to_string();
            return Some((
                format!("subject '{subject}' disagrees with '{be}' — use '{corrected}'"),
                Some(Self::recapitalize(&fixed)),
            ));
        }
        None
    }

    /// Detect a 3rd-person-singular pronoun subject with an unagreeing "do" or
    /// "have", e.g. "he do not know" (contractions are expanded before checks,
    /// so "he don't know" arrives in this shape) or "she have seen the movie"
    /// (should be "does" / "has"). Restricted to he/she/it: singular NOUNS may
    /// take notional plural agreement ("the staff have decided"), and any
    /// intervening auxiliary breaks the pair ("she must have gone" is fine
    /// because "must", not "she", precedes "have").
    ///
    /// Returns `(issue, suggestion)`; reject-only, like the sibling checks.
    fn check_do_have_agreement(words: &[String], tags: &[WordType]) -> Option<(String, Option<String>)> {
        use WordType::*;
        for i in 1..words.len() {
            let w = words[i].to_lowercase();
            let corrected = match w.as_str() {
                "do" => "does",
                "have" => "has",
                _ => continue,
            };
            // The subject must directly precede (skipping adverbs), and must be
            // one of the unambiguously 3rd-singular pronouns.
            let mut subj = None;
            for j in (0..i).rev() {
                if tags[j] == Adverb {
                    continue;
                }
                if matches!(words[j].to_lowercase().as_str(), "he" | "she" | "it") {
                    subj = Some(words[j].to_lowercase());
                }
                break;
            }
            let Some(sw) = subj else { continue };
            // Inverted operator: a subject pronoun right AFTER the do/have
            // ("they like it, do they") means the preceding pronoun was the
            // matrix object, not this verb's subject — skip.
            let mut k = i + 1;
            while k < tags.len() && tags[k] == Adverb {
                k += 1;
            }
            if k < tags.len() && matches!(tags[k], PronounSubj | PronounSg3) {
                continue;
            }
            let mut fixed = words.to_vec();
            fixed[i] = corrected.to_string();
            return Some((
                format!("subject '{sw}' disagrees with '{w}' — use '{corrected}'"),
                Some(Self::recapitalize(&fixed)),
            ));
        }
        None
    }

    /// A clause-opening NOUN-PHRASE subject directly before has/have must
    /// agree with it: "The boys has left.", "The boy have left.", "John and
    /// Mary has left." all validated, because `check_do_have_agreement`
    /// judges he/she/it only. The subject must be the whole stretch from
    /// the clause start (after leading adverbs), so a PP or relative never
    /// lends the verb its noun ("The leader of the rebels has fled", "The
    /// book the boys have read"). Left alone: a COLLECTIVE noun with "have"
    /// (notional plural: "the staff have decided"), invariant nouns (sheep,
    /// data, rest), names ending in -s (James / the Smiths), numerals ("Ten
    /// dollars has been paid"), possessives, or/nor, and a singular-tagged
    /// head ending in -s with "have" (scissors, trousers).
    /// The subject that opens the clause and the finite verb right after it,
    /// when their NUMBERS disagree: "The cats is", "My friends was", "The
    /// boy run", "They is". Returns the reason and the corrected sentence.
    /// Used only to EXPLAIN a reject already made (see `validate`), so it may
    /// be generous; the caller checks that its correction validates.
    /// "does not" -> "doesn't", and the other negated auxiliaries, for a
    /// suggestion whose original was contracted.
    fn recontract(s: &str) -> String {
        const PAIRS: &[(&str, &str)] = &[
            ("does not", "doesn't"), ("do not", "don't"), ("did not", "didn't"),
            ("is not", "isn't"), ("are not", "aren't"), ("was not", "wasn't"),
            ("were not", "weren't"), ("has not", "hasn't"), ("have not", "haven't"),
            ("had not", "hadn't"), ("can not", "can't"), ("will not", "won't"),
            ("would not", "wouldn't"), ("could not", "couldn't"), ("should not", "shouldn't"),
        ];
        let capitalize = |w: &str| {
            let mut c = w.chars();
            c.next().map_or(String::new(), |f| f.to_uppercase().chain(c).collect())
        };
        let mut out = s.to_string();
        for (long, short) in PAIRS {
            for (l, sh) in [(long.to_string(), short.to_string()), (capitalize(long), capitalize(short))] {
                out = out.replace(&format!(" {l} "), &format!(" {sh} "))
                    .replace(&format!("\"{l} "), &format!("\"{sh} "));
            }
        }
        out
    }

    fn explain_subject_agreement(&self, words: &[String], tags: &[WordType]) -> Option<(String, String)> {
        use WordType::*;
        // "The boy RUN fast." tags as the compound "boy run" with no verb.
        // Here, and only here, a compound's last noun that has a PLAIN verb
        // reading is that verb when nothing else in the clause is one.
        let no_verb = !tags.iter().any(|t| matches!(t, VerbSg | VerbPl | VerbPast | VerbBase | VerbBe | Auxiliary));
        let mut tags = tags.to_vec();
        if no_verb {
            if let Some(k) = (2..tags.len()).find(|&k| {
                matches!(tags[k - 1], NounSg | NounPl)
                    && tags[k] == NounSg
                    && (self.lexicon.has_type(&words[k].to_lowercase(), &VerbPl)
                        || self.lexicon.has_type(&words[k].to_lowercase(), &VerbBase))
            }) {
                tags[k] = VerbPl;
            }
        }
        let tags = &tags[..];
        const COLLECTIVES: [&str; 12] = ["staff", "team", "family", "government", "committee", "crew",
            "audience", "class", "band", "jury", "police", "people"];
        let low = |j: usize| words[j].to_lowercase();
        let mut i = 0;
        while tags.get(i) == Some(&Adverb) {
            i += 1;
        }
        // (end of subject, plural?, the pronoun "i"?)
        let (mut j, plural, first_person) = match low(i).as_str() {
            "i" => (i + 1, false, true),
            "you" | "we" | "they" => (i + 1, true, false),
            "he" | "she" | "it" => (i + 1, false, false),
            _ => {
                let np = |mut k: usize| -> Option<(usize, usize)> {
                    if matches!(tags.get(k), Some(Determiner | Number)) {
                        k += 1;
                    }
                    while matches!(tags.get(k), Some(Adjective | Ordinal)) {
                        k += 1;
                    }
                    let start = k;
                    while matches!(tags.get(k), Some(NounSg | NounPl | ProperNoun)) {
                        k += 1;
                    }
                    (k > start).then(|| (k, k - 1))
                };
                let (end, head) = np(i)?;
                if words.get(end).is_some_and(|w| w == "and") {
                    let (end2, _) = np(end + 1)
                        .or_else(|| matches!(tags.get(end + 1), Some(PronounSubj | PronounSg3)).then(|| (end + 2, end + 1)))?;
                    (end2, true, false)
                } else {
                    let h = low(head);
                    // Unjudged: collectives, a name in -s (James), a
                    // singular-tagged noun in -s (scissors). An invariant noun
                    // ("sheep") needs no guard: either number validates, so it
                    // is never rejected for agreement in the first place.
                    if COLLECTIVES.contains(&h.as_str())
                        || (tags[head] != NounPl && h.ends_with('s'))
                    {
                        return None;
                    }
                    (end, tags[head] == NounPl, false)
                }
            }
        };
        while tags.get(j) == Some(&Adverb) {
            j += 1;
        }
        let v = words.get(j)?.to_lowercase();
        let corrected = match (v.as_str(), plural, first_person) {
            ("is" | "are", _, true) => "am".to_string(),
            ("were", _, true) => "was".to_string(),
            ("is", true, _) => "are".to_string(),
            ("was", true, _) => "were".to_string(),
            ("are", false, false) => "is".to_string(),
            ("were", false, false) => "was".to_string(),
            ("am" | "is" | "are" | "was" | "were", ..) => return None,
            _ if tags[j] == VerbSg && (plural || first_person) => Self::base_of_3sg(&v),
            _ if matches!(tags[j], VerbPl | VerbBase) && !plural && !first_person => Self::third_sg_of_base(&v),
            _ => return None,
        };
        if corrected == v {
            return None;
        }
        let subject = (i..j)
            .map(|k| {
                let w = &words[k];
                if tags[k] == ProperNoun {
                    let mut c = w.chars();
                    c.next().map_or(String::new(), |f| f.to_uppercase().chain(c).collect())
                } else {
                    w.clone()
                }
            })
            .collect::<Vec<_>>()
            .join(" ");
        let number = if first_person { "'I'" } else if plural { "plural" } else { "singular" };
        let issue = if first_person {
            format!("'I' takes '{corrected}', not '{v}'")
        } else {
            format!("the subject '{subject}' is {number}, so the verb is '{corrected}', not '{v}'")
        };
        let mut fixed = words.to_vec();
        fixed[j] = corrected;
        Some((issue, Self::recapitalize(&fixed)))
    }

    fn check_np_have_agreement(words: &[String], tags: &[WordType]) -> Option<(String, Option<String>)> {
        use WordType::*;
        const COLLECTIVES: [&str; 22] = ["staff", "team", "family", "government", "committee", "crew",
            "audience", "class", "band", "jury", "board", "company", "public", "couple", "group",
            "majority", "minority", "council", "army", "club", "crowd", "firm"];
        let mut i = 0;
        while tags.get(i) == Some(&Adverb) {
            i += 1;
        }
        // One noun phrase: [Det] [Adj|Ord]* Noun+. Returns (end, head index).
        let np = |mut j: usize| -> Option<(usize, usize)> {
            if tags.get(j) == Some(&Determiner) {
                j += 1;
            }
            while matches!(tags.get(j), Some(Adjective | Ordinal)) {
                j += 1;
            }
            let start = j;
            while matches!(tags.get(j), Some(NounSg | NounPl | ProperNoun)) {
                j += 1;
            }
            (j > start).then(|| (j, j - 1))
        };
        let (mut j, head) = np(i)?;
        let mut coordinated = false;
        if words.get(j).is_some_and(|w| w == "and") {
            let (end, _) = np(j + 1).or_else(|| {
                matches!(tags.get(j + 1), Some(PronounSubj | PronounSg3)).then(|| (j + 2, j + 1))
            })?;
            j = end;
            coordinated = true;
        }
        while tags.get(j) == Some(&Adverb) {
            j += 1;
        }
        let verb = words.get(j)?.to_lowercase();
        if !matches!(verb.as_str(), "has" | "have") || !matches!(tags[j], VerbSg | VerbPl) {
            return None;
        }
        let head_word = words[head].to_lowercase();
        let plural = if coordinated {
            true
        } else if crate::lexicon::nouns::is_invariant_noun(&head_word)
            || (tags[head] == ProperNoun && head_word.ends_with('s'))
        {
            return None;
        } else {
            tags[head] == NounPl
        };
        let corrected = match (plural, verb.as_str()) {
            (true, "has") => "have",
            // A "singular" head in -s is usually a plural-only noun the
            // lexicon files as NounSg ("The scissors have gone"): unjudged.
            (false, "have") if !COLLECTIVES.contains(&head_word.as_str()) && !head_word.ends_with('s') => "has",
            _ => return None,
        };
        let mut fixed = words.to_vec();
        fixed[j] = corrected.to_string();
        let subject = words[i..j].join(" ");
        Some((
            format!("subject '{subject}' disagrees with '{verb}' — use '{corrected}'"),
            Some(Self::recapitalize(&fixed)),
        ))
    }

    /// The declarative twin of `check_perfect_operator_bare`: after a subject
    /// and has/have/had the verb is a participle, so "She has eat it." and
    /// "I have eat." are errors. Only a word with NO noun or adjective
    /// reading is judged — "They have work/fun/water" is possession — and
    /// never after "had better/best/rather", which take a bare verb.
    fn check_declarative_perfect_bare(&self, words: &[String], tags: &[WordType]) -> Option<(String, Option<String>)> {
        use WordType::*;
        for i in 1..words.len() {
            let op = words[i].to_lowercase();
            if !matches!(op.as_str(), "has" | "have" | "had")
                || !matches!(tags[i], VerbSg | VerbPl | VerbPast)
                || !matches!(tags[i - 1], PronounSubj | PronounSg3 | NounSg | NounPl | ProperNoun)
            {
                continue;
            }
            let mut j = i + 1;
            if words.get(j).is_some_and(|w| matches!(w.as_str(), "better" | "best" | "rather")) {
                continue;
            }
            if words.get(j).is_some_and(|w| w == "not") || tags.get(j) == Some(&Adverb) {
                j += 1;
            }
            let Some(verb) = words.get(j).map(|w| w.to_lowercase()) else { continue };
            if !matches!(tags[j], VerbBase | VerbPl)
                || verb.ends_with("ed")
                || crate::lexicon::is_irregular_participle(&verb)
                || [NounSg, NounPl, Adjective].iter().any(|t| self.lexicon.has_type(&verb, t))
            {
                continue;
            }
            let participle = crate::lexicon::participle_of_base(&verb);
            let fix = participle.map(|p| {
                let mut fixed = words.to_vec();
                fixed[j] = p.to_string();
                Self::recapitalize(&fixed)
            });
            return Some((
                match participle {
                    Some(p) => format!("after '{op}' the verb is a participle: '{p}', not '{verb}'"),
                    None => format!("after '{op}' the verb is a participle, not the bare '{verb}'"),
                },
                fix,
            ));
        }
        None
    }

    /// Detect a demonstrative whose number contradicts its head noun: "this
    /// cats", "these cat", "those dog". Adjectives/numbers between the
    /// demonstrative and the head are skipped ("these small cat").
    ///
    /// "that" is checked only against a plural that ends the sentence. A
    /// complementiser "that" legitimately precedes a plural ("I know that dogs
    /// run fast", "the fact that prices rose"), and the clause's verb may be
    /// mis-tagged, so anything after the plural leaves it alone. What remains
    /// is "I like that cars", "we stayed in that old houses".
    ///
    /// Returns `(issue, suggestion)`; reject-only, like the sibling checks.
    fn check_demonstrative_agreement(words: &[String], tags: &[WordType]) -> Option<(String, Option<String>)> {
        use WordType::*;
        for i in 0..words.len() {
            let w = words[i].to_lowercase();
            let demonstrative_plural = match w.as_str() {
                "this" => false,
                "these" | "those" => true,
                "that" => {
                    if tags[i] != Determiner {
                        continue;
                    }
                    let mut j = i + 1;
                    while j < tags.len() && matches!(tags[j], Adjective | Number | Ordinal) {
                        j += 1;
                    }
                    // Only a plural that ENDS the sentence: anything after it
                    // could be the rest of a clause whose verb was mis-tagged
                    // ("I know that dogs in the park bark", "that cats and dogs
                    // fight"), or the head of a compound ("that sports car").
                    if j + 1 != tags.len() || tags[j] != NounPl {
                        continue;
                    }
                    let mut fixed = words.to_vec();
                    fixed[i] = "those".to_string();
                    return Some((
                        format!(
                            "demonstrative 'that' disagrees with the noun '{}' — use 'those'",
                            words[j].to_lowercase()
                        ),
                        Some(Self::recapitalize(&fixed)),
                    ));
                }
                _ => continue,
            };
            if tags[i] != Determiner {
                continue; // "these are small" — pronoun use, no head noun
            }
            let mut j = i + 1;
            while j < tags.len() && matches!(tags[j], Adjective | Number | Ordinal) {
                j += 1;
            }
            if j >= tags.len() {
                continue;
            }
            let corrected = match (tags[j].clone(), demonstrative_plural) {
                (NounPl, false) => "these",
                (NounSg, true) if w == "these" => "this",
                (NounSg, true) => "that",
                _ => continue,
            };
            let mut fixed = words.to_vec();
            fixed[i] = corrected.to_string();
            return Some((
                format!(
                    "demonstrative '{w}' disagrees with the noun '{}' — use '{corrected}'",
                    words[j].to_lowercase()
                ),
                Some(Self::recapitalize(&fixed)),
            ));
        }
        None
    }

    /// Detect two adjacent articles ("the the cat", "a the dog"), which are
    /// never grammatical. Only the literal articles a/an/the are considered so
    /// quantifier + article sequences ("all the cats") stay untouched.
    ///
    /// Returns `(issue, suggestion)`; reject-only, like the sibling checks.
    fn check_double_article(words: &[String], _tags: &[WordType]) -> Option<(String, Option<String>)> {
        let is_article = |w: &str| matches!(w, "a" | "an" | "the");
        for i in 0..words.len().saturating_sub(1) {
            let w1 = words[i].to_lowercase();
            let w2 = words[i + 1].to_lowercase();
            if is_article(&w1) && is_article(&w2) {
                let mut fixed = words.to_vec();
                fixed.remove(i);
                return Some((
                    format!("doubled article '{w1} {w2}' — use one article"),
                    Some(Self::recapitalize(&fixed)),
                ));
            }
        }
        None
    }

    /// Detect a singular indefinite article on a plural head noun: "a dogs",
    /// "an apples". "a"/"an" are singular determiners and cannot head a plural
    /// noun phrase; "the"/"some"/"these" (number-neutral or plural) are untouched.
    ///
    /// Three guards keep it reject-only and precise:
    ///   - the plural must be a GENUINE regular plural, not an invariant /
    ///     uncountable noun that carries a plural-form surface yet takes "a"
    ///     ("a species", "a means to an end", "a crossroads").
    ///   - the plural must be the NP HEAD, not a premodifier of a following noun
    ///     ("a police officer", "a sports car", "a systems analyst").
    ///   - a quantifier between the article and the noun ("a few dogs", "a dozen
    ///     eggs") means the article does not directly head the plural — the token
    ///     right after "a"/"an" is then not tagged NounPl, so the check never fires.
    ///
    /// Returns `(issue, suggestion)`; reject-only, like the sibling checks. The
    /// suggested fix drops the article, yielding a grammatical bare plural.
    fn check_det_noun_number(words: &[String], tags: &[WordType]) -> Option<(String, Option<String>)> {
        for i in 0..words.len().saturating_sub(1) {
            let art = words[i].to_lowercase();
            if art != "a" && art != "an" {
                continue;
            }
            if !matches!(tags[i], WordType::Determiner) {
                continue;
            }
            if !matches!(tags[i + 1], WordType::NounPl) {
                continue;
            }
            let head = words[i + 1].to_lowercase();
            // Invariant / uncountable nouns that legitimately take "a".
            if crate::lexicon::takes_no_regular_plural(&head) {
                continue;
            }
            // Collective irregular plurals with a distinct SINGULAR count sense:
            // "a people" (a nation — "we, as a people"), "a folk". (Unlike "a
            // persons", which stays a reject.) "people" is the plural of "person"
            // and tags NounPl, so it needs an explicit exemption here.
            if matches!(head.as_str(), "people" | "folk") {
                continue;
            }
            // Premodifier, not the head: "a police officer", "a sports car".
            if matches!(tags.get(i + 2), Some(WordType::NounSg) | Some(WordType::NounPl)) {
                continue;
            }
            let mut fixed = words.to_vec();
            fixed.remove(i);
            return Some((
                format!("singular article '{art}' on plural noun '{head}' — drop the article or use the singular"),
                Some(Self::recapitalize(&fixed)),
            ));
        }
        None
    }

    /// A manner-of-action adverb cannot premodify a predicate adjective:
    /// "My editor is gently bad", "The soup was loudly hot". Only degree
    /// ("very bad"), affirmation ("truly bad") and viewpoint ("politically
    /// untenable") adverbs may sit in that slot — see
    /// `lexicon::adverbs::category::is_manner_only`, which answers `false` for
    /// all three of those classes and for any adverb it has no opinion about.
    ///
    /// Restricted to the POST-COPULAR position on purpose. Attributive
    /// premodification inside an NP is a different construction with much freer
    /// usage ("a carefully worded reply"), and the corpus shows the adverb there
    /// is usually modifying a participle, not the head adjective. Requiring a
    /// copula keeps the check on the one shape that is reliably ungrammatical.
    ///
    /// Cost of this rule was measured before it was written:
    /// `examples/probe_adv_adj.rs` sweeps every Adverb+Adjective bigram in the
    /// prose corpus and reports which ones the rule would reject. It rejects
    /// ZERO real corpus sentences. If you widen the rule, re-run that probe —
    /// the first draft ("only degree adverbs may premodify") would have broken
    /// 24 of them ("physically tired", "politically untenable", "legally free").
    fn check_manner_adverb_predicate(
        words: &[String],
        tags: &[WordType],
    ) -> Option<(String, Option<String>)> {
        for i in 1..words.len().saturating_sub(1) {
            if !matches!(tags[i], WordType::Adverb) {
                continue;
            }
            if !matches!(tags[i + 1], WordType::Adjective) {
                continue;
            }
            // Must be the predicate of a copula: be/seem/become + ADV + ADJ.
            // Skip back over any other adverbs ("is not gently bad").
            let mut k = i;
            while k > 0
                && (matches!(tags[k - 1], WordType::Adverb)
                    || matches!(words[k - 1].to_lowercase().as_str(), "not" | "never"))
            {
                k -= 1;
            }
            if k == 0 {
                continue;
            }
            let prev = words[k - 1].to_lowercase();
            let is_copula = matches!(tags[k - 1], WordType::VerbBe)
                || matches!(
                    prev.as_str(),
                    "seems" | "seem" | "seemed" | "becomes" | "become" | "became"
                        | "looks" | "look" | "looked" | "feels" | "feel" | "felt"
                        | "remains" | "remain" | "remained" | "appears" | "appear"
                        | "appeared" | "stays" | "stay" | "stayed"
                );
            if !is_copula {
                continue;
            }
            let adv = words[i].to_lowercase();
            if !crate::lexicon::adverbs::category::is_manner_only(&adv) {
                continue;
            }
            let mut fixed = words.to_vec();
            fixed.remove(i);
            return Some((
                format!(
                    "manner adverb '{adv}' cannot modify the adjective '{}' — \
                     use a degree adverb (very, extremely) or drop it",
                    words[i + 1].to_lowercase()
                ),
                Some(Self::recapitalize(&fixed)),
            ));
        }
        None
    }

    /// Coordinated predicates share the subject, so the second conjunct's finite
    /// verb must agree with it: "Her donkey plays my tune and CHANGE a table."
    /// and "The cat sleeps and OPEN the door." are rejected.
    ///
    /// This check only became possible once resolver rule 5 stopped mis-tagging
    /// the second conjunct's verb as a noun. Before that the tail read as a noun
    /// phrase, there was no verb to disagree with anything, and every
    /// agreement-side fix attempted against these sentences failed for that
    /// reason.
    ///
    /// Guards:
    ///   - a shared modal/auxiliary licenses the bare base form for any subject
    ///     ("suffering can educate and transform"), so an Auxiliary anywhere
    ///     before the coordinator disables the check;
    ///   - past tense carries no agreement, so only VerbSg/VerbPl are judged;
    ///   - a second conjunct with its OWN subject is not this construction, and
    ///     is excluded implicitly — the token after the coordinator would be a
    ///     determiner or pronoun rather than a finite verb.
    fn check_coordinated_verb_agreement(
        words: &[String],
        tags: &[WordType],
    ) -> Option<(String, Option<String>)> {
        // Locate the subject and the first finite verb.
        let mut subject_i = None;
        let mut first_verb_i = None;
        for (i, t) in tags.iter().enumerate() {
            match t {
                WordType::NounSg
                | WordType::NounPl
                | WordType::ProperNoun
                | WordType::PronounSubj
                | WordType::PronounSg3
                    if subject_i.is_none() =>
                {
                    subject_i = Some(i)
                }
                WordType::VerbSg | WordType::VerbPl if subject_i.is_some() => {
                    first_verb_i = Some(i);
                    break;
                }
                // Anything else that can carry the predicate means this is not
                // the simple shape this check understands.
                WordType::VerbPast | WordType::VerbBe | WordType::Auxiliary => return None,
                _ => {}
            }
        }
        let (subject_i, first_verb_i) = (subject_i?, first_verb_i?);

        let subject_is_3sg = matches!(
            tags[subject_i],
            WordType::NounSg | WordType::ProperNoun | WordType::PronounSg3
        ) || matches!(words[subject_i].to_lowercase().as_str(), "he" | "she" | "it");

        for i in first_verb_i + 1..words.len().saturating_sub(1) {
            if !matches!(tags[i], WordType::Conjunction)
                || !matches!(words[i].as_str(), "and" | "or" | "but" | "nor")
            {
                continue;
            }
            // A shared modal licenses the base form regardless of the subject.
            if tags[..i]
                .iter()
                .any(|t| matches!(t, WordType::Auxiliary))
            {
                return None;
            }
            // Require the conjunct to have its OWN object, i.e. a determiner
            // right after the verb — the same signal resolver rule 5 uses to
            // separate a coordinated VP from a coordinated NP. Without it this
            // fires on an NP list whose member is a noun/verb homograph: in
            // "people want some suits AND DRESSES and shoes", "dresses" tags
            // VerbSg and was wrongly read as a disagreeing second predicate.
            // That was a real corpus sentence.
            if !matches!(tags.get(i + 2), Some(WordType::Determiner)) {
                continue;
            }
            let (bad, want) = match tags[i + 1] {
                WordType::VerbPl if subject_is_3sg => (true, "singular"),
                WordType::VerbSg if !subject_is_3sg => (true, "plural"),
                _ => (false, ""),
            };
            if bad {
                return Some((
                    format!(
                        "'{}' does not agree with the subject '{}' — a coordinated \
                         predicate shares the subject, so it needs the {want} form",
                        words[i + 1].to_lowercase(),
                        words[subject_i].to_lowercase()
                    ),
                    None,
                ));
            }
        }
        None
    }

    /// Stative verbs resist the progressive: "He is knowing the answer.", "She
    /// is owning a car.", "They were loving this book." are rejected in favour
    /// of the simple tenses ("he knows", "she owns", "they loved").
    ///
    /// The class is dangerous because so many stative verbs have a second,
    /// DYNAMIC sense where the progressive is fine — "I'm having lunch" (have =
    /// experience), "I'm seeing her" (see = meet), "I'm tasting the soup",
    /// "I'm thinking about it", "she's appearing on stage", "he's weighing the
    /// options". Every one of those is deliberately absent from the list below.
    /// `examples/probe_stative.rs` priced the choice against the prose corpus:
    /// the verbs kept here have ZERO corpus progressives, while the two hits it
    /// did find ("have been feeling pain", "I was looking down") are exactly the
    /// dynamic senses, so "feel" and "look" are excluded.
    ///
    /// The emotion verbs (love, hate, like, want, need) are included: the
    /// colloquial "I'm loving it" is a marked, non-standard usage, and rejecting
    /// it is consistent with how this engine already treats "I seen it" and
    /// "He did not went home".
    fn check_stative_progressive(
        words: &[String],
        tags: &[WordType],
    ) -> Option<(String, Option<String>)> {
        /// -ing forms, stored directly rather than lemmatised — the mapping back
        /// to a base ("preferring" -> "prefer") is exactly the sort of thing that
        /// silently misfires, and the list is short enough to spell out.
        const STATIVE_ING: &[(&str, &str)] = &[
            ("knowing", "know"), ("believing", "believe"),
            ("understanding", "understand"), ("owning", "own"),
            ("possessing", "possess"), ("belonging", "belong"),
            ("consisting", "consist"), ("containing", "contain"),
            ("resembling", "resemble"), ("deserving", "deserve"),
            ("comprising", "comprise"), ("entailing", "entail"),
            ("preferring", "prefer"), ("loving", "love"), ("hating", "hate"),
            ("liking", "like"), ("wanting", "want"), ("needing", "need"),
        ];

        for i in 1..words.len() {
            if !matches!(tags[i], WordType::VerbIng) {
                continue;
            }
            let Some((_, base)) = STATIVE_ING
                .iter()
                .find(|(ing, _)| *ing == words[i].to_lowercase())
            else {
                continue;
            };
            // A genuine progressive: a be-form governs the -ing, possibly across
            // an adverb ("is not knowing", "was always wanting").
            let mut k = i;
            while k > 0 && matches!(tags[k - 1], WordType::Adverb) {
                k -= 1;
            }
            if k == 0 {
                continue;
            }
            if !matches!(
                words[k - 1].to_lowercase().as_str(),
                "is" | "am" | "are" | "was" | "were" | "be" | "been" | "being"
            ) {
                continue;
            }
            // GERUND PREDICATE NOMINAL, not a progressive: "The trick is owning
            // the land.", "The problem is knowing when to stop." Structurally
            // identical to the real thing apart from the subject, so restrict to
            // subjects that cannot head that construction — a pronoun or a
            // plural noun. A singular noun subject is genuinely ambiguous and is
            // left alone.
            let subject_ok = k >= 2
                && matches!(
                    tags[k - 2],
                    WordType::PronounSubj | WordType::PronounSg3 | WordType::NounPl
                );
            if !subject_ok {
                continue;
            }
            // "are knowing WHEN to stop" is a gerund complement too.
            if matches!(tags.get(i + 1), Some(WordType::QuestionWord)) {
                continue;
            }
            return Some((
                format!(
                    "'{}' is a state, not an action — use the simple tense \
                     ('{base}s'/'{base}d'), not the progressive",
                    words[i].to_lowercase()
                ),
                None,
            ));
        }
        None
    }

    /// True when `word` is a comparative adjective/adverb form — a listed
    /// irregular or inflected form ("better", "taller"), the analytic degree
    /// words ("more"/"less"), or a productive "-er" whose stem the lexicon knows
    /// as an adjective ("humid" -> "humider" is not a word, but "wild" ->
    /// "wilder" is).
    fn is_comparative_form(&self, word: &str) -> bool {
        let w = word.to_lowercase();
        if COMPARATIVE_FORMS.contains(&w.as_str()) {
            return true;
        }
        if matches!(w.as_str(), "more" | "less") {
            return true;
        }
        // Productive -er, checked against the lexicon so a bare noun ending in
        // "-er" ("teacher", "water") is not mistaken for a comparative.
        if let Some(stem) = w.strip_suffix("er") {
            if stem.len() >= 3
                && !self.lexicon.has_type(&w, &WordType::NounSg)
                && (self.lexicon.has_type(stem, &WordType::Adjective)
                    || self
                        .lexicon
                        .has_type(&format!("{stem}e"), &WordType::Adjective))
            {
                return true;
            }
        }
        false
    }

    /// The verbless proportional correlative is "the COMPARATIVE the
    /// COMPARATIVE" — "The taller the better", "The more the merrier". Its
    /// pattern is written over bare POS slots (Determiner + Adjective +
    /// Determiner + Noun/Adjective), which cannot express "must be a
    /// comparative", so it also swallowed "The happy the dog.", "The red the
    /// house.", "The humid the climate."
    ///
    /// Requiring only the FIRST half to be comparative is deliberate: it is
    /// enough to reject every seed, and it leaves the second half free for the
    /// shapes that tag as something other than a plain adjective ("The sooner
    /// the better", where "sooner" resolves Adverb).
    fn check_the_the_correlative(
        &self,
        words: &[String],
        tags: &[WordType],
    ) -> Option<(String, Option<String>)> {
        // Only the four-token verbless form; the finite-clause variants carry a
        // verb and are not at risk.
        if words.len() != 4 {
            return None;
        }
        if words[0].to_lowercase() != "the" || words[2].to_lowercase() != "the" {
            return None;
        }
        if !matches!(tags[0], WordType::Determiner) || !matches!(tags[2], WordType::Determiner) {
            return None;
        }
        if !matches!(tags[1], WordType::Adjective) {
            return None;
        }
        if !matches!(tags[3], WordType::NounSg | WordType::NounPl | WordType::Adjective) {
            return None;
        }
        if self.is_comparative_form(&words[1]) {
            return None;
        }
        Some((
            format!(
                "'the {} the …' needs a comparative — the proportional \
                 correlative compares two things (the tall*er* the better)",
                words[1].to_lowercase()
            ),
            None,
        ))
    }

    /// A NEGATED do-form operator requires a main verb: "He did not the bread.",
    /// "She does not the book.", "They do not the work." are rejected. Without
    /// this, "did"/"not" fill the VerbPast+Adverb slots of an unrelated
    /// phasal-verb pattern and the string validates with no predicate at all.
    ///
    /// Restricted to the NEGATED operator on purpose, because "do" is equally an
    /// ordinary lexical verb — "he did the work", "she does the dishes" are
    /// perfectly good and have exactly this shape minus the "not". Requiring the
    /// negator is what separates the operator use from the lexical one.
    ///
    /// Two shapes must still pass, and both are covered by the scan:
    ///   - ellipsis, where nothing follows at all ("He did not.")
    ///   - subject-auxiliary inversion, where the subject sits between the
    ///     operator and the verb ("Did he not eat the bread?")
    fn check_do_support_main_verb(
        words: &[String],
        tags: &[WordType],
    ) -> Option<(String, Option<String>)> {
        for i in 0..words.len() {
            if !matches!(words[i].to_lowercase().as_str(), "do" | "does" | "did") {
                continue;
            }
            let mut j = i + 1;
            let mut negated = false;
            let mut subject_skipped = false;
            // Skip the inverted subject, then any adverbs/negators. The subject
            // may sit on EITHER side of the negator: "Did he not eat?" puts it
            // first, but the far commoner contracted form "Don't you want to
            // see?" expands to [do, not, you, want] and puts it second. Only the
            // first order was handled, so every "Don't you …?" was reported as a
            // do-operator with no main verb — with the subject named as the
            // culprit ("'you' is not one"), which is the tell.
            let skip_subject = |j: &mut usize, skipped: &mut bool| {
                if !*skipped
                    && matches!(
                        tags.get(*j),
                        Some(WordType::PronounSubj) | Some(WordType::PronounSg3)
                    )
                {
                    *j += 1;
                    *skipped = true;
                }
            };
            skip_subject(&mut j, &mut subject_skipped);
            while j < words.len() {
                let w = words[j].to_lowercase();
                if matches!(w.as_str(), "not" | "never") {
                    negated = true;
                    j += 1;
                } else if matches!(tags[j], WordType::Adverb) {
                    // "n't" expands to "not", but a plain adverb may also carry
                    // the negation ("hardly", "scarcely").
                    if matches!(w.as_str(), "hardly" | "scarcely" | "barely") {
                        negated = true;
                    }
                    j += 1;
                } else {
                    // The subject may follow the negator instead of preceding
                    // it; take it here if it has not been taken already.
                    let before = j;
                    skip_subject(&mut j, &mut subject_skipped);
                    if j == before {
                        break;
                    }
                }
            }
            if !negated {
                continue; // lexical "do", or a plain question — not our business
            }
            if j >= words.len() {
                continue; // ellipsis: "He did not."
            }
            if matches!(tags[j], WordType::VerbPl | WordType::VerbBase) {
                continue; // the main verb is there
            }
            if words[j].eq_ignore_ascii_case("be") {
                continue; // "do not be late": the bare copula ("do not is" still fails)
            }
            // A coordinator or another clause boundary is ellipsis too
            // ("he did not, but she did").
            if matches!(tags[j], WordType::Conjunction) {
                continue;
            }
            let op = words[i].to_lowercase();
            return Some((
                format!(
                    "'{op} not' needs a main verb — '{}' is not one",
                    words[j].to_lowercase()
                ),
                None,
            ));
        }
        None
    }

    /// Perfect aspect requires the past participle, not the simple past: "I have
    /// saw", "she has went", "they had ate" are rejected (seen / gone / eaten).
    /// Fires only when "have"/"has"/"had" is followed — past any "not"/"never" or
    /// adverb — by an irregular SIMPLE-PAST-ONLY form (see
    /// `lexicon::is_simple_past_only`), so a correct perfect ("have seen") or a
    /// possessive "have" + noun is never touched. Reject-only, like the siblings.
    fn check_perfect_participle(words: &[String], tags: &[WordType]) -> Option<(String, Option<String>)> {
        for i in 0..words.len() {
            if !matches!(words[i].to_lowercase().as_str(), "have" | "has" | "had") {
                continue;
            }
            let mut j = i + 1;
            while j < words.len()
                && (matches!(tags[j], WordType::Adverb)
                    || matches!(words[j].to_lowercase().as_str(), "not" | "never"))
            {
                j += 1;
            }
            if j >= words.len() {
                continue;
            }
            let form = words[j].to_lowercase();
            if !crate::lexicon::is_simple_past_only(&form) {
                continue;
            }
            // "have got" / "has got" / "'ve got" is a standard idiom (possession
            // and the "have got to" obligation sense); "got" is an accepted
            // participle, so never demand "gotten".
            if form == "got" {
                continue;
            }
            let part = crate::lexicon::participle_of_past(&form);
            let suggestion = part.map(|p| {
                let mut fixed = words.to_vec();
                fixed[j] = p.to_string();
                Self::recapitalize(&fixed)
            });
            let msg = match part {
                Some(p) => format!("perfect tense needs the past participle '{p}', not the simple past '{form}'"),
                None => format!("perfect tense needs a past participle, not the simple past '{form}'"),
            };
            return Some((msg, suggestion));
        }
        None
    }

    /// A bare past participle standing as a finite past-tense verb: "I seen it",
    /// "she gone home", "they done it". A participle-only form (seen / gone /
    /// eaten / done / begun — see `lexicon::is_participle_only`) needs a perfect
    /// or passive auxiliary. Restricted to a PRONOUN subject directly before the
    /// participle (past any adverb / "not"), with no auxiliary between — this
    /// nails the error while staying clear of reduced relatives ("the book seen
    /// by many is old"), which never place a subject pronoun there. Reject-only.
    fn check_bare_participle_past(words: &[String], tags: &[WordType]) -> Option<(String, Option<String>)> {
        const SUBJ_PRON: &[&str] = &["i", "he", "she", "we", "they", "you", "it"];
        const BE_HAVE_AUX: &[&str] = &[
            "have", "has", "had", "is", "are", "was", "were", "am", "be", "been", "being",
        ];
        for i in 0..words.len() {
            if !matches!(tags[i], WordType::VerbPast) {
                continue;
            }
            let form = words[i].to_lowercase();
            if !crate::lexicon::is_participle_only(&form) {
                continue;
            }
            let mut k = i;
            while k > 0
                && (matches!(tags[k - 1], WordType::Adverb)
                    || matches!(words[k - 1].to_lowercase().as_str(), "not" | "never"))
            {
                k -= 1;
            }
            if k == 0 {
                continue;
            }
            let prev = words[k - 1].to_lowercase();
            // A perfect/passive auxiliary before it makes it grammatical.
            if BE_HAVE_AUX.contains(&prev.as_str()) {
                continue;
            }
            // Only a subject pronoun triggers the reject (reduced-relative safety).
            if !(SUBJ_PRON.contains(&prev.as_str()) || matches!(tags[k - 1], WordType::PronounSubj)) {
                continue;
            }
            // Subject-auxiliary inversion: "Never have I seen ...", "Rarely had
            // she gone" — the perfect/be auxiliary sits BEFORE the inverted
            // subject pronoun, so the participle is licensed after all.
            if k >= 2 && BE_HAVE_AUX.contains(&words[k - 2].to_lowercase().as_str()) {
                continue;
            }
            let past = crate::lexicon::past_of_participle(&form);
            let suggestion = past.map(|p| {
                let mut fixed = words.to_vec();
                fixed[i] = p.to_string();
                Self::recapitalize(&fixed)
            });
            let msg = match past {
                Some(p) => format!("past participle '{form}' needs an auxiliary — use the simple past '{p}' or 'have {form}'"),
                None => format!("past participle '{form}' needs an auxiliary (a form of have or be)"),
            };
            return Some((msg, suggestion));
        }
        None
    }

    /// The two positions `check_bare_participle_past` leaves open for a
    /// participle-only form (gone, seen, eaten, taken — never a finite verb):
    ///
    /// * after a LEXICAL verb, across `not`/`never`/one adverb: "He walked
    ///   gone home.", "I would want gone.", "She wants not seen it." — these
    ///   rode perfect patterns that name has/have/had by TAG. Licensed after
    ///   have/be/get, a linking or depictive verb ("It became known", "She
    ///   lay hidden", "It went unseen" is not participle-only anyway) and
    ///   causative make ("made known"); and an ATTRIBUTIVE participle before
    ///   a noun ("saw stolen goods", "found hidden treasure") is a modifier
    ///   — except gone/been, which are never attributive here.
    /// * after a noun/verb homograph the resolver read as a compound noun,
    ///   when the participle is then the clause's only verb: "The boy wants
    ///   eaten the cake." (wants -> NounPl). Only when a noun precedes the
    ///   homograph (so "Job done." is untouched), no comma is present (an
    ///   absolute phrase: "The work done, he left."), and no other finite
    ///   verb is anywhere in the sentence.
    fn check_participle_without_auxiliary(&self, words: &[String], tags: &[WordType]) -> Option<(String, Option<String>)> {
        use WordType::*;
        const LICENSORS: &[&str] = &[
            "have", "has", "had", "having", "be", "is", "are", "was", "were", "am", "been", "being",
            "get", "gets", "got", "gotten", "getting",
            "seem", "seems", "seemed", "look", "looks", "looked", "appear", "appears", "appeared",
            "feel", "feels", "felt", "sound", "sounds", "sounded", "become", "becomes", "became",
            "remain", "remains", "remained", "stay", "stays", "stayed", "keep", "keeps", "kept",
            "go", "goes", "went", "come", "comes", "came", "grow", "grows", "grew",
            "prove", "proves", "proved", "turn", "turns", "turned", "lie", "lies", "lay",
            "sit", "sits", "sat", "stand", "stands", "stood", "leave", "leaves", "left",
            "make", "makes", "made", "let", "lets",
        ];
        let n = words.len();
        for i in 1..n {
            let form = words[i].to_lowercase();
            if !crate::lexicon::is_participle_only(&form) {
                continue;
            }
            let mut k = i;
            while k > 0 && (tags[k - 1] == Adverb || matches!(words[k - 1].as_str(), "not" | "never")) {
                k -= 1;
            }
            if k == 0 {
                continue;
            }
            let prev = words[k - 1].to_lowercase();
            if LICENSORS.contains(&prev.as_str()) {
                continue;
            }
            // An attributive participle: "saw STOLEN goods".
            let mut m = i + 1;
            while matches!(tags.get(m), Some(Adjective)) {
                m += 1;
            }
            if !matches!(form.as_str(), "gone" | "been")
                && matches!(tags.get(m), Some(NounSg | NounPl))
            {
                continue;
            }
            let lexical = matches!(tags[k - 1], VerbPl | VerbSg | VerbPast | VerbBase);
            let compound = matches!(tags[k - 1], NounSg | NounPl)
                && k >= 2
                && matches!(tags[k - 2], NounSg | NounPl)
                && (self.lexicon.has_type(&prev, &VerbSg) || self.lexicon.has_type(&prev, &VerbPl))
                && tags[..k - 1].iter().all(|t| matches!(t, Determiner | Adjective | NounSg | NounPl))
                && !tags.iter().enumerate().any(|(j, t)| {
                    j != i
                        && (matches!(t, VerbSg | VerbPl | VerbBe | Auxiliary)
                            || (*t == VerbPast && !crate::lexicon::is_participle_only(&words[j])))
                })
                && !(0..n).any(|j| crate::lexicon::comma_after(j, n));
            if !lexical && !compound {
                continue;
            }
            return Some((
                format!("'{prev} {form}' — the participle '{form}' needs an auxiliary (have, be or get) before it"),
                None,
            ));
        }
        None
    }

    /// Detect a double comparative/superlative: "more taller", "most fastest",
    /// "less bigger", "more better". Matched against an explicit list of
    /// frequent inflected forms rather than an -er/-est suffix heuristic, so
    /// base adjectives that merely end in -er/-est ("eager", "honest",
    /// "clever") can never misfire.
    ///
    /// Returns `(issue, suggestion)`; reject-only, like the sibling checks.
    fn check_double_comparative(words: &[String], _tags: &[WordType]) -> Option<(String, Option<String>)> {
        use self::{COMPARATIVE_FORMS as COMPARATIVES, SUPERLATIVE_FORMS as SUPERLATIVES};
        for i in 0..words.len().saturating_sub(1) {
            let w1 = words[i].to_lowercase();
            let w2 = words[i + 1].to_lowercase();
            let doubled = match w1.as_str() {
                "more" | "less" => COMPARATIVES.contains(&w2.as_str()),
                "most" | "least" => SUPERLATIVES.contains(&w2.as_str()),
                _ => false,
            };
            if doubled {
                let mut fixed = words.to_vec();
                fixed.remove(i);
                return Some((
                    format!("double comparative '{w1} {w2}' — '{w2}' is already inflected"),
                    Some(Self::recapitalize(&fixed)),
                ));
            }
        }
        None
    }

    /// Detect an object pronoun in sentence-initial subject position followed
    /// by a finite verb: "him walked to the store", "me saw the dog" (should
    /// be "he" / "I"). "her"/"it"/"you" are ambiguous (possessive / case-
    /// neutral) and left alone.
    ///
    /// Returns `(issue, suggestion)`; reject-only, like the sibling checks.
    fn check_object_pronoun_subject(words: &[String], tags: &[WordType]) -> Option<(String, Option<String>)> {
        use WordType::*;
        if words.len() < 2 {
            return None;
        }
        if let Some(found) = Self::check_coordinated_object_pronoun_subject(words, tags) {
            return Some(found);
        }
        let corrected = match words[0].to_lowercase().as_str() {
            "me" => "I",
            "him" => "he",
            "us" => "we",
            "them" => "they",
            _ => return None,
        };
        // The next content token (one adverb allowed) must be a finite verb.
        let mut j = 1;
        if j < tags.len() && tags[j] == Adverb {
            j += 1;
        }
        if j >= tags.len()
            || !matches!(tags[j], VerbSg | VerbPl | VerbPast | VerbBe | Auxiliary)
        {
            return None;
        }
        let mut fixed = words.to_vec();
        fixed[0] = corrected.to_string();
        Some((
            format!(
                "'{}' is an object pronoun used as the subject — use '{corrected}'",
                words[0].to_lowercase()
            ),
            Some(Self::recapitalize(&fixed)),
        ))
    }

    /// "Each of the students have a book" — after "each of" / "one of" the
    /// verb agrees with EACH / ONE, which is singular, not with the plural noun
    /// beside it. Fires only when the partitive opens a clause and nothing but
    /// noun-phrase material sits before the verb, so a new clause ("He told
    /// each of the boys they were late") or a relative ("one of the students
    /// who have …") is never read as its predicate.
    fn check_partitive_agreement(words: &[String], tags: &[WordType]) -> Option<(String, Option<String>)> {
        use WordType::*;
        for i in 0..words.len().saturating_sub(3) {
            let q = words[i].to_lowercase();
            // The plural twin: "Some of you HAS come", "Most of the men IS".
            // Here the verb agrees with the noun phrase after "of", so only a
            // PLURAL one is judged ("All of the cake is gone" is right), and
            // none/any are left alone — either number is English after them.
            let plural_q = matches!(q.as_str(), "some" | "many" | "most" | "several" | "few" | "both" | "all");
            if !(matches!(q.as_str(), "each" | "one") || plural_q) || words[i + 1].to_lowercase() != "of" {
                continue;
            }
            if i > 0 && !matches!(tags[i - 1], Conjunction | Adverb) {
                continue;
            }
            let mut j = i + 2;
            while j < tags.len()
                && matches!(tags[j], Determiner | Adjective | NounSg | NounPl | ProperNoun
                    | Number | Ordinal | PronounObj | Apostrophe)
            {
                j += 1;
            }
            if j == i + 2 || j >= tags.len() {
                continue;
            }
            let verb = words[j].to_lowercase();
            if plural_q {
                let last = words[j - 1].to_lowercase();
                let plural_np = tags[j - 1] == NounPl
                    || matches!(last.as_str(), "us" | "you" | "them" | "these" | "those");
                if !plural_np {
                    continue;
                }
                let corrected = match verb.as_str() {
                    "has" => "have",
                    "is" => "are",
                    "was" => "were",
                    "does" => "do",
                    _ if tags[j] == VerbSg => "",
                    _ => continue,
                };
                let suggestion = (!corrected.is_empty()).then(|| {
                    let mut fixed = words.to_vec();
                    fixed[j] = corrected.to_string();
                    Self::recapitalize(&fixed)
                });
                return Some((
                    format!("'{q} of {last}' is plural — '{verb}' needs the plural verb"),
                    suggestion,
                ));
            }
            let corrected = match verb.as_str() {
                "have" => "has",
                "are" => "is",
                "were" => "was",
                "do" => "does",
                _ if tags[j] == VerbPl => "",
                _ => continue,
            };
            let suggestion = (!corrected.is_empty()).then(|| {
                let mut fixed = words.to_vec();
                fixed[j] = corrected.to_string();
                Self::recapitalize(&fixed)
            });
            return Some((
                format!("'{q} of …' takes a singular verb — '{verb}' agrees with the plural noun instead"),
                suggestion,
            ));
        }
        None
    }

    /// "Ask he to leave." / "Tell she to wait." / "Ask he." — an imperative's
    /// object is in object case. Older patterns ("Suffice it to say",
    /// `error_are_i`) waved these through on shape. An operator opening the
    /// sentence is an INVERSION ("Do they know", "Have we met"), never an
    /// imperative, so auxiliaries and do/be/have are skipped.
    fn check_imperative_subject_pronoun_object(words: &[String], tags: &[WordType]) -> Option<(String, Option<String>)> {
        use WordType::*;
        if words.len() < 2 || !matches!(tags[0], VerbPl | VerbBase) {
            return None;
        }
        if matches!(words[0].to_lowercase().as_str(),
            "do" | "does" | "did" | "have" | "has" | "had" | "be" | "let" | "suffice")
        {
            return None;
        }
        let corrected = match words[1].to_lowercase().as_str() {
            "he" => "him",
            "she" => "her",
            "we" => "us",
            "they" => "them",
            "i" => "me",
            _ => return None,
        };
        // A verb right after the pronoun makes it a clause subject ("Say they
        // came"); the object reading needs "to", a noun phrase, or the end.
        if words.len() > 2 && matches!(tags[2], VerbPast | VerbSg | VerbPl | VerbBe | Auxiliary) {
            return None;
        }
        let mut fixed = words.to_vec();
        fixed[1] = corrected.to_string();
        Some((
            format!("'{}' is a subject pronoun used as the object — use '{corrected}'", words[1].to_lowercase()),
            Some(Self::recapitalize(&fixed)),
        ))
    }

    /// "The informations are wrong." — an uncountable noun has no plural, so
    /// its -s form is a known mistake, not an unfamiliar word. Only a token the
    /// lexicon could not tag otherwise (a real verb form like "researches"
    /// keeps its reading and never reaches here).
    fn check_uncountable_plural(&self, words: &[String], tags: &[WordType]) -> Option<(String, Option<String>)> {
        for (i, w) in words.iter().enumerate() {
            if tags[i] != WordType::Unknown {
                continue;
            }
            let Some(sg) = crate::lexicon::nouns::uncountable_singular_of(w) else { continue };
            if !self.lexicon.has_type(sg, &WordType::NounSg) {
                continue;
            }
            let mut fixed = words.to_vec();
            fixed[i] = sg.to_string();
            // The verb agreed with the plural; the singular needs its own.
            if let Some(next) = fixed.get_mut(i + 1) {
                let sg_verb = match next.as_str() { "are" => "is", "were" => "was", "have" => "has", _ => "" };
                if !sg_verb.is_empty() {
                    *next = sg_verb.to_string();
                }
            }
            return Some((
                format!("'{sg}' is uncountable and has no plural — use '{sg}'"),
                Some(Self::recapitalize(&fixed)),
            ));
        }
        None
    }

    /// The coordinated twin: "Me and him went to the park", "Him and I left",
    /// "Her and John arrived". Both conjuncts are the subject, so an object
    /// pronoun in either is the wrong case. In coordination `her` qualifies
    /// too — it cannot be a possessive with no noun after it. The suggestion
    /// corrects each pronoun and puts "I" last ("He and I went …").
    fn check_coordinated_object_pronoun_subject(
        words: &[String],
        tags: &[WordType],
    ) -> Option<(String, Option<String>)> {
        use WordType::*;
        if let Some(found) = Self::check_coordinated_object_pronoun_np(words, tags) {
            return Some(found);
        }
        if words.len() < 4 || !matches!(words[1].to_lowercase().as_str(), "and" | "or") {
            return None;
        }
        if !matches!(tags[3], VerbSg | VerbPl | VerbPast | VerbBe | Auxiliary) {
            return None;
        }
        let subject_case = |w: &str| match w {
            "me" => Some("I"),
            "him" => Some("he"),
            "her" => Some("she"),
            "us" => Some("we"),
            "them" => Some("they"),
            _ => None,
        };
        let (a, b) = (words[0].to_lowercase(), words[2].to_lowercase());
        let wrong = [&a, &b].into_iter().find(|w| subject_case(w).is_some())?.clone();
        // The other conjunct must be a subject itself: a name, a noun, or a
        // pronoun in either case.
        let fix = |w: &str, i: usize| -> String {
            match subject_case(w) {
                Some(s) => s.to_string(),
                None if w == "i" => "I".to_string(),
                // A name keeps its capital mid-sentence ("He and Ann").
                None if tags[i] == ProperNoun => {
                    let mut c = words[i].chars();
                    c.next().map(|f| f.to_uppercase().chain(c).collect()).unwrap_or_default()
                }
                None => words[i].clone(),
            }
        };
        let (mut first, mut second) = (fix(&a, 0), fix(&b, 2));
        if first == "I" {
            std::mem::swap(&mut first, &mut second);
        }
        let mut fixed = vec![first, words[1].to_lowercase(), second];
        fixed.extend_from_slice(&words[3..]);
        Self::agree_with_and(&mut fixed, tags, 3, words[1].eq_ignore_ascii_case("and"));
        Some((
            format!(
                "'{wrong}' is an object pronoun used as part of the subject — use '{}'",
                subject_case(&wrong).unwrap_or("the subject form")
            ),
            Some(Self::recapitalize(&fixed)),
        ))
    }

    /// "Their going to the park tomorrow." — their/there for they're. A
    /// possessive + gerund is English when the clause has its own verb
    /// ("Their going away was sad."), so only a clause with NO other finite
    /// verb is judged. It rejected before, but with no reason given.
    fn check_their_theyre(words: &[String], tags: &[WordType]) -> Option<(String, Option<String>)> {
        use WordType::*;
        let first = words.first()?.to_lowercase();
        if !matches!(first.as_str(), "their" | "there") || !words.get(1)?.ends_with("ing") {
            return None;
        }
        if tags.iter().skip(2).any(|t| matches!(t, VerbSg | VerbPl | VerbPast | VerbBe | Auxiliary)) {
            return None;
        }
        let mut fixed = words.to_vec();
        fixed[0] = "they're".into();
        Some((
            format!("'{first}' should be 'they're' (they are) before '{}'", words[1]),
            Some(Self::recapitalize(&fixed)),
        ))
    }

    /// "I could of done better." / "She would of come." — "of" is a misheard
    /// "'ve" (have). It rejected with no reason, or validated through the
    /// "ought to" patterns, whose to-slot is any Preposition. A modal, then
    /// "of", then a verb is never English. Runs on a non-match too, so the
    /// reject says why.
    fn check_modal_of(words: &[String], tags: &[WordType]) -> Option<(String, Option<String>)> {
        use WordType::*;
        for i in 1..words.len().saturating_sub(1) {
            if words[i] != "of"
                || !matches!(words[i - 1].as_str(),
                    "could" | "would" | "should" | "must" | "might" | "may" | "will" | "can" | "shall")
                || !matches!(tags[i + 1], VerbPast | VerbPl | VerbBase | VerbSg)
            {
                continue;
            }
            let mut fixed = words.to_vec();
            fixed[i] = "have".into();
            return Some((
                format!("'{} of' should be '{} have' — 'of' here is a misheard 've", words[i - 1], words[i - 1]),
                Some(Self::recapitalize(&fixed)),
            ));
        }
        None
    }

    /// The noun-phrase twin of the check above: "Me and my friends played
    /// soccer." / "My friends and me played soccer." validated, because the
    /// single-word check needs the conjunct to be one word. The noun phrase is
    /// [Det] [Adj]* Noun+ and a finite verb must follow the whole subject.
    /// A subject joined by "and" is PLURAL, so a suggestion that repairs its
    /// case must make the verb agree too: "Me and Priya goes" -> "Priya and
    /// I go", not "Priya and I goes". "or" agrees with its nearer conjunct
    /// and is left alone. `verb_at` indexes the rewrite, whose subject has
    /// the same length as the original's, so `tags` still lines up.
    fn agree_with_and(fixed: &mut [String], tags: &[WordType], verb_at: usize, and: bool) {
        let Some(v) = fixed.get(verb_at).map(|w| w.to_lowercase()) else { return };
        if !and || !(tags.get(verb_at) == Some(&WordType::VerbSg) || matches!(v.as_str(), "is" | "was" | "has" | "does")) {
            return;
        }
        fixed[verb_at] = match v.as_str() {
            "is" => "are".into(),
            "was" => "were".into(),
            "has" => "have".into(),
            "does" => "do".into(),
            w if w.len() > 4 && w.ends_with("ies") => format!("{}y", &w[..w.len() - 3]),
            w if ["ches", "shes", "sses", "xes", "zes", "oes"].iter().any(|e| w.ends_with(e)) => w[..w.len() - 2].to_string(),
            w => w.strip_suffix('s').unwrap_or(w).to_string(),
        };
    }

    fn check_coordinated_object_pronoun_np(words: &[String], tags: &[WordType]) -> Option<(String, Option<String>)> {
        use WordType::*;
        let case = |w: &str| match w {
            "me" => Some("I"),
            "him" => Some("he"),
            "her" => Some("she"),
            "us" => Some("we"),
            "them" => Some("they"),
            _ => None,
        };
        let np = |mut j: usize| -> Option<usize> {
            if tags.get(j) == Some(&Determiner) {
                j += 1;
            }
            while tags.get(j) == Some(&Adjective) {
                j += 1;
            }
            let head = j;
            while matches!(tags.get(j), Some(NounSg | NounPl | ProperNoun)) {
                // A name heads no compound: "Me and Sam WATCHES movies" read
                // "Sam watches" as one noun phrase and suggested "Sam watches
                // and I movy". A full name ("Priya Patel") is still one run.
                if tags[j] == ProperNoun && matches!(tags.get(j + 1), Some(NounSg | NounPl)) {
                    j += 1;
                    break;
                }
                j += 1;
            }
            (j > head).then_some(j)
        };
        let finite = |j: usize| matches!(tags.get(j), Some(VerbSg | VerbPl | VerbPast | VerbBe | Auxiliary));
        let conj = |j: usize| words.get(j).is_some_and(|w| matches!(w.to_lowercase().as_str(), "and" | "or"));
        let low = |j: usize| words[j].to_lowercase();
        let agree = |fixed: &mut Vec<String>, verb_at: usize, and: bool| Self::agree_with_and(fixed, tags, verb_at, and);
        // pronoun + and + NP + verb
        if words.len() >= 4 && case(&low(0)).is_some() && conj(1) {
            if let Some(end) = np(2) {
                if end > 3 && finite(end) {
                    let p = low(0);
                    let right = case(&p)?;
                    let mut fixed: Vec<String> = Vec::new();
                    let np_words: Vec<String> = words[2..end].to_vec();
                    if right == "I" {
                        fixed.extend(np_words);
                        fixed.push(low(1));
                        fixed.push("I".into());
                    } else {
                        fixed.push(right.into());
                        fixed.push(low(1));
                        fixed.extend(np_words);
                    }
                    fixed.extend_from_slice(&words[end..]);
                    // The subject keeps its length (pronoun + and + NP), so
                    // the verb sits at `end` in the rewrite too.
                    agree(&mut fixed, end, low(1) == "and");
                    return Some((
                        format!("'{p}' is an object pronoun used as part of the subject — use '{right}'"),
                        Some(Self::recapitalize(&fixed)),
                    ));
                }
            }
        }
        // NP + and + pronoun + verb
        if let Some(end) = np(0) {
            if end >= 2 && conj(end) && words.len() > end + 2 && finite(end + 2) {
                let p = low(end + 1);
                if let Some(right) = case(&p) {
                    let mut fixed = words.to_vec();
                    fixed[end + 1] = right.to_string();
                    agree(&mut fixed, end + 2, low(end) == "and");
                    return Some((
                        format!("'{p}' is an object pronoun used as part of the subject — use '{right}'"),
                        Some(Self::recapitalize(&fixed)),
                    ));
                }
            }
        }
        None
    }

    /// Detect a personal subject pronoun paired with a finite verb of the wrong
    /// number, anywhere in the sentence — main or embedded clause: "he go to
    /// school", "if he go home", "because they runs", "the book that she write".
    /// Pronoun-only on purpose: noun subjects (notional plurals like "the staff
    /// are") are left to the matcher's agreement walk. An intervening auxiliary
    /// breaks the pair ("he must go" is untouched), and be-forms are handled by
    /// `check_be_agreement`.
    ///
    /// Returns `(issue, suggestion)`; reject-only, like the sibling checks.
    fn check_pronoun_verb_agreement(words: &[String], tags: &[WordType]) -> Option<(String, Option<String>)> {
        use WordType::*;
        for i in 0..words.len() {
            if !matches!(tags[i], PronounSubj | PronounSg3) {
                continue;
            }
            let p = words[i].to_lowercase();
            let third_sg = matches!(p.as_str(), "he" | "she" | "it");
            let non_third = matches!(p.as_str(), "i" | "you" | "we" | "they");
            if !third_sg && !non_third {
                continue;
            }
            // The verb must directly follow the pronoun (adverbs/negators may
            // intervene) — anything else means the pronoun isn't this verb's
            // subject.
            let mut j = i + 1;
            while j < tags.len()
                && (tags[j] == Adverb || matches!(words[j].to_lowercase().as_str(), "not" | "never"))
            {
                j += 1;
            }
            if j >= tags.len() {
                continue;
            }
            // Left context: the nearest non-adverb token before the pronoun.
            let mut k = i;
            let left = loop {
                if k == 0 {
                    break None;
                }
                k -= 1;
                if tags[k] == Adverb || matches!(words[k].to_lowercase().as_str(), "not" | "never") {
                    continue;
                }
                break Some(k);
            };
            // Subject-operator inversion licenses the base form ("will he eat",
            // "rarely does he eat", "little did he know") — skip.
            if let Some(k) = left {
                if matches!(tags[k], Auxiliary | VerbSg | VerbPl | VerbPast | VerbBe) {
                    continue;
                }
            }
            // Mandative/subjunctive clause: "suggest that he eat", "lest he
            // fail", "it is crucial that she leave" take the base form. A NOUN
            // before "that" is a relative clause instead ("the book that she
            // write IS long") — still flagged, unless the that-clause ends the
            // sentence (appositive subjunctive: "on condition that he eat").
            let subjunctive = left.is_some_and(|k| {
                if tags[k] != Conjunction {
                    return false;
                }
                match words[k].to_lowercase().as_str() {
                    "lest" => true,
                    "that" => {
                        let noun_before = k > 0 && matches!(tags[k - 1], NounSg | NounPl);
                        !noun_before
                            || !tags[j + 1..].iter().any(|t| {
                                matches!(t, VerbSg | VerbPl | VerbPast | VerbBe | Auxiliary)
                            })
                    }
                    _ => false,
                }
            });
            let v = words[j].to_lowercase();
            // Semi-modal negation: "he dare not speak", "she need not worry" —
            // bare "dare"/"need" is the modal-like form and takes no -s.
            if matches!(v.as_str(), "dare" | "need")
                && words.get(j + 1).is_some_and(|w| w.to_lowercase() == "not")
            {
                continue;
            }
            let (issue, fixed_verb) = match tags[j] {
                VerbPl | VerbBase if third_sg => {
                    if subjunctive {
                        continue;
                    }
                    (
                        format!("'{p}' takes the third-person singular verb form, not '{v}'"),
                        Self::third_sg_of_base(&v),
                    )
                }
                VerbSg if non_third => (
                    format!("'{p}' takes the plain verb form, not '{v}'"),
                    Self::base_of_3sg(&v),
                ),
                _ => continue,
            };
            let mut fixed = words.to_vec();
            fixed[j] = fixed_verb;
            return Some((issue, Some(Self::recapitalize(&fixed))));
        }
        None
    }

    /// Detect a relative pronoun whose verb disagrees with the antecedent noun:
    /// "the woman who sing is happy", "the man that walk is tall". Only fires
    /// when the noun, the relative pronoun, and a finite verb are adjacent
    /// (adverbs/negators allowed before the verb) — a following subject pronoun
    /// means a complementizer clause ("the book that she wrote"), which is
    /// skipped.
    ///
    /// Returns `(issue, suggestion)`; reject-only, like the sibling checks.
    fn check_relative_agreement(words: &[String], tags: &[WordType]) -> Option<(String, Option<String>)> {
        use WordType::*;
        for i in 1..words.len() {
            if !matches!(words[i].to_lowercase().as_str(), "who" | "which" | "that") {
                continue;
            }
            let ante_sg = match tags[i - 1] {
                NounSg => true,
                NounPl => false,
                _ => continue,
            };
            let mut j = i + 1;
            while j < tags.len()
                && (tags[j] == Adverb || matches!(words[j].to_lowercase().as_str(), "not" | "never"))
            {
                j += 1;
            }
            if j >= tags.len() {
                continue;
            }
            let v = words[j].to_lowercase();
            let (issue, fixed_verb) = match tags[j] {
                VerbPl | VerbBase if ante_sg => (
                    format!(
                        "the relative clause verb '{v}' must agree with its singular antecedent '{}'",
                        words[i - 1].to_lowercase()
                    ),
                    Self::third_sg_of_base(&v),
                ),
                VerbSg if !ante_sg => (
                    format!(
                        "the relative clause verb '{v}' must agree with its plural antecedent '{}'",
                        words[i - 1].to_lowercase()
                    ),
                    Self::base_of_3sg(&v),
                ),
                _ => continue,
            };
            let mut fixed = words.to_vec();
            fixed[j] = fixed_verb;
            return Some((issue, Some(Self::recapitalize(&fixed))));
        }
        None
    }

    /// Best-effort 3rd-person-singular form of a base verb, for a readable
    /// suggestion ("go" → "goes", "try" → "tries", "watch" → "watches").
    fn third_sg_of_base(w: &str) -> String {
        match w {
            "have" => return "has".to_string(),
            "do" => return "does".to_string(),
            _ => {}
        }
        let bytes = w.as_bytes();
        if let Some(stem) = w.strip_suffix('y') {
            let before = stem.as_bytes().last().copied();
            if !matches!(before, Some(b'a') | Some(b'e') | Some(b'i') | Some(b'o') | Some(b'u')) {
                return format!("{stem}ies");
            }
        }
        for suf in ["s", "sh", "ch", "x", "z", "o"] {
            if w.ends_with(suf) && !bytes.is_empty() {
                return format!("{w}es");
            }
        }
        format!("{w}s")
    }

    /// Whether the noun phrase beginning at `start` is headed by a time/measure
    /// noun (used to exempt "wait a minute"-style duration objects).
    fn object_head_is_temporal(words: &[String], tags: &[WordType], start: usize) -> bool {
        const TEMPORAL: &[&str] = &[
            "second", "seconds", "minute", "minutes", "moment", "moments", "hour", "hours",
            "day", "days", "week", "weeks", "month", "months", "year", "years",
            "night", "nights", "morning", "afternoon", "evening", "while", "time",
        ];
        let mut k = start;
        // Skip determiner / adjectives to reach the head noun.
        while k < tags.len() && matches!(tags[k], WordType::Determiner | WordType::Adjective) {
            k += 1;
        }
        k < words.len() && TEMPORAL.contains(&words[k].as_str())
    }

    /// Whether the token at `at` is a bare locative-goal noun ("go home",
    /// "walked downtown"). Unlike the temporal exemption this requires the noun
    /// itself at `at` — a determiner or adjective first means a real NP object
    /// ("go the home" stays flagged).
    fn bare_locative_at(words: &[String], tags: &[WordType], at: usize) -> bool {
        const LOCATIVE: &[&str] = &[
            "home", "downtown", "abroad", "overseas", "upstairs", "downstairs",
            "indoors", "outdoors", "north", "south", "east", "west",
        ];
        matches!(tags[at], WordType::NounSg | WordType::NounPl)
            && LOCATIVE.contains(&words[at].as_str())
    }

    /// Join lowercased words into a sentence with a capitalized first letter.
    fn recapitalize(words: &[String]) -> String {
        let mut s = words.join(" ");
        if let Some(first) = s.get_mut(0..1) {
            first.make_ascii_uppercase();
        }
        s
    }

    /// Check for article errors.
    ///
    /// Takes the TOKENIZED words, not the raw sentence. It used to call
    /// `sentence.split_whitespace()`, which leaves punctuation glued to the
    /// token: `an "hour"` tested `"hour"` (leading quote → consonant sound) and
    /// reported an error, so `An "hour" passed.` was rejected while `An hour
    /// passed.` — same tags — validated. This is the only reject check that fed
    /// off the raw string, and CLAUDE.md's rule applies to it too: anything that
    /// looks at text must see what `validate` sees. See
    /// examples/probe_bughunt.rs, which pins the invariant.
    fn check_article_errors(words: &[String]) -> Vec<String> {
        let mut errors = Vec::new();
        let mut i = 0;

        while i < words.len() {
            let word = words[i].to_lowercase();
            // Dialect decides (an herb / a herb): neither is an error.
            if i + 1 < words.len() && crate::utils::article_is_dialectal(&words[i + 1]) {
                i += 1;
                continue;
            }

            // "a" before vowel sound → ERROR
            if word == "a" && i + 1 < words.len() {
                let next_word = &words[i + 1];
                if Self::starts_with_vowel_sound(next_word) {
                    errors.push(format!("Use 'an' instead of 'a' before '{}'", next_word));
                }
            }

            // "an" before consonant sound → ERROR
            if word == "an" && i + 1 < words.len() {
                let next_word = &words[i + 1];
                if !Self::starts_with_vowel_sound(next_word) {
                    errors.push(format!("Use 'a' instead of 'an' before '{}'", next_word));
                }
            }

            i += 1;
        }
        
        errors
    }
    
    /// Check if a word starts with a vowel sound (for a/an rule).
    ///
    /// Delegates to the one canonical copy in `utils`. This used to be a
    /// hand-maintained duplicate whose u-/eu-/one- exception lists sat below an
    /// early return on the vowel LETTER and so never ran.
    fn starts_with_vowel_sound(word: &str) -> bool {
        crate::utils::starts_with_vowel_sound(word)
    }
    
    /// Validate and return just the result (no details)
    pub fn validate_simple(&self, sentence: &str) -> ValidationResult {
        self.validate(sentence).result
    }
    
    /// Check if a sentence would be valid (simple boolean)
    pub fn is_valid(&self, sentence: &str) -> bool {
        matches!(self.validate(sentence).result, ValidationResult::Valid)
    }
    
    /// Check if a sentence is semantically plausible
    pub fn is_plausible(&self, sentence: &str) -> bool {
        if let Some(ref analyzer) = self.semantic_analyzer {
            analyzer.is_plausible(sentence)
        } else {
            true
        }
    }
    
    /// Get semantic analysis for a sentence
    pub fn analyze_semantics(&self, sentence: &str) -> Option<SemanticResult> {
        if let Some(ref analyzer) = self.semantic_analyzer {
            Some(analyzer.analyze(sentence))
        } else {
            None
        }
    }
    
    /// Get diagnostic information for a sentence
    pub fn diagnose(&self, sentence: &str) -> crate::lexicon::DiagResult {
        let (words, tags) = resolve_like_validator(self.lexicon, sentence);
        self.lexicon.diagnose_tagged(&words, &tags)
    }
    
    /// Get the matched pattern names for a sentence
    pub fn get_matched_patterns(&self, sentence: &str) -> Vec<String> {
        self.validate(sentence).matched_patterns
    }
    
    /// Get the tagged word types for a sentence
    pub fn get_tags(&self, sentence: &str) -> Vec<WordType> {
        self.validate(sentence).tags
    }
    
    /// Validate with full semantic report
    pub fn validate_with_semantics(&self, sentence: &str) -> (ValidationResult, Option<SemanticResult>) {
        let details = self.validate(sentence);
        (details.result, details.semantic)
    }
    
    fn calculate_complexity(&self, words: &[String], tagged: &[WordType]) -> f64 {
        let word_count = words.len() as f64;
        let unique_types = tagged.iter()
            .filter(|t| !matches!(t, WordType::Unknown))
            .collect::<std::collections::HashSet<_>>()
            .len() as f64;
        
        let avg_length: f64 = words.iter()
            .map(|w| w.len() as f64)
            .sum::<f64>() / word_count.max(1.0);
        
        let complexity = (word_count * 0.3) + (unique_types * 0.5) + (avg_length * 0.2);
        complexity.min(10.0).max(0.0)
    }
}
/// The ways to fill an object-gap relative's missing object with a dummy "it".
///
/// The gap sits right AFTER the verb, not at the end of the clause: "the book
/// that I read quickly" is "I read it quickly", and appending the object gave
/// "I read quickly it", so every object relative with an adverb or a PP after
/// its verb rejected ("The book that I read yesterday was good."). The end of
/// the clause is still tried first, then directly after each verb in it.
/// Accept-only like every caller: a wrong filling just fails its re-check.
fn object_gap_fillings<'a>(
    body: &'a [String],
    tags: &'a [WordType],
) -> impl Iterator<Item = Vec<String>> + 'a {
    let at_end = std::iter::once(body.len());
    // Only where the verb has no object yet: an adverb or a preposition must
    // follow. Filling before an object would read "that I read it yesterday"
    // as the double object "I read it it yesterday".
    let after_verbs = (1..body.len()).filter(move |&j| {
        matches!(tags[j - 1],
            WordType::VerbBase | WordType::VerbPl | WordType::VerbSg | WordType::VerbPast)
            && matches!(tags[j], WordType::Adverb | WordType::Preposition)
    });
    at_end.chain(after_verbs).map(move |j| {
        let mut filled = body[..j].to_vec();
        filled.insert(j, "it".to_string());
        filled.extend_from_slice(&body[j..]);
        filled
    })
}
