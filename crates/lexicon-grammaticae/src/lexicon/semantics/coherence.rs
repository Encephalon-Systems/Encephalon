// src/lexicon/semantics/coherence.rs - Semantic coherence checking

use super::semantic_fields::{get_semantic_field, are_compatible, SemanticField};
use super::wordnet::WordNet;
use crate::lexicon::WordType;
use once_cell::sync::Lazy;
use std::collections::HashSet;

/// Shared, read-only WordNet taxonomy. Built once; consulted as a *fallback* when
/// the `SemanticField` map and the per-noun animacy registry have no opinion on a
/// word. Its `is_a` closure lets a specific noun the field map never classified
/// (e.g. "wrench", "chimpanzee", "sedan") inherit a verdict from its category
/// ("wrench" → tool → artifact → inanimate).
static WORDNET: Lazy<WordNet> = Lazy::new(WordNet::new);

/// Exclusivity between two taxonomy categories, via `WordNet::disjoint`.
///
/// `wn_is_a` settles "is a wrench an artifact"; deciding that a dog is *not* a
/// chair needs the exclusivity declarations and the ancestor lifting that
/// `disjoint` applies. It is reached through WordNet rather than through
/// `concepts::ConceptGraph` — which offers the same query over a graph that also
/// holds runtime-taught facts — for two reasons: src/main.rs compiles its own
/// module tree and does not include `concepts`, and a sense verdict should not
/// depend on conversation history anyway.
fn taxonomy_excludes(a: &str, b: &str) -> Option<(String, String)> {
    WORDNET.disjoint(a, b)
}

/// `plausible` is `plausibility > 0.5`, so a graded note must never take the
/// score to or below that. Soft signals express doubt, not refusal — every
/// rejection in this file comes from a `violations` entry, and that stays true.
const SOFT_FLOOR: f32 = 0.55;

/// How well `object` fits the categories `allowed` admits, in `0.0..=1.0`, with
/// the anchor concept that justifies it. `None` when the object is outside the
/// taxonomy — unknown is not the same as unlikely, and must not be scored.
///
/// This is the graded counterpart to `taxonomy_allows`, which answers the same
/// question with a yes/no. "The dog ate the bone." and "The dog ate the
/// theorem." both pass the hard check — the first because a bone is edible, the
/// second because the concreteness gate skips abstract objects so metaphor
/// survives — and used to be indistinguishable at 1.00.
fn object_affinity(object: &str, allowed: &[SemanticField]) -> Option<(f32, String)> {
    let mut best: Option<(f32, String)> = None;
    for field in allowed {
        for anchor in field_taxonomy_categories(field) {
            for cand in noun_singular_candidates(object) {
                if let Some((score, _)) = WORDNET.similarity(&cand, anchor) {
                    let score = score as f32;
                    if best.as_ref().is_none_or(|(b, _)| score > *b) {
                        best = Some((score, (*anchor).to_string()));
                    }
                }
            }
        }
    }
    best
}

#[derive(Debug, Clone)]
pub struct CoherenceResult {
    pub plausible: bool,
    pub plausibility: f32,
    pub violations: Vec<String>,
    /// Graded misgivings that are NOT violations: things the engine finds
    /// unlikely but will not refuse. A note lowers `plausibility` and never
    /// flips `plausible`, so nothing here can create a new rejection.
    ///
    /// Kept separate from `violations` on purpose. A violation is a claim the
    /// sentence is wrong; a note is a claim it is odd, and conflating the two
    /// is how a selectional checker starts refusing metaphor.
    pub notes: Vec<String>,
}

pub struct CoherenceChecker;

impl CoherenceChecker {
    pub fn new() -> Self {
        Self
    }
    
    pub fn check(&self, sentence: &str) -> CoherenceResult {
        let words: Vec<&str> = sentence.split_whitespace().collect();
        let mut violations = Vec::new();
        let mut score: f32 = 1.0;
        
        // Check subject-verb compatibility
        if words.len() >= 2 {
            let subject = words[0];
            let verb = words[1];
            
            if !self.subject_verb_compatible(subject, verb) {
                violations.push(format!("Subject '{}' and verb '{}' may be semantically incompatible", subject, verb));
                score -= 0.3;
            }
        }
        
        // Check adjective-noun compatibility
        for i in 0..words.len().saturating_sub(1) {
            let current = words[i];
            let next = words[i + 1];
            
            let field1 = get_semantic_field(current);
            let field2 = get_semantic_field(next);
            
            // Adjective-noun pairs should be compatible
            if self.is_adjective(current) && self.is_noun(next) {
                if !are_compatible(&field1, &field2) {
                    violations.push(format!("Adjective '{}' may not fit with noun '{}'", current, next));
                    score -= 0.2;
                }
            }
        }
        
        let plausibility = if score < 0.0 { 0.0 } else if score > 1.0 { 1.0 } else { score };
        
        CoherenceResult {
            plausible: plausibility > 0.5,
            plausibility,
            violations,
            notes: Vec::new(),
        }
    }
    
    /// Tag-aware coherence check. Unlike `check`, this uses the validator's
    /// resolved POS tags to locate the real subject head noun and main (action)
    /// verb, then applies *conservative* selectional restrictions. Four kinds:
    ///
    /// 1. **Subject animacy** — flagged only when an unambiguously inanimate
    ///    subject is paired with a verb that requires a sentient/animate agent
    ///    (e.g. "the rock sleeps").
    /// 2. **Subject humanity** — a small tier of verbs that take specifically a
    ///    *person* (marry, vote, read, write, ...): an animal or inanimate
    ///    subject is flagged (e.g. "the dog votes").
    /// 3. **Object selection** — flagged only when a verb with a clear object
    ///    requirement (eat → edible, drink → drinkable, ride → rideable,
    ///    marry → a person, cook → food) takes a direct object whose semantic
    ///    field is a known concrete kind outside that requirement (e.g. "the man
    ///    eats a car"). Oblique nouns behind a preposition are never treated as
    ///    the object, and abstract/unknown objects draw no opinion.
    /// 4. **Adjective selection** — flagged when an adjective with a hard
    ///    requirement (delicious → edible, asleep/hungry → alive) describes a
    ///    concrete noun outside it, whether attributive ("a delicious car"),
    ///    predicative after be ("the car is hungry"), or after a linking verb
    ///    ("the car seems hungry").
    ///
    /// A negated predication ("the rock never sleeps", "the man does not eat
    /// cars") is exempt from 1–3: denying an implausible act is coherent.
    ///
    /// Returns None when there is nothing to judge (no subject+action-verb pair
    /// and no restricted adjective applied to a concrete noun) — e.g. questions,
    /// fragments, or a plain copular "X is heavy".
    pub fn check_tagged(&self, words: &[String], tags: &[WordType]) -> Option<CoherenceResult> {
        let mut violations = Vec::new();
        let mut notes: Vec<String> = Vec::new();
        let mut score: f32 = 1.0;
        let mut judged = false;

        for p in find_predications(words, tags) {
            judged = true;
            let subject = words[p.subj].to_lowercase();
            let verb = words[p.verb].to_lowercase();
            let subj_field = get_semantic_field(&subject);

            // "the rock never sleeps" asserts the rock does NOT sleep — that is
            // a coherent (indeed true) claim, so negation waives the checks. In
            // an inverted clause the negator precedes the verb ("there never
            // lived a ghost"), so scan from the clause start instead.
            let neg_span = if p.inverted {
                &words[p.lo..p.verb]
            } else {
                &words[p.subj + 1..p.verb]
            };
            let negated = neg_span
                .iter()
                .any(|w| matches!(w.to_lowercase().as_str(), "not" | "never" | "cannot"));

            // A collective/institutional subject ("the company", "the committee")
            // acts through its human members, so the animacy/humanity selectional
            // checks do not apply to it.
            let institution = is_institution(&subject);
            if !negated && !institution && subject_is_judgeable(&subject) {
                let subj_animacy = resolved_animacy(&subject, &subj_field);
                if (subj_field == SemanticField::Animal
                    || subj_animacy == Animacy::Inanimate
                    || is_nonhuman_animal(&subject))
                    && human_verb_base(&verb).is_some()
                {
                    let base = human_verb_base(&verb).unwrap();
                    violations.push(format!(
                        "'{}' can't '{}' — only a person can",
                        subject, base
                    ));
                    score -= 0.6;
                } else if subj_animacy == Animacy::Inanimate {
                    if let Some(base) = animate_verb_base(&verb) {
                        violations.push(format!("'{}' (inanimate) can't '{}'", subject, base));
                        score -= 0.6;
                    } else if let Some(base) = locomotion_verb_base(&verb) {
                        // Self-propelled gaits need a moving body; an inanimate
                        // subject can't perform them — unless it is an artifact
                        // built to walk (a robot, a puppet).
                        if !is_self_mobile_artifact(&subject) {
                            violations.push(format!("'{}' (inanimate) can't '{}'", subject, base));
                            score -= 0.6;
                        }
                    }
                }
            }
            // In an inverted clause the NP after the verb is the subject, not
            // an object, so object selection has nothing to judge there.
            if !negated && !p.inverted {
                // Recipient (dative) selectional restriction — the argument
                // position between the verb and its direct object. A transfer
                // verb hands something TO someone, so its first NP must be able
                // to receive: "she told the table a story" flags the table.
                //
                // This also decides where the direct object starts: in a
                // ditransitive the theme is the SECOND NP, and judging the first
                // one as the object was a standing false alarm ("she read the
                // child a story" reported that a child isn't readable).
                let mut theme_start = p.verb + 1;
                if let Some((base, double_object)) = dative_verb(&verb) {
                    let recipient = find_double_object(tags, p.verb)
                        .and_then(|(recip_i, theme_i)| {
                            // The theme is the direct object either way — that
                            // redirect is what stops "read the child a story"
                            // from claiming a child isn't readable.
                            theme_start = theme_i;
                            let trusted = match double_object {
                                DoubleObject::Always => true,
                                DoubleObject::WhenThemeIs(fields) => find_objects_from(tags, theme_i)
                                    .first()
                                    .is_some_and(|t| {
                                        fields.contains(&resolved_field(&words[*t].to_lowercase()))
                                    }),
                            };
                            trusted.then_some(recip_i)
                        })
                    // The to-PP frame states the same role unambiguously, and is
                    // the only frame judged for the possessor-risky verbs.
                    .or_else(|| find_pp_object(words, tags, p.verb, "to").map(|(i, _)| i));
                    if let Some(recip_i) = recipient {
                        let recip = words[recip_i].to_lowercase();
                        if bad_recipient(&recip) {
                            violations.push(format!(
                                "can't '{}' something to {} — '{}' isn't a receiver",
                                base,
                                noun_phrase(&recip, &tags[recip_i]),
                                recip
                            ));
                            score -= 0.6;
                        }
                    }
                }

                // Object selectional restriction: e.g. you can eat food but not a
                // car. Every coordinated conjunct must satisfy the requirement, so
                // "eats a cake and a wrench" flags the wrench.
                if let Some((base, sel)) = object_selection(&verb) {
                    for obj_i in find_objects_from(tags, theme_start) {
                        let object = words[obj_i].to_lowercase();
                        let obj_field = resolved_field(&object);
                        // The object passes if either signal vouches for it, and
                        // is judgeable if either calls it concrete. The taxonomy
                        // both rescues sensible objects the field map missed
                        // (eat → "venison" is-a food) and flags bad ones it never
                        // classified (eat → "wrench" is-a artifact).
                        let allowed = sel.allowed.contains(&obj_field)
                            || taxonomy_allows(&object, sel.allowed);
                        let concrete = is_concrete(&obj_field) || taxonomy_concrete(&object);
                        if concrete && !allowed {
                            violations.push(format!(
                                "can't '{}' {} — '{}' isn't {}",
                                base,
                                noun_phrase(&object, &tags[obj_i]),
                                object,
                                sel.label
                            ));
                            // Severity by taxonomic distance: a wrench is a
                            // further thing to eat than leather is. Only ever
                            // deepens a penalty already incurred.
                            let extra = match object_affinity(&object, sel.allowed) {
                                Some((affinity, _)) => 0.2 * (1.0 - affinity),
                                None => 0.2,
                            };
                            score -= 0.6 + extra;
                        } else if is_abstract(&obj_field) {
                            // The object is POSITIVELY abstract, so the hard
                            // check above deliberately said nothing — that gate is what lets
                            // "devour a book" and "eat your words" survive. But
                            // silence made "ate the bone" and "ate the theorem"
                            // the same answer, 1.00 apiece. A note expresses the
                            // misgiving without ever refusing.
                            //
                            // Deliberately NOT extended to objects that PASS the
                            // hard check. Grading those by similarity looked
                            // attractive and measured badly: Wu-Palmer scores are
                            // depth-sensitive, so canonical objects in shallow
                            // parts of the taxonomy ("eat"/meat, "drink"/water)
                            // came out at 0.67 and drew a misgiving they had not
                            // earned. A checker that doubts "the man drank the
                            // water" is worse than one that says nothing.
                            notes.push(format!(
                                "'{}' is abstract; '{}' usually takes something {}",
                                object, base, sel.label
                            ));
                            score = score.min(SOFT_FLOOR);
                        } else if obj_field == SemanticField::Sound
                            && sel.allowed.iter().all(|f| matches!(f,
                                SemanticField::Food | SemanticField::Liquid | SemanticField::Plant
                                | SemanticField::Animal | SemanticField::Body
                                | SemanticField::Clothing | SemanticField::Vehicle))
                        {
                            // "My dog drank the music." A sound is not matter,
                            // so a verb that consumes or handles MATTER finds it
                            // odd — but only those: "compose music" and "write a
                            // song" select Text and are canonical, which is why
                            // the gate is the selection's fields, not the verb.
                            // Not called abstract: it is a sensation, and saying
                            // otherwise would be the "'pill' is abstract" error.
                            notes.push(format!(
                                "'{}' is a sound; '{}' usually takes something {}",
                                object, base, sel.label
                            ));
                            score = score.min(SOFT_FLOOR);
                        }
                    }
                }

                // Oblique (prepositional) selectional restriction: "cut the
                // bread with the cloud", "slept for three cars". Judged like an
                // object — the taxonomy may vouch for a noun the field map never
                // classified — but with the entry's exempt fields waived, since
                // a preposition usually has a rival reading.
                if let Some((base, sel)) = pp_selection(&verb) {
                    if let Some((pp_i, had_number)) = find_pp_object(words, tags, p.verb, sel.prep)
                    {
                        if had_number || !sel.require_number {
                            let pobj = words[pp_i].to_lowercase();
                            let field = resolved_field(&pobj);
                            let allowed = sel.allowed.contains(&field)
                                || taxonomy_allows(&pobj, sel.allowed);
                            let exempt = sel.exempt.contains(&field);
                            let judgeable = is_concrete(&field)
                                || taxonomy_concrete(&pobj)
                                || matches!(field, SemanticField::Weather);
                            if judgeable && !allowed && !exempt {
                                violations.push(format!(
                                    "can't '{}' {} '{}' — '{}' isn't {}",
                                    base, sel.prep, pobj, pobj, sel.label
                                ));
                                score -= 0.6;
                            }
                        }
                    }
                }
            }
        }

        // Adjective selectional restriction — applies independently, including to
        // copular clauses that have no action verb ("the car is delicious").
        if adjective_violations(words, tags, &mut violations, &mut score) {
            judged = true;
        }

        // The passive's by-agent, which the patient exemption would otherwise
        // leave unjudged entirely.
        if passive_agent_violations(words, tags, &mut violations, &mut score) {
            judged = true;
        }

        // Predicate nominals ("the dog is a chair"), which have no action verb
        // and so are invisible to every check above.
        if predicate_nominal_violations(words, tags, &mut violations, &mut score) {
            judged = true;
        }

        if !judged {
            return None;
        }

        let plausibility = score.clamp(0.0, 1.0);
        Some(CoherenceResult {
            plausible: plausibility > 0.5,
            plausibility,
            violations,
            notes,
        })
    }

    pub fn subject_verb_compatible(&self, subject: &str, verb: &str) -> bool {
        let subj_field = get_semantic_field(subject);
        let verb_field = get_semantic_field(verb);
        
        // Animate subjects can perform actions
        match subj_field {
            SemanticField::Animal | SemanticField::Human => {
                matches!(verb_field, 
                    SemanticField::Movement | 
                    SemanticField::Communication | 
                    SemanticField::Creation)
            }
            SemanticField::Vehicle => {
                matches!(verb_field, SemanticField::Movement)
            }
            SemanticField::Building => {
                matches!(verb_field, SemanticField::Unknown) // Buildings don't typically act
            }
            _ => true,
        }
    }
    
    fn is_adjective(&self, word: &str) -> bool {
        let lower = word.to_lowercase();
        matches!(get_semantic_field(&lower),
            SemanticField::Emotion |
            SemanticField::Color |
            SemanticField::Shape |
            SemanticField::Quality |
            SemanticField::Quantity
        )
    }
    
    fn is_noun(&self, word: &str) -> bool {
        let lower = word.to_lowercase();
        matches!(get_semantic_field(&lower),
            SemanticField::Animal |
            SemanticField::Human |
            SemanticField::Vehicle |
            SemanticField::Building |
            SemanticField::Food |
            SemanticField::Artifact
        )
    }
}

#[derive(PartialEq)]
enum Animacy {
    Animate,
    Inanimate,
    Unknown,
}

