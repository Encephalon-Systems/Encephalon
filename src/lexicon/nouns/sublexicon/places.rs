// lexicon/nouns/sublexicon/places.rs - Places with Place semantics

use super::super::super::{Lexicon, WordType};

fn add_place(lexicon: &mut Lexicon, word: &str) {
    lexicon.add_word(word, WordType::NounSg);
    super::super::animacy::tag(word, super::super::animacy::Animacy::Inanimate);
}

fn add_many(lexicon: &mut Lexicon, words: &[&str]) {
    for w in words {
        add_place(lexicon, w);
    }
}

pub fn load(lexicon: &mut Lexicon) {
    // Cardinal directions double as region nouns (the North, the South, the
    // West). They are primarily adverbs/adjectives elsewhere; adding the noun
    // reading lets the determiner rule pick it after a determiner (escaped to
    // the north). The thesaurus mirror lives in thesaurus/nouns/history.rs.
    add_many(lexicon, &["north", "south", "east", "west"]);
    load_urban(lexicon);
    load_buildings(lexicon);
    load_rooms(lexicon);
    load_natural(lexicon);
    load_infrastructure(lexicon);
    load_commercial(lexicon);
    load_cultural(lexicon);
    load_educational(lexicon);
    load_medical(lexicon);
    load_governmental(lexicon);
    load_religious(lexicon);
    load_transport(lexicon);
    load_virtual(lexicon);
}

fn load_urban(lexicon: &mut Lexicon) {
    add_many(lexicon, &[
        "city", "town", "village", "hamlet", "municipality", "metropolis",
        "capital", "downtown", "midtown", "uptown", "suburb", "district",
        "neighborhood", "community", "settlement", "colony", "outpost",
        "street", "avenue", "boulevard", "road", "lane", "drive",
        "alley", "gully", "passage", "walkway", "sidewalk", "pavement",
        "square", "plaza", "circle", "court", "terrace", "place",
        "block", "zone", "area", "region", "quarter", "sector", "province", "county",
        "park", "garden", "playground", "recreation ground", "common", "green",
    ]);
}

fn load_buildings(lexicon: &mut Lexicon) {
    add_many(lexicon, &[
        "building", "structure", "edifice", "construction", "property",
        "house", "home", "residence", "dwelling", "apartment", "condo",
        "bungalow", "cottage", "cabin", "lodge", "villa", "mansion",
        "skyscraper", "tower", "high rise", "low rise", "office building",
        "warehouse", "factory", "plant", "mill", "workshop", "studio",
        "barn", "shed", "garage", "carport", "greenhouse", "glasshouse",
        "castle", "palace", "fortress", "fort", "citadel", "stronghold",
        "ruin", "monument", "landmark", "memorial", "shrine", "temple",
        "lighthouse", "windmill", "water tower", "clock tower", "bell tower",
    ]);
}

fn load_rooms(lexicon: &mut Lexicon) {
    add_many(lexicon, &[
        "room", "chamber", "hall", "lobby", "foyer", "entry",
        "living room", "family room", "den", "study", "library", "office",
        "kitchen", "pantry", "larder", "scullery", "breakfast nook",
        "bedroom", "master bedroom", "guest room", "nursery", "dormitory",
        "bathroom", "restroom", "toilet", "lavatory", "washroom", "powder room",
        "dining room", "breakfast room", "sunroom", "conservatory", "greenhouse",
        "basement", "cellar", "attic", "loft", "garret", "crawl space",
        "closet", "wardrobe", "cupboard", "cabinet", "storage", "pantry",
        "hallway", "corridor", "passage", "stairway", "staircase", "landing",
        "porch", "patio", "deck", "balcony", "terrace", "veranda",
        "gym", "game room", "media room", "home theater", "rec room",
        "laundry room", "utility room", "mudroom", "breezeway",
    ]);
}

