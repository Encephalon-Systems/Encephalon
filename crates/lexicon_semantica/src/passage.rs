//! Ordered, source-indexed edges. The same entity may participate in
//! several placements, so a later edge never erases earlier evidence.
#[derive(Debug, Clone)]
pub struct Placement {
    pub actor: String,
    pub item: String,
    pub relation: &'static str,
    pub target: String,
    pub source: usize,
}

#[derive(Debug, Clone, Default)]
pub struct PassageGraph {
    pub sources: Vec<String>,
    pub placements: Vec<Placement>,
    /// Property, entity, source sentence.
    pub properties: Vec<(String, String, usize)>,
    /// Plural subject, shared resource, source sentence.
    pub shared: Vec<(String, String, usize)>,
}

impl PassageGraph {
    pub fn evidence(&self, mut ids: Vec<usize>) -> String {
        ids.sort_unstable();
        ids.dedup();
        ids.into_iter()
            .filter_map(|i| self.sources.get(i))
            .cloned()
            .collect::<Vec<_>>()
            .join(" ")
    }
}