/// Coarse animacy of a noun's semantic field. Only `Inanimate` drives a
/// violation; `Unknown` (e.g. bare pronouns, words outside the field map) is
/// deliberately treated as "no opinion" so the check never guesses.
fn animacy(field: &SemanticField) -> Animacy {
    use SemanticField::*;
    match field {
        Animal | Human | Family => Animacy::Animate,
        Artifact | Vehicle | Building | Food | Liquid | Clothing | Tool | Plant
        | Body | Nature | Weather | Shape | Color | Sound | Thought | Time | Text => Animacy::Inanimate,
        _ => Animacy::Unknown,
    }
}

/// Resolve a subject noun's animacy, preferring the authoritative per-noun tag
/// attached at lexicon-load time (`lexicon::nouns::animacy`) and falling back to
/// the older `SemanticField`-derived heuristic when the word was never tagged
/// (e.g. it is not a sublexicon noun, or the lexicon was not loaded in this
/// process). The tag both *adds* coverage — an inanimate noun the field map
/// never classified now gets `Inanimate` instead of `Unknown` — and *removes*
/// false positives — a homograph-risky animal (e.g. "seal", "swallow") is
/// reliably `Animate`.
fn resolved_animacy(subject: &str, field: &SemanticField) -> Animacy {
    use crate::lexicon::nouns::animacy::{lookup, Animacy as NounAnimacy};
    let registry = |w: &str| match lookup(w) {
        Some(NounAnimacy::Animate) => Animacy::Animate,
        Some(NounAnimacy::Inanimate) => Animacy::Inanimate,
        None => Animacy::Unknown,
    };
    match registry(subject) {
        Animacy::Unknown => {}
        decided => return decided,
    }
    match animacy(field) {
        Animacy::Unknown => {}
        decided => return decided,
    }
    // A plural surface form may be keyed on its singular in both the registry
    // and the field map ("rocks" → "rock"); try the singularized candidates
    // before falling back to the taxonomy ("no opinion" only as last resort).
    for cand in noun_singular_candidates(subject).into_iter().skip(1) {
        match registry(&cand) {
            Animacy::Unknown => {}
            decided => return decided,
        }
        match animacy(&get_semantic_field(&cand)) {
            Animacy::Unknown => {}
            decided => return decided,
        }
    }
    taxonomy_animacy(subject)
}

/// Whether the checker can already resolve `word`'s animacy from any signal it
/// consults (registry, field map, taxonomy). Used at lexicon-load time to keep
/// weaker heuristics (definition-text tagging) from shadowing a real signal:
/// the registry is consulted first, so a heuristic tag would override the
/// field map ("chair" is a known artifact — a definition mentioning "person"
/// must not make it animate).
pub(crate) fn has_animacy_opinion(word: &str) -> bool {
    resolved_animacy(word, &get_semantic_field(word)) != Animacy::Unknown
}

/// Singular candidates for a noun surface form, so taxonomy lookups (keyed on the
/// singular lemma) still hit on plurals: "wrenches" → wrench, "puppies" → puppy,
/// "cars" → car. Always includes the original word first.
fn noun_singular_candidates(word: &str) -> Vec<String> {
    let w = word.to_lowercase();
    let mut out = vec![w.clone()];
    if let Some(s) = w.strip_suffix("ies") {
        out.push(format!("{}y", s));
    } else if let Some(s) = w.strip_suffix("ves") {
        // -ves plurals reach neither singular by suffix-stripping alone
        // ("knives" → "kniv"/"knive", never "knife"), so the word silently drew
        // no opinion. Both endings occur: knife/wife → -fe, leaf/thief → -f.
        out.push(format!("{}fe", s));
        out.push(format!("{}f", s));
    } else if let Some(s) = w.strip_suffix("es") {
        out.push(s.to_string());
    }
    if let Some(s) = w.strip_suffix("s") {
        out.push(s.to_string());
    }
    out
}

/// True if `word` (or a singularized form) is-a `category` in the taxonomy.
fn wn_is_a(word: &str, category: &str) -> bool {
    noun_singular_candidates(word)
        .iter()
        .any(|w| WORDNET.is_a(w, category))
}

/// Animacy inferred purely from the taxonomy: an animal (humans included, since
/// "human" sits under "animal") is animate; anything rooted in artifact /
/// substance / nature / plant is inanimate; everything else stays Unknown.
fn taxonomy_animacy(word: &str) -> Animacy {
    if wn_is_a(word, "animal") {
        Animacy::Animate
    } else if wn_is_a(word, "artifact")
        || wn_is_a(word, "substance")
        || wn_is_a(word, "nature")
        || wn_is_a(word, "plant")
    {
        Animacy::Inanimate
    } else {
        Animacy::Unknown
    }
}

/// A non-human animal per the taxonomy — the signal the human-only verb tier
/// needs to flag "the chimpanzee votes" even when the field map never tagged
/// "chimpanzee" as Animal.
fn is_nonhuman_animal(word: &str) -> bool {
    wn_is_a(word, "animal") && !wn_is_a(word, "human")
}

/// Collective / institutional agents. Their members are people, so they perform
/// human and cognitive acts ("the company hired workers", "the committee voted",
/// "the government decided") even though the noun itself is grammatically
/// inanimate. They are therefore exempt from the subject-verb animacy/humanity
/// selectional checks (object and adjective checks still apply).
static INSTITUTIONS: Lazy<HashSet<&'static str>> = Lazy::new(|| {
    [
        "company", "corporation", "firm", "business", "enterprise", "startup",
        "government", "administration", "regime", "state", "nation", "country",
        "committee", "council", "board", "panel", "commission", "tribunal",
        "court", "jury", "congress", "senate", "parliament", "legislature",
        "agency", "bureau", "department", "ministry", "authority", "office",
        "organization", "organisation", "association", "society", "union",
        "league", "federation", "alliance", "coalition", "party", "movement",
        "team", "club", "crew", "staff", "faculty", "management",
        "school", "university", "college", "academy", "institute", "institution",
        "church", "congregation", "order", "ministry",
        "family", "household", "community", "public", "press", "media", "police",
        "army", "navy", "military", "force", "troop", "regiment", "battalion",
        "bank", "fund", "trust", "estate", "guild",
    ]
    .into_iter()
    .collect()
});

/// Whether `word` (singular or plural) names a collective/institutional agent.
fn is_institution(word: &str) -> bool {
    let w = word.to_lowercase();
    if INSTITUTIONS.contains(w.as_str()) {
        return true;
    }
    // A regular plural ("companies", "committees", "governments").
    let singular = w
        .strip_suffix("ies")
        .map(|s| format!("{s}y"))
        .or_else(|| w.strip_suffix('s').map(|s| s.to_string()));
    singular.is_some_and(|s| INSTITUTIONS.contains(s.as_str()))
}

/// Whether the taxonomy considers `word` a concrete physical kind — the gate that
/// turns "no opinion" into a judgeable object/noun for selectional checks.
fn taxonomy_concrete(word: &str) -> bool {
    const CONCRETE_ROOTS: &[&str] =
        &["animal", "plant", "artifact", "substance", "nature", "food"];
    CONCRETE_ROOTS.iter().any(|root| wn_is_a(word, root))
}

/// Taxonomy categories that stand in for each selectional `SemanticField`, used
/// to decide via `is_a` whether a word satisfies an `allowed` requirement.
fn field_taxonomy_categories(field: &SemanticField) -> &'static [&'static str] {
    use SemanticField::*;
    match field {
        Food => &["food"],
        Liquid => &["beverage"],
        Plant => &["plant"],
        Animal => &["animal"],
        Human | Family => &["human"],
        Vehicle => &["vehicle"],
        Text => &["document", "publication"],
        Building => &["building", "structure"],
        Tool => &["tool"],
        Clothing => &["clothing", "garment"],
        Artifact => &["artifact"],
        Nature => &["nature"],
        _ => &[],
    }
}

/// True if `word` satisfies any of the `allowed` selectional fields by taxonomy
/// (e.g. "eat" allows Animal, and "chimpanzee" is-a animal).
fn taxonomy_allows(word: &str, allowed: &[SemanticField]) -> bool {
    allowed.iter().any(|f| {
        field_taxonomy_categories(f)
            .iter()
            .any(|cat| wn_is_a(word, cat))
    })
}

/// Locate (subject-index, verb-index): the first subject noun/pronoun and the
/// first *action* verb that follows it. A copular `be` is skipped — "the rock
/// is heavy" ascribes a property and is perfectly coherent — but a progressive
/// ("the trees are hoping") IS judged: a `VerbIng` counts as the action verb
/// when a be-form immediately precedes it (adverbs allowed in between), so the
/// subject really is its agent. A bare mid-sentence gerund ("the plan involves
/// eating") never wins because a finite verb is always found first. A possessor
/// noun (one followed by an apostrophe, as in "the rock's *owner*") is not the
/// subject head — the noun after it is.
/// One subject–verb predication located in the sentence. `inverted` marks an
/// existential clause ("there live the voices") whose subject FOLLOWS the
/// verb. `lo` is the clause start, kept for clause-local scans (negation in
/// an inverted clause sits before the verb).
struct Predication {
    lo: usize,
    subj: usize,
    verb: usize,
    inverted: bool,
}

/// Clause segments, split at conjunctions, so every coordinated and
/// subordinate clause is judged on its own subject–verb pairs — not just the
/// sentence's first ("I slept because the rock was thinking").
pub(crate) fn clause_segments(tags: &[WordType]) -> Vec<(usize, usize)> {
    let mut segs = Vec::new();
    let mut start = 0;
    for (i, t) in tags.iter().enumerate() {
        if *t == WordType::Conjunction {
            if i > start {
                segs.push((start, i));
            }
            start = i + 1;
        }
    }
    if tags.len() > start {
        segs.push((start, tags.len()));
    }
    segs
}

/// A subject candidate is a subject-tagged word that is neither a possessor
/// ("the rock's owner sleeps" — the owner acts) nor an oblique behind a
/// preposition ("the color of the sky changed" — the color changes).
pub(crate) fn subject_candidate(words: &[String], tags: &[WordType], lo: usize, i: usize) -> bool {
    if !matches!(
        tags[i],
        WordType::NounSg | WordType::NounPl | WordType::PronounSubj | WordType::PronounSg3
    ) || matches!(tags.get(i + 1), Some(WordType::Apostrophe))
    {
        return false;
    }
    // Walk left over NP-internal modifiers to the phrase start; a preposition
    // directly before it marks the whole NP as an oblique.
    let mut j = i;
    while j > lo
        && matches!(
            tags[j - 1],
            WordType::Determiner | WordType::Adjective | WordType::Number | WordType::Ordinal
        )
    {
        j -= 1;
    }
    if j > lo && tags[j - 1] == WordType::Preposition {
        // PARTITIVE exception. In "one OF the rocks sleeps" the of-phrase is the
        // HEAD of the subject, not a postmodifier, so the rocks really are what
        // is doing the sleeping. What tells the two apart is what sits before
        // "of": a bare quantifier ("one", "some", "three") leaves the head
        // inside the phrase, whereas a head NOUN takes the subject role itself
        // — "the owner of the rock sleeps" is about the owner, and blaming the
        // rock there is exactly the false positive this guard exists to stop.
        let p = j - 1;
        return words[p].eq_ignore_ascii_case("of")
            && p > lo
            && matches!(tags[p - 1], WordType::Determiner | WordType::Number);
    }
    true
}

/// Whether position `i` holds an action verb worth judging. A gerund counts
/// only as a progressive: a be-form directly before it (skipping adverbs:
/// "the trees are quietly hoping").
pub(crate) fn action_verb_at(tags: &[WordType], lo: usize, i: usize) -> bool {
    match tags[i] {
        WordType::VerbSg | WordType::VerbPl | WordType::VerbBase | WordType::VerbPast => true,
        WordType::VerbIng => {
            let mut j = i;
            while j > lo && matches!(tags[j - 1], WordType::Adverb) {
                j -= 1;
            }
            j > lo && matches!(tags[j - 1], WordType::VerbBe)
        }
        _ => false,
    }
}

/// A past form directly preceded (adverb-skipping) by a be- or get-form is a
/// passive participle: its surface subject is the patient, not the agent, so
/// the agent-oriented selectional checks must not judge it ("the story is
/// told", "the bread got eaten").
pub(crate) fn passive_participle(words: &[String], tags: &[WordType], lo: usize, i: usize) -> bool {
    if tags[i] != WordType::VerbPast {
        return false;
    }
    let mut j = i;
    while j > lo && matches!(tags[j - 1], WordType::Adverb) {
        j -= 1;
    }
    j > lo
        && (tags[j - 1] == WordType::VerbBe
            || matches!(
                words[j - 1].to_lowercase().as_str(),
                "being" | "been" | "get" | "gets" | "got" | "gotten" | "getting"
            ))
}

/// Every judgeable subject–verb predication in the sentence, clause by clause.
///
/// Each action verb pairs with the NEAREST preceding subject candidate in its
/// clause, so an embedded subject claims its own verb ("the story he loves is
/// old" — "he" loves; the story is judged against a later verb, if any). A
/// verb with no preceding subject is paired:
/// - in an existential clause ("there" among the leading adverbs), with the
///   subject that FOLLOWS it ("there live the voices");
/// - in a subjectless continuation clause, with the previous pairing's
///   subject ("the rock shines and sleeps") — but never for a bare past form,
///   which may be a conjunct sharing an earlier auxiliary ("the bread is
///   baked and eaten");
/// - otherwise (imperatives, fragments) not at all.
///
/// Passive participles are excluded outright — their subject is the patient.
fn find_predications(words: &[String], tags: &[WordType]) -> Vec<Predication> {
    let mut out = Vec::new();
    let mut prev_subject: Option<usize> = None;
    for (lo, hi) in clause_segments(tags) {
        // Existential marker: "there" within the clause's leading adverb run.
        let mut lead = lo;
        let mut existential = false;
        while lead < hi && tags[lead] == WordType::Adverb {
            if words[lead].eq_ignore_ascii_case("there") {
                existential = true;
            }
            lead += 1;
        }
        for v in lo..hi {
            if !action_verb_at(tags, lo, v) || passive_participle(words, tags, lo, v) {
                continue;
            }
            let before = (lo..v).rev().find(|&i| subject_candidate(words, tags, lo, i));
            if let Some(s) = before {
                out.push(Predication { lo, subj: s, verb: v, inverted: false });
                prev_subject = Some(s);
            } else if existential {
                if let Some(s) = (v + 1..hi).find(|&i| subject_candidate(words, tags, lo, i)) {
                    out.push(Predication { lo, subj: s, verb: v, inverted: true });
                    prev_subject = Some(s);
                }
            } else if lo > 0 && tags[v] != WordType::VerbPast {
                if let Some(s) = prev_subject {
                    out.push(Predication { lo, subj: s, verb: v, inverted: false });
                }
            }
        }
    }
    out
}

/// Verbs whose subject must be a sentient/animate agent: predicates of
/// perception, cognition, emotion, communication, and bodily life. Movement is
/// deliberately excluded (rivers flow, cars move), keeping the check
/// false-positive-averse.
static ANIMATE_VERBS: Lazy<HashSet<&'static str>> = Lazy::new(|| {
    [
        // perception / cognition (excluded: smell/taste/feel/look — their
        // linking uses take inanimate subjects: "the cake tastes delicious")
        "see", "hear", "watch", "notice", "think",
        "believe", "know", "understand", "realize", "realise", "remember",
        "forget", "learn", "imagine", "wonder", "decide", "guess", "consider",
        "read", "study", "plan", "choose", "ponder", "recall", "doubt",
        "expect", "intend", "assume", "suspect", "dream",
        // emotion / volition
        "love", "hate", "like", "dislike", "enjoy", "want", "wish", "hope",
        "fear", "worry", "prefer", "mind", "desire", "crave", "admire",
        "respect", "trust", "regret", "grieve", "mourn", "celebrate",
        // communication
        "speak", "talk", "say", "tell", "ask", "answer", "reply", "shout",
        "whisper", "sing", "argue", "promise", "complain", "greet", "apologize",
        "apologise", "agree", "disagree", "explain", "boast", "scold",
        // bodily / life
        "sleep", "eat", "drink", "breathe", "wake", "laugh", "cry",
        "smile", "blink", "chew", "swallow", "yawn", "die", "live", "weep",
        "grin", "frown", "nod", "wink", "sneeze", "cough", "snore",
        // intentional acts
        "pray", "worship", "kneel", "meditate",
        // perception / reaction (excluded: sigh/moan/groan/hum — wind sighs,
        // metal groans, machines hum)
        "listen", "stare", "gaze", "giggle", "chuckle", "sob", "blush",
        "flinch", "shrug", "gasp", "panic", "rejoice", "forgive", "thank",
        "congratulate", "envy", "pity",
        // more emotion / volition (no inanimate idiom)
        "adore", "loathe", "detest", "cherish", "resent", "despise", "yearn",
        "sulk", "gloat", "scowl", "grimace",
        // more communication. Excluded: babble (a brook babbles), chatter
        // (teeth chatter), recount (a vote recount).
        "mutter", "mumble", "stutter", "rant", "quip", "retort", "confide",
        // more cognition. Excluded: hallucinate (AI models hallucinate),
        // calculate/reason/infer (machines do these).
        "reminisce", "daydream",
        // more bodily life — acts that need a living body.
        "wince", "squint", "swoon", "faint", "vomit", "puke", "drool",
        "salivate", "perspire",
        // animal vocalizations — a cry only a living animal makes. Each has no
        // concrete-inanimate idiom (unlike bark/growl/purr/hiss/howl, which
        // engines, stomachs, steam and wind take, and so are excluded).
        "moo", "neigh", "whinny", "oink", "bray", "bleat", "quack", "cluck",
        // animal behaviours — bodily acts that need a living creature. Excluded:
        // prowl ("the car prowled"), creep/crawl (traffic), migrate (data/birds
        // both), nest ("nested data"), which have inanimate/abstract idioms.
        "graze", "forage", "hibernate", "slither", "molt", "moult", "scavenge",
    ]
    .into_iter()
    .collect()
});

