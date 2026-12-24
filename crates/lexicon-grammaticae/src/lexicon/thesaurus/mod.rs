// src/lexicon/thesaurus/mod.rs - Dictionary + thesaurus layer over the lexicon
//
// The lexicon tags words by part of speech for grammar checking. This module
// turns the same word list into a second resource: a dictionary (definitions)
// and a thesaurus (synonyms / antonyms / related words).
//
// Data comes from three places, consolidated by `lookup`:
//   1. The authored datasets in the sibling files (adjectives/verbs/nouns/adverbs)
//      — definition + synonyms + antonyms per sense. This is the bulk of coverage.
//   2. The per-sense data already attached to multi-definition homographs
//      (`multi_def_speech::get_senses`), merged in so homographs like "run" or
//      "light" carry their thesaurus data too.
//   3. The hand-coded `WordNet` relations and the `semantic_fields` grouping,
//      used to fill gaps and to surface loosely-related words.

mod adjectives;
mod verbs;
mod nouns;
mod adverbs;
mod concrete;
mod bulk;

// Re-exported so `semantics` can derive its noun semantic-field map from the
// thesaurus taxonomy instead of hand-mirroring it (keeps the two in sync).
pub(crate) use nouns::{NounCategory, categorized_nouns};

// Re-exported so the POS noun loader can fill tagging gaps from the dictionary
// rather than a parallel hand-maintained word list.
pub(crate) use nouns::headwords as noun_headwords;

/// Is `gloss` a generated placeholder for `word` (the bulk import's "a
/// thing or concept: a kerfuffle")? Such an entry is not a meaning.
pub fn is_placeholder_gloss(word: &str, gloss: &str) -> bool {
    bulk::is_placeholder(word, gloss)
}

/// Noun headwords authored in `concrete.rs` rather than `nouns/`. The gap
/// filler that makes every thesaurus noun TAGGABLE as a noun read only
/// `nouns::headwords`, so a noun defined here alone — "sphere" — kept just its
/// verb reading and "the red sphere" lost its head.
pub(crate) fn concrete_noun_headwords() -> Vec<&'static str> {
    concrete::entries()
        .into_iter()
        .filter(|(_, sense)| sense.part_of_speech == WordType::NounSg)
        .map(|(word, _)| word)
        .collect()
}
pub(crate) use nouns::definitions as noun_definitions;

/// Adjective headwords authored in `adjectives/` (not the bulk mirror,
/// whose part of speech came FROM the lexicon and so cannot disagree).
pub(crate) fn adjective_headwords() -> Vec<&'static str> {
    adjectives::entries()
        .into_iter()
        .filter(|(_, sense)| sense.part_of_speech == WordType::Adjective)
        .map(|(word, _)| word)
        .collect()
}

use std::collections::HashMap;
use once_cell::sync::Lazy;

use super::WordType;
use super::multi_def_speech::{WordSense, get_senses};
use super::semantics::{WordNet, related_words, get_semantic_field, SemanticField};

/// A consolidated lexical entry: every known sense of a word (each with its part
/// of speech, definition, synonyms and antonyms), plus loosely-related words drawn
/// from the word's semantic field.
#[derive(Debug, Clone)]
pub struct LexicalEntry {
    pub word: String,
    pub senses: Vec<WordSense>,
    pub related: Vec<String>,
    /// Broader categories this word falls under, *immediate* parents only
    /// ("dog" → mammal, animal).
    pub hypernyms: Vec<String>,
    /// The full transitive ancestor chain to the taxonomy root, nearest-first
    /// ("dog" → mammal, animal, vertebrate, organism). A superset of `hypernyms`.
    pub ancestors: Vec<String>,
    /// More specific kinds of this word ("animal" → dog, cat).
    pub hyponyms: Vec<String>,
    /// What this word is a part of ("wheel" → car, bicycle).
    pub part_of: Vec<String>,
    /// The constituent parts of this word ("car" → wheel, engine).
    pub parts: Vec<String>,
}

impl LexicalEntry {
    /// All synonyms across every sense, de-duplicated, original order preserved.
    pub fn synonyms(&self) -> Vec<String> {
        dedup(self.senses.iter().flat_map(|s| s.synonyms.iter().cloned()))
    }

    /// All antonyms across every sense, de-duplicated.
    pub fn antonyms(&self) -> Vec<String> {
        dedup(self.senses.iter().flat_map(|s| s.antonyms.iter().cloned()))
    }

    /// Every available definition paired with the part of speech it belongs to.
    pub fn definitions(&self) -> Vec<(WordType, String)> {
        self.senses
            .iter()
            .filter_map(|s| s.definition.clone().map(|d| (s.part_of_speech.clone(), d)))
            .collect()
    }

