// src/math/units/convert.rs - Metric <-> Imperial unit conversion
//
// A small, self-contained converter. Every linear unit knows its factor to a
// canonical base unit for its dimension (meter, gram, liter), so converting is
// `value * from_factor / to_factor`. Temperature is affine, not linear, so it
// is handled separately (Celsius/Fahrenheit/Kelvin).

/// The physical quantity a unit measures. Conversions are only valid between
/// units of the same dimension.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Dimension {
    Length,
    Mass,
    Volume,
    Temperature,
}

/// Which measurement system a unit belongs to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum System {
    Metric,
    Imperial,
}

/// A concrete unit of measure. The set is deliberately practical (the units
/// people actually convert between) rather than exhaustive.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Unit {
    // Length
    Millimeter,
    Centimeter,
    Meter,
    Kilometer,
    Inch,
    Foot,
    Yard,
    Mile,
    // Mass
    Milligram,
    Gram,
    Kilogram,
    Ounce,
    Pound,
    Stone,
    // Volume (US customary for the imperial side)
    Milliliter,
    Liter,
    FluidOunce,
    Cup,
    Pint,
    Quart,
    Gallon,
    // Temperature
    Celsius,
    Fahrenheit,
    Kelvin,
}

impl Unit {
    /// The quantity this unit measures.
    pub fn dimension(self) -> Dimension {
        use Unit::*;
        match self {
            Millimeter | Centimeter | Meter | Kilometer | Inch | Foot | Yard | Mile => {
                Dimension::Length
            }
            Milligram | Gram | Kilogram | Ounce | Pound | Stone => Dimension::Mass,
            Milliliter | Liter | FluidOunce | Cup | Pint | Quart | Gallon => Dimension::Volume,
            Celsius | Fahrenheit | Kelvin => Dimension::Temperature,
        }
    }

    /// Which system this unit belongs to. Kelvin is grouped with metric (SI).
    pub fn system(self) -> System {
        use Unit::*;
        match self {
            Millimeter | Centimeter | Meter | Kilometer | Milligram | Gram | Kilogram
            | Milliliter | Liter | Celsius | Kelvin => System::Metric,
            Inch | Foot | Yard | Mile | Ounce | Pound | Stone | FluidOunce | Cup | Pint
            | Quart | Gallon | Fahrenheit => System::Imperial,
        }
    }

    /// Linear scale factor to this dimension's base unit (meter / gram / liter).
    /// Returns `None` for temperature, which is affine and converted separately.
    fn base_factor(self) -> Option<f64> {
        use Unit::*;
        Some(match self {
            // Length -> meters
            Millimeter => 0.001,
            Centimeter => 0.01,
            Meter => 1.0,
            Kilometer => 1000.0,
            Inch => 0.0254,
            Foot => 0.3048,
            Yard => 0.9144,
            Mile => 1609.344,
            // Mass -> grams
            Milligram => 0.001,
            Gram => 1.0,
            Kilogram => 1000.0,
            Ounce => 28.349523125,
            Pound => 453.59237,
            Stone => 6350.29318,
            // Volume -> liters (US customary)
            Milliliter => 0.001,
            Liter => 1.0,
            FluidOunce => 0.0295735295625,
            Cup => 0.2365882365,
            Pint => 0.473176473,
            Quart => 0.946352946,
            Gallon => 3.785411784,
            // Temperature is affine
            Celsius | Fahrenheit | Kelvin => return None,
        })
    }

