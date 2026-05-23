// lexicon/nouns/sublexicon/objects.rs

use super::super::super::{Lexicon, WordType};

fn add(lexicon: &mut Lexicon, words: &[&str]) {
    for w in words {
        lexicon.add_word(w, WordType::NounSg);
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
}

fn load_furniture(lexicon: &mut Lexicon) {
    add(lexicon, &[
        "table", "chair", "desk", "bed", "sofa", "lamp", "mirror", "shelf",
        "drawer", "cabinet", "wardrobe", "rack",
        "door", "window", "wall", "floor", "ceiling", "roof", "stair",
    ]);
}

fn load_kitchen(lexicon: &mut Lexicon) {
    add(lexicon, &[
        "cup", "plate", "bowl", "glass",
        "knife", "fork", "spoon",
        "pot", "pan", "bottle",
        "bin", "basket", "tray",
    ]);
}

fn load_clothing(lexicon: &mut Lexicon) {
    add(lexicon, &[
        "bag", "umbrella", "helmet",
        "glove", "sock", "shoe", "boot", "hat",
        "shirt", "coat", "jacket", "dress", "suit", "tie", "belt",
    ]);
}

fn load_stationery(lexicon: &mut Lexicon) {
    add(lexicon, &[
        "pen", "pencil", "paper", "page", "sheet",
        "file", "folder", "envelope", "stamp",
        "box", "key", "lock", "ring", "coin",
        "ticket", "card", "map", "sign", "flag",
        "gift", "prize", "award", "toy", "ball", "game",
    ]);
}

fn load_media(lexicon: &mut Lexicon) {
    add(lexicon, &[
        "book", "magazine", "newspaper", "journal",
        "report", "document", "letter", "note",
        "photo", "picture", "painting", "drawing", "poster", "frame",
    ]);
}

fn load_electronics(lexicon: &mut Lexicon) {
    add(lexicon, &[
        "phone", "computer", "keyboard", "screen", "camera",
        "radio", "clock", "watch",
        "remote", "speaker", "headphone", "microphone",
        "projector", "printer", "scanner",
        "router", "server", "disk", "chip", "sensor",
        "battery", "cable", "charger", "plug", "socket",
    ]);
}

fn load_tools(lexicon: &mut Lexicon) {
    add(lexicon, &[
        "tool", "ladder", "hammer", "drill", "saw",
        "wire", "pipe", "rope", "chain",
        "brush", "sponge",
    ]);
}

fn load_household(lexicon: &mut Lexicon) {
    add(lexicon, &[
        "blanket", "pillow", "towel", "curtain",
        "carpet", "mat", "rug",
        "comb", "razor", "soap",
        "candle", "lighter",
        "button", "switch",
    ]);
}

fn load_fasteners(lexicon: &mut Lexicon) {
    add(lexicon, &[
        "screw", "nail", "bolt",
    ]);
}