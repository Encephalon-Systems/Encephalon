// patterns/advanced/ - higher-complexity, multi-clause grammar frames.
//
// Kept in a separate module tree (loaded additively, last in init_patterns) so
// experimental constructions cannot perturb the stable single-clause catalogue
// or its tests. Nothing here participates in the core count's history.

use crate::lexicon::Lexicon;

mod multi_clause;
mod multi_clause_extras;

pub fn load(lexicon: &mut Lexicon) {
    multi_clause::load(lexicon);
    multi_clause_extras::load(lexicon);
}
