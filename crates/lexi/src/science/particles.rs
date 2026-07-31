// src/science/particles.rs — Ontology of subatomic particles.
//
// A small, curated knowledge base of the kinds of particles physics recognises:
// the elementary particles of the Standard Model (quarks, leptons, the force-
// carrying gauge bosons, and the Higgs) plus a few familiar composite particles
// (proton, neutron, and example mesons). Each entry records the properties a
// reader would want when asking "what is a photon?".
//
// Confirmed particles carry `Status::Observed`; particles predicted by theory
// but not yet detected carry `Status::Theoretical` — most notably the graviton,
// the hypothesised quantum of gravity.

use once_cell::sync::Lazy;

/// Whether a particle has been experimentally observed, or is so far only a
/// theoretical prediction.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    /// Detected and confirmed by experiment.
    Observed,
    /// Predicted by theory but not yet observed (e.g. the graviton).
    Theoretical,
}

impl Status {
    pub fn is_theoretical(self) -> bool {
        matches!(self, Status::Theoretical)
    }

    pub fn label(self) -> &'static str {
        match self {
            Status::Observed => "observed",
            Status::Theoretical => "theoretical (predicted, not yet detected)",
        }
    }
}

/// Quantum statistics: half-integer-spin fermions obey the Pauli exclusion
/// principle and make up matter; integer-spin bosons carry forces.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Statistics {
    Fermion,
    Boson,
}

impl Statistics {
    pub fn label(self) -> &'static str {
        match self {
            Statistics::Fermion => "fermion",
            Statistics::Boson => "boson",
        }
    }
}

/// Whether a particle is elementary (no known sub-structure) or composite (a
/// bound state of quarks held together by the strong force).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Composition {
    Elementary,
    Composite,
}

impl Composition {
    pub fn label(self) -> &'static str {
        match self {
            Composition::Elementary => "elementary",
            Composition::Composite => "composite",
        }
    }
}

/// The broad family a particle belongs to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Family {
    /// Elementary matter particle that feels the strong force.
    Quark,
    /// Elementary matter particle that does not feel the strong force.
    Lepton,
    /// Spin-1 (or spin-2) force carrier.
    GaugeBoson,
    /// Spin-0 boson — the Higgs.
    ScalarBoson,
    /// Composite particle of three quarks (e.g. proton, neutron).
    Baryon,
    /// Composite particle of a quark and an antiquark (e.g. pion).
    Meson,
}

impl Family {
    pub fn label(self) -> &'static str {
        match self {
            Family::Quark => "quark",
            Family::Lepton => "lepton",
            Family::GaugeBoson => "gauge boson (force carrier)",
            Family::ScalarBoson => "scalar boson",
            Family::Baryon => "baryon (composite)",
            Family::Meson => "meson (composite)",
        }
    }
}

/// A single particle and its defining properties.
#[derive(Debug, Clone)]
pub struct Particle {
    pub name: &'static str,
    pub symbol: &'static str,
    pub family: Family,
    pub statistics: Statistics,
    pub composition: Composition,
    /// Electric charge in units of the elementary charge e (e.g. "+2/3", "-1").
    pub charge: &'static str,
    /// Intrinsic spin in units of ℏ (e.g. "1/2", "1", "2").
    pub spin: &'static str,
    pub status: Status,
    /// One-line plain-language description.
    pub note: &'static str,
}

impl Particle {
    pub fn is_theoretical(&self) -> bool {
        self.status.is_theoretical()
    }

    /// A multi-line, human-readable summary suitable for a REPL or report.
    pub fn describe(&self) -> String {
        format!(
            "{} ({})\n  \
             family:      {}\n  \
             statistics:  {}\n  \
             composition: {}\n  \
             charge:      {} e\n  \
             spin:        {}\n  \
             status:      {}\n  \
             {}",
            super::title_case(self.name),
            self.symbol,
            self.family.label(),
            self.statistics.label(),
            self.composition.label(),
            self.charge,
            self.spin,
            self.status.label(),
            self.note,
        )
    }
}

