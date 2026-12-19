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

/// Adjacent definitions must point back to one single introduced noun.
pub fn local_definition(lines: &[String], target: &str) -> Option<(String, usize)> {
    let mut found = None;
    for (i, pair) in lines.windows(2).enumerate() {
        let intro = pair[0].trim_end_matches('.').to_lowercase();
        let Some(prefix) = intro.strip_suffix(target) else {
            continue;
        };
        if ![" a ", " an ", " the "].iter().any(|a| prefix.ends_with(a)) || prefix.contains(" and ")
        {
            continue;
        }
        let next = pair[1].trim_end_matches('.').to_lowercase();
        let Some(gloss) = [
            "it is a ",
            "it is an ",
            "it was a ",
            "it was an ",
            "that means ",
            "in other words, it is a ",
        ]
        .iter()
        .find_map(|p| next.strip_prefix(p)) else {
            continue;
        };
        if gloss.is_empty()
            || gloss.len() > 120
            || gloss
                .split_whitespace()
                .any(|w| matches!(w, "not" | "maybe" | "perhaps" | "or" | "probably" | "if"))
        {
            continue;
        }
        if found.as_ref().is_some_and(|(prior, _)| prior != gloss) {
            return None;
        }
        found = Some((gloss.to_string(), i));
    }
    found
}

/// Ordered, one-to-one paraphrase matching. Preserve the subject and
/// require a second unchanged content anchor for multiple substitutions.
pub fn paraphrase_points(
    a: &[String],
    b: &[String],
    equivalent: impl Fn(&str, &str) -> bool,
) -> u8 {
    if a.len() < 3 || a.len() != b.len() || a[0] != b[0] {
        return 0;
    }
    let mut edits = 0;
    let mut anchor = false;
    for (x, y) in a[1..].iter().zip(&b[1..]) {
        if x == y {
            anchor |= x.len() > 2
                && !matches!(
                    x.as_str(),
                    "and" | "that" | "with" | "from" | "for" | "into"
                );
        } else {
            edits += 1;
            if edits > 2 || !equivalent(x, y) {
                return 0;
            }
        }
    }
    if edits == 2 && !anchor {
        return 0;
    }
    10 - edits
}
