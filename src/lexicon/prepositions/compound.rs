// lexicon/prepositions/compound.rs - Compound prepositions (two or more words)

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
        "according to", "ahead of", "apart from", "as for", "as per", "as to",
        "because of", "by means of", "by reason of", "by virtue of", "by way of",
        "close to", "contrary to", "due to", "except for", "in accordance with",
        "in addition to", "in case of", "in comparison with", "in compliance with",
        "in consequence of", "in consideration of", "in contrast to", "in contrast with",
        "in default of", "in defiance of", "in excess of", "in front of", "in favor of",
        "in keeping with", "in lieu of", "in light of", "in line with", "in opposition to",
        "in place of", "in preference to", "in preparation for", "in proportion to",
        "in pursuance of", "in regard to", "in relation to", "in respect of", "in response to",
        "in search of", "in spite of", "in step with", "in support of", "in the face of",
        "in the light of", "in the wake of", "in touch with", "in view of", "instead of",
        "irrespective of", "next to", "on account of", "on behalf of", "on top of",
        "out of", "outside of", "owing to", "prior to", "pursuant to", "regardless of",
        "subsequent to", "thanks to", "together with", "up against", "up to", "with regard to",
        "with respect to", "with the exception of",
        
        // Additional compound prepositions
        "across from", "along with", "aside from", "as against", "as between",
        "as concerns", "as from", "as of", "as regards", "as respects",
        "as touching", "as versus", "as well as", "away from", "back of",
        "but for", "by dint of", "by force of", "by from", "close by",
        "down from", "exclusive of", "for all", "for all of", "from across",
        "from among", "from behind", "from beneath", "from between", "from beyond",
        "from over", "from under", "in about", "in advance of", "in back of",
        "in behalf of", "in between", "in charge of", "in company with",
        "in exchange for", "in face of", "in matters of", "in memory of",
        "in point of", "in process of", "in quest of", "in reaction to",
        "in receipt of", "in reference to", "in respect to", "in return for",
        "instead of", "in terms of", "in the course of", "in the matter of",
        "in the name of", "in the way of", "near to", "not counting",
        "not including", "off of", "on board", "on to", "opposite to",
        "other than", "out from", "over against", "pertaining to",
        "precedent to", "preparatory to", "previous to", "relating to",
        "relative to", "respecting to", "round about", "save for",
        "under cover of", "up until", "up upon", "with all",
        "with an eye to", "with reference to", "with the purpose of",
        "with the view of", "within doors", "without doors",
    ]);
    
    count
}