// patterns/questions/mod.rs - Question patterns coordinator

use crate::lexicon::{Lexicon, WordType, Slot, PatternPurpose};
use super::{r, o};

mod yes_no;
mod wh_questions;
mod negative;
mod echo;
mod tag;
mod indirect;
mod rhetorical;
mod alternative;
mod special;
mod elliptical_questions;
mod bio_headings;

pub fn load(lexicon: &mut Lexicon) {
    // Load all question patterns with QUESTION purpose
    yes_no::load(lexicon);
    wh_questions::load(lexicon);
    negative::load(lexicon);
    echo::load(lexicon);
    tag::load(lexicon);
    indirect::load(lexicon);
    rhetorical::load(lexicon);
    alternative::load(lexicon);
    special::load(lexicon);
    elliptical_questions::load(lexicon);
    bio_headings::load(lexicon);
    
    // After loading all question patterns, set their purpose to Question
    // This is a brute-force fix - in production, each pattern should be added with correct purpose
    for pattern in &mut lexicon.patterns {
        if pattern.name.starts_with("q_") || pattern.name.starts_with("neg_q_") {
            pattern.purpose = PatternPurpose::Question;
        }
        if pattern.name.starts_with("echo_q_") {
            pattern.purpose = PatternPurpose::EchoQuestion;
        }
    }
}