/// If `verb` (in any common inflection) requires an animate agent, return its
/// canonical base form (for a readable message); otherwise None.
fn animate_verb_base(verb: &str) -> Option<&'static str> {
    verb_lemmas(verb)
        .iter()
        .find_map(|l| ANIMATE_VERBS.get(l.as_str()).copied())
}

/// Verbs whose subject must be specifically a *person* — institutional or
/// literate acts no animal performs. Stricter tier than ANIMATE_VERBS: an
/// animal subject is flagged too ("the dog votes"). Kept small and literal;
/// verbs with common animal/figurative subjects are omitted.
static HUMAN_VERBS: Lazy<HashSet<&'static str>> = Lazy::new(|| {
    [
        "marry", "wed", "divorce", "vote", "elect", "read", "write",
        "apologize", "apologise", "promise", "negotiate", "resign", "testify",
        "sue", "hire", "graduate", "retire", "confess", "vow", "enroll",
        "legislate", "campaign", "donate",
        // speech / instruction acts no animal performs. Excluded: verbs with a
        // machine sense (sew/knit/embroider — machines do these), a science/law
        // *process* sense (mediate/govern — "the enzyme mediates", "gravity
        // governs"), or a figurative inanimate subject ("chaos reigns").
        "preach", "lecture", "tutor", "recite", "proofread", "gossip", "haggle",
        // legal / civic acts — a person (or, via the institution exemption, a
        // body of people), never an animal or object.
        "litigate", "bequeath", "prosecute", "arbitrate", "officiate", "audition",
    ]
    .into_iter()
    .collect()
});

/// If `verb` (in any common inflection) requires a human agent, return its
/// canonical base form; otherwise None.
fn human_verb_base(verb: &str) -> Option<&'static str> {
    verb_lemmas(verb)
        .iter()
        .find_map(|l| HUMAN_VERBS.get(l.as_str()).copied())
}

/// Verbs of *self-propelled, limb-based locomotion* — gaits a body with legs (or
/// a swimmer's limbs) performs under its own power. An inanimate subject is
/// flagged ("the pencil walks", "the spoon gallops"): unlike generic motion
/// (flow / move / roll / slide), these require a moving body, so they are a
/// stronger signal than the movement verbs deliberately left out of
/// `ANIMATE_VERBS`.
///
/// Curated to stay false-positive-averse. Verbs whose inanimate use is idiomatic
/// are EXCLUDED on purpose: run/race/sail/cruise (engines/trains/boats), roll/
/// slide/spin/turn (wheels/balls), crawl/creep/limp (traffic, "the car crept"),
/// climb/jump/leap (aircraft climb, "prices leap"), march ("time marches on"),
/// skip ("the CD skips"), dance ("flames dance"), drift/float/glide (clouds,
/// leaves). What remains has no common vehicle/nature/abstract metaphor for a
/// *concrete inanimate* subject.
static LOCOMOTION_VERBS: Lazy<HashSet<&'static str>> = Lazy::new(|| {
    [
        "walk", "jog", "stroll", "saunter", "amble", "traipse", "trudge",
        "plod", "trek", "hike", "tiptoe", "wade", "swim",
        // animal gaits — no concrete-inanimate idiom
        "gallop", "trot", "canter", "waddle", "scamper", "scurry", "scuttle",
        // human styled gaits
        "prance", "strut", "swagger", "sashay",
    ]
    .into_iter()
    .collect()
});

/// If `verb` (in any common inflection) is a self-propelled locomotion verb,
/// return its canonical base form; otherwise None.
fn locomotion_verb_base(verb: &str) -> Option<&'static str> {
    verb_lemmas(verb)
        .iter()
        .find_map(|l| LOCOMOTION_VERBS.get(l.as_str()).copied())
}

/// Artifacts built to move under their own power on legs, so a locomotion verb is
/// NOT anomalous for them ("the robot walks", "the puppet danced"). They are the
/// one inanimate class exempt from the locomotion check; the animacy/sentience
/// tiers still apply ("the robot sleeps" is still flagged).
static SELF_MOBILE_ARTIFACTS: Lazy<HashSet<&'static str>> = Lazy::new(|| {
    [
        "robot", "android", "automaton", "droid", "cyborg", "golem",
        "doll", "puppet", "marionette", "mannequin",
    ]
    .into_iter()
    .collect()
});

/// Whether `word` (singular or regular plural) names a self-mobile artifact.
fn is_self_mobile_artifact(word: &str) -> bool {
    let w = word.to_lowercase();
    if SELF_MOBILE_ARTIFACTS.contains(w.as_str()) {
        return true;
    }
    w.strip_suffix('s')
        .is_some_and(|s| SELF_MOBILE_ARTIFACTS.contains(s))
}

/// A verb that constrains the semantic kind of its direct object. `allowed`
/// lists the object fields that make sense; `label` describes the requirement
/// for the message (e.g. "edible").
struct ObjSel {
    verbs: &'static [&'static str],
    allowed: &'static [SemanticField],
    label: &'static str,
}

/// Verbs with a clear, hard-to-argue object requirement. Deliberately small and
/// high-precision — each entry is a verb whose unacceptable objects are
/// uncontroversial, so the check stays false-positive-averse. Polysemous verbs
/// ("build", "kill", "drive", "play", "wear") are intentionally omitted because
/// their idiomatic/metaphoric objects would trip false alarms.
static OBJECT_SELECTION: Lazy<Vec<ObjSel>> = Lazy::new(|| {
    use SemanticField::*;
    vec![
        // Ingestion — animals can be prey, so Animal counts as edible; liquids
        // can be consumed too (eat soup / drink water share an ingestible kind).
        ObjSel {
            verbs: &[
                "eat", "devour", "chew", "munch", "swallow", "gobble", "nibble",
                "bite", "gnaw", "chomp",
            ],
            allowed: &[Food, Liquid, Plant, Animal, Body],
            label: "edible",
        },
        // Drinking — strictly a liquid now that liquids are their own field.
        // Digestion — the ingestion family's downstream half. Same admissible
        // objects as "eat"; kept separate only because the label reads better.
        ObjSel {
            verbs: &["digest", "ingest", "swallow"],
            allowed: &[Food, Liquid, Plant, Animal, Body],
            label: "edible",
        },
        // Pouring and spilling. Uncontroversially liquids, and unlike "fill" or
        // "empty" there is no common non-liquid idiom ("pour scorn" takes an
        // abstract object, which the concreteness gate skips anyway and which
        // the graded note is the right answer for).
        ObjSel {
            verbs: &["pour", "spill", "decant"],
            allowed: &[Liquid],
            label: "pourable",
        },
        // Wearing. Deliberately NOT "wear", which is thoroughly polysemous
        // ("wear a smile", "wear thin") — these three are not.
        ObjSel {
            verbs: &["button", "unbutton", "lace"],
            allowed: &[Clothing],
            label: "clothing",
        },
        ObjSel {
            verbs: &["drink", "sip", "gulp", "guzzle", "swig", "slurp"],
            allowed: &[Liquid],
            label: "drinkable",
        },
        // Riding — vehicles and mountable animals.
        ObjSel {
            verbs: &["ride", "mount"],
            allowed: &[Vehicle, Animal],
            label: "rideable",
        },
        // Marrying — you marry a person.
        ObjSel {
            verbs: &["marry", "wed"],
            allowed: &[Human, Family],
            label: "a person",
        },
        // Addressing / interacting with someone — the object must be a sentient
        // being (a person, or an animal for the ones that take pets/livestock).
        // Deliberately tight: every verb here has a clearly anomalous concrete
        // inanimate object ("he bribes a rock", "she persuades the table"), while
        // its figurative objects are abstract ("interrogate the data", "befriend
        // loneliness") and so draw no opinion via the concreteness gate. Verbs
        // that routinely take a concrete inanimate object ("praise the meal",
        // "greet the dawn", "thank the stars") and noun homographs ("console",
        // "comfort") are omitted to stay false-positive-averse.
        ObjSel {
            verbs: &[
                "persuade", "convince", "congratulate", "bribe", "interrogate",
                "befriend", "scold",
                // "help" joins them on the same reasoning, and is the case the
                // generator surfaced ("They helped well bread."). Its common
                // figurative objects are all abstract — help the economy / the
                // cause / the situation — so the concreteness gate keeps them
                // silent, leaving concrete non-sentient patients to flag.
                "help", "pester", "nag", "flatter",
            ],
            allowed: &[Human, Family, Animal],
            label: "someone",
        },
        // Reading / writing — the object must be something textual.
        ObjSel {
            verbs: &["read", "reread", "proofread", "skim"],
            allowed: &[Text],
            label: "readable",
        },
        ObjSel {
            verbs: &["write", "rewrite", "pen", "scribble", "draft", "compose"],
            allowed: &[Text],
            label: "something written",
        },
        // Cooking — the object is food (boiling/steaming also takes liquids/produce).
        ObjSel {
            verbs: &[
                "cook", "bake", "fry", "boil", "steam", "poach", "saute",
                "sauté", "simmer", "braise",
            ],
            allowed: &[Food, Liquid, Plant],
            label: "food",
        },
    ]
});

/// If `verb` (in any common inflection) constrains its object, return
/// (canonical base, restriction); otherwise None.
/// A verb whose *oblique* (prepositional) argument is semantically constrained:
/// you cut something WITH a tool, you sleep FOR a length of time. This is the
/// third argument position the checker judges, after subject and direct object.
struct PpSel {
    verbs: &'static [&'static str],
    /// The preposition that heads the constrained phrase.
    prep: &'static str,
    allowed: &'static [SemanticField],
    /// Fields waived because the preposition has a second, innocent reading
    /// with them (see each entry).
    exempt: &'static [SemanticField],
    /// When true, only judge a *measure* phrase — one containing a numeral
    /// ("for three hours"). Without a numeral, "for" is usually benefactive
    /// ("slept for his country"), which constrains nothing.
    require_number: bool,
    label: &'static str,
}

/// Deliberately tiny and false-positive-averse, in the same spirit as
/// OBJECT_SELECTION. Prepositions are massively polysemous, so each entry pairs
/// ONE preposition with a verb set for which that preposition has exactly one
/// sensible reading, and waives the fields where a rival reading survives.
static PP_SELECTION: Lazy<Vec<PpSel>> = Lazy::new(|| {
    use SemanticField::*;
    vec![
        // Instrument: separating/striking verbs take a physical implement.
        // Human/Family/Animal are exempt because "with" is comitative there
        // ("carved the turkey with his father"), and Clothing/Text/Building are
        // left out of `allowed` on purpose — cutting with a shirt is odd enough
        // to flag, but a cloud or milk is the uncontroversial case.
        PpSel {
            verbs: &[
                "cut", "slice", "chop", "carve", "stab", "sever", "whittle",
                "mince", "shred", "hammer", "pry", "unscrew",
            ],
            prep: "with",
            allowed: &[Tool, Artifact, Body],
            exempt: &[Human, Family, Animal],
            require_number: false,
            label: "a tool",
        },
        // Duration: sleeping lasts an amount of TIME. Restricted to numeral
        // measure phrases so only the durational reading of "for" is judged.
        PpSel {
            verbs: &["sleep", "nap", "doze", "slumber"],
            prep: "for",
            allowed: &[Time],
            exempt: &[],
            require_number: true,
            label: "a length of time",
        },
    ]
});

fn pp_selection(verb: &str) -> Option<(&'static str, &'static PpSel)> {
    for lemma in verb_lemmas(verb) {
        for sel in PP_SELECTION.iter() {
            if let Some(base) = sel.verbs.iter().find(|v| **v == lemma) {
                return Some((base, sel));
            }
        }
    }
    None
}

/// Head noun of the phrase headed by `prep` after `verb_i`, plus whether that
/// phrase contains a numeral. Scans only within the predication: it stops at a
/// verb (a following clause is not this verb's argument) and at a conjunction,
/// so "slept and read for three hours" can't hand the PP to the wrong verb.
/// Returns None when the preposition or its noun head is absent.
fn find_pp_object(
    words: &[String],
    tags: &[WordType],
    verb_i: usize,
    prep: &str,
) -> Option<(usize, bool)> {
    use WordType::*;
    let mut i = verb_i + 1;
    // Locate the preposition itself.
    while i < tags.len() {
        match tags[i] {
            VerbBase | VerbSg | VerbPl | VerbPast | VerbBe | VerbIng | Conjunction => return None,
            Preposition if words[i].to_lowercase() == prep => {
                i += 1;
                break;
            }
            _ => i += 1,
        }
    }
    // Parse the prepositional NP up to its noun head.
    let mut had_number = false;
    while i < tags.len() {
        match tags[i] {
            NounSg | NounPl => return Some((i, had_number)),
            Number | Ordinal => {
                had_number = true;
                i += 1;
            }
            Determiner | Adjective | Adverb | Apostrophe => i += 1,
            _ => return None,
        }
    }
    None
}

/// The semantic field of a noun's surface form. The field map keys on
/// singulars, so a plural must be singularized or it silently draws no opinion
/// ("read seven allspices" went unjudged; "for three hours" — "hours" — reads
/// Unknown while "hour" reads Time).
pub(crate) fn resolved_field(word: &str) -> SemanticField {
    noun_singular_candidates(word)
        .iter()
        .map(|c| get_semantic_field(c))
        .find(|f| *f != SemanticField::Unknown)
        .unwrap_or(SemanticField::Unknown)
}

fn object_selection(verb: &str) -> Option<(&'static str, &'static ObjSel)> {
    for lemma in verb_lemmas(verb) {
        for sel in OBJECT_SELECTION.iter() {
            if let Some(base) = sel.verbs.iter().find(|v| **v == lemma) {
                return Some((base, sel));
            }
        }
    }
    None
}

/// "a" or "an" for a readable message, by the leading sound (approximated by
/// the first letter — good enough for the common nouns this check sees).
fn indefinite_article(word: &str) -> &'static str {
    match word.chars().next().map(|c| c.to_ascii_lowercase()) {
        Some('a' | 'e' | 'i' | 'o' | 'u') => "an",
        _ => "a",
    }
}

/// The noun as it should read inside a violation message. A plural takes no
/// article — the messages used to say "can't 'eat' a 'knives'", which got more
/// visible once plural singularization let more plural objects be judged.
fn noun_phrase(word: &str, tag: &WordType) -> String {
    if matches!(tag, WordType::NounPl) {
        format!("'{}'", word)
    } else {
        format!("{} '{}'", indefinite_article(word), word)
    }
}

/// Concrete, physically-typed fields whose membership is a reliable signal for
/// object selection. Abstract / unknown fields are excluded so they draw no
/// opinion (consistent with the animacy check's treatment of `Unknown`).
/// Is this field POSITIVELY abstract? Distinct from `!is_concrete`, which is
/// merely "not known to be concrete" and so swallows every unclassified word.
///
/// The difference showed up as a false misgiving: "He swallowed the pill." drew
/// the note "'pill' is abstract", because `pill` is in neither the field map nor
/// the taxonomy and the graded branch read that silence as abstractness. A pill
/// is not abstract; it is unclassified, and the honest answer about it is
/// nothing at all.
fn is_abstract(field: &SemanticField) -> bool {
    use SemanticField::*;
    matches!(field, Emotion | Thought | Time | Space | Quantity | Quality)
}

fn is_concrete(field: &SemanticField) -> bool {
    use SemanticField::*;
    matches!(
        field,
        // Family belongs here for the same reason Human does — a mother is as
        // concrete as a man. Without it "drink the wives" drew no opinion while
        // "drink the women" was flagged. The adjective tiers already list Family
        // wherever they list Human, so this only enables genuine flags.
        Animal | Human | Family | Plant | Artifact | Vehicle | Building | Food
            | Liquid | Clothing | Tool | Body | Nature | Text
    )
}


/// The direct-object token positions for a verb, scanning from `start`. Only a
/// bare noun-phrase counts, so an oblique ("eats *at the table*") or a
/// coordinated VP ("eats rice and *sleeps*") is never treated as a direct
/// object; empty when there is no clean direct object at all. `start` is a
/// parameter because a ditransitive's theme begins after the recipient rather
/// than after the verb.
fn find_objects_from(tags: &[WordType], start: usize) -> Vec<usize> {
    use WordType::*;
    let mut objects = Vec::new();
    let mut i = start;
    loop {
        // Scan one object NP: pre-head modifiers up to a noun head.
        let mut head = None;
        while i < tags.len() {
            match tags[i] {
                NounSg | NounPl => {
                    head = Some(i);
                    i += 1;
                    break;
                }
                Determiner | Adjective | Adverb | Number | Ordinal | Apostrophe => i += 1,
                // Anything else ends this noun phrase before a head was found.
                _ => break,
            }
        }
        match head {
            Some(h) => objects.push(h),
            None => break,
        }
        // A coordinating conjunction may introduce another object conjunct; only
        // continue if a fresh NP actually follows (otherwise it's VP coordination
        // or a trailing clause, handled by the loop ending with no head).
        if i < tags.len() && matches!(tags[i], Conjunction) {
            i += 1;
            continue;
        }
        break;
    }
    objects
}

