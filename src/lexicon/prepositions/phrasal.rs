// lexicon/prepositions/phrasal.rs - Phrasal prepositions (verb+prep combinations)

use super::super::{Lexicon, WordType};

fn add(lexicon: &mut Lexicon, words: &[&str]) -> usize {
    for w in words {
        lexicon.add_word(w, WordType::Preposition);
    }
    words.len()
}

pub fn load(lexicon: &mut Lexicon) -> usize {
    let mut count = 0;
    
    // Common phrasal prepositions
    count += add(lexicon, &[
        "aboard", "about", "above", "across", "after", "against", "along",
        "alongside", "amid", "among", "around", "astern", "at", "athwart",
        "atop", "below", "beneath", "beside", "between", "beyond", "but",
        "by", "circa", "down", "during", "except", "for", "from", "given",
        "in", "inside", "into", "less", "like", "mid", "minus", "near",
        "next", "notwithstanding", "of", "off", "on", "onto", "opposite",
        "out", "outside", "over", "pace", "past", "per", "plus", "pro",
        "qua", "round", "save", "since", "than", "through", "throughout",
        "thru", "till", "to", "toward", "towards", "under", "underneath",
        "unlike", "until", "up", "upon", "versus", "via", "with", "within",
        "without", "worth",
    ]);
    
    // Additional phrasal prepositions
    count += add(lexicon, &[
        "abaft", "abeam", "abreast", "abroad", "adown", "afore", "aft",
        "ahead", "alang", "alongst", "aloft", "anear", "anent", "anti",
        "apart", "apropos", "astride", "back", "bar", "barring", "betwixt",
        "cis", "close", "counter", "cum", "ere", "ex", "failing", "forsooth",
        "hence", "here", "hither", "inboard", "inbound", "inter", "leeward",
        "midst", "mod", "neath", "nigh", "o'er", "onboard", "outta", "post",
        "pre", "re", "sans", "thwart", "touching", "unto", "upside", "vice",
        "vis-a-vis", "wanting", "whereby", "wherein", "whereof", "whereon",
        "whereto", "whereupon", "wherewith", "withal",
    ]);
    
    count
}