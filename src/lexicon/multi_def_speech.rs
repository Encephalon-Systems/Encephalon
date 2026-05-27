// lexicon/multi_def_speech.rs - Words with multiple parts of speech
//
// Disambiguation strategy:
//   1. After a determiner/possessive/adjective → prefer noun
//   2. After a subject pronoun → prefer verb
//   3. Before a noun → prefer adjective
//   4. Before a verb → prefer pronoun subject or noun subject
//   5. After a preposition → prefer noun or object pronoun
//   6. After "to" → prefer verb base
//   7. Otherwise → use default (first in the types list)

use once_cell::sync::Lazy;
use super::{Lexicon, WordType};

pub struct MultiDefWord {
    pub word: &'static str,
    pub types: Vec<WordType>,
    pub default: WordType,
}

impl MultiDefWord {
    pub fn new(word: &'static str, types: Vec<WordType>) -> Self {
        let default = types[0].clone();
        MultiDefWord { word, types, default }
    }
}

pub static MULTI_DEF_WORDS: Lazy<Vec<MultiDefWord>> = Lazy::new(|| vec![
    // =====================================================
    // QUESTION WORDS (WH- WORDS) - PRIMARY TYPE: QuestionWord
    // These are critical for WH-question pattern matching
    // =====================================================
    
    // "where" - location
    MultiDefWord::new("where", vec![
        WordType::QuestionWord,  // PRIMARY - for questions like "Where are you?"
        WordType::Adverb,        // for "where?" as standalone
        WordType::Conjunction,   // for "I know where you live"
    ]),

    // "when" - time
    MultiDefWord::new("when", vec![
        WordType::QuestionWord,  // PRIMARY - for questions like "When will you arrive?"
        WordType::Adverb,        // for "when?" as standalone
        WordType::Conjunction,   // for "I know when you arrived"
    ]),

    // "why" - reason
    MultiDefWord::new("why", vec![
        WordType::QuestionWord,  // PRIMARY - for questions like "Why are you running?"
        WordType::Adverb,        // for "why?" as standalone
        WordType::Conjunction,   // for "I know why you did it"
    ]),

    // "how" - manner/degree
    MultiDefWord::new("how", vec![
        WordType::QuestionWord,  // PRIMARY - for questions like "How are you?"
        WordType::Adverb,        // for "how?" as standalone
        WordType::Conjunction,   // for "I know how to do it"
    ]),

    // "what" - thing/action
    MultiDefWord::new("what", vec![
        WordType::QuestionWord,  // PRIMARY - for questions like "What is that?"
        WordType::Determiner,    // for "what time?"
        WordType::PronounSubj,   // for "what happened?"
    ]),

    // "which" - choice
    MultiDefWord::new("which", vec![
        WordType::QuestionWord,  // PRIMARY - for questions like "Which one?"
        WordType::Determiner,    // for "which book?"
        WordType::PronounSubj,   // for "which is better?"
    ]),

    // "who" - person (subject)
    MultiDefWord::new("who", vec![
        WordType::QuestionWord,  // PRIMARY - for questions like "Who called?"
        WordType::PronounSubj,   // for "who is there?"
        WordType::Determiner,    // for rare determiner use
    ]),

    // "whom" - person (object)
    MultiDefWord::new("whom", vec![
        WordType::QuestionWord,  // PRIMARY - for questions like "Whom did you see?"
        WordType::PronounObj,    // for "to whom?"
        WordType::Determiner,
    ]),

    // "whose" - possession
    MultiDefWord::new("whose", vec![
        WordType::QuestionWord,  // PRIMARY - for questions like "Whose car is this?"
        WordType::Determiner,    // for "whose book?"
    ]),

    // =====================================================
    // POSSESSIVE DETERMINERS / PRONOUNS
    // =====================================================
    MultiDefWord::new("my",      vec![WordType::Determiner, WordType::PronounSubj]),
    MultiDefWord::new("your",    vec![WordType::Determiner, WordType::PronounSubj]),
    MultiDefWord::new("his",     vec![WordType::Determiner, WordType::PronounSubj, WordType::PronounSg3]),
    MultiDefWord::new("her",     vec![WordType::Determiner, WordType::PronounObj, WordType::PronounSg3]),
    MultiDefWord::new("its",     vec![WordType::Determiner, WordType::PronounSg3]),
    MultiDefWord::new("our",     vec![WordType::Determiner, WordType::PronounSubj]),
    MultiDefWord::new("their",   vec![WordType::Determiner, WordType::PronounSubj]),

    // =====================================================
    // DEMONSTRATIVES / RELATIVE PRONOUNS
    // =====================================================
    MultiDefWord::new("that",    vec![WordType::Determiner, WordType::PronounSubj, WordType::Conjunction, WordType::PronounObj]),
    MultiDefWord::new("this",    vec![WordType::Determiner, WordType::PronounSubj]),
    MultiDefWord::new("these",   vec![WordType::Determiner, WordType::PronounSubj]),
    MultiDefWord::new("those",   vec![WordType::Determiner, WordType::PronounSubj]),

    // =====================================================
    // Negations
    //======================================================
    MultiDefWord::new("not", vec![
        WordType::Adverb,      // Primary: negation modifier
        WordType::Conjunction, // For "not only...but also"
        WordType::Determiner,  // For "not a chance"
    ]),

    // =====================================================
    // NOUN / VERB pairs (most common ambiguity)
    // =====================================================
    MultiDefWord::new("run",     vec![WordType::VerbPl, WordType::NounSg]),
    MultiDefWord::new("walk",    vec![WordType::VerbPl, WordType::NounSg]),
    MultiDefWord::new("talk",    vec![WordType::VerbPl, WordType::NounSg]),
    MultiDefWord::new("sing",    vec![WordType::VerbPl, WordType::NounSg]),
    MultiDefWord::new("dance",   vec![WordType::VerbPl, WordType::NounSg]),
    MultiDefWord::new("fight",   vec![WordType::VerbPl, WordType::NounSg]),
    MultiDefWord::new("call",    vec![WordType::VerbPl, WordType::NounSg]),
    MultiDefWord::new("start",   vec![WordType::VerbPl, WordType::NounSg]),
    MultiDefWord::new("end",     vec![WordType::VerbPl, WordType::NounSg]),
    MultiDefWord::new("change",  vec![WordType::VerbPl, WordType::NounSg]),
    MultiDefWord::new("help",    vec![WordType::VerbPl, WordType::NounSg]),
    MultiDefWord::new("look",    vec![WordType::VerbPl, WordType::NounSg]),
    MultiDefWord::new("smile",   vec![WordType::VerbPl, WordType::NounSg]),
    MultiDefWord::new("sleep",   vec![WordType::VerbPl, WordType::NounSg]),
    MultiDefWord::new("dream",   vec![WordType::VerbPl, WordType::NounSg]),
    MultiDefWord::new("work",    vec![WordType::VerbPl, WordType::NounSg]),
    MultiDefWord::new("play",    vec![WordType::VerbPl, WordType::NounSg]),
    MultiDefWord::new("study",   vec![WordType::VerbPl, WordType::NounSg]),
    MultiDefWord::new("visit",   vec![WordType::VerbPl, WordType::NounSg]),
    MultiDefWord::new("review",  vec![WordType::VerbPl, WordType::NounSg]),
    MultiDefWord::new("record",  vec![WordType::VerbPl, WordType::NounSg]),
    MultiDefWord::new("present", vec![WordType::VerbPl, WordType::NounSg, WordType::Adjective]),
    MultiDefWord::new("object",  vec![WordType::NounSg, WordType::VerbPl]),
    MultiDefWord::new("subject", vec![WordType::NounSg, WordType::VerbPl, WordType::Adjective]),
    MultiDefWord::new("permit",  vec![WordType::NounSg, WordType::VerbPl]),
    MultiDefWord::new("conduct", vec![WordType::NounSg, WordType::VerbPl]),
    MultiDefWord::new("produce", vec![WordType::NounSg, WordType::VerbPl]),
    MultiDefWord::new("refuse",  vec![WordType::VerbPl, WordType::NounSg]),
    MultiDefWord::new("desert",  vec![WordType::NounSg, WordType::VerbPl]),
    MultiDefWord::new("bark",    vec![WordType::NounSg, WordType::VerbPl]),
    MultiDefWord::new("bat",     vec![WordType::NounSg, WordType::VerbPl]),
    MultiDefWord::new("bow",     vec![WordType::NounSg, WordType::VerbPl]),
    MultiDefWord::new("bridge",  vec![WordType::NounSg, WordType::VerbPl]),
    MultiDefWord::new("brush",   vec![WordType::NounSg, WordType::VerbPl]),
    MultiDefWord::new("charge",  vec![WordType::NounSg, WordType::VerbPl]),
    MultiDefWord::new("check",   vec![WordType::NounSg, WordType::VerbPl]),
    MultiDefWord::new("cross",   vec![WordType::NounSg, WordType::VerbPl]),
    MultiDefWord::new("drop",    vec![WordType::NounSg, WordType::VerbPl]),
    MultiDefWord::new("dust",    vec![WordType::NounSg, WordType::VerbPl]),
    MultiDefWord::new("file",    vec![WordType::NounSg, WordType::VerbPl]),
    MultiDefWord::new("fire",    vec![WordType::NounSg, WordType::VerbPl]),
    MultiDefWord::new("fish",    vec![WordType::NounSg, WordType::VerbPl]),
    MultiDefWord::new("fly",     vec![WordType::NounSg, WordType::VerbPl]),
    MultiDefWord::new("fold",    vec![WordType::NounSg, WordType::VerbPl]),
    MultiDefWord::new("guard",   vec![WordType::NounSg, WordType::VerbPl]),
    MultiDefWord::new("handle",  vec![WordType::NounSg, WordType::VerbPl]),
    MultiDefWord::new("iron",    vec![WordType::NounSg, WordType::VerbPl]),
    MultiDefWord::new("jump",    vec![WordType::VerbPl, WordType::NounSg]),
    MultiDefWord::new("kick",    vec![WordType::VerbPl, WordType::NounSg]),
    MultiDefWord::new("kiss",    vec![WordType::VerbPl, WordType::NounSg]),
    MultiDefWord::new("laugh",   vec![WordType::VerbPl, WordType::NounSg]),
    MultiDefWord::new("lock",    vec![WordType::NounSg, WordType::VerbPl]),
    MultiDefWord::new("match",   vec![WordType::NounSg, WordType::VerbPl]),
    MultiDefWord::new("measure", vec![WordType::NounSg, WordType::VerbPl]),
    MultiDefWord::new("milk",    vec![WordType::NounSg, WordType::VerbPl]),
    MultiDefWord::new("nail",    vec![WordType::NounSg, WordType::VerbPl]),
    MultiDefWord::new("paint",   vec![WordType::NounSg, WordType::VerbPl]),
    MultiDefWord::new("park",    vec![WordType::NounSg, WordType::VerbPl]),
    MultiDefWord::new("pass",    vec![WordType::NounSg, WordType::VerbPl]),
    MultiDefWord::new("plant",   vec![WordType::NounSg, WordType::VerbPl]),
    MultiDefWord::new("point",   vec![WordType::NounSg, WordType::VerbPl]),
    MultiDefWord::new("post",    vec![WordType::NounSg, WordType::VerbPl]),
    MultiDefWord::new("push",    vec![WordType::VerbPl, WordType::NounSg]),
    MultiDefWord::new("raise",   vec![WordType::VerbPl, WordType::NounSg]),
    MultiDefWord::new("reach",   vec![WordType::VerbPl, WordType::NounSg]),
    MultiDefWord::new("roll",    vec![WordType::VerbPl, WordType::NounSg]),
    MultiDefWord::new("sail",    vec![WordType::VerbPl, WordType::NounSg]),
    MultiDefWord::new("scale",   vec![WordType::NounSg, WordType::VerbPl]),
    MultiDefWord::new("seat",    vec![WordType::NounSg, WordType::VerbPl]),
    MultiDefWord::new("shop",    vec![WordType::NounSg, WordType::VerbPl]),
    MultiDefWord::new("sound",   vec![WordType::NounSg, WordType::VerbPl]),
    MultiDefWord::new("space",   vec![WordType::NounSg, WordType::VerbPl]),
    MultiDefWord::new("spell",   vec![WordType::NounSg, WordType::VerbPl]),
    MultiDefWord::new("spot",    vec![WordType::NounSg, WordType::VerbPl]),
    MultiDefWord::new("stamp",   vec![WordType::NounSg, WordType::VerbPl]),
    MultiDefWord::new("step",    vec![WordType::NounSg, WordType::VerbPl]),
    MultiDefWord::new("store",   vec![WordType::NounSg, WordType::VerbPl]),
    MultiDefWord::new("strike",  vec![WordType::VerbPl, WordType::NounSg]),
    MultiDefWord::new("surf",    vec![WordType::NounSg, WordType::VerbPl]),
    MultiDefWord::new("switch",  vec![WordType::NounSg, WordType::VerbPl]),
    MultiDefWord::new("tap",     vec![WordType::NounSg, WordType::VerbPl]),
    MultiDefWord::new("test",    vec![WordType::NounSg, WordType::VerbPl]),
    MultiDefWord::new("tie",     vec![WordType::NounSg, WordType::VerbPl]),
    MultiDefWord::new("tour",    vec![WordType::NounSg, WordType::VerbPl]),
    MultiDefWord::new("train",   vec![WordType::NounSg, WordType::VerbPl]),
    MultiDefWord::new("trip",    vec![WordType::NounSg, WordType::VerbPl]),
    MultiDefWord::new("type",    vec![WordType::NounSg, WordType::VerbPl]),
    MultiDefWord::new("wait",    vec![WordType::VerbPl, WordType::NounSg]),
    MultiDefWord::new("wake",    vec![WordType::VerbPl, WordType::NounSg]),
    MultiDefWord::new("warm",    vec![WordType::Adjective, WordType::VerbPl]),
    MultiDefWord::new("wash",    vec![WordType::VerbPl, WordType::NounSg]),
    MultiDefWord::new("watch",   vec![WordType::NounSg, WordType::VerbPl]),
    MultiDefWord::new("water",   vec![WordType::NounSg, WordType::VerbPl]),
    MultiDefWord::new("wave",    vec![WordType::NounSg, WordType::VerbPl]),
    MultiDefWord::new("wish",    vec![WordType::NounSg, WordType::VerbPl]),
    MultiDefWord::new("battle",   vec![WordType::NounSg, WordType::VerbPl]),
    MultiDefWord::new("breathe",  vec![WordType::VerbPl, WordType::NounSg]),
    MultiDefWord::new("charge",   vec![WordType::VerbPl, WordType::NounSg]),
    MultiDefWord::new("debate",   vec![WordType::NounSg, WordType::VerbPl]),
    MultiDefWord::new("display",  vec![WordType::VerbPl, WordType::NounSg]),
    MultiDefWord::new("export",   vec![WordType::VerbPl, WordType::NounSg]),
    MultiDefWord::new("import",   vec![WordType::VerbPl, WordType::NounSg]),
    MultiDefWord::new("increase", vec![WordType::VerbPl, WordType::NounSg]),
    MultiDefWord::new("decrease", vec![WordType::VerbPl, WordType::NounSg]),
    MultiDefWord::new("progress", vec![WordType::NounSg, WordType::VerbPl]),
    MultiDefWord::new("regress",  vec![WordType::VerbPl, WordType::NounSg]),
    MultiDefWord::new("respect",  vec![WordType::NounSg, WordType::VerbPl]),
    MultiDefWord::new("suspect",  vec![WordType::VerbPl, WordType::NounSg, WordType::Adjective]),
    MultiDefWord::new("contest",  vec![WordType::NounSg, WordType::VerbPl]),
    MultiDefWord::new("contract", vec![WordType::NounSg, WordType::VerbPl]),
    MultiDefWord::new("convict",  vec![WordType::VerbPl, WordType::NounSg]),
    MultiDefWord::new("permit",   vec![WordType::VerbPl, WordType::NounSg]),
    MultiDefWord::new("present",  vec![WordType::VerbPl, WordType::NounSg, WordType::Adjective]),
    MultiDefWord::new("produce",  vec![WordType::VerbPl, WordType::NounSg]),
    MultiDefWord::new("record",   vec![WordType::VerbPl, WordType::NounSg]),
    MultiDefWord::new("reject",   vec![WordType::VerbPl, WordType::NounSg]),
    MultiDefWord::new("subject",  vec![WordType::NounSg, WordType::VerbPl, WordType::Adjective]),
    MultiDefWord::new("object",   vec![WordType::NounSg, WordType::VerbPl]),

    // =====================================================
    // NOUN / ADJECTIVE pairs
    // =====================================================
    MultiDefWord::new("light",    vec![WordType::NounSg,   WordType::Adjective, WordType::VerbPl]),
    MultiDefWord::new("dark",     vec![WordType::Adjective, WordType::NounSg]),
    MultiDefWord::new("cold",     vec![WordType::Adjective, WordType::NounSg]),
    MultiDefWord::new("hot",      vec![WordType::Adjective, WordType::NounSg]),
    MultiDefWord::new("right",    vec![WordType::Adjective, WordType::NounSg, WordType::Adverb]),
    MultiDefWord::new("wrong",    vec![WordType::Adjective, WordType::NounSg]),
    MultiDefWord::new("free",     vec![WordType::Adjective, WordType::VerbPl]),
    MultiDefWord::new("clean",    vec![WordType::Adjective, WordType::VerbPl]),
    MultiDefWord::new("dry",      vec![WordType::Adjective, WordType::VerbPl]),
    MultiDefWord::new("open",     vec![WordType::Adjective, WordType::VerbPl]),
    MultiDefWord::new("close",    vec![WordType::VerbPl,    WordType::Adjective]),
    MultiDefWord::new("empty",    vec![WordType::Adjective, WordType::VerbPl]),
    MultiDefWord::new("full",     vec![WordType::Adjective, WordType::NounSg]),
    MultiDefWord::new("total",    vec![WordType::Adjective, WordType::NounSg]),
    MultiDefWord::new("regular",  vec![WordType::Adjective, WordType::NounSg]),
    MultiDefWord::new("medical",  vec![WordType::Adjective, WordType::NounSg]),
    MultiDefWord::new("physical", vec![WordType::Adjective, WordType::NounSg]),
    MultiDefWord::new("mental",   vec![WordType::Adjective, WordType::NounSg]),
    MultiDefWord::new("social",   vec![WordType::Adjective, WordType::NounSg]),
    MultiDefWord::new("criminal", vec![WordType::Adjective, WordType::NounSg]),
    MultiDefWord::new("domestic", vec![WordType::Adjective, WordType::NounSg]),
    MultiDefWord::new("electric", vec![WordType::Adjective, WordType::NounSg]),
    MultiDefWord::new("favorite", vec![WordType::Adjective, WordType::NounSg]),
    MultiDefWord::new("final",    vec![WordType::Adjective, WordType::NounSg]),
    MultiDefWord::new("initial",  vec![WordType::Adjective, WordType::NounSg]),
    MultiDefWord::new("local",    vec![WordType::Adjective, WordType::NounSg]),
    MultiDefWord::new("national", vec![WordType::Adjective, WordType::NounSg]),
    MultiDefWord::new("natural",  vec![WordType::Adjective, WordType::NounSg]),
    MultiDefWord::new("original", vec![WordType::Adjective, WordType::NounSg]),
    MultiDefWord::new("personal", vec![WordType::Adjective, WordType::NounSg]),
    MultiDefWord::new("private",  vec![WordType::Adjective, WordType::NounSg]),
    MultiDefWord::new("public",   vec![WordType::Adjective, WordType::NounSg]),
    MultiDefWord::new("senior",   vec![WordType::Adjective, WordType::NounSg]),
    MultiDefWord::new("single",   vec![WordType::Adjective, WordType::NounSg]),
    MultiDefWord::new("specific", vec![WordType::Adjective, WordType::NounSg]),
    MultiDefWord::new("standard", vec![WordType::Adjective, WordType::NounSg]),
    MultiDefWord::new("typical",  vec![WordType::Adjective, WordType::NounSg]),

    MultiDefWord::new("major",    vec![WordType::Adjective, WordType::NounSg]),
    MultiDefWord::new("minor",    vec![WordType::Adjective, WordType::NounSg]),
    MultiDefWord::new("primary",  vec![WordType::Adjective, WordType::NounSg]),
    MultiDefWord::new("secondary",vec![WordType::Adjective, WordType::NounSg]),
    MultiDefWord::new("junior",   vec![WordType::Adjective, WordType::NounSg]),
    MultiDefWord::new("senior",   vec![WordType::Adjective, WordType::NounSg]),
    MultiDefWord::new("equal",    vec![WordType::Adjective, WordType::NounSg]),
    MultiDefWord::new("prior",    vec![WordType::Adjective, WordType::NounSg]),
    MultiDefWord::new("former",   vec![WordType::Adjective, WordType::NounSg]),
    MultiDefWord::new("latter",   vec![WordType::Adjective, WordType::NounSg]),
    MultiDefWord::new("alternate",vec![WordType::Adjective, WordType::NounSg, WordType::VerbPl]),
    MultiDefWord::new("alternative", vec![WordType::Adjective, WordType::NounSg]),

    // =====================================================
    // ADJECTIVE / ADVERB pairs
    // =====================================================
    MultiDefWord::new("fast",     vec![WordType::Adjective, WordType::Adverb]),
    MultiDefWord::new("slow",     vec![WordType::Adjective, WordType::Adverb]),
    MultiDefWord::new("hard",     vec![WordType::Adjective, WordType::Adverb]),
    MultiDefWord::new("early",    vec![WordType::Adjective, WordType::Adverb]),
    MultiDefWord::new("late",     vec![WordType::Adjective, WordType::Adverb]),
    MultiDefWord::new("high",     vec![WordType::Adjective, WordType::Adverb]),
    MultiDefWord::new("low",      vec![WordType::Adjective, WordType::Adverb]),
    MultiDefWord::new("deep",     vec![WordType::Adjective, WordType::Adverb]),
    MultiDefWord::new("wide",     vec![WordType::Adjective, WordType::Adverb]),
    MultiDefWord::new("direct",   vec![WordType::Adjective, WordType::Adverb, WordType::VerbPl]),
    MultiDefWord::new("straight", vec![WordType::Adjective, WordType::Adverb]),
    MultiDefWord::new("close",    vec![WordType::Adjective, WordType::Adverb]),
    MultiDefWord::new("daily",    vec![WordType::Adjective, WordType::Adverb]),
    MultiDefWord::new("deadly",   vec![WordType::Adjective, WordType::Adverb]),
    MultiDefWord::new("friendly", vec![WordType::Adjective, WordType::Adverb]),
    MultiDefWord::new("kindly",   vec![WordType::Adjective, WordType::Adverb]),
    MultiDefWord::new("lively",   vec![WordType::Adjective, WordType::Adverb]),
    MultiDefWord::new("lonely",   vec![WordType::Adjective, WordType::Adverb]),
    MultiDefWord::new("lovely",   vec![WordType::Adjective, WordType::Adverb]),
    MultiDefWord::new("monthly",  vec![WordType::Adjective, WordType::Adverb]),
    MultiDefWord::new("nightly",  vec![WordType::Adjective, WordType::Adverb]),
    MultiDefWord::new("quarterly",vec![WordType::Adjective, WordType::Adverb]),
    MultiDefWord::new("weekly",   vec![WordType::Adjective, WordType::Adverb]),
    MultiDefWord::new("yearly",   vec![WordType::Adjective, WordType::Adverb]),

    MultiDefWord::new("alright",  vec![WordType::Adverb, WordType::Adjective]),
    MultiDefWord::new("okay",     vec![WordType::Adjective, WordType::Adverb, WordType::Interjection]),
    MultiDefWord::new("fine",     vec![WordType::Adjective, WordType::Adverb, WordType::NounSg]),
    MultiDefWord::new("better",   vec![WordType::Adjective, WordType::Adverb, WordType::NounSg]),
    MultiDefWord::new("worse",    vec![WordType::Adjective, WordType::Adverb, WordType::NounSg]),
    MultiDefWord::new("best",     vec![WordType::Adjective, WordType::NounSg, WordType::Adverb]),
    MultiDefWord::new("worst",    vec![WordType::Adjective, WordType::NounSg, WordType::Adverb]),
    MultiDefWord::new("real",     vec![WordType::Adjective, WordType::Adverb]), // informal "real good"
    MultiDefWord::new("sure",     vec![WordType::Adjective, WordType::Adverb]), // "sure thing" vs "sure is"
    MultiDefWord::new("pretty",   vec![WordType::Adverb, WordType::Adjective]), // "pretty good" vs "pretty face"
    MultiDefWord::new("right",    vec![WordType::Adjective, WordType::Adverb, WordType::NounSg, WordType::Interjection]),
    MultiDefWord::new("wrong",    vec![WordType::Adjective, WordType::Adverb, WordType::NounSg]),
    MultiDefWord::new("loud",     vec![WordType::Adjective, WordType::Adverb]),
    MultiDefWord::new("quiet",    vec![WordType::Adjective, WordType::Adverb]),
    MultiDefWord::new("clear",    vec![WordType::Adjective, WordType::Adverb, WordType::VerbPl]),
    MultiDefWord::new("close",    vec![WordType::Adjective, WordType::Adverb, WordType::VerbPl]),
    MultiDefWord::new("far",      vec![WordType::Adjective, WordType::Adverb]),
    MultiDefWord::new("near",     vec![WordType::Preposition, WordType::Adjective, WordType::Adverb]),

    // =====================================================
    // VERB / ADJECTIVE pairs (participles used as adjectives)
    // =====================================================
    MultiDefWord::new("tired",      vec![WordType::Adjective, WordType::VerbPast]),
    MultiDefWord::new("excited",    vec![WordType::Adjective, WordType::VerbPast]),
    MultiDefWord::new("bored",      vec![WordType::Adjective, WordType::VerbPast]),
    MultiDefWord::new("interested", vec![WordType::Adjective, WordType::VerbPast]),
    MultiDefWord::new("surprised",  vec![WordType::Adjective, WordType::VerbPast]),
    MultiDefWord::new("confused",   vec![WordType::Adjective, WordType::VerbPast]),
    MultiDefWord::new("frustrated", vec![WordType::Adjective, WordType::VerbPast]),
    MultiDefWord::new("satisfied",  vec![WordType::Adjective, WordType::VerbPast]),
    MultiDefWord::new("limited",    vec![WordType::Adjective, WordType::VerbPast]),
    MultiDefWord::new("marked",     vec![WordType::Adjective, WordType::VerbPast]),
    MultiDefWord::new("mixed",      vec![WordType::Adjective, WordType::VerbPast]),
    MultiDefWord::new("broken",     vec![WordType::Adjective, WordType::VerbPast]),
    MultiDefWord::new("written",    vec![WordType::Adjective, WordType::VerbPast]),
    MultiDefWord::new("spoken",     vec![WordType::Adjective, WordType::VerbPast]),
    MultiDefWord::new("asleep",     vec![WordType::Adjective, WordType::VerbPast]),
    
    // Additional participle adjectives
    MultiDefWord::new("amazed",     vec![WordType::Adjective, WordType::VerbPast]),
    MultiDefWord::new("amused",     vec![WordType::Adjective, WordType::VerbPast]),
    MultiDefWord::new("annoyed",    vec![WordType::Adjective, WordType::VerbPast]),
    MultiDefWord::new("astonished", vec![WordType::Adjective, WordType::VerbPast]),
    MultiDefWord::new("charmed",    vec![WordType::Adjective, WordType::VerbPast]),
    MultiDefWord::new("delighted",  vec![WordType::Adjective, WordType::VerbPast]),
    MultiDefWord::new("depressed",  vec![WordType::Adjective, WordType::VerbPast]),
    MultiDefWord::new("disappointed",vec![WordType::Adjective, WordType::VerbPast]),
    MultiDefWord::new("disgusted",  vec![WordType::Adjective, WordType::VerbPast]),
    MultiDefWord::new("distressed", vec![WordType::Adjective, WordType::VerbPast]),
    MultiDefWord::new("embarrassed",vec![WordType::Adjective, WordType::VerbPast]),
    MultiDefWord::new("fascinated", vec![WordType::Adjective, WordType::VerbPast]),
    MultiDefWord::new("frightened", vec![WordType::Adjective, WordType::VerbPast]),
    MultiDefWord::new("inspired",   vec![WordType::Adjective, WordType::VerbPast]),
    MultiDefWord::new("moved",      vec![WordType::Adjective, WordType::VerbPast]),
    MultiDefWord::new("offended",   vec![WordType::Adjective, WordType::VerbPast]),
    MultiDefWord::new("overwhelmed",vec![WordType::Adjective, WordType::VerbPast]),
    MultiDefWord::new("pleased",    vec![WordType::Adjective, WordType::VerbPast]),
    MultiDefWord::new("puzzled",    vec![WordType::Adjective, WordType::VerbPast]),
    MultiDefWord::new("relaxed",    vec![WordType::Adjective, WordType::VerbPast]),
    MultiDefWord::new("relieved",   vec![WordType::Adjective, WordType::VerbPast]),
    MultiDefWord::new("shocked",    vec![WordType::Adjective, WordType::VerbPast]),
    MultiDefWord::new("thrilled",   vec![WordType::Adjective, WordType::VerbPast]),
    MultiDefWord::new("touched",    vec![WordType::Adjective, WordType::VerbPast]),
    MultiDefWord::new("worried",    vec![WordType::Adjective, WordType::VerbPast]),

    // =====================================================
    // VERB / NOUN with -ing form (gerunds vs progressives)
    // =====================================================
    MultiDefWord::new("running",  vec![WordType::VerbIng, WordType::NounSg]),
    MultiDefWord::new("walking",  vec![WordType::VerbIng, WordType::NounSg]),
    MultiDefWord::new("swimming", vec![WordType::VerbIng, WordType::NounSg]),
    MultiDefWord::new("reading",  vec![WordType::VerbIng, WordType::NounSg]),
    MultiDefWord::new("writing",  vec![WordType::VerbIng, WordType::NounSg]),
    MultiDefWord::new("painting", vec![WordType::VerbIng, WordType::NounSg]),
    MultiDefWord::new("drawing",  vec![WordType::VerbIng, WordType::NounSg]),
    MultiDefWord::new("meeting",  vec![WordType::NounSg,  WordType::VerbIng]),
    MultiDefWord::new("building", vec![WordType::NounSg,  WordType::VerbIng]),
    
    // Additional -ing words
    MultiDefWord::new("cooking",  vec![WordType::VerbIng, WordType::NounSg]),
    MultiDefWord::new("dancing",  vec![WordType::VerbIng, WordType::NounSg]),
    MultiDefWord::new("driving",  vec![WordType::VerbIng, WordType::NounSg]),
    MultiDefWord::new("feeling",  vec![WordType::NounSg,  WordType::VerbIng]),
    MultiDefWord::new("fishing",  vec![WordType::VerbIng, WordType::NounSg]),
    MultiDefWord::new("hunting",  vec![WordType::VerbIng, WordType::NounSg]),
    MultiDefWord::new("learning", vec![WordType::VerbIng, WordType::NounSg]),
    MultiDefWord::new("listening",vec![WordType::VerbIng, WordType::NounSg]),
    MultiDefWord::new("living",   vec![WordType::VerbIng, WordType::NounSg]),
    MultiDefWord::new("loving",   vec![WordType::VerbIng, WordType::NounSg]),
    MultiDefWord::new("meaning",  vec![WordType::NounSg,  WordType::VerbIng]),
    MultiDefWord::new("opening",  vec![WordType::NounSg,  WordType::VerbIng]),
    MultiDefWord::new("shopping", vec![WordType::VerbIng, WordType::NounSg]),
    MultiDefWord::new("sightseeing", vec![WordType::NounSg, WordType::VerbIng]),
    MultiDefWord::new("teaching", vec![WordType::VerbIng, WordType::NounSg]),
    MultiDefWord::new("thinking", vec![WordType::VerbIng, WordType::NounSg]),
    MultiDefWord::new("training", vec![WordType::VerbIng, WordType::NounSg]),
    MultiDefWord::new("traveling",vec![WordType::VerbIng, WordType::NounSg]),
    MultiDefWord::new("understanding", vec![WordType::NounSg, WordType::VerbIng]),

    // =====================================================
    // DETERMINER / PRONOUN (ambiguous without context)
    // =====================================================
    MultiDefWord::new("some",    vec![WordType::Determiner, WordType::PronounSubj]),
    MultiDefWord::new("any",     vec![WordType::Determiner, WordType::PronounSubj]),
    MultiDefWord::new("none",    vec![WordType::PronounSubj, WordType::Determiner]),
    MultiDefWord::new("all",     vec![WordType::Determiner, WordType::PronounSubj]),
    MultiDefWord::new("both",    vec![WordType::Determiner, WordType::PronounSubj]),
    MultiDefWord::new("each",    vec![WordType::Determiner, WordType::PronounSubj]),
    MultiDefWord::new("either",  vec![WordType::Determiner, WordType::PronounSubj]),
    MultiDefWord::new("neither", vec![WordType::Determiner, WordType::PronounSubj]),
    
    // Additional determiner/pronouns
    MultiDefWord::new("enough",  vec![WordType::Determiner, WordType::PronounSubj, WordType::Adverb]),
    MultiDefWord::new("few",     vec![WordType::Determiner, WordType::PronounSubj]),
    MultiDefWord::new("fewer",   vec![WordType::Determiner, WordType::PronounSubj]),
    MultiDefWord::new("least",   vec![WordType::Determiner, WordType::PronounSubj, WordType::Adverb]),
    MultiDefWord::new("less",    vec![WordType::Determiner, WordType::PronounSubj, WordType::Adverb]),
    MultiDefWord::new("little",  vec![WordType::Determiner, WordType::PronounSubj, WordType::Adverb]),
    MultiDefWord::new("many",    vec![WordType::Determiner, WordType::PronounSubj]),
    MultiDefWord::new("more",    vec![WordType::Determiner, WordType::PronounSubj, WordType::Adverb]),
    MultiDefWord::new("most",    vec![WordType::Determiner, WordType::PronounSubj, WordType::Adverb]),
    MultiDefWord::new("much",    vec![WordType::Determiner, WordType::PronounSubj, WordType::Adverb]),
    MultiDefWord::new("plenty",  vec![WordType::Determiner, WordType::PronounSubj, WordType::NounSg]),
    MultiDefWord::new("several", vec![WordType::Determiner, WordType::PronounSubj]),

    // =====================================================
    // PREPOSITION / CONJUNCTION / ADVERB
    // =====================================================
    MultiDefWord::new("before",  vec![WordType::Preposition, WordType::Conjunction, WordType::Adverb]),
    MultiDefWord::new("after",   vec![WordType::Preposition, WordType::Conjunction, WordType::Adverb]),
    MultiDefWord::new("since",   vec![WordType::Preposition, WordType::Conjunction, WordType::Adverb]),
    MultiDefWord::new("until",   vec![WordType::Preposition, WordType::Conjunction]),
    MultiDefWord::new("for",     vec![WordType::Preposition, WordType::Conjunction]),
    MultiDefWord::new("but",     vec![WordType::Conjunction, WordType::Preposition]),
    MultiDefWord::new("like",    vec![WordType::Preposition, WordType::Conjunction, WordType::VerbPl]),
    MultiDefWord::new("than",    vec![WordType::Conjunction, WordType::Preposition]),
    MultiDefWord::new("as",      vec![WordType::Conjunction, WordType::Preposition, WordType::Adverb]),
    MultiDefWord::new("once",    vec![WordType::Conjunction, WordType::Adverb, WordType::NounSg]),
    MultiDefWord::new("so",      vec![WordType::Conjunction, WordType::Adverb, WordType::PronounSubj]),
    MultiDefWord::new("then",    vec![WordType::Adverb, WordType::Conjunction, WordType::Adjective]),
    MultiDefWord::new("though",  vec![WordType::Conjunction, WordType::Adverb]),
    MultiDefWord::new("whereas", vec![WordType::Conjunction, WordType::Adverb]),
    MultiDefWord::new("while",   vec![WordType::Conjunction, WordType::NounSg, WordType::VerbPl]),
    MultiDefWord::new("beside",   vec![WordType::Preposition, WordType::Adverb]),
    MultiDefWord::new("besides",  vec![WordType::Preposition, WordType::Adverb, WordType::Conjunction]),
    MultiDefWord::new("inside",   vec![WordType::Preposition, WordType::Adverb, WordType::Adjective]),
    MultiDefWord::new("outside",  vec![WordType::Preposition, WordType::Adverb, WordType::Adjective]),
    MultiDefWord::new("within",   vec![WordType::Preposition, WordType::Adverb]),
    MultiDefWord::new("without",  vec![WordType::Preposition, WordType::Adverb]),
    MultiDefWord::new("along",    vec![WordType::Preposition, WordType::Adverb]),
    MultiDefWord::new("alongside",vec![WordType::Preposition, WordType::Adverb]),
    MultiDefWord::new("throughout",vec![WordType::Preposition, WordType::Adverb]),
    MultiDefWord::new("through",  vec![WordType::Preposition, WordType::Adverb, WordType::Adjective]),
    MultiDefWord::new("via",      vec![WordType::Preposition, WordType::Adverb]),
    MultiDefWord::new("per",      vec![WordType::Preposition, WordType::Adverb]),
    MultiDefWord::new("versus",   vec![WordType::Preposition, WordType::Adverb]),

    // =====================================================
    // MEDICAL DOMAIN SPECIFIC
    // =====================================================
    MultiDefWord::new("chronic",      vec![WordType::Adjective, WordType::NounSg]),
    MultiDefWord::new("acute",        vec![WordType::Adjective, WordType::NounSg]),
    MultiDefWord::new("severe",       vec![WordType::Adjective, WordType::NounSg]),
    MultiDefWord::new("mild",         vec![WordType::Adjective, WordType::NounSg]),
    MultiDefWord::new("positive",     vec![WordType::Adjective, WordType::NounSg]),
    MultiDefWord::new("negative",     vec![WordType::Adjective, WordType::NounSg]),
    MultiDefWord::new("diagnosis",    vec![WordType::NounSg, WordType::VerbPl]),
    MultiDefWord::new("treatment",    vec![WordType::NounSg, WordType::VerbPl]),
    MultiDefWord::new("recovery",     vec![WordType::NounSg, WordType::VerbPl]),
    MultiDefWord::new("prescription", vec![WordType::NounSg, WordType::VerbPl]),
    
    // Additional medical terms
    MultiDefWord::new("discharge",    vec![WordType::NounSg, WordType::VerbPl]),
    MultiDefWord::new("rehab",        vec![WordType::NounSg, WordType::VerbPl]),
    MultiDefWord::new("scan",         vec![WordType::NounSg, WordType::VerbPl]),
    MultiDefWord::new("test",         vec![WordType::NounSg, WordType::VerbPl]),
    MultiDefWord::new("vaccine",      vec![WordType::NounSg, WordType::Adjective]),
    MultiDefWord::new("viral",        vec![WordType::Adjective, WordType::NounSg]),

    // =====================================================
    // FAMILIAL TERMS (can be names or relationships)
    // =====================================================
    MultiDefWord::new("mom",      vec![WordType::NounSg, WordType::NounSg]),
    MultiDefWord::new("dad",      vec![WordType::NounSg, WordType::NounSg]),
    MultiDefWord::new("mother",   vec![WordType::NounSg, WordType::NounSg]),
    MultiDefWord::new("father",   vec![WordType::NounSg, WordType::NounSg]),
    MultiDefWord::new("brother",  vec![WordType::NounSg, WordType::NounSg]),
    MultiDefWord::new("sister",   vec![WordType::NounSg, WordType::NounSg]),
    MultiDefWord::new("cousin",   vec![WordType::NounSg, WordType::NounSg]),
    MultiDefWord::new("aunt",     vec![WordType::NounSg, WordType::NounSg]),
    MultiDefWord::new("uncle",    vec![WordType::NounSg, WordType::NounSg]),
    MultiDefWord::new("grandma",  vec![WordType::NounSg, WordType::NounSg]),
    MultiDefWord::new("grandpa",  vec![WordType::NounSg, WordType::NounSg]),
    MultiDefWord::new("parent",   vec![WordType::NounSg, WordType::NounSg]),
    MultiDefWord::new("child",    vec![WordType::NounSg, WordType::NounSg]),
    MultiDefWord::new("kid",      vec![WordType::NounSg, WordType::NounSg]),
    MultiDefWord::new("spouse",   vec![WordType::NounSg, WordType::NounSg]),
    MultiDefWord::new("husband",  vec![WordType::NounSg, WordType::NounSg]),
    MultiDefWord::new("wife",     vec![WordType::NounSg, WordType::NounSg]),

    // =====================================================
    // COMMON SHORT WORDS (highly ambiguous)
    // =====================================================
    MultiDefWord::new("up",      vec![WordType::Adverb,      WordType::Preposition, WordType::Adjective, WordType::VerbPl]),
    MultiDefWord::new("down",    vec![WordType::Adverb,      WordType::Preposition, WordType::Adjective, WordType::VerbPl]),
    MultiDefWord::new("in",      vec![WordType::Preposition, WordType::Adverb,      WordType::Adjective]),
    MultiDefWord::new("out",     vec![WordType::Adverb,      WordType::Preposition, WordType::Adjective]),
    MultiDefWord::new("on",      vec![WordType::Preposition, WordType::Adverb,      WordType::Adjective]),
    MultiDefWord::new("off",     vec![WordType::Adverb,      WordType::Preposition, WordType::Adjective]),
    MultiDefWord::new("over",    vec![WordType::Preposition, WordType::Adverb,      WordType::Adjective]),
    MultiDefWord::new("under",   vec![WordType::Preposition, WordType::Adverb,      WordType::Adjective]),
    MultiDefWord::new("through", vec![WordType::Preposition, WordType::Adverb,      WordType::Adjective]),
    MultiDefWord::new("around",  vec![WordType::Preposition, WordType::Adverb,      WordType::Adjective]),
    MultiDefWord::new("still",   vec![WordType::Adverb,      WordType::Adjective,   WordType::VerbPl]),
    MultiDefWord::new("just",    vec![WordType::Adverb,      WordType::Adjective]),
    MultiDefWord::new("only",    vec![WordType::Adverb,      WordType::Adjective,   WordType::Conjunction]),
    MultiDefWord::new("back",    vec![WordType::Adverb,      WordType::NounSg,      WordType::Adjective]),
    
    // Additional common short words
    MultiDefWord::new("best",    vec![WordType::Adjective,   WordType::NounSg,      WordType::Adverb]),
    MultiDefWord::new("better",  vec![WordType::Adjective,   WordType::NounSg,      WordType::Adverb]),
    MultiDefWord::new("good",    vec![WordType::Adjective,   WordType::NounSg]),
    MultiDefWord::new("well",    vec![WordType::Adverb,      WordType::Adjective,   WordType::NounSg]),
    MultiDefWord::new("long",    vec![WordType::Adjective,   WordType::Adverb,      WordType::VerbPl]),
    MultiDefWord::new("short",   vec![WordType::Adjective,   WordType::NounSg,      WordType::Adverb]),
    MultiDefWord::new("fine",    vec![WordType::Adjective,   WordType::NounSg,      WordType::Adverb]),
    MultiDefWord::new("great",   vec![WordType::Adjective,   WordType::NounSg]),
    MultiDefWord::new("little",  vec![WordType::Adjective,   WordType::NounSg,      WordType::Adverb]),
    MultiDefWord::new("much",    vec![WordType::Adjective,   WordType::NounSg,      WordType::Adverb]),
    MultiDefWord::new("near",    vec![WordType::Preposition, WordType::Adjective,   WordType::Adverb]),
    MultiDefWord::new("next",    vec![WordType::Adjective,   WordType::Preposition, WordType::Adverb]),
    MultiDefWord::new("past",    vec![WordType::Preposition, WordType::Adjective,   WordType::NounSg]),
    MultiDefWord::new("since",   vec![WordType::Preposition, WordType::Conjunction, WordType::Adverb]),
    MultiDefWord::new("round",   vec![WordType::Adjective,   WordType::Preposition, WordType::NounSg, WordType::VerbPl]),

    // =====================================================
    // INTERJECTIONS (exclamations, fillers)
    // =====================================================
    MultiDefWord::new("oh",       vec![WordType::Interjection, WordType::PronounSubj]),
    MultiDefWord::new("ah",       vec![WordType::Interjection]),
    MultiDefWord::new("wow",      vec![WordType::Interjection]),
    MultiDefWord::new("hey",      vec![WordType::Interjection]),
    MultiDefWord::new("hi",       vec![WordType::Interjection]),
    MultiDefWord::new("hello",    vec![WordType::Interjection, WordType::NounSg]),
    MultiDefWord::new("well",     vec![WordType::Interjection, WordType::Adverb, WordType::Adjective, WordType::NounSg]),
    MultiDefWord::new("so",       vec![WordType::Conjunction, WordType::Adverb, WordType::Interjection]),
    MultiDefWord::new("now",      vec![WordType::Adverb, WordType::Interjection]),
    MultiDefWord::new("there",    vec![WordType::Adverb, WordType::Interjection]),
    MultiDefWord::new("why",      vec![WordType::Adverb, WordType::Interjection]), // "Why, I never!"

    // =====================================================
    // MODAL-LIKE WORDS (semi-modals and quasi-modals)
    // =====================================================
    MultiDefWord::new("need",     vec![WordType::VerbPl, WordType::Auxiliary, WordType::NounSg]),
    MultiDefWord::new("dare",     vec![WordType::VerbPl, WordType::Auxiliary]),
    MultiDefWord::new("used",     vec![WordType::VerbPast, WordType::Adjective]), // "used to"
    MultiDefWord::new("ought",    vec![WordType::Auxiliary]),
]);

