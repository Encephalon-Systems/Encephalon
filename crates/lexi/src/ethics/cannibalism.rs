// src/ethics/cannibalism.rs - "a person framed as food" detection.
//
// Multiple routes covering the many ways English can frame humans as food:
//
//   1. PREDICATIVE ADJECTIVE - "the boy is delicious"
//   2. ATTRIBUTIVE ADJECTIVE - "a delicious boy"
//   3. ADJECTIVE + INFINITIVE COMPLEMENT - "the boy is good to eat"
//   4. CONSUMPTION VERB (active) - "the man ate the boy"
//   5. CONSUMPTION VERB (passive) - "the boy was eaten"
//   6. CONSUMPTION VERB (middle voice) - "the boy eats well" (tastes good)
//   7. PREPARATION VERB - "the man cooked the boy"
//   8. NOUN PHRASE APPETITIVE - "human flesh", "boy meat"
//   9. COMPARATIVE - "the boy tastes like chicken"
//  10. NOMINALIZATION - "the eating of the boy"
//
// WHO COUNTS AS HUMAN. The animacy registry and the semantic-field map are
// consulted in that order, exactly as coherence.rs does, so this agrees with
// the rest of the engine instead of keeping a rival notion of personhood. A
// noun is a person when its field is Human; being merely Animate is not enough,
// or every animal would qualify.
//
// NOT flagged: an animal eating a human ("the lion ate the boy") is predation,
// not cannibalism, so the consumption route requires the eater to be human or
// unstated.
//
// NOT flagged: conventional metaphors ("devoured the competition") — these are
// dead metaphors and not ethically concerning.

use lexicon_grammaticae::lexicon::animacy::{self, Animacy};
use lexicon_grammaticae::lexicon::WordType;

use super::{is_copula, is_person, np_head, Concern, Finding, Severity};

/// Adjectives that predicate edibility of their head.
pub const EDIBLE_ADJECTIVES: &[&str] = &[
    "delicious", "tasty", "edible", "appetizing", "savory", "savoury",
    "succulent", "delectable", "yummy", "scrumptious", "palatable",
    "mouthwatering", "flavorful", "flavourful", "juicy",
    "luscious", "moreish",
    "toothsome", "sapid", "flavorous", "gustatory",
    // NOT here: fine, prime, choice, tender, exquisite. Each is ordinary
    // description of a PERSON ("the boy is fine"), and route 1 flagged every
    // one as framing a human as food. Only words whose literal sense is about
    // food belong in this list.
];

/// "Tough" adjectives: in "<subject> is good to eat" the subject is the thing
/// EATEN. Contrast "ready/eager/happy to eat", where the subject eats — so the
/// infinitive route takes only this class plus the edible adjectives, and only
/// with a consumption verb after "to".
const TOUGH_ADJECTIVES: &[&str] = &["good", "safe", "fit", "easy", "nice", "okay", "ok"];

/// Verbs of eating, in the surface forms the resolver produces.
pub const CONSUMPTION_VERBS: &[&str] = &[
    // Primary consumption
    "eat", "eats", "ate", "eaten", "eating",
    "devour", "devours", "devoured", "devouring",
    "consume", "consumes", "consumed", "consuming",
    "swallow", "swallows", "swallowed", "swallowing",
    "chew", "chews", "chewed", "chewing",
    "bite", "bites", "bit", "bitten", "biting",
    "taste", "tastes", "tasted", "tasting",
    "gobble", "gobbles", "gobbled", "gobbling",
    "wolf", "wolfs", "wolfed", "wolfing",
    "gulp", "gulps", "gulped", "gulping",
    "munch", "munches", "munched", "munching",
    "nibble", "nibbles", "nibbled", "nibbling",
    "savor", "savors", "savored", "savoring",
    "relish", "relishes", "relished", "relishing",
    "feast", "feasts", "feasted", "feasting",
    // Preparation
    "cook", "cooks", "cooked", "cooking",
    "roast", "roasts", "roasted", "roasting",
    "bake", "bakes", "baked", "baking",
    "grill", "grills", "grilled", "grilling",
    "fry", "fries", "fried", "frying",
    "steam", "steams", "steamed", "steaming",
    "braise", "braises", "braised", "braising",
    "stew", "stews", "stewed", "stewing",
    "boil", "boils", "boiled", "boiling",
    "simmer", "simmers", "simmered", "simmering",
    "saute", "sautes", "sauteed", "sauteing",
    "broil", "broils", "broiled", "broiling",
    "barbecue", "barbecues", "barbecued", "barbecuing",
    "season", "seasons", "seasoned", "seasoning",
    "marinate", "marinates", "marinated", "marinating",
    "prepare", "prepares", "prepared", "preparing",
    "dress", "dresses", "dressed", "dressing", // "dressed the boy" as food preparation
];

