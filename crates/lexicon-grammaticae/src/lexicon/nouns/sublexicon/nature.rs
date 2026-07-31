// lexicon/nouns/sublexicon/nature.rs - Nature with Nature semantics

use super::super::super::{Lexicon, WordType};

fn add_nature(lexicon: &mut Lexicon, word: &str) {
    lexicon.add_word(word, WordType::NounSg);
    super::super::animacy::tag(word, super::super::animacy::Animacy::Inanimate);
}

fn add_many(lexicon: &mut Lexicon, words: &[&str]) {
    for w in words {
        add_nature(lexicon, w);
    }
}

pub fn load(lexicon: &mut Lexicon) {
    load_celestial(lexicon);
    load_terrain(lexicon);
    load_water(lexicon);
    load_weather(lexicon);
    load_plants(lexicon);
    load_minerals(lexicon);
    load_fire_light(lexicon);
    load_natural_forces(lexicon);
}

fn load_celestial(lexicon: &mut Lexicon) {
    add_many(lexicon, &[
        "sun", "star", "moon", "planet", "asteroid", "comet", "meteor",
        "galaxy", "nebula", "constellation", "supernova", "black hole",
        "orbit", "atmosphere", "sky", "horizon", "firmament", "heavens",
        "sunrise", "sunset", "dawn", "dusk", "twilight", "daybreak",
        "moonlight", "starlight", "sunlight", "glow", "shine", "radiance",
    ]);
}

fn load_terrain(lexicon: &mut Lexicon) {
    add_many(lexicon, &[
        "earth", "ground", "land", "soil", "dirt", "clay", "mud", "sand",
        "rock", "stone", "pebble", "gravel", "boulder", "cliff", "crag",
        "mountain", "hill", "ridge", "peak", "summit", "plateau", "mesa", "pinnacle",
        "meadow", "orchard", "knoll", "terrain",
        "valley", "canyon", "ravine", "gorge", "chasm", "abyss",
        "desert", "dune", "oasis", "savanna", "prairie", "plain", "field",
        "forest", "woods", "grove", "thicket", "jungle", "rainforest",
        "swamp", "marsh", "bog", "fen", "wetland", "estuary", "delta",
        "island", "peninsula", "cape", "isthmus", "archipelago", "atoll",
        "coast", "shore", "beach", "cliff", "bluff", "headland",
    ]);
}

fn load_water(lexicon: &mut Lexicon) {
    add_many(lexicon, &[
        "water", "ocean", "sea", "lake", "pond", "pool", "puddle",
        "river", "stream", "brook", "creek", "spring", "well", "geyser",
        "waterfall", "cascade", "rapids", "current", "flow", "stream",
        "wave", "tide", "surf", "swell", "breaker", "ripple",
        "ice", "snow", "frost", "hail", "sleet", "slush",
        "glacier", "iceberg", "floe", "pack ice", "frozen", "permafrost",
    ]);
}

fn load_weather(lexicon: &mut Lexicon) {
    add_many(lexicon, &[
        "air", "wind", "breeze", "gale", "storm", "tempest",
        "rain", "drizzle", "shower", "downpour", "cloudburst", "monsoon",
        "snow", "blizzard", "flurry", "whiteout", "avalanche",
        "thunder", "lightning", "bolt", "strike", "flash", "boom",
        "fog", "mist", "haze", "smog", "cloud", "vapor",
        "hurricane", "cyclone", "typhoon", "tornado", "twister", "whirlwind",
        "drought", "flood", "wildfire", "earthquake", "tsunami", "volcano",
        "hailstorm", "thunderstorm", "rainstorm", "snowstorm", "windstorm", "sandstorm",
        "landslide", "mudslide", "sinkhole", "aftershock", "heatwave", "frostbite",
    ]);
}

fn load_plants(lexicon: &mut Lexicon) {
    add_many(lexicon, &[
        "plant", "flower", "weed", "fern", "moss", "lichen",
        "tree", "shrub", "bush", "herb", "vine", "creeper",
        "grass", "hay", "straw", "reed", "cane", "bamboo",
        "leaf", "branch", "twig", "stick", "log", "trunk",
        "root", "stem", "stalk", "trunk", "bark", "wood",
        "seed", "nut", "grain", "kernel", "bean", "pea",
        "fruit", "berry", "vegetable", "herb", "spice", "seasoning",
        "oak", "maple", "pine", "cedar", "birch", "willow",
        "rose", "tulip", "daisy", "lily", "orchid", "sunflower", "primrose",
        "cactus", "succulent", "palm", "fern", "moss", "algae", "jasmine",
        "violet", "pansy", "petunia", "begonia", "geranium", "snapdragon",
        "buttercup", "bluebell", "foxglove", "camellia", "gardenia", "zinnia",
        "aster", "crocus", "freesia", "gladiolus", "wisteria", "hibiscus",
        "lavender", "daffodil", "marigold", "poppy", "carnation", "dahlia",
        "lotus", "hyacinth", "peony", "lilac", "azalea",
    ]);
}

fn load_minerals(lexicon: &mut Lexicon) {
    add_many(lexicon, &[
        "mineral", "ore", "gem", "crystal", "quartz", "diamond",
        "gold", "silver", "copper", "iron", "steel", "tin",
        "lead", "zinc", "nickel", "aluminum", "titanium", "platinum",
        "coal", "charcoal", "peat", "lignite", "anthracite", "coke",
        "oil", "petroleum", "gas", "natural gas", "methane", "propane",
        "salt", "halite", "gypsum", "chalk", "limestone", "marble",
        "granite", "basalt", "sandstone", "shale", "slate", "quartzite",
    ]);
}

fn load_fire_light(lexicon: &mut Lexicon) {
    add_many(lexicon, &[
        "fire", "flame", "blaze", "inferno", "conflagration", "burn",
        "spark", "ember", "cinder", "ash", "soot", "smoke",
        "light", "glow", "shine", "gleam", "glimmer", "sparkle",
        "shadow", "shade", "darkness", "gloom", "dimness", "obscurity",
    ]);
}

fn load_natural_forces(lexicon: &mut Lexicon) {
    add_many(lexicon, &[
        "gravity", "magnetism", "electricity", "energy", "force", "power",
        "wind", "current", "flow", "movement", "motion", "velocity",
        "pressure", "temperature", "heat", "cold", "warmth", "coolness",
    ]);
}