// src/science/chemistry/elements.rs — The periodic table.
//
// All 118 known chemical elements with their core properties: atomic number,
// symbol, name, standard atomic weight, periodic-table category, group and
// period, physical state at room temperature, and whether they occur naturally
// or are radioactive.
//
// Atomic weights are standard atomic weights where the element has stable
// isotopes; for elements with no stable isotope, the mass number of the most
// stable / commonly cited isotope is used. Elements 1–94 occur naturally (some
// only in traces); 95–118 are synthetic. Categories for the heaviest synthetic
// elements follow predicted chemistry.

use once_cell::sync::Lazy;

/// Periodic-table category (the usual colour-coded families).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Category {
    AlkaliMetal,
    AlkalineEarthMetal,
    TransitionMetal,
    PostTransitionMetal,
    Metalloid,
    Nonmetal,
    Halogen,
    NobleGas,
    Lanthanide,
    Actinide,
}

impl Category {
    pub fn label(self) -> &'static str {
        match self {
            Category::AlkaliMetal => "alkali metal",
            Category::AlkalineEarthMetal => "alkaline earth metal",
            Category::TransitionMetal => "transition metal",
            Category::PostTransitionMetal => "post-transition metal",
            Category::Metalloid => "metalloid",
            Category::Nonmetal => "reactive nonmetal",
            Category::Halogen => "halogen",
            Category::NobleGas => "noble gas",
            Category::Lanthanide => "lanthanide",
            Category::Actinide => "actinide",
        }
    }
}

/// Physical state at room temperature (≈25 °C). `Unknown` for synthetic elements
/// never produced in bulk, whose state is only predicted.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State {
    Solid,
    Liquid,
    Gas,
    Unknown,
}

impl State {
    pub fn label(self) -> &'static str {
        match self {
            State::Solid => "solid",
            State::Liquid => "liquid",
            State::Gas => "gas",
            State::Unknown => "unknown (predicted)",
        }
    }
}

/// Whether the element occurs naturally or only exists when synthesised.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Occurrence {
    Natural,
    Synthetic,
}

impl Occurrence {
    pub fn label(self) -> &'static str {
        match self {
            Occurrence::Natural => "natural",
            Occurrence::Synthetic => "synthetic",
        }
    }
}

/// A chemical element and its defining properties.
#[derive(Debug, Clone)]
pub struct Element {
    pub number: u8,
    pub symbol: &'static str,
    pub name: &'static str,
    /// Standard atomic weight (u), or most-stable isotope mass for unstable ones.
    pub atomic_weight: f64,
    pub category: Category,
    /// IUPAC group 1–18; `None` for the f-block lanthanides and actinides.
    pub group: Option<u8>,
    pub period: u8,
    pub state: State,
    pub occurrence: Occurrence,
    /// True when the element has no stable isotope.
    pub radioactive: bool,
}

impl Element {
    pub fn is_radioactive(&self) -> bool {
        self.radioactive
    }

    pub fn is_synthetic(&self) -> bool {
        self.occurrence == Occurrence::Synthetic
    }

    /// A multi-line, human-readable summary suitable for a REPL or report.
    pub fn describe(&self) -> String {
        let group = match self.group {
            Some(g) => g.to_string(),
            None => "—  (f-block)".to_string(),
        };
        format!(
            "{} ({}) — element {}\n  \
             category:    {}\n  \
             group:       {}\n  \
             period:      {}\n  \
             atomic mass: {} u\n  \
             state (STP): {}\n  \
             occurrence:  {}{}",
            super::super::title_case(self.name),
            self.symbol,
            self.number,
            self.category.label(),
            group,
            self.period,
            self.atomic_weight,
            self.state.label(),
            self.occurrence.label(),
            if self.radioactive {
                "\n  ☢ radioactive (no stable isotope)"
            } else {
                ""
            },
        )
    }
}

