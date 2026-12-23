// lexicon/nouns/rules.rs - Noun plural detection and suffix rules with multi-type support

use super::super::{Lexicon, WordType};
use super::animacy;
use std::collections::HashSet;
use once_cell::sync::Lazy;
use std::sync::Mutex;

// Irregular plurals: plural -> singular
const IRREGULAR_PLURALS: &[(&str, &str)] = &[
    ("men",        "man"),
    ("klansmen",   "klansman"),
    ("women",      "woman"),
    ("children",   "child"),
    ("people",     "person"),
    ("teeth",      "tooth"),
    ("feet",       "foot"),
    ("geese",      "goose"),
    ("mice",       "mouse"),
    ("lice",       "louse"),
    ("oxen",       "ox"),
    ("cacti",      "cactus"),
    ("alumni",     "alumnus"),
    ("fungi",      "fungus"),
    ("nuclei",     "nucleus"),
    ("stimuli",    "stimulus"),
    ("data",       "datum"),
    ("criteria",   "criterion"),
    ("phenomena",  "phenomenon"),
    ("analyses",   "analysis"),
    ("bases",      "basis"),
    ("crises",     "crisis"),
    ("diagnoses",  "diagnosis"),
    ("hypotheses", "hypothesis"),
    ("matrices",   "matrix"),
    ("media",      "medium"),
    ("memoranda",  "memorandum"),
    ("bacteria",   "bacterium"),
    // Words where the plural looks like a verb form — noun wins
    ("leaves",     "leaf"),
    ("knives",     "knife"),
    ("lives",      "life"),
    ("wives",      "wife"),
    ("wolves",     "wolf"),
    ("shelves",    "shelf"),
    ("halves",     "half"),
    ("calves",     "calf"),
    ("loaves",     "loaf"),
    ("scarves",    "scarf"),
];

// Singulars whose regular "-s" form is a NON-WORD because the only correct
// plural is a native mutation/suppletive irregular ("child" -> "children", not
// "childs"; "foot" -> "feet", not "foots"). The dynamic plural detector strips
// "-s" and finds the registered singular, so without this guard it would wave
// through "childs"/"womans"/"foots" as valid plurals.
//
// Deliberately EXCLUDES irregulars that ALSO take a regular plural, so their
// valid "-s"/"-es" form still resolves: person->people/persons,
// cactus->cacti/cactuses, fungus->fungi/funguses, nucleus->nucleuses,
// medium->media/mediums, and the -ves/-es nouns whose "-s" form is a real
// alternative or a distinct word (leaf, half, fish, ...).
const NO_S_PLURAL: &[&str] = &[
    "man", "klansman", "woman", "child",
    "tooth", "foot", "goose", "mouse", "louse", "ox",
];

// Common noun-forming suffixes — unknown words with these are likely NounSg
const NOUN_SUFFIXES: &[&str] = &[
    "tion", "sion", "ness", "ment", "ity", "ism", "ist",
    "er", "or", "ar", "eur", "ier",
    "age", "ance", "ence", "hood", "ship", "dom",
    "ology", "graphy", "phy", "ry", "ery", "ary",
    "ure", "ture", "ature", "iture",
    "ing",  // gerunds (running as a noun)
];

// Cache for detected plurals
static PLURAL_CACHE: Lazy<Mutex<HashSet<String>>> = Lazy::new(|| Mutex::new(HashSet::new()));

pub fn load_irregular_plurals(lexicon: &mut Lexicon) {
    for (plural, singular) in IRREGULAR_PLURALS {
        // Singular should already be loaded; just add the plural form
        lexicon.add_word(plural, WordType::NounPl);
        // Ensure singular is present too
        if !lexicon.has_type(singular, &WordType::NounSg) {
            lexicon.add_word(singular, WordType::NounSg);
        }
        // The plural shares the singular's animacy ("men" is animate like "man").
        if let Some(a) = animacy::lookup(singular) {
            animacy::tag(plural, a);
        }
    }
}

