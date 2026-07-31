// src/math/units/metric/mod.rs - Metric (SI) measurement system

use crate::lexicon::Lexicon;
use crate::math::units::convert::Unit;

/// The metric units this library understands, grouped by dimension.
pub const METRIC_UNITS: &[Unit] = &[
    // Length
    Unit::Millimeter,
    Unit::Centimeter,
    Unit::Meter,
    Unit::Kilometer,
    // Mass
    Unit::Milligram,
    Unit::Gram,
    Unit::Kilogram,
    // Volume
    Unit::Milliliter,
    Unit::Liter,
    // Temperature
    Unit::Celsius,
    Unit::Kelvin,
];

/// Whether a unit belongs to the metric system.
pub fn is_metric(unit: Unit) -> bool {
    METRIC_UNITS.contains(&unit)
}

/// Load metric-system unit patterns (meters, grams, liters, celsius, ...).
pub fn load_metric_units(_lexicon: &mut Lexicon) {
    // TODO: register metric unit patterns and vocabulary.
}
