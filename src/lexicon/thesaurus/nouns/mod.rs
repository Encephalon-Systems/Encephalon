// src/lexicon/thesaurus/nouns/mod.rs - Noun dictionary/thesaurus data.
//
// General high-frequency nouns live in `general()` below. More specialized
// vocabulary is organized as a taxonomic tree of submodules (living_things,
// inanimate) whose entries() are concatenated here.

use crate::lexicon::thesaurus::{noun, WordSense};

mod living_things;
mod inanimate;
mod health;
mod body;
mod transport;
mod occupations;
mod tools;
mod buildings;
mod household;
mod music;
mod sports;
mod commerce;
mod law_government;
mod education;
mod technology;
mod clothing;
mod furniture;
mod animals;
mod food;
mod nature;
mod objects;
mod places;
mod abstractions;
mod people;

pub(super) fn entries() -> Vec<(&'static str, WordSense)> {
    let mut v = general();
    v.extend(living_things::entries());
    v.extend(inanimate::entries());
    v.extend(health::entries());
    v.extend(body::entries());
    v.extend(transport::entries());
    v.extend(occupations::entries());
    v.extend(tools::entries());
    v.extend(buildings::entries());
    v.extend(household::entries());
    v.extend(music::entries());
    v.extend(sports::entries());
    v.extend(commerce::entries());
    v.extend(law_government::entries());
    v.extend(education::entries());
    v.extend(technology::entries());
    v.extend(clothing::entries());
    v.extend(furniture::entries());
    v.extend(animals::entries());
    v.extend(food::entries());
    v.extend(nature::entries());
    v.extend(objects::entries());
    v.extend(places::entries());
    v.extend(abstractions::entries());
    v.extend(people::entries());
    v
}

/// Every headword in the noun thesaurus, in load order. Used by the POS noun
/// loader to fill tagging gaps: a noun the dictionary defines should also be
/// taggable as a noun, with no second word list to maintain.
pub(crate) fn headwords() -> Vec<&'static str> {
    entries().into_iter().map(|(w, _)| w).collect()
}

/// The taxonomic category of a noun-thesaurus domain module. This is the
/// thesaurus's own vocabulary; `semantics` translates it into a `SemanticField`.
/// It exists so the semantic-field map can be *derived* from the thesaurus tree
/// instead of hand-mirrored, which is what keeps the two from drifting apart.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum NounCategory {
    Animal,
    Plant,
    Human,
    Tool,
    Building,
    Artifact,
    Clothing,
    Body,
    Food,
}

