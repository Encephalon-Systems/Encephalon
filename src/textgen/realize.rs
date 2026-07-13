// src/textgen/realize.rs - Turn a POS skeleton into a concrete sentence.
//
// Content slots (nouns, verbs, adjectives, adverbs) are filled with random words
// drawn from the lexicon, so generated sentences are lexically novel. Function
// slots (determiners, be-forms, prepositions, numbers, ...) are filled from small
// closed sets, chosen number- and context-aware where agreement matters, to keep
// the candidate plausible before the Validator makes the final call.

use rand::seq::SliceRandom;
use rand::Rng;

use lexicon_grammaticae::lexicon::animacy::{lookup as animacy_lookup, Animacy};
use lexicon_grammaticae::lexicon::semantics::{get_semantic_field, SemanticField};
use lexicon_grammaticae::{Lexicon, WordType};

/// Probability that a clause subject is drawn from the animate pool rather than
/// the general one. An animate subject can plausibly perform almost any verb, so
/// biasing here makes the *majority* of candidates coherent by construction
/// (instead of leaning entirely on the post-hoc sense filter). Kept below 1.0 so
/// the natural "the river flows" / "the engine runs" inanimate clauses still
/// appear; the sense filter rejects the rare inanimate+sentience-verb misfire.
const ANIMATE_SUBJECT_PROB: f64 = 0.9;

/// What kind of object NP (if any) follows a verb slot in the skeleton.
#[derive(Clone, Copy, PartialEq)]
enum ObjKind {
    None,
    Thing,
    Person,
}

/// One verb form's pools, split by the kind of object that follows the slot.
struct VerbPool {
    with_obj: Vec<String>,
    no_obj: Vec<String>,
    person_obj: Vec<String>,
}

impl VerbPool {
    /// The pool for a slot, by object lookahead.
    fn for_slot(&self, obj: ObjKind) -> &[String] {
        match obj {
            ObjKind::None => &self.no_obj,
            ObjKind::Thing => &self.with_obj,
            ObjKind::Person => &self.person_obj,
        }
    }
}

/// Precomputed content-word pools, drawn once from the lexicon.
pub struct Realizer {
    noun_sg: Vec<String>,
    noun_pl: Vec<String>,
    /// Subsets of the noun pools restricted to animate (sentient) nouns, used to
    /// fill subject slots so the subject can plausibly act. Empty-safe: when a
    /// pool is empty the realizer falls back to the general noun pool.
    animate_sg: Vec<String>,
    animate_pl: Vec<String>,
    adj: Vec<String>,
    adv: Vec<String>,
    verb_sg: VerbPool,
    verb_pl: VerbPool,
    verb_base: VerbPool,
    verb_past: VerbPool,
    verb_ing: VerbPool,
}

/// Whether a noun denotes a sentient/animate entity, per the per-noun animacy
/// registry first and the semantic-field map as a fallback — the same two
/// signals the coherence checker trusts.
fn is_animate_noun(word: &str) -> bool {
    match animacy_lookup(word) {
        Some(Animacy::Animate) => true,
        Some(Animacy::Inanimate) => false,
        None => matches!(
            get_semantic_field(word),
            SemanticField::Human | SemanticField::Animal | SemanticField::Family
        ),
    }
}

/// Keep only clean single-token lowercase words, capped for variety/perf.
fn clean(mut words: Vec<String>, cap: usize) -> Vec<String> {
    words.retain(|w| {
        let n = w.chars().count();
        (2..=13).contains(&n) && w.chars().all(|c| c.is_ascii_lowercase())
    });
    words.truncate(cap);
    words
}

/// Lemma candidates for an inflected surface form ("walks" → walk, "hoping" →
/// hope, "carried" → carry), so inflected pool words can be matched against the
/// base-form-keyed curated vocabulary. Includes the word itself.
fn lemma_candidates(w: &str) -> Vec<String> {
    let mut out = vec![w.to_string()];
    for (suf, reps) in [
        ("ies", &["y"][..]),
        ("ied", &["y"][..]),
        ("es", &[""][..]),
        ("ing", &["", "e"][..]),
        ("ed", &["", "e"][..]),
        ("s", &[""][..]),
    ] {
        if let Some(stem) = w.strip_suffix(suf) {
            for r in reps {
                out.push(format!("{stem}{r}"));
            }
            // Undouble a geminated stem: hopping -> hopp -> hop.
            let b = stem.as_bytes();
            if b.len() >= 2 && b[b.len() - 1] == b[b.len() - 2] && !b"aeiou".contains(&b[b.len() - 1]) {
                out.push(stem[..stem.len() - 1].to_string());
            }
        }
    }
    out
}

