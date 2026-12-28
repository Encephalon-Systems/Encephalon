// src/lexicon/mod.rs - Lexicon module with dynamic verb handling and multiple types per word

mod common;
pub mod bulk_vocab;
pub mod multi_def_speech;
mod names;
pub(crate) mod nouns;
mod verbs;
pub use verbs::{inflect, VerbForm};
pub(crate) use verbs::{base_of_irregular, is_irregular_participle, participle_of_base};
pub mod adverbs;
mod adjectives;
pub mod numbers;
mod prepositions;
pub mod semantics;
pub mod gender;
pub mod thesaurus;

pub use common::load_common;
#[allow(unused_imports)]
pub use multi_def_speech::{
    disambiguate, is_multi_def, load_multi_def_words,
    MultiDefWord, SemanticField, Register,
    get_feature_vector, get_enriched_entry, 
    get_possible_types, export_for_ml, MULTI_DEF_WORDS,
    get_synonyms, get_antonyms, get_senses, WordSense,
};
pub use nouns::animacy;
pub use nouns::detect_noun_form;
pub use nouns::load_nouns;
pub use nouns::{takes_no_regular_plural, is_mass_noun, irregular_singular_of, irregular_plural_of, is_irregular_plural, make_plural};
pub use verbs::get_base_verbs_for_debug;
pub use verbs::load_verbs;
pub use verbs::tag_verb_dynamically;
pub use verbs::transitivity::intransitive_prep;
pub use verbs::{is_simple_past_only, base_equals_past, correct_invented_past};
pub use nouns::correct_double_plural;
pub use verbs::{is_participle_only, participle_of_past, past_of_participle};
pub use thesaurus::LexicalEntry;

use std::collections::HashMap;
use std::cell::RefCell;
use std::sync::Mutex;
use once_cell::sync::Lazy;

static WORD_TYPE_CACHE: Lazy<Mutex<HashMap<String, WordType>>> = Lazy::new(|| Mutex::new(HashMap::new()));

thread_local! {
    /// Reusable scratch buffer for building the `WORD_TYPE_CACHE` lookup key, so
    /// the per-word tagging hot path doesn't heap-allocate a fresh key string on
    /// every cache probe (only when an entry is actually inserted).
    static KEY_BUF: RefCell<String> = RefCell::new(String::with_capacity(48));

    /// Per-token capitalization mask for the sentence currently being
    /// validated (0 = lowercase, 1 = Capitalized, 2 = ACRONYM), set by the
    /// Validator's entry points (which see the original case before
    /// lowercasing) and consumed by `resolve_sentence`'s proper-noun
    /// inference. Empty when nothing is being validated; length-guarded on
    /// use, so re-resolves of inner clause segments (fewer tokens) are
    /// unaffected.
    static CAPS_HINT: RefCell<Vec<u8>> = RefCell::new(Vec::new());

    /// Per-token "was followed by a comma" mask for the sentence currently
    /// being validated, set by the same guard as CAPS_HINT and consumed by the
    /// vocative rule. `split_words` strips commas, so without this the resolver
    /// cannot see a vocative boundary at all — "Girl, you are my angel."
    /// arrives as ["girl","you","are","my","angel"], indistinguishable from an
    /// imperative. Length-guarded on use like CAPS_HINT.
    static COMMA_HINT: RefCell<Vec<bool>> = RefCell::new(Vec::new());
}

/// RAII guard installing every hint `resolve_sentence` reads off the ORIGINAL
/// text — capitalization (proper-noun inference) and comma positions (the
/// vocative rule). On drop it RESTORES whatever was installed before it, which
/// at top level is nothing, so a stale mask can never leak into later,
/// unrelated resolves (e.g. the realizer's two-token pool probes).
///
/// Restore, not clear: `validate` re-enters itself (the vocative peels judge a
/// clause with `is_valid`), and clearing there wiped the OUTER sentence's
/// masks for everything the outer call did afterwards — so a check that
/// reads the comma mask silently saw "no mask" for the rest of the sentence.
///
/// Deliberately ONE guard taking the raw sentence rather than one guard per
/// mask: every hint here exists because the validator's pipeline destroys the
/// signal (lowercasing, punctuation-stripping), so a caller that installs some
/// hints and not others prints tags the engine never sees. That is the exact
/// failure mode CLAUDE.md records for the diagnostic examples, and giving the
/// guard the sentence makes it unrepresentable.
pub struct CapsHintGuard {
    prev_caps: Vec<u8>,
    prev_comma: Vec<bool>,
}

impl CapsHintGuard {
    /// Install the hints for `sentence`, given in its ORIGINAL case and
    /// punctuation (i.e. before `downcase_atom`/`split_words`).
    pub fn install_for(sentence: &str) -> Self {
        CapsHintGuard {
            prev_caps: CAPS_HINT.with(|h| std::mem::replace(&mut *h.borrow_mut(), caps_mask(sentence))),
            prev_comma: COMMA_HINT.with(|h| std::mem::replace(&mut *h.borrow_mut(), comma_mask(sentence))),
        }
    }

    /// Install a capitalization mask alone. Retained for callers that have a
    /// mask but not the sentence; prefer `install_for`, which cannot forget a
    /// hint.
    pub fn install(mask: Vec<u8>) -> Self {
        CapsHintGuard {
            prev_caps: CAPS_HINT.with(|h| std::mem::replace(&mut *h.borrow_mut(), mask)),
            prev_comma: COMMA_HINT.with(|h| h.borrow().clone()),
        }
    }
}

impl Drop for CapsHintGuard {
    fn drop(&mut self) {
        CAPS_HINT.with(|h| *h.borrow_mut() = std::mem::take(&mut self.prev_caps));
        COMMA_HINT.with(|h| *h.borrow_mut() = std::mem::take(&mut self.prev_comma));
    }
}

/// Was the token at `i` followed by a comma in the ORIGINAL sentence?
///
/// Reads the mask `CapsHintGuard` installs. `total` is the caller's token count
/// and is checked against the mask's, so a re-resolve of an inner clause segment
/// — which has fewer tokens and would otherwise read the wrong positions —
/// quietly answers false rather than guessing.
pub fn comma_after(i: usize, total: usize) -> bool {
    COMMA_HINT.with(|h| {
        let m = h.borrow();
        m.len() == total && m.get(i).copied().unwrap_or(false)
    })
}

/// Whether a comma mask for a `total`-token sentence is installed at all, so a
/// caller can tell "no comma here" from "nobody said where the commas are".
pub fn comma_mask_installed(total: usize) -> bool {
    COMMA_HINT.with(|h| h.borrow().len() == total)
}

/// Whether ANY comma mask is installed. When one is, but not for the caller's
/// length, the caller is re-matching a SPAN of a sentence whose commas are
/// known (a comma segment, a peeled clause) — not judging text with no hints.
pub fn comma_mask_present() -> bool {
    COMMA_HINT.with(|h| !h.borrow().is_empty())
}

/// Build the "token was followed by a comma" mask for `sentence`, aligned with
/// the validator's token pipeline exactly as `caps_mask` is.
///
/// `split_words` is whitespace-split then punctuation-trimmed, so raw chunks
/// map 1:1 onto tokens once empty results are dropped. A contraction
/// contributes one entry per expanded part, and only the LAST part can carry
/// the comma ("isn't," -> is, not[,]).
///
/// A dash is a clause break, as a comma is ("No — a whale is a mammal." reads
/// as "No, a whale is a mammal."): `split_words` drops a bare dash and splits
/// a glued em/en dash, so here the token before one is marked, and the dash
/// itself takes no entry. Before 2026-12-28 a bare dash took an entry, the
/// mask came out one too long and was never installed for such a sentence.
pub fn comma_mask(sentence: &str) -> Vec<bool> {
    const TRIM: &[char] = &[',', '.', '!', '?', ';', ':', '"', '\'', '(', ')'];
    let mut mask: Vec<bool> = Vec::new();
    for raw in sentence.split_whitespace() {
        if crate::utils::is_bare_dash(raw) {
            if let Some(last) = mask.last_mut() {
                *last = true;
            }
            continue;
        }
        // The pieces `split_words` makes of a token with an em/en dash in it.
        let pieces: Vec<&str> = if raw.contains(['—', '–', '‒']) {
            raw.split(['—', '–', '‒']).filter(|p| !p.is_empty()).collect()
        } else {
            vec![raw]
        };
        let n_pieces = pieces.len();
        let dash_at_end = raw.trim_end_matches(TRIM).ends_with(['—', '–', '‒']);
        for (k, piece) in pieces.into_iter().enumerate() {
            let tok = if piece == "'s" {
                piece.to_string()
            } else {
                piece.trim_matches(TRIM).to_string()
            };
            if tok.is_empty() || crate::utils::is_bare_dash(&tok) {
                continue;
            }
            // A comma still counts when a closing quote or bracket follows it
            // ("...angel," she said) — the tokenizer strips both.
            let comma = piece
                .trim_end_matches(&['"', '\'', ')', ']', '}'][..])
                .ends_with(',')
                || k + 1 < n_pieces
                || dash_at_end;
            match crate::utils::expand_one(&crate::utils::downcase_atom(&tok)) {
                Some(parts) => {
                    let n = parts.len();
                    mask.extend((0..n).map(|k| k + 1 == n && comma));
                }
                None => mask.push(comma),
            }
        }
    }
    mask
}

/// Build the capitalization mask for `sentence` (0 = lowercase, 1 =
/// Capitalized, 2 = ACRONYM), aligned with the validator's token pipeline
/// (`expand_contractions(split_words(downcase(sentence)))`): contraction
/// expansions contribute 0 for each expanded part (function words are never
/// names). An acronym is a ≥2-letter all-uppercase token — but only when the
/// sentence has SOME lowercase letters, so all-caps shouting is not read as a
/// string of names.
pub fn caps_mask(sentence: &str) -> Vec<u8> {
    let any_lowercase = sentence.chars().any(|c| c.is_lowercase());
    let mut mask = Vec::new();
    for tok in crate::utils::split_words(sentence) {
        let lower = crate::utils::downcase_atom(&tok);
        match crate::utils::expand_one(&lower) {
            Some(parts) => mask.extend(std::iter::repeat(0).take(parts.len())),
            None => {
                let letters: Vec<char> = tok.chars().filter(|c| c.is_alphabetic()).collect();
                let acronym = any_lowercase
                    && letters.len() >= 2
                    && letters.iter().all(|c| c.is_uppercase());
                let capped = tok.chars().next().map_or(false, |c| c.is_uppercase());
                mask.push(if acronym { 2 } else { u8::from(capped) });
            }
        }
    }
    mask
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum WordType {
    Determiner,
    QuestionWord,
    NounSg,
    NounPl,
    /// A proper noun (name of a person, place, organisation…). It is a complete
    /// singular noun phrase on its own — it needs no determiner and agrees as a
    /// third-person singular subject (like "he"/"she"). Registered by the names
    /// module; see `slot_accepts` (satisfies `NounSg` slots) and the agreement
    /// walk in `match_slots_resolved`.
    ProperNoun,
    VerbSg,
    VerbPl,
    VerbBase,
    VerbPast,
    VerbIng,
    VerbBe,
    PronounSubj,
    PronounObj,
    PronounSg3,
    Auxiliary,
    Adjective,
    Preposition,
    Adverb,
    Conjunction,
    Apostrophe,
    Number,
    Ordinal,
    Interjection,
    Unknown,
}

/// A composition category: a named group of sub-patterns that a slot can match a
/// *span* of words against. A sentence frame can say "a noun phrase goes here"
/// via `Slot::sub(Category::NounPhrase)` instead of enumerating every noun-phrase
/// shape inline. This is what lets N sub-patterns and M frames cover up to N×M
/// sentences from N+M authored rules (Lever C) instead of N×M flat patterns.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Category {
    NounPhrase,
    VerbPhrase,
    PrepPhrase,
}

#[derive(Debug, Clone)]
pub struct Slot {
    pub word_type: WordType,
    pub optional: bool,
    /// When `Some`, this slot matches a *span* of words against any sub-pattern
    /// registered under the category (recursively), rather than a single word by
    /// `word_type`. `word_type` is ignored for sub slots.
    pub sub: Option<Category>,
}

impl Slot {
    pub fn req(t: WordType) -> Self {
        Slot { word_type: t, optional: false, sub: None }
    }
    pub fn opt(t: WordType) -> Self {
        Slot { word_type: t, optional: true, sub: None }
    }
    /// A required composition slot: matches a span via a category's sub-patterns.
    pub fn sub(category: Category) -> Self {
        Slot { word_type: WordType::Unknown, optional: false, sub: Some(category) }
    }
    /// An optional composition slot: the whole sub-phrase may be absent.
    pub fn sub_opt(category: Category) -> Self {
        Slot { word_type: WordType::Unknown, optional: true, sub: Some(category) }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum PatternPurpose {
    /// Complete declarative sentence (e.g., "The cat sleeps.")
    Sentence,
    /// Interrogative sentence (e.g., "Where is the cat?")
    Question,
    /// Negative sentence (e.g., "The cat does not sleep.")
    Negative,
    /// Echo question (e.g., "You went where?")
    EchoQuestion,
    /// Noun phrase or incomplete utterance (e.g., "the cat", "what?")
    Fragment,
    /// Error detection pattern (marks invalid sentences)
    Error,
    /// Valid fragment or short form (e.g., "why?", "yes")
    ValidFragment,
}

#[derive(Debug, Clone)]
pub struct Pattern {
    pub name: String,
    pub slots: Vec<Slot>,
    pub types: Vec<WordType>,
    pub priority: u8,
    pub purpose: PatternPurpose,
    /// When `Some`, this pattern is a composition sub-pattern (e.g. a noun-phrase
    /// shape) reachable only through `Slot::sub` slots — never matched as a
    /// standalone sentence/fragment.
    pub category: Option<Category>,
    /// Precomputed `slots.iter().any(|s| s.sub.is_some())`, so the matcher's hot
    /// loop selects flat vs. composed matching with an O(1) read.
    has_sub: bool,
}

impl Pattern {
    pub fn new(name: &str, slots: Vec<Slot>) -> Self {
        let types: Vec<WordType> = slots.iter()
            .filter(|s| !s.optional)
            .map(|s| s.word_type.clone())
            .collect();
        let has_sub = slots.iter().any(|s| s.sub.is_some());
        Pattern {
            name: name.to_string(),
            slots,
            types,
            priority: 1,
            purpose: PatternPurpose::Sentence,
            category: None,
            has_sub,
        }
    }
    
    pub fn with_priority(mut self, priority: u8) -> Self {
        self.priority = priority;
        self
    }
    
    pub fn with_purpose(mut self, purpose: PatternPurpose) -> Self {
        self.purpose = purpose;
        self
    }

    /// Tag this pattern as a composition sub-pattern in `category`.
    pub fn with_category(mut self, category: Category) -> Self {
        self.category = Some(category);
        self
    }

    /// Whether any slot is a composition (span) slot, which selects the recursive
    /// matcher instead of the flat fast path. O(1) — precomputed in `new`.
    pub fn has_sub_slots(&self) -> bool {
        self.has_sub
    }
    
    /// Check if this pattern is meant for generating complete sentences
    pub fn is_generatable_sentence(&self) -> bool {
        matches!(self.purpose, PatternPurpose::Sentence) && 
        !self.name.starts_with("frag_") &&
        !self.name.starts_with("error_") &&
        !self.name.starts_with("valid_")
    }
    
    /// Check if this pattern is a question
    pub fn is_question(&self) -> bool {
        matches!(self.purpose, PatternPurpose::Question) ||
        self.name.starts_with("q_")
    }
    
    /// Check if this pattern is a negative sentence
    pub fn is_negative(&self) -> bool {
        matches!(self.purpose, PatternPurpose::Negative) ||
        self.name.starts_with("neg_")
    }
    
    /// Check if this pattern is an echo question
    pub fn is_echo_question(&self) -> bool {
        matches!(self.purpose, PatternPurpose::EchoQuestion) ||
        self.name.starts_with("echo_q_") ||
        self.name.starts_with("prep_")
    }
}

/// Lazily-built lookup index over `Lexicon::patterns`, keyed by purpose, so a
/// matcher only visits patterns of the purpose it cares about instead of all of
/// them. `built_for_len` records the pattern count the index was built for; when
/// it diverges from `patterns.len()` (e.g. math patterns added after
/// `init_patterns`) the index is rebuilt on the next match. Stores indices into
/// `patterns`, not clones.
#[derive(Debug, Clone)]
struct PatternIndex {
    built_for_len: usize,
    by_purpose: HashMap<PatternPurpose, Vec<usize>>,
    by_category: HashMap<Category, Vec<usize>>,
    /// Word-span bounds for COMPOSED patterns, by pattern index.
    ///
    /// A flat pattern gets a length pre-filter for free — its slot count IS its
    /// span — and that filter is what makes scanning 104k patterns per sentence
    /// affordable. A composed pattern has no such count, so the first cut of
    /// composition skipped the filter and ran the recursive matcher on every
    /// pattern for every sentence: 135 composed patterns alone cost 16% of
    /// total matching time. Bounds computed once here restore the pre-filter.
    span: HashMap<usize, (usize, usize)>,
}

impl Default for PatternIndex {
    fn default() -> Self {
        // usize::MAX means "never built" so the first match always builds it,
        // even for an empty lexicon (len 0).
        PatternIndex {
            built_for_len: usize::MAX,
            span: HashMap::new(),
            by_purpose: HashMap::new(),
            by_category: HashMap::new(),
        }
    }
}

/// Sub-parses of one category starting at one word position, for one sentence.
///
/// The CHART. Every composed frame in a wave begins with a noun phrase, so
/// without this the same noun phrase at the same position is re-analysed once
/// per frame — a hundred times over for a hundred frames. Memoizing the
/// sub-parse is what separates a parser from a matcher that happens to recurse,
/// and it is the difference between composition costing 40x a flat pattern and
/// costing about the same.
///
/// Keyed on (category, start). Lives for ONE sentence: the parses depend on the
/// resolved tags, so it must not outlive them.
type SubParseMemo = HashMap<(Category, usize), Vec<(usize, Vec<Slot>)>>;

/// How many distinct parses of one composed pattern to consider.
///
/// An ambiguous grammar can produce exponentially many, and a matcher that
/// stalls is worse than one that misses a rare reading. Twelve is far above
/// what the noun-phrase grammar produces in practice (a handful per slot).
const MAX_FLATTENINGS: usize = 12;

/// What the matcher actually keys a pattern on: the slot sequence, its purpose,
/// and its category. The NAME is not part of it — two patterns with this same
/// triple are the same pattern as far as matching is concerned, however
/// differently they are named.
type PatternShape = (Vec<(WordType, bool, Option<Category>)>, PatternPurpose, Option<Category>);

fn pattern_shape(p: &Pattern) -> PatternShape {
    (
        p.slots
            .iter()
            .map(|s| (s.word_type.clone(), s.optional, s.sub.clone()))
            .collect(),
        p.purpose.clone(),
        p.category.clone(),
    )
}

pub struct Lexicon {
    pub words: HashMap<String, Vec<WordType>>,
    pub patterns: Vec<Pattern>,
    // Interior mutability: matchers take `&self` but need to populate this cache
    // on first use. Lexicon is only used single-threaded (CLI / library calls).
    index: RefCell<PatternIndex>,
}

impl Clone for Lexicon {
    fn clone(&self) -> Self {
        Lexicon {
            words: self.words.clone(),
            patterns: self.patterns.clone(),
            index: RefCell::new(PatternIndex::default()),
        }
    }
}

impl std::fmt::Debug for Lexicon {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Lexicon")
            .field("words", &self.words.len())
            .field("patterns", &self.patterns.len())
            .finish()
    }
}

impl Lexicon {
    pub fn new() -> Self {
        Lexicon {
            words: HashMap::new(),
            patterns: Vec::new(),
            index: RefCell::new(PatternIndex::default()),
        }
    }

    fn push_pattern(&mut self, pattern: Pattern) {
        self.patterns.push(pattern);
    }

    /// Drop every pattern whose shape a earlier one already has, and return how
    /// many went. Run once at the end of `init_patterns`.
    ///
    /// Roughly forty modules author patterns as nested loops over subject ×
    /// verb × complement tables, and nothing ever checked for overlap — so two
    /// modules that both needed `[Det, NounSg, VerbPast]` both got it. **19% of
    /// the set was exact duplicates**: 24,388 patterns no matcher could ever
    /// reach, because matching takes the first pattern whose slots fit.
    /// Dropping them is free by construction; the only thing lost is the
    /// duplicate's NAME in `matched_patterns` diagnostics. See
    /// `examples/probe_pattern_waste.rs`.
    ///
    /// Deliberately a SWEEP rather than a check at insertion, for two reasons.
    /// A set kept on the lexicon would outlive the load and cost more memory
    /// than the patterns it saved — one heap-allocated shape per surviving
    /// pattern, against one `Pattern` per dropped one. And insertion is not the
    /// only way a shape changes: `complex::fix_conditional_patterns` rewrites
    /// `purpose` in place after everything is loaded, which made ten patterns
    /// identical only AFTER both had been accepted. A sweep at the end catches
    /// that; a door check cannot.
    ///
    /// Call it after any bulk edit of `patterns`.
    pub fn dedup_patterns(&mut self) -> usize {
        let before = self.patterns.len();
        let mut shapes = std::collections::HashSet::with_capacity(before);
        self.patterns.retain(|p| shapes.insert(pattern_shape(p)));
        self.invalidate_pattern_index();
        before - self.patterns.len()
    }

    pub fn load_all(&mut self) {
        load_common(self);
        load_verbs(self);
        load_nouns(self);
        // After nouns, so a name that is also a common noun ("king", "march")
        // keeps its common-noun reading primary and only *gains* a ProperNoun tag.
        names::load_names(self);
        adverbs::load_adverbs(self);
        adjectives::load_adjectives(self);
        numbers::load_numbers(self);
        prepositions::load_prepositions(self);
        load_multi_def_words(self);
        // Possessive clitic as its own token ("the dog 's bone"); the tokenizer
        // keeps "'s" intact (see utils::split_words) so it resolves to Apostrophe.
        self.add_word("'s", WordType::Apostrophe);
        names::load_unknown_names(self);
        println!("✓ Lexicon loaded");
    }

    pub fn add_word(&mut self, text: &str, word_type: WordType) {
        self.words
            .entry(text.to_string())
            .or_insert_with(Vec::new)
            .push(word_type);
        
        if let Ok(mut cache) = WORD_TYPE_CACHE.lock() {
            cache.remove(text);
        }
    }
    
    pub fn add_word_types(&mut self, text: &str, types: Vec<WordType>) {
        self.words
            .entry(text.to_string())
            .or_insert_with(Vec::new)
            .extend(types);
        
        if let Ok(mut cache) = WORD_TYPE_CACHE.lock() {
            cache.remove(text);
        }
    }

    /// The singular of a plural noun: mice -> mouse, wolves -> wolf,
    /// sheep -> sheep, cats -> cat. A word that is not a recognisable plural
    /// comes back unchanged. A regular stem is accepted only when it is a
    /// registered singular noun AND pluralises back to `word`, so "bus" is
    /// never read as the plural of "bu".
    pub fn singular_of(&self, word: &str) -> String {
        let w = word.to_lowercase();
        if let Some(sg) = nouns::irregular_singular_of(&w) {
            return sg.to_string();
        }
        if nouns::takes_no_regular_plural(&w) {
            return w;
        }
        let candidates = [
            w.strip_suffix("ies").map(|s| format!("{s}y")),
            w.strip_suffix("es").map(str::to_string),
            w.strip_suffix('s').map(str::to_string),
        ];
        candidates
            .into_iter()
            .flatten()
            .find(|sg| self.has_type(sg, &WordType::NounSg) && nouns::make_plural(sg) == w)
            .unwrap_or(w)
    }

    pub fn get_types(&self, word: &str) -> Option<&Vec<WordType>> {
        self.words.get(word)
    }

    /// Dual-purpose lookup: treat the lexicon as a dictionary + thesaurus and
    /// return the consolidated entry for `word` (definitions, synonyms, antonyms,
    /// and loosely-related words), or `None` if the word is unknown to it.
    pub fn thesaurus(&self, word: &str) -> Option<LexicalEntry> {
        thesaurus::lookup(word)
    }

    /// Synonyms for `word`, flattened across senses. Empty when unknown.
    pub fn synonyms(&self, word: &str) -> Vec<String> {
        thesaurus::synonyms(word)
    }

    /// Antonyms for `word`, flattened across senses. Empty when unknown.
    pub fn antonyms(&self, word: &str) -> Vec<String> {
        thesaurus::antonyms(word)
    }

    /// Dictionary definitions for `word`, each tagged with its part of speech.
    pub fn define(&self, word: &str) -> Vec<(WordType, String)> {
        thesaurus::define(word)
    }

    /// Does the dictionary know what `word` MEANS? False for a word with no
    /// entry and for one whose only glosses are bulk-import placeholders
    /// ("gormless — having the quality of being gormless").
    pub fn has_meaning(&self, word: &str) -> bool {
        self.define(word).iter().any(|(_, g)| !thesaurus::is_placeholder_gloss(&word.to_lowercase(), g))
    }

    /// Full lexical entry — definitions plus thesaurus relations (synonyms,
    /// antonyms, hypernyms, hyponyms) — for `word`, or None if unknown.
    pub fn lookup(&self, word: &str) -> Option<LexicalEntry> {
        thesaurus::lookup(word)
    }
    
    pub fn get_primary_type(&self, word: &str) -> Option<WordType> {
        self.words.get(word).and_then(|types| types.first().cloned())
    }
    
    pub fn has_type(&self, word: &str, word_type: &WordType) -> bool {
        self.words
            .get(word)
            .map(|types| types.contains(word_type))
            .unwrap_or(false)
    }

    pub fn get_type_dynamic(&self, word: &str) -> WordType {
        if let Ok(cache) = WORD_TYPE_CACHE.lock() {
            if let Some(word_type) = cache.get(word) {
                return word_type.clone();
            }
        }
        
        let result = if is_possessive_clitic(word) {
            // "hitler's", "women's", "king's" (straight or curly apostrophe): the
            // possessive clitic makes the token a determiner heading the next noun
            // phrase. Genuine contractions ("he's", "let's") are expanded to
            // separate tokens before tagging, so anything ending in "'s" here is
            // possessive.
            WordType::Determiner
        } else if let Some(types) = self.get_types(word) {
            types.first().cloned().unwrap_or(WordType::Unknown)
        } else if let Some(noun_type) = detect_noun_form(self, word) {
            noun_type
        } else if let Some(verb_type) = tag_verb_dynamically(self, word) {
            verb_type
        } else if let Some(adj_type) = adjectives::detect_adjective_inflection(self, word) {
            adj_type
        } else if let Some(adv_type) = adverbs::detect_ly_adverb(self, word) {
            adv_type
        } else if numbers::is_number(word) {
            WordType::Number
        } else if word.contains('-')
            && word.chars().any(|c| c.is_alphabetic())
            && !word.ends_with('s')
        {
            // A hyphenated compound that is neither a number nor a registered word
            // is, in prose, almost always an attributive adjective
            // ("self-sufficient", "anti-slavery", "free-born", "well-known",
            // "hard-won", "nineteenth-century"). The trailing-"s" exclusion leaves
            // plural hyphenated nouns ("co-conspirators") out of the adjective bin.
            WordType::Adjective
        } else {
            WordType::Unknown
        };

        if let Ok(mut cache) = WORD_TYPE_CACHE.lock() {
            cache.insert(word.to_string(), result.clone());
        }
        
        result
    }

    pub fn get_type_with_context(
        &self,
        word: &str,
        prev_word: Option<&str>,
        next_word: Option<&str>,
    ) -> WordType {
        // Memoise by the (word, prev, next) trigram: even across distinct sentences
        // these local trigrams repeat heavily (Zipf), so the hit rate is high and a
        // hit skips the disambiguation/context recompute below.
        //
        // The key is built into a reusable thread-local buffer instead of a fresh
        // `format!` String, so the hot *hit* path allocates nothing — we only pay an
        // allocation when actually inserting a new entry. A bare word (no context)
        // keys to just the word, matching `get_type_dynamic`'s entries; with context
        // we append `|prev|next`. Tokens never contain '|', so the two key shapes
        // cannot collide.
        KEY_BUF.with(|buf| {
            let mut key = buf.borrow_mut();
            key.clear();
            key.push_str(word);
            if prev_word.is_some() || next_word.is_some() {
                key.push('|');
                if let Some(p) = prev_word { key.push_str(p); }
                key.push('|');
                if let Some(n) = next_word { key.push_str(n); }
            }

            if let Ok(cache) = WORD_TYPE_CACHE.lock() {
                if let Some(word_type) = cache.get(key.as_str()) {
                    return word_type.clone();
                }
            }

            let result = if is_multi_def(word) {
                disambiguate(self, word, prev_word, next_word)
                    .unwrap_or_else(|| self.get_type_dynamic(word))
            } else {
                // Context override: if a word has both verb and noun types in the
                // static dictionary, use surrounding syntax to pick the right one.
                let base = self.get_type_dynamic(word);
                self.resolve_with_context(word, base, prev_word, next_word)
            };

            if let Ok(mut cache) = WORD_TYPE_CACHE.lock() {
                cache.insert(key.clone(), result.clone());
            }

            result
        })
    }