    /// True when nothing useful was found (no senses, relations, or related words).
    pub fn is_empty(&self) -> bool {
        self.senses.is_empty()
            && self.related.is_empty()
            && self.hypernyms.is_empty()
            && self.hyponyms.is_empty()
            && self.part_of.is_empty()
            && self.parts.is_empty()
    }
}

// ── Authored dataset ────────────────────────────────────────────────────────

/// Build a sense from string slices. Shared by the data files so each entry reads
/// as `adj("definition", &["syn", ...], &["ant", ...])`.
fn sense(part_of_speech: WordType, definition: &str, synonyms: &[&str], antonyms: &[&str]) -> WordSense {
    WordSense {
        part_of_speech,
        synonyms: synonyms.iter().map(|s| s.to_string()).collect(),
        antonyms: antonyms.iter().map(|s| s.to_string()).collect(),
        definition: Some(definition.to_string()),
    }
}

pub(super) fn adj(def: &str, syn: &[&str], ant: &[&str]) -> WordSense {
    sense(WordType::Adjective, def, syn, ant)
}
pub(super) fn verb(def: &str, syn: &[&str], ant: &[&str]) -> WordSense {
    sense(WordType::VerbBase, def, syn, ant)
}
pub(super) fn noun(def: &str, syn: &[&str], ant: &[&str]) -> WordSense {
    sense(WordType::NounSg, def, syn, ant)
}
pub(super) fn adv(def: &str, syn: &[&str], ant: &[&str]) -> WordSense {
    sense(WordType::Adverb, def, syn, ant)
}

/// Glosses shared with Lexi's sense catalogue.
pub const CAN_ABILITY: &str = "to be able to do something, as in “I can swim”";
pub const CAN_PERMISSION: &str = "to be allowed to do something, as in “You can leave now”";
pub const CAN_POSSIBILITY: &str = "to be possible, as in “Accidents can happen”";
pub const CAN_PRESERVE: &str = "to preserve food in sealed containers";

/// Authored entries, keyed by word. A word may appear under several senses (e.g.
/// a noun and a verb reading) — they are collected into one `Vec`.
static THESAURUS: Lazy<HashMap<&'static str, Vec<WordSense>>> = Lazy::new(|| {
    let mut map: HashMap<&'static str, Vec<WordSense>> = HashMap::new();
    for (word, sense) in adjectives::entries()
        .into_iter()
        .chain(verbs::entries())
        .chain(nouns::entries())
        .chain(adverbs::entries())
        .chain(concrete::entries())
        .chain(bulk::entries())
    {
        // The same sense authored in two files ("bear" in concrete.rs and
        // nouns/animals.rs) was listed twice in every entry: merge it.
        let senses = map.entry(word).or_default();
        if let Some(same) = senses
            .iter_mut()
            .find(|s| s.part_of_speech == sense.part_of_speech && s.definition == sense.definition)
        {
            extend_dedup(&mut same.synonyms, sense.synonyms);
            extend_dedup(&mut same.antonyms, sense.antonyms);
        } else {
            senses.push(sense);
        }
    }
    let can = map.entry("can").or_default();
    can.push(verb(CAN_PRESERVE, &["preserve"], &[]));
    for gloss in [CAN_ABILITY, CAN_PERMISSION, CAN_POSSIBILITY] {
        can.push(sense(WordType::Auxiliary, gloss, &[], &[]));
    }
    map
});

static WORDNET: Lazy<WordNet> = Lazy::new(WordNet::new);

// ── Public lookup ───────────────────────────────────────────────────────────

