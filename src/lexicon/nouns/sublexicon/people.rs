// lexicon/nouns/sublexicon/people.rs - People with Human/Animate semantics

use super::super::super::{Lexicon, WordType};

// Helper to add a word with Human and Animate semantics
fn add_human(lexicon: &mut Lexicon, word: &str) {
    lexicon.add_word(word, WordType::NounSg);
    // Note: Semantic categories will be stored in a separate HashMap
    // For now, we just add the word. Semantics will be implemented later.
}

// Helper to add multiple words
fn add_many(lexicon: &mut Lexicon, words: &[&str]) {
    for w in words {
        add_human(lexicon, w);
    }
}

pub fn load(lexicon: &mut Lexicon) {
    // =====================================================
    // OCCUPATIONS (Human, Animate)
    // =====================================================
    
    let occupations = vec![
        "agent", "artist", "author", "baker", "banker", "builder", "buyer",
        "caller", "captain", "chef", "clerk", "coach",
        "dancer", "dealer", "designer", "developer", "director", "driver",
        "editor", "engineer",
        "farmer", "founder",
        "guard",
        "helper", "hunter",
        "instructor", "investor",
        "judge",
        "keeper",
        "leader", "learner", "listener",
        "maker", "manager", "mentor",
        "officer", "owner",
        "painter", "partner", "pilot", "plumber", "principal", "professor",
        "reader", "reporter", "researcher", "runner",
        "scientist", "seller", "singer", "soldier", "speaker", "supplier",
        "teacher", "thinker", "trainer",
        "user",
        "viewer", "visitor", "volunteer", "voter",
        "winner", "worker", "writer",
    ];
    
    add_many(lexicon, &occupations);
    
    // =====================================================
    // FAMILY RELATIONS (Human, Animate)
    // =====================================================
    
    // Immediate family
    let immediate_family = vec![
        "mother", "mom", "mommy", "mama",
        "father", "dad", "daddy", "papa",
        "parent", "parents",
        "brother", "brothers", "sibling",
        "sister", "sisters",
        "child", "children", "kid", "kids",
        "son", "sons", "daughter", "daughters",
    ];
    add_many(lexicon, &immediate_family);
    
    // Extended family
    let extended_family = vec![
        "grandmother", "grandma", "granny", "nana",
        "grandfather", "grandpa", "gramps",
        "grandparent", "grandparents",
        "grandson", "grandsons", "granddaughter", "granddaughters",
        "uncle", "uncles",
        "aunt", "aunts", "auntie",
        "cousin", "cousins",
        "nephew", "nephews",
        "niece", "nieces",
    ];
    add_many(lexicon, &extended_family);
    
    // In-laws
    let in_laws = vec![
        "motherinlaw", "mother_in_law", "mothers_in_law",
        "fatherinlaw", "father_in_law", "fathers_in_law",
        "brotherinlaw", "brother_in_law", "brothers_in_law",
        "sisterinlaw", "sister_in_law", "sisters_in_law",
        "soninlaw", "son_in_law", "sons_in_law",
        "daughterinlaw", "daughter_in_law", "daughters_in_law",
    ];
    add_many(lexicon, &in_laws);
    
    // Step family
    let step_family = vec![
        "stepmother", "stepmom", "stepmothers",
        "stepfather", "stepdad", "stepfathers",
        "stepbrother", "stepbrothers",
        "stepsister", "stepsisters",
        "stepson", "stepsons",
        "stepdaughter", "stepdaughters",
        "stepparent", "stepparents",
    ];
    add_many(lexicon, &step_family);
    
    // Other relationships
    let relationships = vec![
        "spouse", "spouses",
        "husband", "husbands",
        "wife", "wives",
        "partner", "partners",
        "fiance", "fiances",
        "fiancee", "fiancees",
        "boyfriend", "boyfriends",
        "girlfriend", "girlfriends",
        "ex", "exes",
        "exhusband", "ex_husband", "ex_husbands",
        "exwife", "ex_wife", "ex_wives",
    ];
    add_many(lexicon, &relationships);
    
    // Ancestors & descendants
    let lineage = vec![
        "ancestor", "ancestors",
        "descendant", "descendants",
        "greatgrandmother", "great_grandmother", "great_grandmothers",
        "greatgrandfather", "great_grandfather", "great_grandfathers",
        "greatgrandparent", "great_grandparent", "great_grandparents",
    ];
    add_many(lexicon, &lineage);
    
    // =====================================================
    // IRREGULAR PLURALS
    // =====================================================
    
    lexicon.add_word("children", WordType::NounPl);
    lexicon.add_word("women", WordType::NounPl);
    lexicon.add_word("men", WordType::NounPl);
    lexicon.add_word("people", WordType::NounPl);
    lexicon.add_word("wives", WordType::NounPl);
    lexicon.add_word("families", WordType::NounPl);
}