/// Everyday verbs comfortable with a THING as direct object ("clean the
/// journal", "find the basket"). Used for verb slots that an object NP
/// follows. Person-object verbs (meet/ask/tell/visit) are left out — the
/// object pool is general nouns, and "meet the basket" reads broken.
const OBJECT_VERBS: &[&str] = &[
    "eat", "drink", "read", "write", "make", "buy", "drive", "clean", "wash",
    "open", "close", "take", "hold", "find", "keep", "see", "watch", "like",
    "love", "learn", "want", "need", "remember", "carry", "bring", "move",
    "change", "start", "stop", "play", "sing", "paint", "cook", "follow",
];

/// Everyday verbs that stand happily WITHOUT an object ("the sculptor
/// followed", "they waited"). Used for verb slots with no object NP after
/// them, so obligatorily-transitive verbs are never stranded ("the defendants
/// may like." was the failure mode). Ambitransitives appear in both lists.
const NO_OBJECT_VERBS: &[&str] = &[
    "sleep", "laugh", "smile", "cry", "wait", "sit", "stand", "listen", "run",
    "walk", "work", "dance", "travel", "swim", "jump", "climb", "talk",
    "speak", "live", "stay", "grow", "eat", "drink", "read", "write", "sing",
    "play", "watch", "learn", "move", "change", "start", "stop", "follow",
    "answer", "help", "cook", "paint", "fall", "rise", "shine",
];

/// Verbs an INANIMATE subject can perform without reading anomalous. The
/// sense checker deliberately has no opinion on agentive-but-idiomatic verbs
/// ("the engine drives"), so "old snow cooked her soup" sailed through — the
/// realizer must respect animacy at composition time instead.
const INANIMATE_SUBJECT_VERBS: &[&str] = &[
    "move", "stop", "start", "change", "grow", "stay", "work", "wait",
    "open", "close", "stand", "fall", "rise", "shine",
];

/// The subset an inanimate subject can do TO something — forces, not
/// substances ("the storm stopped the game" works; "coffee is closing my
/// door" doesn't, so open/close and the statives drop out here).
const INANIMATE_OBJECT_VERBS: &[&str] = &["move", "stop", "start", "change"];

/// Verbs a non-human ANIMAL subject performs naturally — no crafts or
/// letters ("my cobras painted", "the badger writes a poem" read broken;
/// humans keep the full pool).
const ANIMAL_VERBS: &[&str] = &[
    "eat", "drink", "sleep", "run", "walk", "swim", "jump", "climb", "play",
    "wait", "sit", "stand", "watch", "see", "follow", "move", "grow", "live",
    "stay", "travel",
];

/// Everyday verbs whose object may be a PERSON ("loved a therapist",
/// "followed me"). Used when the object slot is a pronoun — a thing-verb
/// there composes nonsense ("our lyricists are cooking me").
const PERSON_OBJECT_VERBS: &[&str] = &[
    "see", "watch", "like", "love", "help", "follow", "find", "need", "want",
    "know", "remember", "teach",
];

/// Per-verb plausible direct objects (lemma-keyed). When the noun heading an
/// object NP is governed by one of these verbs, it is drawn from the verb's
/// own list — "reads a letter", never "reads a wardrobe" — which makes
/// objects plausible by construction instead of merely legal.
const OBJECT_OF: &[(&[&str], &[&str])] = &[
    (&["eat"], &["apple", "cake", "bread", "rice", "soup", "dinner", "sandwich"]),
    (&["drink"], &["water", "tea", "coffee", "milk", "juice"]),
    (&["read"], &["book", "letter", "story", "poem", "sign", "note"]),
    (&["write"], &["letter", "story", "poem", "note", "book", "song"]),
    (&["buy"], &["car", "house", "book", "gift", "phone", "ticket"]),
    (&["drive"], &["car", "truck", "bus", "van"]),
    (&["clean", "wash"], &["room", "window", "table", "floor", "car", "dish", "cup"]),
    (&["open", "close"], &["door", "window", "box", "book", "gate"]),
    (&["take", "hold", "carry", "bring"], &["book", "chair", "bag", "box", "cup", "gift", "basket"]),
    (&["find", "keep"], &["key", "book", "answer", "letter", "coin", "map"]),
    (&["see", "watch"], &["bird", "game", "movie", "show", "sunset", "garden"]),
    (&["like", "love", "want", "need", "remember"], &["song", "story", "garden", "house", "book", "gift"]),
    (&["learn", "teach"], &["language", "song", "lesson", "word", "story"]),
    (&["make", "cook"], &["dinner", "cake", "soup", "meal", "bread", "sandwich"]),
    (&["move", "change"], &["chair", "table", "box", "plan", "picture"]),
    (&["start", "stop"], &["car", "game", "engine", "story", "song"]),
    (&["play", "sing"], &["song", "game", "tune"]),
    (&["paint"], &["wall", "picture", "door", "fence", "house"]),
    (&["follow"], &["road", "path", "river", "map", "sign"]),
];