    /// Resolve the part of speech of every word in a sentence with a second,
    /// whole-sentence pass on top of the per-word context resolution.
    ///
    /// Per-word resolution only sees immediate neighbours, so it cannot tell a
    /// predicate verb from a noun when the word is a noun/verb homograph
    /// ("the dogs *run*" vs "the police *report*"). Two safe, global corrections
    /// are applied here:
    ///
    /// 1. **Missing-verb promotion** — if the whole sentence has no verb at all,
    ///    a noun-tagged homograph after the subject is almost certainly the
    ///    predicate verb ("the dogs run fast", "the old man walks"). Promote the
    ///    first such word. This only ever touches sentences that otherwise have
    ///    no verb, so it cannot break a sentence that already parses.
    /// 2. **Compound-tail demotion** — if a real finite verb already appeared and
    ///    a later verb-tagged homograph sits immediately after a noun, it is the
    ///    head of a compound noun object ("she reads the police report"). Demote
    ///    it to a noun.
    pub fn resolve_sentence(&self, words: &[String]) -> Vec<WordType> {
        let mut tags: Vec<WordType> = (0..words.len())
            .map(|i| {
                let prev = i.checked_sub(1).map(|j| words[j].as_str());
                let next = words.get(i + 1).map(|s| s.as_str());
                self.get_type_with_context(&words[i], prev, next)
            })
            .collect();

        // Capitalization-driven proper-noun inference. The validator lowercases
        // before resolving, so the one signal that reliably marks names in
        // prose — a capital letter — normally never reaches this function. The
        // validator's entry points record a per-token capitalization mask in a
        // thread-local (see `CapsHintGuard`); when one is present AND aligns
        // with this exact token count (inner segment re-resolves are shorter
        // and quietly skip), four conservative rules apply:
        //   (a) an UNKNOWN capitalized token is a name ("Emmett", "NAACP") —
        //       it validated as nothing before, so this can only help;
        //   (d) a capitalized NON-INITIAL token the names module registered
        //       ("Jack", "Bill", "Rose") takes its name reading. These carry
        //       ProperNoun only as a secondary type so their common-word
        //       reading stays primary (see names::load_names), which leaves the
        //       verb/noun homograph winning mid-sentence — "the house that Jack
        //       built" tagged "jack" VerbPl and failed. A capital letter mid-
        //       sentence is the signal that disambiguates them. Position 0 is
        //       excluded: every sentence capitalizes its first word, so there
        //       the capital carries no information ("Rose bloomed early");
        //   (b) a capitalized content word directly after a proper noun
        //       continues the name run ("Emmett TILL", "NAACP FIELD SECRETARY");
        //   (c) right-to-left, a capitalized content word directly before a
        //       proper noun heads it ("BULL Connor", "SELMA March").
        // (d) runs before (b)/(c) so a promoted name seeds those runs. Lowercase
        // words, function words, and solo capitalized common words that are not
        // registered names (Title Case headings) are never touched.
        CAPS_HINT.with(|hint| {
            let caps = hint.borrow();
            if caps.len() != words.len() {
                return;
            }
            let content = |t: &WordType| {
                matches!(
                    t,
                    WordType::NounSg | WordType::NounPl | WordType::Adjective
                        | WordType::VerbBase | WordType::VerbSg | WordType::VerbPl
                        | WordType::VerbPast | WordType::VerbIng | WordType::Unknown
                )
            };
            for i in 0..words.len() {
                // An acronym is a name even when the lowercased letters
                // coincide with a bulk-imported word ("NAACP" — cracklib
                // carries "naacp" as a noun).
                //
                // Roman numerals are checked FIRST, because they are written in
                // caps and would otherwise be swallowed as acronyms: "World War
                // II", "Chapter IV", "Henry VIII" are numbers, not names. The
                // all-caps requirement IS the disambiguator — it is the numeral
                // convention, and it keeps the lowercase homographs out
                // (cd/cm/mi/vi/xi all parse as Roman numerals but are never
                // numbers in prose). Length >= 2 excludes the single letters
                // I/V/X/L/C/D/M, which in running text are initials or names far
                // more often than numerals ("Malcolm X", "Plessy v. Ferguson",
                // "Franklin D. Roosevelt").
                let roman = caps[i] == 2
                    && words[i].chars().count() >= 2
                    && crate::lexicon::numbers::is_roman_numeral(&words[i]);
                if roman {
                    tags[i] = WordType::Number;
                } else if caps[i] == 2 || (caps[i] == 1 && tags[i] == WordType::Unknown) {
                    tags[i] = WordType::ProperNoun;
                }
            }
            // Surnames are ordinary words far more often than `content` allows
            // for. "William STILL" and "Louise LITTLE" are real people whose
            // names tag Adverb and Determiner, so every name-run rule below
            // skipped them. A capitalised token adjacent to a proper noun is
            // part of the name whatever its part of speech — except a genuine
            // function word, which never is.
            let function_word = |w: &str| {
                matches!(w, "the" | "a" | "an" | "and" | "or" | "but" | "of" | "in"
                    | "on" | "at" | "to" | "for" | "with" | "by" | "from" | "as"
                    | "is" | "was" | "were" | "are" | "be" | "been" | "that"
                    | "this" | "these" | "those" | "not" | "no"
                    // A do/have operator is never part of a name: "Did Ada and
                    // Bo enjoy it?" made `did` a first name before `Ada`.
                    | "do" | "does" | "did" | "has" | "have" | "had")
            };
            // Position 0 is the exception to "any part of speech": its capital
            // is the sentence's, not a name's, so an ADVERB there joins a name
            // only if it is one. Otherwise "Then John left." made `then` a
            // first name — the opener of half the sentences in any story.
            let opening_adverb = |i: usize, tags: &[WordType]| {
                i == 0 && tags[0] == WordType::Adverb && !self.has_type(&words[0], &WordType::ProperNoun)
            };
            let name_content = |i: usize, tags: &[WordType]| {
                // A function word is never part of a name, whatever its tag —
                // `did` is a content-tagged VerbPast, so the list must be
                // consulted first, not only for adverbs and determiners.
                !function_word(&words[i]) && content(&tags[i])
                    || (matches!(tags[i], WordType::Adverb | WordType::Determiner
                        | WordType::Preposition)
                        && !function_word(&words[i])
                        && !opening_adverb(i, tags))
            };
            for i in 1..words.len() {
                if caps[i] == 1
                    && name_content(i, &tags)
                    && self.has_type(&words[i], &WordType::ProperNoun)
                {
                    tags[i] = WordType::ProperNoun;
                }
            }
            // A registered name can also be a verb ("Rose", "Will").
            // At the start require a following finite predicate as evidence.
            // Keep modal inversion ("Will she leave?") and imperatives intact.
            //
            // AGREEMENT vetoes it, exactly as in rule 0-pn: a name is singular,
            // so before "are"/"were" a word with a plural-noun reading is that
            // plural ("Parks are open on Sunday."). Without this the rule
            // promoted `parks` here, before 0-pn's own guard ever ran.
            let plural_subject = words.len() >= 2
                && matches!(words[1].as_str(), "are" | "were")
                && self.has_type(&words[0], &WordType::NounPl);
            if words.len() >= 2
                && !plural_subject
                && caps[0] == 1
                && caps[1] == 0
                && (content(&tags[0]) || words[0] == "will")
                && (matches!(words[1].as_str(),
                    "is" | "was" | "are" | "were" | "has" | "had" | "does" | "did"
                    | "can" | "could" | "will" | "would" | "should" | "must" | "might")
                    || (tags[1] == WordType::VerbSg
                        && (words.get(2).is_some_and(|w| w == "to")
                            || !self.has_type(&words[1], &WordType::NounPl))))
                && self.has_type(&words[0], &WordType::ProperNoun)
            {
                tags[0] = WordType::ProperNoun;
            }
            // A name run must not swallow the clause's PARTICIPLE.
            //
            // In TITLE CASE every word carries a capital, so the signal these
            // rules read is simply absent — and the run then eats whatever ends
            // the heading. "When and Where Was David Walker Born?" tagged
            // `born` ProperNoun and rejected, while its sentence-case twin
            // validated: same words, opposite verdict, decided by a capital
            // that means nothing here. It is the commonest rejected shape in
            // both August logs (17 rows and 16).
            //
            // The guard is tight rather than a title-case detector: a word
            // keeps its participle reading when a copula or auxiliary appears
            // EARLIER in the clause, because that is a passive or perfect
            // waiting for exactly this word. A name is not a possible filler
            // there — "Was David Walker Born?" cannot be asking whether some
            // person is named Born. Nothing without a VerbBe/Auxiliary before
            // it is affected, so ordinary runs ("Emmett Till", "Bull Connor")
            // are untouched.
            let needs_participle = |i: usize, tags: &[WordType]| {
                matches!(tags[i], WordType::VerbPast | WordType::VerbIng)
                    && tags[..i]
                        .iter()
                        .any(|t| matches!(t, WordType::VerbBe | WordType::Auxiliary))
            };
            for i in 1..words.len() {
                if caps[i] >= 1
                    && tags[i - 1] == WordType::ProperNoun
                    && name_content(i, &tags)
                    && !needs_participle(i, &tags)
                {
                    tags[i] = WordType::ProperNoun;
                }
            }
            for i in (0..words.len().saturating_sub(1)).rev() {
                if caps[i] >= 1 && tags[i + 1] == WordType::ProperNoun && name_content(i, &tags) {
                    tags[i] = WordType::ProperNoun;
                }
            }
            // A capitalised RUN opening the sentence, followed by a finite verb.
            //
            // The adjacency rules above are seeded by a token that is ALREADY a
            // proper noun, so a full name of two ordinary words seeds nothing:
            // in "Louise Little was born in Grenada." `louise` is verb-primary
            // and `little` determiner-primary, each waiting for the other — the
            // same mutual block as `behind bars`. Position 0's capital carries
            // no information on its own (every sentence has one), but a RUN of
            // them followed by the clause's finite verb is a subject name
            // phrase and nothing else. A leading article is dropped first, so
            // "The Great Depression began." does not make `the` a name.
            let mut start = 0;
            if caps.first() == Some(&1) && matches!(tags.first(), Some(WordType::Determiner)) {
                start = 1;
            }
            // Every token in the run must be name-eligible. Testing only for
            // "capitalised and not a function word" was not enough: "If I were
            // you…" opens with a capitalised conjunction and the pronoun "I",
            // which is capitalised in every sentence of English, so the rule
            // promoted both and destroyed the clause. `name_content` admits
            // content words and non-function adverbs/determiners/prepositions,
            // and excludes conjunctions, pronouns and question words outright.
            let mut end = start;
            while end < words.len()
                && caps[end] >= 1
                && !function_word(&words[end])
                && name_content(end, &tags)
            {
                end += 1;
            }
            let finite = |t: &WordType| {
                matches!(t, WordType::VerbSg | WordType::VerbPl | WordType::VerbBase
                    | WordType::VerbPast | WordType::VerbBe | WordType::Auxiliary)
            };
            if end - start >= 2 && tags.get(end).is_some_and(finite) {
                for t in tags.iter_mut().take(end).skip(start) {
                    *t = WordType::ProperNoun;
                }
            }
            // Coordination carries proper-noun-hood ACROSS the conjunction. The
            // adjacency rules above stop dead at "and", so in "Jovetta and
            // Brenda" the second name stayed NounSg — it is capitalised, but it
            // is also an ordinary bulk-vocabulary word, and only the unknown
            // name got promoted. Coordinated-name predicates then never matched.
            // A modal homograph ("Will and Alice") can join a name
            // when the lexicon also records a proper-noun reading.
            let coordinated = |i: usize, t: &WordType| {
                caps[i] >= 1 && (content(t) || (*t == WordType::Auxiliary
                    && self.has_type(&words[i], &WordType::ProperNoun)))
            };
            for i in 2..words.len() {
                if coordinated(i, &tags[i])
                    && matches!(tags[i - 1], WordType::Conjunction)
                    && tags[i - 2] == WordType::ProperNoun
                {
                    tags[i] = WordType::ProperNoun;
                }
            }
            for i in (0..words.len().saturating_sub(2)).rev() {
                if coordinated(i, &tags[i])
                    && matches!(tags[i + 1], WordType::Conjunction)
                    && tags[i + 2] == WordType::ProperNoun
                {
                    tags[i] = WordType::ProperNoun;
                }
            }

        });

        // Pin lexically-plural irregular nouns to NounPl. Morphology has no "-s"
        // to key on, and the registry/context step lands several of them on
        // NounSg, which then fails plural agreement ("people were", "the police
        // are"). These words take a plural verb in ordinary use, so fix the tag
        // before the agreement walk (and downstream rules) sees it.
        {
            const IRREG_PL: &[&str] = &[
                "people", "children", "men", "women", "mice", "feet", "teeth",
                "geese", "oxen", "police", "clergy", "cattle", "folk",
            ];
            for (i, w) in words.iter().enumerate() {
                if matches!(tags[i], WordType::NounSg)
                    && IRREG_PL.contains(&w.to_lowercase().as_str())
                {
                    tags[i] = WordType::NounPl;
                }
            }
        }

        // Wh-SUBJECT question + strong past verb ("Who saw them?", "Who read the
        // book?"). A wh subject is 3rd-singular, so a genuine present-plural
        // verb after it is ungrammatical ("Who eat the food?"). But strong pasts
        // that are also noun/verb homographs land on VerbPl by load order —
        // "saw" tags VerbPl (to saw wood), not VerbPast (to see). Prefer the
        // past reading so the wh-subject frames can require VerbSg/VerbPast and
        // reject the plural, instead of a permissive VerbPl slot that lets
        // "Who eat the food?" through.
        //
        // Guarded to the SUBJECT wh-words: "how" must keep its VerbPl reading
        // ("How come you are late?" — "come" also has a past-participle
        // registration and would otherwise retag).
        {
            // NB: at this point "saw" is still NounSg (the cutting tool) — the
            // noun→verb promotion runs later — so the incoming tag is matched
            // loosely and the past reading is confirmed via has_type instead.
            if words.len() >= 2
                && matches!(words[0].to_lowercase().as_str(), "who" | "what")
                && matches!(tags[1], WordType::NounSg | WordType::VerbPl | WordType::VerbBase)
                && self.has_type(&words[1].to_lowercase(), &WordType::VerbPast)
            {
                tags[1] = WordType::VerbPast;
            }
        }

        // Nominalized-adjective class noun + plural verb ("the enslaved were
        // freed", "the poor are many", "the oppressed have risen"). These head a
        // plural class-of-people NP when the verb is plural, but stay singular with
        // a singular verb ("the accused was guilty"), so re-tag to NounPl only when
        // a plural verb (are/were/have, or a non-3sg present) follows.
        {
            const NOMINAL_ADJ: &[&str] = &[
                "poor", "rich", "wealthy", "elderly", "enslaved", "oppressed",
                "accused", "deceased", "faithful", "needy", "privileged",
                "persecuted", "marginalized", "downtrodden", "disabled",
                "unemployed", "homeless", "wounded", "young", "old", "free",
                "dead", "brave",
            ];
            for i in 1..words.len().saturating_sub(1) {
                if !matches!(tags[i], WordType::NounSg)
                    || !NOMINAL_ADJ.contains(&words[i].to_lowercase().as_str())
                {
                    continue;
                }
                let prev_det = matches!(words[i - 1].to_lowercase().as_str(),
                    "the" | "these" | "those");
                let next = words[i + 1].to_lowercase();
                let plural_verb = matches!(next.as_str(), "were" | "are" | "have")
                    || matches!(tags[i + 1], WordType::VerbPl);
                if prev_det && plural_verb {
                    tags[i] = WordType::NounPl;
                }
            }
        }

        // Cardinal numeral as an elliptical plural nominal ("the two are equal",
        // "the three were freed"): a cardinal (>= 2) after the/these/those and NOT
        // followed by a noun heads a plural noun phrase. Re-tag it NounPl so it
        // takes a plural verb. (A cardinal before a noun — "the two texts" — is a
        // modifier and is left alone.)
        {
            const SMALL_CARDINALS: &[&str] = &[
                "two", "three", "four", "five", "six", "seven", "eight", "nine",
                "ten", "eleven", "twelve", "dozen", "hundred", "thousand", "million",
                "both", "few", "many", "several",
            ];
            for i in 1..words.len() {
                if !SMALL_CARDINALS.contains(&words[i].to_lowercase().as_str()) {
                    continue;
                }
                let prev_det = matches!(words[i - 1].to_lowercase().as_str(),
                    "the" | "these" | "those");
                let next_noun = words.get(i + 1).map_or(false, |_| {
                    matches!(tags.get(i + 1),
                        Some(WordType::NounSg) | Some(WordType::NounPl)
                        | Some(WordType::Adjective))
                });
                if prev_det && !next_noun
                    && matches!(tags[i], WordType::NounSg | WordType::Number)
                {
                    tags[i] = WordType::NounPl;
                }
                // The same ellipsis as a verb's OBJECT ("he gave five to his
                // sister", "she bought three", "I have two"): the counted noun
                // was named earlier. Gated on an action verb right before it (a
                // copula — "she is five", "it was ten" — is a predicate, not an
                // object) and on nothing countable after it ("bought three
                // apples", "lost two hundred", "five more").
                let prev_verb = matches!(tags[i - 1],
                    WordType::VerbSg | WordType::VerbPl | WordType::VerbPast | WordType::VerbBase);
                let next_counted = matches!(tags.get(i + 1),
                    Some(WordType::NounSg | WordType::NounPl | WordType::Adjective
                        | WordType::Number | WordType::Adverb));
                if prev_verb && !next_counted && tags[i] == WordType::Number {
                    tags[i] = WordType::NounPl;
                }
            }
        }

        let is_noun = |t: &WordType| matches!(t, WordType::NounSg | WordType::NounPl);
        let is_verbish = |t: &WordType| matches!(t,
            WordType::VerbSg | WordType::VerbPl | WordType::VerbBase
            | WordType::VerbPast | WordType::VerbIng | WordType::VerbBe | WordType::Auxiliary);
        let is_subject = |t: &WordType| matches!(t,
            WordType::NounSg | WordType::NounPl | WordType::PronounSubj | WordType::PronounSg3);

        let can_be_verb = |w: &str| {
            self.words.get(w).map_or(false, |ts| ts.iter().any(|t| matches!(t,
                WordType::VerbSg | WordType::VerbPl | WordType::VerbBase | WordType::VerbPast)))
                || tag_verb_dynamically(self, w).is_some()
        };
        let can_be_noun = |w: &str| {
            self.words.get(w).map_or(false, |ts| ts.iter().any(is_noun))
                || detect_noun_form(self, w).is_some()
        };
        let can_be_adverb = |w: &str| {
            self.words.get(w).map_or(false, |ts| ts.iter().any(|t| *t == WordType::Adverb))
        };
        // Choose the verb/noun form from morphology so the result is deterministic
        // (tag_verb_dynamically/detect_noun_form iterate hash sets and are not
        // order-stable). A trailing "-s" marks a 3rd-person-singular verb or a
        // plural noun ("plays", "runs" / "reports"); anything else is the base
        // verb / singular noun. Agreement is then verified in match_slots.
        let has_s_suffix = |w: &str| w.ends_with('s') && !w.ends_with("ss");
        let verb_form = |w: &str| if has_s_suffix(w) { WordType::VerbSg } else { WordType::VerbPl };
        // Irregular plurals have no "-s", so the suffix test would wrongly call
        // them singular ("people", "children", "men"). Pin the common ones plural.
        let noun_form = |w: &str| {
            const IRREGULAR_PLURALS: &[&str] = &[
                "people", "children", "men", "women", "mice", "feet", "teeth",
                "geese", "oxen", "police", "clergy", "cattle", "folk",
            ];
            // A word whose only registered noun reading is SINGULAR is
            // singular whatever it ends in: "gas", "bus", "lens" are not
            // plurals ("erupts rock and gas" read `gas` as NounPl).
            let sg_only = self.has_type(w, &WordType::NounSg) && !self.has_type(w, &WordType::NounPl);
            if (has_s_suffix(w) && !sg_only) || IRREGULAR_PLURALS.contains(&w) {
                WordType::NounPl
            } else {
                WordType::NounSg
            }
        };

        let is_finite = |t: &WordType| matches!(t,
            WordType::VerbSg | WordType::VerbPl | WordType::VerbBase | WordType::VerbPast | WordType::VerbBe);
        let is_main_verb_tag = |t: &WordType| matches!(t,
            WordType::VerbSg | WordType::VerbPl | WordType::VerbBase | WordType::VerbPast);

        // 0-poss. Prenominal possessive determiner. "his", "their", "my", "our",
        //    "your" (and "her", "its") are possessive DETERMINERS when they head a
        //    noun phrase ("his mother", "their journey", "my best work"), but the
        //    lexicon also lists them as pronouns and the resolver had picked
        //    PronounSubj — making "His father was a farmer" parse as two subjects.
        //    Before an adjective, noun, number, ordinal or participle they are
        //    determiners. (A clause-final possessive pronoun — "the book is his" —
        //    is not followed by such a token and stays a pronoun.)
        const POSSESSIVE_DETS: [&str; 7] =
            ["his", "her", "its", "their", "my", "our", "your"];
        for i in 0..words.len().saturating_sub(1) {
            if POSSESSIVE_DETS.contains(&words[i].as_str())
                && !matches!(tags[i], WordType::Determiner)
                && matches!(tags[i + 1],
                    WordType::NounSg | WordType::NounPl | WordType::Adjective
                    | WordType::Number | WordType::Ordinal | WordType::VerbPast
                    | WordType::VerbIng)
            {
                tags[i] = WordType::Determiner;
            }
        }

        // 0-poss2. Object "her". "her" defaults to the possessive determiner, and
        //    nothing demotes it back, so a clause-final / pre-non-noun "her" after
        //    a verb or preposition stays a (headless) determiner and the object is
        //    lost ("remembers her", "told her", "with her", "gave her a book").
        //    In that position it is the OBJECT pronoun; before a noun/adjective
        //    head it remains the possessive determiner ("her book", "her own work").
        for i in 1..words.len() {
            if words[i] != "her" || !matches!(tags[i], WordType::Determiner) {
                continue;
            }
            let next_is_head = matches!(tags.get(i + 1), Some(
                WordType::NounSg | WordType::NounPl | WordType::Adjective
                | WordType::Number | WordType::Ordinal
                | WordType::VerbPast | WordType::VerbIng));
            let prev_licenses_obj = matches!(tags[i - 1],
                WordType::VerbSg | WordType::VerbPl | WordType::VerbBase
                | WordType::VerbPast | WordType::VerbBe | WordType::VerbIng
                | WordType::Auxiliary | WordType::Preposition);
            if !next_is_head && prev_licenses_obj {
                tags[i] = WordType::PronounObj;
            }
        }

        // 0-dem. Demonstrative determiner. "this"/"that"/"these"/"those" before a
        //    noun or adjective head a noun phrase ("this address", "that decision",
        //    "these people"), but the resolver may pick PronounSubj (the bare "this
        //    works" reading). Before a noun/adjective they are determiners. (A bare
        //    demonstrative subject — "this is good" — is not followed by such a head
        //    and stays a pronoun.)
        // (Only this/these/those — "that" is excluded because it is also the
        // complementiser/relativiser "in order that all could hear", "the law that
        // Congress passed", which must not be retagged to a determiner.)
        for i in 0..words.len().saturating_sub(1) {
            if matches!(words[i].as_str(), "this" | "these" | "those")
                && !matches!(tags[i], WordType::Determiner)
                && matches!(tags[i + 1],
                    WordType::NounSg | WordType::NounPl | WordType::Adjective)
            {
                tags[i] = WordType::Determiner;
            }
        }

        // 0-mod. Modal auxiliary homograph. "can"/"will"/"may"/"might" are also
        //    nouns ("a can", "a will") and may resolve to a noun; before a base or
        //    plural verb they are the modal auxiliary ("the man can educate",
        //    "they will fight", "she may know"). Guarded by the following verb so a
        //    genuine noun ("the can", "his will") is untouched.
        for i in 0..words.len().saturating_sub(1) {
            if matches!(words[i].as_str(),
                "can" | "will" | "may" | "might" | "must" | "shall")
                && !matches!(tags[i], WordType::Auxiliary | WordType::ProperNoun)
                && matches!(tags[i + 1], WordType::VerbBase | WordType::VerbPl)
            {
                tags[i] = WordType::Auxiliary;
            }
        }

        // 0-rel. Relative-clause verb. A verb-homograph noun directly after the
        //    subject relativiser "who"/"which" heads the relative clause's verb
        //    ("those who RISE through terror", "people who COUNT", "a force that
        //    BINDS") — not a noun. Retag to a finite verb when the word has a verb
        //    reading in the lexicon.
        for i in 1..words.len() {
            if matches!(words[i - 1].as_str(), "who" | "which")
                && matches!(tags[i], WordType::NounSg | WordType::NounPl)
            {
                if let Some(types) = self.get_types(&words[i]) {
                    if types.iter().any(|t| matches!(t, WordType::VerbBase
                        | WordType::VerbPl | WordType::VerbSg | WordType::VerbPast)) {
                        tags[i] = if has_s_suffix(&words[i]) {
                            WordType::VerbSg
                        } else {
                            WordType::VerbPl
                        };
                    }
                }
            }
        }

        // 0-part. Phrasal-verb particle. A particle ("give UP", "carry OUT", "set
        //    UP", "the bomb went OFF", "broke DOWN") directly after a verb may
        //    resolve to a verb of its own (up/out/down also have verb readings),
        //    splitting one phrasal verb into two. After a verb form it is the
        //    adverbial particle.
        // (Only when a SUBJECT precedes the verb — a declarative phrasal verb "he
        // gave UP", "they carried OUT". A sentence-initial imperative "Hurry up",
        // "Please sit down" has no subject and is left to the imperative patterns.)
        for i in 1..words.len() {
            if matches!(words[i].as_str(),
                "up" | "out" | "off" | "down" | "over" | "away" | "back"
                | "along" | "forward" | "apart" | "aside" | "ahead")
                && matches!(tags[i], WordType::VerbBase | WordType::VerbPl
                    | WordType::VerbSg | WordType::VerbPast)
                && matches!(tags[i - 1], WordType::VerbBase | WordType::VerbPl
                    | WordType::VerbSg | WordType::VerbPast | WordType::VerbIng)
                && tags[..i - 1].iter().any(|t| matches!(t,
                    WordType::PronounSubj | WordType::ProperNoun
                    | WordType::Determiner | WordType::NounSg | WordType::NounPl))
            {
                tags[i] = WordType::Adverb;
            }
        }

        // 0-one. The numeral "one" as an indefinite determiner ("contains one
        //    genuine irony", "one man stood", "one final question"). Before an
        //    adjective or a singular noun it heads the noun phrase like "a/an"; it
        //    stays a Number before another number ("one hundred") or standing alone.
        for i in 0..words.len().saturating_sub(1) {
            if words[i] == "one"
                && matches!(tags[i], WordType::Number)
                && matches!(tags[i + 1], WordType::Adjective | WordType::NounSg)
            {
                tags[i] = WordType::Determiner;
            }
        }

        // 0-one-pro. The pronoun "one" after a demonstrative or quantifier
        //    ("I don't know that ONE.", "I like this ONE.", "That ONE is
        //    broken."): the phrase's head, as "the one" already is. Found in a
        //    conversation with Aeterna (2026-12-28), where "I don't know that
        //    one." was rejected and "I don't know that answer." was not. Only
        //    when nothing that could continue the phrase follows: "that one
        //    person" keeps its determiner, "one plus one" its number.
        for i in 1..words.len() {
            let next_continues = i + 1 < words.len()
                && (matches!(tags[i + 1], WordType::NounSg | WordType::NounPl | WordType::Adjective
                    | WordType::Number | WordType::ProperNoun)
                    || matches!(words[i + 1].as_str(),
                        "plus" | "minus" | "times" | "of" | "hundred" | "thousand" | "million"));
            if words[i] == "one"
                && matches!(tags[i], WordType::Number)
                && matches!(tags[i - 1], WordType::Determiner)
                && matches!(words[i - 1].as_str(),
                    "this" | "that" | "which" | "each" | "every" | "any" | "another")
                && !next_continues
            {
                tags[i] = WordType::NounSg;
            }
        }

        // 0-objcomp. Object-complement adjective: "it will drive you INSANE",
        //    "that made him ANGRY", "call me CRAZY". A word with an adjective
        //    reading, sitting clause-finally after a verb + object pronoun, is
        //    the complement predicated of that object — but the resolver
        //    preferred a noun reading there (a second object), so "drive you
        //    insane" tagged NounSg and could not parse.
        //
        //    Guarded tightly: the word must HAVE an adjective reading, so a real
        //    second object is untouched ("gave him money", "made him lunch" —
        //    neither is an adjective), and it must be the last content word, so
        //    a noun that continues the phrase is not stolen.
        for i in 2..words.len() {
            let clause_final = words[i + 1..]
                .iter()
                .all(|w| !w.chars().any(|c| c.is_alphanumeric()));
            if clause_final
                && matches!(tags[i], WordType::NounSg)
                && matches!(tags[i - 1], WordType::PronounObj)
                && matches!(
                    tags[i - 2],
                    WordType::VerbBase | WordType::VerbPast | WordType::VerbSg | WordType::VerbPl
                )
                && self.has_type(&words[i], &WordType::Adjective)
            {
                tags[i] = WordType::Adjective;
            }
        }

        // 0-one-of. Partitive "one of my mothers", "one of the dogs". Here "one"
        //    heads the phrase exactly as "some"/"each"/"many" do, and those all
        //    resolve Determiner — so the partitive patterns fired for every
        //    quantifier EXCEPT this one, and "One of my mothers is named
        //    Jovetta." was rejected while "Each of the boys is tall." passed.
        //    Depending on what follows, "one" arrives here as Number or as
        //    Adjective, so both readings are retagged.
        for i in 0..words.len().saturating_sub(1) {
            if words[i] == "one"
                && matches!(tags[i], WordType::Number | WordType::Adjective)
                && words[i + 1] == "of"
            {
                tags[i] = WordType::Determiner;
            }
        }

        // 0-ptcp. Attributive past participle. A past-participle verb form between a
        //    determiner/adjective and a noun head is adjectival ("the FREED slaves",
        //    "the ENSLAVED people", "a RESPECTED leader", "the ACCUSED men"), not
        //    the clause's finite verb. Restricted to a determiner/adjective on the
        //    left so a real subject+verb ("the man WALKED", "he quickly RAN home")
        //    is untouched.
        for i in 1..words.len().saturating_sub(1) {
            if matches!(tags[i], WordType::VerbPast)
                && matches!(tags[i - 1], WordType::Determiner | WordType::Adjective)
                && matches!(tags[i + 1], WordType::NounSg | WordType::NounPl
                    | WordType::Adjective)
            {
                tags[i] = WordType::Adjective;
            }
        }

        // 0-sup. Superlative/degree "most"/"least". Before an adjective, adverb, or
        //    a participle used adjectivally ("the MOST influential abolitionist",
        //    "the MOST widely known leader", "the LEAST likely outcome"), these are
        //    degree adverbs, not the quantifier noun. Left as-is before a bare noun
        //    ("most people", "most of them"), where they are quantifiers.
        for i in 0..words.len().saturating_sub(1) {
            if matches!(words[i].as_str(), "most" | "least")
                && !matches!(tags[i], WordType::Adverb)
                && matches!(tags[i + 1],
                    WordType::Adjective | WordType::Adverb | WordType::VerbPast)
            {
                tags[i] = WordType::Adverb;
                // A following past participle here is adjectival ("known", "freed",
                // "respected" leader), not a finite verb.
                if matches!(tags[i + 1], WordType::VerbPast) {
                    tags[i + 1] = WordType::Adjective;
                }
            }
        }

        // 0-mon. Month homograph. "May" (a modal) and "March"/"August" (also a
        //    verb/adjective) are months when directly before a day number
        //    ("May 29 1851", "March 3", "on August 1"). Retag to the proper noun so
        //    the date parses instead of reading "may" as a modal auxiliary.
        for i in 0..words.len().saturating_sub(1) {
            if matches!(words[i].as_str(), "may" | "march" | "august")
                && !matches!(tags[i], WordType::ProperNoun)
                && matches!(tags[i + 1], WordType::Number)
            {
                tags[i] = WordType::ProperNoun;
            }
        }
        //    The month with no day number ("planted tomatoes in May", "closed
        //    since May", "in early May"). Gated on the WORD before (a temporal
        //    preposition or month modifier) and on there being no verb after it,
        //    so the modal ("they may go", "if we may", "this may be") is untouched.
        for i in 1..words.len() {
            if words[i] == "may"
                && !matches!(tags[i], WordType::ProperNoun)
                && matches!(words[i - 1].as_str(),
                    "in" | "by" | "since" | "until" | "till" | "during" | "through"
                    | "throughout" | "from" | "of" | "before" | "after" | "early"
                    | "late" | "mid" | "last" | "next")
                && !tags.get(i + 1).is_some_and(|t| matches!(t,
                    WordType::VerbBase | WordType::VerbPl | WordType::VerbSg
                    | WordType::VerbPast | WordType::VerbBe | WordType::Adverb
                    | WordType::Auxiliary))
            {
                tags[i] = WordType::ProperNoun;
            }
        }

        // 0-neg. "no longer" / "no more" adverbial ("it is no longer a choice",
        //    "they could no longer wait"). "no" resolves to an interjection/
        //    determiner and "longer"/"more" to a noun, but together they are a
        //    degree adverbial — tag both Adverb so they don't break the clause.
        for i in 0..words.len().saturating_sub(1) {
            if words[i] == "no" && matches!(words[i + 1].as_str(), "longer" | "more") {
                tags[i] = WordType::Adverb;
                tags[i + 1] = WordType::Adverb;
            }
            // Negative determiner "no" heading a noun phrase ("no contradiction",
            // "no choice", "no money", "no other option"). It otherwise resolves to
            // an interjection, which breaks the clause. (The "no longer/more"
            // adverbial above is handled first and skips this.)
            else if words[i] == "no"
                && words[i + 1] != "matter" // concessive "no matter how/what…"
                && !matches!(tags[i], WordType::Determiner)
                && matches!(tags[i + 1], WordType::NounSg | WordType::NounPl
                    | WordType::Adjective)
            {
                tags[i] = WordType::Determiner;
            }
        }

        // 0-pre. Sentence-initial plural-noun homograph. A declarative cannot
        //    open with a finite 3rd-person-singular verb, so a first word tagged
        //    VerbSg that also has a plural-noun reading is the subject head
        //    ("Ducks never fly", "Horses neigh" — not the verbs duck/horse).
        //    Perception-verb fragments ("Smells like rain") are retagged back to
        //    verbs by rule 0b below.
        //    EXCEPT a do-operator. "does" has a plural-noun reading (the plural
        //    of the deer, doe), so this rule turned every "Does it take long?"
        //    into a noun phrase and the question lost its operator. An inverted
        //    do-operator is exactly what a question opens with, which is the one
        //    case the rule's own premise — "a declarative cannot open with a
        //    finite verb" — does not cover.
        if matches!(tags.first(), Some(WordType::VerbSg))
            && can_be_noun(&words[0])
            && !(matches!(words[0].as_str(), "do" | "does" | "did")
                && words.len() > 1
                && is_subject(&tags[1]))
        {
            tags[0] = noun_form(&words[0]);
        }

        // 0-pn. Sentence-initial proper-noun homograph. A surname/given name that
        //    is also an ordinary word ("Brown", "King", "White", "Young") may
        //    resolve to its common reading (the colour adjective "brown", the noun
        //    "king") and then fail as a clause subject. When such a word opens the
        //    sentence, is a registered proper noun, and is directly followed by a
        //    finite verb, it is the proper-noun subject ("Brown sailed to England",
        //    "King spoke", "White testified"). Gated to a clearly finite verb
        //    (past / be / auxiliary / 3sg) so an imperative or a genuine
        //    adjective+noun opening ("Free men fought") is untouched.
        //    AGREEMENT is what arbitrates this, and it is the one piece of
        //    context a capital letter can never supply. A proper noun is
        //    third-person SINGULAR, so it cannot be the subject of a plural
        //    verb: "Parks are open on Sunday." is about parks, and reading the
        //    name there would both lose the sentence and manufacture an
        //    agreement error for the validator to reject. So a word that ALSO
        //    has a plural-noun reading keeps it in front of a plural verb.
        //    "Parks refused to move." is untouched — VerbPast is number-neutral
        //    and carries no evidence either way, which is exactly when the
        //    name reading should win.
        let plural_verb_follows = words.len() >= 2
            && (tags[1] == WordType::VerbPl
                || (tags[1] == WordType::VerbBe
                    && matches!(words[1].as_str(), "are" | "were")));
        let has_plural_noun_reading = !words.is_empty()
            && self
                .words
                .get(&words[0])
                .is_some_and(|ts| ts.iter().any(|t| *t == WordType::NounPl));
        //    A THIRD-SINGULAR verb opener qualifies too ("Mars is smaller than
        //    Earth.", read as the verb "mar"): a declarative never opens on a
        //    finite verb immediately followed by another, so the pair is only
        //    analysable with the first as the subject.
        if words.len() >= 2
            && matches!(tags[0], WordType::Adjective | WordType::NounSg | WordType::NounPl
                | WordType::VerbSg)
            && self.has_type(&words[0], &WordType::ProperNoun)
            && matches!(tags[1], WordType::VerbPast | WordType::VerbBe
                | WordType::Auxiliary | WordType::VerbSg)
            && !(plural_verb_follows && has_plural_noun_reading)
        {
            tags[0] = WordType::ProperNoun;
        }

        // 0-deictic. A deictic time word right after a verb is its ADVERBIAL,
        //    not its object. `yesterday`, `today`, `tomorrow` and `tonight` carry
        //    noun readings ("Yesterday was fun", "today's news"), and after a
        //    transitive verb the noun reading looks like a direct object — so
        //    "The book that I read yesterday was good." stranded `was` while its
        //    control "…that I read quickly was good." passed. A copula is
        //    excluded: "The meeting is today." is a predicate, and the noun
        //    reading serves it.
        //
        //    The same holds one word further on, after a LINKING verb's
        //    predicate adjective: "I feel sad today", "She seems tired today".
        //    The noun reading there is a stray second complement, and the
        //    sentence rejected while "I feel sad." and "I am sad today." passed
        //    (found talking to Lexi; battery `examples/probe_linking_time.rs`).
        //    The copula is excluded here too, for the same reason as above.
        let verb_tag = |t: &WordType| {
            matches!(t, WordType::VerbBase | WordType::VerbPl | WordType::VerbSg | WordType::VerbPast)
        };
        // 0-last. "last" directly before a singular TIME noun is its modifier
        //    ("last night", "last year"), never the verb "to last": "I saw him
        //    last night." and "He moved to Canada last year." rejected with
        //    `last` tagged VerbBase, while "The last year was hard." passed.
        //    The verb takes a duration with an article or a plural ("It will
        //    last a year", "shoes last years"), so neither is touched.
        const TIME_NOUNS: &[&str] = &[
            "night", "week", "month", "year", "summer", "winter", "spring", "autumn", "fall",
            "time", "weekend", "morning", "evening", "afternoon", "century", "decade", "season",
            "monday", "tuesday", "wednesday", "thursday", "friday", "saturday", "sunday",
        ];
        for i in 0..words.len().saturating_sub(1) {
            if words[i] == "last"
                && TIME_NOUNS.contains(&words[i + 1].as_str())
                && verb_tag(&tags[i])
            {
                tags[i] = WordType::Adjective;
            }
        }
        for i in 1..words.len() {
            // `now` too: "I feel better now." / "I feel good now." rejected —
            // `now` took its noun reading ("the now") as an object, which
            // also stopped 0-link making `better` the predicate adjective.
            if matches!(words[i].as_str(), "yesterday" | "today" | "tomorrow" | "tonight" | "now")
                && (verb_tag(&tags[i - 1])
                    || (i >= 2 && tags[i - 1] == WordType::Adjective && verb_tag(&tags[i - 2])))
                && matches!(tags[i], WordType::NounSg)
                && self.has_type(&words[i], &WordType::Adverb)
            {
                tags[i] = WordType::Adverb;
            }
        }

        // 0-gersubj. A GERUND SUBJECT behind a do-operator: "How did surfing
        //    go?", "Does swimming help?". "How did the game go?" always
        //    passed; the -ing word kept its verb tag, so the question had
        //    two verbs and no subject. Only directly after do/does/did and
        //    directly before a bare verb ("Did he stop running?" is untouched).
        for i in 1..words.len().saturating_sub(1) {
            if matches!(words[i - 1].as_str(), "do" | "does" | "did")
                && tags[i] == WordType::VerbIng
                && matches!(tags[i + 1], WordType::VerbBase | WordType::VerbPl)
            {
                tags[i] = WordType::NounSg;
            }
        }

        // 0-vobj. A noun/verb homograph that is the OBJECT of a finite verb
        //    is the noun: "erupts rock and gas", "bought milk and bread".
        //    Verbs load first, so `rock`/`milk`/`gas` arrived as bare verbs and
        //    a description such as "A volcano is a mountain that erupts molten
        //    rock and gas." rejected. Only where the object then ENDS (sentence
        //    end, a preposition, or "and" + another such noun) — a following
        //    word could make it a serial-verb or complement reading — and never
        //    after a verb that takes a bare verb (do, let, make, help, see,
        //    hear, watch, go, come), or "did eat" and "let go" would lose
        //    their verb.
        {
            // Verbs taking a bare verb DIRECTLY ("did eat", "let go", "help
            // clean", "go eat"). see/hear/watch/feel take one only after an
            // object ("watch him dance"), so "watched dance" is a noun object.
            let bare_takers = |w: &str| {
                matches!(w,
                    "do" | "does" | "did" | "let" | "lets" | "letting" | "make" | "makes" | "made"
                    | "making" | "help" | "helps" | "helped" | "helping" | "go" | "goes" | "went"
                    | "going" | "come" | "comes" | "came" | "coming" | "bid" | "had" | "have" | "has"
                    | "having" | "doing" | "dare" | "need" | "needs" | "rather" | "better" | "try"
                    | "and")
            };
            // An -ing verb takes an object too: "stop eating LUNCH".
            let finite = |t: &WordType| matches!(t, WordType::VerbSg | WordType::VerbPast | WordType::VerbPl | WordType::VerbIng);
            let mut i = 1;
            while i < words.len() {
                let j0 = i;
                // The verb, then an optional adjective ("erupts MOLTEN rock").
                let mut k = i;
                if tags[k] == WordType::Adjective && k + 1 < words.len() {
                    k += 1;
                }
                let prev = j0 - 1;
                let homograph = |n: usize| {
                    matches!(tags[n], WordType::VerbBase | WordType::VerbPl)
                        && self.has_type(&words[n], &WordType::NounSg)
                };
                if finite(&tags[prev]) && !bare_takers(&words[prev]) && homograph(k) {
                    let ends = |n: usize| match words.get(n + 1) {
                        None => true,
                        Some(_) => tags[n + 1] == WordType::Preposition,
                    };
                    // "rock and gas": the second conjunct too.
                    let second = (words.get(k + 1).is_some_and(|w| w == "and" || w == "or")
                        && k + 2 < words.len()
                        && (homograph(k + 2) || matches!(tags[k + 2], WordType::NounSg | WordType::NounPl))
                        && ends(k + 2))
                    .then_some(k + 2);
                    let second_too = second.filter(|&n| homograph(n));
                    if ends(k) || second.is_some() {
                        tags[k] = WordType::NounSg;
                        if let Some(n) = second_too {
                            tags[n] = WordType::NounSg;
                        }
                    }
                }
                i += 1;
            }
        }

        // 0-better. A clause-final better/worse after a verb is its MANNER
        //    adverb ("I could have done better.", "You could do better."), or
        //    the predicate adjective after be or a linking verb ("I could have
        //    been better.", "I feel better."). Both carry a verb reading ("to
        //    better"), which needs an object and so cannot close the clause —
        //    every one of these rejected, and "She did better." passed only as
        //    emphatic "did" + bare verb. "had better" is the modal idiom and is
        //    left alone. "than"/a time word may follow ("did better than me").
        for i in 1..words.len() {
            if !matches!(words[i].as_str(), "better" | "worse")
                || !matches!(tags[i], WordType::VerbBase | WordType::VerbPl)
                || words[i - 1] == "had"
            {
                continue;
            }
            let closes = match words.get(i + 1) {
                None => true,
                Some(w) => w == "than" || tags[i + 1] == WordType::Adverb,
            };
            let prev = &tags[i - 1];
            if !closes || !(verb_tag(prev) || matches!(prev, WordType::VerbBe | WordType::VerbIng)) {
                continue;
            }
            let linking = matches!(prev, WordType::VerbBe)
                || matches!(words[i - 1].as_str(),
                    "been" | "be" | "being" | "feel" | "feels" | "felt" | "feeling" | "look" | "looks"
                    | "looked" | "seem" | "seems" | "seemed" | "get" | "gets" | "got" | "getting"
                    | "become" | "becomes" | "became" | "sound" | "sounds" | "sounded");
            tags[i] = if linking { WordType::Adjective } else { WordType::Adverb };
        }

        // 0-gerund. A gerund OBJECT is a noun phrase. "Ada likes rowing." and
        //    "Do you enjoy rowing?" left the -ing word VerbIng, which only a
        //    pronoun-subject gerund pattern accepted, so "She likes rowing."
        //    passed and "Ada likes rowing." rejected. Retagged only when nothing
        //    that could be the gerund's OWN object follows (end of clause, a
        //    preposition or a conjunction), so "avoids eating the cake" keeps
        //    its verb reading. Never after a copula or auxiliary — "is rowing"
        //    is a progressive.
        //
        //    Narrow on purpose, and the zero ratchet is why: a bare "previous
        //    word is a verb" test fired after `been` (which tags VerbPast), so
        //    "He had been eating." lost its progressive. The verb must TAKE a
        //    gerund object (a closed list, by lemma) and must not itself sit
        //    in a verb chain; the preposition is `about` only, the one that
        //    asks what someone likes about an activity.
        //
        //    NOT the aspectual verbs (keep, start, begin, stop, quit, finish):
        //    their -ing is the clause's own verb phrase, not an object, and
        //    including them made "running" a noun in "He keeps running to the
        //    store." and "She stopped talking to him.".
        const GERUND_TAKERS: [&str; 16] = [
            "like", "love", "enjoy", "hate", "dislike", "prefer", "practice",
            "practise", "avoid", "miss", "mind", "try", "consider", "recommend",
            "suggest", "imagine",
        ];
        let is_verb = |t: &WordType| matches!(t, WordType::VerbBase | WordType::VerbPl
            | WordType::VerbSg | WordType::VerbPast | WordType::VerbBe | WordType::Auxiliary);
        for i in 1..words.len() {
            let takes_gerund = is_verb(&tags[i - 1])
                && !matches!(tags[i - 1], WordType::VerbBe | WordType::Auxiliary)
                && !(i >= 2 && is_verb(&tags[i - 2]))
                && GERUND_TAKERS.contains(
                    &crate::roles::verb_lemma(self, &words[i - 1], &tags[i - 1]).as_str());
            if tags[i] == WordType::VerbIng
                && (takes_gerund || words[i - 1] == "about")
                && words.get(i + 1).is_none_or(|_| matches!(tags[i + 1],
                    WordType::Preposition | WordType::Conjunction))
            {
                tags[i] = WordType::NounSg;
            }
        }

        // 0-strand. A preposition STRANDED at the end of a wh-question:
        //    "What are you excited about?" / "What are you talking about?".
        //    `about`/`around`/`through` load Adverb-first and only turn
        //    Preposition before a noun phrase, of which a stranded one has
        //    none; `of` ("afraid of?") was fine because it has no adverb reading.
        if let (Some(WordType::QuestionWord), Some(last)) = (tags.first(), words.last()) {
            let n = words.len();
            if n >= 3
                && matches!(last.as_str(), "about" | "around" | "through" | "across")
                && tags[n - 1] == WordType::Adverb
            {
                tags[n - 1] = WordType::Preposition;
            }
        }

        // 0-embwh. An EMBEDDED wh-subject keeps one tag whatever its verb's
        //    tense. "Nobody knows what happened." tagged `what` QuestionWord
        //    and validated; "Nobody knows what happens." took the PronounSubj
        //    reading before the present-tense verb and rejected — same
        //    construction, opposite verdict, decided by tense. CLAUDE.md
        //    recorded it as a RESOLUTION bug not to be papered over with
        //    patterns for both tags, so the tag is made to agree instead:
        //    between a finite matrix verb and a 3sg verb it is the question
        //    word, exactly as its past twin.
        for i in 1..words.len().saturating_sub(1) {
            if matches!(words[i].as_str(), "what" | "who")
                && tags[i] == WordType::PronounSubj
                && matches!(tags[i - 1], WordType::VerbSg | WordType::VerbPl
                    | WordType::VerbPast | WordType::VerbBase)
                && tags[i + 1] == WordType::VerbSg
            {
                tags[i] = WordType::QuestionWord;
            }
        }

        //    Its sibling with a SUBJECT: in an embedded wh-clause the word
        //    after the subject pronoun is the clause's verb. "I know what you
        //    MEAN." read `mean` as its adjective-primary reading and rejected —
        //    rule 2b promotes it in "What does this mean?", which needs a
        //    do-operator, so the embedded clause had nothing. Only mid-sentence
        //    (the wh-word must follow something), only at the end of the clause,
        //    and only for a word that can be a verb.
        for i in 3..words.len() {
            let clause_ends = matches!(tags.get(i + 1),
                None | Some(WordType::Preposition | WordType::Adverb | WordType::Conjunction));
            if tags[i - 2] == WordType::QuestionWord
                && matches!(tags[i - 1], WordType::PronounSubj | WordType::PronounSg3)
                && matches!(tags[i], WordType::Adjective | WordType::NounSg | WordType::NounPl)
                && clause_ends
                && can_be_verb(&words[i])
            {
                tags[i] = verb_form(&words[i]);
            }
        }

        // 0-whn. The noun of a wh-PHRASE. "Which book is she reading?",
        //    "Which box is the lightest?" and "How many objects is Daniel
        //    carrying?" read the noun as a verb (verbs load first), while
        //    "Which mountain is the highest?" — no verb reading — passed. After
        //    a sentence-initial which/what/whose, or how many/much, the next
        //    word heads the wh-phrase when a finite verb follows it. The do/have
        //    operators are excluded: "What DOES he want?" (does: the plural of
        //    doe) is the operator, not the phrase.
        // "How MUCH does it cost?" — with no noun after it, `much` is the
        // degree adverb of "how much", as `often` is of "how often", and the
        // do-question frames already take one there.
        if words.len() >= 4 && words[0] == "how" && words[1] == "much"
            && matches!(words[2].as_str(), "do" | "does" | "did")
        {
            tags[1] = WordType::Adverb;
        }
        if words.len() >= 3 && tags[0] == WordType::QuestionWord {
            let head = match words[0].as_str() {
                "which" | "what" | "whose" => Some(1),
                "how" if matches!(words[1].as_str(), "many" | "much") => Some(2),
                _ => None,
            };
            if let Some(h) = head {
                let operator = matches!(words[h].as_str(),
                    "do" | "does" | "did" | "have" | "has" | "had" | "is" | "are" | "was" | "were");
                let finite_next = matches!(tags.get(h + 1), Some(WordType::VerbBe | WordType::Auxiliary
                    | WordType::VerbSg | WordType::VerbPl | WordType::VerbPast));
                // Not a past verb ("What happened was…") and, after `what`,
                // not an -s verb before a SINGULAR finite verb: that is a free
                // relative ("What matters is love.", "What remains is…"). After
                // how many/much the word cannot be a verb at all.
                let next_singular = matches!(words.get(h + 1).map(String::as_str),
                    Some("is" | "was" | "has" | "does"));
                let verb_tagged = match tags[h] {
                    WordType::VerbBase | WordType::VerbPl => true,
                    // Only `what` opens a free relative; "Which books is she
                    // reading?" is the wh-phrase.
                    WordType::VerbSg => h == 2 || words[0] != "what" || !next_singular,
                    _ => false,
                };
                if !operator && finite_next && verb_tagged {
                    // Unconditionally, as a determiner's noun is: `objects` has
                    // no REGISTERED noun reading ("the objects" earns it from
                    // the determiner the same way).
                    tags[h] = if tags[h] == WordType::VerbSg && words[h].ends_with('s') {
                        WordType::NounPl
                    } else {
                        WordType::NounSg
                    };
                    if h == 2 {
                        tags[1] = WordType::Determiner;
                    }
                }
            }
        }

        // 0-more. `more` before a noun is the quantity modifier, not the
        //    degree adverb: "Max has (3) MORE marbles (than Lee)." read
        //    Adverb + noun and rejected, while "more beautiful" keeps it.
        for i in 0..words.len().saturating_sub(1) {
            if words[i] == "more"
                && tags[i] == WordType::Adverb
                && matches!(tags[i + 1], WordType::NounPl | WordType::NounSg)
            {
                tags[i] = WordType::Adjective;
            }
        }
        // 0-atfirst. "AT FIRST he made mistakes." — `first`/`last` after a
        //    clause-initial `at` is the object of the preposition, as "At
        //    NIGHT he…" is; the adverb reading left the PP without one.
        if words.len() >= 3
            && words[0] == "at"
            && matches!(words[1].as_str(), "first" | "last")
            && tags[1] == WordType::Adverb
        {
            tags[1] = WordType::NounSg;
        }
        // 0-mention. "What does HAPPY mean?" asks about a WORD, so whatever
        //    sits between the operator and a final `mean` is the subject,
        //    whatever its own part of speech. `does` took its noun reading
        //    (the plural of doe) and the sentence had no operator.
        if words.len() == 4
            && words[0] == "what"
            && matches!(words[1].as_str(), "do" | "does" | "did")
            && words[3] == "mean"
        {
            tags[1] = match words[1].as_str() {
                "do" => WordType::VerbPl,
                "does" => WordType::VerbSg,
                _ => WordType::VerbPast,
            };
            // ...but a PRONOUN there is the subject it always is: "What do
            // YOU mean?" read `you` as a noun, which "do" cannot agree with.
            tags[2] = if self.has_type(&words[2], &WordType::PronounSubj) {
                WordType::PronounSubj
            } else {
                WordType::NounSg
            };
            tags[3] = WordType::VerbBase;
        }
        // 0-timeend. A clause-final deictic time word after a predicate
        //    adjective is its adverbial ("Was the student absent TODAY?",
        //    "None of the students were absent today."). 0-deictic covers
        //    this after a LINKING verb; after be + subject + adjective the
        //    copula is not adjacent, and the noun reading was a stray
        //    second complement.
        if let Some(last) = words.len().checked_sub(1) {
            if last >= 2
                && matches!(words[last].as_str(), "yesterday" | "today" | "tomorrow" | "tonight" | "now")
                && tags[last - 1] == WordType::Adjective
                && tags[last] == WordType::NounSg
                && tags[..last - 1].contains(&WordType::VerbBe)
                && self.has_type(&words[last], &WordType::Adverb)
            {
                tags[last] = WordType::Adverb;
            }
        }

        // 0-like. `like` is a PREPOSITION in two places the verb reading cannot
        //    be: right after a be-form before a noun phrase ("He is LIKE his
        //    father") — a copula takes no finite verb — and opening a fronted
        //    phrase closed by a comma before the clause ("LIKE all mammals, it
        //    is warm-blooded"). Verbs load first, so both read `like` VerbPl and
        //    rejected. Only with a comma after the phrase, so "Like all
        //    mammals." and the imperative "Like it or not" are untouched.
        let np_start = |t: Option<&WordType>| matches!(t, Some(WordType::Determiner | WordType::PronounObj
            | WordType::ProperNoun | WordType::NounSg | WordType::NounPl | WordType::Adjective));
        for i in 0..words.len() {
            if words[i] != "like" || !self.has_type("like", &WordType::Preposition) {
                continue;
            }
            let after_be = i >= 1 && tags[i - 1] == WordType::VerbBe && np_start(tags.get(i + 1));
            let fronted = i == 0
                && np_start(tags.get(1))
                && (1..words.len().saturating_sub(2)).any(|k| {
                    comma_after(k, words.len())
                        && matches!(tags[k + 1], WordType::PronounSubj | WordType::PronounSg3
                            | WordType::Determiner | WordType::ProperNoun)
                });
            // ...and STRANDED at the end of a wh-question on a be-form ("What
            // is it LIKE?", "What was the party LIKE?"), as 0-strand does for
            // `about`. Never after a do-form: "What do you like?" is the verb.
            let stranded = i + 1 == words.len()
                && i >= 3
                && tags[0] == WordType::QuestionWord
                && tags[1] == WordType::VerbBe;
            if after_be || fronted || stranded {
                tags[i] = WordType::Preposition;
                // "Like ME, she reads": the object of the preposition.
                if fronted && tags[1] == WordType::PronounSubj {
                    tags[1] = WordType::PronounObj;
                }
            }
        }

        // 0-linkthat. "THAT SOUNDS fun." read `that` as a determiner and
        //    `sounds` as its plural noun, each holding the other in place ("It
        //    sounds fun." passed). Before a linking verb with no other finite
        //    verb after it, this/that is the subject: retag the PAIR.
        for i in 0..words.len().saturating_sub(2) {
            if matches!(words[i].as_str(), "that" | "this")
                && tags[i] == WordType::Determiner
                && matches!(words[i + 1].as_str(), "sounds" | "seems" | "looks" | "feels" | "smells" | "tastes")
                && tags[i + 1] == WordType::NounPl
                && (i == 0 || !matches!(tags[i - 1], WordType::Preposition | WordType::VerbSg
                    | WordType::VerbPl | WordType::VerbPast | WordType::VerbBase))
                && !tags[i + 2..].iter().any(|t| is_finite(t) || *t == WordType::Auxiliary)
            {
                tags[i] = WordType::PronounSubj;
                tags[i + 1] = WordType::VerbSg;
            }
        }

        // 0-advverb. A subject pronoun, a run of adverbs, then a word tagged as
        //    a noun that can be a verb: that word is the clause's verb. "I
        //    really LOVE rowing" read `love` as a noun (the adverb hid the
        //    pronoun from the context rule), while "I love rowing" and "I
        //    really like rowing" (no noun reading) passed. Only when no finite
        //    verb follows, so the word is the only verb the clause can have.
        for i in 2..words.len() {
            if !matches!(tags[i], WordType::NounSg | WordType::NounPl) || !can_be_verb(&words[i]) {
                continue;
            }
            let mut j = i;
            while j > 0 && tags[j - 1] == WordType::Adverb {
                j -= 1;
            }
            if j == i || j == 0 || !matches!(tags[j - 1], WordType::PronounSubj | WordType::PronounSg3) {
                continue;
            }
            if tags[i + 1..].iter().any(|t| is_finite(t) || *t == WordType::Auxiliary) {
                continue;
            }
            tags[i] = verb_form(&words[i]);
        }

        // 0-bepast. A clause-final word after a be-form, tagged as a noun but
        //    with a registered past reading, is a participle: "How many slices
        //    are LEFT?", "The cake was left." — `left` gained a noun reading
        //    for "to the left of", and that reading took the predicate.
        if let Some(last) = words.len().checked_sub(1) {
            if last >= 1
                && tags[last - 1] == WordType::VerbBe
                && tags[last] == WordType::NounSg
                && self.has_type(&words[last], &WordType::VerbPast)
            {
                tags[last] = WordType::VerbPast;
            }
        }

        // 0-modfr. Clause-initial MODIFIER read as the predicate. A sentence
        //    opening with a past-tagged word directly on a noun, in a clause
        //    that ALREADY has a finite verb further along, cannot be using that
        //    word as its predicate — a clause has one. It is a participial or
        //    attributive modifier of the noun beside it: "Freed slaves built
        //    the church", "Enslaved people worked the fields", "Covered wagons
        //    crossed the plains", "Rose petals covered the path".
        //
        //    This is a FRAME rule, not a capitalisation one, which is the whole
        //    point. `probe_name_context.rs` ends on this residual precisely
        //    because position 0 capitalises every word and the bit says
        //    nothing there. The determiner twin ("The rose petals covered the
        //    path") has ALWAYS tagged right — the per-word pass prefers
        //    Adjective before an NP continuation once a determiner opens the
        //    phrase. All this rule does is supply the same evidence
        //    syntactically when no determiner is present to carry it.
        //
        //    Three guards, each pinned by a control in
        //    `examples/probe_modifier_frame.rs`:
        //      - the NEXT token must be a bare noun, so "Rose bloomed early"
        //        and "Said the man who arrived" (a determiner follows) and
        //        "Gone are the days" (a verb follows) never qualify;
        //      - the later finite verb is searched from index 2, since tags[0]
        //        is itself finite and would otherwise satisfy the test;
        //    The target is ADJECTIVE unconditionally, NOT "whatever other
        //    reading the lexicon happens to list". A past participle sitting
        //    prenominally IS attributive, whether or not anyone wrote an
        //    adjective entry for it — and `freed`, `covered` and `enslaved`
        //    have none, so a rule gated on `has_type(Adjective)` left exactly
        //    the corpus's commonest words untouched. Routing them to their NOUN
        //    reading instead is worse than doing nothing: `enslaved` has one
        //    ("the enslaved"), and taking it here turns the modifier into a
        //    second head. The determiner twins settle the question — "The freed
        //    slaves built the church" has always tagged `freed` Adjective, and
        //    two sentences differing only by an article must not disagree.
        //    The opener may also arrive NOUN-tagged when it has a noun reading
        //    as well — `left` (the side) took NounSg in "Left hands moved
        //    quickly." once that sense existed, and read as a compound head.
        //    It still qualifies when it ALSO has past and adjective readings:
        //    that is exactly when the modifier reading is on offer, so a plain
        //    noun compound is never touched.
        let opener_is_past_modifier = !tags.is_empty()
            && (tags[0] == WordType::VerbPast
            || (tags[0] == WordType::NounSg
                && self.has_type(&words[0], &WordType::VerbPast)
                && self.has_type(&words[0], &WordType::Adjective)));
        if words.len() >= 3
            && opener_is_past_modifier
            && matches!(tags[1], WordType::NounSg | WordType::NounPl)
            && tags[2..].iter().any(is_finite)
        {
            tags[0] = WordType::Adjective;
        }

        // 0-premod. Determiner-less premodified subject. The sibling of 0-modfr
        //    one tense over: a sentence-initial word that is VERB-primary but
        //    also has an ADJECTIVE reading, sitting on a noun, in a clause whose
        //    finite verb comes later. "Brave men arrived." read as an imperative
        //    with object `men`, stranding the real predicate.
        //
        //    The determiner twin is again the control and again already works —
        //    "The brave men arrived." is fine, because an article triggers the
        //    per-word preference for Adjective before an NP continuation. This
        //    rule supplies that evidence when no article is there to carry it,
        //    which is exactly the gap rule 0-np leaves: 0-np repairs this shape
        //    but is gated on a Determiner.
        //
        //    NOT a narrow fix. `examples/probe_bare_premod.rs` measures the
        //    family at 14 of 34 tested adjective/verb homographs — brave,
        //    secure, humble, idle, level, round, sound, stable, tame, blunt,
        //    dull, clear, firm, quiet — every one of them breaking ONLY without
        //    the determiner.
        //
        //    The guard is the finite verb LATER in the clause, and it is what
        //    separates this from a genuine imperative. "Free the slaves." has a
        //    determiner next, not a noun; "Free men" has no following predicate
        //    at all; both are untouched. The residual risk is an imperative with
        //    a bare-noun object AND a relative clause ("Free men who suffered."),
        //    which is rarer than the shape being fixed.
        if words.len() >= 3
            && tags[0] == WordType::VerbBase
            && matches!(tags[1], WordType::NounSg | WordType::NounPl)
            && self.has_type(&words[0], &WordType::Adjective)
            && tags[2..].iter().any(is_finite)
        {
            tags[0] = WordType::Adjective;
        }

        // 0-pn2. Verb-homograph after an article. An article ("the"/"a"/"an") is
        //    never directly followed by a finite or base verb, so a token in that
        //    slot that only resolved to a verb is really the noun phrase's head or
        //    an attributive modifier — an unregistered proper noun ("the Gage
        //    version", "the Crafts put …") or a verb-primary common noun ("the
        //    crafts"). Retag it to a noun (case is unavailable here — the validator
        //    lower-cases first — so the article, not capitalization, is the signal).
        //    Restricted to true articles, so a demonstrative pronoun subject ("this
        //    varies", "these differ") is untouched; VerbPast is excluded so an "-ed"
        //    nominalized participle / reduced relative ("the accused", "the
        //    enslaved") keeps its existing handling.
        const ARTICLES: [&str; 3] = ["the", "a", "an"];
        for i in 1..words.len() {
            if ARTICLES.contains(&words[i - 1].as_str())
                && matches!(tags[i - 1], WordType::Determiner)
                && matches!(tags[i], WordType::VerbBase | WordType::VerbSg | WordType::VerbPl)
                // "the foots", "a mouses": the "-s" verb form's stem is a
                // suppletive noun (foot->feet, mouse->mice), so nominalizing it
                // would manufacture an invalid plural. Leave it as the verb.
                && !nouns::is_invalid_s_plural(&words[i])
            {
                tags[i] = noun_form(&words[i]);
            }
        }

        // 0-pn2b. Number-ambiguous invariant noun. "species", "means", "series",
        //    "crossroads", "sheep" have one form for both numbers, and the
        //    lexicon registers that form as NounPl — so "a species survives"
        //    put a NounPl subject in front of a singular verb and the agreement
        //    walk rejected a perfectly good sentence (with EMPTY grammar_issues,
        //    which is what makes this class of bug so hard to see).
        //
        //    The determiner is the only number signal these nouns have, so let
        //    it decide: a singular determiner forces NounSg, an explicitly
        //    plural one forces NounPl. "the"/"some"/"no" are number-neutral and
        //    are deliberately left alone — "the species survives" and "the
        //    species survive" are both correct, and the walk already tolerates
        //    the NounPl reading there.
        const SG_DETS: [&str; 6] = ["a", "an", "one", "each", "every", "another"];
        const PL_DETS: [&str; 7] =
            ["these", "those", "many", "several", "both", "few", "all"];
        for i in 1..words.len() {
            if !matches!(tags[i], WordType::NounPl | WordType::NounSg) {
                continue;
            }
            if !nouns::takes_no_regular_plural(&words[i]) {
                continue;
            }
            // Look back past any adjectives to the determiner ("a rare species").
            let mut d = i - 1;
            while d > 0 && matches!(tags[d], WordType::Adjective) {
                d -= 1;
            }
            if !matches!(tags[d], WordType::Determiner) {
                continue;
            }
            let det = words[d].as_str();
            if SG_DETS.contains(&det) {
                tags[i] = WordType::NounSg;
            } else if PL_DETS.contains(&det) {
                tags[i] = WordType::NounPl;
            }
        }

        // 0-plsubj. A plural noun followed by a noun/verb homograph and then a
        //    verb/noun homograph: "Bees VISIT FLOWERS to drink nectar." read as
        //    the compound "bees visit" with `flowers` its verb. A plural noun
        //    is rarely the modifier in a compound ("sports car" is the
        //    exception, not the rule), and here the middle word can be the
        //    plural verb that agrees with it and the last can be its object —
        //    so that is the reading. Only when the middle word has a plural
        //    verb reading and the last a plural noun reading, and the clause
        //    has no other finite verb to be its predicate.
        //    The singular twin is the same mistake ("The bee VISITS FLOWERS"
        //    read the compound "bee visits"), with the agreeing verb singular.
        //    Gated on an ANIMATE subject: real compounds with a plural first
        //    noun exist ("the arms race starts", "the sales team meets") and
        //    their modifiers are inanimate; a bee or a person almost never
        //    modifies a following noun.
        let animate = |w: &str| {
            let singular = w.strip_suffix('s').unwrap_or(w);
            [w, singular].iter().any(|x| matches!(nouns::animacy::lookup(x), Some(nouns::animacy::Animacy::Animate)))
        };
        //    A NAME is the singular case too ("Sam WATCHES FILMS" read the
        //    plural noun "Sam watches" with `films` its verb, which cannot
        //    even agree): a name is a person's, and gates itself.
        for i in 0..words.len().saturating_sub(2) {
            if tags[i] != WordType::ProperNoun && !animate(&words[i]) {
                continue;
            }
            // "Sam and ADA watch films": a name closing a coordinated subject
            // takes the PLURAL verb, and the coordination opens the clause.
            let coordinated = tags[i] == WordType::ProperNoun
                && i >= 2
                && words[i - 1] == "and"
                && matches!(tags[i - 2], WordType::ProperNoun | WordType::PronounSubj)
                && (i == 2 || matches!(tags[i - 3], WordType::Determiner | WordType::Conjunction));
            let agreeing = match tags[i] {
                WordType::NounPl => (WordType::NounSg, WordType::VerbPl),
                WordType::ProperNoun if coordinated => (WordType::NounSg, WordType::VerbPl),
                WordType::NounSg | WordType::ProperNoun => (WordType::NounPl, WordType::VerbSg),
                _ => continue,
            };
            if tags[i + 1] == agreeing.0
                && tags[i + 2] == WordType::VerbSg
                && self.has_type(&words[i + 1], &agreeing.1)
                && self.has_type(&words[i + 2], &WordType::NounPl)
                && !tags.iter().enumerate().any(|(j, t)| {
                    j != i + 2 && matches!(t, WordType::VerbSg | WordType::VerbPl | WordType::VerbPast | WordType::VerbBe)
                })
                && (i == 0 || coordinated || matches!(tags[i - 1], WordType::Determiner | WordType::Adjective | WordType::Number))
            {
                tags[i + 1] = agreeing.1;
                tags[i + 2] = WordType::NounPl;
            }
        }
        //    The bare case, with no homograph after it to settle anything:
        //    "John WALKS to school.", "Priya WORKS as a nurse.", "John works
        //    hard." all read the plural noun "John walks" and left the clause
        //    verbless (and then "school" took a verb reading to fill the gap),
        //    while "She walks to school." was right. A name opening the clause
        //    is a singular subject, so an -s noun/verb homograph right after
        //    it is its agreeing verb — when the clause has no other finite
        //    verb for a predicate ("Ford trucks ARE reliable" keeps the
        //    compound) and the name is not the end of a coordination ("Sam and
        //    Ada walks" is the error, not a verb to promote).
        for i in 0..words.len().saturating_sub(2) {
            if tags[i] != WordType::ProperNoun || tags[i + 1] != WordType::NounPl {
                continue;
            }
            let start = (0..=i).rev().take_while(|&j| tags[j] == WordType::ProperNoun).last().unwrap_or(i);
            if start > 0 && !matches!(tags[start - 1], WordType::Conjunction) || start > 0 && words[start - 1] == "and" {
                continue;
            }
            if self.has_type(&words[i + 1], &WordType::VerbSg)
                && !tags.iter().enumerate().any(|(j, t)| {
                    j > i + 1 && matches!(t, WordType::VerbSg | WordType::VerbPl | WordType::VerbPast | WordType::VerbBe | WordType::Auxiliary)
                })
            {
                tags[i + 1] = WordType::VerbSg;
            }
        }
        //    The same with a GERUND between: "Sofia loves drawing horses."
        //    read the compound "Sofia loves" with `horses` its verb, while
        //    "She loves drawing horses." was right. Same gates; the gerund
        //    keeps the noun reading its pronoun twin has.
        for i in 0..words.len().saturating_sub(3) {
            if tags[i] != WordType::ProperNoun && !animate(&words[i]) {
                continue;
            }
            let agreeing = match tags[i] {
                WordType::NounPl => (WordType::NounSg, WordType::VerbPl),
                WordType::NounSg | WordType::ProperNoun => (WordType::NounPl, WordType::VerbSg),
                _ => continue,
            };
            if tags[i + 1] == agreeing.0
                && words[i + 2].ends_with("ing")
                && matches!(tags[i + 2], WordType::NounSg | WordType::VerbIng)
                && tags[i + 3] == WordType::VerbSg
                && self.has_type(&words[i + 1], &agreeing.1)
                && self.has_type(&words[i + 3], &WordType::NounPl)
                && !tags.iter().enumerate().any(|(j, t)| {
                    j != i + 3 && matches!(t, WordType::VerbSg | WordType::VerbPl | WordType::VerbPast | WordType::VerbBe)
                })
                && (i == 0 || matches!(tags[i - 1], WordType::Determiner | WordType::Adjective | WordType::Number))
            {
                tags[i + 1] = agreeing.1;
                tags[i + 2] = WordType::NounSg;
                tags[i + 3] = WordType::NounPl;
            }
        }

        // 0-pastadj. An -ed adjective/past homograph straight after the clause's
        //    subject, in a clause with no finite verb, is that clause's verb:
        //    "The bakery CLOSED early.", "It closed at noon." read the adjective
        //    and left the clause verbless, while "The bakery opened early." and
        //    the transitive "The guard closed the gate." were right. The clause
        //    runs from the sentence start or a conjunction to the next
        //    conjunction; the subject is a noun phrase (determiner, adjectives,
        //    numbers before the head) or a subject pronoun. A copula ("was
        //    closed") or any other finite verb in the clause leaves it alone.
        {
            let bounds: Vec<bool> = (0..words.len()).map(|j| tags[j] == WordType::Conjunction
                || matches!(words[j].as_str(), "because" | "so" | "and" | "but" | "when"
                    | "while" | "until" | "after" | "before" | "since" | "although" | "though"))
                .collect();
            let boundary = |j: usize| bounds[j];
            for i in 1..words.len() {
                if tags[i] != WordType::Adjective
                    || !words[i].ends_with("ed")
                    || !self.has_type(&words[i], &WordType::VerbPast)
                    || !matches!(tags[i - 1], WordType::NounSg | WordType::NounPl
                        | WordType::ProperNoun | WordType::PronounSubj)
                {
                    continue;
                }
                // Walk back over the subject's modifiers to the clause start.
                let mut s = i - 1;
                while s > 0 && matches!(tags[s - 1], WordType::Determiner
                    | WordType::Adjective | WordType::Number)
                {
                    s -= 1;
                }
                if s > 0 && !boundary(s - 1) {
                    continue;
                }
                if tags[i - 1] == WordType::PronounSubj && s != i - 1 {
                    continue;
                }
                let end = (i + 1..words.len()).find(|&j| boundary(j)).unwrap_or(words.len());
                let finite = (s..end).any(|j| j != i && matches!(tags[j],
                    WordType::VerbSg | WordType::VerbPl | WordType::VerbPast
                    | WordType::VerbBe | WordType::Auxiliary));
                if !finite {
                    tags[i] = WordType::VerbPast;
                }
            }
        }

        // 0-link. A LINKING verb's complement is a predicate adjective:
        //    "They felt cozy.", "The soup tasted sour.", "She felt calm." took
        //    the word's verb or noun reading (verbs load first, so warm, clean,
        //    calm and cozy are verb-primary), while "She seemed calm." worked
        //    only because seemed has no object reading to compete. Retagged
        //    only when nothing that could be an object follows ("She felt THE
        //    cloth", "felt warm water" are untouched), and only for a word
        //    that is not a plain noun — a noun/adjective with no verb reading
        //    is a material ("He felt silk.") and stays the object it is.
        const LINKING: &[&str] = &[
            "feel", "feels", "felt", "taste", "tastes", "tasted", "smell", "smells", "smelled", "smelt",
            "sound", "sounds", "sounded", "look", "looks", "looked", "seem", "seems", "seemed",
            "appear", "appears", "appeared", "become", "becomes", "became", "grow", "grows", "grew",
            "turn", "turns", "turned", "stay", "stays", "stayed", "remain", "remains", "remained",
        ];
        //    A DEGREE adverb between them settles it outright — "was so
        //    cranky", "felt very calm": a degree adverb cannot modify a noun
        //    there — so with one, the copula counts as a linking verb too.
        const DEGREE: &[&str] = &["so", "very", "too", "quite", "really", "extremely", "rather", "terribly", "awfully"];
        const COPULA: &[&str] = &["is", "was", "are", "were", "am", "be", "been", "being"];
        for i in 1..words.len() {
            let degree = i >= 2 && DEGREE.contains(&words[i - 1].as_str());
            let v = if degree { i - 2 } else { i - 1 };
            let linking = LINKING.contains(&words[v].as_str())
                && matches!(tags[v], WordType::VerbPast | WordType::VerbSg | WordType::VerbPl | WordType::VerbBase);
            let copular = degree && COPULA.contains(&words[v].as_str());
            // A regular -ed participle is adjectival there too, though the
            // lexicon lists no adjective for it: "I feel STRESSED.", "He felt
            // betrayed.", "They stayed married." rejected while "I feel
            // worried." passed (participles are deliberately not given
            // adjective readings; see the gap-filler). Linking verbs only —
            // after a degree-marked copula the passive reading stands.
            let participle = linking
                && tags[i] == WordType::VerbPast
                && words[i].ends_with("ed")
                && words[i].len() > 4;
            if !(linking || copular)
                || tags[i] == WordType::Adjective
                || (!participle && !self.has_type(&words[i], &WordType::Adjective))
                || (!degree && is_noun(&tags[i]) && !self.has_type(&words[i], &WordType::VerbBase))
            {
                continue;
            }
            let object_follows = tags.get(i + 1).is_some_and(|t| {
                matches!(t, WordType::Determiner | WordType::PronounObj | WordType::PronounSubj | WordType::Number) || is_noun(t)
            });
            if !object_follows {
                tags[i] = WordType::Adjective;
            }
        }

        // 0-compass. A compass word directly before "of" names a RELATION —
        //    "the kitchen is NORTH of the garden" — and reads as the predicate
        //    adjective it already is after a copula. After a noun ("Is the
        //    kitchen north of the garden?") it took its noun reading and read
        //    as a compound head, so the question had no complement. With a
        //    determiner before it, it IS the noun ("the north of England").
        for i in 0..words.len().saturating_sub(1) {
            if matches!(words[i].as_str(), "north" | "south" | "east" | "west")
                && words[i + 1] == "of"
                && (i == 0 || tags[i - 1] != WordType::Determiner)
                && self.has_type(&words[i], &WordType::Adjective)
            {
                tags[i] = WordType::Adjective;
            }
        }

        // 0-pn2b'. The same nouns with NO number-marking determiner: the verb
        //    they agree with is then the only number signal, so a plural verb
        //    straight after one makes it plural. "Sheep are afraid of mice.",
        //    "Fish swim in the river." and "The sheep are white." all rejected
        //    while their singular twins passed — every plural use of an
        //    invariant noun as a subject. Restricted to TRUE invariants
        //    (`is_invariant_noun`), not the whole no-regular-plural set: "The
        //    news are good" must keep rejecting. A singular determiner still
        //    wins ("A sheep are white" stays an agreement error).
        for i in 0..words.len().saturating_sub(1) {
            if tags[i] != WordType::NounSg || !nouns::is_invariant_noun(&words[i]) {
                continue;
            }
            let mut d = i;
            while d > 0 && matches!(tags[d - 1], WordType::Adjective) {
                d -= 1;
            }
            let singular_det = d > 0 && SG_DETS.contains(&words[d - 1].as_str());
            // A base-form follower ("Fish SWIM") is the plural present only
            // when the noun opens the clause as its subject; elsewhere it may
            // be a bare infinitive ("I saw the deer run").
            let opens_clause = d == 0 || (d == 1 && tags[0] == WordType::Determiner);
            let base_as_plural = opens_clause
                && tags[i + 1] == WordType::VerbBase
                && self.has_type(&words[i + 1], &WordType::VerbPl);
            let plural_verb = matches!(words[i + 1].as_str(), "are" | "were")
                || tags[i + 1] == WordType::VerbPl
                || base_as_plural;
            if plural_verb && !singular_det {
                tags[i] = WordType::NounPl;
                if base_as_plural {
                    tags[i + 1] = WordType::VerbPl;
                }
            }
        }

        // 0-pn2c. Invariant-past verb after a singular subject. A handful of
        //    verbs spell the past exactly like the base — read, put, cut, set,
        //    hit, cost, quit, let, shut, spread, hurt, burst, cast. Whichever
        //    reading wins the type-priority contest becomes the tag, and for
        //    "read" that is VerbPl (it is in common.rs's core base-verb list,
        //    which put/cut are not). So "He read the book." tagged
        //    PronounSubj + VerbPl and the agreement walk rejected it, with
        //    EMPTY grammar_issues — while "They read the book." was fine and
        //    every other verb of the class was fine. Biographical prose says
        //    "he read" constantly, so this was a live recall bug.
        //
        //    A 3sg subject cannot take a present PLURAL verb, so in that
        //    position the past reading is the only coherent one.
        //
        //    `base_equals_past` is what keeps this narrow, and it must NOT be
        //    relaxed to "has any VerbPast reading": that also matches verbs
        //    whose PARTICIPLE equals the base (run/ran/run, come, become), and
        //    since their simple past differs, "She run quickly." is a real
        //    agreement error that has to stay rejected. The first draft used the
        //    looser test and `regression_known_verdicts` caught it.
        //
        //    VerbBase too: after an adverb the form is tagged as the base ("the
        //    day it first let him scratch its ears"), which the agreement
        //    check then rejected exactly as it once rejected "he read".
        for i in 1..words.len() {
            if !matches!(tags[i], WordType::VerbPl | WordType::VerbBase) {
                continue;
            }
            if !verbs::base_equals_past(&words[i]) {
                continue;
            }
            // Skip back over adverbs to whatever governs the verb.
            let mut d = i - 1;
            while d > 0 && matches!(tags[d], WordType::Adverb) {
                d -= 1;
            }
            // A modal, do-support, or infinitival "to" selects the BASE form,
            // so "he can read" / "he did not read" / "to read" keep VerbPl.
            if matches!(tags[d], WordType::Auxiliary) {
                continue;
            }
            if matches!(
                words[d].as_str(),
                "to" | "do" | "does" | "did" | "not" | "never" | "please"
            ) {
                continue;
            }
            let singular_subject = matches!(tags[d], WordType::NounSg | WordType::ProperNoun)
                || matches!(words[d].as_str(), "he" | "she" | "it");
            if singular_subject {
                tags[i] = WordType::VerbPast;
            }
        }

        // 0-pn3. Modal-noun homograph after an article. "the will", "a can",
        //    "the might of armies": an auxiliary cannot follow an article, so
        //    the noun reading is the only coherent one.
        for i in 1..words.len() {
            if ARTICLES.contains(&words[i - 1].as_str())
                && matches!(tags[i - 1], WordType::Determiner)
                && matches!(tags[i], WordType::Auxiliary)
                && can_be_noun(&words[i])
            {
                tags[i] = noun_form(&words[i]);
            }
        }

        // 0-pn4. Nominal coordination heading. A sentence-initial verb-tagged
        //    noun homograph followed by a conjunction whose conjunct is a NOUN
        //    is itself the first nominal conjunct ("Escape and Freedom",
        //    "Arrest and Survival" — prose headings, not imperatives). Gated on
        //    the conjunct being a noun so a genuine coordinated imperative
        //    ("Run and hide") is untouched.
        if words.len() >= 3
            && matches!(tags[0], WordType::VerbBase | WordType::VerbSg | WordType::VerbPl)
            && matches!(tags[1], WordType::Conjunction)
            && matches!(tags[2], WordType::NounSg | WordType::NounPl)
            && can_be_noun(&words[0])
        {
            tags[0] = noun_form(&words[0]);
        }

        // 0-pn5. Compound-noun heading. A sentence-initial VerbBase noun
        //    homograph directly heading a noun ("War crimes", "Key excerpts")
        //    is the compound's modifier noun. An imperative with a bare-noun
        //    object ("Play songs") reads the same shape; both resolutions
        //    validate (the compound as an NP fragment), and in prose corpora
        //    the nominal reading is overwhelmingly the intended one.
        if words.len() == 2
            && matches!(tags[0], WordType::VerbBase)
            && matches!(tags[1], WordType::NounSg | WordType::NounPl)
            && can_be_noun(&words[0])
        {
            tags[0] = noun_form(&words[0]);
        }

        // 0-pn4b. Nominal coordination tail — the mirror of 0-pn4. A FINAL
        //    verb-tagged noun homograph whose conjunction coordinates it with
        //    a preceding noun is the second nominal conjunct ("Wife and Kids",
        //    "Verdict and Sentence").
        {
            let n = words.len();
            if n >= 3
                && matches!(tags[n - 1], WordType::VerbBase | WordType::VerbSg | WordType::VerbPl)
                && matches!(tags[n - 2], WordType::Conjunction)
                && matches!(tags[n - 3], WordType::NounSg | WordType::NounPl)
                && can_be_noun(&words[n - 1])
            {
                tags[n - 1] = noun_form(&words[n - 1]);
            }
        }

        // 0-cmp. Compound tail. A FINAL verb-tagged noun homograph directly
        //    after a SINGULAR noun cannot be its clause verb (number
        //    disagreement: "the slave trade", "provenance note", "freedom
        //    summer") — it is the compound's head noun. VerbSg after NounSg
        //    ("the dog runs") agrees and is left alone.
        {
            let n = words.len();
            if n >= 2
                && matches!(tags[n - 1], WordType::VerbBase | WordType::VerbPl)
                && matches!(tags[n - 2], WordType::NounSg)
                && can_be_noun(&words[n - 1])
            {
                tags[n - 1] = noun_form(&words[n - 1]);
            }
        }

        // 0-for. "for" as a preposition. Its conjunction reading ("for he was
        //    tired") is archaic; after a noun, with no finite clause following,
        //    "for" heads a PP ("sources for further research", "abuse of power
        //    for personal protection").
        for i in 1..words.len() {
            if words[i] == "for"
                && matches!(tags[i], WordType::Conjunction)
                && matches!(tags[i - 1], WordType::NounSg | WordType::NounPl)
                && !tags[i + 1..].iter().any(|t| {
                    matches!(
                        t,
                        WordType::VerbSg | WordType::VerbPl | WordType::VerbPast | WordType::VerbBe
                    )
                })
            {
                tags[i] = WordType::Preposition;
            }
        }

        // 0-prep. Verb homograph inside a prepositional phrase. Prepositions
        //    never govern a bare finite/base verb (only "to" takes an
        //    infinitive), so the nominal reading is the coherent one ("at
        //    last", "in turn", "for further research") — looking through
        //    NP-internal modifiers to the phrase head.
        for i in 1..words.len() {
            if !matches!(tags[i - 1], WordType::Preposition) || words[i - 1] == "to" {
                continue;
            }
            let mut j = i;
            while j < words.len()
                && matches!(
                    tags[j],
                    WordType::Determiner | WordType::Adjective | WordType::Adverb
                        | WordType::Number | WordType::Ordinal
                )
            {
                j += 1;
            }
            if j < words.len()
                && matches!(tags[j], WordType::VerbBase | WordType::VerbSg | WordType::VerbPl)
                && can_be_noun(&words[j])
            {
                tags[j] = noun_form(&words[j]);
            }
        }

        // 0-inf. Infinitival "to" governs a base verb, not a noun — the inverse of
        //    0-prep. The prep→noun rules above exempt "to", but per-word
        //    resolution still defaults a noun/verb homograph to its NOUN reading
        //    after "to" ("to run", "to work"), which silently breaks the
        //    infinitive ("want to run", "ought to run", "easy to run"): the verb
        //    tags NounSg and the clause loses its non-finite verb. A pure verb
        //    ("to eat") and a verb-primary homograph ("the road to ruin") already
        //    tag as verbs here, so this only reconciles the noun-primary
        //    homographs with them.
        //
        //    Fires only where "to" is LICENSED as an infinitive marker — at the
        //    start of the clause, or right after a verb, a modal, or a predicate
        //    adjective (the licensors of a to-infinitive). A determiner/noun/
        //    pronoun before "to" leaves it prepositional ("the road to ruin",
        //    "give it to me"), and a determiner/adjective right after "to" keeps
        //    the noun reading ("to the store"), since only the IMMEDIATELY
        //    following homograph is flipped.
        for i in 0..words.len() {
            if words[i] != "to" || !matches!(tags[i], WordType::Preposition) {
                continue;
            }
            let j = i + 1;
            if j >= words.len() || !matches!(tags[j], WordType::NounSg | WordType::NounPl) {
                continue;
            }
            let can_be_base_verb = self.words.get(&words[j]).map_or(false, |ts| {
                ts.iter().any(|t| matches!(t,
                    WordType::VerbPl | WordType::VerbBase | WordType::VerbSg))
            });
            // OBJECT CONTROL also licenses it: "remind me to call John",
            // "asked him to leave", "told Ann to wait". Gated to the control
            // verbs, because a plain verb + object + "to" is usually a
            // destination ("sent him to school", school being a verb too).
            let object_control = i >= 2
                && matches!(tags[i - 1], WordType::PronounObj | WordType::ProperNoun)
                && is_object_control_verb(&words[i - 2]);
            let licensed = i == 0
                || object_control
                || matches!(tags[i - 1],
                    WordType::VerbPl | WordType::VerbSg | WordType::VerbBase
                    | WordType::VerbPast | WordType::VerbIng | WordType::Auxiliary
                    | WordType::Adjective);
            if can_be_base_verb && licensed {
                tags[j] = verb_form(&words[j]);
            }
        }

        // 0-np. Headless determiner phrase. An adjective run after a determiner
        //    needs a noun head. The per-word rule "prefer Adjective before an NP
        //    continuation" only looks at whether the NEXT word *could* be a noun,
        //    so a finite verb with a noun sense fools it: in "the fellow left" and
        //    "a safe holds the gold", left (= the left) and holds (= a ship's
        //    holds) look like heads, so fellow/safe tag Adjective and the phrase
        //    ends up with no head at all — the clause keeps no verb of its own.
        //    Where that happens, the last adjective carrying a noun reading IS
        //    the head, and the word after it is the verb.
        //
        //    MUST run before 0-adj/0-prep/1d: those nominalize a verb that sits
        //    after an attributive adjective, which would "repair" the phrase by
        //    eating the clause's only finite verb ("a safe holds…" → holds/NounPl)
        //    and leave the sentence verbless. Fixing the head first means the
        //    adjective is gone by the time they run, so they no longer fire.
        //
        //    Deliberately narrow — it only fires when the word AFTER the run is
        //    the clause's missing verb. "the + comparative" is a genuinely
        //    headless construction ("The harder you work the luckier you get",
        //    "The taller the better"), and there the run is followed by a new
        //    subject / determiner / nothing, never by a bare verb.
        for i in 0..words.len() {
            if !matches!(tags[i], WordType::Determiner) {
                continue;
            }
            let mut j = i + 1;
            while j < words.len() && matches!(tags[j], WordType::Adjective) {
                j += 1;
            }
            if j == i + 1 || j >= words.len() {
                continue; // no adjective run, or nothing follows it
            }
            let clause_has_verb = tags.iter().any(|t| is_finite(t));
            // The follower is the clause's verb when it is already tagged one,
            // or when it is a noun-tagged verb homograph in a clause that has no
            // verb at all — the per-word pass nominalizes a verb whenever the
            // PREVIOUS word merely has an adjective sense, so "a safe holds the
            // gold" arrives here as Det+Adj+NounPl. Rule 1 (missing-verb
            // promotion) restores it once the head is fixed.
            // An OBJECT must follow the promoted verb. A bare noun phrase has no
            // verb either, and promoting there invents a predicate where the NP
            // is the whole utterance: "the safe place" (nothing follows) and
            // "A Free Man in New York" (a PP follows, so `man` is still the
            // head, not a verb) are both noun phrases, and both regressed when
            // the guard was merely "something follows".
            let object_starts = |t: &WordType| {
                matches!(
                    t,
                    WordType::Determiner
                        | WordType::NounSg
                        | WordType::NounPl
                        | WordType::ProperNoun
                        | WordType::PronounObj
                        | WordType::Adjective
                        | WordType::Number
                        | WordType::Ordinal
                )
            };
            let follower_promotable = is_noun(&tags[j])
                && can_be_verb(&words[j])
                && !clause_has_verb
                && tags.get(j + 1).is_some_and(object_starts);
            let follower_is_verb = is_main_verb_tag(&tags[j]) || follower_promotable;
            if !follower_is_verb {
                continue; // headed ("the quick brown fox jumped"), or the-comparative
            }
            if let Some(k) = (i + 1..j).rev().find(|&k| can_be_noun(&words[k])) {
                tags[k] = noun_form(&words[k]);
            }
            // Promote the FOLLOWER too, not just the head. Without this the
            // clause is left with two nouns and no predicate: "The child hit the
            // ball." resolved [Det, NounSg, NounSg, Det, NounSg] and was
            // rejected, because `child` is registered as an ADJECTIVE (for
            // attributive "child care") and `hit` has a noun reading, so the
            // per-word pass nominalized both. The comment above promised "Rule 1
            // restores it once the head is fixed"; nothing did.
            //
            // Only in a clause with NO finite verb, which is what makes the verb
            // reading the sole coherent one — the same argument the head fix
            // already rests on. Controls: `kid`/`man` are not in the age
            // adjective list and were always clean, and "The child grabbed the
            // ball." never needed this, `grabbed` having no noun reading.
            if follower_promotable {
                tags[j] = verb_form(&words[j]);
            }
        }

        // 0-adj. Verb homograph directly after an attributive adjective. An
        //    adjective modifies a nominal, never a bare verb ("temporary
        //    disgrace", "personal transfer") — retag to the noun reading.
        for i in 1..words.len() {
            if matches!(tags[i - 1], WordType::Adjective)
                && matches!(tags[i], WordType::VerbBase | WordType::VerbSg | WordType::VerbPl)
                && can_be_noun(&words[i])
            {
                tags[i] = noun_form(&words[i]);
            }
        }

        // 0-prep. Place adverb that also has a PREPOSITION reading, sitting
        //    directly in front of a noun phrase. beside/behind/inside/within/
        //    above/below/beneath/beyond/outside/without/alongside are all
        //    registered BOTH ways, and the adverb reading wins on load order —
        //    so "the soup beside the boy" tagged `beside` Adverb and every
        //    layer that looks for a PP silently failed: the matcher saw no
        //    postmodifier, and the head-noun walks in semantics/ethics could not
        //    tell that "boy" sat inside one (blaming it for the predicate
        //    adjective). An NP immediately after such a word makes it a
        //    preposition; with no NP after it ("he waited inside", "the man
        //    inside was tall") the adverb reading is correct and stands.
        //
        //    The has_type guard keeps this narrow: it can only ever fire for a
        //    word the lexicon already knows is a preposition.
        //    A DEGREE adverb is excluded even when it has a preposition
        //    reading. "as" and "far" both do, and both are followed by a
        //    determiner in their idiomatic uses — "he ate as many apples as she
        //    did", "he is by far the best player" — where retagging to a
        //    preposition breaks the comparative and the idiom outright. Those
        //    two regressions are what this guard exists for.
        for i in 0..words.len().saturating_sub(1) {
            if !matches!(tags[i], WordType::Adverb)
                || !self.has_type(&words[i], &WordType::Preposition)
                || crate::lexicon::adverbs::category::is_degree(&words[i])
            {
                continue;
            }
            let opens_np = matches!(
                tags[i + 1],
                WordType::Determiner
                    | WordType::NounSg
                    | WordType::NounPl
                    | WordType::PronounObj
                    | WordType::ProperNoun
                    | WordType::Number
                    | WordType::Ordinal
            );
            if opens_np {
                tags[i] = WordType::Preposition;
            }
        }

        // 0-prep-v. The same problem one load-order earlier: "near" is a
        //    preposition, an adverb, an adjective AND a verb ("the ship neared
        //    the shore"), and since verbs load first it took a VerbBase primary.
        //    So "the soup near the boy" tagged `near` VerbBase and the clause
        //    read as two verbs.
        //
        //    Scrubbing it from the verb list would be wrong — the verb is real,
        //    and it would orphan neared/nearing. Instead: a VerbBase with a
        //    preposition reading, sitting before a noun phrase, is a preposition
        //    UNLESS something licenses the verb reading. Three guards, each
        //    earning its keep:
        //
        //      - not after a modal/auxiliary ("the ship WILL near the shore"),
        //      - not after infinitival "to" ("to near the shore"), and
        //      - only when the clause has some OTHER finite verb to survive on.
        //
        //    That last one is what protects verbs whose object looks like a PP
        //    object: "I like the boy" has no other finite verb, so `like` keeps
        //    its verb reading, while "the soup near the boy IS delicious" and
        //    "he WALKED near the house" both have one and retag safely.
        for i in 0..words.len().saturating_sub(1) {
            if !matches!(tags[i], WordType::VerbBase)
                || !self.has_type(&words[i], &WordType::Preposition)
            {
                continue;
            }
            let verb_licensed = i > 0
                && (matches!(tags[i - 1], WordType::Auxiliary)
                    || words[i - 1].eq_ignore_ascii_case("to"));
            if verb_licensed {
                continue;
            }
            let opens_np = matches!(
                tags[i + 1],
                WordType::Determiner
                    | WordType::NounSg
                    | WordType::NounPl
                    | WordType::PronounObj
                    | WordType::ProperNoun
                    | WordType::Number
                    | WordType::Ordinal
            );
            let clause_has_other_verb = tags.iter().enumerate().any(|(j, t)| {
                j != i
                    && matches!(
                        t,
                        WordType::VerbSg
                            | WordType::VerbPl
                            | WordType::VerbPast
                            | WordType::VerbBe
                            | WordType::Auxiliary
                    )
            });
            if opens_np && clause_has_other_verb {
                tags[i] = WordType::Preposition;
            }
        }

        // 0-of. Sentence-initial verb homograph heading an of-phrase. No
        //    imperative takes a bare "of" complement, so "Abuse of power",
        //    "Use of force" open nominal fragments.
        if words.len() >= 2
            && words[1] == "of"
            && matches!(tags[0], WordType::VerbBase | WordType::VerbSg | WordType::VerbPl)
            && can_be_noun(&words[0])
        {
            tags[0] = noun_form(&words[0]);
        }

        // 0-neg. Verb homograph after a negated auxiliary. Contraction
        //    expansion turns "cannot"/"won't" into "<aux> not", and the token
        //    after "not" is the clause's base verb, never a bare noun
        //    ("we cannot turn back", "they will not return"). Only fires on a
        //    noun-tagged verb homograph, so "is not a turn" (det-headed NP) and
        //    verb-only words are untouched.
        for i in 2..words.len() {
            if words[i - 1] == "not"
                && matches!(tags[i - 2], WordType::Auxiliary)
                && matches!(tags[i], WordType::NounSg | WordType::NounPl)
                && can_be_verb(&words[i])
            {
                tags[i] = verb_form(&words[i]);
            }
        }

        // 0. Relative clauses. A relative pronoun (who/which/that/whom) directly
        //    after a noun introduces a clause. When the next word is (or can be) a
        //    verb it is a subject relative ("the dog that barks", "the man who
        //    works"): tag the pronoun as a subject pronoun and promote a following
        //    noun/verb homograph to its verb form. Object relatives where a
        //    pronoun/determiner follows ("the book that she reads") are left alone.
        const REL_PRONOUNS: [&str; 4] = ["who", "which", "that", "whom"];
        for i in 1..words.len() {
            if REL_PRONOUNS.contains(&words[i].as_str()) && is_noun(&tags[i - 1]) {
                let promote_next = tags.get(i + 1).map_or(false, |t| {
                    is_main_verb_tag(t) || (is_noun(t) && can_be_verb(&words[i + 1]))
                });
                if promote_next {
                    tags[i] = WordType::PronounSubj;
                    if is_noun(&tags[i + 1]) {
                        tags[i + 1] = verb_form(&words[i + 1]);
                    }
                }
            }
        }

        // 0b. Copular "look/seem/sound … like X". A perception/linking verb
        //     immediately followed by "like" forms a copular comparison ("the
        //     poodle looks like a rat"): "like" is a preposition, not a verb, and
        //     the perception word is the clause verb — not a noun ("looks") that
        //     would wrongly make "like" the predicate. Retag both accordingly.
        const PERCEPTION_COPULA: [&str; 7] =
            ["look", "looks", "seem", "seems", "sound", "sounds", "feel"];
        const PERCEPTION_COPULA_MORE: [&str; 6] =
            ["feels", "appear", "appears", "taste", "tastes", "smell"];
        for i in 1..words.len() {
            if words[i] == "like" {
                let prev = words[i - 1].as_str();
                let is_perception = PERCEPTION_COPULA.contains(&prev)
                    || PERCEPTION_COPULA_MORE.contains(&prev)
                    || prev == "smells";
                if is_perception {
                    tags[i] = WordType::Preposition;
                    if is_noun(&tags[i - 1]) {
                        tags[i - 1] = verb_form(&words[i - 1]);
                    }
                }
            }
        }

        // 0c-link. "That SOUNDS hard." / "This looks great." A SINGULAR
        //     demonstrative cannot determine a plural noun, so "that sounds"
        //     before a predicate (an adjective, a participle, an adverb,
        //     "like", or the clause end) is pronoun + linking verb. Retagged
        //     as a PAIR: 0c below waits for a verb after the demonstrative,
        //     and the verb waits for a subject. "Those sounds are loud." (a
        //     plural demonstrative) and "I know that dogs bark." (a verb
        //     follows) are untouched.
        for i in 0..words.len().saturating_sub(1) {
            if matches!(words[i].as_str(), "this" | "that")
                && tags[i] == WordType::Determiner
                && tags[i + 1] == WordType::NounPl
                && matches!(words[i + 1].as_str(),
                    "sounds" | "looks" | "feels" | "smells" | "tastes" | "seems" | "appears" | "works" | "helps")
            {
                let predicate = match tags.get(i + 2) {
                    None => true,
                    Some(t) => matches!(t, WordType::Adjective | WordType::VerbIng | WordType::Adverb)
                        || words[i + 2] == "like",
                };
                if predicate {
                    tags[i + 1] = WordType::VerbSg;
                }
            }
        }

        // 0c. Demonstrative pronoun. "this/that/these/those" tagged as a
        //     determiner but NOT heading a noun phrase is really a demonstrative
        //     pronoun: "how big is this?", "this works", "I want that". We retag
        //     only when the next token is a finite verb or the clause ends — so a
        //     determiner use ("that dog") and a relative/complementiser "that"
        //     ("the book that I read") are left untouched.
        const DEMONSTRATIVES: [&str; 4] = ["this", "that", "these", "those"];
        for i in 0..words.len() {
            if DEMONSTRATIVES.contains(&words[i].as_str())
                && matches!(tags[i], WordType::Determiner)
            {
                let next_is_verb = match tags.get(i + 1) {
                    Some(t) => matches!(
                        t,
                        WordType::VerbBe | WordType::VerbSg | WordType::VerbPl
                            | WordType::VerbPast | WordType::Auxiliary
                    ),
                    None => false,
                };
                if next_is_verb {
                    // Subject of the following verb: "this works", "that is mine".
                    tags[i] = WordType::PronounSubj;
                } else if i + 1 == words.len() {
                    // Clause-final demonstrative pronoun. Right after a content
                    // verb or a preposition it is the object ("I want that",
                    // "all of this", "do this"); otherwise it heads its own
                    // clause as the subject.
                    let prev_is_obj_context = i > 0
                        && matches!(
                            tags[i - 1],
                            WordType::VerbPl | WordType::VerbSg | WordType::VerbPast
                                | WordType::VerbBase | WordType::Preposition
                        );
                    tags[i] = if prev_is_obj_context {
                        WordType::PronounObj
                    } else {
                        WordType::PronounSubj
                    };
                }
            }
        }

        // 0c-det. Demonstrative "that" before adjective + noun. Context-free
        //     disambiguation sees only the next word, so "that" before an
        //     adjective came out a pronoun: "I like that/PronounObj red car".
        //     After a verb, a preposition or at the start, "that" + adjectives
        //     + a noun is one noun phrase. After a noun it is left alone, since
        //     a relative "that" goes there ("the book that old men read").
        //     0c-comp below then reads a plural or a name with its own finite
        //     verb as a clause.
        for i in 0..words.len() {
            if words[i] != "that"
                || !matches!(tags[i], WordType::PronounObj | WordType::PronounSubj)
                || (i > 0
                    && !matches!(
                        tags[i - 1],
                        WordType::VerbSg | WordType::VerbPl | WordType::VerbPast | WordType::VerbBase
                            | WordType::Preposition
                    ))
            {
                continue;
            }
            let mut j = i + 1;
            while j < tags.len() && matches!(tags[j], WordType::Adjective) {
                j += 1;
            }
            if j > i + 1 && j < tags.len() && matches!(tags[j], WordType::NounSg | WordType::NounPl) {
                tags[i] = WordType::Determiner;
            }
        }

        // 0c-all. "all that" + a noun ending its phrase: "after all that rain",
        //     "with all that money". Read as a relative clause, "rain" became a
        //     verb that disagreed with "all" ("Did you mean 'all that
        //     rains'?"). Only a bare verb form with a singular-noun reading,
        //     closing the clause, is retagged, so "all that glitters" (a real
        //     relative, -s verb) is untouched.
        for i in 1..words.len() {
            if words[i] != "that" || words[i - 1] != "all" || i + 1 >= words.len() {
                continue;
            }
            let x = i + 1;
            let closes = x + 1 == words.len()
                || matches!(tags[x + 1], WordType::Preposition | WordType::Conjunction);
            if closes
                && matches!(tags[x], WordType::VerbPl | WordType::VerbBase)
                && self.has_type(&words[x], &WordType::NounSg)
            {
                tags[i] = WordType::Determiner;
                tags[x] = WordType::NounSg;
            }
        }

        // 0c-comp. Complementiser "that" before a plural or a name. A
        //     determiner "that" is singular ("that dog"; the plural is
        //     "those"), so after a verb, "that" + adjectives + a PLURAL head or
        //     a PROPER noun, followed by that noun's own finite verb, opens a
        //     clause: "critics argue that young children are tired", "the
        //     council argued that Millbrook would wither". Read as a
        //     determiner, the clause's subject became the verb's object and
        //     "argue" was reported as intransitive. The later finite verb is
        //     required, so "I remember that Monday" keeps its determiner.
        for i in 1..words.len() {
            if words[i] != "that"
                || !matches!(tags[i], WordType::Determiner)
                || !matches!(
                    tags[i - 1],
                    WordType::VerbSg | WordType::VerbPl | WordType::VerbPast | WordType::VerbBase
                )
            {
                continue;
            }
            let mut j = i + 1;
            while j < tags.len() && matches!(tags[j], WordType::Adjective) {
                j += 1;
            }
            let head = j < tags.len() && matches!(tags[j], WordType::NounPl | WordType::ProperNoun);
            let mut k = j + 1;
            if k < tags.len() && matches!(tags[k], WordType::Adverb) {
                k += 1;
            }
            let finite = k < tags.len()
                && matches!(
                    tags[k],
                    WordType::VerbBe | WordType::VerbPl | WordType::VerbSg | WordType::VerbPast
                        | WordType::Auxiliary
                );
            if head && finite {
                tags[i] = WordType::Conjunction;
            }
        }

        // 0d. Subject-form pronoun "it" in clause-final object position. "it"
        //     has no distinct object form, so the lexicon only registers it as a
        //     subject pronoun. A clause-final "it" sitting directly after a
        //     content verb or a preposition is really the object ("I will not do
        //     it", "all of it", "look at it").
        for i in 1..words.len() {
            if i + 1 == words.len()
                && words[i] == "it"
                && matches!(tags[i], WordType::PronounSubj | WordType::PronounSg3)
            {
                let prev_is_obj_context = matches!(
                    tags[i - 1],
                    WordType::VerbPl | WordType::VerbSg | WordType::VerbPast
                        | WordType::VerbBase | WordType::Preposition
                );
                if prev_is_obj_context {
                    tags[i] = WordType::PronounObj;
                }
            }
        }

        // 0e. Quantifier as a bare subject. A quantifier ("both", "all", "many",
        //     "most", "some", "several", "few", "each", "none", "neither") that is
        //     normally a determiner/adjective but is followed directly by a finite
        //     verb heads its own noun phrase as the subject ("Both were born free",
        //     "Many died in the war", "All were freed"). A following noun keeps it
        //     a determiner ("many people"), so this only fires before a verb.
        // Only sentence-INITIAL: a quantifier after a subject is a floated
        // quantifier ("The boys all left", "They both agreed"), not the subject.
        const QUANTIFIERS: [&str; 10] =
            ["both", "all", "many", "most", "some", "several", "few", "each",
             "none", "neither"];
        // The prior-tag test includes Adverb because "most" and "all" are
        // ADVERB-primary ("most beautiful", "all alone"), so the two commonest
        // members of this very list never reached the rule: "Most resumed their
        // careers." left `most` an adverb, which in turn let the attributive-
        // participle rule read `resumed` as an adjective and the sentence had no
        // verb at all. A quantifier before a finite verb is the subject
        // whichever of the three tags it happens to carry.
        // A partitive quantifier ("NONE of the students", "Are ALL of the
        // apples…") is the determiner of its phrase, as "SOME of" already
        // tags; `none` and `all` arrived NounSg there.
        for i in 0..words.len().saturating_sub(1) {
            if QUANTIFIERS.contains(&words[i].as_str())
                && words[i + 1] == "of"
                && matches!(tags[i], WordType::NounSg | WordType::Adverb | WordType::Adjective)
                && (i == 0 || matches!(tags[i - 1], WordType::VerbBe | WordType::Auxiliary
                    | WordType::VerbSg | WordType::VerbPl | WordType::VerbPast))
            {
                tags[i] = WordType::Determiner;
            }
        }
        // `none` is a registered NOUN as well, so "None were absent." never
        // reached the rule below.
        if words.len() >= 2
            && QUANTIFIERS.contains(&words[0].as_str())
            && (matches!(tags[0], WordType::Determiner | WordType::Adjective | WordType::Adverb)
                || (words[0] == "none" && tags[0] == WordType::NounSg))
        {
            // The follower may already carry its finite reading, or it may have
            // been read as an attributive ADJECTIVE — which is what happens to a
            // participle when the quantifier before it is still an adverb:
            // "Most resumed their careers." arrives as [Adverb, Adjective, Det,
            // NounPl], with no verb anywhere. Neither error moves alone, so the
            // pair is settled together, exactly as `behind bars` is above.
            let follower_is_finite = matches!(tags[1], WordType::VerbBe | WordType::VerbPast
                | WordType::VerbSg | WordType::VerbPl | WordType::Auxiliary);
            let follower_is_stranded_verb = tags[1] == WordType::Adjective
                && can_be_verb(&words[1])
                && !tags.iter().any(is_finite);
            if follower_is_finite {
                tags[0] = WordType::PronounSubj;
            } else if follower_is_stranded_verb {
                tags[0] = WordType::PronounSubj;
                tags[1] = self
                    .words
                    .get(&words[1])
                    .and_then(|ts| ts.iter().find(|t| is_main_verb_tag(t)).cloned())
                    .unwrap_or_else(|| verb_form(&words[1]));
            }
        }

        // 0-kind. "a KIND of thing". `kind` is adjective-primary ("a kind
        //    person"), so the head of the commonest partitive frame in English
        //    tagged Adjective and the noun phrase had no head. An adjective
        //    sandwiched between a determiner and "of" is that phrase's head
        //    whenever it has a noun reading at all — an adjective cannot be the
        //    complement of "of" there ("a kind of X", "a sort of X").
        for i in 1..words.len().saturating_sub(1) {
            if tags[i] == WordType::Adjective
                && matches!(tags[i - 1], WordType::Determiner)
                && words[i + 1] == "of"
                && can_be_noun(&words[i])
            {
                tags[i] = noun_form(&words[i]);
            }
        }

        // 0-nphead. A noun/verb HOMOGRAPH closing a noun phrase, where nothing
        //    downstream can rescue it.
        //
        //    Verbs load before nouns, so `land`, `bars` and `counts` are all
        //    verb-primary. Rule 1 below already demotes such a word after a
        //    NOUN, and the clause rules demote it when a finite verb follows —
        //    which is why "The land was green." resolves and
        //    "I have seen the promised land." does not. The gap is the three
        //    contexts where the homograph is the LAST word of its phrase:
        //
        //      Det + (Adjective | VerbPast) + homograph   "the promised land"
        //      Number + homograph                         "all 15 counts"
        //      Preposition + homograph                    "behind bars"
        //
        //    All three require a real finite verb to exist ELSEWHERE in the
        //    sentence, so a genuine predicate is never demoted: without that
        //    guard "The men counts." would quietly become a noun phrase instead
        //    of the agreement error it is.
        let has_other_finite = |tags: &[WordType], skip: usize| {
            tags.iter().enumerate().any(|(k, t)| k != skip && is_finite(t))
        };
        for i in 1..words.len() {
            if !is_main_verb_tag(&tags[i]) || !can_be_noun(&words[i]) {
                continue;
            }
            let prev_licenses = match tags[i - 1] {
                // "the promised land", "the whole thing"
                WordType::Adjective | WordType::VerbPast if i >= 2 => {
                    matches!(tags[i - 2], WordType::Determiner | WordType::Number)
                }
                // "15 counts", "three bars"
                WordType::Number => true,
                // "behind bars", "in counts". A preposition's object is a noun
                // phrase by definition; nothing else can follow it here —
                // EXCEPT after infinitival "to", where the next word is a bare
                // verb. Without that exclusion "how to drive a car" and "so as
                // to catch the train" both lost their infinitive.
                //
                // The exception has its own exception, and it is exact: an
                // infinitive is the BASE form, never the -s form. So a word
                // tagged VerbSg after "to" cannot be an infinitive, and "gave
                // rise to rumors" — where `rumors` took the verb reading of
                // "rumor" and left the PP without an object — is safe to
                // demote. `drive`, `catch` and every real infinitive tag
                // VerbPl/VerbBase and are untouched.
                WordType::Preposition
                    if words[i - 1] != "to" || tags[i] == WordType::VerbSg =>
                {
                    true
                }
                // "BEHIND bars". The two errors block each other: `behind` is
                // adverb-primary and the rule that would make it a preposition
                // needs a noun phrase after it, while `bars` is verb-primary and
                // needs a preposition before it. Neither moves alone, so the
                // pair is retagged together — an adverb that HAS a preposition
                // reading, directly before a noun/verb homograph, is heading a
                // bare prepositional phrase.
                WordType::Adverb
                    if self.words.get(&words[i - 1]).is_some_and(|ts| {
                        ts.iter().any(|t| *t == WordType::Preposition)
                    }) =>
                {
                    true
                }
                _ => false,
            };
            if prev_licenses && has_other_finite(&tags, i) {
                tags[i] = noun_form(&words[i]);
                if tags[i - 1] == WordType::Adverb {
                    tags[i - 1] = WordType::Preposition;
                }
            }
        }

        // 1. Compound-noun head demotion. A verb-tagged homograph sitting directly
        //    after a noun is the head of a compound noun phrase when either a real
        //    predicate verb appears earlier (object compound: "she reads the police
        //    report") or a finite verb immediately follows it (subject compound:
        //    "the police report was filed"). The "before / immediately after"
        //    guard avoids demoting the genuine verb in coordinations like
        //    "the dog runs and the cat sleeps".
        for i in 1..words.len() {
            if is_main_verb_tag(&tags[i]) && is_noun(&tags[i - 1]) && can_be_noun(&words[i]) {
                let verb_before = tags[..i].iter().any(|t| is_finite(t));
                let verb_right_after = tags.get(i + 1).map_or(false, |t| is_finite(t));
                if verb_before || verb_right_after {
                    tags[i] = noun_form(&words[i]);
                }
            }
        }

        // 1a. Post-verbal object homograph. A verb-tagged "-s" homograph sitting
        //     directly after a finite main verb is that verb's plural object, not
        //     a second finite verb ("grew crops", "saved lives", "wrote letters",
        //     "she makes cakes"). The "-s" requirement plus the boundary guard
        //     (the clause ends, or continues with a preposition/conjunction/
        //     determiner) leave bare-infinitive serial verbs ("helped run the
        //     store") and verb coordinations ("sings and plays") untouched.
        for i in 1..words.len() {
            // The governing verb may be finite ("saved lives") or a participle/
            // gerund ("opening schools", "saving lives"); both take an object.
            let prev_is_verb = is_main_verb_tag(&tags[i - 1])
                || matches!(tags[i - 1], WordType::VerbIng);
            if is_main_verb_tag(&tags[i])
                && has_s_suffix(&words[i])
                && can_be_noun(&words[i])
                && prev_is_verb
            {
                let boundary = match tags.get(i + 1) {
                    None => true,
                    Some(t) => matches!(t, WordType::Preposition
                        | WordType::Conjunction | WordType::Determiner),
                };
                if boundary {
                    tags[i] = noun_form(&words[i]);
                }
            }
        }

        // 1b. Progressive participle. A noun-tagged "-ing" homograph directly after
        //     a copula/auxiliary BE is a present participle, not a predicate noun
        //     ("the cat is running", "the hunter is hiding"). A determiner between
        //     BE and the word ("is a painting") keeps the immediate-prev guard from
        //     firing, so genuine predicate nouns are untouched. The can_be_verb
        //     guard keeps pure nouns that merely end in "-ing" as predicates
        //     ("there is something wrong", "that is everything").
        //     An intervening negator/adverb ("is not catching", "is really
        //     trying") sits between BE and the participle, so walk back over any
        //     adverbs to find the governing BE rather than only checking i-1.
        for i in 1..words.len() {
            if is_noun(&tags[i])
                && words[i].len() > 4
                && words[i].ends_with("ing")
                && can_be_verb(&words[i])
            {
                let mut j = i;
                while j > 1 && matches!(tags[j - 1], WordType::Adverb) {
                    j -= 1;
                }
                if tags[j - 1] == WordType::VerbBe {
                    tags[i] = WordType::VerbIng;
                }
            }
        }

        // 1c. Prepositional vs. coordinating "for". The coordinator "for"
        //     (= "because") introduces a clause with its own subject; the
        //     preposition "for" takes an object. When "for" was tagged a
        //     conjunction but takes an object — an object pronoun ("waiting for
        //     me"), or a noun phrase right after a verb ("looking for the key") —
        //     it is really the preposition. A following subject pronoun
        //     ("I rest, for I am tired") is left as the coordinator.
        for i in 0..words.len() {
            if words[i] == "for" && tags[i] == WordType::Conjunction {
                let next_obj_pron = matches!(tags.get(i + 1), Some(WordType::PronounObj));
                // The noun-phrase head may be a determiner, a noun, or a numeral
                // ("for two decades"), optionally behind a leading adverb ("for
                // nearly two decades", "for almost a year").
                // A gerund (VerbIng) heads a nominal gerund phrase, a valid
                // prepositional object ("imprisoned for violating his probation",
                // "famous for writing poems").
                let np_head = |t: Option<&WordType>| matches!(t, Some(
                    WordType::Determiner | WordType::NounSg | WordType::NounPl
                    | WordType::Number | WordType::VerbIng));
                let after_adv = if matches!(tags.get(i + 1), Some(WordType::Adverb))
                    { i + 2 } else { i + 1 };
                // A plural-noun/3sg-verb homograph ("for details", "for jobs",
                // "for rights") heads the object too. It is chicken-and-egg: the
                // word tags as a verb precisely BECAUSE "for" is still a
                // conjunction (a conjunction predicts a clause), and rule 0-prep
                // — which would have renamed it — already ran while "for" was
                // not yet a preposition. So accept it here and repair it below.
                // Guard: a finite verb right after the homograph means it really
                // is a clause subject ("I rest, for details matter"), which is
                // the coordinator reading.
                let homograph_obj = after_adv < words.len()
                    && matches!(tags[after_adv],
                        WordType::VerbBase | WordType::VerbSg | WordType::VerbPl)
                    && can_be_noun(&words[after_adv])
                    && !tags.get(after_adv + 1).map_or(false, |t| is_finite(t));
                let next_starts_np = np_head(tags.get(after_adv)) || homograph_obj;
                // Prepositional "for" follows the predicate it modifies: a verb, or
                // the object noun of a preceding prepositional phrase ("lived in
                // Britain for two decades"). The coordinator "for" (= "because")
                // instead follows a clause boundary and is itself followed by a new
                // subject + finite verb, so a Number/Det/Noun head with no such
                // subject is the prepositional reading.
                let prev_verbish = i > 0 && (is_verbish(&tags[i - 1])
                    || matches!(tags[i - 1], WordType::NounSg | WordType::NounPl
                        | WordType::ProperNoun | WordType::PronounObj
                        // A predicate adjective takes a for-PP complement ("famous
                        // for writing", "responsible for the deaths", "known for").
                        | WordType::Adjective
                        // A coordinated or adverb-modified PP ("rights AND for
                        // education", "not ONLY for abolition") — the coordinator
                        // "for" never follows a conjunction or an adverb + an NP.
                        | WordType::Conjunction | WordType::Adverb));
                // "as for me, …" is the fixed phrasal preposition "as for"; leave
                // its "for" as the pattern expects (a conjunction).
                let as_for = i > 0 && words[i - 1] == "as";
                // The for-to-infinitive complementiser ("I waited for her to
                // arrive", "time for us to leave") introduces an infinitival
                // clause, not a prepositional object: a nearby "to" + base verb
                // marks it, so it stays a conjunction.
                let for_to = (i + 1..words.len().min(i + 4)).any(|k| {
                    words[k] == "to"
                        && tags.get(k + 1).map_or(false, |t| matches!(t,
                            WordType::VerbBase | WordType::VerbPl))
                });
                if !for_to && !as_for && (next_obj_pron || (prev_verbish && next_starts_np)) {
                    tags[i] = WordType::Preposition;
                    // Apply rule 0-prep's repair to the object it now governs: a
                    // preposition never governs a bare finite verb.
                    if homograph_obj {
                        tags[after_adv] = noun_form(&words[after_adv]);
                    }
                }
            }
        }

        // 1c-bis. Adjective / past-participle homograph taking an object. A word
        //   listed as both an adjective and a past verb ("committed", "concerned",
        //   "dedicated") sitting AFTER a subject and BEFORE an object is the finite
        //   past verb, not a predicate adjective: an adjective cannot take a direct
        //   object ("she committed herself", "they committed a crime"). Demoting it
        //   here lets the agreement walk treat the clause as subject + verb + object.
        for i in 1..words.len().saturating_sub(1) {
            if tags[i] != WordType::Adjective {
                continue;
            }
            let also_past = self.words.get(&words[i])
                .map_or(false, |ts| ts.contains(&WordType::VerbPast));
            if !also_past {
                continue;
            }
            let prev_subj = matches!(tags[i - 1],
                WordType::PronounSubj | WordType::PronounSg3
                | WordType::NounSg | WordType::NounPl | WordType::ProperNoun);
            let next_obj = matches!(tags.get(i + 1), Some(
                WordType::Determiner | WordType::NounSg | WordType::NounPl
                | WordType::ProperNoun | WordType::PronounObj | WordType::Number));
            if prev_subj && next_obj {
                tags[i] = WordType::VerbPast;
            }
        }

        // 1d. Pre-nominal homograph demotion. A verb-tagged homograph sitting
        //     directly after a determiner (incl. a possessive like "mother's",
        //     "women's") or an attributive adjective is the noun head of that
        //     phrase, not a finite verb: English never lets a finite verb follow
        //     an attributive modifier ("a mother's fight", "women's rights",
        //     "civil liberties", "the slave power"). Demonstrative-subject
        //     determiners ("this works") were already retagged to PronounSubj by
        //     rule 0c, and subject relatives ("the man that runs") by rule 0, so a
        //     surviving Determiner/Adjective here is genuinely pre-nominal.
        for i in 1..words.len() {
            if is_main_verb_tag(&tags[i])
                && can_be_noun(&words[i])
                && matches!(tags[i - 1], WordType::Determiner | WordType::Adjective)
            {
                tags[i] = noun_form(&words[i]);
            }
        }

        // 1e. Pre-verbal adverb. A noun-tagged word that also has an adverb
        //     reading, wedged between the subject and the finite verb, is the
        //     pre-verbal adverbial in that slot ("he then moved", "she later
        //     founded a school", "they soon left") — a bare noun cannot occupy
        //     the position between a subject and its verb. then/later/now are
        //     registered as time nouns too, so the resolver had picked the noun.
        //     The same holds between an auxiliary/copula and the main verb it
        //     governs ("they were later tried", "he had then moved", "she was now
        //     living") — the time word adverbially modifies the verb phrase.
        for i in 1..words.len().saturating_sub(1) {
            if is_noun(&tags[i])
                && can_be_adverb(&words[i])
                && (is_subject(&tags[i - 1])
                    || matches!(tags[i - 1], WordType::VerbBe | WordType::Auxiliary))
                && is_finite(&tags[i + 1])
            {
                tags[i] = WordType::Adverb;
            }
        }

        // 1e2. Irregular past mis-read as a base verb. A word tagged VerbBase that
        //     ALSO has an irregular-past reading ("saw" = past of see, but also the
        //     base "to saw"; likewise some prefixed forms), sitting directly after
        //     a clause subject, is the finite past verb of that clause ("he saw a
        //     dog", "the man saw a dog"). After an auxiliary or determiner it stays
        //     a base verb / noun, so a genuine "he can saw wood" / "the saw" is
        //     untouched.
        for i in 1..words.len() {
            if matches!(tags[i], WordType::VerbBase)
                && self.has_type(&words[i], &WordType::VerbPast)
                && is_subject(&tags[i - 1])
            {
                tags[i] = WordType::VerbPast;
            }
        }

        // 1f. Attributive past participle. A VerbPast wedged between a determiner
        //     or adjective and a noun is an attributive participial adjective, not
        //     a finite verb ("an enslaved woman", "a skilled cabinetmaker", "the
        //     oppressed people", "a dramatized reconstruction", "the United
        //     States"). A finite verb cannot sit there. Guarded by the following
        //     noun so a genuine predicate ("the man walked") is untouched, and by
        //     the preceding determiner/adjective so a post-verbal participle
        //     ("was named president") stays a verb.
        //
        //     Two extensions, both measured against the prose corpus:
        //
        //     (a) ADVERB-SKIPPING. The premodifier may itself be modified — "the
        //         CAREFULLY WRITTEN books", "a WIDELY READ author" — and the bare
        //         determiner test missed those because the preceding token is an
        //         Adverb. Scan back over any adverb run to find the determiner.
        //
        //     (b) BARE object NPs, which have no determiner at all ("they saw
        //         WRITTEN books"). That shape is ambiguous with perfect aspect
        //         ("they have MADE a boy"), so it demands a PARTICIPLE-ONLY form
        //         — one that can never be a finite past, like "written"/"eaten"
        //         — and refuses to fire right after a perfect/passive auxiliary,
        //         which selects a participle outright ("she has GONE home"). The
        //         zero-ratchet and validator_constraints caught both of those
        //         cases when an earlier draft omitted the guards.
        //
        //     This rule runs HERE, late, on purpose: at the 0-* stage the noun
        //     head may still be tagged as a verb homograph ("books" resolves
        //     VerbSg until the later rules demote it), so an earlier copy of this
        //     logic silently never fired on bare objects.
        let finite = |t: &WordType| {
            matches!(
                t,
                WordType::VerbSg | WordType::VerbPl | WordType::VerbPast
                    | WordType::VerbBe | WordType::Auxiliary
            )
        };
        for i in 1..words.len().saturating_sub(1) {
            if !matches!(tags[i], WordType::VerbPast) {
                continue;
            }
            if !matches!(tags[i + 1], WordType::NounSg | WordType::NounPl) {
                continue;
            }
            // Scan back over an adverb run to whatever introduces the NP.
            let mut d = i;
            while d > 0 && matches!(tags[d - 1], WordType::Adverb) {
                d -= 1;
            }
            let np_initial = d > 0
                && matches!(tags[d - 1], WordType::Determiner | WordType::Adjective);
            let prev_is_aux = d > 0
                && matches!(
                    words[d - 1].as_str(),
                    "have" | "has" | "had" | "having"
                        | "be" | "is" | "am" | "are" | "was" | "were" | "been" | "being"
                        | "get" | "gets" | "got" | "gotten" | "getting"
                );
            let bare_object = d > 0
                && finite(&tags[d - 1])
                && !prev_is_aux
                && verbs::is_participle_only(&words[i]);
            // (c) A SENTENCE-INITIAL bare NP: "Carefully written books sold."
            //     Nothing precedes the modifier run at all. Same participle-only
            //     requirement as the bare-object case, for the same reason.
            let sentence_initial = d == 0 && verbs::is_participle_only(&words[i]);
            if !np_initial && !bare_object && !sentence_initial {
                continue;
            }
            // Some other finite verb must carry the clause, or this VerbPast is
            // the predicate and retagging would leave a subjectless fragment
            // ("That saved money.").
            if !tags.iter().enumerate().any(|(j, t)| j != i && finite(t)) {
                continue;
            }
            tags[i] = WordType::Adjective;
        }

        // 1g. Adjective before postposed "enough". In "old enough to drive",
        //     "young enough to learn", "good enough", the degree word "enough"
        //     follows the adjective it modifies. A word with an adjective reading
        //     sitting directly before "enough" is therefore that adjective, not a
        //     noun — needed since the nominalized-adjective nouns (old/young/free)
        //     would otherwise resolve to a noun head here and break the
        //     "ADJ enough to V" frame.
        for i in 0..words.len().saturating_sub(1) {
            if words[i + 1] == "enough"
                && !matches!(tags[i], WordType::Adjective)
                && self.has_type(&words[i], &WordType::Adjective)
            {
                tags[i] = WordType::Adjective;
            }
        }

        // 2. Missing-verb promotion. If nothing in the sentence is a verb, a
        //    noun-tagged homograph after the subject is the predicate verb
        //    ("the dogs run fast", "the old man walks").
        if !tags.iter().any(|t| is_verbish(t)) {
            if let Some(subj) = tags.iter().position(|t| is_subject(t)) {
                for i in (subj + 1)..words.len() {
                    // A candidate sitting directly after a determiner or
                    // attributive adjective is the head of that noun phrase
                    // ("a mother's fight", "the slave power"), not the missing
                    // predicate; one after a conjunction is a coordinated
                    // conjunct ("Wife and Kids"); one after a preposition is
                    // that preposition's object ("Justice at Last"). Skip all
                    // three so a verbless NP (a section title) stays verbless
                    // rather than inventing a verb.
                    if matches!(
                        tags[i - 1],
                        WordType::Determiner | WordType::Adjective
                            | WordType::Conjunction | WordType::Preposition
                    ) {
                        continue;
                    }
                    if is_noun(&tags[i]) && can_be_verb(&words[i]) {
                        // The invented predicate must AGREE with the subject —
                        // "the dogs run" (pl+pl) and "the old man walks"
                        // (sg+sg) promote; a compound tail like "the slave
                        // trade" (sg subject, plural/base form) does not.
                        let form = verb_form(&words[i]);
                        let subj_sg = matches!(tags[subj], WordType::NounSg);
                        let agrees = match form {
                            WordType::VerbSg => subj_sg,
                            WordType::VerbPl | WordType::VerbBase => !subj_sg,
                            _ => true, // past/participle forms carry no number
                        };
                        if agrees {
                            tags[i] = form;
                        }
                        break;
                    }
                }
            }
        }

        // 2a-do. A do-operator directly followed by a SUBJECT is the operator,
        //     never a noun. "does" carries a plural-noun reading (the plural of
        //     the deer, doe) and several earlier rules will take it: sentence
        //     -initially via 0-pre, and after a fronted wh-word when the main
        //     verb does not itself tag as a finite verb — which is why
        //     "Where does it work?" (work -> VerbPl) resolved but
        //     "What does it take?" (take -> VerbBase) did not, and why
        //     "What does it take/cost/mean?" — some of the commonest questions
        //     in English — were rejected outright.
        //
        //     Stated positively rather than by patching each rule: nothing can
        //     follow do/does/did and be its subject unless the do-word is the
        //     operator. Runs before 2b so that rule sees the operator it expects.
        for i in 0..words.len().saturating_sub(1) {
            let opens_subject_np = |t: &WordType| {
                // A pronoun subject, or the start of a subject noun phrase —
                // "What does THE MAN take?" is the same construction as
                // "What does IT take?".
                is_subject(t)
                    || matches!(t, WordType::Determiner | WordType::ProperNoun | WordType::NounSg | WordType::NounPl)
            };
            if matches!(words[i].as_str(), "do" | "does" | "did")
                && is_noun(&tags[i])
                && opens_subject_np(&tags[i + 1])
            {
                tags[i] = verb_form(&words[i]);
            }
        }

        // 2b. Do-support predicate. In an inverted do-support question the operator
        //     "do/does/did" is the only finite verb and the real predicate verb
        //     follows the subject ("Did the dog bark?", "Does the wolf hunt?").
        //     When a leading do-operator precedes the subject and no lexical verb
        //     follows it, promote the first post-subject noun homograph to a verb.
        //     The operator either opens the clause ("Did the dog bark?") or
        //     follows a fronted wh-word ("Why do dogs bark?", "Where does she
        //     work?").
        let is_do_op = |w: &str| matches!(w, "do" | "does" | "did");
        // The operator opens the clause, but a fronted ADVERB may precede the
        // wh-word ("Now, what does this mean?", "So why did he leave?"): the
        // old test looked only at positions 0 and 1, so one leading adverb was
        // enough to lose the whole rule. Skip any leading adverbs, then an
        // optional wh-word, and require the operator immediately after.
        let do_op_pos = {
            let mut k = 0;
            while k < words.len() && tags[k] == WordType::Adverb {
                k += 1;
            }
            if k < words.len() && tags[k] == WordType::QuestionWord {
                k += 1;
                // …and a wh-PHRASE: "How MUCH does it cost?", "How MANY
                // marbles does Max have?", "Which BOOK did the boy read?" —
                // without it the invariant past after the operator stayed past.
                if k < words.len() && matches!(words[k].as_str(), "many" | "much") {
                    k += 1;
                }
                if k + 1 < words.len()
                    && matches!(tags[k], WordType::NounSg | WordType::NounPl)
                    && is_do_op(&words[k + 1])
                {
                    k += 1;
                }
            }
            (k < words.len() && is_do_op(&words[k])).then_some(k)
        };
        if let Some(op) = do_op_pos {
            // Look for the subject after the operator so a noun inside a fronted
            // wh-phrase can't be mistaken for it. A DETERMINER counts as opening
            // one: "What does THIS mean?" and "What does THE MAN take?" are the
            // same construction as "What does IT take?", and rule 2a-do above
            // already treats a determiner that way.
            let opens_subject = |t: &WordType| {
                is_subject(t) || matches!(t, WordType::Determiner | WordType::ProperNoun)
            };
            if let Some(rel) = tags[(op + 1)..].iter().position(opens_subject) {
                let subj = op + 1 + rel;
                // A determiner opens the subject, so its head is a NOUN: "Did
                // the MAN hit the ball?" read `man` as the verb (to man), saw a
                // main verb after the subject, and so never promoted `hit` —
                // two errors blocking each other, which is the shape this file
                // keeps meeting. Retag the head first; the promotion below
                // then finds no verb after it and does its job.
                // The operator carries the tense, so its main verb is BASE:
                // "Did he PUT it…", "Does the dog FIT in the box?" tagged the
                // invariant past (put/fit/hit/cut spell both alike), and the
                // past form after a do-operator is an error by construction.
                // "Why did the sky TURN brown?" read "sky turn" as a compound
                // and `brown` as the verb. When the clause ENDS on a verb-
                // tagged word with an adjective reading and the noun before
                // it, past the subject's head, has a verb reading, that noun
                // is the main verb and the last word its complement. Not
                // the head itself ("Did the MAN hit…"), and only an adjective
                // last word, so "Does the car wash work?" keeps its compound.
                if tags[subj] == WordType::Determiner {
                    let mut h = subj + 1;
                    while h < words.len() && tags[h] == WordType::Adjective {
                        h += 1;
                    }
                    let last = words.len() - 1;
                    if last >= h + 2
                        && is_main_verb_tag(&tags[last])
                        && !tags[subj + 1..last].iter().any(is_main_verb_tag)
                        && matches!(tags[last - 1], WordType::NounSg | WordType::NounPl)
                        && self.has_type(&words[last - 1], &WordType::VerbBase)
                        && self.has_type(&words[last], &WordType::Adjective)
                    {
                        tags[last - 1] = WordType::VerbBase;
                        tags[last] = WordType::Adjective;
                    }
                }
                // A word right after a determiner heads a noun phrase and is
                // never the main verb: "Did the dog of the GIRL run?" took
                // `girl` (verb-listed) for it and made `run` its object. Such a
                // word, verb-tagged, is the noun; the promotion below then
                // finds the real verb. Not the LAST word: a bare demonstrative
                // tags Determiner, and in "what does all of THIS MEAN" the
                // clause-final word is the only verb there is.
                for k in subj + 1..words.len() - 1 {
                    if tags[k - 1] == WordType::Determiner && is_main_verb_tag(&tags[k]) {
                        tags[k] = if words[k].ends_with('s') && !self.has_type(&words[k], &WordType::NounSg) {
                            WordType::NounPl
                        } else {
                            WordType::NounSg
                        };
                    }
                }
                if let Some(v) = (subj + 1..words.len()).find(|&i| is_main_verb_tag(&tags[i])) {
                    if tags[v] == WordType::VerbPast && self.has_type(&words[v], &WordType::VerbBase) {
                        tags[v] = WordType::VerbBase;
                    }
                    // The word right after that BARE main verb is its object
                    // or complement, not a second verb: "Does he need HELP?",
                    // "Does it take TIME?" tagged both words verbs (verbs load
                    // first), and "Does it take LONG?" likewise, while "Does
                    // she want food?" — no verb reading — was fine. A noun
                    // reading wins, else an adjective one. Not after the verbs
                    // that DO take a bare verb ("Did he go eat?", "Did you
                    // help clean?", "Did they let go?").
                    const BARE_VERB_TAKERS: [&str; 11] = [
                        "go", "come", "help", "let", "make", "have", "dare",
                        "see", "hear", "watch", "feel",
                    ];
                    let bare = |t: &WordType| matches!(t, WordType::VerbBase | WordType::VerbPl);
                    // After a verb that takes one ("Did they go eat LUNCH?"),
                    // the object follows the SECOND bare verb.
                    let v = if BARE_VERB_TAKERS.contains(&words[v].as_str())
                        && tags.get(v + 1).is_some_and(bare)
                    {
                        v + 1
                    } else {
                        v
                    };
                    if bare(&tags[v])
                        && tags.get(v + 1).is_some_and(bare)
                        && !BARE_VERB_TAKERS.contains(&words[v].as_str())
                    {
                        let w = &words[v + 1];
                        if self.has_type(w, &WordType::NounSg) {
                            tags[v + 1] = WordType::NounSg;
                        } else if self.has_type(w, &WordType::NounPl) {
                            tags[v + 1] = WordType::NounPl;
                        } else if self.has_type(w, &WordType::Adjective) {
                            tags[v + 1] = WordType::Adjective;
                        }
                    }
                }
                let has_main_verb_after = tags[(subj + 1)..].iter().any(|t| is_main_verb_tag(t));
                // Promote only AFTER the subject. A determiner opens a phrase
                // whose head is a noun, so skip its adjectives and that head:
                // starting at subj + 1 promoted the head itself, and "Did the
                // MAN hit the ball?" read `man` as the verb (to man) and left
                // `hit` a noun. A pronoun or name IS the subject, so the
                // search starts right after it — and so does a demonstrative
                // standing alone: in "What does THIS mean?" the last word is
                // the verb, and a do-question cannot end on its subject, so a
                // head is skipped only when something follows it.
                let after_subject = if tags[subj] == WordType::Determiner {
                    let mut h = subj + 1;
                    while h < words.len() && tags[h] == WordType::Adjective {
                        h += 1;
                    }
                    if h + 1 < words.len() { h + 1 } else { subj + 1 }
                } else {
                    subj + 1
                };
                if !has_main_verb_after {
                    for i in after_subject..words.len() {
                        // An ADJECTIVE-tagged homograph counts as well as a noun
                        // one. `mean` and `kind` are adjective-primary, so
                        // "What does this mean?" — about as ordinary a question
                        // as English has — left the do-operator with no main
                        // verb and was rejected. The rule already establishes
                        // that a do-operator is present, that a subject follows
                        // it, and that no verb follows the subject; nothing but
                        // the verb reading can be right after that.
                        let promotable = (is_noun(&tags[i]) || tags[i] == WordType::Adjective)
                            && can_be_verb(&words[i])
                            && (tags[i - 1] != WordType::Determiner || i + 1 == words.len());
                        if promotable {
                            tags[i] = verb_form(&words[i]);
                            break;
                        }
                    }
                }
            }
        }

        // 2b-perf. The inverted PERFECT: after a fronted has/have/had and its
        //     subject, a word with an irregular-participle form is the
        //     participle. "Have the boys LEFT?" read `left` as a noun and "Has
        //     the boy RUN?" `run`, so the clause had no verb. Only an
        //     irregular participle is retagged — "Has the boy eat it?" keeps
        //     its bare verb for `check_perfect_operator_bare` to reject.
        if words.last().is_some() {
            let mut k = usize::from(tags.first() == Some(&WordType::QuestionWord));
            // "How OFTEN have…", "How LONG have…": the wh-word's degree word.
            if k == 1
                && (tags.get(1) == Some(&WordType::Adverb)
                    || words.get(1).is_some_and(|w| matches!(w.as_str(), "long" | "often" | "far" | "much")))
            {
                k = 2;
            }
            if words.get(k).is_some_and(|w| matches!(w.as_str(), "has" | "have" | "had")) {
                // `you`/`it` right after the operator read as its OBJECT
                // ("have you" = possess you); before a participle they are
                // the subject: "Have you finished?", "Have you BEEN playing?".
                let participle_at = |j: usize| {
                    words.get(j).is_some_and(|w| w.ends_with("ed") || w == "been" || verbs::is_irregular_participle(w))
                };
                if tags.get(k + 1) == Some(&WordType::PronounObj)
                    && matches!(words[k + 1].as_str(), "you" | "it")
                    && (participle_at(k + 2)
                        || (tags.get(k + 2) == Some(&WordType::Adverb) && participle_at(k + 3)))
                {
                    tags[k + 1] = WordType::PronounSubj;
                }
                let mut j = k + 1;
                if matches!(tags.get(j), Some(WordType::Determiner)) {
                    j += 1;
                    while matches!(tags.get(j), Some(WordType::Adjective | WordType::Number | WordType::Ordinal)) {
                        j += 1;
                    }
                    let head = j;
                    while matches!(tags.get(j), Some(WordType::NounSg | WordType::NounPl)) && j + 1 < words.len() {
                        j += 1;
                    }
                    if j == head {
                        j = usize::MAX;
                    }
                } else if matches!(tags.get(j), Some(WordType::PronounSubj | WordType::PronounSg3 | WordType::ProperNoun)) {
                    j += 1;
                    while matches!(tags.get(j), Some(WordType::ProperNoun)) {
                        j += 1;
                    }
                } else {
                    j = usize::MAX;
                }
                if tags.get(j) == Some(&WordType::Adverb) && j + 1 < words.len() {
                    j += 1;
                }
                if j < words.len()
                    && tags[j] != WordType::VerbPast
                    && verbs::is_irregular_participle(&words[j])
                {
                    tags[j] = WordType::VerbPast;
                }
            }
        }

        // 2b-perf2. The declarative PERFECT, the sibling of 2b-perf: a
        //     has/have/had/having auxiliary directly before (or across `not`
        //     or one adverb) an irregular participle whose form is also the
        //     base — come, become, run, overcome — makes it the participle.
        //     "I would have COME" read `come` as a plural present verb, so
        //     "She has come." rejected while "She has gone." passed. "had
        //     better/rather come" is a modal idiom with a BARE verb, and is
        //     left alone. Only a bare-verb tag is retagged; "has eat" keeps
        //     its form and stays an error.
        for i in 0..words.len() {
            if !matches!(words[i].as_str(), "has" | "have" | "had" | "having")
                || !matches!(
                    tags[i],
                    WordType::VerbSg | WordType::VerbPl | WordType::VerbPast | WordType::VerbBase | WordType::VerbIng
                )
            {
                continue;
            }
            let mut j = i + 1;
            if words.get(j).is_some_and(|w| matches!(w.as_str(), "better" | "best" | "rather")) {
                continue;
            }
            if words.get(j).is_some_and(|w| w == "not") || tags.get(j) == Some(&WordType::Adverb) {
                j += 1;
            }
            if j < words.len()
                && matches!(tags[j], WordType::VerbPl | WordType::VerbBase | WordType::VerbSg)
                && verbs::is_irregular_participle(&words[j])
            {
                tags[j] = WordType::VerbPast;
            }
        }

        // 2c. NEGATED do-support predicate, declarative order. Rule 2b above only
        //     fires on the INVERTED operator ("Does the wolf hunt?"); in
        //     "He does not care." the operator sits after the subject and nothing
        //     promoted the homograph, so `care` kept the NounSg primary it gets
        //     from being registered as a noun in BOTH common.rs and
        //     nouns/homograph_nouns.rs. The clause then had no predicate and
        //     check_do_support_main_verb correctly reported the operator had no
        //     main verb — a tagger bug wearing a validator hat. `walk`/`sleep`
        //     were clean only because they carry no lexicon noun entry.
        //
        //     Scoped to the NEGATED operator on purpose: "do" is also a lexical
        //     verb, and "He does the work." must keep `work` nominal. After a
        //     negator no bare noun can follow ("He did not the bread." is a
        //     MUST_REJECT), so the verb reading is the only coherent one.
        for op in 0..words.len() {
            if !is_do_op(&words[op]) {
                continue;
            }
            // Require an explicit negator, skipping any adverbs before it.
            let mut j = op + 1;
            while j < words.len() && matches!(tags[j], WordType::Adverb)
                && !matches!(words[j].as_str(), "not" | "never")
            {
                j += 1;
            }
            if j >= words.len() || !matches!(words[j].as_str(), "not" | "never") {
                continue;
            }
            // Then skip any adverbs between the negator and the predicate
            // ("He did not really eat the bread.").
            let mut k = j + 1;
            while k < words.len() && matches!(tags[k], WordType::Adverb) {
                k += 1;
            }
            if k >= words.len() {
                continue;
            }
            // Only when the operator has no other main verb to govern.
            if tags[(op + 1)..].iter().any(is_main_verb_tag) {
                continue;
            }
            if is_noun(&tags[k]) && can_be_verb(&words[k]) {
                tags[k] = verb_form(&words[k]);
            }
        }

        // 3. Number-sequence normalization. Number words default to Adjective and are
        //    only promoted to Number next to a verb/subject/noun, so a multi-word
        //    numeral ("three hundred", "one hundred and four", "two thousand five")
        //    loses the inner/trailing pieces. Within a run of number words — adjacent
        //    directly or across a single "and"/"or"/"point" connector — tag every
        //    number word as Number.
        let is_number_word = |i: usize| self.has_type(&words[i], &WordType::Number);
        let is_num_connector = |w: &str| matches!(w.to_lowercase().as_str(),
            "and" | "or" | "point");
        for i in 0..words.len() {
            if !is_number_word(i) {
                continue;
            }
            let left_run = (i >= 1 && is_number_word(i - 1))
                || (i >= 2 && is_num_connector(&words[i - 1]) && is_number_word(i - 2));
            let right_run = (i + 1 < words.len() && is_number_word(i + 1))
                || (i + 2 < words.len() && is_num_connector(&words[i + 1]) && is_number_word(i + 2));
            if left_run || right_run {
                tags[i] = WordType::Number;
            }
        }

        // 4. Name-run continuation. A common noun that ALSO carries a ProperNoun
        //    reading ("king", "brown", "baker", "till") keeps its common-noun tag
        //    primary in isolation, but when it directly follows another proper
        //    noun it is the surname tail of a full name — "Martin Luther *King*",
        //    "Henry *Box* Brown". Promote it so the whole run is one proper-noun
        //    span (collapsed for matching in `collapse_np_runs`). Walk left to
        //    right so an earlier promotion feeds the next token's check.
        //    A name token can also resolve to a verb homograph ("Brown", "King"
        //    as an object, "Wells"): promote those too, but only when another
        //    word can serve as the clause's predicate, so a genuine verb is never
        //    stolen ("Martin parks the car" keeps "parks" a verb).
        for i in 1..words.len() {
            if tags[i - 1] == WordType::ProperNoun
                && self.has_type(&words[i], &WordType::ProperNoun)
            {
                let other_verb = (0..tags.len()).any(|k| k != i && is_verbish(&tags[k]));
                if is_noun(&tags[i]) || (is_main_verb_tag(&tags[i]) && other_verb) {
                    tags[i] = WordType::ProperNoun;
                }
            }
        }

        // 5. Coordinated-VP verb homograph. A noun/verb homograph directly after
        //    a coordinator, in a sentence that already has a finite verb, is the
        //    second conjunct's VERB, not a noun: "the cat sleeps and OPENS the
        //    door", "her donkey plays my tune and CHANGES a table".
        //
        //    Left as a noun the whole tail mis-analyses as a noun phrase, which
        //    costs BOTH precision and recall. Precision: "and change a table"
        //    tagged [NounSg, Determiner, NounSg], so the flat `trailing_adjunct`
        //    pattern swallowed it and "Her donkey plays my tune and change a
        //    table." validated — an agreement error the engine could not see,
        //    because there was no verb there to disagree. Recall: the correct
        //    "and eats fish" / "and walks home" mis-tag the same way.
        //
        //    Runs LAST, after every other rule has settled, because an earlier
        //    copy of this logic silently never fired: the homograph is still
        //    being re-tagged by later rules at the 1f/1g stage. Same lesson as
        //    the attributive-participle rule.
        //
        //    Guarded by a FOLLOWING DETERMINER, which separates a coordinated VP
        //    from a coordinated NP: "he bought bread and milk" ends after the
        //    noun conjunct, while a verb conjunct introduces its own object
        //    ("and milk THE cows").
        for i in 1..words.len().saturating_sub(1) {
            if !matches!(words[i - 1].as_str(), "and" | "or" | "but" | "nor") {
                continue;
            }
            if !matches!(tags[i - 1], WordType::Conjunction) {
                continue;
            }
            if !matches!(
                tags[i],
                WordType::NounSg | WordType::NounPl | WordType::Adjective
            ) {
                continue;
            }
            if !matches!(tags[i + 1], WordType::Determiner) {
                continue;
            }
            // The first conjunct must already be a clause, or there is no
            // predicate coordination to speak of.
            if !tags[..i - 1].iter().any(|t| {
                matches!(
                    t,
                    WordType::VerbSg | WordType::VerbPl | WordType::VerbPast
                        | WordType::VerbBe | WordType::Auxiliary
                )
            }) {
                continue;
            }
            let w = &words[i];
            if self.has_type(w, &WordType::VerbSg) {
                tags[i] = WordType::VerbSg;
            } else if self.has_type(w, &WordType::VerbPl)
                || self.has_type(w, &WordType::VerbBase)
            {
                tags[i] = WordType::VerbPl;
            }
        }

        // 0-vobj2 (late: earlier rules restore the verb reading). The PLURAL twin of 0-vobj, when a time phrase closes the object:
        //    "I grew tomatoes and PEPPERS this summer." read `peppers` as a
        //    verb whose object was "this summer". A coordinated predicate
        //    would agree with the first verb, so only when that verb is not
        //    third-singular ("She sells eggs and milks cows" is two verbs).
        {
            const TIME_HEADS: &[&str] = &["summer", "winter", "spring", "autumn", "fall", "year", "week",
                "month", "morning", "evening", "afternoon", "night", "weekend", "time", "day", "season"];
            let time_follows = |n: usize, tags: &[WordType]| match words.get(n + 1).map(String::as_str) {
                None => true,
                Some("yesterday" | "today" | "tonight" | "tomorrow") => true,
                Some("this" | "last" | "next" | "every") => words.get(n + 2).is_some_and(|w| TIME_HEADS.contains(&w.as_str())),
                Some(_) => tags[n + 1] == WordType::Preposition,
            };
            for w in 3..words.len() {
                let closes = time_follows(w, &tags);
                if tags[w] == WordType::VerbSg
                    && self.has_type(&words[w], &WordType::NounPl)
                    && words[w - 1] == "and"
                    && tags[w - 2] == WordType::NounPl
                    && matches!(tags[w - 3], WordType::VerbPast | WordType::VerbPl)
                    && closes
                {
                    tags[w] = WordType::NounPl;
                }
            }
        }

        // VOC (last rule). Leading VOCATIVE. A sentence-initial word followed
        //     by a comma, with a full clause after it, is being ADDRESSED — not
        //     a verb. "Girl, you are my angel." tagged `girl` VerbBase (it sits
        //     in verbs/sublexicon.rs) and the imperative reading then forced
        //     `you` into object case; "Doctor, you are late." did the same with
        //     a genuine verb. The comma is the entire signal and `split_words`
        //     deletes it, so this reads the mask installed by CapsHintGuard.
        //
        //     Runs LAST, deliberately. Placed early it fired for `girl` but not
        //     `doctor`, because the rules that settle a leading word on its verb
        //     reading had not run yet — the rule was racing the cascade. At the
        //     end the tags are final, so it sees what the engine will actually
        //     use, and nothing downstream can undo it.
        //
        //     The clause test keeps real imperatives safe: "Run, Forrest!" and
        //     "Stop, thief!" put a bare vocative AFTER the comma and so have no
        //     finite verb there, while "Girl, you are my angel." does.
        COMMA_HINT.with(|hint| {
            let commas = hint.borrow();
            if commas.len() != words.len() || words.len() < 3 || !commas[0] {
                return;
            }
            if !can_be_noun(&words[0]) {
                return;
            }
            let finite = |t: &WordType| {
                matches!(
                    t,
                    WordType::VerbSg
                        | WordType::VerbPl
                        | WordType::VerbPast
                        | WordType::VerbBe
                        | WordType::Auxiliary
                )
            };
            let rest = &tags[1..];
            // A subject the clause can use. PronounObj counts because the
            // imperative misreading is exactly what put it in object case —
            // "you"/"it" are the same word either way.
            let has_subject = rest
                .iter()
                .any(|t| is_subject(t) || matches!(t, WordType::PronounObj));
            if !has_subject || !rest.iter().any(finite) {
                return;
            }
            if matches!(
                tags[0],
                WordType::VerbBase | WordType::VerbSg | WordType::VerbPl | WordType::VerbPast
            ) {
                tags[0] = noun_form(&words[0]);
            }
            // With the vocative resolved, a following object-case pronoun that
            // has a subject form is the clause's subject after all.
            if matches!(tags[1], WordType::PronounObj)
                && self.has_type(&words[1], &WordType::PronounSubj)
            {
                tags[1] = WordType::PronounSubj;
            }
        });

        self.resolve_phrase_heads(words, &mut tags);

        // Inversion supplies evidence for the base verb in "Can Rose
        // jump?" and "Can a bird fly?" even when a noun reading won.
        if matches!(words.first().map(String::as_str),
            Some("can" | "could" | "will" | "would" | "should" | "must" | "may" | "might" | "shall"))
            && tags[0] != WordType::ProperNoun
        {
            let subject = 1 + usize::from(tags.get(1) == Some(&WordType::Determiner));
            let verb = subject + 1;
            let bare = match tags.get(verb) {
                Some(WordType::VerbBase | WordType::VerbPl) => true,
                Some(WordType::VerbPast) => verbs::base_equals_past(&words[verb]),
                Some(WordType::NounSg) if verb + 1 == words.len() =>
                    self.has_type(&words[verb], &WordType::VerbBase)
                        || self.has_type(&words[verb], &WordType::VerbPl),
                _ => false,
            };
            if bare && matches!(tags.get(subject), Some(WordType::ProperNoun | WordType::NounSg
                | WordType::NounPl | WordType::PronounSubj | WordType::PronounSg3))
                && (tags[0] == WordType::Auxiliary || subject == 2)
            {
                tags[0] = WordType::Auxiliary;
                tags[verb] = WordType::VerbBase;
            }
        }
        Self::resolve_can(words, &mut tags);
        self.resolve_be_participle(words, &mut tags);
        self.resolve_adjective_verb_after_plural(words, &mut tags);
        tags
    }

