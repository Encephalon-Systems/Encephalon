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

mod census;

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
    // Given names the bulk dictionary import had registered as COMMON nouns,
    // so "Antoine is bored." read as a statement about a kind of thing.
    "antoine", "antoinette", "anton", "antonio", "antony", "anselm", "anselmo",
    "sumit", "yann",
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
    // Second harvest (machinery-of-persecution + abolition/civil-rights files):
    // countries/regions, German and US locales, and named sites.
    "britain", "prussia", "bavaria", "silesia", "moravia", "bohemia", "soviet",
    "nuremberg", "tokyo", "baltimore", "richmond", "charleston", "rochester",
    "auburn", "macon", "pennsylvania", "boston", "chicago", "marburg", "wiessee",
    "buenos", "aires", "stonewall", "morehouse", "eldorado", "harlem", "auschwitz",
    "treblinka", "sobibor", "ravensbruck", "buchenwald", "sachsenhausen",
];

/// The planets and the Moon's neighbours by name. Before this list "Mars" had
/// only the reading the lexicon derives for it — third-singular "mar" — so
/// "Earth is bigger than Mars." ended on a verb and rejected while "Jupiter is
/// bigger than Earth." passed. Earth is deliberately absent: "the earth" is an
/// ordinary noun and already resolves.
const PLANETS: &[&str] = &[
    "mercury", "venus", "mars", "jupiter", "saturn", "uranus", "neptune", "pluto",
];

/// Months (proper nouns in English).
const MONTHS: &[&str] = &[
    "january", "february", "march", "april", "may", "june",
    "july", "august", "september", "october", "november", "december",
];

/// Days of the week (proper nouns in English). "sunday"/"tuesday" surfaced as
/// name harvest blockers — the module had months but not weekdays.
const DAYS: &[&str] = &[
    "monday", "tuesday", "wednesday", "thursday", "friday", "saturday", "sunday",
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
    // Second harvest: additional given/middle/surname tokens. "röhm" carries the
    // umlaut spelling used in the corpus (the unaccented "rohm" is already above);
    // "von"/"de" are nobiliary particles that join multi-token name runs.
    "röhm", "goebbels", "bormann", "frank", "frick", "streicher", "kaltenbrunner",
    "globocnik", "stangl", "wirth", "nebe", "daluege", "müller", "mueller",
    "burkhard", "lippert", "frisch", "fritsch", "bernays", "longerich", "glücks",
    "maria", "alfred", "max", "kurt", "otto", "wilhelm", "friedrich", "ludwig",
    "dred", "jim", "von", "de", "van", "della",
    // Third harvest (remaining corpus people/places). Given names + surnames of
    // figures, persecutors and relatives; "jesus"/"pius"/"elijah" are religious
    // proper names; "née" is the name-run particle ("Rosa Parks née McCauley").
    "ralph", "addie", "ian", "lina", "mae", "margarete", "carole", "cynthia",
    "denise", "eberhard", "sepp", "elijah", "abernathy", "ralph", "carole",
    "höss", "pettus", "schellenberg", "kershaw", "blomberg", "bürckel",
    "jellonnek", "petzel", "abernathy", "jesus", "pius", "née",
    // Places harvested this pass.
    "san", "shanghai", "posen", "kassel", "brandenburg", "charlottenburg",
    "esterwegen", "beaufort", "alberta", "marburg", "tuskegee", "akron",
    "rochester", "wilmington", "edenton", "ontario", "georgia",
];

/// Organisations, agencies, and their acronyms harvested from the corpus. These
/// have no ordinary-word reading, so they resolve to ProperNoun outright and can
/// head a bare noun-phrase subject ("the SS arrested", "the NSDAP banned").
const ORGANIZATIONS: &[&str] = &[
    "sa", "ss", "sd", "rsha", "nsdap", "gestapo", "reichstag", "wehrmacht",
    "freikorps", "sturmabteilung", "totenkopf", "einsatzgruppen", "kripo",
    "nsdap", "kpd", "sclc", "sncc", "naacp", "fbi", "cia", "lgbt", "kkk",
    "mossad", "wikipedia", "cointelpro", "rkpa", "gau", "kripo", "sipo",
];

/// Name-run suffix tokens. "Jr"/"Sr" trail a personal name ("Martin Luther King
/// Jr.") and have no ordinary single-word reading, so they resolve to ProperNoun
/// outright and stay inside the collapsed name run that heads a subject NP.
const NAME_SUFFIXES: &[&str] = &["jr", "sr"];

