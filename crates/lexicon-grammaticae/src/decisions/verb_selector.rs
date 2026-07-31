// src/decisions/verb_selector.rs - Logic for selecting verbs with agreement

use super::AgreementChecker;
use crate::lexicon::{Lexicon, WordType};
use rand::Rng;

pub struct VerbSelector<'a> {
    lexicon: &'a Lexicon,
}

impl<'a> VerbSelector<'a> {
    pub fn new(lexicon: &'a Lexicon) -> Self {
        Self { lexicon }
    }
    
    /// Select a be-verb that agrees with the subject.
    ///
    /// Delegates the number decision to [`AgreementChecker`] rather than
    /// re-implementing it. This file used to carry three separate copies of an
    /// "ends in -s" test, which called "the children" singular and "the news"
    /// plural; see the note there.
    pub fn select_be_verb(&self, subject: Option<&str>, rng: &mut impl Rng) -> String {
        if let Some(subj) = subject {
            return AgreementChecker::new(self.lexicon).get_be_verb(subj).to_string();
        }
        let be_verbs = ["is", "are", "was", "were"];
        let idx = rng.gen_range(0..be_verbs.len());
        be_verbs[idx].to_string()
    }

    /// Select a past participle (for perfect tenses like "have eaten", "has gone").
    ///
    /// Simple-past-only forms are excluded. "saw", "ran", "went", "wore", "stole"
    /// are all tagged VerbPast, but none of them can follow have/has/had — the
    /// validator's own `check_perfect_participle` rejects "they have saw". 134 of
    /// the 8728 words in the VerbPast pool are such forms, so drawing blindly
    /// produced an invalid perfect about 1.5% of the time. Where a form has a
    /// known participle counterpart ("saw" -> "seen") we use it instead of
    /// discarding the draw.
    pub fn select_past_participle(&self, rng: &mut impl Rng) -> String {
        let participles = self.lexicon.list_words_by_type(&WordType::VerbPast);
        if !participles.is_empty() {
            // A few draws, repairing or rejecting simple-past-only forms.
            for _ in 0..8 {
                let idx = rng.gen_range(0..participles.len());
                let w = &participles[idx];
                if !crate::lexicon::is_simple_past_only(w) {
                    return w.clone();
                }
                if let Some(p) = crate::lexicon::participle_of_past(w) {
                    return p.to_string();
                }
            }
        }
        let fallback = [
            "eaten", "drunk", "walked", "talked", "slept", "played",
            "worked", "studied", "sung", "danced", "jumped", "stood",
        ];
        let idx = rng.gen_range(0..fallback.len());
        fallback[idx].to_string()
    }
    
    /// Select a verb that agrees with the subject
    pub fn select_verb(&self, word_type: &WordType, subject: Option<&str>, rng: &mut impl Rng) -> String {
        match word_type {
            WordType::VerbBe => self.select_be_verb(subject, rng),
            WordType::VerbPast => self.select_past_participle(rng),
            WordType::VerbSg => {
                if let Some(subj) = subject {
                    let is_singular =
                        AgreementChecker::new(self.lexicon).is_singular_subject(subj);
                    if !is_singular {
                        let plural_words = self.lexicon.list_words_by_type(&WordType::VerbPl);
                        if !plural_words.is_empty() {
                            let idx = rng.gen_range(0..plural_words.len());
                            return plural_words[idx].clone();
                        }
                    }
                }
                let verbs = self.lexicon.list_words_by_type(&WordType::VerbSg);
                if !verbs.is_empty() {
                    let idx = rng.gen_range(0..verbs.len());
                    verbs[idx].clone()
                } else {
                    "runs".to_string()
                }
            }
            WordType::VerbPl => {
                if let Some(subj) = subject {
                    let is_plural =
                        !AgreementChecker::new(self.lexicon).is_singular_subject(subj);
                    if !is_plural {
                        let singular_words = self.lexicon.list_words_by_type(&WordType::VerbSg);
                        if !singular_words.is_empty() {
                            let idx = rng.gen_range(0..singular_words.len());
                            return singular_words[idx].clone();
                        }
                    }
                }
                let verbs = self.lexicon.list_words_by_type(&WordType::VerbPl);
                if !verbs.is_empty() {
                    let idx = rng.gen_range(0..verbs.len());
                    verbs[idx].clone()
                } else {
                    "run".to_string()
                }
            }
            _ => {
                let words = self.lexicon.list_words_by_type(word_type);
                if !words.is_empty() {
                    let idx = rng.gen_range(0..words.len());
                    words[idx].clone()
                } else {
                    "run".to_string()
                }
            }
        }
    }
}