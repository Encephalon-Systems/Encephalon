// lexicon/adjectives/mod.rs - Adjective module

mod quality;
mod color;
mod size;
mod age;
mod shape;
mod origin;
mod material;
mod personality;
mod emotion;
mod condition;
mod quantity;
mod time;
mod sensory;
mod value;
mod relational;
mod literary;

use super::Lexicon;

pub fn load_adjectives(lexicon: &mut Lexicon) {
    println!("   Loading adjectives...");
    
    let mut total = 0;
    
    total += quality::load(lexicon);
    total += color::load(lexicon);
    total += size::load(lexicon);
    total += age::load(lexicon);
    total += shape::load(lexicon);
    total += origin::load(lexicon);
    total += material::load(lexicon);
    total += personality::load(lexicon);
    total += emotion::load(lexicon);
    total += condition::load(lexicon);
    total += quantity::load(lexicon);
    total += time::load(lexicon);
    total += sensory::load(lexicon);
    total += value::load(lexicon);
    total += relational::load(lexicon);
    total += literary::load(lexicon);

    println!("   ✓ Loaded {} adjectives", total);
}