    /// "The bakers clean the barns." / "The bakers open the bags." (found by
    /// Intellectus's teacher, 2026-12-25): an adjective∩verb homograph after
    /// a plural subject and before a determiner is the clause's verb. An
    /// adjective cannot stand between a noun and a determiner, and the clause
    /// has no finite verb before it. Gated on the word having a plural-verb
    /// reading.
    fn resolve_adjective_verb_after_plural(&self, words: &[String], tags: &mut [WordType]) {
        let finite = |t: &WordType| matches!(t, WordType::VerbSg | WordType::VerbPl | WordType::VerbPast
            | WordType::VerbBe | WordType::Auxiliary);
        for i in 1..words.len().saturating_sub(1) {
            if tags[i] == WordType::Adjective
                && matches!(tags[i - 1], WordType::NounPl)
                && matches!(tags[i + 1], WordType::Determiner)
                && !tags[..i].iter().any(finite)
                && self.has_type(&words[i], &WordType::VerbPl)
            {
                tags[i] = WordType::VerbPl;
            }
        }
    }

    /// "The axe was lent by the baker." / "The book was read by the baker."
    /// (found by Intellectus's teacher, 2026-12-25): right after a form of
    /// "be", a word whose past/participle reading lost to a base or plural
    /// verb is the participle — no base verb follows "was" directly. Gated
    /// on the WORD having a participle reading, and on what follows being the
    /// end, "by", a preposition, an adverb, a conjunction, or (except after
    /// a sentence-initial "be", which may be an inversion) a determiner.
    fn resolve_be_participle(&self, words: &[String], tags: &mut [WordType]) {
        for i in 1..words.len() {
            let be = matches!(words[i - 1].as_str(),
                "was" | "were" | "is" | "are" | "am" | "be" | "been" | "being");
            if !be || !matches!(tags[i - 1], WordType::VerbBe | WordType::Auxiliary | WordType::VerbBase | WordType::VerbIng) {
                continue;
            }
            if !matches!(tags[i], WordType::VerbBase | WordType::VerbPl)
                || !self.has_type(&words[i], &WordType::VerbPast)
            {
                continue;
            }
            let follows_well = match tags.get(i + 1) {
                None => true,
                Some(t) => words[i + 1] == "by"
                    || matches!(t, WordType::Preposition | WordType::Adverb | WordType::Conjunction)
                    // "is read every day", "were read a story": not after a
                    // sentence-initial "be", which may be an inversion.
                    || (i >= 2 && matches!(t, WordType::Determiner)),
            };
            if follows_well {
                tags[i] = WordType::VerbPast;
            }
        }
    }