/// Mass nouns from the object lists — excluded when a PLURAL object slot must
/// be filled ("the milks" is not a win).
const MASS_NOUNS: &[&str] = &[
    "water", "tea", "coffee", "milk", "juice", "rice", "soup", "bread", "dinner",
];

/// Place-like nouns for prepositional obliques ("in the garden", not "under a
/// quiet lasagna").
const PLACE_NOUNS: &[&str] = &[
    "house", "room", "garden", "city", "school", "road", "park", "kitchen",
    "market", "office", "village", "farm", "beach", "library", "station",
    "forest", "field", "bridge", "corner", "window",
];

/// Preposition-compatible place subsets: "under the bridge" reads right where
/// "under a park" doesn't. Prepositions not listed take any PLACE noun.
const UNDER_PLACES: &[&str] = &["table", "bridge", "tree", "window", "roof"];
const IN_PLACES: &[&str] = &[
    "house", "room", "garden", "city", "kitchen", "office", "village",
    "library", "park", "market", "forest", "field",
];
const ON_PLACES: &[&str] = &["table", "road", "bridge", "wall", "beach", "corner", "farm"];
const AT_PLACES: &[&str] = &[
    "school", "market", "station", "beach", "office", "corner", "library", "park",
];

/// Physical/descriptive adjectives safe for places and inanimate subjects —
/// no emotions ("happy rain", "sad bridge") or character traits ("brave
/// closet").
const PHYSICAL_ADJS: &[&str] = &[
    "big", "small", "old", "new", "warm", "cold", "bright", "dark", "quiet",
    "clean", "dirty", "empty", "full", "little", "great", "long", "nice",
    "beautiful", "fresh", "soft", "heavy", "light",
];

/// Role/abstract nouns for predicate position after a be-form ("was a
/// problem", not "was a pew").
const PREDICATE_NOUNS: &[&str] = &[
    "problem", "question", "answer", "story", "dream", "reason", "teacher",
    "friend", "doctor", "artist", "gift", "surprise",
];

/// The curated object list for a governing verb's surface form, if any.
fn curated_objects(verb_word: &str) -> Option<&'static [&'static str]> {
    let lemmas = lemma_candidates(verb_word);
    for (verbs, objs) in OBJECT_OF {
        if lemmas.iter().any(|l| verbs.contains(&l.as_str())) {
            return Some(objs);
        }
    }
    None
}

/// Naive plural for the curated (count-safe) nouns above.
fn pluralize(w: &str) -> String {
    if w.ends_with('s') || w.ends_with("sh") || w.ends_with("ch") || w.ends_with('x') {
        format!("{w}es")
    } else if let Some(stem) = w.strip_suffix('y') {
        if stem.ends_with(|c: char| "aeiou".contains(c)) {
            format!("{w}s")
        } else {
            format!("{stem}ies")
        }
    } else {
        format!("{w}s")
    }
}

/// Mass nouns that read naturally as a BARE singular subject with a singular
/// verb ("water flows", "music was playing").
const MASS_SUBJECTS: &[&str] = &["water", "music", "rain", "snow", "bread", "tea", "coffee"];

/// Bare locatives — the only singular nouns idiomatic after a preposition
/// without a determiner ("at home", "in school").
const BARE_LOCATIVES: &[&str] = &["home", "school", "work"];

/// Whether the NP whose head sits at `i` carries a determiner/quantifier.
/// A bare singular count noun in most slots reads broken ("it paints door"),
/// so determinerless slots get mass nouns or plurals instead.
fn np_has_det(skeleton: &[WordType], i: usize) -> bool {
    use WordType::*;
    let mut j = i;
    while j > 0 && matches!(skeleton[j - 1], Adjective | Adverb) {
        j -= 1;
    }
    j > 0 && matches!(skeleton[j - 1], Determiner | Number | Ordinal | Apostrophe)
}

/// The grammatical role of the noun slot at `i`, decided by what the NP hangs
/// off: a preposition makes it an oblique (index of the preposition kept, so
/// the place noun can be chosen to fit it), a be-form a predicate, any other
/// verb its direct object.
enum NounRole {
    Object(usize),
    Oblique(usize),
    Predicate,
    Other,
}