/// Load all multi-definition words into the lexicon using each word's default type.
/// Call this LAST in load_all() so it doesn't get overwritten by other loaders.
pub fn load_multi_def_words(lexicon: &mut Lexicon) {
    for entry in MULTI_DEF_WORDS.iter() {
        lexicon.add_word_types(entry.word, entry.types.clone());
    }
    println!("✓ Loaded {} multi-definition words", MULTI_DEF_WORDS.len());
}

/// Context-sensitive disambiguation for a word known to be multi-definition.
/// Returns the most likely WordType given the surrounding words.
pub fn disambiguate(
    lexicon: &Lexicon,
    word: &str,
    prev_word: Option<&str>,
    next_word: Option<&str>,
) -> Option<WordType> {
    let entry = MULTI_DEF_WORDS.iter().find(|e| e.word == word)?;

    // Special handling for "that" as a conjunction/relative pronoun
    if word == "that" {
        // If followed by a determiner + noun or pronoun + verb, likely a conjunction
        if let Some(next) = next_word {
            if lexicon.has_type(next, &WordType::Determiner) {
                return Some(WordType::Conjunction);
            }
            if lexicon.has_type(next, &WordType::PronounSubj) || 
               lexicon.has_type(next, &WordType::PronounSg3) {
                return Some(WordType::Conjunction);
            }
        }
        // Default for "that" as determiner when followed by a noun
        if let Some(next) = next_word {
            if lexicon.has_type(next, &WordType::NounSg) || 
               lexicon.has_type(next, &WordType::NounPl) {
                return Some(WordType::Determiner);
            }
        }
    }

    // =====================================================
    // SPECIAL HANDLING FOR WH- WORDS IN QUESTIONS
    // If the word is a QuestionWord and appears at the start of input,
    // or after nothing, prefer QuestionWord
    // =====================================================
    if entry.types.contains(&WordType::QuestionWord) {
        // At the beginning of a sentence (no previous word)
        if prev_word.is_none() {
            return Some(WordType::QuestionWord);
        }
        // After a preposition (for echo questions like "with who?")
        if let Some(prev) = prev_word {
            if lexicon.has_type(prev, &WordType::Preposition) {
                return Some(WordType::QuestionWord);
            }
        }
    }

    // Rule 1: After a determiner → noun
    if let Some(prev) = prev_word {
        if lexicon.has_type(prev, &WordType::Determiner)
            && entry.types.contains(&WordType::NounSg)
        {
            return Some(WordType::NounSg);
        }
    }

    // Rule 2: After a possessive → noun
    const POSSESSIVES: &[&str] = &["my", "your", "his", "her", "its", "our", "their"];
    if let Some(prev) = prev_word {
        if POSSESSIVES.contains(&prev) && entry.types.contains(&WordType::NounSg) {
            return Some(WordType::NounSg);
        }
    }

    // Rule 3: After an adjective → noun
    if let Some(prev) = prev_word {
        if lexicon.has_type(prev, &WordType::Adjective)
            && entry.types.contains(&WordType::NounSg)
        {
            return Some(WordType::NounSg);
        }
    }

    // Rule 4: After a subject or Sg3 pronoun → verb
    if let Some(prev) = prev_word {
        if lexicon.has_type(prev, &WordType::PronounSubj) || lexicon.has_type(prev, &WordType::PronounSg3) {
            if entry.types.contains(&WordType::VerbPl) {
                return Some(WordType::VerbPl);
            }
            if entry.types.contains(&WordType::VerbSg) {
                return Some(WordType::VerbSg);
            }
        }
    }

    // Rule 5: Before a singular noun → adjective
    if let Some(next) = next_word {
        if lexicon.has_type(next, &WordType::NounSg)
            && entry.types.contains(&WordType::Adjective)
        {
            return Some(WordType::Adjective);
        }
    }

    // Rule 6: Before a verb → pronoun subject, then noun subject
    if let Some(next) = next_word {
        if lexicon.has_type(next, &WordType::VerbSg) ||
           lexicon.has_type(next, &WordType::VerbPl) ||
           lexicon.has_type(next, &WordType::VerbBe) ||
           lexicon.has_type(next, &WordType::VerbIng) {
            if entry.types.contains(&WordType::PronounSubj) {
                return Some(WordType::PronounSubj);
            }
            if entry.types.contains(&WordType::NounSg) {
                return Some(WordType::NounSg);
            }
        }
    }

    // Rule 7: After a preposition → noun, then object pronoun
    if let Some(prev) = prev_word {
        if lexicon.has_type(prev, &WordType::Preposition) {
            if entry.types.contains(&WordType::NounSg) {
                return Some(WordType::NounSg);
            }
            if entry.types.contains(&WordType::PronounObj) {
                return Some(WordType::PronounObj);
            }
        }
    }

    // Rule 8: After "to" → verb base form (infinitive)
    if prev_word == Some("to") && entry.types.contains(&WordType::VerbPl) {
        return Some(WordType::VerbPl);
    }

    // Default: first type in the list
    Some(entry.default.clone())
}