    /// Noun-verb homographs settled by the phrase they sit in, late, once the
    /// rest of the sentence is tagged. Each rule reads SYNTAX only (an
    /// article, do-support, a clause with no finite verb), never
    /// a word list. Verbs load before nouns, so the failures this fixes are all
    /// one shape: a noun phrase's head read as a verb, or a clause's verb read
    /// as a plural noun (corpus, 2026-12-22).
    ///
    /// L1  An article or possessive, adjectives, then a verb-tagged word with
    ///     a noun reading that ENDS the phrase is its head: "do not touch the
    ///     stove" (stove, past of stave), "two of its supports". A noun after
    ///     the word leaves it alone ("the injured man").
    /// (A preposition opening the same shape needs no rule: once the head
    /// has a noun reading, earlier passes already settle it. Measured.)
    /// L3  "do/does/did not" + a word with a verb reading: the base verb, and a
    ///     verb-tagged word after it with a noun reading is its object: "do
    ///     not throw water on it". Not after a verb that takes a bare verb
    ///     ("do not let go").
    /// L4  At a clause start, a singular subject (article + adjectives + noun)
    ///     followed by a word tagged plural noun that is also a 3sg verb, in a
    ///     clause with no other finite verb, is subject + verb: "so the soil
    ///     holds together", "if the oil catches fire".
    fn resolve_phrase_heads(&self, words: &[String], tags: &mut [WordType]) {
        use WordType::*;
        let n = words.len();
        let verbish = |t: &WordType| matches!(t, VerbSg | VerbPl | VerbBase | VerbPast);
        let finite = |t: &WordType| matches!(t, VerbSg | VerbPl | VerbPast | VerbBe | Auxiliary);
        let nounish = |t: &WordType| matches!(t, NounSg | NounPl | ProperNoun | Adjective);
        let as_noun = |w: &str, t: &WordType| -> Option<WordType> {
            let sg = self.has_type(w, &NounSg);
            let pl = self.has_type(w, &NounPl);
            match t {
                VerbSg if pl => Some(NounPl),
                _ if sg => Some(NounSg),
                _ if pl && w.ends_with('s') => Some(NounPl),
                _ => None,
            }
        };
        const ARTICLES: [&str; 11] = ["a", "an", "the", "my", "your", "his", "its", "our", "their", "every", "another"];
        const BARE_VERB_TAKERS: [&str; 11] =
            ["go", "come", "help", "let", "make", "have", "dare", "see", "hear", "watch", "feel"];

        // L3 first: it settles the verb, so L1 does not see "throw" as a head.
        for i in 0..n.saturating_sub(2) {
            if !matches!(words[i].as_str(), "do" | "does" | "did") || words[i + 1] != "not" {
                continue;
            }
            let v = i + 2;
            // The copula keeps its own tag: "do not be late" is VerbBe.
            if tags[v] == VerbBe || !self.has_type(&words[v], &VerbBase) {
                continue;
            }
            tags[v] = VerbBase;
            if BARE_VERB_TAKERS.contains(&words[v].as_str()) || v + 1 >= n {
                continue;
            }
            if verbish(&tags[v + 1]) {
                if let Some(t) = as_noun(&words[v + 1], &tags[v + 1]) {
                    tags[v + 1] = t;
                }
            }
        }

        // L1.
        for i in 0..n {
            if !(ARTICLES.contains(&words[i].as_str()) && tags[i] == Determiner) {
                continue;
            }
            let mut j = i + 1;
            while j < n && matches!(tags[j], Adjective | Ordinal | Number) {
                j += 1;
            }
            if j >= n || !verbish(&tags[j]) {
                continue;
            }
            if tags.get(j + 1).is_some_and(nounish) {
                continue; // a modifier: "the injured man", "a frying pan"
            }
            if let Some(t) = as_noun(&words[j], &tags[j]) {
                tags[j] = t;
            }
        }

        // L4.
        for j in 2..n {
            if tags[j] != NounPl || !self.has_type(&words[j], &VerbSg) || tags[j - 1] != NounSg {
                continue;
            }
            // Back over the subject: noun(s) and adjectives to its article.
            let mut d = j - 1;
            while d > 0 && matches!(tags[d - 1], NounSg | Adjective) {
                d -= 1;
            }
            if d == 0 || tags[d - 1] != Determiner {
                continue;
            }
            let start = d - 1;
            let boundary = start == 0
                || matches!(tags[start - 1], Conjunction | QuestionWord)
                || comma_after(start - 1, n);
            if !boundary {
                continue;
            }
            // No other finite verb before the next clause boundary.
            let mut k = j + 1;
            let mut other = false;
            while k < n && tags[k] != Conjunction {
                if finite(&tags[k]) {
                    other = true;
                    break;
                }
                if comma_after(k, n) {
                    break;
                }
                k += 1;
            }
            if !other {
                tags[j] = VerbSg;
            }
        }
    }