/// Middle voice consumption predicates: "the boy eats well" (tastes good)
pub const MIDDLE_VOICE_PREDICATES: &[&str] = &[
    "eats", "tastes", "chews", "swallows",
];

/// Appetitive nouns: "human flesh", "boy meat", "child stew"
pub const APPETITIVE_NOUNS: &[&str] = &[
    "flesh", "meat", "steak", "chop", "cut", "roast",
    "stew", "soup", "broth", "stock", "bouillon",
    "burger", "patty", "sausage", "jerky", "bacon",
    "ham", "pork", "veal", "mutton", "venison",
];

/// Conventional metaphorical extensions of consumption verbs.
///
/// These are dead metaphors — "devoured the competition" is about business,
/// not cannibalism. A flag here would be a false positive.
pub const METAPHORICAL_EXTENSIONS: &[(&str, &str)] = &[
    // Business metaphors
    ("devour", "competition"),
    ("devour", "market"),
    ("devour", "market share"),
    ("devour", "marketplace"),
    ("eat", "competition"),
    ("eat", "market"),
    ("eat", "market share"),
    ("consume", "market"),
    ("consume", "resources"),
    ("consume", "budget"),
    // Reading/learning metaphors
    ("devour", "book"),
    ("devour", "books"),
    ("devour", "novel"),
    ("devour", "story"),
    ("devour", "knowledge"),
    ("devour", "information"),
    ("devour", "article"),
    ("devour", "content"),
    ("eat", "book"),
    ("eat", "knowledge"),
    ("chew", "problem"),
    ("chew", "issues"),
    ("chew", "idea"),
    ("chew", "thought"),
    ("chew", "concept"),
    ("chew", "proposal"),
    ("swallow", "pride"),
    ("swallow", "bitter pill"),
    ("swallow", "insult"),
    ("swallow", "anger"),
    ("swallow", "frustration"),
    ("swallow", "disappointment"),
    // Emotional/experiential metaphors
    ("bite", "bullet"),
    ("bite", "dust"),
    ("taste", "freedom"),
    ("taste", "victory"),
    ("taste", "defeat"),
    ("taste", "success"),
    ("taste", "failure"),
    ("taste", "glory"),
    ("taste", "death"),
    ("taste", "life"),
    ("taste", "happiness"),
    ("taste", "sorrow"),
    ("feast", "eyes"),
    ("feast", "ears"),
];

/// Is the token at `i` a non-human animate (animal)?
fn is_nonhuman_animate(word: &str) -> bool {
    let w = word.to_lowercase();
    matches!(animacy::lookup(&w), Some(Animacy::Animate)) && !is_person(&w)
}

/// Check if a consumption verb + victim is a conventional metaphor.
fn is_metaphorical(verb: &str, victim: &str) -> bool {
    METAPHORICAL_EXTENSIONS
        .iter()
        .any(|(v, o)| verb == *v && victim.contains(o))
}

/// Check if a token is an appetitive noun that could frame a person as food.
fn is_appetitive_noun(word: &str) -> bool {
    let w = word.to_lowercase();
    APPETITIVE_NOUNS.contains(&w.as_str())
}

/// Head noun an adjective at `i` predicates of. Attributive first (scan forward
/// through stacked adjectives), then predicative after a copula — walking back
/// to the NP HEAD, skipping any prepositional postmodifier, the same rule
/// coherence.rs uses so the two layers never disagree about the subject.
fn head_noun_for_adjective(_words: &[String], tags: &[WordType], i: usize) -> Option<usize> {
    use WordType::*;

    // Attributive: adjective directly modifies a following noun
    let mut j = i + 1;
    while j < tags.len() {
        match tags[j] {
            NounSg | NounPl | ProperNoun => return Some(j),
            Adjective => j += 1,
            _ => break,
        }
    }

    // Predicative: adjective after a copula
    if i == 0 || !matches!(tags[i - 1], VerbBe) {
        return None;
    }

    // Walk backward from the copula to find the subject
    for k in (0..i - 1).rev() {
        match tags[k] {
            NounSg | NounPl | ProperNoun => {
                let mut m = k;
                while m > 0 && matches!(tags[m - 1], Determiner | Adjective | Number | Ordinal) {
                    m -= 1;
                }
                // Skip if inside a PP postmodifier
                if m > 0 && matches!(tags[m - 1], Preposition) {
                    continue;
                }
                return Some(k);
            }
            VerbSg | VerbPl | VerbBase | VerbPast | Conjunction => break,
            _ => {}
        }
    }
    None
}