/// Get all possible types for a multi-definition word.
pub fn get_possible_types(word: &str) -> Vec<WordType> {
    MULTI_DEF_WORDS
        .iter()
        .find(|e| e.word == word)
        .map(|e| e.types.clone())
        .unwrap_or_default()
}

/// Check if a word has multiple possible parts of speech.
pub fn is_multi_def(word: &str) -> bool {
    MULTI_DEF_WORDS.iter().any(|e| e.word == word)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lexicon::Lexicon;

    #[test]
    fn test_wh_words_have_questionword() {
        let wh_words = vec!["where", "when", "why", "how", "what", "which", "who", "whom", "whose"];
        
        for word in wh_words {
            let types = get_possible_types(word);
            assert!(types.contains(&WordType::QuestionWord), 
                "Word '{}' should have QuestionWord type but has {:?}", word, types);
        }
    }

    #[test]
    fn test_multi_def_lookup() {
        assert!(is_multi_def("run"));
        assert!(is_multi_def("fast"));
        assert!(is_multi_def("my"));
        assert!(is_multi_def("that"));
        assert!(is_multi_def("mother"));
        assert!(is_multi_def("where"));
        assert!(is_multi_def("why"));
        assert!(!is_multi_def("definitely_not_ambiguous"));
    }

    #[test]
    fn test_possible_types() {
        let types = get_possible_types("that");
        assert!(types.contains(&WordType::Determiner));
        assert!(types.contains(&WordType::PronounSubj));
        assert!(types.contains(&WordType::Conjunction));
        assert!(types.contains(&WordType::PronounObj));
    }
    
    #[test]
    fn test_new_multi_def_words() {
        assert!(is_multi_def("bark"));
        assert!(is_multi_def("criminal"));
        assert!(is_multi_def("close"));
        assert!(is_multi_def("best"));
        assert!(is_multi_def("enough"));
        
        let types = get_possible_types("best");
        assert!(types.contains(&WordType::Adjective));
        assert!(types.contains(&WordType::NounSg));
        assert!(types.contains(&WordType::Adverb));
    }
}