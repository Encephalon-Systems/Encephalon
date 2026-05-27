// lexicon/adverbs/connective.rs - Connective adverbs (linking ideas)

use super::super::{Lexicon, WordType};

fn add(lexicon: &mut Lexicon, words: &[&str]) -> usize {
    for w in words {
        lexicon.add_word(w, WordType::Adverb);
    }
    words.len()
}

pub fn load(lexicon: &mut Lexicon) -> usize {
    let mut count = 0;
    
    // Logical connective adverbs (cause/effect)
    count += add(lexicon, &[
        "therefore", "thus", "hence", "consequently", "accordingly",
        "as a result", "for this reason", "thereupon", "whereupon",
        "ergo", "thence", "thenceforth", "therefor", "wherefore",
    ]);
    
    // Contrastive connective adverbs
    count += add(lexicon, &[
        "however", "nevertheless", "nonetheless", "notwithstanding",
        "conversely", "alternatively", "instead", "rather", "contrarily",
        "oppositely", "differently", "otherwise", "whereas", "whilst",
        "albeit", "although", "though", "even so", "be that as it may",
        "in contrast", "on the contrary", "on the other hand",
    ]);
    
    // Additive connective adverbs
    count += add(lexicon, &[
        "furthermore", "moreover", "additionally", "besides", "also",
        "likewise", "similarly", "equally", "correspondingly", "identically",
        "uniformly", "consistently", "in addition", "as well", "too",
        "further", "plus", "and", "nor", "not only", "but also",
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
        "proportionally", "analogously", "correspondingly", "identically",
        "uniformly", "consistently", "inversely", "reciprocally",
        "conversely", "oppositely", "differently", "alternatively",
    ]);
    
    // Exemplifying connective adverbs
    count += add(lexicon, &[
        "for example", "for instance", "namely", "specifically",
        "particularly", "in particular", "especially", "notably",
        "particularly", "chiefly", "principally", "primarily",
        "predominantly", "essentially", "fundamentally",
    ]);
    
    // Summarizing connective adverbs
    count += add(lexicon, &[
        "overall", "altogether", "all in all", "in summary", "to summarize",
        "in conclusion", "finally", "ultimately", "in essence", "basically",
        "fundamentally", "essentially", "substantially", "effectively",
        "practically", "virtually", "in short", "briefly", "concisely",
    ]);
    
    // Clarifying/restating connective adverbs
    count += add(lexicon, &[
        "specifically", "particularly", "namely", "i.e.", "that is",
        "in other words", "to clarify", "to explain", "specifically",
        "particularly", "notably", "especially", "chiefly", "principally",
        "primarily", "predominantly", "precisely", "exactly", "strictly",
    ]);
    
    // Conditional connective adverbs
    count += add(lexicon, &[
        "accordingly", "consequently", "subsequently", "ergo", "then",
        "hence", "thus", "therefore", "wherefore", "thereupon",
    ]);
    
    count
}