fn load_natural(lexicon: &mut Lexicon) {
    add_many(lexicon, &[
        "forest", "woods", "jungle", "rainforest", "bush", "wilderness",
        "mountain", "peak", "summit", "ridge", "range", "hill",
        "valley", "canyon", "gorge", "ravine", "gully", "arroyo",
        "desert", "dune", "oasis", "wadi", "badland", "mesa",
        "beach", "shore", "coast", "waterfront", "seafront", "beachfront",
        "lake", "pond", "pool", "tarn", "lagoon", "reservoir",
        "river", "stream", "creek", "brook", "branch", "tributary",
        "waterfall", "cascade", "cataract", "rapids", "runnel",
        "island", "isle", "key", "cay", "atoll", "archipelago",
        "peninsula", "cape", "point", "headland", "promontory", "bluff",
        "cave", "cavern", "grotto", "tunnel", "passage", "chamber",
        "cliff", "precipice", "crag", "scarp", "escarpment",
        "plain", "prairie", "steppe", "savanna", "pampas", "tundra",
        "swamp", "marsh", "bog", "fen", "quagmire", "morass",
    ]);
}

fn load_infrastructure(lexicon: &mut Lexicon) {
    add_many(lexicon, &[
        "road", "highway", "freeway", "expressway", "motorway", "turnpike",
        "bridge", "overpass", "underpass", "viaduct", "flyover", "tunnel",
        "intersection", "crossroad", "junction", "roundabout", "traffic circle",
        "sidewalk", "footpath", "trail", "path", "bikeway", "cycle path",
        "crosswalk", "crossing", "median", "curb", "shoulder", "guardrail",
        "parking lot", "garage", "car park", "multilevel parking",
        "airport", "airfield", "airstrip", "heliport", "helipad",
        "train station", "railway station", "depot", "terminal", "platform",
        "bus stop", "bus station", "transport hub", "transit center",
        "port", "harbor", "dock", "marina", "pier", "wharf",
        "dam", "levee", "dike", "embankment", "canal", "aqueduct",
        "bridge", "tunnel", "overpass", "underpass", "toll road",
        "rest area", "service station", "gas station", "charging station",
    ]);
}

fn load_commercial(lexicon: &mut Lexicon) {
    add_many(lexicon, &[
        "store", "shop", "boutique", "bodega", "market", "supermarket",
        "mall", "shopping center", "plaza", "arcade", "gallery",
        "bakery", "grocery", "butcher", "deli", "pharmacy", "newsstand",
        "florist", "hardware store", "bookstore", "pet shop", "thrift store", "kiosk",
        "restaurant", "cafe", "bistro", "diners", "eatery", "cafeteria",
        "bar", "pub", "tavern", "saloon", "brewery", "distillery",
        "hotel", "inn", "lodge", "motel", "hostel", "resort",
        "bank", "credit union", "savings bank", "loan office",
        "office", "business park", "corporate center", "office building",
        "salon", "barbershop", "beauty parlor", "spa", "nail salon",
        "gym", "fitness center", "health club", "yoga studio",
        "cinema", "movie theater", "theater", "playhouse", "opera house",
        "casino", "gaming hall", "racetrack", "betting shop",
    ]);
}

fn load_cultural(lexicon: &mut Lexicon) {
    add_many(lexicon, &[
        "museum", "art museum", "science museum", "history museum", "children's museum",
        "gallery", "art gallery", "photo gallery", "exhibition hall",
        "library", "public library", "university library", "research library",
        "theater", "playhouse", "opera", "ballet", "concert hall",
        "stadium", "arena", "coliseum", "field", "ballpark", "dome",
        "zoo", "aquarium", "wildlife park", "safari park", "bird sanctuary",
        "amusement park", "theme park", "water park", "fairground",
        "monument", "memorial", "statue", "landmark", "historic site",
        "castle", "fortress", "palace", "manor", "estate", "mansion",
        "observatory", "planetarium", "science center", "space center",
    ]);
}