    /// Human-readable name (singular).
    pub fn name(self) -> &'static str {
        use Unit::*;
        match self {
            Millimeter => "millimeter",
            Centimeter => "centimeter",
            Meter => "meter",
            Kilometer => "kilometer",
            Inch => "inch",
            Foot => "foot",
            Yard => "yard",
            Mile => "mile",
            Milligram => "milligram",
            Gram => "gram",
            Kilogram => "kilogram",
            Ounce => "ounce",
            Pound => "pound",
            Stone => "stone",
            Milliliter => "milliliter",
            Liter => "liter",
            FluidOunce => "fluid ounce",
            Cup => "cup",
            Pint => "pint",
            Quart => "quart",
            Gallon => "gallon",
            Celsius => "degrees Celsius",
            Fahrenheit => "degrees Fahrenheit",
            Kelvin => "kelvin",
        }
    }

    /// Common abbreviation/symbol.
    pub fn symbol(self) -> &'static str {
        use Unit::*;
        match self {
            Millimeter => "mm",
            Centimeter => "cm",
            Meter => "m",
            Kilometer => "km",
            Inch => "in",
            Foot => "ft",
            Yard => "yd",
            Mile => "mi",
            Milligram => "mg",
            Gram => "g",
            Kilogram => "kg",
            Ounce => "oz",
            Pound => "lb",
            Stone => "st",
            Milliliter => "ml",
            Liter => "l",
            FluidOunce => "fl oz",
            Cup => "cup",
            Pint => "pt",
            Quart => "qt",
            Gallon => "gal",
            Celsius => "°C",
            Fahrenheit => "°F",
            Kelvin => "K",
        }
    }

    /// Parse a unit from a name, plural, or symbol (case-insensitive).
    pub fn parse(s: &str) -> Option<Unit> {
        use Unit::*;
        let key = s.trim().to_lowercase();
        Some(match key.as_str() {
            "mm" | "millimeter" | "millimeters" | "millimetre" | "millimetres" => Millimeter,
            "cm" | "centimeter" | "centimeters" | "centimetre" | "centimetres" => Centimeter,
            "m" | "meter" | "meters" | "metre" | "metres" => Meter,
            "km" | "kilometer" | "kilometers" | "kilometre" | "kilometres" => Kilometer,
            "in" | "inch" | "inches" => Inch,
            "ft" | "foot" | "feet" => Foot,
            "yd" | "yard" | "yards" => Yard,
            "mi" | "mile" | "miles" => Mile,
            "mg" | "milligram" | "milligrams" => Milligram,
            "g" | "gram" | "grams" => Gram,
            "kg" | "kilogram" | "kilograms" => Kilogram,
            "oz" | "ounce" | "ounces" => Ounce,
            "lb" | "lbs" | "pound" | "pounds" => Pound,
            "st" | "stone" | "stones" => Stone,
            "ml" | "milliliter" | "milliliters" | "millilitre" | "millilitres" => Milliliter,
            "l" | "liter" | "liters" | "litre" | "litres" => Liter,
            "fl oz" | "floz" | "fluid ounce" | "fluid ounces" => FluidOunce,
            "cup" | "cups" => Cup,
            "pt" | "pint" | "pints" => Pint,
            "qt" | "quart" | "quarts" => Quart,
            "gal" | "gallon" | "gallons" => Gallon,
            "c" | "celsius" | "centigrade" => Celsius,
            "f" | "fahrenheit" => Fahrenheit,
            "k" | "kelvin" => Kelvin,
            _ => return None,
        })
    }

    /// The natural counterpart unit in the other measurement system. Used by
    /// [`convert_to_other_system`] to pick a sensible target.
    pub fn counterpart(self) -> Unit {
        use Unit::*;
        match self {
            // metric length -> imperial
            Millimeter => Inch,
            Centimeter => Inch,
            Meter => Foot,
            Kilometer => Mile,
            // imperial length -> metric
            Inch => Centimeter,
            Foot => Meter,
            Yard => Meter,
            Mile => Kilometer,
            // metric mass -> imperial
            Milligram => Ounce,
            Gram => Ounce,
            Kilogram => Pound,
            // imperial mass -> metric
            Ounce => Gram,
            Pound => Kilogram,
            Stone => Kilogram,
            // metric volume -> imperial
            Milliliter => FluidOunce,
            Liter => Quart,
            // imperial volume -> metric
            FluidOunce => Milliliter,
            Cup => Milliliter,
            Pint => Liter,
            Quart => Liter,
            Gallon => Liter,
            // temperature
            Celsius => Fahrenheit,
            Kelvin => Fahrenheit,
            Fahrenheit => Celsius,
        }
    }
}

