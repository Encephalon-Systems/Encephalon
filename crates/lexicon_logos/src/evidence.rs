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
    Ranked,
    Literary,
    Parallel,
    Causal,
    Conflict,
    Ambiguous,
    Missing,
    /// No rule proved a choice; the passage's wording favours this one.
    Guess,
    /// Every other choice was ruled out by a stated reason; the one left is
    /// not itself proved.
    Elimination,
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
    fn practice(self) -> Option<(u32, u32, f64)> {
        if matches!(self, Self::Conflict | Self::Missing | Self::Ambiguous) {
            return None;
        }
        let label = format!("{self:?}");
        include_str!("calibration.tsv")
            .lines()
            .chain(include_str!("reading.tsv").lines())
            .find_map(|line| {
                let mut fields = line.split_whitespace();
                if fields.next()? != label {
                    return None;
                }
                let k = fields.next()?.parse::<u32>().ok()?;
                let n = fields.next()?.parse::<u32>().ok()?;
                if n < 5 || k > n || fields.next().is_some() {
                    return None;
                }
                Some((k, n, (f64::from(k) + 1.) / (f64::from(n) + 2.)))
            })
    }

    /// Qualify inferred chat replies without changing the option used for scoring.
    pub fn qualifier(self) -> Option<&'static str> {
        if matches!(self, Self::Conflict | Self::Missing | Self::Ambiguous) {
            return None;
        }
        if self == Self::Guess {
            return Some("My best guess is");
        }
        if self == Self::Elimination {
            return Some("Ruling out the others, the answer is");
        }
        let Some((_, _, rate)) = self.practice() else {
            return Some("One possibility is");
        };
        if rate < 0.8 {
            return Some("My tentative choice is");
        }
        match self {
            Self::Direct | Self::Linked => None,
            Self::Lexical => Some("The closest meaning appears to be"),
            _ => Some("The most likely answer is"),
        }
    }

    pub fn explain(self) -> String {
        let note = match self {
            Self::Conflict => {
                "The passage contains opposing evidence. Which statement should I rely on?"
            }
            Self::Ambiguous => "Multiple choices fit. Can you narrow the question?",
            Self::Missing => "There is not enough evidence to choose. Can you give another detail?",
            Self::Causal => "The passage links the cause to the outcome through a shared event.",
            Self::Parallel => "Repeated actions suggest a comparison between the two paragraphs.",
            Self::Literary => "This interpretation depends on the character’s words or actions.",
            Self::Ranked => {
                "This is the best supported inference. The points compare evidence, not probabilities."
            }
            Self::Lexical => {
                "The word occurs in the passage and matches a dictionary sense or local restatement."
            }
            Self::Direct => "One option matches a statement in the passage.",
            Self::Guess => {
                "No rule proved a choice. This one shares the most distinctive wording with the passage, which is evidence of topic, not of truth."
            }
            Self::Elimination => {
                "Each other choice was ruled out for a stated reason. The one left is not itself proved by the passage."
            }
            Self::Linked => "The answer uses evidence from multiple sentences.",
            Self::Contextual => "The answer depends on interpreting the context.",
        };
        let mut result = format!("Evidence class {self:?}. {note}");
        if let Some((k, n, estimate)) = self.practice() {
            result.push_str(&format!(" Practice reliability {:.0}% ({k}/{n} correct, smoothed). This measures similar practice examples only.",100.*estimate));
        }
        result
    }
}

/// Ordinal evidence points, never a probability. Contradictions veto a
/// candidate. An unsupported survivor does not win by elimination.
pub fn ranked_choice(scores: &[u8], evidence: &[Evidence]) -> Option<usize> {
    if scores.len() != evidence.len() || evidence.iter().any(|e| !e.support.is_empty()) {
        return None;
    }
    let mut eligible: Vec<_> = scores
        .iter()
        .copied()
        .enumerate()
        .filter(|(i, _)| evidence[*i].against.is_empty())
        .collect();
    eligible.sort_by_key(|(_, score)| std::cmp::Reverse(*score));
    let &(index, best) = eligible.first()?;
    let next = eligible.get(1).map_or(0, |pair| pair.1);
    (best >= 8 && best.saturating_sub(next) >= 2).then_some(index)
}

#[test]
fn score_floor_margin_and_counterevidence() {
    let mut options = vec![Evidence::default(); 3];
    assert_eq!(ranked_choice(&[0, 7, 0], &options), None);
    assert_eq!(ranked_choice(&[8, 8, 0], &options), None);
    assert_eq!(ranked_choice(&[8, 9, 0], &options), None);
    assert_eq!(ranked_choice(&[8, 10, 0], &options), Some(1));
    options[1].against.push(2);
    assert_eq!(ranked_choice(&[8, 10, 0], &options), Some(0));
    assert_eq!(ranked_choice(&[0, 10, 0], &options), None);
    options[0].support.push(1);
    assert_eq!(ranked_choice(&[0, 0, 10], &options), None);
}
