// lexicon/nouns/sublexicon/animals.rs - Animals with Animal/Animate semantics

use super::super::super::{Lexicon, WordType};

// Helper to add a word
fn add_animal(lexicon: &mut Lexicon, word: &str) {
    lexicon.add_word(word, WordType::NounSg);
}

// Helper to add multiple words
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
}

// =====================================================
// AQUATIC ANIMALS
// =====================================================

fn load_aquatic(lexicon: &mut Lexicon) {
    add_many(lexicon, &[
        "fish", "whale", "dolphin", "shark",
        "crab", "lobster", "octopus", "jellyfish", "starfish", "clam",
        "seal", "otter", "walrus", "penguin",
    ]);
}

// =====================================================
// BIRDS
// =====================================================

fn load_birds(lexicon: &mut Lexicon) {
    add_many(lexicon, &[
        "bird", "eagle", "owl", "duck", "penguin",
        "flamingo", "peacock", "parrot", "hawk", "falcon",
        "sparrow", "robin", "crow", "raven", "pigeon",
    ]);
}

// =====================================================
// DOMESTIC PETS
// =====================================================

fn load_domestic(lexicon: &mut Lexicon) {
    add_many(lexicon, &[
        "dog", "cat", "rabbit", "hamster", "parrot", "gerbil",
        "guinea pig", "ferret", "lizard", "snake", "turtle",
    ]);
}

// =====================================================
// FARM ANIMALS
// =====================================================

fn load_farm(lexicon: &mut Lexicon) {
    add_many(lexicon, &[
        "horse", "cow", "pig", "sheep", "goat", "chicken", "turkey",
        "duck", "goose", "donkey", "mule", "llama", "alpaca",
    ]);
}

// =====================================================
// INSECTS & BUGS
// =====================================================

fn load_insects(lexicon: &mut Lexicon) {
    add_many(lexicon, &[
        "bee", "ant", "butterfly", "spider",
        "fly", "mosquito", "cricket", "grasshopper",
        "worm", "snail", "beetle", "ladybug", "dragonfly",
    ]);
}

// =====================================================
// REPTILES & AMPHIBIANS
// =====================================================

fn load_reptiles(lexicon: &mut Lexicon) {
    add_many(lexicon, &[
        "snake", "frog", "turtle", "alligator", "crocodile",
        "lizard", "gecko", "chameleon", "iguana", "toad",
        "salamander", "newt", "python", "rattlesnake",
    ]);
}

// =====================================================
// WILD MAMMALS
// =====================================================

fn load_wild_mammals(lexicon: &mut Lexicon) {
    add_many(lexicon, &[
        "elephant", "lion", "tiger", "bear", "wolf", "fox",
        "deer", "gorilla", "monkey", "chimpanzee",
        "zebra", "giraffe", "hippo", "rhino",
        "camel", "kangaroo", "koala", "panda",
        "seal", "otter", "beaver", "squirrel",
        "hedgehog", "bat", "mouse", "rat",
        "polar", "raccoon", "skunk", "moose", "elk",
        "bison", "buffalo", "antelope", "gazelle",
        "cheetah", "leopard", "panther", "jaguar",
        "hyena", "jackal", "coyote",
    ]);
}