    // Resolve after the general homograph rules, once subject and object
    // readings are available. Preserve a verbal complement in "can fish".
    fn resolve_can(words: &[String], tags: &mut [WordType]) {
        use WordType::*;
        for (i, word) in words.iter().enumerate() {
            if word != "can" {
                continue;
            }
            if i == 0 && matches!(tags.get(1), Some(PronounSubj | PronounSg3 | NounPl)) {
                tags[i] = Auxiliary;
                if matches!(tags.get(2), Some(VerbPl | VerbBase)) {
                    tags[2] = VerbBase;
                }
                continue;
            }
            if i > 0 && tags[i - 1] == ProperNoun && tags.get(i + 1) == Some(&VerbBe) {
                tags[i] = Auxiliary;
                continue;
            }
            if i == 0 || matches!(tags[i - 1], Determiner) {
                continue;
            }
            let inverted = i >= 2 && tags[i - 2] == Auxiliary
                && matches!(tags[i - 1], PronounSubj | PronounSg3);
            if inverted || tags[i - 1] == Auxiliary || words[i - 1] == "to" {
                if matches!(tags.get(i + 1), Some(Determiner | NounPl | NounSg)) {
                    tags[i] = VerbBase;
                }
                continue;
            }
            if !matches!(words[i - 1].as_str(), "i" | "you" | "we" | "they")
                && tags[i - 1] != NounPl {
                continue;
            }
            let object = i + 1 + usize::from(tags.get(i + 1) == Some(&Determiner));
            if matches!(tags.get(object), Some(NounPl | NounSg))
                && semantics::resolved_field(&words[object]) == semantics::SemanticField::Food
            {
                tags[i] = VerbPl;
            }
        }
    }