/// Look a word up across every data source, returning a consolidated entry, or
/// `None` if the word is completely unknown to the thesaurus.
pub fn lookup(word: &str) -> Option<LexicalEntry> {
    let key = word.to_lowercase();

    // 1. Authored data is the primary source.
    let mut senses: Vec<WordSense> = THESAURUS
        .get(key.as_str())
        .cloned()
        .unwrap_or_default();

    // 2. Fold in the senses carried by multi-definition homographs.
    for s in get_senses(&key) {
        merge_sense(&mut senses, s);
    }

    // 3. Fill gaps from the hand-coded WordNet relations. These have no part of
    //    speech, so they top up the first sense, or seed one if we have nothing.
    let wn_syn = WORDNET.get_synonyms(&key);
    let wn_ant = WORDNET.get_antonyms(&key);
    if !wn_syn.is_empty() || !wn_ant.is_empty() {
        if let Some(first) = senses.first_mut() {
            extend_dedup(&mut first.synonyms, wn_syn);
            extend_dedup(&mut first.antonyms, wn_ant);
        } else {
            senses.push(WordSense {
                part_of_speech: WordType::Unknown,
                synonyms: wn_syn,
                antonyms: wn_ant,
                definition: None,
            });
        }
    }

    let related = related_words(&key);

    // 4. Structural relations from WordNet: broader/narrower terms and part-of.
    let hypernyms = WORDNET.get_hypernyms(&key);
    let ancestors = WORDNET.get_all_hypernyms(&key);
    let hyponyms = WORDNET.get_hyponyms(&key);
    let part_of = WORDNET.get_parts_of(&key);
    let parts = WORDNET.get_parts(&key);

    // 5. Gap closure: every word the engine reasons about should be definable.
    //    When no authored or homograph sense carries a definition, synthesize a
    //    gloss from the word's structural relations (hypernym → part-of → field).
    //    Authored definitions always win because they are added first.
    if senses.iter().all(|s| s.definition.is_none()) {
        if let Some((pos, def)) = synthesize_definition(&key, &hypernyms, &part_of) {
            if let Some(s) = senses
                .iter_mut()
                .find(|s| s.part_of_speech == pos && s.definition.is_none())
            {
                s.definition = Some(def);
            } else {
                senses.push(WordSense {
                    part_of_speech: pos,
                    synonyms: Vec::new(),
                    antonyms: Vec::new(),
                    definition: Some(def),
                });
            }
        }
    }

    let entry = LexicalEntry {
        word: key,
        senses,
        related,
        hypernyms,
        ancestors,
        hyponyms,
        part_of,
        parts,
    };
    if entry.is_empty() { None } else { Some(entry) }
}

/// Verb -> the nouns that NAME what the verb is about: its measure (`weigh` is
/// asked about as a weight or mass) or its habitual object (what an animal
/// eats is its diet).
///
/// Deliberately NOT synonyms. A noun cannot stand in for a verb, and `lookup`'s
/// synonym lists are what Lexi reports when asked for a synonym — so putting
/// `diet` there would teach it that "diet" means "eat". The same reasoning
/// keeps hypernyms out of `syn()` in the WordNet tables. This is a separate,
/// one-way edge, for callers that need to rephrase a VERB as the NOUN a
/// property or predicate would be named by.
///
/// Each list is ordered by preference and must name only nouns that answer the
/// question the verb asks. `eat` lists `diet` and not `food`: "how much food"
/// is a quantity, which is a different question from "what does it eat".
const NOUN_FORMS: &[(&str, &[&str])] = &[
    ("eat", &["diet"]),
    ("weigh", &["weight", "mass"]),
];

/// The nouns that name what `verb` is about (see `NOUN_FORMS`), most preferred
/// first. Empty when none are recorded.
pub fn noun_forms(verb: &str) -> Vec<String> {
    let key = verb.to_lowercase();
    NOUN_FORMS
        .iter()
        .find(|(v, _)| *v == key)
        .map(|(_, nouns)| nouns.iter().map(|n| n.to_string()).collect())
        .unwrap_or_default()
}

/// Synonyms for a word, flattened across senses. Empty when unknown.
pub fn synonyms(word: &str) -> Vec<String> {
    lookup(word).map(|e| e.synonyms()).unwrap_or_default()
}

/// Antonyms for a word, flattened across senses. Empty when unknown.
pub fn antonyms(word: &str) -> Vec<String> {
    lookup(word).map(|e| e.antonyms()).unwrap_or_default()
}

/// Definitions for a word, each tagged with its part of speech.
pub fn define(word: &str) -> Vec<(WordType, String)> {
    lookup(word).map(|e| e.definitions()).unwrap_or_default()
}

// ── Synthesized definitions ───────────────────────────────────────────────────

/// Build a fallback gloss for a word that has no authored definition, using its
/// structural relations. Returns the part of speech to file it under and the
/// gloss text, or `None` for a word the engine has no semantic handle on (so the
/// thesaurus stays silent rather than inventing meaning).
///
/// Preference order: a verb field yields an action gloss; otherwise the most
/// specific hypernym ("eagle" → "a kind of bird"), then a part-of relation
/// ("wheel" → "a part of a car"), then the bare semantic field ("zebra" → "an
/// animal").
fn synthesize_definition(
    word: &str,
    hypernyms: &[String],
    part_of: &[String],
) -> Option<(WordType, String)> {
    let field = get_semantic_field(word);

    // Action fields read as verbs; a "kind of"/"part of" gloss would be wrong.
    if let Some(gloss) = verb_field_gloss(&field) {
        return Some((WordType::VerbBase, gloss.to_string()));
    }

    let pos = noun_or_adjective(&field);

    if let Some(h) = hypernyms.first() {
        return Some((pos, format!("a kind of {}", h)));
    }
    if let Some(p) = part_of.first() {
        return Some((WordType::NounSg, format!("a part of {}", with_article(p))));
    }
    field_gloss(&field).map(|g| (pos, g.to_string()))
}

