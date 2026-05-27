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
    yes_no::load(lexicon);
    wh_questions::load(lexicon);
    negative::load(lexicon);
    echo::load(lexicon);
    tag::load(lexicon);
    indirect::load(lexicon);
    rhetorical::load(lexicon);
    alternative::load(lexicon);
    special::load(lexicon);
}