    /// Check context clues and override the base type when evidence is strong.
    /// Handles: ordinal vs adverb, number vs adjective/verb, noun vs verb,
    /// and verb-only words used as nouns after determiners.
    fn resolve_with_context(
        &self,
        word: &str,
        base: WordType,
        prev_word: Option<&str>,
        next_word: Option<&str>,
    ) -> WordType {
        let types = match self.words.get(word) {
            Some(t) => t,
            None => return base,
        };

        let has_noun    = types.iter().any(|t| matches!(t, WordType::NounSg | WordType::NounPl));
        let has_verb    = types.iter().any(|t| matches!(t,
            WordType::VerbBase | WordType::VerbPl | WordType::VerbSg | WordType::VerbPast | WordType::VerbIng));

        // ── Preposition/adverb homograph before a noun phrase → Preposition ──
        // "through", "across", "about", "around" carry both senses. When the next
        // token opens a noun phrase (determiner/adjective/noun/proper noun/object
        // pronoun) the word heads a prepositional phrase ("through the door",
        // "across southern Maryland", "about the plan"), not an adverbial particle
        // ("he went through"). The Adverb reading otherwise wins by load order.
        // Restricted to an explicit whitelist so subordinators that also carry a
        // marginal adverb/preposition sense ("as", "before", "since") keep their
        // conjunction reading ("as you know he left").
        const PREP_ADV_HOMOGRAPHS: [&str; 6] =
            ["through", "across", "about", "around", "throughout", "amid"];
        if PREP_ADV_HOMOGRAPHS.contains(&word) {
            if let Some(next) = next_word {
                // `it` and `you` are registered as SUBJECT pronouns, and a
                // gerund ("about rowing") as VerbIng, so both were missed:
                // "What do you like about it?" left `about` an Adverb.
                // The gerund counts after `about` ONLY: "walked around
                // singing" / "came through smiling" are an adverb particle
                // and a participial adjunct, not a preposition + object.
                let dynamic = self.get_type_dynamic(next);
                let opens_np = self.has_type(next, &WordType::Determiner)
                    || self.has_type(next, &WordType::Adjective)
                    || self.has_type(next, &WordType::PronounObj)
                    || matches!(next, "it" | "you")
                    || matches!(dynamic,
                        WordType::NounSg | WordType::NounPl | WordType::ProperNoun)
                    || (word == "about" && dynamic == WordType::VerbIng);
                if opens_np {
                    return WordType::Preposition;
                }
            }
        }
        let has_number  = types.iter().any(|t| matches!(t, WordType::Number));
        let has_ordinal = types.iter().any(|t| matches!(t, WordType::Ordinal));

        // ── Sentence-initial verb before a determiner/object pronoun → imperative ──
        // "Close the door." / "Light the candle." / "Tell me the truth."
        // A sentence-initial adjective or noun is never directly followed by a
        // determiner or object pronoun in a valid clause, so the verb reading is
        // unambiguous here (cf. "Close friends are nice." — "friends" is a noun).
        if prev_word.is_none() && has_verb {
            if let Some(next) = next_word {
                if self.has_type(next, &WordType::Determiner)
                    || self.has_type(next, &WordType::PronounObj)
                {
                    if let Some(vt) = types.iter()
                        .find(|t| matches!(t, WordType::VerbBase | WordType::VerbPl))
                        .cloned()
                    {
                        return vt;
                    }
                }
            }
        }

        // ── Ordinal: prefer Ordinal over Adverb when used in ordinal position ──
        if has_ordinal {
            if let Some(prev) = prev_word {
                // An ordinal word right after a verb is an ordinal adverbial
                // ("he finished third", "she came first", "they ranked second").
                if self.has_type(prev, &WordType::VerbBe)
                    || self.has_type(prev, &WordType::VerbSg)
                    || self.has_type(prev, &WordType::VerbPl)
                    || self.has_type(prev, &WordType::VerbPast)
                    || self.has_type(prev, &WordType::Adverb)
                {
                    return WordType::Ordinal;
                }
            }
            if let Some(next) = next_word {
                if self.has_type(next, &WordType::Preposition)
                    || self.has_type(next, &WordType::NounSg)
                    || self.has_type(next, &WordType::NounPl)
                {
                    return WordType::Ordinal;
                }
            }
        }

        // ── Number: prefer Number over Adjective/Verb when in numeric context ──
        if has_number {
            if let Some(prev) = prev_word {
                let prev_is_verb_or_subj =
                    self.has_type(prev, &WordType::VerbPl)
                    || self.has_type(prev, &WordType::VerbSg)
                    || self.has_type(prev, &WordType::VerbPast)
                    || self.has_type(prev, &WordType::VerbBe)
                    || self.has_type(prev, &WordType::Auxiliary)
                    || self.has_type(prev, &WordType::PronounSubj)
                    || self.has_type(prev, &WordType::PronounSg3);
                if prev_is_verb_or_subj {
                    return WordType::Number;
                }
            }
            if let Some(next) = next_word {
                if self.has_type(next, &WordType::NounSg) || self.has_type(next, &WordType::NounPl) {
                    return WordType::Number;
                }
            }
        }

        // ── Degree word before an adjective → Adverb ──
        // "so"/"too"/"as" carry both Conjunction and Adverb senses; before an
        // adjective they are degree adverbs ("it was so cold", "too hot"). Limited
        // to an explicit whitelist so coordinators like "and" (which also has a
        // marginal adverb sense) are never reinterpreted.
        if matches!(word, "so" | "too" | "as")
            && types.iter().any(|t| *t == WordType::Adverb)
        {
            if let Some(next) = next_word {
                if self.has_type(next, &WordType::Adjective) {
                    return WordType::Adverb;
                }
            }
        }

        // ── Object of a preposition is a noun, not a finite verb ──
        // "afraid of dogs", "in art" — a noun/verb homograph after a preposition
        // (other than infinitival "to") takes its noun reading.
        if let Some(prev) = prev_word {
            // Require the previous word to be PRIMARILY a preposition — words like
            // "here" carry a marginal preposition sense but are really adverbs.
            if prev != "to"
                && matches!(self.get_type_dynamic(prev), WordType::Preposition)
                && has_noun
            {
                if let Some(nt) = types.iter()
                    .find(|t| matches!(t, WordType::NounSg | WordType::NounPl))
                    .cloned()
                {
                    return nt;
                }
            }
        }

        // ── Predicate adjective after a copula → Adjective ──
        // "the box is short", "the lamp is light": a noun/verb homograph with an
        // adjective sense sitting right after a copular be-form is a predicate
        // adjective. Only a word whose *primary* type is a content type (noun/
        // adjective/verb) qualifies — this excludes function words that merely
        // carry a marginal adjective sense ("no", "late", "on": primarily adverb/
        // preposition), which after a copula still head a PP/NP ("is on the
        // table", "is no use crying"). The following-noun-phrase guard catches the
        // remaining modifier cases, and VerbPast is excluded so passives ("is
        // broken") keep their participle reading.
        if let Some(prev) = prev_word {
            let content_primary = matches!(self.get_type_dynamic(word),
                WordType::NounSg | WordType::NounPl | WordType::Adjective
                | WordType::VerbBase | WordType::VerbPl | WordType::VerbSg);
            let next_starts_np = next_word.map_or(false, |nw| {
                self.has_type(nw, &WordType::Determiner)
                    || self.has_type(nw, &WordType::NounSg)
                    || self.has_type(nw, &WordType::NounPl)
                    || matches!(self.get_type_dynamic(nw), WordType::NounSg | WordType::NounPl)
            });
            if matches!(self.get_type_dynamic(prev), WordType::VerbBe)
                && content_primary
                && types.iter().any(|t| *t == WordType::Adjective)
                && !types.iter().any(|t| *t == WordType::VerbPast)
                && !next_starts_np
            {
                return WordType::Adjective;
            }
        }

        // ── Determiner/Adjective before this word → prefer noun (even if verb-only) ──
        // Exclude degree adverbs that also carry an Adjective sense ("rather", "so",
        // "very", "too"): "would rather stay" — stay is a verb, not a noun.
        if let Some(prev) = prev_word {
            let prev_is_adverb_primary = matches!(self.get_type_dynamic(prev), WordType::Adverb);
            if !prev_is_adverb_primary
                && (self.has_type(prev, &WordType::Determiner) || self.has_type(prev, &WordType::Adjective)) {
                // Pre-nominal adjective: when this word can be an adjective and the
                // next word continues a noun phrase (a noun head, or a further
                // adjective stacked before the head), resolve it to Adjective even if
                // it also has a verb or noun sense ("the quick brown fox" — quick and
                // brown are Adjectives, not nouns/verbs). has_type covers words whose
                // first dynamic type is a verb sense (e.g. "fox"); get_type_dynamic
                // covers dynamically-detected nouns not in the static dictionary.
                let next_continues_np = next_word.map(|nw| {
                    self.has_type(nw, &WordType::NounSg)
                        || self.has_type(nw, &WordType::NounPl)
                        || self.has_type(nw, &WordType::Adjective)
                        || matches!(self.get_type_dynamic(nw), WordType::NounSg | WordType::NounPl)
                }).unwrap_or(false);
                if next_continues_np && types.iter().any(|t| *t == WordType::Adjective) {
                    return WordType::Adjective;
                }
                // Inverted question: a modal homograph right after a question
                // word, followed by a subject pronoun, is the auxiliary — "what
                // can you do?" is not about a tin can. Restricted to a primarily-
                // question-word prev so "the can you bought" stays a noun.
                if types.iter().any(|t| *t == WordType::Auxiliary)
                    && matches!(self.get_type_dynamic(prev), WordType::QuestionWord)
                    && next_word.map_or(false, |nw| {
                        self.has_type(nw, &WordType::PronounSubj)
                            || self.has_type(nw, &WordType::PronounSg3)
                    })
                {
                    return WordType::Auxiliary;
                }
                if has_noun {
                    if let Some(nt) = types.iter().find(|t| matches!(t, WordType::NounSg | WordType::NounPl)).cloned() {
                        return nt;
                    }
                }
                // Verb-only word after a determiner → must be a noun,
                // UNLESS it is a past-tense/auxiliary form (did, was, were, had, etc.)
                // which can never be a noun regardless of context.
                let is_clearly_verb = types.iter().any(|t| *t == WordType::VerbPast)
                    || types.iter().any(|t| *t == WordType::VerbBe)
                    || types.iter().any(|t| *t == WordType::Auxiliary);
                // Only nominalize if the word can actually be a noun (a dynamic or
                // morphological noun reading). A pure verb with no noun sense at all
                // ("the eat", "what eat they?", "the boy and the run") stays a verb
                // rather than being forced into a non-existent noun — this keeps
                // inverted questions and elliptical/correlative verbs intact.
                let nominalizable = detect_noun_form(self, word).is_some();
                if has_verb && !has_noun && !is_clearly_verb && nominalizable {
                    return WordType::NounSg;
                }
            }
            // Subject pronoun before this word → prefer Auxiliary first, then verb over noun.
            if self.has_type(prev, &WordType::PronounSubj) || self.has_type(prev, &WordType::PronounSg3) {
                // Modal/auxiliary verbs (can, will, should…) must stay Auxiliary.
                if types.iter().any(|t| *t == WordType::Auxiliary) {
                    return WordType::Auxiliary;
                }
                if has_noun {
                    if let Some(vt) = types.iter()
                        .find(|t| matches!(t, WordType::VerbBase | WordType::VerbPl | WordType::VerbSg))
                        .cloned()
                    {
                        return vt;
                    }
                }
                // Adjective/verb homograph right after the subject pronoun with a
                // noun phrase following is the clause's verb ("you open the door",
                // "they clean the room") — a bare adjective can't sit there.
                let next_opens_np = next_word.map_or(false, |nw| {
                    self.has_type(nw, &WordType::Determiner)
                        || self.has_type(nw, &WordType::PronounObj)
                        || self.has_type(nw, &WordType::NounSg)
                        || self.has_type(nw, &WordType::NounPl)
                        || matches!(self.get_type_dynamic(nw), WordType::NounSg | WordType::NounPl)
                });
                if !has_noun
                    && types.iter().any(|t| *t == WordType::Adjective)
                    && next_opens_np
                {
                    if let Some(vt) = types.iter()
                        .find(|t| matches!(t, WordType::VerbBase | WordType::VerbPl | WordType::VerbSg))
                        .cloned()
                    {
                        return vt;
                    }
                }
            }

            // After Auxiliary → prefer VerbBe first (for "will be", "can be"),
            // then VerbPl/VerbBase for other verbs ("can run", "will go").
            // Skip when prev is VerbBe (e.g. "is home" — predicative, not verb-base).
            if self.has_type(prev, &WordType::Auxiliary) {
                if types.iter().any(|t| *t == WordType::VerbBe) {
                    return WordType::VerbBe;
                }
                if let Some(vt) = types.iter()
                    .find(|t| matches!(t, WordType::VerbPl | WordType::VerbBase))
                    .cloned()
                {
                    return vt;
                }
            }
            // ── Bare locative goal after a verb stays nominal/adverbial ──
            // "go home", "flew abroad": the marginal verb sense of these words
            // ("to home in on") never directly follows another verb, so keep the
            // serial-verb preference below from verbifying them.
            const BARE_LOCATIVES: [&str; 8] = [
                "home", "downtown", "abroad", "overseas",
                "upstairs", "downstairs", "indoors", "outdoors",
            ];
            if BARE_LOCATIVES.contains(&word) {
                let prev_is_verb = self.has_type(prev, &WordType::VerbBase)
                    || self.has_type(prev, &WordType::VerbPl)
                    || self.has_type(prev, &WordType::VerbSg)
                    || self.has_type(prev, &WordType::VerbPast);
                if prev_is_verb {
                    if types.iter().any(|t| *t == WordType::Adverb) {
                        return WordType::Adverb;
                    }
                    if let Some(nt) = types.iter()
                        .find(|t| matches!(t, WordType::NounSg | WordType::NounPl))
                        .cloned()
                    {
                        return nt;
                    }
                }
            }

            // After VerbBase (but not after VerbBe) → prefer verb form.
            if self.has_type(prev, &WordType::VerbBase)
                && !self.has_type(prev, &WordType::VerbBe)
            {
                if let Some(vt) = types.iter()
                    .find(|t| matches!(t, WordType::VerbPl | WordType::VerbBase))
                    .cloned()
                {
                    return vt;
                }
            }
        }

        // ── Next word is a verb → current word is likely a noun subject ──
        // Only applies when the current word has both noun and verb types (genuine ambiguity).
        // Verb-only words (like "have") that precede another verb-type word are NOT
        // reclassified as nouns here — they stay as verbs.
        // ── Determiner/Adjective ambiguity: prefer Adjective before a main verb ──
        // e.g. "little did I know" — "little" is adj/adv here, not a determiner.
        // Only fires when the word has both types and the next word is a main verb
        // (not also a noun, so "many people" is unaffected).
        if types.iter().any(|t| *t == WordType::Determiner)
            && types.iter().any(|t| *t == WordType::Adjective)
        {
            if let Some(next) = next_word {
                let next_is_main_verb = self.has_type(next, &WordType::VerbPast)
                    || self.has_type(next, &WordType::VerbPl)
                    || self.has_type(next, &WordType::VerbSg);
                let next_is_noun = self.has_type(next, &WordType::NounSg)
                    || self.has_type(next, &WordType::NounPl);
                if next_is_main_verb && !next_is_noun {
                    return WordType::Adjective;
                }
            }
        }

        // ── "you" after a content verb → PronounObj ("She called you") ──
        // "you" in subject position (start of sentence, or after aux/VerbBe/VerbPast) stays PronounSubj.
        if word == "you"
            && types.iter().any(|t| *t == WordType::PronounObj)
        {
            if let Some(prev) = prev_word {
                // A modal ("can/will you …") is not a content verb: "you" after
                // it is the inverted-question subject, not an object. Same for
                // do-support/perfect operators ("did/had you …?").
                let prev_is_content_verb = (self.has_type(prev, &WordType::VerbPl)
                    || self.has_type(prev, &WordType::VerbSg)
                    || self.has_type(prev, &WordType::VerbPast))
                    && !matches!(prev, "do" | "does" | "did" | "had")
                    && !self.has_type(prev, &WordType::Auxiliary);
                // After a verb of THINKING, "you" + a modal, a be-form or a
                // finite verb opens a that-less complement clause, and is its
                // subject: "I hope you can rest", "I think you are right",
                // "I hope you feel better". ("I know you." / "She made you
                // feel better" keep the object.)
                const THINKING: [&str; 22] = [
                    "think", "thought", "know", "knew", "hope", "hoped", "believe", "believed",
                    "guess", "bet", "suppose", "wish", "expect", "trust", "imagine", "doubt",
                    "reckon", "assume", "feel", "mean", "say", "said",
                ];
                let clause_follows = next_word.is_some_and(|n| {
                    matches!(n, "can" | "could" | "will" | "would" | "should" | "shall" | "may" | "might"
                        | "must" | "are" | "were" | "do" | "did" | "don't" | "didn't" | "have" | "had")
                        || ((self.has_type(n, &WordType::VerbPl) || self.has_type(n, &WordType::VerbPast))
                            && !self.has_type(n, &WordType::NounSg)
                            && !self.has_type(n, &WordType::Adverb))
                });
                if THINKING.contains(&prev) && clause_follows {
                    return WordType::PronounSubj;
                }
                // Object of a preposition is always objective case ("depend on you").
                if prev_is_content_verb || self.has_type(prev, &WordType::Preposition) {
                    return WordType::PronounObj;
                }
            }
        }

        // ── After VerbBe → prefer VerbIng (progressive) or NounSg (predicative) ──
        // "They are learning fast" → VerbIng.
        // "She will be home" → NounSg (home used predicatively, not as a base verb).
        if let Some(prev) = prev_word {
            if self.has_type(prev, &WordType::VerbBe) {
                if types.iter().any(|t| *t == WordType::VerbIng) {
                    return WordType::VerbIng;
                }
                // A MODIFIER, not the head. When the next word continues a noun
                // phrase this word sits inside that phrase — "are poor PEOPLE",
                // "are some practical THINGS", "is all this whole THING" — and
                // taking its noun reading below made it the head, stranding the
                // real one. The predicate-adjective rule above declines for
                // precisely this shape (its `next_starts_np` guard), so without
                // this the two rules between them returned a noun every time,
                // and "We are poor people." resolved with no head at all.
                //
                // Determiner is preferred over Adjective because the words this
                // reaches are mostly quantifiers ("some", "all"), whose noun
                // reading is the rarer one.
                let next_continues_np = next_word.map_or(false, |nw| {
                    self.has_type(nw, &WordType::Determiner)
                        || self.has_type(nw, &WordType::Adjective)
                        || self.has_type(nw, &WordType::NounSg)
                        || self.has_type(nw, &WordType::NounPl)
                        || matches!(self.get_type_dynamic(nw),
                            WordType::NounSg | WordType::NounPl)
                });
                // A DEGREE adverb is excluded: "is very big" has an adjective
                // after the copula too, but `very` modifies it rather than the
                // noun, and taking its marginal adjective reading cost the
                // generated corpus six patterns ("the boy will be very big").
                // The same primary-is-adverb guard the determiner rule uses.
                let degree_adverb = matches!(self.get_type_dynamic(word), WordType::Adverb);
                if next_continues_np && !degree_adverb {
                    if types.iter().any(|t| *t == WordType::Determiner) {
                        return WordType::Determiner;
                    }
                    if types.iter().any(|t| *t == WordType::Adjective) {
                        return WordType::Adjective;
                    }
                }
                // Predicative: prefer NounSg or Adjective over bare verb forms.
                if has_noun {
                    if let Some(nt) = types.iter()
                        .find(|t| matches!(t, WordType::NounSg | WordType::NounPl))
                        .cloned()
                    {
                        return nt;
                    }
                }
            }
        }

        if let Some(next) = next_word {
            let next_is_verb = self.has_type(next, &WordType::VerbSg)
                || self.has_type(next, &WordType::VerbPl)
                || self.has_type(next, &WordType::VerbBe)
                || self.has_type(next, &WordType::VerbPast)
                || self.has_type(next, &WordType::Auxiliary);
            // A modal homograph ("might", "can", "will" — also nouns/verbs) before a
            // verb stays Auxiliary: "there might be", "the will be read" is not intended.
            let is_modal = types.iter().any(|t| *t == WordType::Auxiliary);
            if next_is_verb && has_noun && !is_modal {
                if let Some(nt) = types.iter().find(|t| matches!(t, WordType::NounSg | WordType::NounPl)).cloned() {
                    return nt;
                }
            }
        }

        base
    }