/// Build an element, deriving occurrence (1–94 natural, 95+ synthetic) and
/// radioactivity (no stable isotope: Tc, Pm, and Z ≥ 84) from the atomic number.
fn el(
    number: u8,
    symbol: &'static str,
    name: &'static str,
    atomic_weight: f64,
    category: Category,
    group: Option<u8>,
    period: u8,
    state: State,
) -> Element {
    Element {
        number,
        symbol,
        name,
        atomic_weight,
        category,
        group,
        period,
        state,
        occurrence: if number <= 94 {
            Occurrence::Natural
        } else {
            Occurrence::Synthetic
        },
        radioactive: number == 43 || number == 61 || number >= 84,
    }
}

static ELEMENTS: Lazy<Vec<Element>> = Lazy::new(|| {
    use Category::*;
    use State::*;
    vec![
        // Period 1
        el(1, "H", "hydrogen", 1.008, Nonmetal, Some(1), 1, Gas),
        el(2, "He", "helium", 4.0026, NobleGas, Some(18), 1, Gas),
        // Period 2
        el(3, "Li", "lithium", 6.94, AlkaliMetal, Some(1), 2, Solid),
        el(4, "Be", "beryllium", 9.0122, AlkalineEarthMetal, Some(2), 2, Solid),
        el(5, "B", "boron", 10.81, Metalloid, Some(13), 2, Solid),
        el(6, "C", "carbon", 12.011, Nonmetal, Some(14), 2, Solid),
        el(7, "N", "nitrogen", 14.007, Nonmetal, Some(15), 2, Gas),
        el(8, "O", "oxygen", 15.999, Nonmetal, Some(16), 2, Gas),
        el(9, "F", "fluorine", 18.998, Halogen, Some(17), 2, Gas),
        el(10, "Ne", "neon", 20.180, NobleGas, Some(18), 2, Gas),
        // Period 3
        el(11, "Na", "sodium", 22.990, AlkaliMetal, Some(1), 3, Solid),
        el(12, "Mg", "magnesium", 24.305, AlkalineEarthMetal, Some(2), 3, Solid),
        el(13, "Al", "aluminum", 26.982, PostTransitionMetal, Some(13), 3, Solid),
        el(14, "Si", "silicon", 28.085, Metalloid, Some(14), 3, Solid),
        el(15, "P", "phosphorus", 30.974, Nonmetal, Some(15), 3, Solid),
        el(16, "S", "sulfur", 32.06, Nonmetal, Some(16), 3, Solid),
        el(17, "Cl", "chlorine", 35.45, Halogen, Some(17), 3, Gas),
        el(18, "Ar", "argon", 39.95, NobleGas, Some(18), 3, Gas),
        // Period 4
        el(19, "K", "potassium", 39.098, AlkaliMetal, Some(1), 4, Solid),
        el(20, "Ca", "calcium", 40.078, AlkalineEarthMetal, Some(2), 4, Solid),
        el(21, "Sc", "scandium", 44.956, TransitionMetal, Some(3), 4, Solid),
        el(22, "Ti", "titanium", 47.867, TransitionMetal, Some(4), 4, Solid),
        el(23, "V", "vanadium", 50.942, TransitionMetal, Some(5), 4, Solid),
        el(24, "Cr", "chromium", 51.996, TransitionMetal, Some(6), 4, Solid),
        el(25, "Mn", "manganese", 54.938, TransitionMetal, Some(7), 4, Solid),
        el(26, "Fe", "iron", 55.845, TransitionMetal, Some(8), 4, Solid),
        el(27, "Co", "cobalt", 58.933, TransitionMetal, Some(9), 4, Solid),
        el(28, "Ni", "nickel", 58.693, TransitionMetal, Some(10), 4, Solid),
        el(29, "Cu", "copper", 63.546, TransitionMetal, Some(11), 4, Solid),
        el(30, "Zn", "zinc", 65.38, TransitionMetal, Some(12), 4, Solid),
        el(31, "Ga", "gallium", 69.723, PostTransitionMetal, Some(13), 4, Solid),
        el(32, "Ge", "germanium", 72.630, Metalloid, Some(14), 4, Solid),
        el(33, "As", "arsenic", 74.922, Metalloid, Some(15), 4, Solid),
        el(34, "Se", "selenium", 78.971, Nonmetal, Some(16), 4, Solid),
        el(35, "Br", "bromine", 79.904, Halogen, Some(17), 4, Liquid),
        el(36, "Kr", "krypton", 83.798, NobleGas, Some(18), 4, Gas),
        // Period 5
        el(37, "Rb", "rubidium", 85.468, AlkaliMetal, Some(1), 5, Solid),
        el(38, "Sr", "strontium", 87.62, AlkalineEarthMetal, Some(2), 5, Solid),
        el(39, "Y", "yttrium", 88.906, TransitionMetal, Some(3), 5, Solid),
        el(40, "Zr", "zirconium", 91.224, TransitionMetal, Some(4), 5, Solid),
        el(41, "Nb", "niobium", 92.906, TransitionMetal, Some(5), 5, Solid),
        el(42, "Mo", "molybdenum", 95.95, TransitionMetal, Some(6), 5, Solid),
        el(43, "Tc", "technetium", 98.0, TransitionMetal, Some(7), 5, Solid),
        el(44, "Ru", "ruthenium", 101.07, TransitionMetal, Some(8), 5, Solid),
        el(45, "Rh", "rhodium", 102.91, TransitionMetal, Some(9), 5, Solid),
        el(46, "Pd", "palladium", 106.42, TransitionMetal, Some(10), 5, Solid),
        el(47, "Ag", "silver", 107.87, TransitionMetal, Some(11), 5, Solid),
        el(48, "Cd", "cadmium", 112.41, TransitionMetal, Some(12), 5, Solid),
        el(49, "In", "indium", 114.82, PostTransitionMetal, Some(13), 5, Solid),
        el(50, "Sn", "tin", 118.71, PostTransitionMetal, Some(14), 5, Solid),
        el(51, "Sb", "antimony", 121.76, Metalloid, Some(15), 5, Solid),
        el(52, "Te", "tellurium", 127.60, Metalloid, Some(16), 5, Solid),
        el(53, "I", "iodine", 126.90, Halogen, Some(17), 5, Solid),
        el(54, "Xe", "xenon", 131.29, NobleGas, Some(18), 5, Gas),
        // Period 6
        el(55, "Cs", "cesium", 132.91, AlkaliMetal, Some(1), 6, Solid),
        el(56, "Ba", "barium", 137.33, AlkalineEarthMetal, Some(2), 6, Solid),
        el(57, "La", "lanthanum", 138.91, Lanthanide, None, 6, Solid),
        el(58, "Ce", "cerium", 140.12, Lanthanide, None, 6, Solid),
        el(59, "Pr", "praseodymium", 140.91, Lanthanide, None, 6, Solid),
        el(60, "Nd", "neodymium", 144.24, Lanthanide, None, 6, Solid),
        el(61, "Pm", "promethium", 145.0, Lanthanide, None, 6, Solid),
        el(62, "Sm", "samarium", 150.36, Lanthanide, None, 6, Solid),
        el(63, "Eu", "europium", 151.96, Lanthanide, None, 6, Solid),
        el(64, "Gd", "gadolinium", 157.25, Lanthanide, None, 6, Solid),
        el(65, "Tb", "terbium", 158.93, Lanthanide, None, 6, Solid),
        el(66, "Dy", "dysprosium", 162.50, Lanthanide, None, 6, Solid),
        el(67, "Ho", "holmium", 164.93, Lanthanide, None, 6, Solid),
        el(68, "Er", "erbium", 167.26, Lanthanide, None, 6, Solid),
        el(69, "Tm", "thulium", 168.93, Lanthanide, None, 6, Solid),
        el(70, "Yb", "ytterbium", 173.05, Lanthanide, None, 6, Solid),
        el(71, "Lu", "lutetium", 174.97, Lanthanide, None, 6, Solid),
        el(72, "Hf", "hafnium", 178.49, TransitionMetal, Some(4), 6, Solid),
        el(73, "Ta", "tantalum", 180.95, TransitionMetal, Some(5), 6, Solid),
        el(74, "W", "tungsten", 183.84, TransitionMetal, Some(6), 6, Solid),
        el(75, "Re", "rhenium", 186.21, TransitionMetal, Some(7), 6, Solid),
        el(76, "Os", "osmium", 190.23, TransitionMetal, Some(8), 6, Solid),
        el(77, "Ir", "iridium", 192.22, TransitionMetal, Some(9), 6, Solid),
        el(78, "Pt", "platinum", 195.08, TransitionMetal, Some(10), 6, Solid),
        el(79, "Au", "gold", 196.97, TransitionMetal, Some(11), 6, Solid),
        el(80, "Hg", "mercury", 200.59, TransitionMetal, Some(12), 6, Liquid),
        el(81, "Tl", "thallium", 204.38, PostTransitionMetal, Some(13), 6, Solid),
        el(82, "Pb", "lead", 207.2, PostTransitionMetal, Some(14), 6, Solid),
        el(83, "Bi", "bismuth", 208.98, PostTransitionMetal, Some(15), 6, Solid),
        el(84, "Po", "polonium", 209.0, Metalloid, Some(16), 6, Solid),
        el(85, "At", "astatine", 210.0, Halogen, Some(17), 6, Solid),
        el(86, "Rn", "radon", 222.0, NobleGas, Some(18), 6, Gas),
        // Period 7
        el(87, "Fr", "francium", 223.0, AlkaliMetal, Some(1), 7, Solid),
        el(88, "Ra", "radium", 226.0, AlkalineEarthMetal, Some(2), 7, Solid),
        el(89, "Ac", "actinium", 227.0, Actinide, None, 7, Solid),
        el(90, "Th", "thorium", 232.04, Actinide, None, 7, Solid),
        el(91, "Pa", "protactinium", 231.04, Actinide, None, 7, Solid),
        el(92, "U", "uranium", 238.03, Actinide, None, 7, Solid),
        el(93, "Np", "neptunium", 237.0, Actinide, None, 7, Solid),
        el(94, "Pu", "plutonium", 244.0, Actinide, None, 7, Solid),
        el(95, "Am", "americium", 243.0, Actinide, None, 7, Solid),
        el(96, "Cm", "curium", 247.0, Actinide, None, 7, Solid),
        el(97, "Bk", "berkelium", 247.0, Actinide, None, 7, Solid),
        el(98, "Cf", "californium", 251.0, Actinide, None, 7, Solid),
        el(99, "Es", "einsteinium", 252.0, Actinide, None, 7, Solid),
        el(100, "Fm", "fermium", 257.0, Actinide, None, 7, Unknown),
        el(101, "Md", "mendelevium", 258.0, Actinide, None, 7, Unknown),
        el(102, "No", "nobelium", 259.0, Actinide, None, 7, Unknown),
        el(103, "Lr", "lawrencium", 266.0, Actinide, None, 7, Unknown),
        el(104, "Rf", "rutherfordium", 267.0, TransitionMetal, Some(4), 7, Unknown),
        el(105, "Db", "dubnium", 268.0, TransitionMetal, Some(5), 7, Unknown),
        el(106, "Sg", "seaborgium", 269.0, TransitionMetal, Some(6), 7, Unknown),
        el(107, "Bh", "bohrium", 270.0, TransitionMetal, Some(7), 7, Unknown),
        el(108, "Hs", "hassium", 269.0, TransitionMetal, Some(8), 7, Unknown),
        el(109, "Mt", "meitnerium", 278.0, TransitionMetal, Some(9), 7, Unknown),
        el(110, "Ds", "darmstadtium", 281.0, TransitionMetal, Some(10), 7, Unknown),
        el(111, "Rg", "roentgenium", 282.0, TransitionMetal, Some(11), 7, Unknown),
        el(112, "Cn", "copernicium", 285.0, TransitionMetal, Some(12), 7, Unknown),
        el(113, "Nh", "nihonium", 286.0, PostTransitionMetal, Some(13), 7, Unknown),
        el(114, "Fl", "flerovium", 289.0, PostTransitionMetal, Some(14), 7, Unknown),
        el(115, "Mc", "moscovium", 290.0, PostTransitionMetal, Some(15), 7, Unknown),
        el(116, "Lv", "livermorium", 293.0, PostTransitionMetal, Some(16), 7, Unknown),
        el(117, "Ts", "tennessine", 294.0, Halogen, Some(17), 7, Unknown),
        el(118, "Og", "oganesson", 294.0, NobleGas, Some(18), 7, Unknown),
    ]
});

