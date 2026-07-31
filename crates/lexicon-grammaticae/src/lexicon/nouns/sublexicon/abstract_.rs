// lexicon/nouns/sublexicon/abstract_.rs - Abstract concepts with Abstract semantics

use super::super::super::{Lexicon, WordType};

fn add_abstract(lexicon: &mut Lexicon, word: &str) {
    lexicon.add_word(word, WordType::NounSg);
    super::super::animacy::tag(word, super::super::animacy::Animacy::Inanimate);
}

fn add_many(lexicon: &mut Lexicon, words: &[&str]) {
    for w in words {
        add_abstract(lexicon, w);
    }
}

pub fn load(lexicon: &mut Lexicon) {
    load_emotions(lexicon);
    load_thoughts(lexicon);
    load_qualities(lexicon);
    load_relations(lexicon);
    load_events(lexicon);
    load_time(lexicon);
    load_quantities(lexicon);
    load_communication(lexicon);
    load_society(lexicon);
    load_business(lexicon);
    load_technology(lexicon);
    load_science(lexicon);
    load_art(lexicon);
    load_philosophy(lexicon);
    load_corpus_extra(lexicon);
}

/// Corpus-harvested common nouns (biographical/historical prose) whose thesaurus
/// entries live in `thesaurus/nouns/history.rs`. `democrat`/`deed`/`standard`
/// already had thesaurus entries; the rest are added there alongside this.
fn load_corpus_extra(lexicon: &mut Lexicon) {
    add_many(lexicon, &[
        "democrat", "deed", "standard", "corps", "emphasis", "hierarchy",
        "memoir", "attitude", "cult", "uniform", "klansman", "prostitute",
        "degeneracy", "birthday", "mountaintop", "deportation", "informant",
        "hypocrisy", "hubris", "origin", "refusal", "martyrdom", "atrocity",
        // Verb-homographs that lacked a noun reading, so "the crowd"/"the vote"/
        // "the name" mis-tagged as verbs after a determiner (rule 1d needs a noun
        // reading to fire). Audit-harvested from history_files.
        "crowd", "vote", "title", "farm", "name", "address", "text", "copy",
        "post", "panic",
        // Second audit pass (files 18-31) — more verb-only homographs.
        "release", "promise", "charge", "retreat", "conflict", "exile",
        "command", "control", "rise", "fall", "reform", "decrease", "blow",
        // Third audit pass (files 32-51).
        "fight", "assault", "medal",
        // Fourth audit pass (files 52-61).
        "way", "process", "traffic", "visit", "source", "pledge", "mail",
        "gospel", "account",
        // Fifth audit pass (files 62-71).
        "legacy", "bomb", "blast", "arrest",
        // Final audit pass (files 72-81).
        "attempt", "watershed", "lash",
        // Vocab-dump harvest (2026-06-24): real English nouns the corpus uses that
        // tagged Unknown. Abstract/common nouns (person-nouns go in people.rs).
        "literacy", "anguish", "contempt", "consensus", "supremacy", "urgency",
        "unease", "scandal", "directive", "dynamics", "thesis", "pseudonym",
        "agronomy", "parish", "gunpoint", "schoolhouse", "guideline", "timetable",
        "dismissal", "retrial",
        // English common nouns surfaced by sentence-initial capitalization in the
        // name harvest (proper-noun filter excluded them; they belong here).
        "anatomy", "bugle", "cooperative", "fatherland", "lookout", "takeaway",
        "ark", "hajj", "creed", "deathbed",
        // Verb-list noun pollution fix: "version" was registered only as a verb,
        // so "the Gage version" mis-tagged version/VerbBase.
        "version",
        // Prose-scan harvest (2026-07-16): verb-list-only words whose noun
        // reading is the common one, so "asked for details" / "gained skills"
        // tagged the object as a finite verb and the sentence was rejected. A
        // noun reading is what lets the nominal-repair rules (0-prep, 0-adj,
        // 0-pre, 1c) fire at all — they all gate on `can_be_noun`. The verb
        // reading stays primary for the genuine homographs (act/detail/paste/
        // refrain/rumor), so "she details the plan" still parses as a verb.
        // (paste was considered and REJECTED: in the corpus it is a genuine
        // imperative verb — Paste an authoritative transcript below — so a noun
        // reading would be the mis-tag.)
        "detail", "rumor", "act", "refrain",
        // Pure nouns scrubbed from the verb list in the same pass ("to skill"
        // is not English) — see verbs::tests::scrubbed_words_are_nouns_not_verbs.
        "skill",
    ]);
}

