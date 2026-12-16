//! Lexicon Logos provides symbolic inference and planning over grammar
//! knowledge and facts supplied by the host application.
pub mod concepts;
pub mod planning;
pub mod rankings;
pub mod reasoning;

pub use concepts::{ConceptGraph, Edge};
pub use reasoning::{Reasoner, Verdict};

/// Read-only access to the host's knowledge. The planner can consult a
/// subject even if its facts have no corresponding graph edges.
pub trait KnowledgeSource {
    fn has_subject(&self, subject: &str) -> bool;
    fn edges(&self) -> impl Iterator<Item = (&str, Edge, &str)>;
}
pub mod situation;
pub mod implications;
pub mod consequences;
pub mod conditions;