/// Every noun that lives in a *single-category* domain module, paired with that
/// category. Heterogeneous modules (general, transport, music, commerce, law,
/// education, technology, sports, health, chemistry, geology) are intentionally
/// excluded — their entries mix fields, so they stay in the hand-curated map.
///
/// Because this is computed from the same `entries()` the dictionary serves, a
/// noun added to any of these modules is classified automatically: there is no
/// second list to update.
pub(crate) fn categorized_nouns() -> Vec<(&'static str, NounCategory)> {
    use NounCategory::*;
    let mut v: Vec<(&'static str, NounCategory)> = Vec::new();
    let mut push = |entries: Vec<(&'static str, WordSense)>, cat: NounCategory| {
        v.extend(entries.into_iter().map(|(w, _)| (w, cat)));
    };
    push(occupations::entries(), Human);
    push(people::entries(), Human);
    push(tools::entries(), Tool);
    push(buildings::entries(), Building);
    push(household::entries(), Artifact);
    push(furniture::entries(), Artifact);
    push(clothing::entries(), Clothing);
    push(body::entries(), Body);
    // food.rs is a single-domain module: every entry is a food or drink. The
    // beverages within it are re-classified to SemanticField::Liquid by the
    // hand-curated override layer in `semantics`, so "drink" can require a
    // liquid while "eat" accepts both.
    push(food::entries(), Food);
    drop(push);
    v.extend(living_things::categorized_nouns());
    v
}

fn general() -> Vec<(&'static str, WordSense)> {
    vec![
        // ── People ───────────────────────────────────────────────────────────
        ("child", noun("a young human being below the age of puberty",
            &["kid", "youngster", "youth", "minor", "infant"],
            &["adult", "grown-up"])),
        ("man", noun("an adult human male",
            &["gentleman", "male", "fellow", "guy"],
            &["woman", "female"])),
        ("woman", noun("an adult human female",
            &["lady", "female", "gal"],
            &["man", "male"])),
        ("friend", noun("a person with whom one has a bond of affection",
            &["companion", "comrade", "ally", "pal", "buddy"],
            &["enemy", "foe", "rival"])),
        ("enemy", noun("a person actively opposed or hostile to another",
            &["foe", "adversary", "opponent", "rival"],
            &["friend", "ally", "companion"])),
        ("teacher", noun("a person who teaches, especially in a school",
            &["instructor", "educator", "tutor", "mentor"],
            &["student", "pupil"])),
        ("student", noun("a person who is studying at a school or college",
            &["pupil", "learner", "scholar", "trainee"],
            &["teacher", "instructor"])),
        ("doctor", noun("a person qualified to practice medicine",
            &["physician", "medic", "practitioner"],
            &["patient"])),
        ("leader", noun("the person who leads or commands a group",
            &["chief", "head", "commander", "director", "boss"],
            &["follower", "subordinate"])),

        // ── Places ───────────────────────────────────────────────────────────
        ("house", noun("a building for human habitation",
            &["home", "dwelling", "residence", "abode", "household"],
            &[])),
        ("home", noun("the place where one lives permanently",
            &["house", "residence", "dwelling", "abode"],
            &[])),
        ("city", noun("a large town",
            &["metropolis", "municipality", "town", "urban center"],
            &["countryside", "village"])),
        ("road", noun("a wide way leading from one place to another",
            &["street", "route", "path", "avenue", "highway"],
            &[])),
        ("country", noun("a nation with its own government and territory",
            &["nation", "state", "land", "realm"],
            &[])),

        // ── Objects ──────────────────────────────────────────────────────────
        ("car", noun("a road vehicle powered by an engine",
            &["automobile", "vehicle", "motorcar", "auto"],
            &[])),
        ("book", noun("a written or printed work of pages bound together",
            &["volume", "text", "tome", "publication"],
            &[])),
        ("gift", noun("a thing given willingly to someone without payment",
            &["present", "donation", "offering", "contribution"],
            &[])),
        ("job", noun("a paid position of regular employment",
            &["work", "occupation", "profession", "position", "career"],
            &[])),
        ("idea", noun("a thought or suggestion about a possible course of action",
            &["thought", "notion", "concept", "plan", "suggestion"],
            &[])),
        ("problem", noun("a matter regarded as difficult to deal with",
            &["issue", "difficulty", "trouble", "dilemma", "obstacle"],
            &["solution", "answer"])),
        ("answer", noun("a thing said or written in reaction to a question",
            &["reply", "response", "solution", "resolution"],
            &["question", "query"])),
        ("mistake", noun("an act or judgment that is misguided or wrong",
            &["error", "blunder", "slip", "fault", "oversight"],
            &[])),

        // ── Abstract qualities ───────────────────────────────────────────────
        ("happiness", noun("the state of being happy",
            &["joy", "gladness", "delight", "contentment", "bliss"],
            &["sadness", "sorrow", "misery"])),
        ("fear", noun("an unpleasant emotion caused by threat of danger",
            &["fright", "dread", "terror", "alarm", "panic"],
            &["courage", "calm", "confidence"])),
        ("anger", noun("a strong feeling of annoyance or hostility",
            &["rage", "fury", "wrath", "irritation", "outrage"],
            &["calm", "peace", "serenity"])),
        ("courage", noun("the ability to do something that frightens one",
            &["bravery", "valor", "nerve", "boldness", "fortitude"],
            &["cowardice", "fear", "timidity"])),
        ("beginning", noun("the point in time at which something starts",
            &["start", "outset", "onset", "commencement", "origin"],
            &["end", "conclusion", "finish"])),
        ("end", noun("the final part of something",
            &["conclusion", "finish", "close", "termination", "finale"],
            &["beginning", "start", "outset"])),
        ("truth", noun("that which is in accordance with fact or reality",
            &["fact", "reality", "verity", "accuracy"],
            &["lie", "falsehood", "fiction"])),
        ("strength", noun("the quality of being physically strong",
            &["power", "might", "force", "vigor", "potency"],
            &["weakness", "frailty"])),
        ("freedom", noun("the power to act or speak without hindrance",
            &["liberty", "independence", "autonomy", "latitude"],
            &["captivity", "bondage", "oppression"])),
        ("money", noun("a medium of exchange in the form of coins and notes",
            &["cash", "currency", "funds", "capital", "wealth"],
            &[])),

        // ── More people ──────────────────────────────────────────────────────
        ("baby", noun("a very young child",
            &["infant", "newborn", "toddler"],
            &["adult"])),
        ("worker", noun("a person who does a specified type of work",
            &["laborer", "employee", "hand", "operative"],
            &["employer", "boss"])),
        ("expert", noun("a person with comprehensive knowledge of an area",
            &["specialist", "authority", "professional", "master"],
            &["amateur", "novice"])),
        ("guest", noun("a person invited to visit or stay",
            &["visitor", "caller", "company"],
            &["host"])),

        // ── More places / objects ────────────────────────────────────────────
        ("room", noun("a part of a building enclosed by walls",
            &["chamber", "space", "compartment"],
            &[])),
        ("path", noun("a way or track laid down for walking",
            &["trail", "track", "route", "way", "course"],
            &[])),
        ("store", noun("a place where goods are sold",
            &["shop", "market", "outlet", "boutique"],
            &[])),
        ("tool", noun("a device used to carry out a particular function",
            &["instrument", "implement", "device", "utensil", "gadget"],
            &[])),
        ("machine", noun("an apparatus using power to perform a task",
            &["device", "mechanism", "engine", "apparatus", "contraption"],
            &[])),
        ("picture", noun("a painting, drawing, or photograph",
            &["image", "photograph", "illustration", "portrait", "depiction"],
            &[])),
        ("word", noun("a single distinct meaningful unit of language",
            &["term", "expression", "vocable"],
            &[])),
        ("story", noun("an account of imaginary or real events",
            &["tale", "narrative", "account", "anecdote", "yarn"],
            &[])),

        // ── More abstract ────────────────────────────────────────────────────
        ("joy", noun("a feeling of great pleasure and happiness",
            &["delight", "happiness", "glee", "elation", "bliss"],
            &["sorrow", "misery", "grief"])),
        ("sorrow", noun("a feeling of deep distress or sadness",
            &["grief", "sadness", "misery", "anguish", "woe"],
            &["joy", "happiness", "delight"])),
        ("hope", noun("a feeling of expectation and desire",
            &["optimism", "expectation", "aspiration", "faith"],
            &["despair", "hopelessness"])),
        ("danger", noun("the possibility of suffering harm",
            &["peril", "risk", "hazard", "threat", "jeopardy"],
            &["safety", "security"])),
        ("peace", noun("freedom from disturbance; tranquility",
            &["calm", "tranquility", "serenity", "harmony", "quiet"],
            &["war", "conflict", "turmoil"])),
        ("war", noun("a state of armed conflict between groups",
            &["conflict", "warfare", "combat", "battle", "hostilities"],
            &["peace", "truce"])),
        ("power", noun("the ability to act or to influence others",
            &["strength", "force", "might", "control", "authority"],
            &["weakness", "powerlessness"])),
        ("knowledge", noun("information and skills acquired through experience",
            &["understanding", "wisdom", "learning", "expertise", "insight"],
            &["ignorance"])),
        ("luck", noun("success or failure brought by chance",
            &["fortune", "chance", "fate", "destiny"],
            &["misfortune"])),
        ("help", noun("the action of helping someone; assistance",
            &["assistance", "aid", "support", "service"],
            &["hindrance"])),

        // ── Animals ──────────────────────────────────────────────────────────
        ("dog", noun("a domesticated carnivorous mammal kept as a pet",
            &["hound", "canine", "pup", "mutt"],
            &[])),
        ("cat", noun("a small domesticated carnivorous mammal",
            &["feline", "kitten", "tomcat"],
            &[])),
        ("bird", noun("a warm-blooded egg-laying animal with feathers and wings",
            &["fowl", "songbird"],
            &[])),
        ("horse", noun("a large four-legged mammal used for riding and pulling loads",
            &["steed", "stallion", "mare", "pony"],
            &[])),

        // ── Everyday objects ─────────────────────────────────────────────────
        ("table", noun("a piece of furniture with a flat top and legs",
            &["desk", "stand", "counter"],
            &[])),
        ("chair", noun("a seat for one person, typically with a back and legs",
            &["seat", "stool", "armchair"],
            &[])),
        ("bottle", noun("a container with a narrow neck for holding liquids",
            &["flask", "jar", "container", "vial"],
            &[])),
        ("clock", noun("an instrument for measuring and showing time",
            &["timepiece", "watch", "timer"],
            &[])),
        ("key", noun("a small shaped piece of metal for opening a lock",
            &["latchkey", "passkey"],
            &[])),
        ("computer", noun("an electronic device for storing and processing data",
            &["machine", "processor", "workstation", "device"],
            &[])),
        ("phone", noun("a device used to talk to someone over a distance",
            &["telephone", "mobile", "cellphone", "handset"],
            &[])),
        ("lamp", noun("a device that gives light",
            &["light", "lantern", "torch"],
            &[])),

        // ── Food ─────────────────────────────────────────────────────────────
        ("bread", noun("a baked food made from flour, water, and yeast",
            &["loaf", "roll", "bun"],
            &[])),
        ("egg", noun("an oval object laid by a female bird, used as food",
            &[],
            &[])),
        ("fruit", noun("the sweet seed-bearing product of a plant",
            &["produce"],
            &[])),
        ("meal", noun("an occasion when food is eaten",
            &["dish", "feast", "repast", "spread"],
            &[])),

        // ── Nature ───────────────────────────────────────────────────────────
        ("river", noun("a large natural stream of water flowing to the sea",
            &["stream", "waterway", "brook", "creek"],
            &[])),
        ("mountain", noun("a large natural elevation of the earth's surface",
            &["peak", "summit", "mount", "highland"],
            &["valley", "plain"])),
        ("ocean", noun("a very large expanse of sea",
            &["sea", "deep", "main"],
            &[])),
        ("stone", noun("a hard solid piece of mineral matter",
            &["rock", "pebble", "boulder"],
            &[])),
        ("fire", noun("the rapid combustion that produces heat and light",
            &["flame", "blaze", "inferno"],
            &[])),
        ("light", noun("the natural agent that makes things visible",
            &["illumination", "brightness", "radiance", "glow"],
            &["darkness", "dark", "shadow"])),

        // ── Emotion & states ─────────────────────────────────────────────────
        ("sadness", noun("the condition or quality of being sad",
            &["sorrow", "grief", "melancholy", "unhappiness", "gloom"],
            &["happiness", "joy", "delight"])),
        ("pleasure", noun("a feeling of happy satisfaction and enjoyment",
            &["enjoyment", "delight", "gratification", "joy"],
            &["pain", "displeasure"])),
        ("pain", noun("highly unpleasant physical or emotional sensation",
            &["ache", "agony", "suffering", "discomfort", "hurt"],
            &["pleasure", "comfort", "relief"])),
        ("comfort", noun("a state of physical ease and freedom from hardship",
            &["ease", "relief", "solace", "contentment"],
            &["discomfort", "distress"])),
        ("trouble", noun("difficulty or problems",
            &["difficulty", "problem", "hardship", "bother", "woe"],
            &["ease", "comfort"])),
        ("success", noun("the accomplishment of an aim or purpose",
            &["achievement", "triumph", "victory", "accomplishment"],
            &["failure", "defeat"])),
        ("failure", noun("a lack of success",
            &["defeat", "downfall", "collapse", "fiasco"],
            &["success", "triumph"])),
        ("victory", noun("an act of defeating an opponent",
            &["triumph", "win", "conquest", "success"],
            &["defeat", "loss"])),
        ("defeat", noun("an instance of being beaten in a contest",
            &["loss", "downfall", "rout", "setback"],
            &["victory", "win", "triumph"])),

        // ── Abstract concepts ────────────────────────────────────────────────
        ("reason", noun("a cause, explanation, or justification",
            &["cause", "motive", "grounds", "rationale", "basis"],
            &[])),
        ("cause", noun("a person or thing that gives rise to an effect",
            &["origin", "source", "root", "trigger"],
            &["effect", "result"])),
        ("result", noun("a consequence or outcome of an action",
            &["outcome", "consequence", "effect", "upshot"],
            &["cause"])),
        ("goal", noun("the object of a person's ambition or effort",
            &["aim", "objective", "target", "purpose", "ambition"],
            &[])),
        ("choice", noun("an act of selecting between possibilities",
            &["option", "selection", "alternative", "pick", "preference"],
            &[])),
        ("dream", noun("a series of images occurring in sleep; a cherished hope",
            &["vision", "fantasy", "aspiration", "reverie"],
            &["reality"])),
        ("memory", noun("the faculty of recalling past experiences",
            &["recollection", "remembrance", "reminiscence"],
            &[])),
        ("law", noun("a rule established by authority and recognized by a community",
            &["rule", "statute", "regulation", "ordinance", "decree"],
            &[])),
        ("rule", noun("a regulation governing conduct or procedure",
            &["regulation", "law", "guideline", "principle", "norm"],
            &[])),
        ("chance", noun("a possibility of something happening; an opportunity",
            &["opportunity", "possibility", "prospect", "likelihood"],
            &["certainty"])),
        ("fortune", noun("chance as a force in human affairs; great wealth",
            &["luck", "fate", "destiny", "wealth", "riches"],
            &["misfortune"])),

        // ── Time ─────────────────────────────────────────────────────────────
        ("future", noun("the time yet to come",
            &["tomorrow", "hereafter", "time to come"],
            &["past", "present"])),
        ("past", noun("the time that has gone by",
            &["history", "yesteryear", "bygone days"],
            &["future", "present"])),
        ("death", noun("the permanent ending of all life functions",
            &["demise", "passing", "end", "decease"],
            &["life", "birth"])),
        ("life", noun("the condition that distinguishes living organisms from the dead",
            &["existence", "being", "vitality", "animation"],
            &["death"])),
        ("health", noun("the state of being free from illness or injury",
            &["wellbeing", "fitness", "vitality", "soundness"],
            &["illness", "sickness", "disease"])),
        ("disease", noun("a disorder of structure or function in an organism",
            &["illness", "sickness", "ailment", "malady", "affliction"],
            &["health"])),

        // ── Arts & knowledge ─────────────────────────────────────────────────
        ("music", noun("vocal or instrumental sounds combined for beauty of form",
            &["melody", "tune", "harmony", "song"],
            &[])),
        ("art", noun("the expression of creative skill in a visual form",
            &["craft", "artwork", "creativity", "artistry"],
            &[])),
        ("science", noun("the systematic study of the structure and behavior of the world",
            &["knowledge", "discipline", "scholarship"],
            &[])),
        ("history", noun("the study of past events",
            &["past", "chronicle", "annals", "record"],
            &[])),
        ("language", noun("a system of communication used by a community",
            &["tongue", "speech", "dialect", "vernacular"],
            &[])),
        ("voice", noun("the sound produced when speaking or singing",
            &["tone", "speech", "utterance"],
            &[])),

        // ── Measurable properties ────────────────────────────────────────────
        ("speed", noun("the rate at which someone or something moves",
            &["velocity", "pace", "rapidity", "swiftness"],
            &["slowness"])),
        ("size", noun("the overall dimensions or magnitude of a thing",
            &["dimensions", "magnitude", "extent", "bulk"],
            &[])),
        ("weight", noun("a body's relative mass or the heaviness it exerts",
            &["heaviness", "mass", "load", "burden"],
            &[])),
        ("distance", noun("the amount of space between two things",
            &["span", "gap", "interval", "stretch", "range"],
            &[])),
        ("energy", noun("the strength and vitality required for activity",
            &["vigor", "vitality", "power", "force", "stamina"],
            &["lethargy", "fatigue"])),
        ("color", noun("the property of an object produced by reflected light",
            &["hue", "shade", "tint", "tone"],
            &[])),
        ("shape", noun("the external form or outline of something",
            &["form", "figure", "outline", "contour", "silhouette"],
            &[])),
        ("weather", noun("the state of the atmosphere at a place and time",
            &["climate", "conditions", "elements"],
            &[])),
        ("nature", noun("the physical world and everything in it not made by humans",
            &["environment", "wilderness", "creation", "world"],
            &[])),

        // ── Added batch: common concrete objects ─────────────────────────────
        ("barrel", noun("a large cylindrical container, usually of wood with bulging sides",
            &["cask", "keg", "drum"],
            &[])),
        ("blade", noun("the flat cutting edge of a knife, sword, or tool",
            &["edge", "cutter"],
            &[])),
        ("canvas", noun("a strong, coarse cloth used for sails, tents, or painting",
            &[],
            &[])),
        ("cape", noun("a sleeveless cloak; a headland projecting into the sea",
            &["cloak", "mantle"],
            &[])),
        ("cellar", noun("an underground room beneath a building, used for storage",
            &["basement", "vault"],
            &["attic"])),
        ("chamber", noun("a large room used for a formal or official purpose",
            &["room", "hall", "compartment"],
            &[])),
        ("cottage", noun("a small, simple house, typically in the country",
            &["cabin", "bungalow", "lodge"],
            &["mansion"])),
        ("dome", noun("a rounded vault forming the roof of a building",
            &["cupola", "vault"],
            &[])),
        ("flask", noun("a narrow-necked container for liquids",
            &["bottle", "vial", "canteen"],
            &[])),
        ("gem", noun("a precious or semiprecious stone, especially when cut and polished",
            &["jewel", "gemstone", "stone"],
            &[])),
        ("pebble", noun("a small, smooth, rounded stone",
            &["stone", "gravel"],
            &["boulder"])),
        ("pillar", noun("a tall vertical structure used as a support or monument",
            &["column", "post", "pier"],
            &[])),
        ("stool", noun("a seat without a back or arms",
            &["seat"],
            &[])),
        ("tapestry", noun("a heavy textile with designs or pictures woven into it",
            &["wall hanging", "weaving"],
            &[])),

        // ── Added batch: abstractions, places, weather, landscape ────────────
        ("pride", noun("a feeling of deep satisfaction in one's achievements or qualities",
            &["self-respect", "dignity", "satisfaction"],
            &["shame", "humility"])),
        ("fact", noun("a thing known or proved to be true",
            &["truth", "reality", "certainty"],
            &["fiction", "falsehood"])),
        ("threat", noun("a stated or implied intention to cause harm; a danger",
            &["menace", "danger", "peril", "warning"],
            &[])),
        ("poverty", noun("the state of being extremely poor",
            &["destitution", "hardship", "want", "need"],
            &["wealth", "affluence"])),
        ("palace", noun("the official residence of a ruler or grand house",
            &["mansion", "chateau", "court"],
            &["hovel"])),
        ("church", noun("a building used for public Christian worship",
            &["chapel", "cathedral", "temple"],
            &[])),
        ("fence", noun("a barrier enclosing an area, made of posts and wire or wood",
            &["barrier", "railing", "palisade"],
            &[])),
        ("ceiling", noun("the upper interior surface of a room",
            &["roof"],
            &["floor"])),
        ("empire", noun("a group of states or peoples ruled by a single authority",
            &["realm", "dominion", "kingdom"],
            &[])),
        ("kingdom", noun("a country or territory ruled by a king or queen",
            &["realm", "monarchy", "domain"],
            &[])),
        ("colony", noun("a territory under the control of another country",
            &["settlement", "dependency", "outpost"],
            &[])),
        ("district", noun("an area of a town or region with defined boundaries",
            &["region", "zone", "quarter", "precinct"],
            &[])),
        ("village", noun("a small community in a rural area, larger than a hamlet",
            &["hamlet", "settlement", "town"],
            &["city"])),
        ("hamlet", noun("a small settlement, generally smaller than a village",
            &["village", "settlement"],
            &[])),
        ("pier", noun("a structure built out into water for landing or walking",
            &["jetty", "wharf", "dock"],
            &[])),
        ("wharf", noun("a level structure at the water's edge for loading ships",
            &["quay", "dock", "pier"],
            &[])),
        ("plaza", noun("a public open space in a town or city",
            &["square", "piazza", "court"],
            &[])),
        ("alley", noun("a narrow passageway between or behind buildings",
            &["lane", "passage", "backstreet"],
            &[])),
        ("lane", noun("a narrow road, often in the countryside",
            &["path", "track", "alley"],
            &[])),
        ("avenue", noun("a broad road, often lined with trees",
            &["boulevard", "street", "road"],
            &[])),
        ("boulevard", noun("a wide city street, typically tree-lined",
            &["avenue", "street", "thoroughfare"],
            &[])),
        ("highway", noun("a main public road connecting major destinations",
            &["freeway", "motorway", "thoroughfare"],
            &[])),
        ("freeway", noun("an express highway with no intersections",
            &["highway", "motorway", "expressway"],
            &[])),
        ("crossroad", noun("a point where two roads intersect",
            &["intersection", "junction", "crossing"],
            &[])),
        ("junction", noun("a point where roads, lines, or paths meet",
            &["intersection", "crossroad", "interchange"],
            &[])),
        ("gale", noun("a very strong wind",
            &["squall", "storm", "tempest"],
            &["breeze"])),
        ("smog", noun("fog or haze made heavier and darker by pollution",
            &["haze", "pollution", "murk"],
            &[])),
        ("dusk", noun("the darker stage of twilight, just after sunset",
            &["twilight", "nightfall", "sundown"],
            &["dawn"])),
        ("twilight", noun("the soft glowing light from the sky after sunset",
            &["dusk", "gloaming", "half-light"],
            &["dawn"])),
        ("noon", noun("twelve o'clock in the daytime; midday",
            &["midday", "noontime"],
            &["midnight"])),
        ("midnight", noun("twelve o'clock at night",
            &["dead of night"],
            &["noon", "midday"])),
        ("horizon", noun("the line at which the earth's surface and the sky appear to meet",
            &["skyline", "vista"],
            &[])),
        ("summit", noun("the highest point of a hill or mountain",
            &["peak", "top", "crest", "pinnacle"],
            &["base", "foot"])),
        ("plateau", noun("an area of relatively level high ground",
            &["tableland", "upland", "mesa"],
            &[])),
        ("prairie", noun("a large open area of grassland",
            &["grassland", "plain", "savanna"],
            &[])),
        ("marsh", noun("an area of low, wet land, often grassy",
            &["swamp", "bog", "wetland", "fen"],
            &[])),
        ("lagoon", noun("a shallow body of water separated from the sea by a reef or sandbar",
            &["lake", "pool", "basin"],
            &[])),
        ("current", noun("a steady flow of water, air, or electricity in a direction",
            &["flow", "stream", "tide", "drift"],
            &[])),
    ]
}
