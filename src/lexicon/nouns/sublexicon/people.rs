// lexicon/nouns/sublexicon/people.rs - People with Human/Animate semantics

use super::super::super::{Lexicon, WordType};

fn add_human(lexicon: &mut Lexicon, word: &str) {
    lexicon.add_word(word, WordType::NounSg);
    super::super::animacy::tag(word, super::super::animacy::Animacy::Animate);
}

fn add_many(lexicon: &mut Lexicon, words: &[&str]) {
    for w in words {
        add_human(lexicon, w);
    }
}

pub fn load(lexicon: &mut Lexicon) {
    // =====================================================
    // BASIC PEOPLE TERMS
    // =====================================================
    
    add_many(lexicon, &[
        "person", "people", "human", "individual", "someone", "somebody",
        "anyone", "anybody", "no one", "nobody", "everyone", "everybody",
        "adult", "teen", "teenager", "youth", "kid", "child", "children",
        "baby", "infant", "toddler", "boy", "girl", "man", "woman", "guy", "gal",
        "senior", "elder", "elderly",
        "outcast", "outsider", "oaf", "rabbi", "waif",
        "crony", "hooligan", "vagabond", "veteran", "wizard", "zealot",
        "soprano", "oracle", "sentinel", "overlord",
        "prisoner", "captive", "refugee", "survivor", "victim", "perpetrator",
        "abolitionist", "slaveholder", "slave", "fugitive", "settler",
        "immigrant", "emigrant", "citizen", "civilian", "comrade",
        "couple", "negro", "general", "colonel", "officer", "commander",
        "lieutenant", "sergeant", "guard", "informant", "spy", "rebel",
        "activist", "communist", "socialist", "nationalist", "fascist",
        "enslaver", "god", "freedpeople", "freedman", "freedwoman",
    ]);

    // Demonyms / ethnic & group nouns. These double as adjectives (registered
    // lowercase in adjectives/origin.rs); here they get their personal-noun
    // reading ("an American", "the Germans", "Jews were deported") plus animacy
    // and an auto-generated plural.
    add_many(lexicon, &[
        "american", "german", "british", "english", "french", "russian",
        "italian", "spanish", "polish", "japanese", "european", "african",
        "jew", "nazi", "soviet",
    ]);
    
    // =====================================================
    // OCCUPATIONS
    // =====================================================
    
    let occupations = vec![
        "accountant", "actor", "actress", "agent", "architect", "artist", 
        "attorney", "author", "baker", "banker", "barber", "bartender", 
        "builder", "businessman", "businesswoman", "butcher", "buyer",
        "caller", "captain", "carpenter", "cashier", "ceo", "chef", 
        "chemist", "clerk", "coach", "cook", "counselor", "dancer", 
        "dealer", "dentist", "designer", "developer", "director", 
        "doctor", "driver", "editor", "electrician", "employee", 
        "employer", "engineer", "entrepreneur", "executive", "farmer", 
        "firefighter", "fisherman", "founder", "gardener", "guard", 
        "guide", "hairdresser", "helper", "hunter", "instructor", 
        "investor", "janitor", "journalist", "judge", "keeper", 
        "laborer", "lawyer", "leader", "learner", "librarian", 
        "listener", "manager", "mechanic", "mentor", "merchant", 
        "messenger", "model", "musician", "nurse", "officer", 
        "operator", "owner", "painter", "parent", "partner", 
        "pharmacist", "photographer", "pilot", "plumber", "poet", 
        "police", "politician", "president", "priest", "principal", 
        "printer", "professor", "programmer", "receptionist", 
        "reporter", "researcher", "runner", "salesman", "scientist", 
        "secretary", "seller", "server", "singer", "soldier", 
        "speaker", "student", "supervisor", "supplier", "surgeon", 
        "teacher", "technician", "therapist", "trainer", "translator", 
        "traveler", "tutor", "user", "veterinarian", "viewer", 
        "visitor", "volunteer", "voter", "waiter", "waitress", 
        "winner", "worker", "writer", "donor", "grocer",
        "mailman", "mailwoman", "postman", "postwoman", "courier",
        "astronaut", "carrier", "clerk",
        // Specialist professions mirrored into thesaurus/nouns/occupations.rs
        "pathologist", "obstetrician", "cartoonist", "essayist", "lyricist",
        "screenwriter", "broker", "auditor", "teller", "financier",
        "bricklayer", "draftsman", "archivist", "custodian", "masseur",
        "masseuse", "magician", "acrobat", "juggler", "vendor", "wholesaler",
        "retailer", "dispatcher", "physicist", "astronomer", "geologist",
        "meteorologist", "goldsmith", "gunsmith",
    ];
    add_many(lexicon, &occupations);

    // Medical specialists, performing/visual artists, and skilled trades.
    add_many(lexicon, &[
        "psychiatrist", "psychologist", "pediatrician", "dermatologist",
        "cardiologist", "neurologist", "radiologist", "anesthesiologist",
        "optometrist", "physician", "paramedic", "midwife",
        "violinist", "pianist", "guitarist", "drummer", "cellist", "flutist",
        "composer", "conductor", "vocalist", "soloist", "performer", "comedian",
        "sculptor", "novelist", "playwright", "illustrator", "animator", "curator",
        "welder", "mason", "roofer", "locksmith", "machinist", "blacksmith",
        "surveyor", "contractor", "landscaper", "plasterer", "glazier", "paver",
    ]);

    // =====================================================
    // FAMILY RELATIONS
    // =====================================================
    
    add_many(lexicon, &[
        "ancestor", "aunt", "brother", "child", "cousin", "daughter",
        "descendant", "father", "grandchild", "granddaughter", "grandfather",
        "grandmother", "grandparent", "grandson", "guardian", "husband",
        "in law", "mother", "nephew", "niece", "parent", "relative",
        "sibling", "sister", "son", "spouse", "stepdaughter", "stepfather",
        "stepmother", "stepson", "twin", "uncle", "wife",
        "widow", "widower", "orphan", "fiance", "fiancee", "godparent",
        "godmother", "godfather", "godchild", "stepsister", "stepbrother", "kin",
    ]);
    
    // =====================================================
    // SOCIAL ROLES
    // =====================================================
    
    add_many(lexicon, &[
        "acquaintance", "ally", "ambassador", "assistant", "associate",
        "boss", "captain", "chief", "citizen", "client", "colleague",
        "companion", "comrade", "customer", "delegate", "deputy",
        "director", "enemy", "fellow", "follower", "friend", "guest",
        "helper", "host", "intern", "leader", "manager", "member",
        "mentor", "neighbor", "partner", "patient", "peer", "prospect",
        "recruit", "representative", "resident", "rival", "servant",
        "slave", "stranger", "subordinate", "superior", "supervisor",
        "teammate", "tenant", "trainer", "trustee", "visitor",
        "alien", "foreigner", "immigrant", "newcomer", "outsider",
        "knight", "squire", "noble", "peasant", "monk", "nun",
        "warrior", "soldier", "sailor", "scout", "ranger", "pioneer",
    ]);

    // =====================================================
    // CHARACTERIZATIONS
    // =====================================================
    add_many(lexicon, &[
        "idiot", "fool", "genius", "expert", "coward", "hero", "villain",
        "jerk", "brat", "rascal", "scoundrel", "drunkard",
    ]);
}