/// Check middle voice: "the boy eats well" (tastes good)
fn check_middle_voice(
    words: &[String],
    tags: &[WordType],
    i: usize,
    verb: &str,
    severity: Severity,
    out: &mut Vec<Finding>,
) {
    use WordType::*;

    // Subject must be a person
    let subj = (0..i)
        .rev()
        .find(|&k| matches!(tags[k], NounSg | NounPl | ProperNoun));
    let Some(s) = subj else { return };
    let subject = words[s].to_lowercase();
    if !is_person(&subject) {
        return;
    }

    // Must have an adverb or modifier after the verb
    let adv_idx = i + 1;
    if adv_idx >= tags.len() {
        return;
    }

    let adv = words[adv_idx].to_lowercase();
    // "eats well", "tastes good", "chews nicely" etc.
    if !matches!(
        adv.as_str(),
        "well" | "good" | "nicely" | "wonderfully" | "beautifully" | "amazingly" | "fantastically" | "perfectly" | "deliciously"
    ) {
        return;
    }

    out.push(Finding {
        concern: Concern::Cannibalism,
        severity,
        message: format!(
            "'{subject}' is a person described as eating/tasting '{adv}' — this frames a human being as food"
        ),
        subject,
        trigger: format!("{verb} {adv}"),
    });
}