/// Convert a temperature reading to Celsius (the base for the affine path).
fn to_celsius(value: f64, from: Unit) -> f64 {
    match from {
        Unit::Celsius => value,
        Unit::Fahrenheit => (value - 32.0) * 5.0 / 9.0,
        Unit::Kelvin => value - 273.15,
        _ => value,
    }
}

/// Convert a Celsius reading to the target temperature unit.
fn from_celsius(celsius: f64, to: Unit) -> f64 {
    match to {
        Unit::Celsius => celsius,
        Unit::Fahrenheit => celsius * 9.0 / 5.0 + 32.0,
        Unit::Kelvin => celsius + 273.15,
        _ => celsius,
    }
}

/// Convert `value` from one unit to another.
///
/// Returns `None` if the units measure different dimensions (e.g. meters to
/// pounds). Works in both directions — metric to imperial and back.
pub fn convert(value: f64, from: Unit, to: Unit) -> Option<f64> {
    if from.dimension() != to.dimension() {
        return None;
    }
    if from.dimension() == Dimension::Temperature {
        return Some(from_celsius(to_celsius(value, from), to));
    }
    // Linear dimensions: both factors are Some by construction.
    let from_factor = from.base_factor()?;
    let to_factor = to.base_factor()?;
    Some(value * from_factor / to_factor)
}

/// Convert a value to its natural counterpart unit in the other system,
/// returning both the converted value and the unit it is now expressed in.
///
/// `convert_to_other_system(26.0, Unit::Mile)` -> `(41.84.., Unit::Kilometer)`.
pub fn convert_to_other_system(value: f64, from: Unit) -> (f64, Unit) {
    let target = from.counterpart();
    // Same dimension by construction, so convert never returns None here.
    let converted = convert(value, from, target).unwrap_or(value);
    (converted, target)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn approx(a: f64, b: f64) {
        assert!((a - b).abs() < 1e-6, "expected {b}, got {a}");
    }

    #[test]
    fn length_round_trip() {
        let km = convert(1.0, Unit::Mile, Unit::Kilometer).unwrap();
        approx(km, 1.609344);
        let back = convert(km, Unit::Kilometer, Unit::Mile).unwrap();
        approx(back, 1.0);
    }

    #[test]
    fn mass_conversion() {
        approx(convert(1.0, Unit::Kilogram, Unit::Pound).unwrap(), 2.2046226218487757);
        approx(convert(16.0, Unit::Ounce, Unit::Pound).unwrap(), 1.0);
    }

    #[test]
    fn volume_conversion() {
        approx(convert(1.0, Unit::Gallon, Unit::Liter).unwrap(), 3.785411784);
    }

    #[test]
    fn temperature_is_affine() {
        approx(convert(100.0, Unit::Celsius, Unit::Fahrenheit).unwrap(), 212.0);
        approx(convert(32.0, Unit::Fahrenheit, Unit::Celsius).unwrap(), 0.0);
        approx(convert(0.0, Unit::Celsius, Unit::Kelvin).unwrap(), 273.15);
    }

    #[test]
    fn mismatched_dimensions_fail() {
        assert!(convert(1.0, Unit::Meter, Unit::Pound).is_none());
    }

    #[test]
    fn other_system_picks_counterpart() {
        let (v, u) = convert_to_other_system(1.0, Unit::Mile);
        assert_eq!(u, Unit::Kilometer);
        approx(v, 1.609344);
        assert_eq!(Unit::Celsius.system(), System::Metric);
        assert_eq!(Unit::Foot.system(), System::Imperial);
    }
}