fn noun_role(skeleton: &[WordType], i: usize) -> NounRole {
    use WordType::*;
    let mut j = i;
    while j > 0 && matches!(skeleton[j - 1], Determiner | Adjective | Number | Ordinal | Adverb) {
        j -= 1;
    }
    if j == 0 {
        return NounRole::Other;
    }
    match skeleton[j - 1] {
        Preposition => NounRole::Oblique(j - 1),
        VerbBe => NounRole::Predicate,
        VerbSg | VerbPl | VerbBase | VerbPast | VerbIng => NounRole::Object(j - 1),
        _ => NounRole::Other,
    }
}

/// What kind of subject governs a verb slot — decides which verb lemmas fit.
#[derive(Clone, Copy, PartialEq)]
enum SubjKind {
    Any,
    Inanimate,
    Animal,
}

/// Whether `word` names a non-human animal, per the semantic-field map
/// (singularized — "flamingos" → flamingo).
fn is_animal_noun(word: &str) -> bool {
    lemma_candidates(word)
        .iter()
        .any(|l| get_semantic_field(l) == SemanticField::Animal)
}

/// The kind of the subject governing the verb slot at `i` — the nearest
/// preceding subject-ish slot, already realized in `out`. Pronouns and
/// proper nouns draw no restriction.
fn subject_kind(skeleton: &[WordType], out: &[String], i: usize) -> SubjKind {
    use WordType::*;
    let Some(j) = (0..i).rev().find(|&j| {
        matches!(
            skeleton[j],
            NounSg | NounPl | ProperNoun | PronounSubj | PronounSg3
        )
    }) else {
        return SubjKind::Any;
    };
    if !matches!(skeleton[j], NounSg | NounPl) {
        SubjKind::Any
    } else if !is_animate_noun(&out[j]) {
        SubjKind::Inanimate
    } else if is_animal_noun(&out[j]) {
        SubjKind::Animal
    } else {
        SubjKind::Any
    }
}

/// Draw a verb from `pool`, restricted to lemmas the subject kind can perform
/// ("the snow fell", never "the snow cooked her soup"; "my cobras waited",
/// never "my cobras painted"; a thing acting ON something must be a force —
/// "the storm stopped the game", never "coffee is closing my door"). Falls
/// back to the full pool when the restriction empties it — the sense checker
/// still has the last word.
fn verb_from<R: Rng>(
    pool: &[String],
    kind: SubjKind,
    has_object: bool,
    fallback: &str,
    rng: &mut R,
) -> String {
    let set: Option<&[&str]> = match kind {
        SubjKind::Any => None,
        SubjKind::Inanimate if has_object => Some(INANIMATE_OBJECT_VERBS),
        SubjKind::Inanimate => Some(INANIMATE_SUBJECT_VERBS),
        SubjKind::Animal => Some(ANIMAL_VERBS),
    };
    if let Some(set) = set {
        let safe: Vec<&String> = pool
            .iter()
            .filter(|w| lemma_candidates(w).iter().any(|l| set.contains(&l.as_str())))
            .collect();
        if let Some(w) = safe.choose(rng) {
            return (*w).clone();
        }
    }
    from(pool, fallback, rng)
}

/// Place nouns compatible with the (already-realized) preposition at `p`.
fn places_for(prep: &str) -> &'static [&'static str] {
    match prep {
        "under" => UNDER_PLACES,
        "in" => IN_PLACES,
        "on" => ON_PLACES,
        "at" => AT_PLACES,
        _ => PLACE_NOUNS,
    }
}

/// Common descriptive adjectives (same reasoning: the raw adjective list holds
/// ~5000 entries like "gustatory" and "inchoate").
const COMMON_ADJS: &[&str] = &[
    "big", "small", "old", "new", "good", "bad", "happy", "sad", "tall",
    "young", "warm", "cold", "bright", "dark", "quiet", "loud", "clean",
    "dirty", "fast", "slow", "strong", "weak", "kind", "brave", "calm",
    "tired", "hungry", "soft", "hard", "heavy", "light", "empty", "full",
    "rich", "poor", "sweet", "fresh", "gentle", "proud", "friendly", "busy",
    "early", "late", "long", "short", "nice", "great", "little", "beautiful",
];

/// Common manner/frequency/time adverbs ("fifthly" need not apply).
const COMMON_ADVERBS: &[&str] = &[
    "quickly", "slowly", "quietly", "carefully", "happily", "suddenly",
    "often", "always", "never", "sometimes", "usually", "really", "certainly",
    "probably", "finally", "already", "still", "together", "again", "soon",
    "gently", "deeply", "clearly", "truly", "loudly", "easily", "well",
];