fn load_emotions(lexicon: &mut Lexicon) {
    add_many(lexicon, &[
        "love", "hate", "fear", "anger", "joy", "sadness",
        "happiness", "excitement", "anxiety", "stress", "worry", "concern",
        "peace", "calm", "serenity", "tranquility", "stillness",
        "pride", "shame", "guilt", "regret", "remorse", "sorrow",
        "hope", "despair", "optimism", "pessimism", "confidence", "doubt",
        "trust", "mistrust", "faith", "belief", "conviction", "certainty",
        "loneliness", "isolation", "belonging", "connection", "intimacy",
        "curiosity", "wonder", "awe", "amazement", "astonishment",
        "boredom", "apathy", "indifference", "ennui", "listlessness",
        "gratitude", "appreciation", "thankfulness", "blessing",
        "sympathy", "empathy", "compassion", "kindness", "generosity",
    ]);
}

fn load_thoughts(lexicon: &mut Lexicon) {
    add_many(lexicon, &[
        "thought", "idea", "concept", "notion", "impression", "perception",
        "belief", "opinion", "view", "perspective", "standpoint", "outlook",
        "knowledge", "wisdom", "intelligence", "understanding", "comprehension",
        "memory", "recollection", "remembrance", "reminder", "flashback",
        "dream", "fantasy", "imagination", "vision", "hallucination",
        "plan", "goal", "objective", "aim", "target", "purpose",
        "decision", "choice", "option", "alternative", "selection",
        "reason", "logic", "rationale", "justification", "explanation",
        "secret", "mystery", "puzzle", "enigma", "riddle", "conundrum",
        "truth", "fact", "reality", "certainty", "absoluteness",
        "extent", "verge", "brink",
        "something", "anything", "everything", "nothing",
        "lie", "falsehood", "deception", "illusion", "misconception",
    ]);
}

fn load_qualities(lexicon: &mut Lexicon) {
    add_many(lexicon, &[
        "quality", "characteristic", "trait", "attribute", "feature", "property",
        "goodness", "badness", "excellence", "perfection", "flawlessness",
        "beauty", "ugliness", "elegance", "grace", "charm", "appeal",
        "strength", "weakness", "power", "force", "energy", "might",
        "speed", "quickness", "swiftness", "rapidity", "velocity",
        "size", "dimension", "measurement", "magnitude", "scale",
        "color", "hue", "shade", "tint", "tone", "pigment",
        "shape", "form", "figure", "outline", "silhouette", "contour",
        "texture", "feel", "touch", "sensation", "surface", "grain",
        "sound", "noise", "tone", "pitch", "volume", "resonance",
        "taste", "flavor", "savor", "tang", "relish", "zest",
        "smell", "odor", "scent", "fragrance", "aroma", "stink",
        // Character virtues & vices
        "honesty", "loyalty", "courage", "patience", "generosity", "humility",
        "kindness", "compassion", "integrity", "diligence", "modesty", "sincerity",
        "arrogance", "jealousy", "envy", "greed", "pride", "vanity",
        "cowardice", "cruelty", "laziness", "stubbornness", "selfishness", "deceit",
        "flaw", "mood", "truce", "wrath", "zeal", "fate",
        "repercussion", "respite", "retrospect", "reproof", "reflux", "reentry", "requiem", "revue",
        "oversight", "overview", "overtone", "overkill", "overtime", "disadvantage",
        "precis", "pretext",
        // States & abstract conditions
        "risk", "danger", "hazard", "safety", "threat", "peril",
        "sanity", "insanity", "madness", "separation", "division", "isolation",
        // Abstract nouns formerly mistagged as verbs.
        "gist", "ego", "ilk", "dogma", "jargon", "omen", "ruse", "latitude", "rebirth",
    ]);
}

