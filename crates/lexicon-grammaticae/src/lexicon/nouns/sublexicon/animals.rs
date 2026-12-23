// lexicon/nouns/sublexicon/animals.rs - Animals with Animal/Animate semantics

use super::super::super::{Lexicon, WordType};

fn add_animal(lexicon: &mut Lexicon, word: &str) {
    lexicon.add_word(word, WordType::NounSg);
    super::super::animacy::tag(word, super::super::animacy::Animacy::Animate);
}

fn add_many(lexicon: &mut Lexicon, words: &[&str]) {
    for w in words {
        add_animal(lexicon, w);
    }
}

pub fn load(lexicon: &mut Lexicon) {
    load_domestic(lexicon);
    load_farm(lexicon);
    load_wild_mammals(lexicon);
    load_birds(lexicon);
    load_reptiles(lexicon);
    load_aquatic(lexicon);
    load_insects(lexicon);
    load_extinct(lexicon);
    load_mythical(lexicon);
}

fn load_aquatic(lexicon: &mut Lexicon) {
    add_many(lexicon, &[
        "fish", "goldfish", "betta", "guppy", "angelfish", "clownfish",
        "whale", "blue whale", "orca", "humpback", "beluga", "narwhal",
        "dolphin", "bottlenose", "common dolphin", "spinner dolphin", "river dolphin",
        "shark", "great white", "hammerhead", "tiger shark", "bull shark", "whale shark",
        "crab", "king crab", "blue crab", "fiddler crab", "hermit crab",
        "lobster", "american lobster", "spiny lobster", "slipper lobster",
        "octopus", "squid", "cuttlefish", "nautilus", "argonaut",
        "jellyfish", "box jellyfish", "moon jelly", "sea nettle",
        "starfish", "sea star", "brittle star", "feather star",
        "clam", "oyster", "mussel", "scallop", "abalone", "cockle",
        "seal", "sea lion", "walrus", "elephant seal", "harbor seal",
        "otter", "river otter", "sea otter", "giant otter", "clawless otter",
        "penguin", "emperor", "king", "adelie", "gentoo", "macaroni",
        "turtle", "sea turtle", "green turtle", "leatherback", "loggerhead",
        "crocodile", "alligator", "caiman", "gharial", "saltwater croc",
        "frog", "toad", "newt", "salamander", "axolotl", "mudpuppy",
        "seahorse", "stingray", "manta ray", "barnacle", "sea urchin", "anemone",
        "krill", "plankton", "coral", "sponge", "sea cucumber", "sand dollar",
    ]);
}

fn load_birds(lexicon: &mut Lexicon) {
    add_many(lexicon, &[
        "bird", "songbird", "waterfowl", "bird of prey", "game bird",
        "eagle", "bald eagle", "golden eagle", "sea eagle", "harpy eagle",
        "owl", "great horned owl", "barn owl", "snowy owl", "screech owl",
        "hawk", "red tailed hawk", "cooper's hawk", "sharp shinned hawk",
        "falcon", "peregrine", "merlin", "kestrel", "gyrfalcon",
        "vulture", "turkey vulture", "black vulture", "condor", "buzzard",
        "duck", "mallard", "wood duck", "teal", "pintail", "wigeon",
        "goose", "canada goose", "snow goose", "brent goose", "greylag",
        "swan", "mute swan", "trumpeter swan", "tundra swan", "black swan",
        "sparrow", "house sparrow", "song sparrow", "tree sparrow",
        "robin", "american robin", "european robin", "clay colored robin",
        "cardinal", "northern cardinal", "red crested cardinal",
        "blue jay", "crow", "raven", "magpie", "jackdaw", "rook",
        "parrot", "macaw", "cockatoo", "parakeet", "lovebird", "african grey",
        "pigeon", "dove", "rock dove", "mourning dove", "collared dove",
        "hummingbird", "ruby throated", "anna's", "bee hummingbird",
        "woodpecker", "pileated", "downy", "hairy", "red bellied",
        "kingfisher", "heron", "egret", "crane", "stork", "ibis", "flamingo",
        "peacock", "peafowl", "pheasant", "quail", "partridge", "grouse",
        "pelican", "ostrich", "emu", "toucan", "puffin", "albatross",
        "swallow", "swift", "wren", "finch", "starling", "nightingale",
        "turkey", "wild turkey", "ocellated turkey", "chicken", "rooster", "hen",
    ]);
}