impl Realizer {
    pub fn from_lexicon(lex: &Lexicon) -> Self {
        // Content pools are curated, because the raw type lists are polluted
        // two ways: ~10k bulk-imported words make raw draws obscure word salad
        // ("our orcas psychoanalyze with that pesticide by a hugh"), and
        // homographs registered under a verb type may RESOLVE as something
        // else in context ("breakfast" → NounSg), which the Validator then
        // merrily accepts in patterns the skeleton never meant. So:
        //   - VERB pools: lexicon inflections whose lemma is a COMMON_VERBS
        //     entry, and which resolve as the pool's type in a probe context;
        //   - NOUN pools: words the semantic-field map can classify (the field
        //     map is derived from the curated thesaurus taxonomy, so this IS
        //     the common-noun subset — and it's what the coherence checker can
        //     actually reason about), never proper-noun homographs ("a hugh");
        //   - ADJ/ADV pools: small hand-picked lists.
        // Surface forms whose suffix-stripped lemma falsely matches a common
        // verb: they derive from a DIFFERENT base ("singed" → singe, not sing;
        // "sited" → site, not sit; "seed" → its own base, not see).
        const FALSE_LEMMAS: &[&str] = &[
            "singed", "singes", "sited", "sites", "seed", "seeds", "seeded", "seeding",
        ];
        let verb_pool = |t: WordType, probe: &[&str]| -> VerbPool {
            let mut v = clean(lex.list_words_by_type(&t), usize::MAX);
            v.retain(|w| !FALSE_LEMMAS.contains(&w.as_str()));
            v.retain(|w| {
                let toks: Vec<String> =
                    probe.iter().map(|c| c.to_string()).chain([w.clone()]).collect();
                lex.resolve_sentence(&toks).last() == Some(&t)
            });
            let of = |set: &[&str]| -> Vec<String> {
                v.iter()
                    .filter(|w| lemma_candidates(w).iter().any(|l| set.contains(&l.as_str())))
                    .cloned()
                    .collect()
            };
            VerbPool {
                with_obj: of(OBJECT_VERBS),
                no_obj: of(NO_OBJECT_VERBS),
                person_obj: of(PERSON_OBJECT_VERBS),
            }
        };
        // A noun keeps its slot only when its semantic field is a THING kind —
        // the field map also classifies verbs (Movement/Communication/...) and
        // gradable words (Quality/Quantity), and bulk-registered homographs
        // ride in on those ("that wander is nice", "by this early").
        let noun_field = |w: &str| -> bool {
            use SemanticField::*;
            lemma_candidates(w).iter().any(|l| {
                matches!(
                    get_semantic_field(l),
                    Animal | Human | Plant | Artifact | Vehicle | Building | Food | Liquid
                        | Clothing | Tool | Text | Family | Body | Nature | Weather
                        | Emotion | Thought | Time | Work | Education | Law | Medicine
                )
            })
        };
        let noun_pool = |t: WordType, probe: &str| -> Vec<String> {
            let mut v = clean(lex.list_words_by_type(&t), usize::MAX);
            v.retain(|w| {
                noun_field(w)
                    && !lex.has_type(w, &WordType::ProperNoun)
                    // Verb/adverb homographs read broken in noun slots even
                    // when the resolver tolerates them ("a dance" is fine but
                    // "that wander" isn't; the loss of a few good homograph
                    // nouns is worth the cleanliness).
                    && !lex.has_type(w, &WordType::VerbBase)
                    && !lex.has_type(w, &WordType::VerbPl)
                    && !lex.has_type(w, &WordType::Adverb)
                    // Over-regularized irregular plurals ("mailmans", "godchilds").
                    && !w.ends_with("mans")
                    && !w.ends_with("childs")
            });
            v.retain(|w| {
                let toks = vec![probe.to_string(), w.clone()];
                lex.resolve_sentence(&toks).last() == Some(&t)
            });
            v.truncate(3000);
            v
        };
        let list = |words: &[&str]| -> Vec<String> {
            words.iter().map(|w| w.to_string()).collect()
        };
        let noun_sg = noun_pool(WordType::NounSg, "the");
        let noun_pl = noun_pool(WordType::NounPl, "the");
        let animate_of = |ns: &[String]| -> Vec<String> {
            ns.iter().filter(|w| is_animate_noun(w)).cloned().collect()
        };
        Realizer {
            animate_sg: animate_of(&noun_sg),
            animate_pl: animate_of(&noun_pl),
            noun_sg,
            noun_pl,
            adj: list(COMMON_ADJS),
            adv: list(COMMON_ADVERBS),
            verb_sg: verb_pool(WordType::VerbSg, &["he"]),
            verb_pl: verb_pool(WordType::VerbPl, &["they"]),
            verb_base: verb_pool(WordType::VerbBase, &["they", "must"]),
            verb_past: verb_pool(WordType::VerbPast, &["they"]),
            verb_ing: verb_pool(WordType::VerbIng, &["they", "are"]),
        }
    }