/// Every element, ordered by atomic number.
pub fn all() -> &'static [Element] {
    &ELEMENTS
}

/// Look up an element by atomic number, symbol, or name (case-insensitive).
pub fn get(query: &str) -> Option<&'static Element> {
    let q = query.trim();
    if let Ok(z) = q.parse::<u8>() {
        return by_number(z);
    }
    let ql = q.to_lowercase();
    ELEMENTS
        .iter()
        .find(|e| e.symbol.to_lowercase() == ql || e.name == ql)
}

/// Look up an element by atomic number (1–118).
pub fn by_number(number: u8) -> Option<&'static Element> {
    ELEMENTS.iter().find(|e| e.number == number)
}

/// All elements in a given category.
pub fn by_category(category: Category) -> Vec<&'static Element> {
    ELEMENTS.iter().filter(|e| e.category == category).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_table_is_complete_and_sequential() {
        let all = all();
        assert_eq!(all.len(), 118, "the periodic table has 118 elements");
        for (i, e) in all.iter().enumerate() {
            assert_eq!(e.number as usize, i + 1, "elements must be in Z order");
        }
    }

    #[test]
    fn lookup_by_symbol_name_and_number() {
        assert_eq!(get("O").unwrap().name, "oxygen");
        assert_eq!(get("o").unwrap().number, 8); // case-insensitive
        assert_eq!(get("oxygen").unwrap().symbol, "O");
        assert_eq!(get("26").unwrap().name, "iron");
        assert_eq!(by_number(79).unwrap().name, "gold");
        assert!(get("kryptonite").is_none());
    }

    #[test]
    fn occurrence_and_radioactivity_are_derived_correctly() {
        // Naturally occurring up to plutonium (94); synthetic from 95.
        assert!(!get("uranium").unwrap().is_synthetic()); // Z 92
        assert!(get("americium").unwrap().is_synthetic()); // Z 95
        // No stable isotope: technetium, promethium, and everything from Po up.
        assert!(get("technetium").unwrap().is_radioactive());
        assert!(get("promethium").unwrap().is_radioactive());
        assert!(get("polonium").unwrap().is_radioactive()); // Z 84
        assert!(!get("lead").unwrap().is_radioactive()); // Z 82, has stable isotopes
        assert!(!get("carbon").unwrap().is_radioactive());
    }

    #[test]
    fn category_groupings_have_the_expected_counts() {
        assert_eq!(by_category(Category::NobleGas).len(), 7);
        assert_eq!(by_category(Category::Halogen).len(), 6);
        assert_eq!(by_category(Category::AlkaliMetal).len(), 6); // H is a nonmetal
        assert_eq!(by_category(Category::Lanthanide).len(), 15);
        assert_eq!(by_category(Category::Actinide).len(), 15);
    }

    #[test]
    fn states_at_room_temperature() {
        for gas in ["hydrogen", "oxygen", "nitrogen", "helium", "neon", "chlorine"] {
            assert_eq!(get(gas).unwrap().state, State::Gas, "{gas} is a gas");
        }
        assert_eq!(get("mercury").unwrap().state, State::Liquid);
        assert_eq!(get("bromine").unwrap().state, State::Liquid);
        assert_eq!(get("iron").unwrap().state, State::Solid);
    }
}
