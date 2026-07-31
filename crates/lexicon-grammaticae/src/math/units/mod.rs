// src/math/units/mod.rs - Measurement systems: metric and imperial

pub mod metric;
pub mod imperial;
pub mod convert;

// Conversion is the headline capability of this module — re-export it so callers
// can `use crate::math::units::{convert, Unit, ...}` directly.
pub use convert::{convert, convert_to_other_system, Dimension, System, Unit};

use crate::lexicon::Lexicon;

/// Load both metric and imperial unit systems.
pub fn load_units(lexicon: &mut Lexicon) {
    metric::load_metric_units(lexicon);
    imperial::load_imperial_units(lexicon);
}
