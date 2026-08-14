//! The generative half: the engine's trained skeleton model, wrapped so the
//! chat loop can propose sentences.
//!
//! The classifier in [`crate::grammar_net`] can only SCORE a sentence — it has
//! no way to produce one. Replies come from `textgen` instead: a small Burn
//! network that learned POS-tag skeletons from the engine's own pattern
//! catalogue, sampled and then realized with lexicon words.
//!
//! The loop is the interesting part, and it is the whole thesis of this crate:
//!
//!   model proposes  ->  engine judges  ->  keep it or ask again
//!
//! A generative model with no grammar produces fluent nonsense; a grammar with
//! no model produces nothing. Together, the model supplies novelty and the
//! engine supplies correctness, and the REPL shows how many proposals the
//! engine threw away — which is the honest measure of how well the two get on.

#[path = "../../lexicon-grammaticae/src/textgen/mod.rs"]
mod textgen;

use lexicon_grammaticae::{Lexicon, Validator};
use rand::Rng;

use textgen::realize::Realizer;

/// One reply, with the evidence of how it was reached.
#[derive(Debug, Clone)]
pub struct Proposal {
    /// The sentence the engine accepted, if any survived.
    pub sentence: Option<String>,
    /// How many the model proposed in total.
    pub attempts: usize,
    /// The ones the engine rejected along the way — the interesting part.
    pub rejected: Vec<String>,
}

pub struct Generator<'a> {
    model: textgen::train::InferModel,
    realizer: Realizer,
    lexicon: &'a Lexicon,
}

impl<'a> Generator<'a> {
    /// Load the checked-in skeleton weights.
    pub fn load(lexicon: &'a Lexicon) -> Result<Self, String> {
        let path = Self::weights_path();
        let model = textgen::train::load(&path)
            .ok_or_else(|| format!("no usable skeleton weights at {path}.postcard"))?;
        Ok(Self { model, realizer: Realizer::from_lexicon(lexicon), lexicon })
    }

    /// Same trap as the classifier: `textgen::MODEL_PATH` is anchored to
    /// `CARGO_MANIFEST_DIR`, which a `#[path]` include expands to THIS crate.
    /// Build the engine's path explicitly.
    fn weights_path() -> String {
        std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .map(|p| p.join("lexicon-grammaticae/src/textgen/model/skeleton"))
            .unwrap_or_default()
            .display()
            .to_string()
    }

    /// Sample one skeleton and realize it. `None` when the sample produced
    /// nothing usable, which is a normal outcome and not an error.
    pub fn propose_one<R: Rng>(&self, rng: &mut R, temperature: f32) -> Option<String> {
        let tags = textgen::train::sample(&self.model, rng, temperature, 14);
        if tags.len() < 2 {
            return None;
        }
        let words = self.realizer.realize(&tags, rng);
        if words.is_empty() {
            return None;
        }
        Some(capitalize(&words.join(" ")))
    }

    /// Content words from `input`, grouped by the tag they resolved to.
    ///
    /// This is what lets a reply be ABOUT something. The skeleton model has no
    /// semantics whatever — it samples POS shapes — so left alone it produces
    /// grammatical sentences on random subjects. Substituting the user's own
    /// content words into slots of the same tag makes the reply topical
    /// without pretending the model understood anything.
    pub fn topic_words(&self, input: &str) -> Vec<(lexicon_grammaticae::WordType, String)> {
        use lexicon_grammaticae::WordType::*;
        let (words, tags) = lexicon_grammaticae::resolve_like_validator(self.lexicon, input);
        words
            .into_iter()
            .zip(tags)
            .filter(|(w, t)| {
                // Content words only. Echoing "the" or "is" back adds nothing.
                matches!(t, NounSg | NounPl | Adjective | VerbBase | VerbPl | VerbPast)
                    && w.len() > 2
            })
            .map(|(w, t)| (t, w))
            .collect()
    }