/// Verbs of transfer, whose FIRST post-verbal NP is a *recipient* rather than
/// the thing transferred: "she read the child a story" is not a claim that a
/// child is readable. Two jobs depend on this list — redirecting the direct
/// object check to the second NP (a false-alarm fix) and judging the recipient
/// itself (a new argument position).
///
/// `double_object` is false for verbs whose V-NP-NP frame has a rival
/// *possessor* reading that would false-alarm: "they gave the car a new engine",
/// "give the wall a fresh coat" are ordinary English about inanimate NP1s. Those
/// verbs are still judged in the unambiguous to-PP frame ("gave a book to the
/// rock"), where no possessor reading exists.
struct DativeSel {
    verbs: &'static [&'static str],
    double_object: DoubleObject,
}

/// How much of the `V NP NP` frame this verb's recipient check may trust.
enum DoubleObject {
    /// No rival reading — judge NP1 whatever is transferred.
    Always,
    /// Judge NP1 only when the theme lands in one of these fields. This is what
    /// separates a transfer from a *possessor* dative: what a possessor dative
    /// confers is a part or a property of NP1 ("a new engine", "a fresh coat"),
    /// and a text is never a part of anything, so "gave the rock a book" is
    /// judged while "gave the car a new engine" is not.
    WhenThemeIs(&'static [SemanticField]),
}

static DATIVE_VERBS: Lazy<Vec<DativeSel>> = Lazy::new(|| {
    vec![
        // Communication and handing-over: NP1 is a receiver in every reading.
        // "serve" and "feed" are omitted — both take metonymic or mechanical
        // recipients in ordinary use ("serve the table", "feed the meter a coin").
        DativeSel {
            verbs: &[
                "tell", "send", "hand", "lend", "mail", "email", "teach", "offer",
                "promise", "bequeath", "read", "write", "show", "pass", "throw",
            ],
            double_object: DoubleObject::Always,
        },
        // Possessor-dative risk (see above), so the double-object frame is
        // judged only for a text; the to-PP frame is always judged, since
        // "gave a new engine to the car" has no possessor reading either.
        DativeSel {
            verbs: &["give", "grant", "award"],
            double_object: DoubleObject::WhenThemeIs(&[SemanticField::Text]),
        },
    ]
});

/// If `verb` (in any common inflection) takes a recipient, return its canonical
/// base and how far the double-object frame may be trusted.
fn dative_verb(verb: &str) -> Option<(&'static str, &'static DoubleObject)> {
    for lemma in verb_lemmas(verb) {
        for sel in DATIVE_VERBS.iter() {
            if let Some(base) = sel.verbs.iter().find(|v| **v == lemma) {
                return Some((base, &sel.double_object));
            }
        }
    }
    None
}

/// Detect the double-object frame `V NP1 NP2` after `verb_i`. Returns the head
/// of NP1 (the recipient) and the index NP2 starts at, so the direct-object
/// check can be aimed at the theme instead of the recipient.
///
/// NP2 must start immediately — a preposition, verb, conjunction or apostrophe
/// after NP1 means there is no second object ("tell the man's story" is one NP,
/// "sent the letter to Rome" is a to-dative), and NP2 must actually reach a noun
/// head, or this is a single object followed by something else entirely.
fn find_double_object(tags: &[WordType], verb_i: usize) -> Option<(usize, usize)> {
    use WordType::*;
    let mut i = verb_i + 1;
    let mut np1 = None;
    while i < tags.len() {
        match tags[i] {
            NounSg | NounPl => {
                np1 = Some(i);
                i += 1;
                break;
            }
            Determiner | Adjective | Adverb | Number | Ordinal => i += 1,
            _ => return None,
        }
    }
    let np1 = np1?;
    // A second noun phrase has to begin right here for this to be ditransitive.
    if !matches!(
        tags.get(i)?,
        Determiner | Adjective | Number | Ordinal | NounSg | NounPl
    ) {
        return None;
    }
    // ...and it has to have a head of its own.
    find_objects_from(tags, i).first()?;
    Some((np1, i))
}

/// Fields that may head a recipient. Institutions are handled separately (they
/// act through their members), as is the metonymy waiver below.
const RECIPIENT_ALLOWED: &[SemanticField] = &[
    SemanticField::Human,
    SemanticField::Family,
    SemanticField::Animal,
];

/// Concrete fields waived for recipients because the noun routinely stands in
/// for the organization inside it: "he wrote the school a letter", "sent the
/// paper a correction". Buildings and texts are the two productive metonymies.
const RECIPIENT_EXEMPT: &[SemanticField] = &[SemanticField::Building, SemanticField::Text];

/// Whether `word` is an unacceptable recipient: concretely typed, not a
/// receiver, not an institution, and not one of the metonymy waivers.
fn bad_recipient(word: &str) -> bool {
    if is_institution(word) {
        return false;
    }
    let field = resolved_field(word);
    if RECIPIENT_EXEMPT.contains(&field) {
        return false;
    }
    let allowed = RECIPIENT_ALLOWED.contains(&field) || taxonomy_allows(word, RECIPIENT_ALLOWED);
    let concrete = is_concrete(&field) || taxonomy_concrete(word);
    concrete && !allowed
}

/// Fields waived as SUBJECTS even though they are concrete, because using them
/// as an agent is standard metonymy rather than an error: a text speaks ("the
/// telegram said", "the story tells of..."), and a body part perceives and acts
/// for its owner ("mine eyes have seen", "his hands knew the work").
const SUBJECT_EXEMPT: &[SemanticField] = &[SemanticField::Text, SemanticField::Body];

/// Whether a subject is concrete enough to be judged for animacy at all.
///
/// This gate is what the object and adjective tiers have always had, and its
/// absence here was the tier's biggest source of false positives: the animacy
/// registry answers `Inanimate` for very nearly every noun it has an opinion
/// about, INCLUDING abstract nouns ("glory", "slavery", "intellect"), bare
/// adverbs the predication finder mistook for subjects ("always", "now",
/// "later"), and even people the field map files elsewhere ("mayor" is
/// Politics, "witness" is Law). Judging on that alone produced "'glory'
/// (inanimate) can't 'see'" against ordinary published prose.
///
/// Requiring concreteness costs nothing real: every genuine catch — rock,
/// stool, pencil, table — is concrete by field or by taxonomy.
fn subject_is_judgeable(subject: &str) -> bool {
    let field = resolved_field(subject);
    if SUBJECT_EXEMPT.contains(&field) {
        return false;
    }
    is_concrete(&field) || taxonomy_concrete(subject)
}

/// Diagnostic: how a noun resolves for the subject/object checks. Used by
/// `examples/probe_subject_animacy.rs` to find why a tier fires.
pub fn debug_resolution(word: &str) -> (SemanticField, bool) {
    let f = resolved_field(word);
    let concrete = is_concrete(&f) || taxonomy_concrete(word);
    (f, concrete)
}

/// An adjective that constrains the semantic kind of the noun it describes.
struct AdjSel {
    adjs: &'static [&'static str],
    allowed: &'static [SemanticField],
    /// Concrete fields that nonetheless draw NO opinion for this adjective,
    /// because the pairing is a conventional metaphor rather than an error
    /// ("the angry sea", "a happy face"). Empty for adjectives with no such use.
    exempt: &'static [SemanticField],
    label: &'static str,
}

/// Adjectives with a clear, hard-to-argue requirement on what they can describe.
/// Kept small and high-precision: words whose figurative uses are rare enough
/// that flagging the literal mismatch stays false-positive-averse. (Polysemous
/// ones like "dead"/"alive" — dead battery, the city is alive — are omitted.)
static ADJECTIVE_SELECTION: Lazy<Vec<AdjSel>> = Lazy::new(|| {
    use SemanticField::*;
    vec![
        // Tastes — only edible things can be delicious.
        AdjSel {
            adjs: &[
                "delicious", "tasty", "yummy", "scrumptious", "delectable",
                "edible", "mouthwatering", "appetizing", "flavorful",
            ],
            allowed: &[Food, Liquid, Plant, Animal],
            exempt: &[],
            label: "edible",
        },
        // States of life — only a living creature can be asleep or hungry.
        AdjSel {
            adjs: &["asleep", "awake", "hungry", "thirsty", "drowsy", "sleepy",
                    "exhausted", "weary"],
            allowed: &[Animal, Human, Family],
            exempt: &[],
            label: "alive",
        },
        // Emotions / mental states — only a sentient creature feels them. Nature,
        // weather, body parts and sounds are exempt because emotion words are
        // conventionally applied to them ("an angry sea", "a happy face", "a sad
        // song"). Abstract nouns already draw no opinion (the concreteness gate).
        AdjSel {
            adjs: &[
                "happy", "sad", "angry", "afraid", "scared", "frightened",
                "proud", "jealous", "envious", "ashamed", "embarrassed",
                "nervous", "anxious", "lonely", "miserable", "furious",
                "cheerful", "glad", "upset", "grumpy", "joyful", "heartbroken",
                "delighted", "ecstatic", "content", "depressed", "remorseful",
            ],
            allowed: &[Animal, Human, Family],
            exempt: &[Nature, Weather, Body, Plant, Sound],
            label: "sentient",
        },
        // Gestation — only a living creature bears young. The figurative uses
        // ("a pregnant pause", "pregnant with meaning") all attach to abstract
        // nouns, which the concreteness gate already exempts, so flagging a
        // concrete inanimate ("a pregnant car") stays false-positive-averse.
        AdjSel {
            adjs: &["pregnant", "expectant"],
            allowed: &[Animal, Human, Family],
            exempt: &[],
            label: "able to bear young",
        },
        // Species status — only a kind of organism goes extinct. Nature is
        // exempt for the conventional geological sense ("an extinct volcano"),
        // and abstract nouns ("an extinct tradition", "an extinct language")
        // already draw no opinion; a concrete artifact ("the chair is extinct")
        // is the genuine mismatch left to flag.
        AdjSel {
            adjs: &["extinct"],
            allowed: &[Animal, Plant],
            exempt: &[Nature],
            label: "a species",
        },
        // Ripeness — only produce ripens. The figurative uses ("a ripe old age",
        // "the time is ripe", "ripe for change") all attach to abstract nouns,
        // which the concreteness gate already exempts, so flagging a concrete
        // inanimate ("the chair is ripe", "an overripe phone") stays
        // false-positive-averse.
        AdjSel {
            adjs: &["ripe", "unripe", "overripe"],
            allowed: &[Food, Plant],
            exempt: &[],
            label: "produce",
        },
        // Literacy — only a person reads and writes. "an illiterate scrawl" and
        // "a literate culture" attach to abstract nouns (gated), so the residue
        // left to flag is a concrete inanimate ("the literate chair").
        AdjSel {
            adjs: &["literate", "illiterate"],
            allowed: &[Human, Family],
            exempt: &[],
            label: "a person",
        },
        // Wildness — feral describes a creature that has gone wild (a feral cat,
        // a feral child), so a concrete inanimate ("a feral lamp") is anomalous.
        AdjSel {
            adjs: &["feral"],
            allowed: &[Animal, Human, Family],
            exempt: &[],
            label: "a creature",
        },
        // Age — only a living being is elderly or teenage. The figurative uses
        // ("teenage angst", "an elderly institution") attach to abstract nouns
        // (gated), so a concrete inanimate ("the teenage car") is the residue.
        AdjSel {
            adjs: &["elderly", "teenage", "teenaged"],
            allowed: &[Animal, Human, Family],
            exempt: &[],
            label: "a living being",
        },
        // Containment — only something with an inside can be empty or hollow.
        // Found by the generator emitting "Empty tunas moved that chair."
        //
        // The exempt list is doing most of the work and every entry is a real
        // idiom: "a hollow man" / "an empty man" (Human, Family), "an empty
        // stomach" / "hollow cheeks" (Body), "a hollow voice" (Sound), "a hollow
        // tree" (Plant — literally hollow, so a flag would be simply wrong),
        // "empty pockets" (Clothing), "empty pages" (Text), and the geological
        // senses (Nature). What survives to be flagged is a concrete thing with
        // no cavity to speak of: Food ("empty tunas"), Animal, Liquid, Tool.
        AdjSel {
            adjs: &["empty", "hollow"],
            allowed: &[Artifact, Vehicle, Building],
            exempt: &[Human, Family, Body, Nature, Sound, Text, Plant, Clothing],
            label: "a container",
        },
        // Spoilage — only perishables go stale or rancid. "fresh" is
        // DELIBERATELY ABSENT: it is far too polysemous to tier ("fresh
        // recruits" and "fresh troops" put it on Human, "fresh air" on Nature,
        // "fresh clothes" on Clothing, "fresh evidence" on an abstract), and a
        // corpus sweep for this tier (examples/probe_adj_noun.rs) found no use
        // that would have justified the risk. "rotten" keeps a Human/Family
        // exemption for the character sense ("a rotten scoundrel").
        AdjSel {
            adjs: &["stale", "moldy", "mouldy", "rancid", "putrid"],
            allowed: &[Food, Liquid, Plant],
            exempt: &[Nature, Body, Sound],
            label: "perishable",
        },
        AdjSel {
            // "rotting" is deliberately absent: as a present participle it tags
            // VerbIng, not Adjective, so a tier entry for it would be dead code.
            adjs: &["rotten"],
            allowed: &[Food, Liquid, Plant],
            exempt: &[Human, Family, Nature, Body, Sound],
            label: "perishable",
        },
    ]
});

/// If `adj` constrains the noun it modifies, return its restriction.
fn adjective_selection(adj: &str) -> Option<&'static AdjSel> {
    ADJECTIVE_SELECTION
        .iter()
        .find(|sel| sel.adjs.contains(&adj))
}

/// Linking verbs (besides be) whose predicative adjective describes the
/// subject: "the car *seems* hungry". Surface forms, since the tagger marks
/// them as ordinary verbs.
fn is_linking_verb(word: &str) -> bool {
    matches!(
        word,
        "seem" | "seems" | "seemed" | "look" | "looks" | "looked"
            | "feel" | "feels" | "felt" | "become" | "becomes" | "became"
            | "remain" | "remains" | "remained" | "stay" | "stays" | "stayed"
            | "appear" | "appears" | "appeared" | "sound" | "sounds" | "sounded"
            | "smell" | "smells" | "smelled" | "smelt"
            | "taste" | "tastes" | "tasted" | "grow" | "grows" | "grew"
    )
}

/// The head noun an adjective at `i` describes: either the noun it sits before
/// (attributive: "a delicious *cake*", skipping any stacked adjectives), or — if
/// the adjective sits right after a copula or linking verb — the subject of
/// that verb (predicative: "the *car* is hungry", "the *car* seems hungry").
/// None when neither is found.
fn head_noun_for_adjective(words: &[String], tags: &[WordType], i: usize) -> Option<usize> {
    use WordType::*;
    // Attributive: scan forward through stacked adjectives to the noun head.
    let mut j = i + 1;
    while j < tags.len() {
        match tags[j] {
            NounSg | NounPl => return Some(j),
            Adjective => j += 1,
            _ => break,
        }
    }
    // Predicative: adjective directly after a copular be-form or linking verb
    // → its subject.
    let is_copula = |k: usize| {
        matches!(tags[k], VerbBe)
            || (matches!(tags[k], VerbSg | VerbPl | VerbBase | VerbPast)
                && is_linking_verb(&words[k].to_lowercase()))
    };
    let mut copula = (i > 0 && is_copula(i - 1)).then(|| i - 1);

    // Coordinated predicative: the SECOND conjunct of a coordinated predicate
    // complement shares the first one's subject ("the room was cold in winter
    // and warm in summer" — warm predicates of the room, not of winter). Walk
    // back over the material a trailing conjunct may contain (its own PP, the
    // coordinator, the first adjective) to the copula that licenses it.
    // Requires actually crossing a conjunction, so a plain attributive
    // adjective can never reach a copula this way.
    if copula.is_none() && i > 0 {
        let mut crossed_conj = false;
        for k in (0..i).rev() {
            if is_copula(k) {
                if crossed_conj {
                    copula = Some(k);
                }
                break;
            }
            match tags[k] {
                Conjunction => crossed_conj = true,
                // Only material that can sit inside a coordinated predicate
                // complement; anything else (a finite verb, a question word)
                // means this adjective belongs to a different clause.
                Preposition | Determiner | NounSg | NounPl | Adjective | Adverb => {}
                _ => break,
            }
        }
    }

    if let Some(cop) = copula {
        for k in (0..cop).rev() {
            match tags[k] {
                NounSg | NounPl | PronounSubj | PronounSg3 => {
                    // A predicate adjective predicates of the NP HEAD, not of a
                    // noun buried in that NP's prepositional postmodifier: "the
                    // soup in the house is delicious" is about the soup. Taking
                    // the nearest noun got this wrong in both directions — it
                    // flagged good sentences ("'house' can't be 'delicious'")
                    // and missed real violations ("the car in the kitchen is
                    // delicious" tested the kitchen). So when this noun is
                    // introduced by a preposition, it sits inside a
                    // postmodifier: skip it and keep walking back to the head.
                    let mut j = k;
                    while j > 0
                        && matches!(tags[j - 1], Determiner | Adjective | Number | Ordinal)
                    {
                        j -= 1;
                    }
                    if j > 0 && matches!(tags[j - 1], Preposition) {
                        continue;
                    }
                    return Some(k);
                }
                // Don't cross a clause boundary looking for the subject.
                VerbSg | VerbPl | VerbBase | VerbPast | Conjunction => break,
                _ => {}
            }
        }
    }
    None
}

