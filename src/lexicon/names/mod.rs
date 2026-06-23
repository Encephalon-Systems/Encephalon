// src/lexicon/names/ - Proper-noun (name) lexicon.
//
// Registers people, places, and a handful of organisations/months as
// `WordType::ProperNoun` so the engine stops tagging them Unknown and can treat
// them as bare singular noun-phrase subjects (see `slot_accepts` and the
// agreement walk in src/lexicon/mod.rs).
//
// The list is two-sourced (the design the user asked for):
//   1. a CURATED base of common English given names, surnames, world places, and
//      months — general enough to read arbitrary prose; and
//   2. names HARVESTED from this repo's own `history_files/` Markdown corpus
//      (civil-rights figures, Holocaust figures/persecutors, the places and
//      people they involve) so the corpus actually validates further.
//
// Tokens are single lowercase words because the validator lowercases the whole
// sentence before tagging. A name that is ALSO an ordinary word ("king", "brown",
// "march", "may", "baker") keeps its existing reading primary — the ProperNoun
// type is only *added*, never made primary — so a bare common noun never becomes
// a valid subject by accident. Genuinely-novel tokens ("himmler", "atlanta")
// resolve to ProperNoun outright.

use super::{Lexicon, WordType};

/// Common English given names.
const GIVEN_NAMES: &[&str] = &[
    "james", "john", "robert", "michael", "william", "david", "richard", "joseph",
    "thomas", "charles", "christopher", "daniel", "matthew", "anthony", "donald",
    "mark", "paul", "steven", "andrew", "kenneth", "george", "edward", "brian",
    "ronald", "timothy", "jason", "jeffrey", "gary", "ryan", "nicholas", "eric",
    "stephen", "jacob", "larry", "frank", "scott", "justin", "henry", "samuel",
    "benjamin", "gregory", "alexander", "patrick", "jack", "dennis", "jerry",
    "mary", "patricia", "jennifer", "linda", "elizabeth", "barbara", "susan",
    "jessica", "sarah", "karen", "nancy", "lisa", "margaret", "betty", "sandra",
    "ashley", "dorothy", "kimberly", "emily", "donna", "michelle", "carol", "amanda",
    "helen", "anna", "rose", "rosa", "ella", "grace", "ruth", "alice", "julia",
    "frederick", "harriet", "solomon", "josiah", "sojourner", "malcolm", "medgar",
    "thurgood", "bayard", "fannie", "ellen", "frances", "marsha", "sylvia", "harvey",
    "oskar", "raoul", "witold", "irena", "miep", "chiune", "magnus", "mordecai",
    "heinrich", "ernst", "erich", "adolf", "abraham", "martin", "coretta", "anne",
    "nelson", "winston", "albert", "isaac", "leonardo", "amelia", "eleanor",
    "luther",
];

/// Common surnames (general base plus corpus figures and persecutors).
const SURNAMES: &[&str] = &[
    "smith", "johnson", "williams", "brown", "jones", "garcia", "miller", "davis",
    "rodriguez", "martinez", "hernandez", "lopez", "gonzalez", "wilson", "anderson",
    "thomas", "taylor", "moore", "jackson", "martin", "lee", "thompson", "white",
    "harris", "clark", "lewis", "walker", "hall", "allen", "young", "king", "wright",
    "scott", "green", "baker", "adams", "nelson", "carter", "mitchell", "roberts",
    "douglass", "tubman", "jacobs", "delany", "northup", "henson", "garnet", "harper",
    "randolph", "rustin", "hamer", "evers", "parks", "marshall", "milk", "kameny",
    "gittings", "rivera", "smalls", "still", "craft", "cary", "shadd", "wells",
    "schindler", "wallenberg", "pilecki", "sendler", "gies", "sugihara", "hirschfeld",
    "anielewicz", "himmler", "heydrich", "hitler", "eichmann", "heines", "eicke",
    "rodenberg", "freisler", "meisinger", "schmidt", "fehling", "schiewek", "fritsch",
    "lincoln", "kennedy", "washington", "gandhi", "mandela", "churchill", "einstein",
    "obama", "roosevelt", "truth",
];

/// Places: countries, US states, and major cities (general base plus corpus).
const PLACES: &[&str] = &[
    // Countries
    "america", "germany", "england", "france", "poland", "russia", "china", "japan",
    "italy", "spain", "canada", "mexico", "india", "brazil", "egypt", "greece",
    "ireland", "scotland", "africa", "europe", "asia", "austria", "hungary",
    // US states / regions
    "alabama", "georgia", "mississippi", "tennessee", "virginia", "carolina",
    "louisiana", "florida", "texas", "california", "kansas", "missouri", "kentucky",
    "maryland", "ohio", "michigan", "illinois", "massachusetts",
    // Cities / sites
    "atlanta", "montgomery", "selma", "memphis", "birmingham", "washington",
    "berlin", "warsaw", "vienna", "munich", "london", "paris", "rome", "moscow",
    "york", "boston", "chicago", "detroit", "auschwitz", "dachau", "treblinka",
    "buchenwald", "amsterdam", "krakow",
    // Additional sites harvested from the history_files corpus.
    "argentina", "philadelphia", "israel", "breslau", "weimar", "stadelheim",
    "wannsee",
];

/// Months (proper nouns in English).
const MONTHS: &[&str] = &[
    "january", "february", "march", "april", "may", "june",
    "july", "august", "september", "october", "november", "december",
];

/// Additional person-name tokens harvested from the `history_files/` corpus
/// subjects (civil-rights figures, Holocaust perpetrators, US presidents and
/// segregationists) whose given/middle/surname tokens were not yet registered.
/// Tokens that are also ordinary words ("ray", "till", "box", "bull") gain
/// ProperNoun only as a secondary type, so their common reading stays primary.
const CORPUS_FIGURES: &[&str] = &[
    "ann", "beckwith", "bedford", "booth", "box", "bryant", "bull", "byron",
    "calhoun", "carl", "chaney", "connor", "earl", "edgar", "edmund", "emmett",
    "forrest", "fritz", "goodman", "hans", "heinz", "highland", "hoover",
    "jefferson", "josef", "karl", "killen", "lou", "lyndon", "milam", "nathan",
    "philip", "ray", "reinhard", "roger", "rohm", "roland", "roy", "schwerner",
    "taney", "theodor", "till", "wallace", "walter", "watkins", "wilkes",
    "woodrow",
];

/// Register every curated/harvested name as a `ProperNoun`. A name already known
/// to the lexicon (e.g. "king", "march", "may") gains ProperNoun only as a
/// secondary type, so its primary reading is untouched. Returns the number of
/// distinct tokens that carry a ProperNoun reading afterwards.
pub fn load_names(lexicon: &mut Lexicon) {
    let groups: [&[&str]; 5] = [GIVEN_NAMES, SURNAMES, PLACES, MONTHS, CORPUS_FIGURES];
    for group in groups {
        for &name in group {
            // Don't stack duplicate ProperNoun tags when a token appears in more
            // than one list (e.g. "martin"/"thomas" as both given and surname).
            if !lexicon.has_type(name, &WordType::ProperNoun) {
                lexicon.add_word(name, WordType::ProperNoun);
            }
        }
    }
    let count = lexicon.list_words_by_type(&WordType::ProperNoun).len();
    println!("✓ Loaded {} proper names", count);
}