/// Nouns that take no regular plural: invariant nouns whose plural equals the
/// singular (sheep, series), pluralia tantum already plural in form (scissors,
/// savings), and uncountable mass/discipline/disease nouns (physics, news).
/// The regular rules would otherwise emit artifacts like "sheeps", "savingses",
/// or "physicses", so these are skipped entirely during plural generation.
const NO_REGULAR_PLURAL: &[&str] = &[
    // (invariant nouns are listed in INVARIANT_NOUNS below)
    // pluralia tantum (already plural in form)
    "scissors", "pants", "trousers", "jeans", "shorts", "pajamas", "pyjamas",
    "leggings", "tights", "overalls", "glasses", "sunglasses", "goggles",
    "binoculars", "pliers", "tongs", "tweezers", "clothes", "goods", "savings",
    "earnings", "thanks", "premises", "surroundings", "belongings", "outskirts",
    "remains", "proceeds", "riches",
    // uncountable mass / discipline / disease nouns
    "news", "physics", "mathematics", "maths", "economics", "politics",
    "statistics", "ethics", "linguistics", "athletics", "gymnastics",
    "genetics", "optics", "acoustics", "robotics", "logistics", "civics",
    "mechanics", "electronics", "aerobics", "measles", "mumps", "rabies",
    "diabetes", "molasses",
    // uncountable abstract nouns (mostly mass -ness/-th states and classic
    // non-count abstractions) — "fitnesses"/"informations" are not words.
    // Count -ness nouns that DO pluralise (kindness, illness, weakness,
    // business, witness, harness) are deliberately excluded.
    "fitness", "wellness", "happiness", "sadness", "loneliness", "awareness",
    "fairness", "boldness", "shyness", "laziness", "tiredness", "eagerness",
    "fondness", "freshness", "vastness", "calmness", "politeness", "rudeness",
    "cleanliness", "togetherness", "friendliness", "selfishness", "stubbornness",
    "smoothness", "brightness", "loudness", "quietness", "softness", "stillness",
    "richness", "goodness", "sweetness", "bitterness", "warmth", "wisdom",
    "courage", "patience", "honesty", "knowledge", "information", "advice",
    "furniture", "luggage", "equipment", "homework", "progress", "research", "fun",
    // Taxonomy categories that are MASS nouns: "a shoe is clothing", never
    // "a clothing" (and "clothings" is not a word).
    "clothing", "jewelry", "jewellery", "footwear", "music",
    "traffic",
];

/// Words ending in -s that are ADVERBS, not plurals of a bulk-list noun.
/// The 100k import lists `afterward` and `sideway` as nouns, so the regular
/// rule generated "afterwards"/"sideways" as their plurals — and that NounPl
/// reading beat the adverb sentence-initially: "Afterwards he went to the
/// kitchen." rejected, 93 of the grade-5 benchmark's 145 rejects. Checked
/// against the other -wards adverbs (backwards, upwards, onwards, …), which
/// were never affected because their stems are not bulk nouns.
///
/// The second batch (2026-12-22) came from listing every adverb with a NounPl
/// reading. "always" (from the archaic `alway`) was a plural noun when the
/// base=past rule ran, so "He always let me win." was rejected; the rest are
/// the same residue: `sometime`, `upstair`, `oversea`, the -ward and -about
/// stems. "whereabouts" is not here: it really is a noun ("his whereabouts
/// are unknown").
const ADVERB_NOT_PLURAL: &[&str] = &[
    "afterwards", "sideways", "always", "sometimes", "upstairs", "downstairs", "overseas",
    "sunwards", "starwards", "spacewards", "thereabouts", "hereabouts",
];