/// Judge the AGENT of a passive clause ("the apple was eaten by the rock").
///
/// The surface subject of a passive is the patient, so `passive_participle`
/// deliberately exempts it from the agent-oriented checks. But that left the
/// real agent — the `by`-phrase — judged by nothing at all, so the active
/// sentence "the rock ate the apple" was flagged while its passive paraphrase
/// sailed through. This restores the symmetry: the by-object faces exactly the
/// animacy requirements an active subject would.
///
/// Returns true if an agent was actually evaluated.
fn passive_agent_violations(
    words: &[String],
    tags: &[WordType],
    violations: &mut Vec<String>,
    score: &mut f32,
) -> bool {
    use WordType::*;
    let mut judged = false;
    for i in 0..tags.len() {
        if !passive_participle(words, tags, 0, i) {
            continue;
        }
        let verb = words[i].to_lowercase();
        // The agent phrase must be introduced by "by" — "eaten by the rock",
        // not "eaten in the kitchen".
        let Some(by) = (i + 1..tags.len())
            .take_while(|&j| !matches!(tags[j], VerbSg | VerbPl | VerbBase | VerbPast))
            .find(|&j| matches!(tags[j], Preposition) && words[j].eq_ignore_ascii_case("by"))
        else {
            continue;
        };
        // Head of the by-phrase: skip its determiners and modifiers.
        let mut k = by + 1;
        while k < tags.len() && matches!(tags[k], Determiner | Adjective | Number | Ordinal) {
            k += 1;
        }
        if k >= tags.len() || !matches!(tags[k], NounSg | NounPl) {
            continue;
        }
        let agent = words[k].to_lowercase();
        // An institution acts through its human members ("approved by the
        // committee"), so it is exempt just as an institutional subject is.
        if is_institution(&agent) {
            continue;
        }
        let field = get_semantic_field(&agent);
        let animacy = resolved_animacy(&agent, &field);
        if (field == SemanticField::Animal || animacy == Animacy::Inanimate
            || is_nonhuman_animal(&agent))
            && let Some(base) = human_verb_base(&verb)
        {
            judged = true;
            violations.push(format!("'{}' can't '{}' — only a person can", agent, base));
            *score -= 0.6;
        } else if animacy == Animacy::Inanimate {
            if let Some(base) = animate_verb_base(&verb) {
                judged = true;
                violations.push(format!("'{}' (inanimate) can't '{}'", agent, base));
                *score -= 0.6;
            }
        }
    }
    judged
}

/// Apply adjective selectional restrictions across the sentence, pushing any
/// violations and docking the score. Returns true if at least one restricted
/// adjective was evaluated against a concrete noun (so the caller knows there
/// was something to judge).
/// Predicate nominals that assert an impossible identity: "the dog is a chair".
///
/// This tier was measured and DECLINED once before, because the field map could
/// only say that a dog and a chair are different fields — and different fields
/// are not a contradiction ("the chef is a genius"). What makes it safe now is
/// that the taxonomy states exclusivity outright: nothing is both an organism and
/// an artifact. So the check asks the graph rather than comparing fields, and
/// stays silent unless the graph actively refutes the identity.
///
/// The guards are all precision, and each one is a class of sentence that would
/// otherwise be flagged wrongly:
///
///   * A HUMAN subject is exempt. "The man is a machine", "he's an animal", "my
///     boss is a snake" are the ordinary way English pays a compliment or an
///     insult, and they are common enough in prose that flagging them would make
///     the tier useless. Metaphor with a human subject is idiomatic; "the dog is
///     a chair" is not.
///   * A "like"/"such as" comparison is not an identity claim at all.
///   * Negation is waived, as everywhere else here: "a dog is not a chair" is a
///     true sentence.
///   * Both nouns must be concrete taxonomy members. Anything the graph is silent
///     about draws no opinion, which is the same rule the other tiers follow.
fn predicate_nominal_violations(
    words: &[String],
    tags: &[WordType],
    violations: &mut Vec<String>,
    score: &mut f32,
) -> bool {
    use WordType::*;
    let mut judged = false;

    for be in 0..tags.len() {
        if !matches!(tags[be], VerbBe) {
            continue;
        }
        // A comparison is not an identity: "the dog is like a chair".
        if words
            .get(be + 1)
            .is_some_and(|w| matches!(w.to_lowercase().as_str(), "like" | "unlike"))
        {
            continue;
        }
        // "is not a chair" denies the identity, which is coherent.
        if words[be + 1..]
            .iter()
            .take(2)
            .any(|w| matches!(w.to_lowercase().as_str(), "not" | "never" | "no"))
        {
            continue;
        }

        // Subject: the nearest noun head to the left of the copula.
        let Some(subj_i) = (0..be).rev().find(|&j| matches!(tags[j], NounSg | NounPl)) else {
            continue;
        };
        // Nothing may intervene but the noun phrase's own modifiers — otherwise
        // the "subject" belongs to a different clause.
        if !(subj_i + 1..be).all(|j| matches!(tags[j], Adverb)) {
            continue;
        }

        // Predicate: a determiner, then modifiers, then the noun head. The
        // determiner matters — a BARE noun after the copula is usually a role or
        // a mass reading ("water is life"), which is not the shape this judges.
        let mut k = be + 1;
        while k < tags.len() && matches!(tags[k], Adverb) {
            k += 1;
        }
        if k >= tags.len() || !matches!(tags[k], Determiner) {
            continue;
        }
        // "the same", "another" and friends are not category claims.
        if matches!(words[k].to_lowercase().as_str(), "the" | "this" | "that" | "these" | "those") {
            continue;
        }
        k += 1;
        while k < tags.len() && matches!(tags[k], Adjective | Number | Ordinal) {
            k += 1;
        }
        if k >= tags.len() || !matches!(tags[k], NounSg | NounPl) {
            continue;
        }

        let subject = words[subj_i].to_lowercase();
        let predicate = words[k].to_lowercase();

        // Both ends must be concrete kinds the taxonomy actually holds.
        if !taxonomy_concrete(&subject) || !taxonomy_concrete(&predicate) {
            continue;
        }
        // Human subjects are the metaphor exemption (see the doc comment).
        if wn_is_a(&subject, "human") {
            continue;
        }

        let (subj_c, pred_c) = (concept_of(&subject), concept_of(&predicate));
        judged = true;
        if let Some((mine, theirs)) = taxonomy_excludes(&subj_c, &pred_c) {
            // When the exclusivity was found at the two concepts themselves,
            // naming the witness just repeats them ("a dog is a dog, and a cat is
            // a cat"), so say what the relation actually is instead.
            let grounds = if mine == subj_c && theirs == pred_c {
                format!(
                    "{} and {} are different kinds of thing",
                    article_for(&subj_c),
                    article_for(&pred_c)
                )
            } else {
                format!(
                    "{} is {}, and {} is {}",
                    article_for(&subj_c),
                    article_for(&mine),
                    article_for(&pred_c),
                    article_for(&theirs)
                )
            };
            violations.push(format!(
                "'{subject}' can't be '{predicate}' — {grounds}"
            ));
            *score -= 0.6;
        }
    }
    judged
}

/// The singular the taxonomy files a noun under, or the word itself.
fn concept_of(word: &str) -> String {
    noun_singular_candidates(word)
        .into_iter()
        .find(|w| !WORDNET.get_hypernyms(w).is_empty())
        .unwrap_or_else(|| word.to_string())
}

/// "a dog" / "an organism", for a violation message that reads as English.
fn article_for(word: &str) -> String {
    let a = match word.chars().next().map(|c| c.to_ascii_lowercase()) {
        Some('a' | 'e' | 'i' | 'o' | 'u') => "an",
        _ => "a",
    };
    format!("{a} {word}")
}

fn adjective_violations(
    words: &[String],
    tags: &[WordType],
    violations: &mut Vec<String>,
    score: &mut f32,
) -> bool {
    let mut judged = false;
    for i in 0..tags.len() {
        if !matches!(tags[i], WordType::Adjective) {
            continue;
        }
        let adj = words[i].to_lowercase();
        let Some(sel) = adjective_selection(&adj) else { continue };
        let Some(noun_i) = head_noun_for_adjective(words, tags, i) else { continue };
        let noun = words[noun_i].to_lowercase();
        let field = get_semantic_field(&noun);
        if !is_concrete(&field) && !taxonomy_concrete(&noun) {
            continue; // abstract / unknown noun → no opinion
        }
        // Conventional metaphor / domain exemption (e.g. "the angry sea", "an
        // extinct volcano"). Consult the taxonomy too, so a noun the field map
        // left Unknown but the taxonomy roots in an exempt field (volcano → nature)
        // is still exempted — symmetric with the `allowed`/`concrete` lookups.
        if sel.exempt.contains(&field) || taxonomy_allows(&noun, sel.exempt) {
            continue;
        }
        judged = true;
        let allowed = sel.allowed.contains(&field) || taxonomy_allows(&noun, sel.allowed);
        if !allowed {
            violations.push(format!(
                "'{}' can't be '{}' — '{}' isn't {}",
                noun, adj, noun, sel.label
            ));
            *score -= 0.6;
        }
    }
    judged
}