    /// Realize a skeleton, then swap in the user's words wherever the tags
    /// line up. Returns None if nothing usable came out.
    fn propose_about<R: Rng>(
        &self,
        rng: &mut R,
        temperature: f32,
        topic: &[(lexicon_grammaticae::WordType, String)],
    ) -> Option<String> {
        let tags = textgen::train::sample(&self.model, rng, temperature, 14);
        if tags.len() < 2 {
            return None;
        }
        let mut words = self.realizer.realize(&tags, rng);
        if words.is_empty() {
            return None;
        }
        // Substitute at most a couple of slots: replacing everything would
        // just echo the input back, which is not a reply either.
        let mut used: Vec<&str> = Vec::new();
        let mut swapped = 0;
        for (i, tag) in tags.iter().enumerate() {
            if swapped >= 2 || i >= words.len() {
                break;
            }
            if let Some((_, w)) = topic
                .iter()
                .find(|(t, w)| t == tag && !used.contains(&w.as_str()))
            {
                words[i] = w.clone();
                used.push(w);
                swapped += 1;
            }
        }
        Some(capitalize(&words.join(" ")))
    }

    /// Propose a reply ABOUT `input`, kept only if the engine accepts it.
    ///
    /// Falls back to an unconditioned proposal when the input offers no
    /// content words to work with — a bare "hello" has nothing to be about.
    pub fn reply_about<R: Rng>(
        &self,
        validator: &Validator,
        rng: &mut R,
        input: &str,
        max_attempts: usize,
    ) -> Proposal {
        let topic = self.topic_words(input);
        let mut rejected = Vec::new();
        for attempt in 1..=max_attempts {
            let candidate = if topic.is_empty() {
                self.propose_one(rng, 1.0)
            } else {
                self.propose_about(rng, 1.0, &topic)
            };
            let Some(candidate) = candidate else { continue };
            if validator.is_valid(&candidate) {
                return Proposal { sentence: Some(candidate), attempts: attempt, rejected };
            }
            rejected.push(candidate);
        }
        Proposal { sentence: None, attempts: max_attempts, rejected }
    }

    /// Propose until the ENGINE accepts one, or `max_attempts` is spent.
    ///
    /// Keeping the rejects is deliberate. "The model needed four tries" is a
    /// measurement; "here is a sentence" is not.
    pub fn reply<R: Rng>(
        &self,
        validator: &Validator,
        rng: &mut R,
        max_attempts: usize,
    ) -> Proposal {
        let mut rejected = Vec::new();
        for attempt in 1..=max_attempts {
            let Some(candidate) = self.propose_one(rng, 1.0) else {
                continue;
            };
            if validator.is_valid(&candidate) {
                return Proposal { sentence: Some(candidate), attempts: attempt, rejected };
            }
            rejected.push(candidate);
        }
        Proposal { sentence: None, attempts: max_attempts, rejected }
    }

    /// The lexicon this generator realizes against — handy for callers that
    /// want to report on it.
    pub fn lexicon(&self) -> &Lexicon {
        self.lexicon
    }
}

fn capitalize(s: &str) -> String {
    let mut c = s.chars();
    let body: String = match c.next() {
        Some(first) => first.to_uppercase().collect::<String>() + c.as_str(),
        None => String::new(),
    };
    // Empty stays empty: a lone "." is not a sentence, and the caller treats
    // an empty proposal as "nothing usable came out" rather than as a reply.
    if body.is_empty() || body.ends_with(['.', '!', '?']) {
        body
    } else {
        format!("{body}.")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn capitalize_adds_a_terminator_once() {
        assert_eq!(capitalize("the dog barked"), "The dog barked.");
        assert_eq!(capitalize("the dog barked."), "The dog barked.");
        assert_eq!(capitalize("who is there?"), "Who is there?");
        assert_eq!(capitalize(""), "");
    }
}
