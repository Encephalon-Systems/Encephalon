// lexicon/adjectives/sensory.rs - Sensory adjectives (touch, taste, smell, sound)

use super::super::{Lexicon, WordType};

fn add(lexicon: &mut Lexicon, words: &[&str]) -> usize {
    for w in words {
        lexicon.add_word(w, WordType::Adjective);
    }
    words.len()
}

pub fn load(lexicon: &mut Lexicon) -> usize {
    let mut count = 0;
    
    // Touch/texture
    count += add(lexicon, &[
        "soft", "hard", "rough", "smooth", "bumpy", "slippery", "sticky",
        "gooey", "wet", "dry", "damp", "moist", "soaked", "soggy",
        "fluffy", "furry", "fuzzy", "velvety", "silky", "satiny",
        "scratchy", "prickly", "spiky", "sharp", "dull", "blunt",
        "cold", "hot", "warm", "cool", "freezing", "boiling", "scalding",
        "heavy", "light", "dense", "airy", "solid", "liquid", "gaseous",
        
        // Extended texture
        "granular", "gritty", "sandy", "powdery", "dusty", "creamy",
        "gelatinous", "viscous", "runny", "thick", "thin", "watery",
        "oily", "greasy", "waxy", "soapy", "foamy", "bubbly",
    ]);
    
    // Taste
    count += add(lexicon, &[
        "sweet", "sour", "salty", "bitter", "savory", "spicy", "tangy",
        "tasty", "delicious", "yummy", "flavorful", "bland", "plain",
        "rich", "creamy", "buttery", "nutty", "smoky", "earthy",
        "fresh", "stale", "rotten", "mouldy", "appetizing", "mouthwatering", "spoiled", "burnt", "raw", "cooked",
        "ripe", "unripe", "overripe", "juicy", "dry", "moist", "tender",
        "tough", "chewy", "crispy", "crunchy", "soggy", "mushy",
        
        // Extended taste
        "zesty", "piquant", "sharp", "mild", "bracing", "refreshing",
        "cloying", "sickly", "acrid", "astringent", "metallic", "soapy",
        "yeasty", "fermented", "pickled", "briny", "smoked", "cured",
    ]);
    
    // Smell
    count += add(lexicon, &[
        "fragrant", "aromatic", "scented", "perfumed", "sweet-smelling",
        "fresh", "clean", "crisp", "pungent", "strong", "intense",
        "stinky", "smelly", "foul", "rancid", "putrid", "musty",
        "moldy", "earthy", "woody", "smoky", "spicy", "floral",
        "fruity", "citrusy", "herbal", "medicinal", "chemical",
        
        // Extended smell
        "musky", "earthy", "peaty", "mossy", "piney", "resinous",
        "acrid", "caustic", "sulfurous", "fishy", "gamey", "cheesy",
        "yeasty", "malty", "hoppy", "vinous", "oaky", "smoky",
    ]);
    
    // Sound
    count += add(lexicon, &[
        "loud", "quiet", "soft", "silent", "noisy", "deafening", "thunderous",
        "muffled", "distant", "near", "clear", "faint", "low", "high",
        "high-pitched", "low-pitched", "shrill", "screeching", "squeaky",
        "deep", "bass", "resonant", "echoing", "reverberating",
        "melodic", "harmonious", "tuneful", "dissonant", "discordant",
        "rhythmic", "steady", "irregular", "erratic", "pulsing", "beating",
        
        // Extended sound
        "cacophonous", "raucous", "strident", "grating", "jarring",
        "soothing", "mellow", "sonorous", "ringing", "pealing",
        "clicking", "clacking", "rattling", "buzzing", "humming",
        "whistling", "hissing", "crackling", "popping", "snapping",
    ]);
    
    // Sight/Visual
    count += add(lexicon, &[
        "bright", "dull", "shiny", "glossy", "matte", "lustrous",
        "sparkling", "glittering", "glimmering", "shimmering", "gleaming",
        "transparent", "translucent", "opaque", "clear", "cloudy",
        "blurry", "fuzzy", "out-of-focus", "sharp", "crisp", "vivid",
        "colorful", "monochrome", "faded", "washed-out", "vibrant",
    ]);

    // Additional textures, tastes, smells, and sounds (expansion).
    count += add(lexicon, &[
        "lukewarm", "tepid", "icy", "frosty", "balmy", "muggy", "humid", "arid",
        "clammy", "leathery", "rubbery", "doughy", "flaky", "crumbly", "stringy",
        "sinewy", "brittle", "supple", "pliable", "coarse", "abrasive", "glassy",
        "feathery", "downy", "plush", "umami", "peppery", "vinegary", "syrupy",
        "sugary", "tart", "bittersweet", "fizzy", "tinkling", "jingling",
        "clanging", "gurgling", "whirring", "droning", "warbling", "chirping",
        "murmuring", "rustling", "sizzling", "crackly", "booming", "tinny",
    ]);

    count
}