    pub fn add_pattern_slots(&mut self, name: &str, slots: Vec<Slot>) {
        self.push_pattern(Pattern::new(name, slots));
    }

    pub fn add_pattern_with_priority(&mut self, name: &str, slots: Vec<Slot>, priority: u8) {
        self.push_pattern(Pattern::new(name, slots).with_priority(priority));
    }
    
    pub fn add_pattern_with_purpose(&mut self, name: &str, slots: Vec<Slot>, purpose: PatternPurpose) {
        self.push_pattern(Pattern::new(name, slots).with_purpose(purpose));
    }
    
    pub fn add_pattern_with_priority_and_purpose(&mut self, name: &str, slots: Vec<Slot>, priority: u8, purpose: PatternPurpose) {
        self.push_pattern(Pattern::new(name, slots).with_priority(priority).with_purpose(purpose));
    }

    pub fn add_pattern(&mut self, name: &str, types: Vec<WordType>) {
        let slots: Vec<Slot> = types.iter().map(|t| Slot::req(t.clone())).collect();
        self.push_pattern(Pattern::new(name, slots));
    }

    /// Register a composable sub-pattern (e.g. a noun-phrase shape) under a
    /// category. Sub-patterns are matched only as spans inside `Slot::sub` slots,
    /// never as standalone sentences/fragments.
    pub fn add_subpattern(&mut self, category: Category, name: &str, slots: Vec<Slot>) {
        self.push_pattern(Pattern::new(name, slots).with_category(category));
    }

    /// Force the purpose index to be rebuilt on next use.
    ///
    /// `ensure_index` keys on `patterns.len()`, which catches insertion and
    /// removal but NOT an in-place edit: `fix_conditional_patterns` rewrites
    /// `purpose` on patterns already in the vector, and the length does not
    /// move. Today that happens before the index is ever built, so nothing is
    /// stale in practice — this exists so the next such edit cannot quietly
    /// leave a pattern filed under the purpose it used to have.
    fn invalidate_pattern_index(&self) {
        self.index.borrow_mut().built_for_len = usize::MAX;
    }

    /// Rebuild the purpose index if the pattern set has changed (or was never
    /// built). Cheap no-op on the common path: a single integer compare.
    fn ensure_index(&self) {
        if self.index.borrow().built_for_len == self.patterns.len() {
            return;
        }
        let mut idx = self.index.borrow_mut();
        // Re-check after taking the mutable borrow (defensive; single-threaded).
        if idx.built_for_len == self.patterns.len() {
            return;
        }
        idx.by_purpose.clear();
        idx.by_category.clear();
        idx.span.clear();
        for (i, p) in self.patterns.iter().enumerate() {
            // Composition sub-patterns are reachable only via `Slot::sub`; keep
            // them out of the purpose buckets so they never match standalone.
            match &p.category {
                Some(cat) => idx.by_category.entry(cat.clone()).or_default().push(i),
                None => idx.by_purpose.entry(p.purpose.clone()).or_default().push(i),
            }
        }
        // Composed spans need the category buckets, so they are computed in a
        // second pass. Per category: the shortest and longest sub-pattern.
        let mut cat_span: HashMap<Category, (usize, usize)> = HashMap::new();
        for (cat, members) in &idx.by_category {
            let mut lo = usize::MAX;
            let mut hi = 0usize;
            for &pi in members {
                let p = &self.patterns[pi];
                let req = p.slots.iter().filter(|s| !s.optional).count();
                lo = lo.min(req);
                hi = hi.max(p.slots.len());
            }
            if lo != usize::MAX {
                cat_span.insert(cat.clone(), (lo, hi));
            }
        }
        for (i, p) in self.patterns.iter().enumerate() {
            if !p.has_sub_slots() {
                continue;
            }
            let mut lo = 0usize;
            let mut hi = 0usize;
            for slot in &p.slots {
                match &slot.sub {
                    None => {
                        if !slot.optional {
                            lo += 1;
                        }
                        hi += 1;
                    }
                    Some(cat) => {
                        let (clo, chi) = cat_span.get(cat).copied().unwrap_or((0, 0));
                        if !slot.optional {
                            lo += clo;
                        }
                        hi += chi;
                    }
                }
            }
            idx.span.insert(i, (lo, hi));
        }
        idx.built_for_len = self.patterns.len();
    }

    /// Run `match_slots_resolved` over the given candidate pattern indices,
    /// skipping any whose slot-count range can't accommodate `words.len()`. That
    /// length check is a couple of integer comparisons and rejects most patterns
    /// before the expensive slot walk. A pattern matches only when every required
    /// slot is filled and no word is left over, i.e. `required <= len <= total`,
    /// where `required = p.types.len()` (non-optional slots) and `total =
    /// p.slots.len()`.
    fn matches_in<I: IntoIterator<Item = usize>>(
        &self,
        words: &[String],
        resolved: &[WordType],
        candidates: I,
    ) -> Vec<(String, u8)> {
        let wl = words.len();
        let mut out = Vec::new();
        // One chart per sentence, shared by every composed pattern tried
        // against it. See `SubParseMemo`.
        let mut memo: SubParseMemo = HashMap::new();
        for i in candidates {
            let p = &self.patterns[i];
            // Sub-patterns are matched only as spans inside composition slots.
            if p.category.is_some() {
                continue;
            }
            if p.has_sub_slots() {
                // The same cheap length cut a flat pattern gets, from the
                // precomputed span bounds — without it the recursive matcher
                // runs for every sentence on every composed pattern.
                if let Some((lo, hi)) = self.index.borrow().span.get(&i).copied() {
                    if wl < lo || wl > hi {
                        continue;
                    }
                }
                // Composition (Lever C): a span slot can consume many words, so
                // the flat length filter doesn't apply — the recursive matcher
                // decides. Each candidate parse is then FLATTENED and run
                // through the same agreement-aware walk as every flat pattern,
                // so a subject inside a composed noun phrase is checked against
                // its verb. Without that, "The dog see the man." validated.
                let licensed = self
                    .flattenings(resolved, &p.slots, 0, 0, 0, &mut memo)
                    .into_iter()
                    .any(|(end, flat)| {
                        end == wl && self.match_slots_resolved(words, resolved, &flat)
                    });
                if licensed {
                    out.push((p.name.clone(), p.priority));
                }
                continue;
            }
            // Flat fast path: cheap length filter, then the agreement-aware walk.
            if wl < p.types.len() || wl > p.slots.len() {
                continue;
            }
            if self.match_slots_resolved(words, resolved, &p.slots) {
                out.push((p.name.clone(), p.priority));
            }
        }
        out
    }

    /// Indexed lookup for one purpose: visits only patterns of that purpose,
    /// length-filtered, sorted by priority (desc). Shared by the purpose-specific
    /// matchers below.
    fn match_by_purpose(&self, words: &[String], purpose: PatternPurpose) -> Vec<String> {
        let resolved = self.resolve_sentence(words);
        // Collapse a multi-token proper-noun run ("Martin Luther King") to one
        // ProperNoun token so the bare-name subject/object patterns — which lead
        // with a single ProperNoun slot — match full names without per-pattern
        // variants. A no-op (None) unless two proper nouns sit adjacent.
        let collapsed = collapse_np_runs(words, &resolved);
        let (words, resolved): (&[String], &[WordType]) = match &collapsed {
            Some((w, r)) => (w.as_slice(), r.as_slice()),
            None => (words, resolved.as_slice()),
        };
        self.ensure_index();
        // Clone the bucket out so the index borrow is released before matching —
        // composition slots may rebuild/borrow the index recursively.
        let bucket: Vec<usize> = self
            .index
            .borrow()
            .by_purpose
            .get(&purpose)
            .cloned()
            .unwrap_or_default();
        let mut matches = self.matches_in(words, &resolved, bucket);
        // Every purpose, not only questions: a Fragment pattern such as
        // `inv_cond_had_*` names its "had" by tag, so "Wanted he gone?" rode it.
        matches.retain(|(name, _)| crate::patterns::social_questions::licensed(name, words));
        matches.sort_by(|a, b| b.1.cmp(&a.1));
        matches.into_iter().map(|(name, _)| name).collect()
    }

    /// Concrete flat slot sequences for a pattern, sub slots replaced by
    /// registered sub-patterns of their category — one per combination, capped.
    ///
    /// Generation runs the opposite way from matching: there are no words yet,
    /// so `flattenings` — which chooses an analysis by what the words allow —
    /// has nothing to go on. A generator instead needs a realization that the
    /// rest of the frame will accept, and it cannot know in advance which: the
    /// FIRST noun-phrase shape is singular, so pairing it with a frame's
    /// `VerbPl` produces an agreement error and the pattern looks unsatisfiable
    /// when it is merely mis-realized. So this offers every combination and the
    /// caller tries them until one validates — the generation-side mirror of
    /// the matcher trying flattenings until one is licensed.
    ///
    /// Exists because the generated-corpus ratchet instantiates every pattern.
    /// Without it a composed pattern presents a slot whose `word_type` is the
    /// placeholder `Unknown` and the ratchet fails on the tooling, not the
    /// grammar.
    pub fn expansions_for_generation(&self, slots: &[Slot]) -> Vec<Vec<Slot>> {
        /// Enough to reach a realization of every number/shape combination a
        /// frame can demand, without enumerating an exponential cross product.
        const MAX_GEN_EXPANSIONS: usize = 24;

        self.ensure_index();
        let mut out: Vec<Vec<Slot>> = vec![Vec::new()];
        for slot in slots {
            match &slot.sub {
                None => {
                    for e in out.iter_mut() {
                        e.push(slot.clone());
                    }
                }
                Some(cat) => {
                    let members: Vec<usize> = self
                        .index
                        .borrow()
                        .by_category
                        .get(cat)
                        .cloned()
                        .unwrap_or_default();
                    if members.is_empty() {
                        return Vec::new();
                    }
                    let mut next: Vec<Vec<Slot>> = Vec::new();
                    for pi in members {
                        let inner = self.patterns[pi].slots.clone();
                        // A sub-pattern may itself compose.
                        for realized in self.expansions_for_generation(&inner) {
                            for prefix in &out {
                                if next.len() >= MAX_GEN_EXPANSIONS {
                                    break;
                                }
                                let mut e = prefix.clone();
                                e.extend(realized.iter().cloned());
                                next.push(e);
                            }
                        }
                    }
                    if next.is_empty() {
                        return Vec::new();
                    }
                    out = next;
                }
            }
        }
        out
    }

    /// Every way any sub-pattern of `cat` can consume words starting at `wi`,
    /// paired with the flat slots it used — memoized for the sentence.
    ///
    /// This is the reusable half of composed matching: the analysis of a noun
    /// phrase at a position does not depend on which frame asked for it, so it
    /// is computed once and shared. Without the memo, a wave of a hundred
    /// frames that all begin with a noun phrase re-parses the same phrase a
    /// hundred times per sentence.
    fn sub_parses(
        &self,
        resolved: &[WordType],
        cat: &Category,
        wi: usize,
        depth: usize,
        memo: &mut SubParseMemo,
    ) -> Vec<(usize, Vec<Slot>)> {
        if let Some(hit) = memo.get(&(cat.clone(), wi)) {
            return hit.clone();
        }
        self.ensure_index();
        let bucket: Vec<usize> = self
            .index
            .borrow()
            .by_category
            .get(cat)
            .cloned()
            .unwrap_or_default();
        let mut heads: Vec<(usize, Vec<Slot>)> = Vec::new();
        for pi in bucket {
            // Cheap rejection before recursing: a sub-pattern whose first
            // required slot cannot accept the word at `wi` can never match
            // here. With eighteen noun-phrase shapes registered, this is the
            // difference between trying all of them at every position and
            // trying the two or three that could possibly start.
            if let Some(first) = self.patterns[pi].slots.iter().find(|s| !s.optional) {
                if first.sub.is_none()
                    && (wi >= resolved.len()
                        || !Self::slot_accepts(&resolved[wi], &first.word_type))
                {
                    continue;
                }
            }
            let sub_slots = self.patterns[pi].slots.clone();
            // Dedup on the END position and slot TYPES: two sub-patterns that
            // consume the same words with the same shape are the same analysis
            // as far as the agreement walk is concerned. `Slot` is not `Eq`, so
            // compare the parts that matter.
            for parse in self.flattenings(resolved, &sub_slots, 0, wi, depth + 1, memo) {
                let key: Vec<&WordType> = parse.1.iter().map(|s| &s.word_type).collect();
                let seen = heads
                    .iter()
                    .any(|(e, f)| *e == parse.0
                        && f.iter().map(|s| &s.word_type).collect::<Vec<_>>() == key);
                if !seen {
                    heads.push(parse);
                }
            }
        }
        memo.insert((cat.clone(), wi), heads.clone());
        heads
    }

    /// Every way `slots` can consume `words[wi..]`, paired with the FLAT slot
    /// sequence that analysis used — composition slots replaced by the concrete
    /// sub-pattern slots chosen for them.
    ///
    /// This is what lets a composed pattern be agreement-checked. `reach_ends`
    /// answers only "does the shape fit", so the composed path used to skip
    /// `match_slots_resolved` — the agreement-aware walk — entirely, and
    /// "The dog see the man." validated through a composed noun phrase. The walk
    /// reads FLAT slots to find a subject and its verb, so a subject hidden
    /// inside a sub-span was invisible to it. Handing it the flattening makes
    /// the composed path use the same agreement machinery as every other
    /// pattern, rather than a second copy that would drift.
    ///
    /// Several analyses can fit the same words ("the old man" as Det+Adj+Noun,
    /// or Det + an adjective-phrase sub-pattern), so this returns all of them
    /// and the caller accepts the pattern if ANY is licensed — which is what a
    /// parser does: try analyses until one survives the constraints.
    ///
    /// Capped at [`MAX_FLATTENINGS`]: an ambiguous grammar can produce
    /// exponentially many parses, and a matcher that stalls is worse than one
    /// that misses a rare reading.
    fn flattenings(
        &self,
        resolved: &[WordType],
        slots: &[Slot],
        si: usize,
        wi: usize,
        depth: usize,
        memo: &mut SubParseMemo,
    ) -> Vec<(usize, Vec<Slot>)> {
        const MAX_COMPOSE_DEPTH: usize = 256;
        if depth > MAX_COMPOSE_DEPTH {
            return Vec::new();
        }
        if si == slots.len() {
            return vec![(wi, Vec::new())];
        }
        let slot = &slots[si];
        let mut out: Vec<(usize, Vec<Slot>)> = Vec::new();

        let push = |out: &mut Vec<(usize, Vec<Slot>)>, head: Vec<Slot>, tail: Vec<(usize, Vec<Slot>)>| {
            for (e, rest) in tail {
                if out.len() >= MAX_FLATTENINGS {
                    return;
                }
                let mut flat = head.clone();
                flat.extend(rest);
                out.push((e, flat));
            }
        };

        if let Some(cat) = &slot.sub {
            // Every way this category can start at `wi`, computed once per
            // sentence and reused by every frame that asks — the chart.
            let heads = self.sub_parses(resolved, cat, wi, depth, memo);
            for (mid, sub_flat) in heads {
                if out.len() >= MAX_FLATTENINGS {
                    break;
                }
                let tail = self.flattenings(resolved, slots, si + 1, mid, depth + 1, memo);
                push(&mut out, sub_flat, tail);
            }
            if slot.optional {
                let tail = self.flattenings(resolved, slots, si + 1, wi, depth + 1, memo);
                push(&mut out, Vec::new(), tail);
            }
        } else {
            if wi < resolved.len() && Self::slot_accepts(&resolved[wi], &slot.word_type) {
                let tail = self.flattenings(resolved, slots, si + 1, wi + 1, depth + 1, memo);
                push(&mut out, vec![Slot::req(slot.word_type.clone())], tail);
            }
            if slot.optional {
                let tail = self.flattenings(resolved, slots, si + 1, wi, depth + 1, memo);
                push(&mut out, Vec::new(), tail);
            }
        }
        out
    }

    /// Match ANY pattern that matches (for debugging and general matching)
    pub fn match_any_pattern(&self, words: &[String]) -> Vec<String> {
        let resolved = self.resolve_sentence(words);
        let mut names: Vec<String> = self
            .matches_in(words, &resolved, 0..self.patterns.len())
            .into_iter()
            .map(|(name, _)| name)
            .collect();
        names.sort();
        names
    }

    /// Match patterns - Returns ANY pattern that matches (sentences, questions, fragments, etc.)
    pub fn match_pattern(&self, words: &[String]) -> Vec<String> {
        let resolved = self.resolve_sentence(words);
        let mut matches = self.matches_in(words, &resolved, 0..self.patterns.len());
        matches.retain(|(name, _)| crate::patterns::social_questions::licensed(name, words));
        matches.sort_by(|a, b| b.1.cmp(&a.1));
        matches.into_iter().map(|(name, _)| name).collect()
    }

    /// Match only sentence patterns (declarative sentences)
    pub fn match_sentence_pattern(&self, words: &[String]) -> Vec<String> {
        self.match_by_purpose(words, PatternPurpose::Sentence)
    }

    /// Match patterns excluding error patterns (for cleaner validation)
    pub fn match_non_error_pattern(&self, words: &[String]) -> Vec<String> {
        let resolved = self.resolve_sentence(words);
        let collapsed = collapse_np_runs(words, &resolved);
        let (words, resolved): (&[String], &[WordType]) = match &collapsed {
            Some((w, r)) => (w.as_slice(), r.as_slice()),
            None => (words, resolved.as_slice()),
        };
        let candidates = (0..self.patterns.len())
            .filter(|&i| !self.patterns[i].name.starts_with("error_"));
        let mut matches = self.matches_in(words, resolved, candidates);
        matches.retain(|(name, _)| crate::patterns::social_questions::licensed(name, words));
        matches.sort_by(|a, b| b.1.cmp(&a.1));
        matches.into_iter().map(|(name, _)| name).collect()
    }

    /// Match patterns by specific purpose (for fragments, valid fragments, etc.)
    pub fn match_pattern_by_purpose(&self, words: &[String], purpose: PatternPurpose) -> Vec<String> {
        self.match_by_purpose(words, purpose)
    }

    /// Match question patterns
    pub fn match_question_pattern(&self, words: &[String]) -> Vec<String> {
        let mut matches = self.match_by_purpose(words, PatternPurpose::Question);
        // The small-talk frames name their operator by part of speech only, so
        // "What wanted they like?" fit the do-frame. Check the literal word.
        matches.retain(|name| crate::patterns::social_questions::licensed(name, words));
        // These frames require a modal and, for a partitive, the literal
        // "of". Generic auxiliary/preposition slots would accept other words.
        if matches.is_empty() && matches!(words.first().map(String::as_str),
            Some("can" | "could" | "will" | "would" | "should" | "may" | "might" | "must" | "shall"))
        {
            use WordType::*;
            let tags = self.resolve_sentence(words);
            let frame = match tags.as_slice() {
                [Auxiliary, Determiner, NounSg | NounPl, VerbBase | VerbPl] =>
                    Some("q_modal_determined_subject"),
                [Auxiliary, ProperNoun, VerbBase | VerbPl] => Some("q_modal_named_subject"),
                [Auxiliary, NounSg, VerbBase | VerbPl]
                    if CAPS_HINT.with(|h| matches!(h.borrow().as_slice(), [_, 1 | 2, _])) =>
                    Some("q_modal_named_subject"),
                [Auxiliary, NounPl, VerbBase | VerbPl] => Some("q_modal_plural_subject"),
                [Auxiliary, PronounSubj | PronounSg3, VerbBase | VerbPl, NounPl] =>
                    Some("q_modal_plural_object"),
                [Auxiliary, PronounSubj | PronounSg3, VerbBase | VerbPl, Determiner,
                    NounSg, Preposition, NounPl] if words[5] == "of" =>
                    Some("q_modal_partitive_object"),
                _ => None,
            };
            if let Some(name) = frame {
                matches.push(name.into());
            }
        }
        matches
    }

    /// Match negative patterns
    pub fn match_negative_pattern(&self, words: &[String]) -> Vec<String> {
        self.match_by_purpose(words, PatternPurpose::Negative)
    }

    /// Match echo question patterns
    pub fn match_echo_pattern(&self, words: &[String]) -> Vec<String> {
        self.match_by_purpose(words, PatternPurpose::EchoQuestion)
    }
    
    /// Get all patterns for a specific purpose
    pub fn get_patterns_by_purpose(&self, purpose: PatternPurpose) -> Vec<&Pattern> {
        self.patterns.iter()
            .filter(|p| p.purpose == purpose)
            .collect()
    }
    
    /// Get all generatable sentence patterns
    pub fn get_sentence_patterns(&self) -> Vec<&Pattern> {
        self.patterns.iter()
            .filter(|p| p.is_generatable_sentence())
            .collect()
    }
    
    /// Get all question patterns
    pub fn get_question_patterns(&self) -> Vec<&Pattern> {
        self.patterns.iter()
            .filter(|p| p.is_question())
            .collect()
    }
    
    /// Get all negative patterns
    pub fn get_negative_patterns(&self) -> Vec<&Pattern> {
        self.patterns.iter()
            .filter(|p| p.is_negative())
            .collect()
    }
    
    /// Get all echo question patterns
    pub fn get_echo_patterns(&self) -> Vec<&Pattern> {
        self.patterns.iter()
            .filter(|p| p.is_echo_question())
            .collect()
    }

    /// Get the advanced multi-clause patterns (src/patterns/advanced/). These
    /// are namespaced with `mc_` / `mcx_` prefixes when registered (distinct
    /// from the `adv_` prefix used for single adverbial-clause patterns).
    pub fn get_advanced_patterns(&self) -> Vec<&Pattern> {
        self.patterns.iter()
            .filter(|p| p.name.starts_with("mc_") || p.name.starts_with("mcx_"))
            .collect()
    }

    /// Public method to check if a pattern matches (for debugging)
    pub fn does_pattern_match(&self, words: &[String], pattern_name: &str) -> bool {
        if let Some(pattern) = self.patterns.iter().find(|p| p.name == pattern_name) {
            self.match_slots(words, &pattern.slots)
        } else {
            false
        }
    }

    /// Match slots with strict validation including subject-verb agreement.
    ///
    /// Convenience wrapper that resolves the sentence's POS tags and delegates to
    /// [`Lexicon::match_slots_resolved`]. When matching one sentence against many
    /// patterns, resolve once and call `match_slots_resolved` directly so the
    /// whole-sentence resolution is not repeated per pattern.
    pub fn match_slots(&self, words: &[String], slots: &[Slot]) -> bool {
        // Whole-sentence resolution so homograph verbs/nouns are tagged using
        // global context, not just immediate neighbours.
        let resolved = self.resolve_sentence(words);
        self.match_slots_resolved(words, &resolved, slots)
    }