pub fn apply_plural_rules(lexicon: &mut Lexicon) {
    let singulars: Vec<String> = lexicon.list_words_by_type(&WordType::NounSg);
    let mut generated = 0;
    let mut carried = Vec::new();

    // Singulars that already have an irregular plural ("crisis" -> "crises",
    // "man" -> "men", "leaf" -> "leaves"). The regular rule would add a wrong
    // second plural ("crisises", "mans", "leafs"), so skip them.
    let irregular_sg: std::collections::HashSet<&str> =
        IRREGULAR_PLURALS.iter().map(|(_, sg)| *sg).collect();

    for sg in &singulars {
        if takes_no_regular_plural(&sg) || irregular_sg.contains(sg.as_str()) {
            continue;
        }
        let plural = make_plural(sg);
        // "children"/"mice" carry a stray singular reading too, which
        // generated "childrens" and "mices".
        if ADVERB_NOT_PLURAL.contains(&plural.as_str()) || is_invalid_s_plural(&plural) {
            continue;
        }
        if !lexicon.has_type(&plural, &WordType::NounPl) {
            lexicon.add_word(&plural, WordType::NounPl);
            generated += 1;
        }
        // Carry the singular's animacy onto its plural so plural subjects
        // ("the dogs bark", "the rocks fall") get the same reasoning. Tagged
        // AFTER the loop: tagging inside it let a plural that is also listed
        // as a singular ("bagpipes") pass its fresh tag on to "bagpipeses" or
        // not, by HashMap order, so the registry differed from run to run.
        if let Some(a) = animacy::lookup(sg) {
            carried.push((plural, a));
        }
    }
    for (plural, a) in carried {
        animacy::tag(&plural, a);
    }

    println!("   ✓ Generated {} plural noun forms", generated);
}

/// True when `word` is the (invalid) regular "-s" plural of a native suppletive
/// noun — "childs", "mans", "foots", "mouses". Its "-s"-stripped stem has a
/// mutation plural ("children", "men", "feet", "mice"), so `word` is a non-word,
/// not a real plural noun. Used by the resolver to stop homograph rules (e.g.
/// article + "-s" verb form -> plural noun) from manufacturing it.
pub fn is_invalid_s_plural(word: &str) -> bool {
    word.to_lowercase()
        .strip_suffix('s')
        .map_or(false, |stem| NO_S_PLURAL.contains(&stem) || DOUBLE_PLURAL_STEMS.contains(&stem))
}

/// "childrens" -> "children": the plural a doubled plural was made from.
pub fn correct_double_plural(word: &str) -> Option<&'static str> {
    let stem = word.to_lowercase();
    let stem = stem.strip_suffix('s')?;
    DOUBLE_PLURAL_STEMS.iter().find(|s| **s == stem).copied()
}

/// Irregular plurals that take no second "-s": "childrens", "mices" and
/// "teeths" validated, read as regular plurals of a plural. Not "people"
/// ("the peoples of Europe" is English) nor the Latin plurals.
const DOUBLE_PLURAL_STEMS: &[&str] = &[
    "men", "women", "klansmen", "children", "teeth", "feet", "geese", "mice", "lice", "oxen",
];

/// True for invariant / pluralia-tantum / uncountable nouns that have no
/// regular "-s" plural ("species", "means", "crossroads", "series", "sheep",
/// "news"). Several of these carry a plural-form surface ("species", "means")
/// and tag NounPl, yet legitimately take the singular article ("a species", "a
/// means to an end"), so a determiner-number check must exempt them.
/// The singular of an IRREGULAR plural ("children" -> "child", "mice" ->
/// "mouse"), or None when `word` is not one. Exposes the `IRREGULAR_PLURALS`
/// table so callers can recognise a plural that carries no "-s" — the surface
/// test misses every one of them.
pub fn irregular_singular_of(word: &str) -> Option<&'static str> {
    let w = word.to_lowercase();
    IRREGULAR_PLURALS
        .iter()
        .find(|(pl, _)| *pl == w)
        .map(|(_, sg)| *sg)
}

/// The IRREGULAR plural of a singular ("mouse" -> "mice", "woman" ->
/// "women"), from the same table; None for a noun with a regular plural.
/// `plural_form` does not consult the table, so a caller that writes a
/// plural for a reader asks here first.
pub fn irregular_plural_of(word: &str) -> Option<&'static str> {
    let w = word.to_lowercase();
    IRREGULAR_PLURALS.iter().find(|(_, sg)| *sg == w).map(|(pl, _)| *pl)
}

/// True when `word` is an irregular plural form (see [`irregular_singular_of`]).
pub fn is_irregular_plural(word: &str) -> bool {
    irregular_singular_of(word).is_some()
}

