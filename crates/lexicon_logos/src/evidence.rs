//! Separate explicit counterevidence from the absence of support.
#[derive(Debug, Default, Clone)]
pub struct Evidence {
    pub support: Vec<usize>,
    pub against: Vec<usize>,
}

impl Evidence {
    pub fn status(&self) -> &'static str {
        match (self.support.is_empty(), self.against.is_empty()) {
            (false, false) => "conflicting",
            (true, false) => "contradicted",
            (false, true) => "supported",
            (true, true) => "unknown",
        }
    }
}

/// Require a positive witness even when every other option is eliminated.
pub fn select(options: &[Evidence], seek_false: bool) -> Option<usize> {
    let mut candidates = options.iter().enumerate().filter(|(_, e)| {
        if seek_false {
            !e.against.is_empty() && e.support.is_empty()
        } else {
            !e.support.is_empty() && e.against.is_empty()
        }
    });
    let (index, _) = candidates.next()?;
    candidates.next().is_none().then_some(index)
}

/// Classification depends only on the symbolic proof, never the neural
/// relevance score. Abstentions have no estimated probability.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Basis {
    Direct,
    Linked,
    Contextual,
    Lexical,
    Parallel,
    Causal,
    Conflict,
    Ambiguous,
    Missing,
}

pub fn basis(
    options: &[Evidence],
    selected: Option<usize>,
    contextual: bool,
    seek_false: bool,
) -> Basis {
    match selected {
        Some(_) if contextual => Basis::Contextual,
        Some(i) if options[i].support.len().max(options[i].against.len()) > 1 => Basis::Linked,
        Some(_) => Basis::Direct,
        None if options
            .iter()
            .any(|e| !e.support.is_empty() && !e.against.is_empty()) =>
        {
            Basis::Conflict
        }
        None if options
            .iter()
            .filter(|e| {
                if seek_false {
                    !e.against.is_empty()
                } else {
                    !e.support.is_empty()
                }
            })
            .count()
            > 1 =>
        {
            Basis::Ambiguous
        }
        None => Basis::Missing,
    }
}

impl Basis {
    pub fn explain(self) -> String {
        let note = match self {
            Self::Conflict => {
                "The passage contains opposing evidence. Which statement should I rely on?"
            }
            Self::Ambiguous => "Multiple choices fit. Can you narrow the question?",
            Self::Missing => "There is not enough evidence to choose. Can you give another detail?",
            Self::Causal => "The passage links the cause to the outcome through a shared event.",
            Self::Parallel => "Repeated actions suggest a comparison between the two paragraphs.",
            Self::Lexical => {
                "The word occurs in the passage and matches a dictionary sense or local restatement."
            }
            Self::Direct => "One option matches a statement in the passage.",
            Self::Linked => "The answer uses evidence from multiple sentences.",
            Self::Contextual => "The answer depends on interpreting the context.",
        };
        let mut result = format!("Evidence class {self:?}. {note}");
        if matches!(self, Self::Conflict | Self::Missing | Self::Ambiguous) {
            return result;
        }
        for line in include_str!("calibration.tsv").lines() {
            let fields: Vec<_> = line.split_whitespace().collect();
            if fields.len() != 3 || fields[0] != format!("{self:?}") {
                continue;
            }
            if let (Ok(k), Ok(n)) = (fields[1].parse::<u32>(), fields[2].parse::<u32>()) {
                if n >= 5 && k <= n {
                    let estimate = (k as f64 + 1.) / (n as f64 + 2.);
                    result.push_str(&format!(
                        " Practice reliability {:.0}% ({k}/{n} correct, smoothed).",
                        100. * estimate
                    ));
                }
            }
        }
        result
    }
}
