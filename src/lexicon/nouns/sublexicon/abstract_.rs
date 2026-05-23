// lexicon/nouns/sublexicon/abstract_.rs
// Note: filename uses trailing underscore because `abstract` is a reserved keyword in Rust.

use super::super::super::{Lexicon, WordType};

fn add(lexicon: &mut Lexicon, words: &[&str]) {
    for w in words {
        lexicon.add_word(w, WordType::NounSg);
    }
}

pub fn load(lexicon: &mut Lexicon) {
    load_concepts(lexicon);
    load_time(lexicon);
    load_quantities(lexicon);
    load_language(lexicon);
    load_society(lexicon);
    load_events(lexicon);
    load_physical_properties(lexicon);
}

fn load_concepts(lexicon: &mut Lexicon) {
    add(lexicon, &[
        "idea", "plan", "goal", "dream", "hope", "fear", "love", "hate",
        "life", "death", "truth", "lie", "fact",
        "reason", "cause", "effect", "impact",
        "problem", "solution", "question", "answer",
        "choice", "chance", "risk", "rule", "law",
        "right", "wrong", "power", "freedom",
        "belief", "attitude", "opinion", "theory", "concept", "theme", "topic",
        "skill", "talent", "knowledge", "experience",
        "habit", "behavior",
    ]);
}

fn load_time(lexicon: &mut Lexicon) {
    add(lexicon, &[
        "age", "year", "month", "week",
        "hour", "minute", "second",
        "morning", "afternoon", "evening", "night", "day",
        "time", "date", "period", "season",
        "century", "decade", "moment",
        "future", "past",
    ]);
}

fn load_quantities(lexicon: &mut Lexicon) {
    add(lexicon, &[
        "money", "price", "cost", "value",
        "number", "amount", "size", "level", "stage",
    ]);
}

fn load_language(lexicon: &mut Lexicon) {
    add(lexicon, &[
        "news", "story", "history",
        "language", "word", "sentence", "name", "title",
        "message", "signal", "symbol",
        "memory",
    ]);
}

fn load_society(lexicon: &mut Lexicon) {
    add(lexicon, &[
        "education", "culture", "tradition",
        "society", "community", "family",
        "relationship", "friendship",
        "conflict", "agreement", "contract",
        "promise", "request", "offer",
        "reward", "punishment", "consequence",
        "benefit", "advantage", "disadvantage",
        "opportunity", "challenge", "difficulty",
        "success", "failure", "mistake", "accident",
        "surprise", "mystery", "secret",
    ]);
}

fn load_events(lexicon: &mut Lexicon) {
    add(lexicon, &[
        "event", "situation", "condition", "state", "case", "matter",
        "issue", "subject",
        "pattern", "system", "process",
        "result", "change", "development", "progress",
        "movement",
    ]);
}

fn load_physical_properties(lexicon: &mut Lexicon) {
    add(lexicon, &[
        "shape", "color", "sound", "smell", "taste", "feeling", "thought",
        "point", "part", "piece", "side", "line", "space", "way", "method",
        "step", "kind", "type",
        "direction", "position", "distance",
        "speed", "force", "energy", "pressure",
        "temperature", "weight", "height", "depth",
    ]);
}