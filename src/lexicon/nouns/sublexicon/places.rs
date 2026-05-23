// lexicon/nouns/sublexicon/places.rs

use super::super::super::{Lexicon, WordType};

fn add(lexicon: &mut Lexicon, words: &[&str]) {
    for w in words {
        lexicon.add_word(w, WordType::NounSg);
    }
}

pub fn load(lexicon: &mut Lexicon) {
    add(lexicon, &[
        // Education & culture
        "school", "university", "college", "library", "museum", "gallery",

        // Food & lodging
        "restaurant", "cafe", "bar", "hotel",

        // Commerce
        "shop", "store", "market", "bank",

        // Transport infrastructure
        "station", "airport", "port", "terminal",

        // Roads & paths
        "road", "street", "avenue", "highway", "boulevard",
        "path", "trail", "alley", "lane",
        "bridge", "intersection",

        // Outdoor public spaces
        "garden", "park", "plaza", "square", "yard",

        // Natural geography
        "beach", "mountain", "river", "lake", "ocean",
        "forest", "field", "island", "peninsula",
        "valley", "canyon", "desert", "jungle",
        "cave", "cliff", "coast",

        // Settlements & regions
        "farm", "village", "town", "city", "country",
        "neighborhood", "district", "region", "zone", "area", "location",

        // Buildings — civic & religious
        "building", "tower", "church", "temple", "mosque",
        "stadium", "gym", "theater", "cinema", "prison",
        "factory", "warehouse", "lab",

        // Buildings — residential & workplace
        "house", "home", "apartment", "room", "office",
        "clinic", "hospital",

        // Interior spaces
        "hall", "lobby", "corridor", "court",
        "garage", "basement", "attic", "driveway",

        // Water infrastructure
        "harbor", "pier", "dock", "runway",
    ]);
}