fn load_relations(lexicon: &mut Lexicon) {
    add_many(lexicon, &[
        "relation", "relationship", "connection", "link", "bond", "tie",
        "friendship", "companionship", "fellowship", "camaraderie", "solidarity",
        "partnership", "alliance", "coalition", "union", "association",
        "marriage", "wedlock", "matrimony", "union", "bond", "coupling",
        "family", "kinship", "bloodline", "ancestry", "heritage", "lineage",
        "community", "society", "population", "public", "citizenry",
        "team", "group", "crew", "squad", "troop", "band",
        "organization", "institution", "establishment", "enterprise",
        "government", "administration", "regime", "authority", "leadership",
        "country", "nation", "state", "realm", "kingdom", "empire",
        "world", "earth", "globe", "planet", "universe", "cosmos",
    ]);
}

fn load_events(lexicon: &mut Lexicon) {
    add_many(lexicon, &[
        "event", "occasion", "happening", "occurrence", "incident", "episode",
        "party", "celebration", "festival", "gathering", "get together", "social",
        "meeting", "conference", "convention", "summit", "forum", "symposium",
        "concert", "performance", "show", "gig", "recital", "production",
        "sports event", "game", "match", "tournament", "competition", "contest",
        "wedding", "ceremony", "ritual", "rite", "service", "observance",
        "funeral", "memorial", "service", "celebration of life", "wake",
        "holiday", "vacation", "break", "time off", "leave", "recess",
        "disaster", "catastrophe", "tragedy", "calamity", "mishap", "accident",
        "crisis", "emergency", "critical situation", "urgent matter",
        "problem", "issue", "difficulty", "dilemma", "predicament", "obstacle", "setback",
        // Common event/outcome nouns (formerly mistagged as verbs).
        "outcome", "outbreak", "outburst", "outcry", "outing", "outlay",
        "onslaught", "turmoil", "dogfight", "downturn",
        // Historical/political events (verb homographs keep their verb sense;
        // these add the noun reading so "the purge", "a march", "the uprising"
        // resolve as nouns).
        "purge", "march", "uprising", "rebellion", "revolt", "revolution",
        "massacre", "genocide", "persecution", "raid", "invasion", "escape",
        "rescue", "execution", "deportation", "liberation", "surrender",
    ]);
}

fn load_time(lexicon: &mut Lexicon) {
    add_many(lexicon, &[
        "time", "duration", "period", "span", "interval", "stretch", "era", "epoch", "age",
        "moment", "instant", "second", "minute", "hour", "day",
        "week", "month", "year", "decade", "century", "millennium",
        "past", "present", "future", "now", "then", "later",
        "beginning", "start", "commencement", "onset", "outset",
        "end", "conclusion", "termination", "completion", "finish",
        "morning", "afternoon", "evening", "night", "midnight", "noon",
        "today", "tomorrow", "yesterday", "tonight", "daybreak", "sunrise",
        "sunset", "dusk", "dawn", "twilight", "gloaming", "crepuscule",
        "deadline", "due date", "cutoff", "time limit", "target date",
        "delay", "postponement", "deferral", "extension", "reprieve",
        "wait", "pause", "break", "intermission", "interruption", "hiatus",
    ]);
}

fn load_quantities(lexicon: &mut Lexicon) {
    add_many(lexicon, &[
        "number", "count", "total", "sum", "quantity", "amount",
        "majority", "minority", "plurality", "most", "some", "few",
        "all", "none", "some", "any", "each", "every",
        "half", "quarter", "third", "fifth", "tenth", "hundredth",
        "dozen", "score", "gross", "myriad", "multitude", "myriad",
        "infinity", "eternity", "perpetuity", "endlessness", "limitlessness",
    ]);
}