fn load_educational(lexicon: &mut Lexicon) {
    add_many(lexicon, &[
        "school", "elementary school", "middle school", "high school",
        "college", "university", "institute", "academy", "seminary",
        "kindergarten", "preschool", "daycare", "nursery", "pre k",
        "library", "study hall", "classroom", "lecture hall", "auditorium",
        "laboratory", "lab", "research center", "institute",
        "dormitory", "dorm", "residence hall", "student housing",
        "cafeteria", "dining hall", "student union", "campus center",
        "playground", "sports field", "gymnasium", "swimming pool",
    ]);
}

fn load_medical(lexicon: &mut Lexicon) {
    add_many(lexicon, &[
        "hospital", "medical center", "clinic", "health center", "urgent care",
        "doctor's office", "physician's office", "medical practice", "group practice",
        "dentist's office", "dental clinic", "orthodontist", "endodontist",
        "pharmacy", "drugstore", "chemist", "apothecary",
        "laboratory", "testing center", "diagnostic center", "imaging center",
        "rehab center", "therapy center", "physical therapy", "occupational therapy",
        "nursing home", "assisted living", "retirement home", "hospice",
        "psychiatric hospital", "mental health clinic", "counseling center",
        "veterinary clinic", "animal hospital", "pet clinic",
    ]);
}

fn load_governmental(lexicon: &mut Lexicon) {
    add_many(lexicon, &[
        "capitol", "government building", "state house", "legislature",
        "courthouse", "court", "justice center", "judicial building",
        "city hall", "town hall", "municipal building", "civic center",
        "police station", "precinct", "sheriff's office", "highway patrol",
        "fire station", "firehouse", "fire department", "fire hall",
        "post office", "mail center", "postal facility", "sorting center",
        "library", "public library", "community center", "recreation center",
        "embassy", "consulate", "diplomatic mission", "chancery",
        "prison", "jail", "detention center", "correctional facility",
    ]);
}

fn load_religious(lexicon: &mut Lexicon) {
    add_many(lexicon, &[
        "church", "chapel", "cathedral", "basilica", "abbey", "monastery",
        "mosque", "masjid", "islamic center", "prayer hall",
        "temple", "synagogue", "shrine", "pagoda", "stupa",
        "ashram", "retreat center", "meditation center", "yoga center",
        "cemetery", "graveyard", "memorial park", "columbarium",
        "monastery", "convent", "abbey", "friary", "nunnery",
    ]);
}

fn load_transport(lexicon: &mut Lexicon) {
    add_many(lexicon, &[
        "airport", "aerodrome", "airfield", "airstrip", "heliport",
        "train station", "railway station", "depot", "terminal", "platform",
        "bus station", "transit center", "transport hub", "interchange",
        "port", "harbor", "seaport", "ferry terminal", "cruise terminal",
        "subway station", "metro station", "underground station", "tube station",
        "taxi stand", "cab rank", "pickup point", "drop off zone",
        "parking lot", "parking garage", "multilevel parking", "parking structure",
        "rest area", "service plaza", "travel plaza", "welcome center",
        "weigh station", "truck stop", "travel center", "fuel stop",
    ]);
}

fn load_virtual(lexicon: &mut Lexicon) {
    add_many(lexicon, &[
        "website", "webpage", "site", "portal", "platform", "network",
        "server", "database", "cloud", "storage", "repository",
        "forum", "board", "community", "group", "channel", "feed",
        "store", "marketplace", "shop", "shopping cart", "checkout",
        "classroom", "course", "module", "lesson", "tutorial", "workshop",
        "library", "archive", "collection", "catalog", "index",
        "gallery", "portfolio", "showcase", "exhibition", "display",
        "room", "chat room", "meeting room", "breakout room", "lobby",
        "world", "realm", "dimension", "space", "environment", "metaverse",
    ]);
}