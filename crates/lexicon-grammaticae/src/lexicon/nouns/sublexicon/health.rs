// lexicon/nouns/sublexicon/health.rs

use super::super::super::{Lexicon, WordType};

fn add(lexicon: &mut Lexicon, words: &[&str]) {
    for w in words {
        lexicon.add_word(w, WordType::NounSg);
        super::super::animacy::tag(w, super::super::animacy::Animacy::Inanimate);
    }
}

// Health *personnel* (doctor, nurse, patient) are people — animate — unlike the
// facilities / medications / conditions the rest of this module loads.
fn add_animate(lexicon: &mut Lexicon, words: &[&str]) {
    for w in words {
        lexicon.add_word(w, WordType::NounSg);
        super::super::animacy::tag(w, super::super::animacy::Animacy::Animate);
    }
}

pub fn load(lexicon: &mut Lexicon) {
    load_personnel(lexicon);
    load_facilities(lexicon);
    load_medications(lexicon);
    load_procedures(lexicon);
    load_conditions(lexicon);
    load_symptoms(lexicon);
    load_vitals(lexicon);
    load_biology(lexicon);
    load_wellness(lexicon);
}

fn load_personnel(lexicon: &mut Lexicon) {
    add_animate(lexicon, &[
        "doctor", "nurse", "patient",
    ]);
}

fn load_facilities(lexicon: &mut Lexicon) {
    add(lexicon, &[
        "hospital", "clinic", "pharmacy",
        "ambulance", "emergency",
    ]);
}

fn load_medications(lexicon: &mut Lexicon) {
    add(lexicon, &[
        "medicine", "pill", "tablet", "capsule",
        "injection", "vaccine",
        "medication", "dose", "prescription",
        "reaction", "overdose",
    ]);
}

fn load_procedures(lexicon: &mut Lexicon) {
    add(lexicon, &[
        "surgery", "operation", "therapy", "treatment",
        "diagnosis", "diagnostics", "test", "scan", "checkup", "screening",
        "appointment", "record", "prescription", "dose", "dosage",
        "recovery", "rehabilitation", "prevention",
    ]);
}

fn load_conditions(lexicon: &mut Lexicon) {
    add(lexicon, &[
        "disease", "illness", "condition", "disorder", "syndrome",
        "infection", "inflammation", "allergy",
        "diabetes", "cancer", "asthma", "arthritis", "flu", "pneumonia",
        "injury", "wound", "fracture", "sprain", "concussion", "tumor",
        "bruise", "burn", "cut", "scar",
    ]);
}

fn load_symptoms(lexicon: &mut Lexicon) {
    add(lexicon, &[
        "symptom", "pain", "fever", "cough",
        "headache", "migraine", "nausea", "fatigue", "rash", "cramp",
        "dizziness", "swelling", "chill", "sneeze", "soreness", "blister",
        "side", "effect",   // "side effect" — each word registered individually
    ]);
}

fn load_vitals(lexicon: &mut Lexicon) {
    add(lexicon, &[
        "blood", "pulse", "breath", "heartbeat",
        "temperature", "pressure",
    ]);
}

fn load_biology(lexicon: &mut Lexicon) {
    add(lexicon, &[
        "organ", "tissue", "cell", "gene", "dna",
        "virus", "bacteria", "pregnancy", "birth",
    ]);
}

fn load_wellness(lexicon: &mut Lexicon) {
    add(lexicon, &[
        "health", "wellness", "fitness",
        "nutrition", "hygiene", "immunity",
    ]);
}