fn load_communication(lexicon: &mut Lexicon) {
    add_many(lexicon, &[
        "communication", "message", "signal", "transmission", "broadcast",
        "word", "term", "expression", "phrase", "sentence", "statement",
        "preposition", "proverb", "saying", "adage", "maxim",
        "language", "tongue", "dialect", "vernacular", "slang", "jargon",
        "speech", "talk", "conversation", "dialogue", "discussion", "debate",
        "story", "narrative", "tale", "legend", "myth", "fable",
        "news", "information", "data", "intelligence", "report", "update",
        "propaganda", "rhetoric", "doctrine", "ideology", "manifesto", "decree",
        "question", "query", "inquiry", "interrogation", "request", "demand",
        "answer", "reply", "response", "reaction", "feedback", "acknowledgment",
        "greeting", "salutation", "welcome", "hello", "goodbye", "farewell",
        "compliment", "praise", "flattery", "commendation", "admiration",
        "insult", "offense", "slight", "snub", "affront", "disrespect",
    ]);
}

fn load_society(lexicon: &mut Lexicon) {
    add_many(lexicon, &[
        "society", "culture", "civilization", "humanity", "mankind",
        "economy", "market", "industry", "commerce", "trade", "business",
        "politics", "government", "policy", "law", "regulation", "rule",
        "democracy", "republic", "monarchy", "dictatorship", "oligarchy", "anarchy",
        "capitalism", "socialism", "communism", "fascism", "federalism", "populism",
        "inflation", "deflation", "recession", "depression", "surplus", "deficit",
        "taxation", "unemployment", "globalization", "election", "campaign", "referendum",
        "enclave", "guild", "quorum", "refuge", "verdict",
        "education", "learning", "schooling", "training", "instruction", "class",
        "poverty", "wealth", "prosperity",
        "science", "research", "study", "investigation", "experiment", "discovery", "spectrum",
        "technology", "innovation", "invention", "device", "machine", "apparatus",
        "art", "music", "literature", "poetry", "dance", "theater",
        "religion", "faith", "belief", "spirituality", "worship", "devotion",
        "sport", "game", "competition", "contest", "tournament", "match",
        "media", "press", "journalism", "broadcasting", "internet", "web",
        "environment", "nature", "ecosystem", "habitat", "wilderness", "earth",
        // Military/institutional and historical-society nouns. "war"/"camp"/
        // "police"/"march" keep their verb senses elsewhere; "role"/"army" were
        // verb-only or unregistered. These give the noun reading prose needs
        // ("the army", "a role", "the camp", "their rights", "the regime").
        "army", "navy", "military", "regime", "empire", "colony", "nation",
        "state", "territory", "border", "frontier",
        "camp", "ghetto", "prison", "garrison",
        "movement", "cause", "struggle", "resistance", "protest", "boycott",
        "freedom", "liberty", "slavery", "abolition", "emancipation",
        "segregation", "discrimination", "racism", "equality", "justice",
        "right", "rights", "role", "status", "rank", "office",
        "antisemitism", "homophobia", "xenophobia", "nationalism", "extremism",
        "putsch", "coup", "reich", "background", "transcript",
        "accusation", "characterization", "euthanasia", "manhunt", "olympics",
        "tactic", "burial", "assembly", "inspectorate", "contingent",
        "affair", "duty", "ethos", "hatred", "lifetime", "custody",
        "intercourse", "clique", "series", "material", "triangle", "demographic",
        "advocate", "impact", "nickname", "exploit", "ordeal",
        "transformation", "transit", "awakening",
    ]);
}

fn load_business(lexicon: &mut Lexicon) {
    add_many(lexicon, &[
        "business", "company", "firm", "enterprise", "corporation", "organization",
        "market", "industry", "sector", "field", "domain", "arena",
        "product", "service", "offering", "solution", "item", "good",
        "customer", "client", "user", "consumer", "buyer", "purchaser",
        "employee", "worker", "staff", "personnel", "laborer", "associate",
        "manager", "supervisor", "director", "executive", "leader", "chief",
        "office", "workspace", "headquarters", "branch", "location", "facility",
        "profit", "revenue", "income", "earnings", "gain", "return",
        "loss", "expense", "cost", "spending", "expenditure", "outlay",
        "investment", "capital", "funds", "money", "cash", "currency", "budget",
        "prize", "reward", "award",
        "contract", "agreement", "deal", "transaction", "sale", "purchase",
    ]);
}