    /// Match slots against pre-resolved POS tags. `resolved` must be
    /// `self.resolve_sentence(words)`; hoisting that call out of a per-pattern
    /// loop is the entire point — resolution depends only on `words`, not on the
    /// pattern, so it is wasteful to recompute it for every candidate pattern.
    pub fn match_slots_resolved(
        &self,
        words: &[String],
        resolved: &[WordType],
        slots: &[Slot],
    ) -> bool {
        let mut wi = 0;
        let mut si = 0;

        // Track subject information for agreement checking
        let mut subject_word: Option<String> = None;
        let mut subject_is_plural: Option<bool> = None;
        let mut subject_index: usize = 0;
        let mut verb_found = false;
        // True when VerbPast or Auxiliary appeared anywhere before the current slot —
        // after "did", "can", "will", etc. the main verb is always base form.
        let mut saw_auxiliary = false;
        // True between a fronted preposition and the noun it governs, so the object
        // of a leading prepositional phrase ("In the house they live", "On the hill
        // they wait") is not mistaken for the clause subject.
        let mut pp_object_pending = false;

        // Wh-fronted object/measure phrase: "which boy DO THEY like?", "how many
        // times HAS HE walked?" — a QuestionWord opens a fronted noun phrase, then
        // a finite verb and ANOTHER subject candidate follow. The fronted noun is
        // the clause's object (or a measure adverbial), not its subject: skip it in
        // the subject search so the walk sees the do-support inversion (finite verb
        // before the real subject) instead of failing agreement on "boy do" /
        // "times has". Detected from the slot shape [QW, (Det,) N, V, SUBJ, …].
        let wh_object_fronting = {
            let ty = |k: usize| slots.get(k).map(|s| &s.word_type);
            let is_noun = |t: Option<&WordType>| matches!(t,
                Some(WordType::NounSg) | Some(WordType::NounPl));
            let is_finite = |t: Option<&WordType>| matches!(t,
                Some(WordType::VerbSg) | Some(WordType::VerbPl)
                | Some(WordType::VerbPast) | Some(WordType::VerbBe));
            let is_subj = |t: Option<&WordType>| matches!(t,
                Some(WordType::PronounSubj) | Some(WordType::PronounSg3)
                | Some(WordType::NounSg) | Some(WordType::NounPl)
                | Some(WordType::ProperNoun) | Some(WordType::Determiner));
            // True do-support carries a SECOND verb after the inverted subject
            // ("which boy do they SEE?"); a subject wh-question does not ("which
            // boy eats the food?" — the noun after the verb is the object, and
            // the fronted noun really is the subject). Require it — EXCEPT for a
            // copular wh-PREDICATE question ("how OLD are you?", "which BOY is
            // he?"), where the fronted noun is the predicate complement and the
            // post-copular PRONOUN is the subject; a pronoun is never the
            // complement in that frame, so no second verb is needed.
            let second_verb_after = |k: usize| slots[k..].iter().any(|s| matches!(
                s.word_type,
                WordType::VerbSg | WordType::VerbPl | WordType::VerbBase
                | WordType::VerbPast | WordType::VerbBe | WordType::VerbIng));
            let is_pron = |t: Option<&WordType>| matches!(t,
                Some(WordType::PronounSubj) | Some(WordType::PronounSg3));
            matches!(ty(0), Some(WordType::QuestionWord))
                && ((is_noun(ty(1)) && is_finite(ty(2)) && is_subj(ty(3))
                        && second_verb_after(4))
                    || (matches!(ty(1), Some(WordType::Determiner))
                        && is_noun(ty(2)) && is_finite(ty(3)) && is_subj(ty(4))
                        && second_verb_after(5))
                    || (is_noun(ty(1))
                        && matches!(ty(2), Some(WordType::VerbBe))
                        && is_pron(ty(3)))
                    // "what kind OF MUSIC do you like?": the fronted noun has a
                    // PP; its object is skipped by the fronted-PP guard below.
                    || (is_noun(ty(1)) && matches!(ty(2), Some(WordType::Preposition))
                        && is_noun(ty(3)) && is_finite(ty(4)) && is_pron(ty(5))
                        && second_verb_after(6)))
        };
        let mut wh_object_pending = wh_object_fronting;

        // Vocative: a pattern that OPENS with a proper noun directly followed by
        // a plural/base verb slot is an addressed imperative ("John, come here."
        // with the comma dropped) — the name is the addressee, not the subject,
        // so it must not capture subject agreement. One-shot, like the wh guard.
        let mut vocative_pending = matches!(
            slots.first().map(|s| &s.word_type), Some(WordType::ProperNoun))
            && matches!(slots.get(1).map(|s| &s.word_type),
                Some(WordType::VerbPl) | Some(WordType::VerbBase))
            // When the comma mask says there is NO comma after the name, it is
            // the subject, not an addressee: "Ada like music." validated
            // through this guard. A mask for a DIFFERENT length means this is
            // a span of a larger sentence — a comma segment or a peeled clause
            // ("Ada like music, Bo." re-matched "ada like music" here) — and a
            // span that runs name + verb has no comma between them, since
            // segments are cut AT commas. Only with no mask at all (a bare
            // resolve, no original text) does it stay as it was.
            && if comma_mask_installed(words.len()) {
                comma_after(0, words.len())
            } else {
                !comma_mask_present()
            };

        // Irrealis mood licenses the past subjunctive `were` with a singular subject
        // ("If I were you", "I wish she were here"). Detected from a trigger word.
        let irrealis = words.iter().any(|w| matches!(w.to_lowercase().as_str(),
            "if" | "wish" | "wishes" | "wished" | "rather" | "though" | "suppose"
            | "supposing" | "imagine"));

        // A clause-initial gerund ("Swimming ...") or to-infinitive ("To win ...")
        // phrase is the subject and is grammatically singular. Pre-seed a singular
        // subject so a noun *inside* that phrase (an object, as in "Reading books
        // ...") is not mistaken for the subject, and so the finite verb's agreement
        // is checked against the (singular) phrase rather than its object. An
        // adverb-led participial ("Without eating the boy, they eat", "Quickly
        // grabbing the rope, they climbed") gets the same treatment: the noun
        // inside the fronted -ing phrase is its object, never the matrix subject.
        let nonfinite_subject = match slots.first().map(|s| &s.word_type) {
            Some(WordType::VerbIng) => true,
            Some(WordType::Adverb) => matches!(
                slots.get(1).map(|s| &s.word_type), Some(WordType::VerbIng)),
            Some(WordType::Preposition) => {
                words.first().map(|w| w.eq_ignore_ascii_case("to")).unwrap_or(false)
                    && matches!(slots.get(1).map(|s| &s.word_type),
                                Some(WordType::VerbPl) | Some(WordType::VerbBase))
            }
            _ => false,
        };
        if nonfinite_subject {
            subject_word = words.first().cloned();
            subject_is_plural = Some(false);
        }

        // Whether the CURRENT clause already has a verb slot: a conjunction after
        // that point starts a new clause (see the reset below); a conjunction
        // before it merely coordinates noun phrases ("the boy and the girl eat"),
        // whose compound-subject plural must survive.
        let mut clause_saw_verb = false;

        while si < slots.len() && wi < words.len() {
            let actual = resolved[wi].clone();

            // Clause boundary: a conjunction after the clause's verb starts a NEW
            // clause, so agreement restarts per clause — "they eat and he eats"
            // must not key the first subject to the second clause's verb. The
            // complementizers "that"/"lest"/"whether" are exempt: they can head a
            // mandative-subjunctive clause ("they suggest that he EAT"), whose
            // base-form verb must not be agreement-checked against its subject.
            if slots[si].word_type == WordType::Conjunction
                && clause_saw_verb
                && !matches!(words[wi].to_lowercase().as_str(), "that" | "lest" | "whether")
            {
                subject_word = None;
                subject_is_plural = None;
                verb_found = false;
                saw_auxiliary = false;
                pp_object_pending = false;
                clause_saw_verb = false;
            }
            if matches!(slots[si].word_type,
                WordType::VerbSg | WordType::VerbPl | WordType::VerbBase
                | WordType::VerbPast | WordType::VerbBe | WordType::VerbIng
                | WordType::Auxiliary)
            {
                clause_saw_verb = true;
            }

            // Track any VerbPast/Auxiliary slot seen so far — after these, base form is correct.
            if matches!(slots[si].word_type, WordType::VerbPast | WordType::Auxiliary) {
                saw_auxiliary = true;
            }
            // Subject-auxiliary inversion: a finite verb before the subject is
            // do-support / copula fronting ("Does the boy eat?", "Do they eat?"),
            // which licenses a base-form main verb after the subject. Treat it like
            // an auxiliary so the later verb is not agreement-checked. VerbBase
            // included: a verb-initial pattern is an IMPERATIVE ("Take the
            // umbrella in case they complain"), whose later nouns are objects —
            // keying a subordinate verb's agreement to them is wrong.
            if subject_word.is_none()
                && matches!(slots[si].word_type,
                    WordType::VerbSg | WordType::VerbPl | WordType::VerbBe
                    | WordType::VerbBase)
            {
                saw_auxiliary = true;
            }

            // A fronted preposition opens an adjunct PP whose object noun is not the
            // subject; arm a one-shot guard until that noun is consumed.
            if subject_word.is_none() && slots[si].word_type == WordType::Preposition {
                pp_object_pending = true;
            }

            // Identify the subject (first noun or pronoun in subject position)
            if subject_word.is_none() && si < slots.len() {
                let is_subject_type = matches!(slots[si].word_type,
                    WordType::NounSg | WordType::NounPl | WordType::PronounSubj
                    | WordType::PronounSg3 | WordType::ProperNoun);

                // The noun closing a fronted PP is the prepositional object, not the
                // subject: skip it (and disarm the guard) so the real subject after
                // the PP is the one whose agreement is checked.
                if pp_object_pending
                    && matches!(slots[si].word_type, WordType::NounSg | WordType::NounPl)
                {
                    pp_object_pending = false;
                } else if wh_object_pending
                    && matches!(slots[si].word_type, WordType::NounSg | WordType::NounPl)
                {
                    // The noun of a wh-fronted object phrase ("which BOY do they
                    // like") — not the subject; the post-verbal candidate is.
                    wh_object_pending = false;
                } else if matches!(slots[si].word_type, WordType::NounSg | WordType::NounPl)
                    && matches!(words[wi].to_lowercase().as_str(),
                        "times" | "point" | "plus" | "minus")
                {
                    // An arithmetic operator noun ("three TIMES three", "three
                    // POINT one four") names the operation, not a participant —
                    // it is never the clause subject, and the expression it sits
                    // in agrees as a singular whole ("three times three IS nine").
                } else if vocative_pending
                    && slots[si].word_type == WordType::ProperNoun
                {
                    // The addressed name of a vocative imperative ("JOHN, come
                    // here") — not the subject; with no subject found, the
                    // inversion guard then treats the verb as an imperative.
                    vocative_pending = false;
                } else if is_subject_type {
                    subject_word = Some(words[wi].clone());
                    subject_index = wi;
                    
                    // Determine if subject is plural
                    subject_is_plural = Some(match &slots[si].word_type {
                        WordType::NounPl => true,
                        // PronounSg3 slots are filled by PronounSubj words (see
                        // slot_accepts), so judge number from the actual word, not
                        // the slot — keeps "they eats" rejected even in a Sg3 slot.
                        WordType::PronounSubj | WordType::PronounSg3 => {
                            let subj_lower = words[wi].to_lowercase();
                            match subj_lower.as_str() {
                                "we" | "they" | "you" => true,
                                // Bare QUANTIFIER subjects arrive in this arm
                                // because resolver rule 0e retags them
                                // PronounSubj ("Both were executed", "Many
                                // died"). That rule and this table were written
                                // apart and disagreed, so every one of them was
                                // judged third-singular: "Both were young."
                                // rejected while "They were young." — the same
                                // tags, slot for slot — passed. These four are
                                // plural in every reading; the ambiguous ones
                                // are handled below by refusing to judge.
                                "both" | "many" | "several" | "few" => true,
                                // Plural DEMONSTRATIVES reach this arm the same
                                // way, as the subject of "These are good." —
                                // and were third-singular for the same reason,
                                // so "These is good." was never judged either.
                                "these" | "those" => true,
                                _ => false,
                            }
                        }
                        // A proper noun is third-person singular (agrees like
                        // "he"/"she"): "King runs" ok, "King run"/"King are" out.
                        WordType::NounSg | WordType::ProperNoun => false,
                        _ => false,
                    });

                    // Quantifiers that are number-AMBIGUOUS as bare subjects:
                    // "All is well" and "All were freed" are both English, as
                    // are "Most of it is gone" and "Most resumed". Guessing
                    // either way turns one of them into a false reject, so
                    // leave the subject UNJUDGED — `None` skips the agreement
                    // block entirely, which is the honest verdict when neither
                    // reading is an error.
                    if matches!(slots[si].word_type,
                        WordType::PronounSubj | WordType::PronounSg3)
                        && matches!(words[wi].to_lowercase().as_str(),
                            "all" | "most" | "some" | "none" | "any" | "more")
                    {
                        subject_is_plural = None;
                    }

                    // Compound subject: two noun phrases joined by "and" before the
                    // verb are plural ("the boy and the girl eat"). Scan forward from
                    // the subject for an "and"; stop at the verb (coordination ends)
                    // or a preposition (the "and" then sits inside a PP — "the boy
                    // with the hat and the coat eats" — and is not subject-level).
                    let mut k = wi + 1;
                    while k < words.len() {
                        match resolved[k] {
                            WordType::VerbSg | WordType::VerbPl | WordType::VerbBe
                            | WordType::VerbPast | WordType::Preposition => break,
                            WordType::Conjunction if words[k].eq_ignore_ascii_case("and") => {
                                subject_is_plural = Some(true);
                                break;
                            }
                            _ => {}
                        }
                        k += 1;
                    }
                }
            }

            // Pronoun case checking - subject position requires subject pronoun
            if si == 0 && slots[si].word_type == WordType::PronounSubj {
                if actual == WordType::PronounObj {
                    return false;
                }
            }

            // Object position requires object pronoun
            if slots[si].word_type == WordType::PronounObj && actual == WordType::PronounSubj {
                return false;
            }

            // Subject-verb agreement checking
            if let (Some(subj_word), Some(subj_plural)) = (&subject_word, subject_is_plural) {
                // With a non-finite subject phrase, the bare VerbPl slot is the
                // gerund/infinitive itself, not the finite verb — only the -s form
                // or copula carries agreement, so don't let VerbPl trigger the check.
                let is_verb = if nonfinite_subject {
                    matches!(slots[si].word_type, WordType::VerbSg | WordType::VerbBe)
                } else {
                    matches!(slots[si].word_type,
                        WordType::VerbSg | WordType::VerbPl | WordType::VerbBe)
                };

                if is_verb && !verb_found && wi > subject_index {
                    verb_found = true;
                    
                    // Check agreement based on subject plurality
                    match &slots[si].word_type {
                        WordType::VerbSg => {
                            // Singular verb requires singular subject
                            if subj_plural {
                                return false;
                            }
                            let subj_lower = subj_word.to_lowercase();
                            if subj_lower == "i" {
                                return false;
                            }
                        }
                        WordType::VerbPl => {
                            // After any auxiliary or past tense ("did", "can", "will", etc.)
                            // the main verb is always base form — skip agreement check.
                            // Likewise after the infinitive marker "to" ("the third
                            // boy TO EAT", "the first woman TO EDIT a newspaper"):
                            // the verb is a non-finite infinitive, not the clause's
                            // agreeing predicate.
                            let after_to = wi > 0
                                && words[wi - 1].eq_ignore_ascii_case("to");
                            if saw_auxiliary || after_to {
                                // no check needed
                            } else {
                            let subj_lower = subj_word.to_lowercase();
                            let is_i_or_you = subj_lower == "i" || subj_lower == "you";
                            if !subj_plural && !is_i_or_you {
                                return false;
                            }
                            if !subj_plural && subj_lower != "i" && subj_lower != "you" {
                                return false;
                            }
                            }
                        }
                        WordType::VerbBe => {
                            let verb_lower = words[wi].to_lowercase();
                            let subj_lower = subj_word.to_lowercase();
                            
                            match (subj_lower.as_str(), verb_lower.as_str()) {
                                ("i", "am") => {}
                                ("i", "is") => return false,
                                ("i", "are") => return false,
                                ("i", "was") => {}
                                ("i", "were") => if !irrealis { return false },
                                ("you", "are") => {}
                                ("you", "is") => return false,
                                ("you", "am") => return false,
                                ("you", "were") => {}
                                ("you", "was") => return false,
                                ("he" | "she" | "it", "is") => {}
                                ("he" | "she" | "it", "are") => return false,
                                ("he" | "she" | "it", "was") => {}
                                ("he" | "she" | "it", "were") => if !irrealis { return false },
                                ("we" | "they", "are") => {}
                                ("we" | "they", "is") => return false,
                                ("we" | "they", "were") => {}
                                ("we" | "they", "was") => return false,
                                _ => {
                                    if subj_plural && (verb_lower == "is" || verb_lower == "was") {
                                        return false;
                                    }
                                    if !subj_plural && verb_lower == "are" {
                                        return false;
                                    }
                                    if !subj_plural && verb_lower == "were" && !irrealis {
                                        return false;
                                    }
                                }
                            }
                        }
                        _ => {}
                    }
                }
            }

            // Number-noun agreement: Number slot followed immediately by a Noun slot.
            // Operator nouns are exempt — "three POINT one four" / "three TIMES
            // three" name an operation, not a counted noun, so no count agreement
            // applies.
            if actual == WordType::Number && slots[si].word_type == WordType::Number {
                if let Some(next_slot) = slots.get(si + 1) {
                    if let Some(next_word) = words.get(wi + 1) {
                        let operator_noun = matches!(next_word.to_lowercase().as_str(),
                            "times" | "point" | "plus" | "minus");
                        let noun_type = &next_slot.word_type;
                        match noun_type {
                            WordType::NounSg | WordType::NounPl if !operator_noun => {
                                if !self.check_number_agreement(&words[wi], next_word, noun_type) {
                                    return false;
                                }
                            }
                            _ => {}
                        }
                    }
                }
            }

            if Self::slot_accepts(&actual, &slots[si].word_type) {
                wi += 1;
                si += 1;
            } else if slots[si].optional {
                si += 1;
            } else {
                return false;
            }
        }

        while si < slots.len() && slots[si].optional {
            si += 1;
        }

        wi == words.len() && si == slots.len()
    }

    /// Whether a word's resolved type satisfies a pattern slot's expected type.
    /// VerbBase and VerbPl are interchangeable: for regular verbs the base form
    /// equals the plural form ("water", "plant", "walk"), and dynamic tagging is
    /// not consistent about which it assigns. Subject-verb agreement is enforced
    /// from the SLOT type (e.g. a VerbPl slot still rejects "he water ..."), so
    /// accepting a base-form word in a VerbPl slot does not weaken agreement.
    fn slot_accepts(actual: &WordType, slot_type: &WordType) -> bool {
        actual == slot_type
            || matches!(
                (actual, slot_type),
                (WordType::VerbBase, WordType::VerbPl) | (WordType::VerbPl, WordType::VerbBase)
                // The resolver tags he/she/it as PronounSubj and never emits
                // PronounSg3, so a PronounSg3 slot (third-person-singular subject)
                // is satisfied by a PronounSubj word. Subject-verb agreement is
                // still enforced from the actual word, so this can't accept a
                // number mismatch.
                | (WordType::PronounSubj, WordType::PronounSg3)
                // A proper noun is a singular noun phrase, so it fills any plain
                // NounSg slot (objects, complements, post-determiner). Bare
                // proper-noun *subjects* are handled by dedicated ProperNoun-slot
                // patterns, so this one-way acceptance never lets a bare common
                // noun pass where only a name should.
                | (WordType::ProperNoun, WordType::NounSg)
            )
    }

    pub fn diagnose(&self, words: &[String]) -> DiagResult {
        let tagged = self.resolve_sentence(words);
        self.diagnose_tagged(words, &tagged)
    }

    /// Use the exact contextual readings selected during validation.
    pub(crate) fn diagnose_tagged(&self, words: &[String], tagged: &[WordType]) -> DiagResult {
        debug_assert_eq!(words.len(), tagged.len());
        let unknown: Vec<String> = words.iter().zip(tagged)
            .filter(|(_, t)| **t == WordType::Unknown)
            .map(|(w, _)| w.clone())
            .collect();

        let mut best_pattern: Option<String> = None;
        let mut best_score = 0usize;
        let mut best_fail: Option<FailDetail> = None;

        for pattern in self.patterns.iter().filter(|p| p.purpose == PatternPurpose::Sentence) {
            let (score, fail) = self.score_match(words, tagged, &pattern.slots);
            let adjusted_score = score + (pattern.priority as usize * 10);
            if adjusted_score > best_score {
                best_score = adjusted_score;
                best_pattern = Some(pattern.name.clone());
                best_fail = fail;
            }
        }

        DiagResult { unknown, best_pattern, best_fail }
    }

    fn score_match(
        &self,
        words: &[String],
        tagged: &[WordType],
        slots: &[Slot],
    ) -> (usize, Option<FailDetail>) {
        let mut wi = 0;
        let mut si = 0;
        let mut score = 0;
        
        let mut subject_index = 0;
        let mut subject_found = false;

        while si < slots.len() && wi < words.len() {
            let actual = tagged[wi].clone();

            if !subject_found && si < slots.len() {
                let is_subject = matches!(slots[si].word_type, 
                    WordType::NounSg | WordType::NounPl | WordType::PronounSubj | WordType::PronounSg3);
                if is_subject {
                    subject_found = true;
                    subject_index = wi;
                }
            }

            if actual == slots[si].word_type {
                score += 1;
                wi += 1;
                si += 1;
            } else if slots[si].optional {
                si += 1;
            } else {
                let is_close = wi == subject_index && matches!(slots[si].word_type, WordType::NounSg | WordType::NounPl);
                
                let fail = FailDetail {
                    word: words[wi].clone(),
                    actual: tagged[wi].clone(),
                    expected: slots[si].word_type.clone(),
                    position: wi,
                    is_close,
                };
                return (score, Some(fail));
            }
        }
        (score, None)
    }

    /// Return up to five alternatives within two edits, breaking ties alphabetically.
    pub fn suggest_corrections(&self, word: &str) -> Vec<String> {
        let target = word.to_lowercase();
        let len = target.chars().count();
        let mut best = Vec::with_capacity(6);
        for candidate in self.words.keys() {
            if len.abs_diff(candidate.chars().count()) > 2 {
                continue;
            }
            let distance = crate::utils::levenshtein_distance(&target, candidate);
            if (1..=2).contains(&distance) {
                let entry = (distance, candidate);
                let index = best.partition_point(|item| *item < entry);
                if index < 5 {
                    best.insert(index, entry);
                    best.truncate(5);
                }
            }
        }
        best.into_iter().map(|(_, word)| word.clone()).collect()
    }

    pub fn list_words_by_type(&self, word_type: &WordType) -> Vec<String> {
        self.words.iter()
            .filter_map(|(w, types)| {
                if types.contains(word_type) {
                    Some(w.clone())
                } else {
                    None
                }
            })
            .collect()
    }

    pub fn word_count(&self) -> usize {
        self.words.len()
    }

    pub fn clear_cache(&self) {
        if let Ok(mut cache) = WORD_TYPE_CACHE.lock() {
            cache.clear();
        }
    }

    pub fn show_lexicon(&self) {
        println!("========================================");
        println!("LEXICON ({} unique words)", self.words.len());
        println!("========================================");
        for wt in [
            WordType::Determiner,
            WordType::QuestionWord,
            WordType::NounSg,
            WordType::NounPl,
            WordType::PronounSubj,
            WordType::PronounObj,
            WordType::PronounSg3,
            WordType::Auxiliary,
            WordType::VerbSg,
            WordType::VerbPl,
            WordType::VerbBe,
            WordType::VerbPast,
            WordType::VerbIng,
            WordType::Adjective,
            WordType::Preposition,
            WordType::Adverb,
            WordType::Conjunction,
            WordType::Apostrophe,
            WordType::Number,
            WordType::Ordinal,
            WordType::Interjection,
        ] {
            let words = self.list_words_by_type(&wt);
            if !words.is_empty() {
                print!("{:?} ({}): ", wt, words.len());
                if words.len() > 12 {
                    let mut sample = words.clone();
                    sample.sort();
                    println!("{:?} ...", &sample[..12]);
                } else {
                    let mut sorted = words;
                    sorted.sort();
                    println!("{:?}", sorted);
                }
            }
        }
        println!("========================================");
    }
    
    pub fn show_patterns_by_purpose(&self) {
        use colored::Colorize;
        
        println!("========================================");
        println!("PATTERNS ({} total)", self.patterns.len());
        println!("========================================");
        
        let purposes = vec![
            PatternPurpose::Sentence,
            PatternPurpose::Question,
            PatternPurpose::Negative,
            PatternPurpose::EchoQuestion,
            PatternPurpose::Fragment,
            PatternPurpose::Error,
            PatternPurpose::ValidFragment,
        ];
        
        for purpose in purposes {
            let patterns: Vec<&Pattern> = self.patterns.iter()
                .filter(|p| p.purpose == purpose)
                .collect();
            
            if !patterns.is_empty() {
                println!("\n{}:", format!("{:?}", purpose).cyan().bold());
                for pattern in patterns {
                    let slot_str: Vec<String> = pattern.slots.iter().map(|s| {
                        let t = format!("{:?}", s.word_type);
                        if s.optional { format!("[{}?]", t) } else { t }
                    }).collect();
                    println!("  • {}: {}", pattern.name, slot_str.join(" "));
                }
            }
        }
        
        println!("\n{}", "💡 Total patterns:".bold());
        println!("   • {} valid patterns for generation", self.get_sentence_patterns().len());
        println!("   • {} question patterns", self.get_question_patterns().len());
        println!("   • {} negative patterns", self.get_negative_patterns().len());
        println!("   • {} echo question patterns", self.get_echo_patterns().len());
    }

    pub fn type_from_str(&self, s: &str) -> Option<WordType> {
        match s.to_lowercase().as_str() {
            "det" | "determiner" => Some(WordType::Determiner),
            "qword" | "question" => Some(WordType::QuestionWord),
            "noun_sg" | "noun" => Some(WordType::NounSg),
            "noun_pl" => Some(WordType::NounPl),
            "verb_sg" => Some(WordType::VerbSg),
            "verb_pl" => Some(WordType::VerbPl),
            "verb_base" => Some(WordType::VerbBase),
            "verb_past" => Some(WordType::VerbPast),
            "verb_ing" => Some(WordType::VerbIng),
            "verb_be" => Some(WordType::VerbBe),
            "pronoun_subj" => Some(WordType::PronounSubj),
            "pronoun_obj" => Some(WordType::PronounObj),
            "pronoun_sg3" => Some(WordType::PronounSg3),
            "aux" | "auxiliary" => Some(WordType::Auxiliary),
            "adj" | "adjective" => Some(WordType::Adjective),
            "prep" | "preposition" => Some(WordType::Preposition),
            "adv" | "adverb" => Some(WordType::Adverb),
            "conj" | "conjunction" => Some(WordType::Conjunction),
            "'" | "apostrophe" => Some(WordType::Apostrophe),
            "num" | "number" => Some(WordType::Number),
            "ord" | "ordinal" => Some(WordType::Ordinal),
            _ => None,
        }
    }

    pub fn debug_verb_detection(&self, word: &str) {
        println!("\n🔍 Debugging verb: '{}'", word);
        if let Some(types) = self.get_types(word) {
            println!("   ✓ Static dictionary: {:?}", types);
            return;
        }
        let base_verbs = get_base_verbs_for_debug(self);
        println!("   Base verbs: {}", base_verbs.len());
        if let Some(t) = tag_verb_dynamically(self, word) {
            println!("   ✓ Dynamic detection: {:?}", t);
        } else {
            println!("   ✗ Not detected as any verb form");
        }
    }

    /// Does a numeral agree in number with the noun it counts? "one case" and
    /// "three cases" hold; "one cases" and "three case" do not.
    ///
    /// A numeral this function cannot READ is unjudged, not wrong. That is the
    /// whole of the second `unwrap_or`, and it used to say `false`: since
    /// `parse_number_value` only knows spelled-out cardinals, every DIGIT and
    /// every Roman numeral standing before a noun was reported as a disagreement
    /// and hard-rejected the sentence. "He won 14 of the 19 cases." died here,
    /// with no issue reported, while "He won 14 of the cases." passed — the
    /// numeral was the only difference.
    ///
    /// Digits are deliberately NOT taught to the parser instead. A four-digit
    /// numeral before a noun is usually a year, and a year is a modifier rather
    /// than a count: reading "the 1935 revision" as 1935 revisions would trade
    /// this false reject for a new one. Unjudged is the honest verdict, and it
    /// leaves the check exactly as strong as it was for the words it can read.
    pub fn check_number_agreement(&self, number_word: &str, _noun_word: &str, noun_type: &WordType) -> bool {
        use crate::lexicon::numbers::parse_number_value;

        let Some(value) = parse_number_value(number_word) else {
            return true;
        };

        match noun_type {
            WordType::NounSg => value == 1,
            WordType::NounPl => value != 1,
            _ => true,
        }
    }
    
    pub fn get_number_agreement_error(&self, number_word: &str, noun_word: &str, noun_type: &WordType) -> String {
        use crate::lexicon::numbers::parse_number_value;
        
        let value = parse_number_value(number_word).unwrap_or(0);
        
        match noun_type {
            WordType::NounSg => {
                format!("Number agreement error: '{}' (value {}) requires a plural noun, but '{}' is singular. Use '{} {}' instead.",
                    number_word, value, noun_word, number_word, plural_form(noun_word))
            }
            WordType::NounPl => {
                format!("Number agreement error: '{}' (value 1) requires a singular noun, but '{}' is plural. Use '{} {}' instead.",
                    number_word, noun_word, number_word, singular_form(noun_word))
            }
            _ => format!("Number agreement error: '{}' and '{}' do not agree in number.", number_word, noun_word)
        }
    }
}

/// Collapse maximal runs of consecutive `ProperNoun` tags into a single
/// `ProperNoun` token (the joined words), so a full multi-token name ("Martin
/// Luther King") matches patterns that lead with one `ProperNoun` slot. Returns
/// `None` — and the caller keeps the originals — unless at least two proper
/// nouns sit adjacent, so the overwhelmingly common single-name / no-name case
/// allocates nothing.
/// Whether `word` is a possessive form ("hitler's", "women's", "king's") with a
/// straight (') or curly (’) apostrophe and a non-trivial stem. Used to tag such
/// tokens as a possessive determiner. The bare clitic "'s" (stem empty) is
/// excluded so it keeps its Apostrophe reading.
fn is_possessive_clitic(word: &str) -> bool {
    let stem = word
        .strip_suffix("'s")
        .or_else(|| word.strip_suffix("\u{2019}s"));
    matches!(stem, Some(s) if s.len() >= 2)
}

/// Collapse multi-token noun phrases into one token each, so the pattern matcher
/// sees the phrase's head type instead of its internal structure.
///
/// Two shapes collapse:
///   * a **proper-noun run** — "Martin Luther King" → one ProperNoun; and
///   * a **postposed identifying numeral** — "chapter 4", "volume III",
///     "Henry VIII" → one token of the HEAD's type (NounSg / ProperNoun).
///
/// The numeral case is what lets ordinary designations parse at all: the tagger
/// already resolves "chapter 4" to NounSg+Number correctly, but no pattern
/// carries that shape in object position, so every "he opened volume 3" was
/// rejected. Collapsing means each existing NounSg/ProperNoun slot accepts a
/// designation for free, rather than needing the shape re-authored across every
/// clause frame.
fn collapse_np_runs(
    words: &[String],
    resolved: &[WordType],
) -> Option<(Vec<String>, Vec<WordType>)> {
    // A Number is an identifying numeral only when it does NOT premodify a
    // following noun: "chapter 4" / "room 3 is empty" collapse, but the second
    // object of a ditransitive must not ("he gave the man 5 dollars" — 5
    // quantifies dollars, it does not identify the man).
    //
    // A designation head is also never itself preceded by a numeral: that shape
    // is a spoken decimal, where the noun is the separator ("one point three" =
    // Number + NounSg + Number). Without this guard "point three" collapses and
    // the decimal patterns stop matching.
    let designation_at = |i: usize| {
        matches!(resolved[i], WordType::NounSg | WordType::ProperNoun)
            && matches!(resolved.get(i + 1), Some(WordType::Number))
            && !matches!(
                resolved.get(i + 2),
                Some(WordType::NounSg | WordType::NounPl | WordType::Adjective)
            )
            && !(i > 0 && resolved[i - 1] == WordType::Number)
    };
    let has_pn_run = resolved
        .windows(2)
        .any(|w| w[0] == WordType::ProperNoun && w[1] == WordType::ProperNoun);
    let has_designation = (0..resolved.len()).any(designation_at);
    if !has_pn_run && !has_designation {
        return None;
    }
    let mut cw: Vec<String> = Vec::with_capacity(words.len());
    let mut cr: Vec<WordType> = Vec::with_capacity(resolved.len());
    let mut i = 0;
    while i < resolved.len() {
        let start = i;
        let tag = if resolved[i] == WordType::ProperNoun {
            while i + 1 < resolved.len() && resolved[i + 1] == WordType::ProperNoun {
                i += 1;
            }
            WordType::ProperNoun
        } else {
            resolved[i].clone()
        };
        // Absorb the numeral into the head it identifies.
        if designation_at(i) {
            i += 1;
        }
        cw.push(words[start..=i].join(" "));
        cr.push(tag);
        i += 1;
    }
    Some((cw, cr))
}

fn singular_form(plural: &str) -> String {
    if plural.ends_with("ies") {
        format!("{}y", &plural[..plural.len() - 3])
    } else if plural.ends_with("ves") {
        format!("{}f", &plural[..plural.len() - 3])
    } else if plural.ends_with("es") && plural.len() > 2 {
        plural[..plural.len() - 2].to_string()
    } else if plural.ends_with('s') && plural.len() > 1 {
        plural[..plural.len() - 1].to_string()
    } else {
        plural.to_string()
    }
}

/// Regular plural of a noun. Does NOT know irregulars (child/children) — callers
/// needing those should consult `nouns::is_irregular_plural` first.
pub fn plural_form(singular: &str) -> String {
    if singular.ends_with('y') && !singular.ends_with("ay") && !singular.ends_with("ey") && !singular.ends_with("oy") && !singular.ends_with("uy") {
        format!("{}ies", &singular[..singular.len() - 1])
    } else if singular.ends_with('s') || singular.ends_with("sh") || singular.ends_with("ch") || singular.ends_with('x') || singular.ends_with('z') {
        format!("{}es", singular)
    } else if singular.ends_with('f') && !singular.ends_with("ff") {
        format!("{}ves", &singular[..singular.len() - 1])
    } else if singular.ends_with("fe") {
        format!("{}ves", &singular[..singular.len() - 2])
    } else {
        format!("{}s", singular)
    }
}

#[derive(Debug)]
pub struct FailDetail {
    pub word: String,
    pub actual: WordType,
    pub expected: WordType,
    pub position: usize,
    pub is_close: bool,
}

impl FailDetail {
    pub fn friendly_message(&self) -> String {
        match (&self.expected, &self.actual) {
            (WordType::PronounSubj, WordType::PronounObj) => 
                format!("'{}' is an object pronoun (me/him/her), use subject pronoun (I/he/she)", self.word),
            (WordType::PronounObj, WordType::PronounSubj) =>
                format!("'{}' is a subject pronoun (I/he/she), use object pronoun (me/him/her)", self.word),
            (WordType::VerbSg, WordType::VerbPl) =>
                format!("'{}' is plural form, but singular verb required (adds -s/-es)", self.word),
            (WordType::VerbPl, WordType::VerbSg) =>
                format!("'{}' is singular form, but plural verb required", self.word),
            (WordType::NounSg, WordType::NounPl) =>
                format!("'{}' is plural, but singular noun required", self.word),
            (WordType::NounPl, WordType::NounSg) =>
                format!("'{}' is singular, but plural noun required (numbers greater than one need plural nouns)", self.word),
            _ => format!("Expected {:?} but got {:?}", self.expected, self.actual),
        }
    }
}

#[derive(Debug)]
pub struct DiagResult {
    pub unknown: Vec<String>,
    pub best_pattern: Option<String>,
    pub best_fail: Option<FailDetail>,
}
/// Verbs that take an object and then a to-infinitive about THAT object
/// ("remind me to call", "asked him to leave"), in any inflection. Used only
/// to license an infinitival "to" after the object; see rule 0-inf.
fn is_object_control_verb(word: &str) -> bool {
    const STEMS: &[&str] = &[
        "remind", "ask", "tell", "teach", "allow", "help", "force", "encourage",
        "persuade", "invite", "urge", "expect", "warn", "order", "advise", "beg",
        "convince", "want", "need", "require", "permit", "instruct", "train",
        "enable", "challenge", "dare", "inspire", "pressure", "push", "get",
    ];
    const IRREGULAR: &[&str] = &["told", "taught", "got", "gotten", "bade"];
    let w = word.to_lowercase();
    IRREGULAR.contains(&w.as_str())
        || STEMS.iter().any(|stem| {
            w.strip_prefix(stem).is_some_and(|rest| {
                matches!(rest, "" | "s" | "es" | "ed" | "d" | "ing" | "ged" | "ging")
            })
        })
}