/// Invariant nouns: ONE form that is singular or plural by context — a sheep,
/// two sheep. Kept apart from the rest of the no-regular-plural set because
/// only these can be a PLURAL subject in their base form: "Sheep are white"
/// is English, "The news are good" is not.
const INVARIANT_NOUNS: &[&str] = &[
    "sheep", "deer", "fish", "salmon", "trout", "cod", "bison", "moose",
    "swine", "offspring", "series", "species", "aircraft", "spacecraft",
    "hovercraft", "headquarters", "means", "corps", "barracks", "crossroads",
    // Latin plural used as both numbers: "the data are/is inconclusive".
    "data",
];

/// A MASS noun: no plural and no indefinite article — "clothing",
/// "furniture", "advice". The no-plural set minus the invariant nouns (a
/// sheep, two sheep) and the pluralia tantum (scissors), which do count.
pub fn is_mass_noun(word: &str) -> bool {
    let w = word.to_lowercase();
    NO_REGULAR_PLURAL.contains(&w.as_str()) && !w.ends_with('s')
}

pub fn takes_no_regular_plural(word: &str) -> bool {
    let w = word.to_lowercase();
    NO_REGULAR_PLURAL.contains(&w.as_str()) || INVARIANT_NOUNS.contains(&w.as_str())
}

/// The uncountable noun `word` is a non-word plural of ("informations" ->
/// "information"), or None. Only the regular -s/-es surface is recognised, so
/// a real verb form sharing the spelling is the caller's to rule out.
pub fn uncountable_singular_of(word: &str) -> Option<&'static str> {
    let w = word.to_lowercase();
    NO_REGULAR_PLURAL
        .iter()
        .copied()
        .find(|sg| !sg.ends_with('s') && (w == format!("{sg}s") || w == format!("{sg}es")))
}

/// Partitive nouns that agree with what they stand for: "The rest ARE green"
/// (the apples) and "The rest IS history" are both English. Read like the
/// invariant nouns by agreement, but they still pluralise ("rests" in music),
/// so they are NOT in [`INVARIANT_NOUNS`] and `takes_no_regular_plural` never
/// sees them.
const NUMBER_NEUTRAL_PARTITIVES: &[&str] = &["rest", "remainder"];

/// True for a noun whose one form serves both numbers (see [`INVARIANT_NOUNS`]
/// and [`NUMBER_NEUTRAL_PARTITIVES`]).
pub fn is_invariant_noun(word: &str) -> bool {
    let w = word.to_lowercase();
    INVARIANT_NOUNS.contains(&w.as_str()) || NUMBER_NEUTRAL_PARTITIVES.contains(&w.as_str())
}

/// Generate the plural form of a singular noun.
pub fn make_plural(word: &str) -> String {
    let w = word.to_lowercase();

    // Invariant / pluralia-tantum / uncountable nouns have no regular plural.
    if takes_no_regular_plural(&w) {
        return w;
    }

    // -s, -sh, -ch, -x, -z → +es
    if w.ends_with('s') || w.ends_with("sh") || w.ends_with("ch")
        || w.ends_with('x') || w.ends_with('z')
    {
        return format!("{}es", w);
    }

    // consonant + y → -ies
    if w.ends_with('y') && w.len() > 1 {
        let prev = w.chars().rev().nth(1).unwrap_or('a');
        if !"aeiou".contains(prev) {
            return format!("{}ies", &w[..w.len() - 1]);
        }
    }

    // -f / -fe → -ves
    if w.ends_with("fe") {
        return format!("{}ves", &w[..w.len() - 2]);
    }
    if w.ends_with('f') && !w.ends_with("ff") && !w.ends_with("rf") && !w.ends_with("lf") {
        return format!("{}ves", &w[..w.len() - 1]);
    }

    // -o → +es for common words (just default +s; exceptions are in irregulars)
    // default: +s
    format!("{}s", w)
}

