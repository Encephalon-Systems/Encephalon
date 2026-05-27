// lexicon/numbers/mod.rs - Number system coordinator

mod cardinal;
mod ordinal;
mod fractional;

use super::Lexicon;

pub fn load_numbers(lexicon: &mut Lexicon) {
    println!("   Loading numbers...");
    
    let cardinal_count = cardinal::load(lexicon);
    let ordinal_count = ordinal::load(lexicon);
    let fractional_count = fractional::load(lexicon);
    
    let total = cardinal_count + ordinal_count + fractional_count;
    
    println!("   ✓ Loaded {} numbers (cardinal: {}, ordinal: {}, fractional: {})", 
             total, cardinal_count, ordinal_count, fractional_count);
}

// Re-export cardinal functions for use by the main lexicon
pub use cardinal::{is_number, parse_number_value, is_singular_number, is_plural_number};
pub use ordinal::cardinal_to_ordinal;
pub use fractional::is_fraction;