// src/math/units/imperial/mod.rs - Imperial / US customary measurement system

use crate::lexicon::Lexicon;
use crate::math::units::convert::Unit;

/// The imperial / US-customary units this library understands, grouped by dimension.
pub const IMPERIAL_UNITS: &[Unit] = &[
    // Length
    Unit::Inch,
    Unit::Foot,
    Unit::Yard,
    Unit::Mile,
    // Mass
    Unit::Ounce,
    Unit::Pound,
    Unit::Stone,
    // Volume
    Unit::FluidOunce,
    Unit::Cup,
    Unit::Pint,
    Unit::Quart,
    Unit::Gallon,
    // Temperature
    Unit::Fahrenheit,
];

/// Whether a unit belongs to the imperial system.
pub fn is_imperial(unit: Unit) -> bool {
    IMPERIAL_UNITS.contains(&unit)
}

/// Load imperial-system unit patterns (feet, pounds, gallons, fahrenheit, ...).
pub fn load_imperial_units(_lexicon: &mut Lexicon) {
    // TODO: register imperial unit patterns and vocabulary.
}