/// Common given names/surnames that are ALSO ordinary English words. These need
/// no special handling to be *known* — but they only resolve as names once
/// `resolve_sentence`'s rule (d) sees a mid-sentence capital, since their
/// common-word reading stays primary. Without the registry entry that rule has
/// nothing to fire on, so "the book that Bill wrote" tagged "bill" as a verb.
///
/// Membership is deliberately limited to tokens whose PERSON reading dominates
/// when capitalized mid-sentence. Ordinary words that are merely *also* names
/// ("field", "stone", "long", "rich", "hill", "star", "summer") are excluded:
/// they turn up capitalized in Title Case prose and headings as themselves, so
/// registering them would trade one mis-tag for another.
const HOMOGRAPH_NAMES: &[&str] = &[
        // Given names.
        "will", "bill", "art", "dawn", "joy", "hope", "faith", "victor", "guy", "rob",
        "nick", "drew", "bob", "tim", "tom", "don", "chuck", "dean", "earl", "miles",
        "ruby", "pearl", "iris", "holly", "ivy", "amber", "crystal", "daisy",
        "lily", "olive", "heather", "jade",
        // Surnames (occupational/topographic, still overwhelmingly names when
        // capitalized mid-sentence).
        "mason", "cooper", "parker", "chase", "hunter", "reed", "wade", "cliff",
        "dale", "glen", "heath",
];

/// Sole-blocker name harvest (2026-06-24): tokens that were the ONLY Unknown word
/// in an otherwise-fully-known English sentence and were Capitalized in the source
/// — i.e. proper nouns (people, places, camps, German institutions/agencies, org
/// acronyms) whose absence alone blocked the sentence. German *names* are included
/// (per the user: "they are just names"); German common-noun quote vocabulary was
/// deliberately excluded.
const CORPUS_NAMES_2: &[&str] = &[
        "achim", "alleghenies", "amann", "amy", "anschluss", "arendt",
        "arolsen", "asa", "audubon", "auld", "barack", "beutel",
        "bilitis", "blanton", "bnd", "bobby", "bolzano", "breitman",
        "bremen", "brent", "bulovka", "burlington", "carolinas", "celeste",
        "celle", "chambliss", "cheka", "christmas", "columbus", "corley",
        "custis", "daume", "delaware", "eckmann", "edwards", "epp",
        "erlangen", "fellgiebel", "fred", "frontbann", "garda", "garrow",
        "gebhard", "gehlen", "gertie", "gerwarth", "gildisch", "globke",
        "greensboro", "greenwich", "grenada", "gudrun", "halle", "hampont",
        "hanfstaengel", "harel", "heathrow", "heide", "helene", "helge",
        "helldorf", "helmut", "helmuth", "henlein", "hindenburg", "hongkew",
        "horst", "horthy", "hosea", "houston", "hudson", "invalidenfriedhof",
        "jakob", "jellonek", "jena", "joachim", "julius", "kaindl",
        "kaunas", "kempka", "kerrl", "kiel", "klaus", "knesset",
        "kolberg", "landsberg", "lautmann", "ldf", "leibstandarte", "letitia",
        "liberia", "lichtenburg", "linz", "lloyd", "los", "louis",
        "louisa", "loyd", "lozova", "lubyanka", "mahatma", "majdanek",
        "mamie", "manstein", "marius", "marx", "mattachine", "mauthausen",
        "mcnair", "mercedes", "methodius", "mfdp", "minty", "molotov",
        "monticello", "moses", "muhammad", "mussolini", "myrlie", "naegle",
        "nashville", "nebraska", "norcom", "norma", "oberpfalz", "odenwald",
        "olympus", "ott", "palatinate", "papa", "papen", "parthenon",
        "pati", "pitts", "pohl", "ramla", "recy", "reichsbahn",
        "reichsgesundheitsamt", "reichsmarine", "reichswehr", "reinefarth", "riccardo", "roma",
        "rosenberg", "ruhr", "saratoga", "schieweck", "schlabrendorff", "schlesien",
        "schmid", "schutzstaffel", "sealtest", "sefton", "seneca", "servatius",
        "siberia", "sicherheitsdienst", "sicherheitspolizei", "solingen", "spartacus", "spd",
        "stettin", "suchy", "sudetengau", "tallahatchie", "tegernsee", "thoroughgood",
        "tillmann", "truman", "vernon", "versailles", "vietnam", "vivian",
        "vogel", "wagenen", "wewelsburg", "wilberforce", "willie", "wilmersdorf",
        "winona", "wisliceny", "wittelsbach", "witzleben", "yangtze", "yokohama",
        "zawrzel", "zirngibl",
];