fn load_domestic(lexicon: &mut Lexicon) {
    add_many(lexicon, &[
        "dog", "puppy", "canine", "hound", "pooch", "mutt",
        "poodle", "labrador", "retriever", "shepherd", "husky", "beagle",
        "cat", "kitten", "feline", "kitty", "tabby", "calico",
        "rabbit", "bunny", "hare", "cottontail", "jackrabbit",
        "hamster", "gerbil", "guinea pig", "chinchilla", "mouse", "rat",
        "ferret", "weasel", "mink", "sable", "marten", "fisher",
        "parrot", "parakeet", "cockatiel", "lovebird", "canary", "finch",
        "lizard", "gecko", "bearded dragon", "chameleon", "iguana",
        "snake", "python", "boa", "corn snake", "ball python", "king snake",
        "turtle", "tortoise", "box turtle", "red eared slider", "painted turtle",
        "frog", "dart frog", "tree frog", "bullfrog", "poison dart frog",
        "horse", "pony", "foal", "stallion", "mare", "gelding",
    ]);
}

fn load_farm(lexicon: &mut Lexicon) {
    add_many(lexicon, &[
        "cow", "bull", "calf", "heifer", "steer", "ox", "bovine",
        "pig", "swine", "hog", "piglet", "sow", "boar",
        "sheep", "lamb", "ewe", "ram", "wether", "mutton",
        "goat", "billy goat", "nanny goat", "kid", "buck", "doe",
        "chicken", "hen", "rooster", "pullet", "capon", "broiler",
        "turkey", "tom", "hen", "poult", "gobbler",
        "duck", "drake", "duckling", "mallard", "pekin",
        "goose", "gander", "gosling", "embden", "toulouse",
        "donkey", "burro", "ass", "jenny", "jack", "mule",
        "llama", "alpaca", "guanaco", "vicuna", "camel", "dromedary",
        "bee", "honeybee", "bumblebee", "queen bee", "worker bee", "drone",
    ]);
}

fn load_wild_mammals(lexicon: &mut Lexicon) {
    add_many(lexicon, &[
        // Generic creature terms (animate).
        "beast", "creature",
        "elephant", "african elephant", "asian elephant", "baby elephant", "bull elephant",
        "lion", "lioness", "cub", "pride", "male lion", "female lion",
        "tiger", "bengal tiger", "siberian tiger", "cub", "tigress",
        "bear", "grizzly", "brown bear", "black bear", "polar bear", "cub",
        "wolf", "gray wolf", "timber wolf", "arctic wolf", "pup", "pack",
        "fox", "red fox", "arctic fox", "gray fox", "kit", "vixen",
        "deer", "buck", "doe", "fawn", "stag", "hart",
        "moose", "elk", "caribou", "reindeer", "wapiti", "red deer",
        "bison", "buffalo", "yak", "gaur", "banteng", "kudu",
        "gorilla", "silverback", "mountain gorilla", "lowland gorilla",
        "monkey", "capuchin", "macaque", "baboon", "mandrill", "colobus",
        "chimpanzee", "bonobo", "orangutan", "gibbon", "siamang",
        // "ape" and "primate" had thesaurus entries but no lexicon home, so
        // they tagged Unknown — and sentence-initially the capital pushed them
        // to ProperNoun, which is why "Apes are primates." failed to parse at
        // all while "Cats are animals." was fine.
        "ape", "primate",
        "kangaroo", "wallaby", "wallaroo", "pademelon", "tree kangaroo",
        "koala", "wombat", "possum", "opossum", "tasmanian devil",
        "zebra", "plains zebra", "mountain zebra", "grevy's zebra",
        "giraffe", "reticulated giraffe", "masai giraffe", "rothschild's giraffe",
        "hippopotamus", "rhinoceros", "white rhino", "black rhino", "indian rhino",
        "camel", "dromedary", "bactrian camel", "llama", "alpaca",
        "panda", "giant panda", "red panda", "bamboo bear",
        "raccoon", "skunk", "badger", "marmot", "groundhog", "woodchuck",
        "beaver", "muskrat", "nutria", "coypu", "capybara", "porcupine",
        "squirrel", "chipmunk", "prairie dog", "gopher", "rat", "mouse",
        "hedgehog", "shrew", "mole", "tenrec", "solonodon",
        "bat", "flying fox", "fruit bat", "vampire bat", "little brown bat",
        "whale", "dolphin", "porpoise", "orca", "narwhal", "beluga",
        "seal", "sea lion", "walrus", "leopard seal", "elephant seal",
        "antelope", "gazelle", "springbok", "impala", "gnu", "wildebeest",
        "cheetah", "leopard", "jaguar", "panther", "cougar", "mountain lion",
        "hyena", "spotted hyena", "striped hyena", "brown hyena", "aardwolf",
        "jackal", "coyote", "dingo", "feral dog", "african wild dog",
        "meerkat", "mongoose", "civet", "genet", "fossa",
        "armadillo", "platypus", "anteater", "sloth", "lemur", "aardvark",
        "weasel", "stoat", "ferret", "wolverine", "pangolin", "tapir",
    ]);
}

