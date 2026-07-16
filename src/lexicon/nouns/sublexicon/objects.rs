// lexicon/nouns/sublexicon/objects.rs - Objects with Object semantics

use super::super::super::{Lexicon, WordType};

fn add_object(lexicon: &mut Lexicon, word: &str) {
    lexicon.add_word(word, WordType::NounSg);
    super::super::animacy::tag(word, super::super::animacy::Animacy::Inanimate);
}

fn add_many(lexicon: &mut Lexicon, words: &[&str]) {
    for w in words {
        add_object(lexicon, w);
    }
}

pub fn load(lexicon: &mut Lexicon) {
    load_furniture(lexicon);
    load_kitchen(lexicon);
    load_clothing(lexicon);
    load_stationery(lexicon);
    load_media(lexicon);
    load_electronics(lexicon);
    load_tools(lexicon);
    load_household(lexicon);
    load_fasteners(lexicon);
    load_containers(lexicon);
    load_toys(lexicon);
    load_sports(lexicon);
    load_musical(lexicon);
    load_medical(lexicon);
    load_outdoor(lexicon);
}

fn load_outdoor(lexicon: &mut Lexicon) {
    add_many(lexicon, &[
        "fence", "gate", "mailbox", "shed", "deck", "patio",
        "driveway", "porch", "hedge", "trellis", "gazebo", "fountain", "pyre",
    ]);
}

fn load_furniture(lexicon: &mut Lexicon) {
    add_many(lexicon, &[
        "table", "chair", "desk", "bed", "sofa", "couch", "lamp", "mirror", 
        "shelf", "drawer", "cabinet", "wardrobe", "armoire", "dresser", 
        "nightstand", "bench", "stool", "ottoman", "recliner", "rocking chair",
        "bookshelf", "bookcase", "shelving", "cupboard", "hutch", "buffet",
        "end table", "coffee table", "dining table", "futon", "mattress",
        "pillow", "blanket", "quilt", "comforter", "sheet", "towel",
        "curtain", "drape", "blind", "shade", "rug", "carpet", "mat",
        "door", "window", "wall", "floor", "ceiling", "roof", "stair",
        "railing", "banister", "column", "beam", "panel", "frame",
    ]);
}

fn load_kitchen(lexicon: &mut Lexicon) {
    add_many(lexicon, &[
        "cup", "plate", "bowl", "glass", "mug", "stein", "tumbler",
        "knife", "fork", "spoon", "utensil", "cutlery", "silverware",
        "pot", "pan", "skillet", "saucepan", "frying pan", "lid", "cover",
        "bottle", "jar", "container", "thermos", "flask", "canteen",
        "bin", "basket", "tray", "platter", "dish", "saucer", "teacup",
        "kettle", "teapot", "coffeemaker", "toaster", "blender", "mixer",
        "microwave", "oven", "stove", "range", "grill", "refrigerator",
        "freezer", "dishwasher", "sink", "faucet", "tap", "sponge",
        "fridge", "colander", "strainer", "grater", "peeler", "whisk",
        "ladle", "spatula", "tongs", "corkscrew", "rolling pin", "cutting board",
        "soap", "detergent", "towel", "napkin", "placemat", "tablecloth",
    ]);
}

fn load_clothing(lexicon: &mut Lexicon) {
    add_many(lexicon, &[
        "bag", "purse", "backpack", "suitcase", "luggage", "wallet", "pouch",
        "umbrella", "parasol", "cane", "walking stick",
        "helmet", "hat", "cap", "beret", "beanie", "bonnet", "hood",
        "glove", "mitten", "sock", "stocking", "hose", "tights",
        "shoe", "boot", "sandal", "slipper", "loafer", "sneaker", "heel",
        "shirt", "blouse", "top", "t shirt", "polo", "button down", "sweater",
        "jacket", "coat", "blazer", "suit", "vest", "waistcoat",
        "dress", "gown", "robe", "nightgown", "pajamas", "nightshirt",
        "pant", "trouser", "jean", "short", "skirt", "legging", "khaki",
        "tie", "bowtie", "belt", "suspenders", "scarf", "shawl", "wrap", "overcoat",
        "sunglasses", "earring", "necklace", "bracelet", "handbag", "briefcase",
        "keychain", "lanyard", "cufflink", "brooch", "anklet", "headband",
    ]);
}