/// Verb gloss for the action-oriented fields; `None` for everything else.
fn verb_field_gloss(field: &SemanticField) -> Option<&'static str> {
    use SemanticField::*;
    match field {
        Movement => Some("to move in a particular way"),
        Communication => Some("to communicate or express something in words"),
        Creation => Some("to make, build, or bring something into being"),
        Destruction => Some("to destroy, break, or damage something"),
        _ => None,
    }
}

/// Whether a field's words are adjectival (emotions) or nominal (the default).
fn noun_or_adjective(field: &SemanticField) -> WordType {
    match field {
        SemanticField::Emotion => WordType::Adjective,
        _ => WordType::NounSg,
    }
}

/// A readable noun-phrase gloss for a semantic field; `None` for `Unknown`.
fn field_gloss(field: &SemanticField) -> Option<&'static str> {
    use SemanticField::*;
    Some(match field {
        Animal => "an animal",
        Human => "a person",
        Plant => "a plant",
        Artifact => "a man-made object",
        Vehicle => "a vehicle used for transport",
        Building => "a building or structure",
        Food => "something eaten as food",
        Liquid => "a drinkable liquid",
        Text => "something written or read",
        Clothing => "an article of clothing",
        Tool => "a tool or implement",
        Emotion => "feeling or showing a particular emotion",
        Thought => "a mental concept or idea",
        Time => "a unit or period of time",
        Space => "a spatial position or extent",
        Quantity => "an amount or quantity",
        Quality => "a quality or property",
        Weather => "a weather condition",
        Nature => "a natural feature of the landscape",
        Body => "a part of the body",
        Family => "a member of a family",
        Work => "something relating to work",
        Education => "something relating to education",
        Law => "something relating to law",
        Medicine => "something relating to medicine",
        Business => "something relating to business or finance",
        Politics => "something relating to politics or government",
        Religion => "something relating to religion",
        Color => "a color",
        Shape => "a shape or geometric form",
        Sound => "a sound",
        Movement | Communication | Creation | Destruction | Unknown => return None,
    })
}

/// Prefix a noun with the appropriate indefinite article.
fn with_article(noun: &str) -> String {
    let first = noun.chars().next().map(|c| c.to_ascii_lowercase());
    let article = match first {
        Some('a' | 'e' | 'i' | 'o' | 'u') => "an",
        _ => "a",
    };
    format!("{} {}", article, noun)
}

// ── Helpers ─────────────────────────────────────────────────────────────────

/// Merge an incoming sense into `senses`: if one with the same part of speech is
/// already present, union its synonyms/antonyms (and fill a missing definition);
/// otherwise append it.
fn merge_sense(senses: &mut Vec<WordSense>, incoming: WordSense) {
    if let Some(existing) = senses
        .iter_mut()
        .find(|s| s.part_of_speech == incoming.part_of_speech)
    {
        extend_dedup(&mut existing.synonyms, incoming.synonyms);
        extend_dedup(&mut existing.antonyms, incoming.antonyms);
        if existing.definition.is_none() {
            existing.definition = incoming.definition;
        }
    } else {
        senses.push(incoming);
    }
}

/// Push every item of `extra` not already in `target` (case-insensitive).
fn extend_dedup(target: &mut Vec<String>, extra: Vec<String>) {
    for item in extra {
        if !target.iter().any(|t| t.eq_ignore_ascii_case(&item)) {
            target.push(item);
        }
    }
}