/// Detect if a word is a plural noun and return the inferred type.
pub fn detect_noun_form(lexicon: &Lexicon, word: &str) -> Option<WordType> {
    let word_lower = word.to_lowercase();
    
    // Check cache first
    if let Ok(cache) = PLURAL_CACHE.lock() {
        if cache.contains(&word_lower) {
            return Some(WordType::NounPl);
        }
    }
    
    // Already in lexicon — handled upstream
    if lexicon.has_type(&word_lower, &WordType::NounSg) || 
       lexicon.has_type(&word_lower, &WordType::NounPl) {
        return None;
    }

    // Check irregular plurals
    for (plural, singular) in IRREGULAR_PLURALS {
        if word_lower == *plural {
            // Only valid if singular is known
            if lexicon.has_type(singular, &WordType::NounSg) {
                if let Ok(mut cache) = PLURAL_CACHE.lock() {
                    cache.insert(word_lower.clone());
                }
                return Some(WordType::NounPl);
            }
        }
    }

    // Regular plural suffixes. Collect candidate singulars: the morphological
    // strip ("cats" -> "cat", "cities" -> "city") and, when the word ends in
    // "-es", the bare "-s" strip too — because the "-es" rule wrongly eats the
    // final "e" of a singular that already ends in one ("audiences" ->
    // "audienc" but the singular is "audience"; "circumstances" ->
    // "circumstance").
    let mut candidates: Vec<String> = Vec::new();
    if let Some(sg) = strip_plural_suffix(&word_lower) {
        candidates.push(sg);
    }
    if word_lower.ends_with("es") && word_lower.len() > 2 {
        candidates.push(word_lower[..word_lower.len() - 1].to_string());
    }
    for sg in &candidates {
        // An uncountable noun has no -s plural: "informations", "advices" and
        // "furnitures" are not words, and stripping them back to a registered
        // singular made "The informations are wrong." a valid statement.
        if NO_REGULAR_PLURAL.contains(&sg.as_str()) {
            continue;
        }
        // A native mutation plural ("child" -> "children") makes the regular
        // "-s" form a non-word: don't let "childs"/"womans"/"foots" strip back
        // to their registered singular and pass as a plural.
        if NO_S_PLURAL.contains(&sg.as_str()) || DOUBLE_PLURAL_STEMS.contains(&sg.as_str()) {
            continue;
        }
        // The singular is registered ("cats" -> "cat").
        let registered = lexicon.has_type(sg, &WordType::NounSg);
        // …or the singular is itself recognizable as a noun by a noun-forming
        // suffix even though it was never registered ("actions" -> "action"
        // (-tion), "audiences" -> "audience" (-ence), "organizers" ->
        // "organizer" (-er)). Many such singulars are tagged dynamically and so
        // never made it into the registry, leaving their plurals unrecognised.
        let is_verb_base = lexicon.has_type(sg, &WordType::VerbBase)
            || lexicon.has_type(sg, &WordType::VerbPl)
            || lexicon.has_type(sg, &WordType::VerbSg);
        let suffix_noun = sg.len() > 3 && NOUN_SUFFIXES.iter().any(|suf| {
            if !sg.ends_with(suf) || sg.len() <= suf.len() + 1 {
                return false;
            }
            // The agentive / -ing suffixes are shared with verbs ("matter",
            // "offer", "cover", "bring"), whose "-s" form is the 3rd-person
            // singular verb, NOT a plural noun. Only treat them as plural-noun
            // evidence when the candidate singular is not itself a verb
            // ("fighter", "organizer", "prosecutor", "meeting" — yes;
            // "matters", "offers", "brings" — no).
            if matches!(*suf, "er" | "or" | "ar" | "eur" | "ier" | "ing") {
                return !is_verb_base;
            }
            true
        });
        if registered || suffix_noun {
            if let Ok(mut cache) = PLURAL_CACHE.lock() {
                cache.insert(word_lower.clone());
            }
            return Some(WordType::NounPl);
        }
    }

    // Unknown word with a noun-forming suffix → probable NounSg
    for suffix in NOUN_SUFFIXES {
        if word_lower.ends_with(suffix) && word_lower.len() > suffix.len() + 1 {
            return Some(WordType::NounSg);
        }
    }

    None
}

