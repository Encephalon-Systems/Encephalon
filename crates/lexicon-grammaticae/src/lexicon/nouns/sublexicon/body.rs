// lexicon/nouns/sublexicon/body.rs

use super::super::super::{Lexicon, WordType};

fn add(lexicon: &mut Lexicon, words: &[&str]) {
    for w in words {
        lexicon.add_word(w, WordType::NounSg);
        super::super::animacy::tag(w, super::super::animacy::Animacy::Inanimate);
    }
}

pub fn load(lexicon: &mut Lexicon) {
    add(lexicon, &[
        // Head & face
        "head", "face", "forehead", "eyebrow", "eyelid", "eye",
        "ear", "nose", "nostril", "mouth", "lip", "chin", "cheek",
        "jaw", "tongue", "throat",

        // Neck & torso
        "neck", "shoulder", "chest", "back", "stomach", "rib", "spine", "hip", "groin",

        // Upper limb
        "arm", "elbow", "wrist", "hand", "finger", "thumb", "palm",

        // Lower limb
        "leg", "knee", "ankle", "foot", "toe", "heel",

        // Internal organs & tissue
        "heart", "lung", "brain", "bone", "muscle", "nerve",
        "vein", "skin", "hair", "tooth",

        // Finer features & landmarks
        "eyelash", "earlobe", "kneecap", "forearm", "navel", "torso",
        "knuckle", "thigh", "calf", "shin", "scalp",
        "artery", "tendon", "ligament", "kidney", "liver", "tonsil",
        "larynx", "gizzard", "girth",
    ]);

    // Additional anatomy (expansion).
    add(lexicon, &[
        "abdomen", "waist", "buttock", "spleen", "pancreas", "intestine",
        "bladder", "gland", "cartilage", "marrow", "follicle", "iris", "pupil",
        "retina", "cornea", "molar", "incisor", "collarbone", "femur", "tibia",
        "pelvis", "skull", "vertebra", "esophagus", "trachea", "diaphragm",
        "appendix", "colon", "womb", "uterus", "ovary", "fingernail", "toenail",
        "cuticle", "dimple", "freckle", "callus", "eardrum", "sinus", "biceps",
    ]);
}