fn load_stationery(lexicon: &mut Lexicon) {
    add_many(lexicon, &[
        "pen", "pencil", "marker", "crayon", "chalk", "eraser", "sharpener",
        "paper", "page", "sheet", "notebook", "notepad", "journal", "diary",
        "file", "folder", "binder", "envelope", "stamp", "label", "tag",
        "box", "crate", "carton", "pack", "package", "parcel",
        "key", "lock", "padlock", "chain", "ring", "clip", "binder clip",
        "coin", "bill", "cash", "money", "currency", "check", "receipt", "dollar",
        "ticket", "card", "coupon", "voucher", "pass", "identification",
        "map", "chart", "diagram", "graph", "plan", "blueprint",
        "sign", "symbol", "logo", "emblem", "flag", "banner",
        "gift", "present", "package", "wrapping", "ribbon", "bow",
        "toy", "doll", "action figure", "puzzle", "game", "card game",
        // Objects formerly mistagged as verbs.
        "valve", "ledge", "lattice", "kiosk", "beacon", "mosaic", "rune",
        "fiber", "opal", "origami", "pedestal", "quill", "rudder", "trinket",
        "trombone", "trough", "turbine", "tusk", "vessel", "octave", "ointment",
        "trolley", "vase", "replica",
    ]);
}

fn load_media(lexicon: &mut Lexicon) {
    add_many(lexicon, &[
        "book", "novel", "textbook", "manual", "guide", "handbook",
        "magazine", "journal", "periodical", "newspaper", "publication",
        "report", "document", "paper", "essay", "article", "review",
        "poem", "verse", "menu", "draft", "leaflet", "pamphlet", "brochure",
        "letter", "note", "memo", "message", "fax", "telegram",
        "photo", "picture", "image", "snapshot", "portrait", "landscape",
        "painting", "drawing", "sketch", "illustration", "cartoon", "comic",
        "poster", "print", "canvas", "mural", "fresco", "tapestry",
        "frame", "border", "mat", "mount", "glass", "plexi",
    ]);
}

fn load_electronics(lexicon: &mut Lexicon) {
    add_many(lexicon, &[
        "phone", "smartphone", "cellphone", "mobile", "handset",
        "computer", "laptop", "desktop", "tablet", "notebook", "workstation",
        "keyboard", "mouse", "trackpad", "monitor", "screen", "display",
        "camera", "webcam", "lens", "flash", "tripod", "selfie stick",
        "radio", "clock", "watch", "timer", "stopwatch", "alarm",
        "remote", "controller", "joystick", "gamepad", "console",
        "speaker", "headphone", "earphone", "earbud", "microphone", "mic",
        "projector", "printer", "scanner", "copier", "fax machine",
        "router", "modem", "switch", "hub", "adapter", "converter",
        "server", "drive", "disk", "hard drive", "ssd", "memory stick",
        "chip", "processor", "circuit", "board", "motherboard", "card",
        "sensor", "detector", "scanner", "reader", "beacon",
        "battery", "cell", "charger", "adapter", "cable", "wire", "cord",
        "plug", "socket", "outlet", "port", "connector", "jack",
        // Software & digital
        "software", "hardware", "browser", "database", "app", "website",
        "spreadsheet", "firewall", "operating system", "interface", "network",
        // Optical & measuring instruments
        "microscope", "telescope", "binoculars", "barometer", "compass",
        "thermometer", "satellite", "magnifier", "periscope", "spectrometer",
    ]);
}

fn load_tools(lexicon: &mut Lexicon) {
    add_many(lexicon, &[
        "tool", "implement", "instrument", "device", "gadget", "appliance",
        "ladder", "stepstool", "scaffold", "platform", "lift",
        "hammer", "mallet", "sledge", "maul", "club", "bat",
        "drill", "driver", "screwdriver", "wrench", "pliers", "vise",
        "saw", "blade", "knife", "cutter", "scissors", "shear",
        "wire", "rope", "string", "twine", "cord", "thread",
        "pipe", "tube", "hose", "conduit", "duct", "channel",
        "brush", "broom", "mop", "duster", "sponge", "cloth",
        "shovel", "spade", "hoe", "rake", "trowel", "pickaxe",
        "axe", "hatchet", "machete", "scythe", "sickle", "pruner",
        // Pure noun scrubbed from the verb list (2026-07-16): it was verb-only,
        // so a weapon tagged weapon/VerbBase. The verb weaponize is untouched.
        // (Keep example words UNQUOTED here: tests/thesaurus_coverage.rs scans
        // quoted tokens naively and reads them as lexicon entries.)
        "weapon",
    ]);
}