fn load_reptiles(lexicon: &mut Lexicon) {
    add_many(lexicon, &[
        "snake", "python", "boa", "cobra", "viper", "rattlesnake",
        "lizard", "gecko", "iguana", "chameleon", "monitor lizard", "komodo dragon",
        "turtle", "tortoise", "sea turtle", "box turtle", "snapping turtle",
        "crocodile", "alligator", "caiman", "gharial", "false gharial",
        "frog", "toad", "tree frog", "bullfrog", "poison dart frog", "glass frog",
    ]);
}

fn load_insects(lexicon: &mut Lexicon) {
    add_many(lexicon, &[
        "bee", "honeybee", "bumblebee", "carpenter bee", "sweat bee",
        "ant", "carpenter ant", "fire ant", "army ant", "leafcutter ant",
        "wasp", "hornet", "yellow jacket",
        "butterfly", "monarch", "swallowtail", "painted lady", "morpho",
        "moth", "luna moth", "silk moth", "gypsy moth", "clothes moth",
        "spider", "black widow", "brown recluse", "tarantula", "wolf spider",
        "fly", "housefly", "fruit fly", "horsefly", "dragonfly", "damselfly",
        "mosquito", "gnat", "midge", "no see um", "crane fly",
        "beetle", "ladybug", "firefly", "june bug", "dung beetle",
        "cricket", "grasshopper", "locust", "katydid", "cicada",
        "worm", "earthworm", "inchworm", "silkworm", "glowworm",
        "snail", "slug", "clam", "oyster", "mussel", "scallop",
        "centipede", "millipede", "pill bug", "sow bug", "woodlouse",
    ]);
}

fn load_extinct(lexicon: &mut Lexicon) {
    add_many(lexicon, &[
        "dinosaur", "tyrannosaurus", "t rex", "velociraptor", "triceratops",
        "mammoth", "woolly mammoth", "mastodon", "smilodon", "saber tooth tiger",
        "dodo", "great auk", "passenger pigeon", "carolina parakeet",
        "quagga", "tarpan", "aurochs", "moa", "elephant bird",
    ]);
}

fn load_mythical(lexicon: &mut Lexicon) {
    add_many(lexicon, &[
        "dragon", "unicorn", "phoenix", "griffin", "pegasus", "centaur",
        "mermaid", "siren", "kraken", "leviathan", "basilisk", "chimera",
        "werewolf", "vampire", "zombie", "ghost", "spirit", "demon",
        "fairy", "elf", "dwarf", "gnome", "troll", "giant",
        "drake", "wyvern", "hydra", "cerberus", "minotaur", "harpy",
    ]);
}