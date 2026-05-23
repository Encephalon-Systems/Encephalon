// lexicon/nouns/sublexicon/people.rs

use super::super::super::{Lexicon, WordType};

fn add(lexicon: &mut Lexicon, words: &[&str]) {
    for w in words {
        lexicon.add_word(w, WordType::NounSg);
    }
}

pub fn load(lexicon: &mut Lexicon) {
    add(lexicon, &[
        // Core people
        "man", "woman", "person", "child", "baby", "boy", "girl", "adult",

        // Social roles
        "teacher", "student", "parent", "friend", "enemy", "neighbor",

        // Occupations A–G
        "agent", "artist", "author", "baker", "banker", "builder", "buyer",
        "caller", "captain", "chef", "clerk", "coach",
        "dancer", "dealer", "designer", "developer", "director", "driver",

        // Occupations E–G
        "editor", "engineer", "farmer", "founder", "guard",

        // Occupations H–L
        "helper", "hunter", "instructor", "investor",
        "judge", "keeper", "leader", "learner", "listener",

        // Occupations M–R
        "maker", "manager", "mentor",
        "officer", "owner", "painter", "partner", "pilot", "plumber",
        "principal", "professor",
        "reader", "reporter", "researcher", "runner",

        // Occupations S–Z
        "scientist", "seller", "singer", "soldier", "speaker", "supplier",
        "teacher", "thinker", "trainer",
        "user", "viewer", "visitor", "volunteer", "voter",
        "winner", "worker", "writer",
        
        // =====================================================
        // FAMILIAL NOUNS (family relationships)
        // =====================================================
        
        // Immediate family
        "mother", "mom", "mommy", "mama", "mothers",
        "father", "dad", "daddy", "papa", "fathers",
        "parent", "parents",
        "brother", "brothers", "sibling",
        "sister", "sisters",
        "child", "children", "kid", "kids",
        "son", "sons", "daughter", "daughters",
        
        // Extended family
        "grandmother", "grandma", "granny", "nana", "grandmothers",
        "grandfather", "grandpa", "gramps", "grandfathers",
        "grandparent", "grandparents",
        "grandson", "grandsons", "granddaughter", "granddaughters",
        "uncle", "uncles",
        "aunt", "aunts", "auntie",
        "cousin", "cousins",
        "nephew", "nephews",
        "niece", "nieces",
        
        // In-laws
        "motherinlaw", "mother_in_law", "mothers_in_law",
        "fatherinlaw", "father_in_law", "fathers_in_law",
        "brotherinlaw", "brother_in_law", "brothers_in_law",
        "sisterinlaw", "sister_in_law", "sisters_in_law",
        "soninlaw", "son_in_law", "sons_in_law",
        "daughterinlaw", "daughter_in_law", "daughters_in_law",
        
        // Step family
        "stepmother", "stepmom", "stepmothers",
        "stepfather", "stepdad", "stepfathers",
        "stepbrother", "stepbrothers",
        "stepsister", "stepsisters",
        "stepson", "stepsons",
        "stepdaughter", "stepdaughters",
        "stepparent", "stepparents",
        
        // Other relationships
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
        
        // Ancestors & descendants
        "ancestor", "ancestors",
        "descendant", "descendants",
        "greatgrandmother", "great_grandmother", "great_grandmothers",
        "greatgrandfather", "great_grandfather", "great_grandfathers",
        "greatgrandparent", "great_grandparent", "great_grandparents",
        
        // Plural forms for family
        "families",
    ]);
    
    // Also add irregular plural forms separately
    lexicon.add_word("children", WordType::NounPl);
    lexicon.add_word("women", WordType::NounPl);
    lexicon.add_word("men", WordType::NounPl);
    lexicon.add_word("people", WordType::NounPl);
    lexicon.add_word("wives", WordType::NounPl);
}