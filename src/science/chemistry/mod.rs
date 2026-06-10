// src/science/chemistry/mod.rs — Chemistry knowledge.
//
// Factual knowledge about chemical substances. The first dataset is `elements`:
// the full periodic table (all 118 elements) with their key properties.

pub mod elements;

pub use elements::{Category, Element, Occurrence, State};
