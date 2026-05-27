// lexicon/prepositions/mod.rs - Preposition module

mod simple;
mod compound;
mod spatial;
mod temporal;
mod logical;
mod phrasal;

use super::Lexicon;

pub fn load_prepositions(lexicon: &mut Lexicon) {
    println!("   Loading prepositions...");
    
    let simple_count = simple::load(lexicon);
    let compound_count = compound::load(lexicon);
    let spatial_count = spatial::load(lexicon);
    let temporal_count = temporal::load(lexicon);
    let logical_count = logical::load(lexicon);
    let phrasal_count = phrasal::load(lexicon);
    
    let total = simple_count + compound_count + spatial_count + temporal_count + 
                logical_count + phrasal_count;
    
    println!("   ✓ Loaded {} prepositions (simple: {}, compound: {}, spatial: {}, temporal: {}, logical: {}, phrasal: {})",
             total, simple_count, compound_count, spatial_count, temporal_count, 
             logical_count, phrasal_count);
}