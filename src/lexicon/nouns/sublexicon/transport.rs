// lexicon/nouns/sublexicon/transport.rs

use super::super::super::{Lexicon, WordType};

fn add(lexicon: &mut Lexicon, words: &[&str]) {
    for w in words {
        lexicon.add_word(w, WordType::NounSg);
        super::super::animacy::tag(w, super::super::animacy::Animacy::Inanimate);
    }
}

pub fn load(lexicon: &mut Lexicon) {
    load_vehicles(lexicon);
    load_travel(lexicon);
    load_parts(lexicon);
    load_infrastructure(lexicon);
}

fn load_vehicles(lexicon: &mut Lexicon) {
    add(lexicon, &[
        // Road
        "car", "bus", "truck", "taxi", "van", "jeep",
        "bike", "bicycle", "scooter", "motorcycle", "skateboard",

        // Rail
        "train", "tram", "subway",

        // Water
        "boat", "ship", "ferry", "yacht", "sled", "carriage", "wagon",

        // Air & space
        "plane", "helicopter", "rocket", "spacecraft",
    ]);
}

fn load_travel(lexicon: &mut Lexicon) {
    add(lexicon, &[
        "trip", "journey", "flight", "ride", "drive", "voyage", "cruise",
        "ticket", "passport", "visa",
        "luggage", "suitcase", "backpack",
    ]);
}

fn load_parts(lexicon: &mut Lexicon) {
    add(lexicon, &[
        "engine", "wheel", "tire", "brake",
        "seat", "trunk",
    ]);
}

fn load_infrastructure(lexicon: &mut Lexicon) {
    add(lexicon, &[
        "runway", "terminal", "platform",
        "track", "lane", "intersection",
    ]);

    // Additional vehicles and craft (expansion).
    add(lexicon, &[
        "airliner", "glider", "blimp", "airship", "zeppelin", "canoe", "kayak",
        "raft", "barge", "tanker", "freighter", "submarine", "trolley",
        "monorail", "locomotive", "ambulance", "tractor", "bulldozer",
        "forklift", "limousine", "sedan", "hatchback", "minivan", "rickshaw",
        "moped", "unicycle", "tricycle", "gondola", "dinghy", "schooner",
        "hovercraft", "snowmobile", "sleigh", "trailer", "caravan",
    ]);
}