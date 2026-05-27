// lexicon/prepositions/logical.rs - Logical/causal prepositions

use super::super::{Lexicon, WordType};

fn add(lexicon: &mut Lexicon, words: &[&str]) -> usize {
    for w in words {
        lexicon.add_word(w, WordType::Preposition);
    }
    words.len()
}

pub fn load(lexicon: &mut Lexicon) -> usize {
    let mut count = 0;
    
    // Cause/Reason
    count += add(lexicon, &[
        "because of", "by reason of", "by virtue of", "due to", "for",
        "from", "in consequence of", "in light of", "in view of", "on account of",
        "owing to", "thanks to", "through",
    ]);
    
    // Purpose/Intention
    count += add(lexicon, &[
        "after", "for", "for the purpose of", "in pursuit of", "in search of",
        "in support of", "on", "with an eye to",
    ]);
    
    // Concession/Contrast
    count += add(lexicon, &[
        "despite", "in spite of", "notwithstanding", "regardless of",
    ]);
    
    // Condition
    count += add(lexicon, &[
        "barring", "except", "excepting", "excluding", "including", "save",
        "with", "without",
    ]);
    
    // Reference/Topic
    count += add(lexicon, &[
        "about", "concerning", "of", "on", "regarding", "respecting", "touching",
        "with reference to", "with regard to", "with respect to",
    ]);
    
    // Means/Method
    count += add(lexicon, &[
        "by", "by means of", "by virtue of", "per", "through", "via", "with",
    ]);
    
    // Additional logical prepositions
    count += add(lexicon, &[
        "absent", "according to", "across", "after", "against", "along",
        "alongside", "amid", "amidst", "among", "amongst", "anent",
        "apropos", "as", "as concerns", "as for", "as regards", "as to",
        "as touching", "bar", "but", "circa", "concerning", "considering",
        "counter", "cum", "ere", "ex", "failing", "given", "gone",
        "in reference to", "in relation to", "in respect of", "insofar as",
        "like", "mod", "minus", "pace", "per", "plus", "post", "pre",
        "pro", "qua", "re", "sans", "than", "thru", "touching", "unlike",
        "versus", "vice", "vis-a-vis", "wanting", "whereby", "wherein",
        "whereof", "whereon", "whereto", "whereupon", "wherewith", "withal",
        "worth",
    ]);
    
    count
}