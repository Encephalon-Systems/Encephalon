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
