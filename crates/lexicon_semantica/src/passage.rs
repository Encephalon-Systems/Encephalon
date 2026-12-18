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

/// Each sentence keeps its source position. A resolved pronoun points to
/// the sentence introducing the referent, not just the substituted text.
#[derive(Debug)]
pub struct Proposition {
    pub terms: Vec<String>,
    pub negative: bool,
    pub antecedent: Option<usize>,
    pub links: Vec<usize>,
}

#[derive(Default)]
pub struct Discourse {
    pub sentences: Vec<Proposition>,
    recent: std::collections::HashMap<String, usize>,
}

impl Discourse {
    /// Link mentions to the preceding sentence about each concept.
    pub fn push(&mut self, mut p: Proposition) {
        let id = self.sentences.len();
        for term in &p.terms {
            if term.len() < 3 {
                continue;
            }
            if let Some(prev) = self.recent.insert(term.clone(), id) {
                if prev != id {
                    p.links.push(prev);
                }
            }
        }
        p.links.sort_unstable();
        p.links.dedup();
        self.sentences.push(p);
    }
}
