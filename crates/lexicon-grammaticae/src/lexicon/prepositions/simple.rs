// lexicon/prepositions/simple.rs - Simple (single-word) prepositions

use super::super::{Lexicon, WordType};

fn add(lexicon: &mut Lexicon, words: &[&str]) -> usize {
    for w in words {
        lexicon.add_word(w, WordType::Preposition);
    }
    words.len()
}

pub fn load(lexicon: &mut Lexicon) -> usize {
    let mut count = 0;
    
    count += add(lexicon, &[
        // Basic spatial
        "in", "on", "at", "by", "to", "from", "of", "off", "for", "with", 
        "without", "under", "over", "above", "below", "beneath", "underneath", 
        "beside", "besides", "between", "among", "amongst", "through", 
        "throughout", "across", "along", "around", "about", "round", "near", 
        "far", "down", "up", "inside", "outside", "within", "without", "via",
        "circa", "plus", "minus", "times", "per", "versus", "pro", "anti",
        
        // Time prepositions
        "before", "after", "since", "until", "till", "during", "throughout",
        "following", "preceding", "past",
        
        // Logical/Causal
        "despite", "notwithstanding", "regarding", "concerning", "respecting",
        "including", "excluding", "barring", "except", "excepting", "save",
        "unlike", "like", "than", "as", "versus", "via",
        
        // Additional simple prepositions
        "absent", "across", "adown", "amid", "amidst", "anent", "apropos",
        "astride", "athwart", "atop", "bar", "betwixt", "but", "cis", "counter",
        "cum", "ere", "ex", "failing", "forsooth", "given", "gone", "mod",
        "neath", "next", "nigh", "o'er", "onboard", "onto", "opposite", "out",
        "outta", "pace", "pending", "post", "pre", "qua", "re", "sans",
        "thru", "thruout", "thwart", "touching", "toward", "towards",
        "underneath", "unlike", "unto", "upside", "vice", "vis-a-vis",
        "wanting", "whereby", "wherein", "whereof", "whereon", "whereto",
        "whereupon", "wherewith", "withal", "worth",
    ]);
    
    count
}