/// Try to strip a plural suffix and return the candidate singular.
fn strip_plural_suffix(word: &str) -> Option<String> {
    // -ies → -y  (cities → city)
    if word.ends_with("ies") && word.len() > 3 {
        return Some(format!("{}y", &word[..word.len() - 3]));
    }
    // -ves → -f or -fe  (leaves → leaf, knives → knife)
    if word.ends_with("ves") && word.len() > 3 {
        let stem = &word[..word.len() - 3];
        // Try -f first
        let with_f = format!("{}f", stem);
        return Some(with_f);
    }
    // -es → strip -es, but only if remainder is a known noun
    if word.ends_with("es") && word.len() > 2 {
        let stripped = word[..word.len() - 2].to_string();
        // Check if stripping just 's' would work
        if stripped.ends_with('s') {
            let just_s = word[..word.len() - 1].to_string();
            return Some(just_s);
        }
        return Some(stripped);
    }
    // -s → strip -s
    if word.ends_with('s') && word.len() > 1 {
        let without_s = word[..word.len() - 1].to_string();
        // Handle special case: "dogs" -> "dog" (not "dog" with trailing s)
        if without_s.ends_with('s') {
            return Some(without_s);
        }
        return Some(without_s);
    }
    None
}

#[cfg(test)]
mod tests {
    #[test]
    fn irregular_plurals_both_ways() {
        assert_eq!(irregular_plural_of("mouse"), Some("mice"));
        assert_eq!(irregular_plural_of("Woman"), Some("women"));
        assert_eq!(irregular_plural_of("goose"), Some("geese"));
        assert_eq!(irregular_plural_of("dog"), None);
        for (pl, sg) in IRREGULAR_PLURALS {
            assert_eq!(irregular_singular_of(pl), Some(*sg));
        }
    }

    use super::*;

    #[test]
    fn invariant_and_uncountable_nouns_are_unchanged() {
        for w in ["sheep", "fish", "series", "scissors", "savings", "news", "physics"] {
            assert_eq!(make_plural(w), w, "{w} should have no regular plural");
        }
    }

    #[test]
    fn regular_plurals_still_work() {
        assert_eq!(make_plural("dog"), "dogs");
        assert_eq!(make_plural("bus"), "buses");
        assert_eq!(make_plural("city"), "cities");
        assert_eq!(make_plural("box"), "boxes");
        assert_eq!(make_plural("knife"), "knives");
    }

    #[test]
    fn no_double_plurals_or_uncountable_artifacts() {
        use crate::lexicon::{Lexicon, WordType};
        let mut lex = Lexicon::new();
        lex.load_all();
        let is_pl = |w: &str| lex.has_type(w, &WordType::NounPl);

        // Irregular-plural singulars must not also get a wrong regular plural,
        // and uncountable abstracts must not pluralise at all.
        for bad in [
            "crisises", "analysises", "mans", "leafs", "knifes", "mouses",
            "fitnesses", "happinesses", "informations",
        ] {
            assert!(!is_pl(bad), "'{bad}' should not be a registered plural");
        }
        // The correct irregular plurals are still present.
        for good in ["crises", "men", "leaves", "knives", "mice"] {
            assert!(is_pl(good), "'{good}' should be a registered plural");
        }
        // Count -ness nouns still pluralise (not over-skipped).
        for good in ["businesses", "illnesses", "kindnesses", "witnesses"] {
            assert!(is_pl(good), "'{good}' should still pluralise");
        }
    }

    #[test]
    fn suppletive_s_plurals_are_not_valid_plurals() {
        use super::{detect_noun_form, is_invalid_s_plural};
        use crate::lexicon::{Lexicon, WordType};
        let mut lex = Lexicon::new();
        lex.load_all();

        // The predicate flags the invalid "-s" plural of a suppletive noun...
        for bad in ["childs", "womans", "foots", "tooths", "mouses", "mans", "gooses", "childrens", "mices", "teeths"] {
            assert!(is_invalid_s_plural(bad), "'{bad}' should be flagged invalid");
        }
        // ...but NOT regular plurals or irregular nouns that also take "-s".
        for ok in ["dogs", "persons", "cats", "cactuses", "buses", "children", "peoples"] {
            assert!(!is_invalid_s_plural(ok), "'{ok}' should NOT be flagged");
        }

        // The dynamic detector no longer strips "childs" -> "child" and calls it
        // a plural. (These words are unregistered, so the detector is their only
        // route to a NounPl tag.)
        for bad in ["childs", "womans", "tooths"] {
            assert_ne!(
                detect_noun_form(&lex, bad), Some(WordType::NounPl),
                "'{bad}' must not be detected as a plural noun"
            );
        }
    }
}
