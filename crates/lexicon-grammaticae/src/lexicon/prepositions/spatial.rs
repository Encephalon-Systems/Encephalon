// lexicon/prepositions/spatial.rs - Spatial/position prepositions

use super::super::{Lexicon, WordType};

fn add(lexicon: &mut Lexicon, words: &[&str]) -> usize {
    for w in words {
        lexicon.add_word(w, WordType::Preposition);
    }
    words.len()
}

pub fn load(lexicon: &mut Lexicon) -> usize {
    let mut count = 0;
    
    // Position (static location)
    count += add(lexicon, &[
        "aboard", "alongside", "amid", "amidst", "among", "amongst",
        "astride", "atop", "behind", "below", "beneath", "beside",
        "between", "beyond", "by", "circa", "close to", "far from",
        "inside", "into", "near", "near to", "next to", "opposite",
        "outside", "over", "past", "round", "through", "throughout",
        "under", "underneath", "within", "without",
    ]);
    
    // Direction/Motion
    count += add(lexicon, &[
        "aboard", "across", "along", "around", "astern", "away from",
        "back to", "down", "from", "into", "off", "off of", "onto",
        "out of", "over to", "past", "through", "to", "toward", "towards",
        "up", "via",
    ]);
    
    // Distance
    count += add(lexicon, &[
        "away from", "close to", "far from", "near", "near to", "next to",
    ]);
    
    // Additional spatial prepositions
    count += add(lexicon, &[
        "abaft", "abeam", "abreast", "abroad", "adown", "afore", "aft",
        "ahead", "alang", "alongst", "aloft", "anear", "apart",
        "apart from", "back", "back of", "backward", "backwards",
        "betwixt", "close", "close by", "down from", "downward",
        "downwards", "east", "east of", "eastward", "eastwards",
        "farther", "farthest", "fore", "forth", "forward", "forwards",
        "hence", "here", "hither", "in between", "in front of",
        "in to", "inboard", "inbound", "inter", "leeward", "mid",
        "midst", "nearby", "neath", "nigh", "north", "north of",
        "northeast", "northward", "northwards", "northwest",
        "not far from", "on board", "on to", "onboard", "opposite to",
        "out from", "over against", "per", "post", "pre", "qua", "re",
        "round about", "south", "south of", "southeast", "southward",
        "southwards", "southwest", "thru", "thwart", "together",
        "together with", "up from", "up on", "upside", "upward",
        "upwards", "vice", "vis-a-vis", "west", "west of", "westward",
        "westwards", "worth",
    ]);
    
    count
}