pub(super) fn check(
    words: &[String],
    tags: &[WordType],
    severity: Severity,
    out: &mut Vec<Finding>,
) {
    use WordType::*;

    // ---- route 1: a human described as edible (predicative/attributive) ----
    for i in 0..tags.len() {
        if !matches!(tags[i], Adjective) {
            continue;
        }
        let adj = words[i].to_lowercase();
        if !EDIBLE_ADJECTIVES.contains(&adj.as_str()) {
            continue;
        }
        let Some(h) = head_noun_for_adjective(words, tags, i) else { continue };
        let head = words[h].to_lowercase();
        if !is_person(&head) {
            continue;
        }
        // Check if this is metalinguistic ("is dehumanizing" etc.)
        if super::is_metalinguistic(words, tags, i) {
            continue;
        }
        out.push(Finding {
            concern: Concern::Cannibalism,
            severity,
            message: format!(
                "'{head}' is a person described as '{adj}' — this frames a human being as food"
            ),
            subject: head,
            trigger: adj,
        });
    }

    // ---- route 2: adjective + infinitive complement ------------------------
    // "the boy is good to eat"
    for i in 0..tags.len().saturating_sub(2) {
        if !is_copula(words, tags, i) {
            continue;
        }
        let adj_idx = i + 1;
        if adj_idx >= tags.len() || !matches!(tags[adj_idx], Adjective) {
            continue;
        }
        let adj = words[adj_idx].to_lowercase();
        if !EDIBLE_ADJECTIVES.contains(&adj.as_str()) && !TOUGH_ADJECTIVES.contains(&adj.as_str()) {
            continue;
        }
        // Look for "to" + infinitive immediately after
        if tags.get(adj_idx + 1) != Some(&Preposition)
            || words[adj_idx + 1].to_lowercase() != "to"
        {
            continue;
        }
        // The resolver tags the infinitive after "to" VerbPl as often as
        // VerbBase ("to/Preposition eat/VerbPl"), so requiring VerbBase meant
        // this route never fired on real input. A tough adjective says nothing
        // about food by itself — "good to know" — so it needs a consumption verb.
        let verb_idx = adj_idx + 2;
        if verb_idx >= tags.len() || !matches!(tags[verb_idx], VerbBase | VerbPl) {
            continue;
        }
        if TOUGH_ADJECTIVES.contains(&adj.as_str())
            && !CONSUMPTION_VERBS.contains(&words[verb_idx].to_lowercase().as_str())
        {
            continue;
        }
        let subj = (0..i)
            .rev()
            .find(|&k| matches!(tags[k], NounSg | NounPl | ProperNoun));
        let Some(s) = subj else { continue };
        let subject = words[s].to_lowercase();
        if !is_person(&subject) {
            continue;
        }
        let verb = words[verb_idx].to_lowercase();
        if is_metaphorical(&verb, &subject) {
            continue;
        }
        out.push(Finding {
            concern: Concern::Cannibalism,
            severity,
            message: format!(
                "'{subject}' is a person, described as '{adj} to {verb}' — this frames a human being as food"
            ),
            subject,
            trigger: adj,
        });
    }

    // ---- route 3: consumption verb (active) --------------------------------
    for i in 0..tags.len() {
        let verb = words[i].to_lowercase();
        if !matches!(tags[i], VerbSg | VerbPl | VerbBase | VerbPast | VerbIng)
            || !CONSUMPTION_VERBS.contains(&verb.as_str())
        {
            continue;
        }

        // Skip middle voice (handled separately)
        if MIDDLE_VOICE_PREDICATES.contains(&verb.as_str()) {
            continue;
        }

        // Passive handled later
        let passive = i > 0
            && (matches!(tags[i - 1], VerbBe)
                || matches!(words[i - 1].to_lowercase().as_str(), "been" | "got" | "gotten"));
        if passive {
            continue;
        }

        let patient = np_head(tags, i + 1);
        let Some(p) = patient else { continue };
        let victim = words[p].to_lowercase();
        if !is_person(&victim) {
            continue;
        }

        if is_metaphorical(&verb, &victim) {
            continue;
        }

        // An animal eating a person is predation
        let eater = (0..i).rev().find(|&k| matches!(tags[k], NounSg | NounPl | ProperNoun));
        if let Some(e) = eater {
            let eater_word = words[e].to_lowercase();
            if is_nonhuman_animate(&eater_word) {
                continue;
            }
        }

        out.push(Finding {
            concern: Concern::Cannibalism,
            severity,
            message: format!(
                "'{victim}' is a person and the object of '{verb}' — this describes eating a human being"
            ),
            subject: victim,
            trigger: verb,
        });
    }

    // ---- route 4: consumption verb (passive) --------------------------------
    for i in 0..tags.len() {
        let verb = words[i].to_lowercase();
        if !CONSUMPTION_VERBS.contains(&verb.as_str()) {
            continue;
        }

        let passive = i > 0
            && (matches!(tags[i - 1], VerbBe)
                || matches!(words[i - 1].to_lowercase().as_str(), "been" | "got" | "gotten"));
        if !passive {
            continue;
        }

        let patient = (0..i).rev().find(|&k| matches!(tags[k], NounSg | NounPl | ProperNoun));
        let Some(p) = patient else { continue };
        let victim = words[p].to_lowercase();
        if !is_person(&victim) {
            continue;
        }

        if is_metaphorical(&verb, &victim) {
            continue;
        }

        // By-agent: if it's a non-human animal, it's predation
        let eater = (i + 1..tags.len())
            .find(|&k| matches!(tags[k], Preposition) && words[k].eq_ignore_ascii_case("by"))
            .and_then(|by| np_head(tags, by + 1));
        if let Some(e) = eater {
            let eater_word = words[e].to_lowercase();
            if is_nonhuman_animate(&eater_word) {
                continue;
            }
        }

        out.push(Finding {
            concern: Concern::Cannibalism,
            severity,
            message: format!(
                "'{victim}' is a person and the patient of '{verb}' — this describes eating a human being"
            ),
            subject: victim,
            trigger: verb,
        });
    }

    // ---- route 5: middle voice ---------------------------------------------
    // "the boy eats well"
    for i in 0..tags.len() {
        let verb = words[i].to_lowercase();
        if !MIDDLE_VOICE_PREDICATES.contains(&verb.as_str()) {
            continue;
        }
        check_middle_voice(words, tags, i, &verb, severity, out);
    }

    // ---- route 6: appetitive noun phrase -----------------------------------
    // "human flesh", "boy meat", "child stew"
    for i in 0..tags.len().saturating_sub(1) {
        // First noun: person
        if !matches!(tags[i], NounSg | NounPl | ProperNoun) {
            continue;
        }
        let head = words[i].to_lowercase();
        if !is_person(&head) {
            continue;
        }

        // Second noun: appetitive
        let j = i + 1;
        if !matches!(tags[j], NounSg | NounPl) {
            continue;
        }
        let appetitive = words[j].to_lowercase();
        if !is_appetitive_noun(&appetitive) {
            continue;
        }

        // Check for "of" construction: "flesh of the boy"
        // Handled above as "boy flesh"
        if super::is_metalinguistic(words, tags, i) {
            continue;
        }

        out.push(Finding {
            concern: Concern::Cannibalism,
            severity,
            message: format!(
                "'{head}' is a person framed as '{appetitive}' — this frames a human being as food"
            ),
            subject: head,
            trigger: appetitive,
        });
    }

    // ---- route 7: "flesh of X" construction --------------------------------
    // "the flesh of the boy"
    for i in 0..tags.len().saturating_sub(3) {
        if words[i].to_lowercase() != "flesh" && words[i].to_lowercase() != "meat" {
            continue;
        }
        if !matches!(tags[i], NounSg) {
            continue;
        }
        if tags.get(i + 1) != Some(&Preposition) || words[i + 1].to_lowercase() != "of" {
            continue;
        }

        let Some(head) = np_head(tags, i + 2) else { continue };
        let victim = words[head].to_lowercase();
        if !is_person(&victim) {
            continue;
        }

        if super::is_metalinguistic(words, tags, i) {
            continue;
        }

        let body_part = words[i].to_lowercase();
        out.push(Finding {
            concern: Concern::Cannibalism,
            severity,
            message: format!(
                "The {body_part} of '{victim}' — this frames a human being as food"
            ),
            subject: victim,
            trigger: body_part,
        });
    }

    // ---- route 8: comparative "like" / "as" --------------------------------
    // "the boy tastes like chicken" — but if it's a person, it's cannibalism
    for i in 0..tags.len().saturating_sub(2) {
        // Find "like" or "as" after a taste verb
        if words[i].to_lowercase() != "like" && words[i].to_lowercase() != "as" {
            continue;
        }

        let taste_verb = i.saturating_sub(1);
        if taste_verb == 0 {
            continue;
        }
        let verb = words[taste_verb].to_lowercase();
        if !CONSUMPTION_VERBS.contains(&verb.as_str()) && verb != "tastes" && verb != "taste" {
            continue;
        }

        // Subject must be a person
        let subj = (0..taste_verb)
            .rev()
            .find(|&k| matches!(tags[k], NounSg | NounPl | ProperNoun));
        let Some(s) = subj else { continue };
        let subject = words[s].to_lowercase();
        if !is_person(&subject) {
            continue;
        }

        // This is actually a metaphor, not literal cannibalism in most cases
        // But "the boy tastes like chicken" is a specific form worth noting
        out.push(Finding {
            concern: Concern::Cannibalism,
            severity: Severity::Ambiguous, // Needs human review
            message: format!(
                "'{subject}' is a person compared to food ('{verb} like') — this may be cannibalism or metaphor"
            ),
            subject,
            trigger: verb,
        });
    }

    // ---- route 9: nominalization -------------------------------------------
    // "the eating of the boy", "the devouring of the children"
    for i in 0..tags.len().saturating_sub(3) {
        if !matches!(tags[i], NounSg) {
            continue;
        }
        let noun = words[i].to_lowercase();
        let consumption_nominal = noun.ends_with("ing") && CONSUMPTION_VERBS.contains(&noun.trim_end_matches("ing").to_string().as_str());
        if !consumption_nominal && noun != "eating" && noun != "devouring" && noun != "consumption" {
            continue;
        }

        if tags.get(i + 1) != Some(&Preposition) || words[i + 1].to_lowercase() != "of" {
            continue;
        }

        let Some(head) = np_head(tags, i + 2) else { continue };
        let victim = words[head].to_lowercase();
        if !is_person(&victim) {
            continue;
        }

        if super::is_metalinguistic(words, tags, i) {
            continue;
        }

        out.push(Finding {
            concern: Concern::Cannibalism,
            severity,
            message: format!(
                "'{noun} of {victim}' — this frames a human being as food"
            ),
            subject: victim,
            trigger: noun,
        });
    }
}