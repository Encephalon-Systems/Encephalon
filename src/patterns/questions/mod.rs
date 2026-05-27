// patterns/questions/mod.rs - Question patterns coordinator

use crate::lexicon::Lexicon;

mod yes_no;
mod wh_questions;
mod negative;
mod echo;
mod tag;
mod indirect;
mod rhetorical;
mod alternative;
mod special;

pub fn load(lexicon: &mut Lexicon) {
    // Load in order of priority (higher priority first)
    wh_questions::load(lexicon);      // Priority 180 - WH- questions
    yes_no::load(lexicon);             // Priority 170 - Yes/No questions  
    echo::load(lexicon);               // Priority 175 - Echo questions
    negative::load(lexicon);           // Priority 165 - Negative questions
    tag::load(lexicon);                // Priority 160 - Tag questions
    indirect::load(lexicon);           // Priority 155 - Indirect questions
    rhetorical::load(lexicon);         // Priority 150 - Rhetorical questions
    alternative::load(lexicon);        // Priority 145 - Alternative questions
    special::load(lexicon);            // Priority 140 - Special questions
}