fn load_technology(lexicon: &mut Lexicon) {
    add_many(lexicon, &[
        "technology", "innovation", "invention", "advancement", "breakthrough",
        "software", "program", "application", "app", "tool", "utility",
        "hardware", "device", "machine", "equipment", "apparatus", "instrument",
        "network", "internet", "web", "cloud", "server", "database",
        "system", "platform", "framework", "infrastructure", "architecture",
        "data", "information", "content", "media", "file", "document",
        "code", "script", "program", "routine", "procedure", "algorithm",
        "security", "privacy", "protection", "safety", "defense", "guard",
        "interface", "user interface", "gui", "dashboard", "panel", "console",
    ]);
}

fn load_science(lexicon: &mut Lexicon) {
    add_many(lexicon, &[
        "science", "research", "study", "investigation", "inquiry", "exploration",
        "theory", "hypothesis", "assumption", "premise", "postulate", "principle",
        "experiment", "test", "trial", "analysis", "examination", "observation",
        "discovery", "finding", "result", "conclusion", "determination",
        "biology", "chemistry", "physics", "mathematics", "astronomy", "geology",
        "medicine", "health", "wellness", "healing", "treatment", "therapy",
        "psychology", "mind", "behavior", "cognition", "emotion", "thought",
        "sociology", "society", "culture", "group", "community", "population",
        // More disciplines
        "economics", "linguistics", "anthropology", "archaeology", "botany",
        "zoology", "ecology", "genetics", "neuroscience", "meteorology",
        "algebra", "geometry", "calculus", "trigonometry", "arithmetic", "statistics",
        // Physical concepts
        "gravity", "friction", "velocity", "momentum", "energy", "force",
        "molecule", "atom", "electron", "proton", "neutron", "particle",
        "voltage", "current", "frequency", "wavelength", "mass", "density",
        // Subatomic particles (see src/science/particles.rs for the knowledge base)
        "quark", "photon", "graviton", "gluon", "boson", "fermion", "lepton",
        "hadron", "baryon", "meson", "muon", "neutrino", "positron", "antiparticle",
        "nucleus", "nucleon", "isotope", "ion", "plasma",
        // Chemistry — compounds & substances (see src/science/chemistry)
        "compound", "oxide", "dioxide", "monoxide", "dihydrogen", "hydroxide",
        "acid", "base", "salt", "solution", "mixture", "reaction", "bond",
    ]);
}

fn load_art(lexicon: &mut Lexicon) {
    add_many(lexicon, &[
        "art", "fine art", "visual art", "applied art", "decorative art",
        "painting", "drawing", "sketch", "illustration", "portrait", "landscape",
        "sculpture", "statue", "figure", "carving", "model", "bust",
        "photography", "photo", "picture", "image", "snapshot", "portrait",
        "music", "song", "tune", "melody", "harmony", "rhythm",
        "dance", "choreography", "movement", "step", "routine", "performance",
        "theater", "drama", "play", "performance", "production", "show",
        "film", "movie", "cinema", "motion picture", "video", "clip",
        "literature", "writing", "prose", "poetry", "fiction", "nonfiction",
        "design", "graphic design", "industrial design", "fashion design", "interior design",
    ]);
}

fn load_philosophy(lexicon: &mut Lexicon) {
    add_many(lexicon, &[
        "philosophy", "wisdom", "knowledge", "understanding", "insight", "enlightenment",
        "truth", "reality", "existence", "being", "life", "death",
        "morality", "ethics", "virtue", "right", "wrong", "good", "evil",
        "honor", "honour", "dishonor", "glory", "valor", "will", "last",
        "freedom", "liberty", "independence", "autonomy", "self determination",
        "access", "permission", "entry", "admittance",
        "justice", "fairness", "equality", "equity", "impartiality", "objectivity",
        "meaning", "purpose", "significance", "importance", "value", "worth",
        "mind", "consciousness", "awareness", "perception", "sensation", "feeling",
        "soul", "spirit", "essence", "nature", "character", "identity",
        // "sex" lived ONLY in the verb list, so it could never tag as a noun and
        // "a same sex couple" failed to parse. The verb ("to sex chicks") does
        // not occur in the corpus at all.
        "sex", "gender",
        "reason", "logic", "rationality", "sense", "intellect", "intelligence",
    ]);
}