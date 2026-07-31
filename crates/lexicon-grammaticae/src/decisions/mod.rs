// src/decisions/mod.rs - Decision-making module for word selection

mod subject_selector;
mod verb_selector;
mod determiner_selector;
mod function_word_selector;
mod agreement;

pub use subject_selector::SubjectSelector;
pub use verb_selector::VerbSelector;
pub use determiner_selector::DeterminerSelector;
pub use function_word_selector::FunctionWordSelector;
pub use agreement::AgreementChecker;

use crate::lexicon::Lexicon;

/// Main decision engine that coordinates all selectors
pub struct DecisionEngine<'a> {
    pub subject: SubjectSelector<'a>,
    pub verb: VerbSelector<'a>,
    pub determiner: DeterminerSelector,
    pub function_word: FunctionWordSelector,
    pub agreement: AgreementChecker<'a>,
}

impl<'a> DecisionEngine<'a> {
    pub fn new(lexicon: &'a Lexicon) -> Self {
        Self {
            subject: SubjectSelector::new(lexicon),
            verb: VerbSelector::new(lexicon),
            determiner: DeterminerSelector::new(),
            function_word: FunctionWordSelector::new(),
            agreement: AgreementChecker::new(lexicon),
        }
    }
}