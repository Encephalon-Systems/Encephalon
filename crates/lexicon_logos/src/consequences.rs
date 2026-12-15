//! Defeasible consequences. A prediction never asserts a fact.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Surface {
    Hard,
    Soft,
    Unknown,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Effect {
    MayBreak,
    Cushioned,
    MayBounce,
    Uncertain,
}

pub fn impact(property: &str, surface: Surface) -> Effect {
    match (property, surface) {
        ("brittle", Surface::Soft) => Effect::Cushioned,
        ("brittle", _) => Effect::MayBreak,
        ("elastic", Surface::Hard) => Effect::MayBounce,
        _ => Effect::Uncertain,
    }
}