/// The particle table. Elementary fermions, then the force carriers, the Higgs,
/// and a handful of composite hadrons.
static PARTICLES: Lazy<Vec<Particle>> = Lazy::new(|| {
    use Composition::*;
    use Family::*;
    use Statistics::*;
    use Status::*;

    // Quarks — six flavours, all spin-1/2 elementary fermions.
    let quark = |name, symbol, charge, note| Particle {
        name, symbol, family: Quark, statistics: Fermion, composition: Elementary,
        charge, spin: "1/2", status: Observed, note,
    };
    // Charged leptons and neutrinos — spin-1/2 elementary fermions.
    let lepton = |name, symbol, charge, note| Particle {
        name, symbol, family: Lepton, statistics: Fermion, composition: Elementary,
        charge, spin: "1/2", status: Observed, note,
    };

    vec![
        quark("up", "u", "+2/3", "First-generation quark; two ups and a down form a proton."),
        quark("down", "d", "-1/3", "First-generation quark; two downs and an up form a neutron."),
        quark("charm", "c", "+2/3", "Second-generation up-type quark; much heavier than the up."),
        quark("strange", "s", "-1/3", "Second-generation down-type quark; carries strangeness."),
        quark("top", "t", "+2/3", "Third-generation quark; the heaviest known elementary particle."),
        quark("bottom", "b", "-1/3", "Third-generation down-type quark, also called beauty."),

        lepton("electron", "e⁻", "-1", "Light, stable charged lepton; carries electric current."),
        lepton("muon", "μ⁻", "-1", "Heavier unstable cousin of the electron."),
        lepton("tau", "τ⁻", "-1", "Heaviest charged lepton; very short-lived."),
        lepton("electron neutrino", "ν_e", "0", "Nearly massless neutral lepton paired with the electron."),
        lepton("muon neutrino", "ν_μ", "0", "Neutral lepton paired with the muon."),
        lepton("tau neutrino", "ν_τ", "0", "Neutral lepton paired with the tau."),

        // Gauge bosons — the force carriers (spin 1, except the spin-2 graviton).
        Particle {
            name: "photon", symbol: "γ", family: GaugeBoson, statistics: Boson,
            composition: Elementary, charge: "0", spin: "1", status: Observed,
            note: "Massless quantum of light; carries the electromagnetic force.",
        },
        Particle {
            name: "gluon", symbol: "g", family: GaugeBoson, statistics: Boson,
            composition: Elementary, charge: "0", spin: "1", status: Observed,
            note: "Massless carrier of the strong force that binds quarks.",
        },
        Particle {
            name: "w boson", symbol: "W±", family: GaugeBoson, statistics: Boson,
            composition: Elementary, charge: "±1", spin: "1", status: Observed,
            note: "Massive carrier of the weak force; mediates beta decay.",
        },
        Particle {
            name: "z boson", symbol: "Z⁰", family: GaugeBoson, statistics: Boson,
            composition: Elementary, charge: "0", spin: "1", status: Observed,
            note: "Massive neutral carrier of the weak force.",
        },
        Particle {
            name: "graviton", symbol: "G", family: GaugeBoson, statistics: Boson,
            composition: Elementary, charge: "0", spin: "2", status: Theoretical,
            note: "Hypothetical quantum of gravity; predicted but never observed.",
        },

        // Scalar boson — the Higgs.
        Particle {
            name: "higgs boson", symbol: "H⁰", family: ScalarBoson, statistics: Boson,
            composition: Elementary, charge: "0", spin: "0", status: Observed,
            note: "Excitation of the Higgs field that gives particles mass; found in 2012.",
        },

        // Composite hadrons.
        Particle {
            name: "proton", symbol: "p⁺", family: Baryon, statistics: Fermion,
            composition: Composite, charge: "+1", spin: "1/2", status: Observed,
            note: "Baryon of two up quarks and a down (uud); nucleus building block.",
        },
        Particle {
            name: "neutron", symbol: "n⁰", family: Baryon, statistics: Fermion,
            composition: Composite, charge: "0", spin: "1/2", status: Observed,
            note: "Baryon of two down quarks and an up (udd); stable inside nuclei.",
        },
        Particle {
            name: "pion", symbol: "π", family: Meson, statistics: Boson,
            composition: Composite, charge: "0, ±1", spin: "0", status: Observed,
            note: "Lightest meson; a quark-antiquark pair that mediates nuclear binding.",
        },
        Particle {
            name: "kaon", symbol: "K", family: Meson, statistics: Boson,
            composition: Composite, charge: "0, ±1", spin: "0", status: Observed,
            note: "Strange meson; its decays first revealed CP violation.",
        },
    ]
});

/// Every known particle in the table.
pub fn all() -> &'static [Particle] {
    &PARTICLES
}

/// Look up a particle by name or symbol (case-insensitive). Accepts short forms
/// like "up" for "up quark" or "higgs" for "higgs boson".
pub fn get(name: &str) -> Option<&'static Particle> {
    let n = name.trim().to_lowercase();
    PARTICLES.iter().find(|p| {
        p.name == n
            || p.symbol.to_lowercase() == n
            // Full form "up quark" for a short-named quark ("up").
            || format!("{} quark", p.name) == n
            // Short form "higgs"/"w" for a full-named boson ("higgs boson").
            || p.name == format!("{} boson", n)
    })
}

/// All particles in a given family.
pub fn by_family(family: Family) -> Vec<&'static Particle> {
    PARTICLES.iter().filter(|p| p.family == family).collect()
}

/// Particles that are theoretical (predicted but not yet observed).
pub fn theoretical() -> Vec<&'static Particle> {
    PARTICLES.iter().filter(|p| p.is_theoretical()).collect()
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn graviton_is_theoretical_and_everything_else_observed() {
        let graviton = get("graviton").expect("graviton present");
        assert!(graviton.is_theoretical(), "graviton must be theoretical");

        // The graviton is the only theoretical entry in the current table.
        let theo = theoretical();
        assert_eq!(theo.len(), 1);
        assert_eq!(theo[0].name, "graviton");
    }

    #[test]
    fn lookup_accepts_names_symbols_and_short_forms() {
        assert_eq!(get("photon").unwrap().symbol, "γ");
        assert_eq!(get("UP").unwrap().name, "up");          // case-insensitive
        assert_eq!(get("up quark").unwrap().name, "up");    // full form
        assert_eq!(get("higgs").unwrap().name, "higgs boson"); // short form
        assert!(get("unobtanium").is_none());
    }

    #[test]
    fn classifications_are_consistent() {
        // Quarks and leptons are elementary fermions.
        for p in by_family(Family::Quark).iter().chain(by_family(Family::Lepton).iter()) {
            assert_eq!(p.statistics, Statistics::Fermion);
            assert_eq!(p.composition, Composition::Elementary);
        }
        // Protons and neutrons are composite baryons.
        for name in ["proton", "neutron"] {
            let p = get(name).unwrap();
            assert_eq!(p.family, Family::Baryon);
            assert_eq!(p.composition, Composition::Composite);
        }
        // The six quark flavours are all present.
        assert_eq!(by_family(Family::Quark).len(), 6);
    }
}
