// lexicon/adverbs/connective.rs - Connective adverbs (linking ideas)

use super::super::{Lexicon, WordType};

fn add(lexicon: &mut Lexicon, words: &[&str]) -> usize {
    for w in words {
        lexicon.add_word(w, WordType::Adverb);
    }
    super::category::tag_many(words, super::category::AdvCategory::CONNECTIVE);
    words.len()
}

pub fn load(lexicon: &mut Lexicon) -> usize {
    let mut count = 0;
    
    // Logical connective adverbs (cause/effect)
    count += add(lexicon, &[
        "therefore", "thus", "hence", "consequently", "accordingly",
    ]);
    
    // Contrastive connective adverbs
    count += add(lexicon, &[
        "however", "nevertheless", "nonetheless", "notwithstanding",
        "conversely", "alternatively", "instead", "rather",
        // Was a bulk-import NOUN, so nobody else came and who else came
        // rejected: a noun after a noun, no predicate.
        "else",
        "differently", "otherwise", "whereas", "whilst",
        "albeit", "although", "though",
    ]);
    
    // Additive connective adverbs
    count += add(lexicon, &[
        "furthermore", "moreover", "additionally", "besides", "also",
        "likewise", "similarly", "equally", "correspondingly", "identically",
        "uniformly", "consistently", "too",
        "further", "plus", "and", "nor",
    ]);
    
    // Sequential connective adverbs
    count += add(lexicon, &[
        "first", "firstly", "second", "secondly", "third", "thirdly",
        "fourth", "fourthly", "fifth", "fifthly", "next", "then",
        "afterwards", "subsequently", "thereafter", "previously",
        "initially", "originally", "formerly", "consequently",
        "last", "lastly", "finally", "ultimately", "eventually",
        "subsequently", "following", "preceding", "prior",
    ]);
    
    // Comparative connective adverbs
    count += add(lexicon, &[
        "similarly", "likewise", "equally", "comparatively", "relatively",
        "proportionally", "correspondingly", "identically",
        "uniformly", "consistently", "inversely", "reciprocally",
        "conversely", "differently", "alternatively",
    ]);
    
    // Exemplifying connective adverbs
    count += add(lexicon, &[
        "namely", "specifically",
        "particularly", "especially", "notably",
        "chiefly", "principally", "primarily",
        "predominantly", "essentially", "fundamentally",
    ]);
    
    // Summarizing connective adverbs
    count += add(lexicon, &[
        "overall", "altogether", "finally", "ultimately", "basically",
        "fundamentally", "essentially", "substantially", "effectively",
        "practically", "virtually", "briefly", "concisely",
    ]);
    
    // Clarifying/restating connective adverbs
    count += add(lexicon, &[
        "specifically", "particularly", "namely",
        "notably", "especially", "chiefly", "principally",
        "primarily", "predominantly", "precisely", "exactly", "strictly",
    ]);
    
    // Conditional connective adverbs
    count += add(lexicon, &[
        "accordingly", "consequently", "subsequently", "then",
        "hence", "thus", "therefore",
    ]);
    
    count
}