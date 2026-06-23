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
}

pub struct Validator<'a> {
    pub lexicon: &'a Lexicon,
    semantic_analyzer: Option<SemanticAnalyzer>,
}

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
        let is_coord = |w: &str| matches!(w, "and" | "but" | "or");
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
    const SUBORDINATORS: [&'static str; 11] = [
        "because", "since", "although", "though", "while", "when",
        "if", "unless", "whereas", "as", "before",
    ];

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

    /// Cap on how deep clause nesting may recurse. Sub-clauses are always
    /// strictly shorter than their parent, so recursion terminates on its own;
    /// this is a belt-and-braces guard against pathological cost on long input.
    const MAX_CLAUSE_DEPTH: usize = 12;

    /// Whether a clause stands alone as a valid declarative or negative sentence.
    /// Recurses through coordination ("X and Y") and trailing subordination
    /// ("X because Y") so an arbitrarily long/nested clause is accepted whenever
    /// each of its constituent clauses is — not only when a single enumerated
    /// pattern happens to span the whole thing. This is what lets the engine
    /// parse longer, more deeply combined sentences.
    fn clause_is_valid(&self, words: &[String]) -> bool {
        self.clause_is_valid_depth(words, Self::MAX_CLAUSE_DEPTH)
    }

    fn clause_is_valid_depth(&self, words: &[String], depth: usize) -> bool {
        // Base case: a single clause spanned by one pattern.
        if !self.lexicon.match_sentence_pattern(words).is_empty()
            || !self.lexicon.match_negative_pattern(words).is_empty()
        {
            return true;
        }
        if depth == 0 {
            return false;
        }
        // A coordination of valid clauses ("X and Y and Z").
        if let Some(clauses) = Self::split_coordination(words) {
            if clauses
                .iter()
                .all(|c| self.clause_is_valid_depth(c, depth - 1))
            {
                return true;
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
        false
    }

    pub fn validate(&self, sentence: &str) -> ValidationDetails {
        let start = std::time::Instant::now();
        let lower = downcase_atom(sentence);
        let words = expand_contractions(split_words(&lower));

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
            };
        }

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
                is_exclamation: sentence.trim().ends_with('!'),
                complexity,
                duration_ms: start.elapsed().as_millis(),
                semantic: None,
                sense: None,
                grammar_issues: vec![],
            };
        }

        // Tag every word using whole-sentence context-aware resolution
        let tagged: Vec<WordType> = self.lexicon.resolve_sentence(&words);

        // Detect sentence type
        let trimmed = sentence.trim();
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
        let lower_sentence = sentence.to_lowercase();
        let is_negative = lower_sentence.contains(" not ") || 
                          lower_sentence.contains("n't") ||
                          lower_sentence.starts_with("not ") ||
                          lower_sentence.contains(" never ") ||
                          lower_sentence.contains(" no ");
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
                    // Short questions like "Why?" or "Who?" are valid fragments
                    let vf = self.lexicon.match_pattern_by_purpose(&words, PatternPurpose::ValidFragment);
                    if !vf.is_empty() { vf } else {
                        self.lexicon.match_pattern_by_purpose(&words, PatternPurpose::Fragment)
                    }
                }
            }
        } else if is_negative {
            let n_matches = self.lexicon.match_negative_pattern(&words);
            if !n_matches.is_empty() {
                n_matches
            } else {
                self.lexicon.match_sentence_pattern(&words)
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
            let s_matches = self.lexicon.match_sentence_pattern(&words);
            if !s_matches.is_empty() {
                s_matches
            } else {
                let valid_fragment_matches = self.lexicon.match_pattern_by_purpose(&words, PatternPurpose::ValidFragment);
                if !valid_fragment_matches.is_empty() {
                    valid_fragment_matches
                } else {
                    let fragment_matches = self.lexicon.match_pattern_by_purpose(&words, PatternPurpose::Fragment);
                    if !fragment_matches.is_empty() {
                        fragment_matches
                    } else {
                        self.lexicon.match_non_error_pattern(&words)
                    }
                }
            }
        };
        
        let has_unknowns = tagged.iter().any(|t| *t == WordType::Unknown);
        let mut pattern_matches = pattern_matches;
        let mut has_match = !pattern_matches.is_empty();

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

        // Check article correctness
        let article_errors = Self::check_article_errors(sentence);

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
        let pronoun_issue = if has_match && !is_question && !has_unknowns {
            Self::check_pronoun_case(&words, &tagged)
        } else {
            None
        };
        let be_agreement_issue = if has_match && !is_question && !has_unknowns {
            Self::check_be_agreement(&words, &tagged)
        } else {
            None
        };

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
        for opt in [&modal_issue, &pronoun_issue, &be_agreement_issue] {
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
        let grammar_result = if !has_unknowns && has_match {
            if !article_errors.is_empty()
                || intransitive_issue.is_some()
                || existential_issue.is_some()
                || modal_issue.is_some()
                || pronoun_issue.is_some()
                || be_agreement_issue.is_some()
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

            // A duration/measure phrase is acceptable even after an intransitive
            // verb ("wait a minute", "slept eight hours"), so don't flag those.
            if Self::object_head_is_temporal(words, tags, j) {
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
        let last = words.len() - 1;
        let prev = last - 1;
        // A transitive verb in any non-copular form takes an object — including a
        // present participle ("chasing they" -> them). VerbBe is excluded so the
        // prescriptive copular "it is I" / "this is he" stays valid.
        let lexical_verb = matches!(tags[prev], VerbSg | VerbPl | VerbBase | VerbPast | VerbIng);
        if !lexical_verb {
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

    /// Join lowercased words into a sentence with a capitalized first letter.
    fn recapitalize(words: &[String]) -> String {
        let mut s = words.join(" ");
        if let Some(first) = s.get_mut(0..1) {
            first.make_ascii_uppercase();
        }
        s
    }

    /// Check for article errors
    fn check_article_errors(sentence: &str) -> Vec<String> {
        let words: Vec<&str> = sentence.split_whitespace().collect();
        let mut errors = Vec::new();
        let mut i = 0;
        
        while i < words.len() {
            let word = words[i].to_lowercase();
            
            // "a" before vowel sound → ERROR
            if word == "a" && i + 1 < words.len() {
                let next_word = words[i + 1];
                if Self::starts_with_vowel_sound(next_word) {
                    errors.push(format!("Use 'an' instead of 'a' before '{}'", next_word));
                }
            }
            
            // "an" before consonant sound → ERROR
            if word == "an" && i + 1 < words.len() {
                let next_word = words[i + 1];
                if !Self::starts_with_vowel_sound(next_word) {
                    errors.push(format!("Use 'a' instead of 'an' before '{}'", next_word));
                }
            }
            
            i += 1;
        }
        
        errors
    }
    
    /// Check if a word starts with a vowel sound (for a/an rule)
    fn starts_with_vowel_sound(word: &str) -> bool {
        let lower = word.to_lowercase();
        let first_char = lower.chars().next().unwrap_or(' ');
        
        // Vowel letters
        if matches!(first_char, 'a' | 'e' | 'i' | 'o' | 'u') {
            return true;
        }
        
        // Silent 'h' cases
        let silent_h_words = ["hour", "honor", "honest", "heir", "herb", "honorable", "hourly", "honorary"];
        for h_word in silent_h_words {
            if lower.starts_with(h_word) {
                return true;
            }
        }
        
        // 'u' that sounds like "you" (consonant sound)
        let consonant_u_words = ["university", "unicorn", "union", "united", "useful", "usual", 
                                  "ukulele", "utensil", "utility", "unicycle", "uranium", 
                                  "urinal", "uterus", "utopia", "uniform", "unit", "universe"];
        for u_word in consonant_u_words {
            if lower.starts_with(u_word) {
                return false;
            }
        }
        
        // 'eu' that sounds like "yoo"
        let consonant_eu_words = ["europe", "euro", "eucalyptus", "euphemism", "euphoria", 
                                   "european", "eurozone", "euthanasia"];
        for eu_word in consonant_eu_words {
            if lower.starts_with(eu_word) {
                return false;
            }
        }
        
        // 'one' sounds like "wun"
        if lower.starts_with("one") {
            return false;
        }
        
        // 'once' sounds like "wuns"
        if lower.starts_with("once") {
            return false;
        }
        
        false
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
        let lower = downcase_atom(sentence);
        let words = split_words(&lower);
        self.lexicon.diagnose(&words)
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