/// Candidate base forms for an inflected verb surface form, covering regular
/// -s/-es/-ing/-ed plus the lexicon's irregular table.
pub(crate) fn verb_lemmas(word: &str) -> Vec<String> {
    let w = word.to_lowercase();
    let mut out = vec![w.clone()];

    // The lexicon's own irregular table is the source of truth, so every tier
    // works in the past tense without anyone remembering to copy a form here.
    if let Some(base) = crate::lexicon::verbs::base_of_irregular(&w) {
        out.push(base.to_string());
    }

    // (A hand-copied irregular table used to live here. It was duplication of
    // the lexicon's own table, and the duplication was the bug: any tier verb
    // whose past form nobody remembered to copy across was silently inert.)

    // Consonant + y inflections: marries/married -> marry, carries -> carry.
    if let Some(s) = w.strip_suffix("ies") {
        out.push(format!("{}y", s));
    }
    if let Some(s) = w.strip_suffix("ied") {
        out.push(format!("{}y", s));
    }

    // A stem ending in a doubled consonant came from gemination: swigged ->
    // swigg -> swig, chatting -> chatt -> chat.
    fn push_undoubled(out: &mut Vec<String>, stem: &str) {
        let b = stem.as_bytes();
        if b.len() >= 2 && b[b.len() - 1] == b[b.len() - 2] && !b"aeiou".contains(&b[b.len() - 1]) {
            out.push(stem[..stem.len() - 1].to_string());
        }
    }

    if let Some(s) = w.strip_suffix("ing") {
        out.push(s.to_string());
        out.push(format!("{}e", s)); // smiling -> smile
        push_undoubled(&mut out, s);
    }
    if let Some(s) = w.strip_suffix("ed") {
        out.push(s.to_string());
        out.push(format!("{}e", s)); // liked -> like
        push_undoubled(&mut out, s);
    }
    if let Some(s) = w.strip_suffix("es") {
        out.push(s.to_string());
    }
    if let Some(s) = w.strip_suffix("s") {
        out.push(s.to_string());
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lexicon::WordType::*;

    /// AUDIT: every verb named in a selectional tier must actually TAG as a
    /// verb, or the tier entry is dead code — the sentence fails GRAMMAR before
    /// the sense stage ever runs ("the horse gallops" was rejected because
    /// "gallop" was registered NounSg-only). Prints the dead entries.
    #[test]
    fn every_tier_verb_is_taggable_as_a_verb() {
        use crate::lexicon::Lexicon;
        let mut lex = Lexicon::new();
        lex.load_all();
        let mut dead: Vec<String> = Vec::new();
        for (tier, set) in [
            ("ANIMATE", &*ANIMATE_VERBS),
            ("HUMAN", &*HUMAN_VERBS),
            ("LOCOMOTION", &*LOCOMOTION_VERBS),
        ] {
            for v in set.iter() {
                let base_ok = lex.has_type(v, &WordType::VerbBase)
                    || lex.has_type(v, &WordType::VerbPl);
                if !base_ok {
                    dead.push(format!("{tier}: {v} (base not a verb)"));
                }
            }
        }
        // The object/PP tiers die the same way: a verb that does not tag as a
        // verb makes the sentence fail GRAMMAR, so the sense stage never runs
        // and the entry is silently dead code.
        for sel in OBJECT_SELECTION.iter() {
            for v in sel.verbs {
                let base_ok = lex.has_type(v, &WordType::VerbBase)
                    || lex.has_type(v, &WordType::VerbPl);
                if !base_ok {
                    dead.push(format!("OBJECT[{}]: {v} (base not a verb)", sel.label));
                }
            }
        }
        for sel in PP_SELECTION.iter() {
            for v in sel.verbs {
                let base_ok = lex.has_type(v, &WordType::VerbBase)
                    || lex.has_type(v, &WordType::VerbPl);
                if !base_ok {
                    dead.push(format!("PP[{}]: {v} (base not a verb)", sel.label));
                }
            }
        }
        for sel in DATIVE_VERBS.iter() {
            for v in sel.verbs {
                let base_ok = lex.has_type(v, &WordType::VerbBase)
                    || lex.has_type(v, &WordType::VerbPl);
                if !base_ok {
                    dead.push(format!("DATIVE: {v} (base not a verb)"));
                }
            }
        }
        // Adjective tiers have the mirror-image hazard, and it has bitten
        // repeatedly: nocturnal->NounSg, carnivorous->Unknown, rusty->Noun,
        // married->VerbPast. An adjective that does not tag Adjective never
        // reaches head_noun_for_adjective.
        for sel in ADJECTIVE_SELECTION.iter() {
            for a in sel.adjs {
                if !lex.has_type(a, &WordType::Adjective) {
                    dead.push(format!("ADJECTIVE[{}]: {a} (not an adjective)", sel.label));
                }
            }
        }
        dead.sort();
        assert!(dead.is_empty(), "dead tier entries ({}): \n  {}", dead.len(), dead.join("\n  "));
    }

    /// AUDIT (the second way a tier dies): a tier keys on BASE forms, so if
    /// `verb_lemmas` can't walk an irregular past back to its base, the tier is
    /// silently inert in the past tense. "they sent the chair a letter" drew no
    /// opinion for exactly this reason — "sent" never reached "send".
    #[test]
    fn every_tier_verb_lemmatizes_from_its_irregular_forms() {
        use crate::lexicon::verbs::base_of_irregular;
        let mut bases: Vec<&'static str> = Vec::new();
        for set in [&*ANIMATE_VERBS, &*HUMAN_VERBS, &*LOCOMOTION_VERBS] {
            bases.extend(set.iter().copied());
        }
        for sel in OBJECT_SELECTION.iter() {
            bases.extend(sel.verbs.iter().copied());
        }
        for sel in PP_SELECTION.iter() {
            bases.extend(sel.verbs.iter().copied());
        }
        for sel in DATIVE_VERBS.iter() {
            bases.extend(sel.verbs.iter().copied());
        }

        // Every irregular surface form that belongs to a tier base must lemmatize
        // back to it. Sweeping the table backwards keeps this honest without
        // duplicating the past forms here.
        let mut dead: Vec<String> = Vec::new();
        for base in &bases {
            for form in irregular_surface_forms(base) {
                if !verb_lemmas(&form).iter().any(|l| l == base) {
                    dead.push(format!("{form} -> {base} (tier verb dead in this form)"));
                }
            }
        }
        // Sanity: the sweep must actually be finding forms, or it proves nothing.
        assert_eq!(base_of_irregular("sent"), Some("send"));
        dead.sort();
        dead.dedup();
        assert!(
            dead.is_empty(),
            "tier verbs unreachable from an irregular form ({}): \n  {}",
            dead.len(),
            dead.join("\n  ")
        );
    }

    /// Irregular past/participle forms known for `base`, found by inverting the
    /// lexicon's table (which is keyed form -> base).
    fn irregular_surface_forms(base: &str) -> Vec<String> {
        use crate::lexicon::verbs::base_of_irregular;
        // The table is not enumerable from here, so probe the forms the tiers
        // could plausibly see: any word in the lexicon's irregular map that
        // resolves to this base. Cheap enough via the known suffix-free forms
        // we care about — checked by round-tripping candidates through the map.
        let mut forms = Vec::new();
        for cand in [
            "sent", "gave", "given", "taught", "threw", "thrown", "lent", "shown",
            "showed", "held", "paid", "sold", "bought", "knelt", "drove", "driven",
            "wore", "worn", "took", "taken", "told", "wrote", "written", "read",
            "ate", "eaten", "drank", "drunk", "rode", "ridden", "bit", "bitten",
            "slept", "swam", "swum", "sang", "sung", "spoke", "spoken", "chose",
            "chosen", "grew", "grown", "forgot", "forgotten", "knew", "known",
            "saw", "seen", "felt", "heard", "thought", "said", "wept", "woke",
        ] {
            if base_of_irregular(cand) == Some(base) {
                forms.push(cand.to_string());
            }
        }
        forms
    }

    fn check(words: &[&str], tags: Vec<WordType>) -> Option<CoherenceResult> {
        let ws: Vec<String> = words.iter().map(|w| w.to_string()).collect();
        CoherenceChecker::new().check_tagged(&ws, &tags)
    }

    #[test]
    fn a_partitive_subject_is_judged_on_its_head() {
        // "one of the rocks sleeps" — the of-phrase IS the subject here, but the
        // oblique guard (which stops "the owner of the rock sleeps" blaming the
        // rock) suppressed it, so the whole partitive drew no opinion. Wave 17
        // made partitive subjects common enough to matter.
        let mut lex = crate::lexicon::Lexicon::new();
        lex.load_all();
        let r = check(
            &["one", "of", "the", "rocks", "sleeps"],
            vec![Determiner, Preposition, Determiner, NounPl, VerbSg],
        )
        .unwrap();
        assert!(!r.plausible, "violations: {:?}", r.violations);

        // CONTROL 1: a real partitive with an animate head draws no violation.
        let r = check(
            &["one", "of", "the", "boys", "sleeps"],
            vec![Determiner, Preposition, Determiner, NounPl, VerbSg],
        );
        assert!(!matches!(&r, Some(x) if !x.plausible), "{r:?}");

        // CONTROL 2: the guard must still hold where a HEAD NOUN precedes "of".
        // "the rock's owner sleeps" is about the owner.
        let r = check(
            &["the", "owner", "of", "the", "rock", "sleeps"],
            vec![Determiner, NounSg, Preposition, Determiner, NounSg, VerbSg],
        );
        assert!(
            !matches!(&r, Some(x) if !x.plausible),
            "the owner sleeps, not the rock: {r:?}"
        );
    }

    #[test]
    fn an_abstract_subject_draws_no_opinion() {
        // REGRESSION: the animacy registry answers Inanimate for nearly every
        // noun, so without a concreteness gate the tier fired on ordinary prose
        // — "'glory' (inanimate) can't 'see'", "'slavery' (inanimate) can't
        // 'say'", "'intellect' (inanimate) can't 'see'". 34 such objections
        // across the corpus; this gate took it to 1 (a tagger mis-resolution).
        let mut lex = crate::lexicon::Lexicon::new();
        lex.load_all();
        for subj in ["glory", "slavery", "intellect", "imagination", "result"] {
            let r = check(&["the", subj, "sees"], vec![Determiner, NounSg, VerbSg]);
            assert!(
                !matches!(&r, Some(x) if !x.plausible),
                "abstract subject '{subj}' must draw no opinion: {r:?}"
            );
        }
    }

    #[test]
    fn an_adverb_mistaken_for_a_subject_draws_no_opinion() {
        // The predication finder sometimes pairs a temporal word as the subject
        // ("Now, let me say..." -> "'now' can't 'say'"). Non-concrete, so the
        // gate silences it.
        let mut lex = crate::lexicon::Lexicon::new();
        lex.load_all();
        for subj in ["always", "now", "later", "tonight"] {
            let r = check(&[subj, "says"], vec![NounSg, VerbSg]);
            assert!(
                !matches!(&r, Some(x) if !x.plausible),
                "'{subj}' must draw no opinion: {r:?}"
            );
        }
    }

    #[test]
    fn concrete_subjects_are_still_judged() {
        // The gate must not have bought its precision by going silent. Each of
        // these is concrete by field or by taxonomy, and must still be caught.
        let mut lex = crate::lexicon::Lexicon::new();
        lex.load_all();
        for (subj, verb) in [("rock", "sleeps"), ("stool", "thinks"), ("table", "sees")] {
            let r = check(&["the", subj, verb], vec![Determiner, NounSg, VerbSg]).unwrap();
            assert!(!r.plausible, "'{subj} {verb}' must still be flagged");
        }
    }

    #[test]
    fn metonymic_subjects_are_waived() {
        // A text speaks and a body part perceives, for their owner — both are
        // conventional English, and both are concrete, so they need the explicit
        // waiver rather than the concreteness gate.
        let mut lex = crate::lexicon::Lexicon::new();
        lex.load_all();
        for (subj, verb) in [("telegram", "says"), ("story", "tells"), ("eyes", "see")] {
            let tags = if subj == "eyes" {
                vec![Determiner, NounPl, VerbPl]
            } else {
                vec![Determiner, NounSg, VerbSg]
            };
            let r = check(&["the", subj, verb], tags);
            assert!(
                !matches!(&r, Some(x) if !x.plausible),
                "'{subj} {verb}' is metonymy, not an error: {r:?}"
            );
        }
    }

    #[test]
    fn recipient_of_a_double_object_dative_must_be_able_to_receive() {
        let mut lex = crate::lexicon::Lexicon::new();
        lex.load_all(); // so "table"/"chair" resolve Inanimate
        // "she told the table a story" — a table receives nothing.
        let r = check(
            &["she", "told", "the", "table", "a", "story"],
            vec![PronounSubj, VerbPast, Determiner, NounSg, Determiner, NounSg],
        )
        .unwrap();
        assert!(!r.plausible, "violations: {:?}", r.violations);
        assert!(r.violations.iter().any(|v| v.contains("isn't a receiver")));

        // A person receives fine.
        let r = check(
            &["she", "told", "the", "boy", "a", "story"],
            vec![PronounSubj, VerbPast, Determiner, NounSg, Determiner, NounSg],
        );
        assert!(
            !matches!(&r, Some(x) if !x.plausible),
            "should draw no violation: {:?}",
            r
        );
    }

    #[test]
    fn recipient_tier_survives_an_irregular_past() {
        // "sent" must reach "send" or the whole tier is inert in the past tense.
        let mut lex = crate::lexicon::Lexicon::new();
        lex.load_all();
        let r = check(
            &["they", "sent", "the", "chair", "a", "letter"],
            vec![PronounSubj, VerbPast, Determiner, NounSg, Determiner, NounSg],
        )
        .unwrap();
        assert!(!r.plausible, "violations: {:?}", r.violations);
        assert!(r.violations.iter().any(|v| v.contains("isn't a receiver")));
    }

    #[test]
    fn to_dative_states_the_same_role() {
        let mut lex = crate::lexicon::Lexicon::new();
        lex.load_all();
        // "he gave a book to the rock"
        let r = check(
            &["he", "gave", "a", "book", "to", "the", "rock"],
            vec![PronounSubj, VerbPast, Determiner, NounSg, Preposition, Determiner, NounSg],
        )
        .unwrap();
        assert!(!r.plausible, "violations: {:?}", r.violations);
        assert!(r.violations.iter().any(|v| v.contains("isn't a receiver")));
    }

    #[test]
    fn possessor_dative_is_not_a_transfer() {
        // "they gave the car a new engine" confers a PART, not a gift — the
        // reason `give` only trusts the double-object frame for a text.
        let mut lex = crate::lexicon::Lexicon::new();
        lex.load_all();
        let r = check(
            &["they", "gave", "the", "car", "a", "new", "engine"],
            vec![PronounSubj, VerbPast, Determiner, NounSg, Determiner, Adjective, NounSg],
        );
        assert!(
            !matches!(&r, Some(x) if !x.plausible),
            "possessor dative must draw no violation: {:?}",
            r
        );
        // ...but a book is never a part of a rock, so that IS judged.
        let r = check(
            &["he", "gave", "the", "rock", "a", "book"],
            vec![PronounSubj, VerbPast, Determiner, NounSg, Determiner, NounSg],
        )
        .unwrap();
        assert!(!r.plausible, "violations: {:?}", r.violations);
    }

    #[test]
    fn metonymic_organization_may_receive() {
        // "he wrote the school a letter" — the school stands for its people.
        let mut lex = crate::lexicon::Lexicon::new();
        lex.load_all();
        let r = check(
            &["he", "wrote", "the", "school", "a", "letter"],
            vec![PronounSubj, VerbPast, Determiner, NounSg, Determiner, NounSg],
        );
        assert!(
            !matches!(&r, Some(x) if !x.plausible),
            "should draw no violation: {:?}",
            r
        );
    }

    #[test]
    fn ditransitive_theme_not_recipient_is_the_direct_object() {
        // REGRESSION: "she read the child a story" used to report that a child
        // isn't readable, because the recipient was mistaken for the object.
        let mut lex = crate::lexicon::Lexicon::new();
        lex.load_all();
        let r = check(
            &["she", "read", "the", "child", "a", "story"],
            vec![PronounSubj, VerbPast, Determiner, NounSg, Determiner, NounSg],
        );
        assert!(
            !matches!(&r, Some(x) if !x.plausible),
            "the child is the recipient, not the thing read: {:?}",
            r
        );

        // The object check still applies — to the THEME. "read the child a
        // shovel" is judged on the shovel.
        let r = check(
            &["she", "read", "the", "child", "a", "shovel"],
            vec![PronounSubj, VerbPast, Determiner, NounSg, Determiner, NounSg],
        )
        .unwrap();
        assert!(!r.plausible, "violations: {:?}", r.violations);
        assert!(r.violations.iter().any(|v| v.contains("isn't readable")));

        // A monotransitive object is unaffected.
        let r = check(
            &["she", "read", "the", "shovel"],
            vec![PronounSubj, VerbPast, Determiner, NounSg],
        )
        .unwrap();
        assert!(!r.plausible, "violations: {:?}", r.violations);
    }

    #[test]
    fn plural_violation_messages_drop_the_article() {
        // The message used to read "can't 'eat' a 'knives'".
        let mut lex = crate::lexicon::Lexicon::new();
        lex.load_all();
        let r = check(
            &["he", "ate", "the", "knives"],
            vec![PronounSubj, VerbPast, Determiner, NounPl],
        )
        .unwrap();
        assert!(!r.plausible);
        assert!(
            r.violations.iter().any(|v| v.contains("'knives'") && !v.contains("a 'knives'")),
            "violations: {:?}",
            r.violations
        );
    }

    #[test]
    fn instrument_pp_requires_a_tool() {
        // "he cut the bread with the cloud" — a cloud is no implement.
        let r = check(
            &["he", "cut", "the", "bread", "with", "the", "cloud"],
            vec![PronounSubj, VerbPast, Determiner, NounSg, Preposition, Determiner, NounSg],
        )
        .unwrap();
        assert!(!r.plausible, "violations: {:?}", r.violations);
        assert!(r.violations.iter().any(|v| v.contains("isn't a tool")));

        // A real tool passes.
        let r = check(
            &["he", "cut", "the", "bread", "with", "a", "knife"],
            vec![PronounSubj, VerbPast, Determiner, NounSg, Preposition, Determiner, NounSg],
        )
        .unwrap();
        assert!(r.plausible, "violations: {:?}", r.violations);
    }

    #[test]
    fn comitative_with_phrase_is_exempt() {
        // "with" is comitative for a person — not a claim about instruments.
        let r = check(
            &["he", "carved", "the", "turkey", "with", "the", "father"],
            vec![PronounSubj, VerbPast, Determiner, NounSg, Preposition, Determiner, NounSg],
        )
        .unwrap();
        assert!(r.plausible, "violations: {:?}", r.violations);
    }

    #[test]
    fn duration_pp_requires_a_length_of_time() {
        // "he slept for three cars"
        let r = check(
            &["he", "slept", "for", "three", "cars"],
            vec![PronounSubj, VerbPast, Preposition, Number, NounPl],
        )
        .unwrap();
        assert!(!r.plausible, "violations: {:?}", r.violations);
        assert!(r.violations.iter().any(|v| v.contains("length of time")));

        // A real duration passes — "hours" must singularize to reach Time.
        let r = check(
            &["he", "slept", "for", "three", "hours"],
            vec![PronounSubj, VerbPast, Preposition, Number, NounPl],
        )
        .unwrap();
        assert!(r.plausible, "violations: {:?}", r.violations);
    }

    #[test]
    fn benefactive_for_phrase_without_a_numeral_is_not_judged() {
        // "he slept for the country" — benefactive, constrains nothing.
        let r = check(
            &["he", "slept", "for", "the", "country"],
            vec![PronounSubj, VerbPast, Preposition, Determiner, NounSg],
        );
        assert!(
            !matches!(&r, Some(x) if !x.plausible),
            "should draw no violation: {:?}",
            r
        );
    }

    #[test]
    fn ves_plural_singularizes_for_field_lookup() {
        // "knives" reaches "knife" only via the -ves rule; without it the object
        // drew no opinion at all.
        let r = check(
            &["he", "ate", "the", "knives"],
            vec![PronounSubj, VerbPast, Determiner, NounPl],
        )
        .unwrap();
        assert!(!r.plausible, "violations: {:?}", r.violations);
        assert!(r.violations.iter().any(|v| v.contains("isn't edible")));
    }

    #[test]
    fn animate_subject_is_plausible() {
        // "the cat sleeps"
        let r = check(&["the", "cat", "sleeps"], vec![Determiner, NounSg, VerbSg]).unwrap();
        assert!(r.plausible);
        assert!(r.violations.is_empty());
    }

    #[test]
    fn inanimate_subject_with_sentience_verb_is_flagged() {
        // "the rock sleeps"
        let r = check(&["the", "rock", "sleeps"], vec![Determiner, NounSg, VerbSg]).unwrap();
        assert!(!r.plausible);
        assert!(r.violations[0].contains("rock"));
        // past-tense irregular: "the rock slept"
        let r = check(&["the", "rock", "slept"], vec![Determiner, NounSg, VerbPast]).unwrap();
        assert!(!r.plausible);
    }

    #[test]
    fn noun_animacy_tag_flags_field_unknown_inanimate() {
        // "stool" is an inanimate sublexicon noun the SemanticField map never
        // classifies (returns Unknown). Before per-noun animacy tags this got
        // "no opinion" and slipped through; now the load-time tag marks it
        // Inanimate, so a sentience verb is correctly flagged.
        let mut lex = crate::lexicon::Lexicon::new();
        lex.load_all(); // populates the animacy registry consulted below
        assert_eq!(
            crate::lexicon::animacy::lookup("stool"),
            Some(crate::lexicon::animacy::Animacy::Inanimate)
        );
        let r = check(&["the", "stool", "thinks"], vec![Determiner, NounSg, VerbSg]).unwrap();
        assert!(!r.plausible, "an inanimate stool can't think");
        assert!(r.violations[0].contains("stool"));
    }

    #[test]
    fn inanimate_subject_with_neutral_verb_is_fine() {
        // "the river flows" — movement is not an animacy violation
        let r = check(&["the", "river", "flows"], vec![Determiner, NounSg, VerbSg]).unwrap();
        assert!(r.plausible);
    }

    #[test]
    fn inanimate_subject_with_locomotion_verb_is_flagged() {
        // Load the per-noun animacy registry so "pencil"/"spoon" resolve Inanimate.
        let mut lex = crate::lexicon::Lexicon::new();
        lex.load_all();
        // "the pencil walks" — pencils have no body to walk with.
        let r = check(&["the", "pencil", "walks"], vec![Determiner, NounSg, VerbSg]).unwrap();
        assert!(!r.plausible);
        assert!(r.violations[0].contains("pencil") && r.violations[0].contains("walk"));
        // past tense via lemmatization: "the spoon galloped"
        let r = check(&["the", "spoon", "galloped"], vec![Determiner, NounSg, VerbPast]).unwrap();
        assert!(!r.plausible);
    }

    #[test]
    fn generic_motion_verb_stays_unflagged() {
        // Excluded-by-design motion verbs must not trip the locomotion tier:
        // wheels turn, rivers run, cars roll — all coherent for inanimates.
        for (subj, verb) in [("wheel", "turns"), ("river", "runs"), ("ball", "rolls")] {
            let r = check(&["the", subj, verb], vec![Determiner, NounSg, VerbSg]).unwrap();
            assert!(r.plausible, "'{subj} {verb}' should not be flagged");
        }
    }

    #[test]
    fn self_mobile_artifact_may_walk() {
        // A robot is built to walk, so locomotion is fine — but it still can't
        // sleep (the sentience tier is unaffected by the exemption).
        let mut lex = crate::lexicon::Lexicon::new();
        lex.load_all(); // so "robot" resolves Inanimate
        let r = check(&["the", "robot", "walks"], vec![Determiner, NounSg, VerbSg]).unwrap();
        assert!(r.plausible, "a robot can walk");
        let r = check(&["the", "robot", "sleeps"], vec![Determiner, NounSg, VerbSg]).unwrap();
        assert!(!r.plausible, "a robot still can't sleep");
    }

    #[test]
    fn animate_subject_walks_fine() {
        // "the cat walks" — animate subject, no violation.
        let r = check(&["the", "cat", "walks"], vec![Determiner, NounSg, VerbSg]).unwrap();
        assert!(r.plausible);
    }

    #[test]
    fn expanded_animate_verbs_flag_inanimate_subjects() {
        let mut lex = crate::lexicon::Lexicon::new();
        lex.load_all();
        // emotion / communication / bodily verbs added to ANIMATE_VERBS.
        for verb in ["adores", "mutters", "faints", "yearns", "daydreams"] {
            let r = check(&["the", "table", verb], vec![Determiner, NounSg, VerbSg]).unwrap();
            assert!(!r.plausible, "'the table {verb}' should be flagged");
        }
        // animate subject is fine.
        let r = check(&["the", "man", "adores"], vec![Determiner, NounSg, VerbSg]).unwrap();
        assert!(r.plausible);
    }

    #[test]
    fn inanimate_subject_with_animal_verb_is_flagged() {
        let mut lex = crate::lexicon::Lexicon::new();
        lex.load_all(); // so "table"/"bottle" resolve Inanimate
        // Only a living animal moos or grazes.
        let r = check(&["the", "table", "moos"], vec![Determiner, NounSg, VerbSg]).unwrap();
        assert!(!r.plausible);
        assert!(r.violations[0].contains("table") && r.violations[0].contains("moo"));
        let r = check(&["the", "bottle", "grazes"], vec![Determiner, NounSg, VerbSg]).unwrap();
        assert!(!r.plausible);
        // An animal subject is fine — the cow really does moo.
        let r = check(&["the", "cow", "moos"], vec![Determiner, NounSg, VerbSg]).unwrap();
        assert!(r.plausible);
    }

    #[test]
    fn containment_adjective_requires_a_container() {
        // The generator emitted "Empty tunas moved that chair." A tuna has no
        // inside to be empty of.
        let r = check(&["the", "tuna", "is", "empty"],
            vec![Determiner, NounSg, VerbBe, Adjective]).unwrap();
        assert!(!r.plausible);
        assert!(r.violations.iter().any(|v| v.contains("container")));

        // A box does — the minimal pair.
        let r = check(&["the", "box", "is", "empty"],
            vec![Determiner, NounSg, VerbBe, Adjective]).unwrap();
        assert!(r.plausible);

        // Attributive position is covered too.
        let r = check(&["empty", "tunas", "moved", "that", "chair"],
            vec![Adjective, NounPl, VerbPast, Determiner, NounSg]).unwrap();
        assert!(!r.plausible);
    }

    #[test]
    fn containment_adjective_tolerates_the_conventional_metaphors() {
        // Every one of these is ordinary English and must draw NO flag; they are
        // the reason the tier carries such a long exempt list.
        for (noun, tag) in [("man", NounSg), ("stomach", NounSg), ("tree", NounSg)] {
            let r = check(&["the", noun, "is", "hollow"],
                vec![Determiner, tag, VerbBe, Adjective]);
            if let Some(r) = r {
                assert!(r.plausible, "'the {noun} is hollow' should draw no flag");
            }
        }
    }

    #[test]
    fn spoilage_adjective_requires_a_perishable() {
        // Only perishables go stale.
        let r = check(&["the", "chair", "is", "stale"],
            vec![Determiner, NounSg, VerbBe, Adjective]).unwrap();
        assert!(!r.plausible);
        assert!(r.violations.iter().any(|v| v.contains("perishable")));

        // Bread does.
        let r = check(&["the", "bread", "is", "stale"],
            vec![Determiner, NounSg, VerbBe, Adjective]).unwrap();
        assert!(r.plausible);

        // "rotten" keeps a Human exemption for the character sense.
        let r = check(&["the", "scoundrel", "is", "rotten"],
            vec![Determiner, NounSg, VerbBe, Adjective]);
        if let Some(r) = r {
            assert!(r.plausible, "'a rotten scoundrel' is a character judgement");
        }
    }

    #[test]
    fn interpersonal_verbs_require_a_sentient_patient() {
        // The generator emitted "They helped well bread."
        let r = check(&["they", "helped", "bread"],
            vec![PronounSubj, VerbPast, NounSg]).unwrap();
        assert!(!r.plausible);
        assert!(r.violations.iter().any(|v| v.contains("someone")));

        // Helping a person is the point of the word.
        let r = check(&["they", "helped", "the", "girl"],
            vec![PronounSubj, VerbPast, Determiner, NounSg]).unwrap();
        assert!(r.plausible);
    }

    #[test]
    fn ripeness_requires_produce() {
        // "the chair is ripe" — only produce ripens.
        let r = check(&["the", "chair", "is", "ripe"], vec![Determiner, NounSg, VerbBe, Adjective]).unwrap();
        assert!(!r.plausible);
        assert!(r.violations.iter().any(|v| v.contains("produce")));
        // A banana is produce — no violation.
        let r = check(&["the", "banana", "is", "ripe"], vec![Determiner, NounSg, VerbBe, Adjective]).unwrap();
        assert!(r.plausible);
        // Attributive over a non-produce concrete noun is flagged too.
        let r = check(&["an", "overripe", "phone"], vec![Determiner, Adjective, NounSg]).unwrap();
        assert!(!r.plausible);
    }

    #[test]
    fn literacy_requires_a_person() {
        // "the chair is literate" — only a person reads and writes.
        let r = check(&["the", "chair", "is", "literate"], vec![Determiner, NounSg, VerbBe, Adjective]).unwrap();
        assert!(!r.plausible);
        // A person is literate — no violation.
        let r = check(&["the", "teacher", "is", "literate"], vec![Determiner, NounSg, VerbBe, Adjective]).unwrap();
        assert!(r.plausible);
    }

    #[test]
    fn human_only_verb_tier_flags_animal_and_inanimate() {
        let mut lex = crate::lexicon::Lexicon::new();
        lex.load_all();
        // An object can't preach, and an animal can't litigate — only a person.
        let r = check(&["the", "table", "preaches"], vec![Determiner, NounSg, VerbSg]).unwrap();
        assert!(!r.plausible);
        assert!(r.violations[0].contains("only a person"));
        let r = check(&["the", "dog", "litigates"], vec![Determiner, NounSg, VerbSg]).unwrap();
        assert!(!r.plausible);
        // A person lectures — fine. An institution prosecutes — exempt.
        let r = check(&["the", "teacher", "lectures"], vec![Determiner, NounSg, VerbSg]).unwrap();
        assert!(r.plausible);
        let r = check(&["the", "state", "prosecutes"], vec![Determiner, NounSg, VerbSg]).unwrap();
        assert!(r.plausible);
    }

    #[test]
    fn wildness_and_age_adjectives_require_a_living_being() {
        // "a feral lamp" / "the teenage car" — only a creature is feral or teenage.
        let r = check(&["a", "feral", "lamp"], vec![Determiner, Adjective, NounSg]).unwrap();
        assert!(!r.plausible);
        let r = check(&["the", "car", "is", "teenage"], vec![Determiner, NounSg, VerbBe, Adjective]).unwrap();
        assert!(!r.plausible);
        // A feral cat and an elderly woman are fine.
        let r = check(&["the", "cat", "is", "feral"], vec![Determiner, NounSg, VerbBe, Adjective]).unwrap();
        assert!(r.plausible);
        let r = check(&["the", "elderly", "woman", "sleeps"], vec![Determiner, Adjective, NounSg, VerbSg]).unwrap();
        assert!(r.plausible);
    }

    #[test]
    fn copular_be_is_not_judged() {
        // "the rock is heavy" has no action verb -> nothing to check
        assert!(check(&["the", "rock", "is", "heavy"], vec![Determiner, NounSg, VerbBe, Adjective]).is_none());
    }

    #[test]
    fn unknown_subject_is_not_guessed() {
        // pronoun "it sleeps" -> subject field unknown -> no opinion
        let r = check(&["it", "sleeps"], vec![PronounSubj, VerbSg]).unwrap();
        assert!(r.plausible);
    }

    #[test]
    fn edible_object_is_required_for_eat() {
        // "the man eats a car" — a car is not edible.
        let r = check(
            &["the", "man", "eats", "a", "car"],
            vec![Determiner, NounSg, VerbSg, Determiner, NounSg],
        )
        .unwrap();
        assert!(!r.plausible);
        assert!(r.violations.iter().any(|v| v.contains("edible")));
    }

    #[test]
    fn sensible_objects_pass_selectional_checks() {
        // food, plant, and animal objects are all edible / rideable as expected
        for (words, tags) in [
            (vec!["the", "cow", "eats", "grass"], vec![Determiner, NounSg, VerbSg, NounSg]),
            (vec!["the", "man", "eats", "an", "apple"], vec![Determiner, NounSg, VerbSg, Determiner, NounSg]),
            (vec!["she", "rides", "a", "horse"], vec![PronounSubj, VerbSg, Determiner, NounSg]),
            (vec!["the", "child", "drinks", "the", "milk"], vec![Determiner, NounSg, VerbSg, Determiner, NounSg]),
        ] {
            let r = check(&words, tags).unwrap();
            assert!(r.plausible, "{:?} should be plausible: {:?}", words, r.violations);
        }
    }

    #[test]
    fn unrideable_and_undrinkable_objects_are_flagged() {
        let r = check(
            &["she", "rides", "the", "table"],
            vec![PronounSubj, VerbSg, Determiner, NounSg],
        )
        .unwrap();
        assert!(!r.plausible && r.violations.iter().any(|v| v.contains("rideable")));

        let r = check(
            &["the", "child", "drinks", "the", "table"],
            vec![Determiner, NounSg, VerbSg, Determiner, NounSg],
        )
        .unwrap();
        assert!(!r.plausible && r.violations.iter().any(|v| v.contains("drinkable")));
    }

    #[test]
    fn marry_requires_a_person() {
        // present 3sg "marries" and past "married" must both lemmatize to marry
        let r = check(
            &["she", "marries", "a", "car"],
            vec![PronounSubj, VerbSg, Determiner, NounSg],
        )
        .unwrap();
        assert!(!r.plausible && r.violations.iter().any(|v| v.contains("a person")));
        let r = check(
            &["the", "woman", "married", "a", "doctor"],
            vec![Determiner, NounSg, VerbPast, Determiner, NounSg],
        )
        .unwrap();
        assert!(r.plausible, "marrying a doctor is fine: {:?}", r.violations);
    }

    #[test]
    fn read_and_write_require_text() {
        // "she reads a book" — book is Text now.
        let r = check(
            &["she", "reads", "a", "book"],
            vec![PronounSubj, VerbSg, Determiner, NounSg],
        )
        .unwrap();
        assert!(r.plausible, "reading a book is fine: {:?}", r.violations);
        // "she reads a car" — a car is not readable.
        let r = check(
            &["she", "reads", "a", "car"],
            vec![PronounSubj, VerbSg, Determiner, NounSg],
        )
        .unwrap();
        assert!(!r.plausible && r.violations.iter().any(|v| v.contains("readable")));
        // "the author writes a letter" — letter is Text.
        let r = check(
            &["the", "author", "writes", "a", "letter"],
            vec![Determiner, NounSg, VerbSg, Determiner, NounSg],
        )
        .unwrap();
        assert!(r.plausible, "writing a letter is fine: {:?}", r.violations);
    }

    #[test]
    fn drink_now_requires_a_liquid_not_just_food() {
        // Liquids split out of Food: solid food is no longer drinkable.
        let r = check(
            &["the", "child", "drinks", "an", "apple"],
            vec![Determiner, NounSg, VerbSg, Determiner, NounSg],
        )
        .unwrap();
        assert!(!r.plausible && r.violations.iter().any(|v| v.contains("drinkable")));
        // ...but a true liquid passes, and is still edible for "eat".
        let r = check(
            &["the", "child", "drinks", "the", "juice"],
            vec![Determiner, NounSg, VerbSg, Determiner, NounSg],
        )
        .unwrap();
        assert!(r.plausible, "juice is drinkable: {:?}", r.violations);
    }

    #[test]
    fn sentient_object_verbs_require_a_person_or_animal() {
        // "she persuades the table" — you persuade someone, not a piece of
        // furniture.
        let r = check(
            &["she", "persuades", "the", "table"],
            vec![PronounSubj, VerbSg, Determiner, NounSg],
        )
        .unwrap();
        assert!(!r.plausible && r.violations.iter().any(|v| v.contains("someone")),
            "persuading a table should be flagged: {:?}", r.violations);

        // "he bribed a rock" — past tense lemmatizes to bribe; a rock isn't sentient.
        let r = check(
            &["he", "bribed", "a", "rock"],
            vec![PronounSubj, VerbPast, Determiner, NounSg],
        )
        .unwrap();
        assert!(!r.plausible && r.violations.iter().any(|v| v.contains("someone")),
            "bribing a rock should be flagged: {:?}", r.violations);

        // A person or an animal object is fine.
        for (words, tags) in [
            (vec!["she", "persuades", "the", "doctor"], vec![PronounSubj, VerbSg, Determiner, NounSg]),
            (vec!["the", "boy", "scolds", "the", "dog"], vec![Determiner, NounSg, VerbSg, Determiner, NounSg]),
        ] {
            let r = check(&words, tags).unwrap();
            assert!(r.plausible, "{:?} should be fine: {:?}", words, r.violations);
        }
    }

    #[test]
    fn coordinated_objects_are_each_checked() {
        // "the man eats a cake and a wrench" — the cake is edible, but the second
        // conjunct (wrench) is an artifact, so the pairing is flagged.
        let r = check(
            &["the", "man", "eats", "a", "cake", "and", "a", "wrench"],
            vec![Determiner, NounSg, VerbSg, Determiner, NounSg, Conjunction, Determiner, NounSg],
        )
        .unwrap();
        assert!(!r.plausible && r.violations.iter().any(|v| v.contains("wrench") && v.contains("edible")),
            "the inedible conjunct must be flagged: {:?}", r.violations);

        // Two sensible conjuncts draw no violation.
        let r = check(
            &["the", "man", "eats", "rice", "and", "an", "apple"],
            vec![Determiner, NounSg, VerbSg, NounSg, Conjunction, Determiner, NounSg],
        )
        .unwrap();
        assert!(r.plausible, "two edible conjuncts are fine: {:?}", r.violations);

        // VP coordination is not object coordination: "eats rice and sleeps" —
        // "sleeps" is a verb, never treated as an eaten object.
        let r = check(
            &["the", "man", "eats", "rice", "and", "sleeps"],
            vec![Determiner, NounSg, VerbSg, NounSg, Conjunction, VerbSg],
        )
        .unwrap();
        assert!(r.plausible, "a coordinated VP must not be read as an object: {:?}", r.violations);
    }

    #[test]
    fn oblique_noun_behind_preposition_is_not_the_object() {
        // "the man eats at the restaurant" — restaurant is oblique, not eaten.
        let r = check(
            &["the", "man", "eats", "at", "the", "restaurant"],
            vec![Determiner, NounSg, VerbSg, Preposition, Determiner, NounSg],
        )
        .unwrap();
        assert!(r.plausible, "oblique object must not be flagged: {:?}", r.violations);
    }

    #[test]
    fn artifact_subjects_are_now_covered() {
        // The Artifact field was empty before the vocabulary expansion, so these
        // used to get "no opinion". Now they are correctly flagged.
        for noun in ["table", "computer", "chair", "engine"] {
            let r = check(&["the", noun, "thinks"], vec![Determiner, NounSg, VerbSg])
                .unwrap_or_else(|| panic!("{noun} produced no verdict"));
            assert!(!r.plausible, "'the {noun} thinks' should be implausible");
        }
    }

    #[test]
    fn cooking_requires_food() {
        // "the chef cooks a hammer" — a hammer isn't food.
        let r = check(
            &["the", "chef", "cooks", "a", "hammer"],
            vec![Determiner, NounSg, VerbSg, Determiner, NounSg],
        )
        .unwrap();
        assert!(!r.plausible && r.violations.iter().any(|v| v.contains("food")));
        // "the chef bakes the bread" is fine.
        let r = check(
            &["the", "chef", "bakes", "the", "bread"],
            vec![Determiner, NounSg, VerbSg, Determiner, NounSg],
        )
        .unwrap();
        assert!(r.plausible, "baking bread is fine: {:?}", r.violations);
    }

    #[test]
    fn attributive_taste_adjective_requires_edible() {
        // "a delicious car" — a car is not edible.
        let r = check(
            &["a", "delicious", "car"],
            vec![Determiner, Adjective, NounSg],
        )
        .unwrap();
        assert!(!r.plausible && r.violations.iter().any(|v| v.contains("edible")));
        // "a delicious cake" is fine (and stacked adjectives are tolerated).
        let r = check(
            &["a", "delicious", "warm", "cake"],
            vec![Determiner, Adjective, Adjective, NounSg],
        )
        .unwrap();
        assert!(r.plausible, "a delicious warm cake is fine: {:?}", r.violations);
    }

    #[test]
    fn predicative_life_adjective_requires_a_living_thing() {
        // "the rock is hungry" — a rock can't be hungry. No action verb here, so
        // the verdict comes purely from the adjective check.
        let r = check(
            &["the", "rock", "is", "hungry"],
            vec![Determiner, NounSg, VerbBe, Adjective],
        )
        .unwrap();
        assert!(!r.plausible && r.violations.iter().any(|v| v.contains("alive")));
        // "the dog is hungry" is fine.
        let r = check(
            &["the", "dog", "is", "hungry"],
            vec![Determiner, NounSg, VerbBe, Adjective],
        )
        .unwrap();
        assert!(r.plausible, "a hungry dog is fine: {:?}", r.violations);
    }

    #[test]
    fn possessor_noun_is_not_the_subject_head() {
        // "the rock's owner sleeps" — the owner sleeps, not the rock.
        let r = check(
            &["the", "rock", "'s", "owner", "sleeps"],
            vec![Determiner, NounSg, Apostrophe, NounSg, VerbSg],
        )
        .unwrap();
        assert!(r.plausible, "possessor must not be judged: {:?}", r.violations);
    }

    #[test]
    fn negated_predication_is_not_flagged() {
        // "the rock never sleeps" denies the act — coherent (and true).
        let r = check(
            &["the", "rock", "never", "sleeps"],
            vec![Determiner, NounSg, Adverb, VerbSg],
        )
        .unwrap();
        assert!(r.plausible, "negation must waive the check: {:?}", r.violations);
    }

    #[test]
    fn human_only_verbs_reject_animals_and_inanimates() {
        // "the dog votes" — voting takes a person, not just an animate.
        let r = check(&["the", "dog", "votes"], vec![Determiner, NounSg, VerbSg]).unwrap();
        assert!(!r.plausible && r.violations[0].contains("person"));
        // "the rock marries" — previously drew no opinion (marry wasn't an
        // animate verb); now flagged by the human tier.
        let r = check(&["the", "rock", "marries"], vec![Determiner, NounSg, VerbSg]).unwrap();
        assert!(!r.plausible && r.violations[0].contains("person"));
        // "the woman votes" is fine.
        let r = check(&["the", "woman", "votes"], vec![Determiner, NounSg, VerbSg]).unwrap();
        assert!(r.plausible, "a woman voting is fine: {:?}", r.violations);
    }

    #[test]
    fn linking_verb_predicative_adjective_is_judged() {
        // "the car seems hungry" — same restriction as "the car is hungry".
        let r = check(
            &["the", "car", "seems", "hungry"],
            vec![Determiner, NounSg, VerbSg, Adjective],
        )
        .unwrap();
        assert!(!r.plausible && r.violations.iter().any(|v| v.contains("alive")));
        // "the cake tastes delicious" — taste's linking use takes an inanimate
        // subject, and cake is edible: fully plausible.
        let r = check(
            &["the", "cake", "tastes", "delicious"],
            vec![Determiner, NounSg, VerbSg, Adjective],
        )
        .unwrap();
        assert!(r.plausible, "a delicious-tasting cake is fine: {:?}", r.violations);
    }

    #[test]
    fn geminated_inflections_lemmatize() {
        // "swigged" -> swig (drink class): a table is not drinkable.
        let r = check(
            &["he", "swigged", "the", "table"],
            vec![PronounSubj, VerbPast, Determiner, NounSg],
        )
        .unwrap();
        assert!(!r.plausible && r.violations.iter().any(|v| v.contains("drinkable")));
    }

    #[test]
    fn batch2_vocabulary_is_now_covered() {
        // Occupations are people: a valid sentient agent, and subject to the
        // human-only verb tier just like any person.
        let r = check(&["the", "carpenter", "votes"], vec![Determiner, NounSg, VerbSg]).unwrap();
        assert!(r.plausible, "a carpenter voting is fine: {:?}", r.violations);

        // Newly-mapped artifacts (instrument, tool, furniture) can't perform a
        // sentient act, and aren't edible.
        for noun in ["violin", "chisel", "wardrobe"] {
            let r = check(&["the", noun, "thinks"], vec![Determiner, NounSg, VerbSg])
                .unwrap_or_else(|| panic!("'the {noun} thinks' produced no verdict"));
            assert!(!r.plausible, "'the {noun} thinks' should be implausible");
        }
        let r = check(
            &["the", "dog", "eats", "a", "trumpet"],
            vec![Determiner, NounSg, VerbSg, Determiner, NounSg],
        )
        .unwrap();
        assert!(!r.plausible && r.violations.iter().any(|v| v.contains("edible")));

        // A newly-mapped clothing item / furniture piece can't be delicious.
        let r = check(&["a", "delicious", "tuxedo"], vec![Determiner, Adjective, NounSg]).unwrap();
        assert!(!r.plausible && r.violations.iter().any(|v| v.contains("edible")));
    }

    #[test]
    fn taxonomy_flags_inanimate_subject_the_field_map_missed() {
        // "wrench" isn't in the SemanticField map nor (necessarily) the animacy
        // registry, but the taxonomy knows wrench → tool → artifact → inanimate,
        // so a sentience verb is now flagged.
        let r = check(&["the", "wrench", "thinks"], vec![Determiner, NounSg, VerbSg]).unwrap();
        assert!(!r.plausible, "an inanimate wrench can't think: {:?}", r.violations);
        // ...while a taxonomy-known animal stays plausible (no false positive).
        let r = check(&["the", "chimpanzee", "sleeps"], vec![Determiner, NounSg, VerbSg]).unwrap();
        assert!(r.plausible, "a chimpanzee sleeping is fine: {:?}", r.violations);
    }

    #[test]
    fn taxonomy_extends_human_only_verb_tier_to_unmapped_animals() {
        // "chimpanzee" need not be in the Animal field for the human-only tier to
        // reject it: is_a(chimpanzee, animal) && !is_a(_, human) drives the flag.
        let r = check(&["the", "chimpanzee", "votes"], vec![Determiner, NounSg, VerbSg]).unwrap();
        assert!(!r.plausible && r.violations[0].contains("person"));
    }

    #[test]
    fn taxonomy_flags_inedible_object_the_field_map_missed() {
        // "wrench" → tool → artifact: concrete and not edible, so flagged even
        // though the field map has no entry for it.
        let r = check(
            &["the", "man", "eats", "a", "wrench"],
            vec![Determiner, NounSg, VerbSg, Determiner, NounSg],
        )
        .unwrap();
        assert!(!r.plausible && r.violations.iter().any(|v| v.contains("edible")));
        // Plural objects singularize for the lookup too: "wrenches" → wrench.
        let r = check(
            &["the", "man", "eats", "wrenches"],
            vec![Determiner, NounSg, VerbSg, NounPl],
        )
        .unwrap();
        assert!(!r.plausible && r.violations.iter().any(|v| v.contains("edible")));
    }

    #[test]
    fn taxonomy_rescues_sensible_object_the_field_map_missed() {
        // "trout" is-a fish is-a animal → edible; should NOT be flagged for "eat"
        // even if the field map never classified it.
        let r = check(
            &["the", "bear", "eats", "a", "trout"],
            vec![Determiner, NounSg, VerbSg, Determiner, NounSg],
        )
        .unwrap();
        assert!(r.plausible, "a bear eating a trout is fine: {:?}", r.violations);
    }

    #[test]
    fn taxonomy_flags_inedible_adjective_target() {
        // "a delicious wrench" — wrench is-a artifact, not edible.
        let r = check(&["a", "delicious", "wrench"], vec![Determiner, Adjective, NounSg]).unwrap();
        assert!(!r.plausible && r.violations.iter().any(|v| v.contains("edible")));
    }

    #[test]
    fn derived_food_domain_feeds_selectional_checks() {
        // The thesaurus food domain is now derived into SemanticField::Food, so
        // foods that were Unknown before (croissant, mango, ...) drive the
        // object/adjective selectional checks. These cases all relied on "no
        // opinion" before the derivation and now produce real verdicts.

        // "eats a croissant" — croissant is edible: fine.
        let r = check(
            &["the", "man", "eats", "a", "croissant"],
            vec![Determiner, NounSg, VerbSg, Determiner, NounSg],
        )
        .unwrap();
        assert!(r.plausible, "eating a croissant is fine: {:?}", r.violations);

        // "drinks a croissant" — a croissant is solid food, not a liquid.
        let r = check(
            &["the", "man", "drinks", "a", "croissant"],
            vec![Determiner, NounSg, VerbSg, Determiner, NounSg],
        )
        .unwrap();
        assert!(!r.plausible && r.violations.iter().any(|v| v.contains("drinkable")));

        // A derived beverage (latte) is reclassified Food → Liquid, so drinking
        // it is fine.
        let r = check(
            &["she", "drinks", "a", "latte"],
            vec![PronounSubj, VerbSg, Determiner, NounSg],
        )
        .unwrap();
        assert!(r.plausible, "drinking a latte is fine: {:?}", r.violations);

        // A taste adjective confirms an edible mango.
        let r = check(&["a", "delicious", "mango"], vec![Determiner, Adjective, NounSg]).unwrap();
        assert!(r.plausible, "a delicious mango is fine: {:?}", r.violations);

        // ...and rejects a non-food: a sushi is edible, a wrench is not.
        let r = check(
            &["the", "man", "eats", "a", "wrench"],
            vec![Determiner, NounSg, VerbSg, Determiner, NounSg],
        )
        .unwrap();
        assert!(!r.plausible && r.violations.iter().any(|v| v.contains("edible")));
    }

    #[test]
    fn unrestricted_adjective_on_copula_still_draws_no_opinion() {
        // "the rock is heavy" — "heavy" isn't a restricted adjective and there is
        // no action verb, so there is nothing to judge.
        assert!(check(
            &["the", "rock", "is", "heavy"],
            vec![Determiner, NounSg, VerbBe, Adjective],
        )
        .is_none());
    }

    #[test]
    fn institutional_subjects_perform_human_acts() {
        // Collectives act through their human members: a company hiring, a
        // committee voting, a government deciding are all fine even though the
        // nouns are grammatically inanimate.
        for (subj, verb, vtag) in [
            ("company", "hired", VerbPast),
            ("committee", "votes", VerbSg),
            ("government", "decided", VerbPast),
        ] {
            let r = check(&["the", subj, verb], vec![Determiner, NounSg, vtag]).unwrap();
            assert!(r.plausible, "the {subj} {verb}: {:?}", r.violations);
        }
        // Plurals are covered too ("companies", "committees").
        let r = check(&["companies", "hired"], vec![NounPl, VerbPast]).unwrap();
        assert!(r.plausible, "companies hiring is fine: {:?}", r.violations);
        // A genuine inanimate object is still flagged for the same verb.
        let r = check(&["the", "rock", "votes"], vec![Determiner, NounSg, VerbSg]).unwrap();
        assert!(!r.plausible, "a rock still can't vote");
    }

    #[test]
    fn emotion_adjective_requires_a_sentient_subject() {
        // Manufactured objects can't feel emotions.
        for noun in ["chair", "car", "table"] {
            let r = check(&["the", noun, "is", "happy"],
                vec![Determiner, NounSg, VerbBe, Adjective])
                .unwrap_or_else(|| panic!("'the {noun} is happy' produced no verdict"));
            assert!(!r.plausible && r.violations.iter().any(|v| v.contains("sentient")),
                "'the {noun} is happy' should be implausible: {:?}", r.violations);
        }
        // A person or animal feeling an emotion is fine.
        let r = check(&["the", "man", "is", "happy"],
            vec![Determiner, NounSg, VerbBe, Adjective]).unwrap();
        assert!(r.plausible, "a happy man is fine: {:?}", r.violations);
        let r = check(&["the", "dog", "is", "afraid"],
            vec![Determiner, NounSg, VerbBe, Adjective]).unwrap();
        assert!(r.plausible, "an afraid dog is fine: {:?}", r.violations);
    }

    #[test]
    fn gestation_adjective_requires_a_living_thing() {
        // Manufactured objects can't gestate.
        for noun in ["car", "table", "engine"] {
            let r = check(&["the", noun, "is", "pregnant"],
                vec![Determiner, NounSg, VerbBe, Adjective])
                .unwrap_or_else(|| panic!("'the {noun} is pregnant' produced no verdict"));
            assert!(!r.plausible && r.violations.iter().any(|v| v.contains("bear young")),
                "'the {noun} is pregnant' should be implausible: {:?}", r.violations);
        }
        // An animal or person bearing young is fine, attributive or predicative.
        let r = check(&["a", "pregnant", "cat"], vec![Determiner, Adjective, NounSg]).unwrap();
        assert!(r.plausible, "a pregnant cat is fine: {:?}", r.violations);
        let r = check(&["the", "woman", "is", "pregnant"],
            vec![Determiner, NounSg, VerbBe, Adjective]).unwrap();
        assert!(r.plausible, "a pregnant woman is fine: {:?}", r.violations);
    }

    #[test]
    fn extinct_adjective_requires_a_species() {
        // A concrete artifact is not the kind of thing that goes extinct.
        let r = check(&["the", "chair", "is", "extinct"],
            vec![Determiner, NounSg, VerbBe, Adjective]).unwrap();
        assert!(!r.plausible && r.violations.iter().any(|v| v.contains("species")),
            "'the chair is extinct' should be implausible: {:?}", r.violations);
        // An organism going extinct is fine (an animal is an allowed kind); the
        // geological sense ("an extinct volcano") is exempt; and an organism the
        // taxonomy never classified simply draws no opinion. None of these is
        // flagged with a species violation.
        for (words, tags) in [
            (vec!["the", "frog", "is", "extinct"], vec![Determiner, NounSg, VerbBe, Adjective]),
            (vec!["an", "extinct", "volcano"], vec![Determiner, Adjective, NounSg]),
            (vec!["the", "dinosaur", "is", "extinct"], vec![Determiner, NounSg, VerbBe, Adjective]),
        ] {
            if let Some(r) = check(&words, tags) {
                assert!(r.plausible && !r.violations.iter().any(|v| v.contains("species")),
                    "{:?} must not be flagged: {:?}", words, r.violations);
            }
        }
    }

    #[test]
    fn emotion_adjective_tolerates_conventional_metaphor() {
        // Nature/weather/body nouns are exempt — "the angry sea", "a sad face"
        // are conventional, not errors. They draw no opinion (or are plausible).
        for noun in ["sea", "sky", "face"] {
            if let Some(r) = check(&["the", noun, "is", "angry"],
                vec![Determiner, NounSg, VerbBe, Adjective])
            {
                assert!(r.plausible, "'the {noun} is angry' must not be flagged: {:?}",
                    r.violations);
            }
        }
    }

    #[test]
    fn second_clause_predication_is_judged() {
        // "the man sleeps because the rock thinks" — only the first clause used
        // to be checked; the anomalous second clause must be flagged now.
        let r = check(
            &["the", "man", "sleeps", "because", "the", "rock", "thinks"],
            vec![Determiner, NounSg, VerbSg, Conjunction, Determiner, NounSg, VerbSg],
        )
        .unwrap();
        assert!(!r.plausible && r.violations[0].contains("rock"), "{:?}", r.violations);
    }

    #[test]
    fn embedded_subject_claims_its_own_verb() {
        // "the story he loves is old" — "he" loves; the story must not be
        // paired with the relative clause's verb.
        let r = check(
            &["the", "story", "he", "loves", "is", "old"],
            vec![Determiner, NounSg, PronounSg3, VerbSg, VerbBe, Adjective],
        );
        if let Some(r) = r {
            assert!(r.plausible, "head noun must not claim the relative's verb: {:?}",
                r.violations);
        }
    }

    #[test]
    fn existential_inverted_subject_is_judged() {
        // "there live the free rocks" — the subject follows the verb; it must
        // still satisfy the verb's animacy requirement.
        let r = check(
            &["there", "live", "the", "free", "rocks"],
            vec![Adverb, VerbPl, Determiner, Adjective, NounPl],
        )
        .unwrap();
        assert!(!r.plausible && r.violations[0].contains("rocks"), "{:?}", r.violations);
        // A sensible existential subject passes.
        let r = check(
            &["there", "live", "three", "dogs"],
            vec![Adverb, VerbPl, Number, NounPl],
        )
        .unwrap();
        assert!(r.plausible, "animate existential subject is fine: {:?}", r.violations);
    }

    #[test]
    fn negated_existential_is_waived() {
        // "there never lived the rocks" denies the act — coherent.
        let r = check(
            &["there", "never", "lived", "the", "rocks"],
            vec![Adverb, Adverb, VerbPast, Determiner, NounPl],
        );
        if let Some(r) = r {
            assert!(r.plausible, "negated existential must be waived: {:?}", r.violations);
        }
    }

    #[test]
    fn vp_coordination_shares_the_subject() {
        // "the rock gleams and sleeps" — the second conjunct has no subject of
        // its own; it borrows the first clause's and is judged against it.
        let r = check(
            &["the", "rock", "gleams", "and", "sleeps"],
            vec![Determiner, NounSg, VerbSg, Conjunction, VerbSg],
        )
        .unwrap();
        assert!(!r.plausible && r.violations[0].contains("sleep"), "{:?}", r.violations);
    }

    #[test]
    fn oblique_noun_is_not_the_subject_head() {
        // "the owner of the rock sleeps" — the owner sleeps; the PP-internal
        // rock must not claim the verb.
        let r = check(
            &["the", "owner", "of", "the", "rock", "sleeps"],
            vec![Determiner, NounSg, Preposition, Determiner, NounSg, VerbSg],
        )
        .unwrap();
        assert!(r.plausible, "oblique noun must not be the subject: {:?}", r.violations);
    }

    #[test]
    fn passive_subject_is_the_patient_not_the_agent() {
        // "the story is told" — a passive participle takes no agent check; the
        // extended lemma table ("told" → tell) must not turn this into a
        // violation.
        let r = check(
            &["the", "story", "is", "told"],
            vec![Determiner, NounSg, VerbBe, VerbPast],
        );
        if let Some(r) = r {
            assert!(r.plausible, "passive subject is a patient: {:?}", r.violations);
        }
        // A coordinated participle sharing the auxiliary is passive too.
        let r = check(
            &["the", "bread", "is", "baked", "and", "eaten"],
            vec![Determiner, NounSg, VerbBe, VerbPast, Conjunction, VerbPast],
        );
        if let Some(r) = r {
            assert!(r.plausible, "shared-aux passive conjunct: {:?}", r.violations);
        }
    }

    #[test]
    fn perfect_participle_is_an_agent_predication() {
        // "the rock has eaten" — a perfect keeps its agent subject, so the
        // participle lemma ("eaten" → eat) drives the animacy check.
        let r = check(
            &["the", "rock", "has", "eaten"],
            vec![Determiner, NounSg, Auxiliary, VerbPast],
        )
        .unwrap();
        assert!(!r.plausible && r.violations[0].contains("eat"), "{:?}", r.violations);
    }
}