    /// Realize `skeleton` into a candidate word sequence (the caller validates).
    pub fn realize<R: Rng>(&self, skeleton: &[WordType], rng: &mut R) -> Vec<String> {
        use WordType::*;
        // Subject number, fixed when the first subject tag is realized, so a later
        // be-form agrees ("the dogs ARE", "the dog IS").
        let mut plural: Option<bool> = None;
        let mut out: Vec<String> = Vec::with_capacity(skeleton.len());

        // Decide once whether this clause gets an animate subject, and which noun
        // slot is the subject head — so only that slot draws from the animate pool
        // (objects stay general; an animate object would invent its own nonsense,
        // e.g. "drinks a man").
        let subject_idx = subject_noun_index(skeleton);
        let animate_subject = rng.gen_bool(ANIMATE_SUBJECT_PROB);

        for (i, t) in skeleton.iter().enumerate() {
            let next = skeleton.get(i + 1);
            let word: String = match t {
                Determiner => {
                    // Agree with the head noun's number so "a dogs" never appears.
                    if head_noun_plural(skeleton, i) {
                        pick(&["the", "these", "those", "my", "our", "their"], rng)
                    } else {
                        pick(&["the", "a", "this", "that", "my", "her"], rng)
                    }
                }
                NounSg => {
                    if plural.is_none() { plural = Some(false); }
                    let bare = !np_has_det(skeleton, i);
                    // Mass nouns clash with the indefinite article ("a bread").
                    let after_a = i > 0 && matches!(out[i - 1].as_str(), "a" | "an" | "one");
                    if Some(i) == subject_idx {
                        if bare {
                            // A bare singular count subject reads broken
                            // ("panda is…"); a mass subject doesn't.
                            pick(MASS_SUBJECTS, rng)
                        } else if animate_subject {
                            from_pref(&self.animate_sg, &self.noun_sg, "boy", rng)
                        } else {
                            from(&self.noun_sg, "boy", rng)
                        }
                    } else {
                        // Non-subject nouns fill by role, so the composition is
                        // plausible by construction (see the consts above).
                        match noun_role(skeleton, i) {
                            NounRole::Object(v) => {
                                let objs = curated_objects(&out[v]);
                                let filtered: Vec<&&str> = objs
                                    .map(|o| {
                                        o.iter()
                                            .filter(|w| {
                                                let mass = MASS_NOUNS.contains(w);
                                                if bare { mass } else { !(after_a && mass) }
                                            })
                                            .collect()
                                    })
                                    .unwrap_or_default();
                                match filtered.choose(rng) {
                                    Some(w) => w.to_string(),
                                    // No fitting curated object: a bare slot
                                    // pluralizes a count object ("paints
                                    // doors" — the Validator re-reads the
                                    // realized string, so the slot's nominal
                                    // number needn't survive).
                                    None => match (bare, objs) {
                                        (true, Some(o)) => {
                                            let count: Vec<&&str> = o
                                                .iter()
                                                .filter(|w| !MASS_NOUNS.contains(w))
                                                .collect();
                                            match count.choose(rng) {
                                                Some(w) => pluralize(w),
                                                None => "music".to_string(),
                                            }
                                        }
                                        (true, None) => "music".to_string(),
                                        (false, _) => from(&self.noun_sg, "boy", rng),
                                    },
                                }
                            }
                            // Bare locatives are only idiomatic after at/in
                            // ("at home", but never "under home") — any other
                            // preposition takes a bare plural place instead.
                            // Determined obliques pick a place compatible with
                            // their preposition ("under the bridge", never
                            // "under a park").
                            NounRole::Oblique(p) if bare => {
                                if matches!(out[p].as_str(), "at" | "in") {
                                    pick(BARE_LOCATIVES, rng)
                                } else {
                                    pluralize(&pick(places_for(&out[p]), rng))
                                }
                            }
                            NounRole::Oblique(p) => pick(places_for(&out[p]), rng),
                            NounRole::Predicate if bare => pick(&["trouble", "art", "music"], rng),
                            NounRole::Predicate => pick(PREDICATE_NOUNS, rng),
                            NounRole::Other if bare => pick(MASS_SUBJECTS, rng),
                            NounRole::Other => from(&self.noun_sg, "boy", rng),
                        }
                    }
                }
                ProperNoun => {
                    // A name is a complete singular NP that heads/agrees as 3sg.
                    if plural.is_none() { plural = Some(false); }
                    pick(&["Mary", "John", "Sarah", "David", "Anna", "Peter"], rng)
                }
                NounPl => {
                    if plural.is_none() { plural = Some(true); }
                    if Some(i) == subject_idx {
                        if animate_subject {
                            from_pref(&self.animate_pl, &self.noun_pl, "boys", rng)
                        } else {
                            from(&self.noun_pl, "boys", rng)
                        }
                    } else {
                        // Same role-based fill as NounSg, pluralized; mass
                        // nouns are excluded ("the milks"), and a verb whose
                        // objects are all mass falls back to the general pool.
                        match noun_role(skeleton, i) {
                            NounRole::Object(v) => {
                                let count_nouns: Vec<&&str> = curated_objects(&out[v])
                                    .map(|objs| {
                                        objs.iter().filter(|o| !MASS_NOUNS.contains(o)).collect()
                                    })
                                    .unwrap_or_default();
                                match count_nouns.choose(rng) {
                                    Some(o) => pluralize(o),
                                    None => from(&self.noun_pl, "boys", rng),
                                }
                            }
                            NounRole::Oblique(p) => pluralize(&pick(places_for(&out[p]), rng)),
                            NounRole::Predicate => pluralize(&pick(PREDICATE_NOUNS, rng)),
                            NounRole::Other => from(&self.noun_pl, "boys", rng),
                        }
                    }
                }
                PronounSubj => {
                    if plural.is_none() { plural = Some(true); }
                    "they".to_string()
                }
                PronounSg3 => {
                    if plural.is_none() { plural = Some(false); }
                    pick(&["he", "she", "it"], rng)
                }
                PronounObj => pick(&["them", "him", "her", "us", "me", "it"], rng),
                Adjective => {
                    // Emotion/character adjectives only suit sentient heads;
                    // places and inanimate subjects take physical ones ("the
                    // quiet bridge", never "the sad bridge" / "happy rain").
                    let mut h = i + 1;
                    while h < skeleton.len() && matches!(skeleton[h], Adjective | Number | Ordinal)
                    {
                        h += 1;
                    }
                    let head =
                        (h < skeleton.len() && matches!(skeleton[h], NounSg | NounPl)).then_some(h);
                    let physical = match head {
                        Some(hh) if Some(hh) == subject_idx => !animate_subject,
                        Some(hh) => matches!(
                            noun_role(skeleton, hh),
                            NounRole::Oblique(_) | NounRole::Object(_)
                        ),
                        _ => false,
                    };
                    if physical {
                        pick(PHYSICAL_ADJS, rng)
                    } else {
                        from(&self.adj, "big", rng)
                    }
                }
                Adverb => {
                    let mut w = from(&self.adv, "quickly", rng);
                    // "never" only works directly before a verb ("they never
                    // played") — fronted it demands inversion, post-verbally
                    // it reads archaic ("see us never").
                    if w == "never"
                        && !(i > 0
                            && matches!(
                                next,
                                Some(VerbSg | VerbPl | VerbBase | VerbPast | VerbIng | VerbBe)
                            ))
                    {
                        w = "often".to_string();
                    }
                    w
                }
                // Verb slots choose by object lookahead, so an obligatorily-
                // transitive verb is never stranded ("the defendants may
                // like.") and no-object slots stay natural ("they waited") —
                // and by subject kind, so things and animals only do verbs
                // they plausibly can.
                VerbSg => {
                    let obj = object_follows(skeleton, i);
                    verb_from(
                        self.verb_sg.for_slot(obj),
                        subject_kind(skeleton, &out, i),
                        obj != ObjKind::None,
                        "sees",
                        rng,
                    )
                }
                VerbPl => {
                    let obj = object_follows(skeleton, i);
                    verb_from(
                        self.verb_pl.for_slot(obj),
                        subject_kind(skeleton, &out, i),
                        obj != ObjKind::None,
                        "see",
                        rng,
                    )
                }
                VerbBase => {
                    let obj = object_follows(skeleton, i);
                    verb_from(
                        self.verb_base.for_slot(obj),
                        subject_kind(skeleton, &out, i),
                        obj != ObjKind::None,
                        "see",
                        rng,
                    )
                }
                // A past form directly after a be-form is a PASSIVE participle:
                // its surface subject is the underlying object, so it must be a
                // transitive verb ("is watched", never "is listened") — and the
                // subject is the patient, so no animacy restriction applies.
                VerbPast => {
                    if i > 0 && matches!(skeleton[i - 1], VerbBe) {
                        from(self.verb_past.for_slot(ObjKind::Thing), "walked", rng)
                    } else {
                        let obj = object_follows(skeleton, i);
                        verb_from(
                            self.verb_past.for_slot(obj),
                            subject_kind(skeleton, &out, i),
                            obj != ObjKind::None,
                            "walked",
                            rng,
                        )
                    }
                }
                VerbIng => {
                    let obj = object_follows(skeleton, i);
                    verb_from(
                        self.verb_ing.for_slot(obj),
                        subject_kind(skeleton, &out, i),
                        obj != ObjKind::None,
                        "walking",
                        rng,
                    )
                }
                // After a modal the copula is uninflected: "may be stopping",
                // never "may was stopping".
                VerbBe if i > 0 && matches!(skeleton[i - 1], Auxiliary) => "be".to_string(),
                VerbBe => match plural {
                    Some(true) => pick(&["are", "were"], rng),
                    _ => pick(&["is", "was"], rng),
                },
                Auxiliary => pick(
                    &["will", "can", "would", "should", "may", "must", "could", "might"],
                    rng,
                ),
                Preposition => match next {
                    // "to run" (infinitive); "in running" (gerund); else a plain PP.
                    Some(VerbBase) | Some(VerbPl) => "to".to_string(),
                    Some(VerbIng) => "in".to_string(),
                    _ => {
                        // Don't reuse the sentence's previous preposition
                        // ("on a station on a school" reads mechanical).
                        let prev = out
                            .iter()
                            .rev()
                            .find(|w| {
                                matches!(
                                    w.as_str(),
                                    "in" | "on" | "near" | "with" | "at" | "under" | "by"
                                )
                            })
                            .cloned();
                        let mut w = pick(&["in", "on", "near", "with", "at", "under", "by"], rng);
                        if Some(&w) == prev.as_ref() {
                            w = pick(&["in", "on", "near", "with", "at", "under", "by"], rng);
                        }
                        w
                    }
                },
                Conjunction => pick(&["and", "or", "but"], rng),
                Number => match next {
                    Some(NounSg) => "one".to_string(),
                    _ => pick(&["three", "five", "seven", "ten"], rng),
                },
                Ordinal => pick(&["first", "second", "third", "fourth"], rng),
                QuestionWord => "what".to_string(),
                Interjection => pick(&["no", "yes", "oh", "well"], rng),
                Apostrophe => "'s".to_string(),
                Unknown => "thing".to_string(),
            };
            out.push(word);
        }
        out
    }
}

