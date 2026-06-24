// lexicon/nouns/sublexicon/mod.rs - Noun sublexicon coordinator

mod abstract_;
mod animals;
mod body;
mod bulk;
mod diseases;
mod food;
mod health;
mod nature;
mod objects;
mod people;
mod places;
mod transport;

use super::super::Lexicon;

pub fn load_sublexicon(lexicon: &mut Lexicon) {
    println!("   Loading noun sublexicons...");
    
    people::load(lexicon);
    body::load(lexicon);
    food::load(lexicon);
    places::load(lexicon);
    objects::load(lexicon);
    nature::load(lexicon);
    abstract_::load(lexicon);
    animals::load(lexicon);
    transport::load(lexicon);
    health::load(lexicon);
    diseases::load(lexicon);
    bulk::load(lexicon);

    println!("   ✓ Noun sublexicons loaded");
}