fn load_household(lexicon: &mut Lexicon) {
    add_many(lexicon, &[
        "blanket", "quilt", "comforter", "duvet", "coverlet", "throw",
        "pillow", "cushion", "pad", "mattress", "topper", "protector",
        "towel", "washcloth", "hand towel", "bath towel", "beach towel",
        "curtain", "drapery", "valance", "sheer", "blind", "shutter",
        "carpet", "rug", "mat", "runner", "pad", "underlay",
        "comb", "brush", "hairbrush", "hairpin", "bobby pin", "barrette",
        "razor", "shaver", "blade", "trimmer", "clipper", "scissor",
        "soap", "detergent", "shampoo", "conditioner", "lotion", "cream",
        "candle", "wick", "taper", "votive", "pillar", "jar",
        "lighter", "match", "flint", "striker", "igniter", "firestarter",
        "cigarette", "cigar", "pipe", "ashtray", "tobacco",
        "button", "snap", "zipper", "buckle", "clasp", "hook",
        "switch", "dial", "knob", "handle", "lever", "pedal",
    ]);
}

fn load_fasteners(lexicon: &mut Lexicon) {
    add_many(lexicon, &[
        "screw", "nail", "bolt", "nut", "washer", "rivet",
        "pin", "clip", "clamp", "bracket", "anchor", "fastener",
    ]);
}

fn load_containers(lexicon: &mut Lexicon) {
    add_many(lexicon, &[
        "box", "crate", "carton", "container", "bin", "tub",
        "basket", "hamper", "bushel", "basket", "bag", "sack",
        "barrel", "drum", "keg", "cask", "vat", "tank",
        "bucket", "pail", "can", "tin", "cylinder", "canister",
        "jar", "jug", "pitcher", "carafe", "decanter", "flask",
        "bottle", "vial", "ampoule", "tube", "capsule", "cartridge",
    ]);
}

fn load_toys(lexicon: &mut Lexicon) {
    add_many(lexicon, &[
        "toy", "doll", "action figure", "stuffed animal", "plush", "bear",
        "ball", "marble", "top", "yo yo", "slinky", "spinner",
        "puzzle", "jigsaw", "crossword", "sudoku", "riddle", "brainteaser",
        "game", "board game", "card game", "video game", "pc game", "console game",
        "blocks", "lego", "brick", "constructor", "building set", "model kit",
    ]);
}

fn load_sports(lexicon: &mut Lexicon) {
    add_many(lexicon, &[
        "ball", "football", "soccer ball", "basketball", "baseball", "tennis ball",
        "bat", "racket", "club", "stick", "paddle", "glove",
        "helmet", "pad", "guard", "protector", "vest", "jacket",
        "net", "goal", "hoop", "court", "field", "rink",
    ]);
}

fn load_musical(lexicon: &mut Lexicon) {
    add_many(lexicon, &[
        "guitar", "piano", "violin", "drum", "flute", "trumpet",
        "keyboard", "saxophone", "cello", "harp", "organ", "accordion",
        "microphone", "amplifier", "speaker", "mixer", "pedal", "stand",
        "sheet music", "score", "tab", "notation", "lyrics", "chord chart",
    ]);
}

fn load_medical(lexicon: &mut Lexicon) {
    add_many(lexicon, &[
        "bandage", "cast", "splint", "brace", "sling", "wrap",
        "syringe", "needle", "catheter", "tube", "line", "port",
        "stethoscope", "thermometer", "sphygmomanometer", "scale", "monitor", "screen",
        "wheelchair", "walker", "crutch", "cane", "lift", "hoist",
        "mask", "glove", "gown", "apron", "shield", "visor",
    ]);
}