/// Collect an iterator of strings, dropping case-insensitive duplicates.
fn dedup<I: Iterator<Item = String>>(iter: I) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for item in iter {
        if !out.iter().any(|t| t.eq_ignore_ascii_case(&item)) {
            out.push(item);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn authored_word_has_definition_and_relations() {
        let entry = lookup("happy").expect("happy should be known");
        assert!(!entry.synonyms().is_empty());
        assert!(entry.synonyms().iter().any(|s| s == "joyful"));
        assert!(entry.antonyms().iter().any(|s| s == "sad"));
        assert!(!entry.definitions().is_empty());
    }

    /// A noun form is a separate one-way edge, never a synonym: Lexi answers
    /// "a synonym for eat?" from `synonyms`, and "diet" is not one.
    #[test]
    fn noun_forms_are_not_synonyms() {
        assert_eq!(noun_forms("eat"), vec!["diet"]);
        assert_eq!(noun_forms("Weigh"), vec!["weight", "mass"]);
        assert!(noun_forms("diet").is_empty(), "the edge is one-way");
        assert!(!synonyms("eat").iter().any(|s| s == "diet"));
        assert!(!synonyms("weigh").iter().any(|s| s == "mass"));
    }

    #[test]
    fn lookup_is_case_insensitive() {
        assert!(lookup("Happy").is_some());
        assert!(lookup("HAPPY").is_some());
    }

    #[test]
    fn unknown_word_returns_none() {
        assert!(lookup("zzzqqx").is_none());
    }

    /// "bear" is authored as a noun in two files with the same gloss; the
    /// entry listed that noun sense twice.
    #[test]
    fn a_sense_authored_twice_is_listed_once() {
        let entry = lookup("bear").expect("bear is defined");
        let glosses: Vec<String> = entry.definitions().into_iter().map(|(_, d)| d).collect();
        let mut unique = glosses.clone();
        unique.dedup();
        unique.sort();
        unique.dedup();
        assert_eq!(glosses.len(), unique.len(), "{glosses:?}");
    }

    #[test]
    fn synonyms_are_deduplicated() {
        let syns = synonyms("big");
        let mut seen = syns.clone();
        seen.sort();
        seen.dedup();
        assert_eq!(seen.len(), syns.len(), "synonyms should already be unique");
    }

    #[test]
    fn homograph_senses_are_merged() {
        // "light" is a multi-def homograph; it should still resolve to an entry.
        let entry = lookup("light");
        assert!(entry.is_some());
    }

    #[test]
    fn expanded_concrete_nouns_have_entries() {
        // Newly authored everyday nouns resolve with a definition and relations.
        for word in ["table", "river", "computer", "dog"] {
            let entry = lookup(word).unwrap_or_else(|| panic!("{word} should be known"));
            assert!(!entry.definitions().is_empty(), "{word} should have a definition");
        }
        assert!(synonyms("river").iter().any(|s| s == "stream"));
        assert!(antonyms("mountain").iter().any(|s| s == "valley"));
    }

    #[test]
    fn structural_relations_are_surfaced() {
        // Broader/narrower terms.
        let dog = lookup("dog").expect("dog should be known");
        assert!(dog.hypernyms.iter().any(|h| h == "animal"));
        // The full ancestor chain reaches the root and is a superset of the
        // immediate hypernyms.
        assert!(dog.ancestors.iter().any(|a| a == "organism"));
        assert!(dog.ancestors.len() > dog.hypernyms.len());
        let animal = lookup("animal").expect("animal should be known via hyponyms");
        assert!(animal.hyponyms.iter().any(|h| h == "dog"));

        // Part-of relations, both directions.
        let wheel = lookup("wheel").expect("wheel should be known via meronyms");
        assert!(wheel.part_of.iter().any(|p| p == "car"));
        let car = lookup("car").expect("car should be known");
        assert!(car.parts.iter().any(|p| p == "wheel"));
    }

    #[test]
    fn authored_concrete_definitions_beat_the_fallback() {
        // Words upgraded from a generic field stub to a real gloss in concrete.rs.
        let zebra = define("zebra");
        assert!(zebra.iter().any(|(_, d)| d.contains("stripes")),
            "zebra should have its authored definition, not 'an animal'");
        assert!(define("elbow").iter().any(|(_, d)| d.contains("joint")));
        assert!(synonyms("father").iter().any(|s| s == "dad"));
    }

    #[test]
    fn synthesized_gloss_closes_relation_based_gaps() {
        // A word with only a hypernym (no authored entry) gets a "a kind of ..."
        // gloss. (Previously exercised with "salmon", which has since graduated
        // to an authored food.rs definition — the exemplar must stay a word with
        // no authored entry anywhere in the thesaurus.)
        let caterpillar = define("caterpillar");
        assert!(caterpillar.iter().any(|(_, d)| d == "a kind of insect"),
            "caterpillar should fall back to a hypernym gloss, got {caterpillar:?}");
        // A word with only a part-of relation gets a "a part of ..." gloss.
        let handlebar = define("handlebar");
        assert!(handlebar.iter().any(|(_, d)| d.starts_with("a part of")),
            "handlebar should fall back to a part-of gloss, got {handlebar:?}");
    }
}