/// What follows the verb slot at `i`: the next non-adverb tag opening a noun
/// phrase means a direct object — a pronoun object is a PERSON ("me", "her"),
/// anything else a thing. A preposition, conjunction, or end of clause means
/// the verb stands without one.
fn object_follows(skeleton: &[WordType], i: usize) -> ObjKind {
    use WordType::*;
    for t in &skeleton[i + 1..] {
        match t {
            Adverb => continue,
            PronounObj => return ObjKind::Person,
            Determiner | Adjective | NounSg | NounPl | ProperNoun | Number | Ordinal => {
                return ObjKind::Thing
            }
            _ => return ObjKind::None,
        }
    }
    ObjKind::None
}

/// Whether the noun heading the NP that starts at `i` is plural — look past
/// determiners/adjectives/ordinals/numbers to the first noun.
fn head_noun_plural(skeleton: &[WordType], i: usize) -> bool {
    use WordType::*;
    for t in &skeleton[i..] {
        match t {
            NounPl => return true,
            NounSg | PronounSg3 => return false,
            Determiner | Adjective | Ordinal | Number | Apostrophe => continue,
            _ => return false,
        }
    }
    false
}

/// Index of the clause's subject head noun: the first NounSg/NounPl that appears
/// before the first verb — skipping a possessor ("my robin's conclusion": the
/// HEAD noun after the apostrophe is the subject, and it, not the possessor,
/// should get the animacy bias). Returns None when no noun precedes a verb
/// (e.g. a pronoun subject, or a fragment), in which case no slot is
/// animacy-biased.
fn subject_noun_index(skeleton: &[WordType]) -> Option<usize> {
    use WordType::*;
    for (i, t) in skeleton.iter().enumerate() {
        match t {
            NounSg | NounPl if matches!(skeleton.get(i + 1), Some(Apostrophe)) => continue,
            NounSg | NounPl => return Some(i),
            VerbSg | VerbPl | VerbBase | VerbPast | VerbBe => return None,
            _ => {}
        }
    }
    None
}

fn pick<R: Rng>(opts: &[&str], rng: &mut R) -> String {
    opts.choose(rng).unwrap().to_string()
}

fn from<R: Rng>(pool: &[String], fallback: &str, rng: &mut R) -> String {
    pool.choose(rng).cloned().unwrap_or_else(|| fallback.to_string())
}

/// Like `from`, but prefer `primary`; fall back to `secondary` (then a literal)
/// when `primary` is empty — so an empty animate pool degrades to the general one.
fn from_pref<R: Rng>(primary: &[String], secondary: &[String], fallback: &str, rng: &mut R) -> String {
    if !primary.is_empty() {
        from(primary, fallback, rng)
    } else {
        from(secondary, fallback, rng)
    }
}
