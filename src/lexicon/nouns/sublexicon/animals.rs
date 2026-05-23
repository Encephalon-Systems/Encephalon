// lexicon/nouns/sublexicon/animals.rs

use super::super::super::{Lexicon, WordType};

fn add(lexicon: &mut Lexicon, words: &[&str]) {
    for w in words {
        lexicon.add_word(w, WordType::NounSg);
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

fn load_aquatic(lexicon: &mut Lexicon) {
    add(lexicon, &[
        "fish", "whale", "dolphin", "shark",
        "crab", "lobster", "octopus", "jellyfish", "starfish", "clam",
    ]);
}

fn load_birds(lexicon: &mut Lexicon) {
    add(lexicon, &[
        "bird", "eagle", "owl", "duck", "penguin",
        "flamingo", "peacock", "parrot",
    ]);
}

fn load_domestic(lexicon: &mut Lexicon) {
    add(lexicon, &[
        "dog", "cat", "rabbit", "hamster", "parrot",
    ]);
}

fn load_farm(lexicon: &mut Lexicon) {
    add(lexicon, &[
        "horse", "cow", "pig", "sheep", "goat", "chicken", "turkey",
    ]);
}

fn load_insects(lexicon: &mut Lexicon) {
    add(lexicon, &[
        "bee", "ant", "butterfly", "spider",
        "fly", "mosquito", "cricket", "grasshopper",
        "worm", "snail",
    ]);
}

fn load_reptiles(lexicon: &mut Lexicon) {
    add(lexicon, &[
        "snake", "frog", "turtle", "alligator", "crocodile",
        "lizard", "gecko", "chameleon", "iguana",
    ]);
}


fn load_wild_mammals(lexicon: &mut Lexicon) {
    add(lexicon, &[
        "elephant", "lion", "tiger", "bear", "wolf", "fox",
        "deer", "gorilla", "monkey", "chimpanzee",
        "zebra", "giraffe", "hippo", "rhino",
        "camel", "kangaroo", "koala", "panda",
        "seal", "otter", "beaver", "squirrel",
        "hedgehog", "bat", "mouse", "rat",
        "polar",   // polar bear — "polar" used as shorthand in original
    ]);
}