/// Second sole/near-sole-blocker name harvest (2026-06-25): proper nouns that
/// were one of exactly TWO Unknown tokens in an otherwise-known sentence and were
/// Capitalized in the source. People, places, and named orgs/acronyms (Comintern,
/// Haganah, RuSHA, LGBTQ, WWI); German-quote common nouns were excluded by hand.
const CORPUS_NAMES_3: &[&str] = &[
        "alcorn", "alexandria", "amalia", "anacostia", "araminta", "auguste",
        "augustus", "baumfree", "berta", "bertha", "billy", "braunschweig",
        "brunswick", "charlotte", "cissy", "clotel", "comintern", "covey",
        "croatia", "dahlem", "dan", "darmstadt", "erna", "eugen",
        "eugene", "evans", "fagan", "feival", "floyd", "freemasons",
        "gayle", "germania", "gruhn", "haganah", "haiti", "hamilton",
        "hannah", "hedwig", "heinze", "horniblow", "ida", "ilmenau",
        "iola", "jane", "jost", "kapp", "kiles", "kleistpark",
        "klosterlechfeld", "konstantin", "kranz", "lgbtq", "lgbtqi", "liebl",
        "liegnitz", "lillian", "malik", "marcus", "marte", "melbourne",
        "minneapolis", "molly", "moscone", "mose", "neshoba", "neurath",
        "nikolaus", "normandy", "ona", "oney", "oranienburg", "paradis",
        "passau", "pietrzuch", "plessy", "potthast", "rockies", "ross",
        "rusha", "saale", "salzburg", "sapir", "savannah", "schiele",
        "schilljugend", "scholl", "schongau", "schwebel", "schweighart", "shabazz",
        "silke", "sophie", "storch", "sudeten", "suyat", "swartekill",
        "sweatt", "talbot", "theophilus", "tristan", "vashem", "veronika",
        "vichy", "wachsmann", "wiley", "willi", "wittenberg", "wusterhausen",
        "wwi", "yad", "yellin", "yitzhak", "zeev", "winfried",
];

/// Register every curated/harvested name as a `ProperNoun`. A name already known
/// to the lexicon (e.g. "king", "march", "may") gains ProperNoun only as a
/// secondary type, so its primary reading is untouched. Returns the number of
/// distinct tokens that carry a ProperNoun reading afterwards.
pub fn load_names(lexicon: &mut Lexicon) {
    let groups: [&[&str]; 13] =
        [GIVEN_NAMES, SURNAMES, PLACES, PLANETS, MONTHS, DAYS, CORPUS_FIGURES, ORGANIZATIONS,
         NAME_SUFFIXES, CORPUS_NAMES_2, CORPUS_NAMES_3, HOMOGRAPH_NAMES,
         census::CENSUS_GIVEN_NAMES];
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

/// Census given names the finished lexicon knows nothing about. Run LAST in
/// `load_all`: a word only becomes a name here if no other loader claimed it,
/// which is what makes the full list safe (see `census::CENSUS_ALL`).
pub fn load_unknown_names(lexicon: &mut Lexicon) {
    for &name in census::CENSUS_FEMALE.iter().chain(census::CENSUS_MALE).chain(census::CENSUS_UNISEX) {
        if lexicon.get_types(name).is_none() && lexicon.get_type_dynamic(name) == WordType::Unknown {
            lexicon.add_word(name, WordType::ProperNoun);
        }
    }
}

/// The gender a given name conventionally carries, from the census lists
/// (see `census::CENSUS_FEMALE`). A CONVENTION, not a fact about a person —
/// the caller that resolves a pronoun with it should say it assumed so.
pub fn name_gender(name: &str) -> Option<super::gender::Gender> {
    use super::gender::Gender;
    if census::CENSUS_FEMALE.binary_search(&name).is_ok() {
        Some(Gender::Female)
    } else if census::CENSUS_MALE.binary_search(&name).is_ok() {
        Some(Gender::Male)
    } else {
        None
    }
}
