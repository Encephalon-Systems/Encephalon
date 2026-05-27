// patterns/errors/mod.rs - Error patterns (sentences that should be invalid)

mod perfect_tense;
mod intransistive;
mod agreement;
mod article;
mod common;

use crate::lexicon::Lexicon;

pub fn load(lexicon: &mut Lexicon) {
    perfect_tense::load(lexicon);
    intransistive::load(lexicon);
    agreement::load(lexicon);
    article::load(lexicon);
    common::load(lexicon);
}