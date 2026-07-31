// lexicon/adverbs/place.rs - Place adverbs (where something happens)

use super::super::{Lexicon, WordType};

fn add(lexicon: &mut Lexicon, words: &[&str]) -> usize {
    for w in words {
        lexicon.add_word(w, WordType::Adverb);
    }
    super::category::tag_many(words, super::category::AdvCategory::PLACE);
    words.len()
}

pub fn load(lexicon: &mut Lexicon) -> usize {
    let mut count = 0;
    
    // Basic place adverbs
    count += add(lexicon, &[
        "here", "there", "everywhere", "anywhere", "nowhere", "somewhere",
        "elsewhere", "wherever",
        "hence",
        "overboard", "overland",
    ]);
    
    // Location adverbs (inside/outside)
    count += add(lexicon, &[
        "inside", "outside", "indoors", "outdoors", "within", "without",
        "internally", "externally", "interiorly", "exteriorly",
        "centrally", "peripherally", "marginally", "adjacently",
        "locally", "globally", "regionally", "nationally",
        "provincially", "municipally", "domestically",
    ]);
    
    // Vertical position adverbs
    count += add(lexicon, &[
        "upstairs", "downstairs", "up", "down", "above", "below",
        "beneath", "underneath", "overhead", "underfoot", "aloft",
        "downward", "upward", "upwards", "downwards", "uppermost",
        "lowermost", "topmost", "bottommost", "midway", "halfway",
        "skyward", "heavenward", "earthward", "seaward",
    ]);
    
    // Horizontal position adverbs
    count += add(lexicon, &[
        "left", "right", "straight", "diagonally", "vertically", "horizontally",
        "sideways", "sideward", "laterally", "parallel",
        "obliquely",
        "crosswise", "lengthwise", "widthwise",
    ]);
    
    // Directional adverbs (cardinal)
    count += add(lexicon, &[
        "north", "south", "east", "west", "northeast", "northwest",
        "southeast", "southwest", "northward", "southward", "eastward",
        "westward", "northwards", "southwards", "eastwards", "westwards",
        "northeasterly", "northwesterly", "southeasterly", "southwesterly",
        "north-northeast", "east-northeast", "north-northwest",
        "south-southeast", "south-southwest",
    ]);
    
    // Distance/proximity adverbs
    count += add(lexicon, &[
        "nearby", "faraway", "close", "distant", "locally", "regionally",
        "nationally", "internationally", "globally", "universally",
        "proximally", "distally", "remotely", "intimately", "closely",
        "far", "near", "adjacent", "neighboring", "surrounding",
        "afar", "remotely", "in the vicinity", "in close proximity",
        "contiguously", "adjacently", "abuttingly",
    ]);
    
    // Positional relationship adverbs
    count += add(lexicon, &[
        "alongside", "abreast", "ahead", "behind", "beside",
        "beyond", "across", "through", "throughout",
        // among/between/amid(st)/amongst/betwixt are essentially always
        // prepositions in prose ("among them", "between us"); registering them as
        // adverbs made the resolver prefer the adverb reading and broke every PP
        // built on them. They remain in the preposition registry.
        "opposite", "facing", "confronting",
        "fore", "aft", "port", "starboard",
        "leeward", "windward", "seaward", "landward",
    ]);
    
    // Path/direction of motion adverbs
    count += add(lexicon, &[
        "forwards", "backwards", "sidewards", "forward", "rearward",
        "heavenwards", "earthwards", "homewards", "seawards", "landwards",
        "skywards", "sunwards", "moonwards", "starwards", "spacewards",
        "downwards", "upwards", "inwards", "outwards", "onwards",
        "eastwards", "westwards", "northwards", "southwards",
    ]);
    
    // Relative position (medical/anatomical)
    count += add(lexicon, &[
        "medially", "laterally", "anteriorly", "posteriorly", "superiorly",
        "inferiorly", "superficially", "deeply", "shallowly", "proximally",
        "distally", "ventrally", "dorsally", "rostrally", "caudally",
        "cranially", "caudally", "apically", "basally", "centrally",
        "peripherally", "ipsilaterally", "contralaterally",
        "bilaterally", "unilaterally", "ipsilaterally",
    ]);
    
    // Geographic/terrain adverbs
    count += add(lexicon, &[
        "landward", "seaward", "inland", "coastward", "shoreward",
        "mountainward", "valleyward", "cityward", "townward", "villageward",
        "homeward", "abroad", "overseas", "domestically", "internationally",
        "transatlantically", "transcontinentally", "intercontinentally",
        "upcountry", "downriver", "upriver", "downstream", "upstream",
        "uphill", "downhill", "cross-country",
    ]);
    
    // Abstract location
    count += add(lexicon, &[
        "therein", "thereof", "thereon", "thereto", "thereunder",
        "wherein", "whereof", "whereon", "whereto", "whereunder",
        "herein", "hereof", "hereon", "hereto", "hereunder",
        "thereabouts", "hereabouts", "whereabouts",
    ]);
    
    count
}