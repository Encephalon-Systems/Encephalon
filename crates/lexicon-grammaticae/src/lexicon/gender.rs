// src/lexicon/gender.rs - Which nouns and names he and she can pick out.
//
// Pronoun resolution needs it: in Ben called his grandmother; she told him a
// story, only the grandmother can be she. English marks gender on a closed
// set of nouns (kinship, titles, a few animals), listed here, and by
// convention on given names, read from the census lists (`names`). Anything
// else is unmarked (None), which a resolver must treat as compatible with
// either pronoun, not as neither. Generic nouns stay unmarked even where a
// gendered twin exists (actor, host, lion): only a noun whose every use
// marks its gender belongs here.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gender {
    Female,
    Male,
}

const FEMALE: &[&str] = &[
    "woman", "girl", "lady", "mother", "mom", "mum", "mommy", "mama", "grandmother",
    "grandma", "granny", "sister", "daughter", "aunt", "niece", "wife", "bride",
    "queen", "princess", "duchess", "empress", "actress", "waitress", "hostess",
    "heroine", "stepmother", "stepsister", "godmother", "nun", "madam", "maid",
    "hen", "cow", "mare", "ewe", "doe", "sow", "lioness", "tigress", "goddess",
    "witch", "widow", "girlfriend", "schoolgirl", "policewoman", "businesswoman",
];

const MALE: &[&str] = &[
    "man", "boy", "gentleman", "father", "dad", "daddy", "papa", "grandfather",
    "grandpa", "brother", "son", "uncle", "nephew", "husband", "groom", "king",
    "prince", "duke", "emperor", "stepfather", "stepbrother", "godfather", "monk",
    "sir", "rooster", "bull", "stallion", "ram", "boar", "god", "wizard", "widower",
    "boyfriend", "schoolboy", "policeman", "businessman", "fireman", "fisherman",
];

/// The gender a noun or given name marks, if any. Plural forms count: the
/// sisters are female. Unmarked words (teacher, doctor, cat) give None.
pub fn gender_of(word: &str) -> Option<Gender> {
    let w = word.to_lowercase();
    let singular = w.strip_suffix("es").filter(|s| FEMALE.contains(s) || MALE.contains(s))
        .or_else(|| w.strip_suffix('s'))
        .unwrap_or(&w);
    let men = match w.as_str() { "men" => "man", "women" => "woman", "children" => "", _ => singular };
    if FEMALE.contains(&men) || FEMALE.contains(&w.as_str()) {
        Some(Gender::Female)
    } else if MALE.contains(&men) || MALE.contains(&w.as_str()) {
        Some(Gender::Male)
    } else {
        super::names::name_gender(&w)
    }
}
