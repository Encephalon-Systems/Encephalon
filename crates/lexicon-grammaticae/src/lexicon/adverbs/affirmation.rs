// lexicon/adverbs/affirmation.rs - Affirmation, negation, and probability adverbs

use super::super::{Lexicon, WordType};

fn add(lexicon: &mut Lexicon, words: &[&str]) -> usize {
    for w in words {
        lexicon.add_word(w, WordType::Adverb);
    }
    super::category::tag_many(words, super::category::AdvCategory::AFFIRMATION);
    words.len()
}

pub fn load(lexicon: &mut Lexicon) -> usize {
    let mut count = 0;
    
    // Affirmation adverbs (yes/positive)
    count += add(lexicon, &[
        "yes", "indeed", "certainly", "definitely", "surely", "absolutely",
        "positively", "affirmatively", "undoubtedly", "unquestionably",
        "indisputably", "incontrovertibly", "unequivocally", "unambiguously",
        "clearly", "obviously", "evidently", "apparently", "manifestly",
        "patently", "transparently", "explicitly", "expressly", "specifically",
        "precisely", "exactly", "literally", "truly", "really", "actually",
        "genuinely", "honestly", "frankly", "candidly", "openly",
    ]);
    
    // Strong affirmation
    count += add(lexicon, &[
        "absolutely", "definitely", "certainly", "undoubtedly", "unquestionably",
        "assuredly", "surely", "positively", "emphatically", "adamantly",
        "vigorously", "forcefully", "passionately", "wholeheartedly",
    ]);
    
    // Weak affirmation
    count += add(lexicon, &[
        "probably", "perhaps", "maybe", "possibly", "presumably",
        "supposedly", "allegedly", "reportedly", "ostensibly",
        "seemingly", "apparently", "evidently", "conceivably", "plausibly",
        "feasibly", "credibly", "believably", "questionably", "dubiously",
        "tentatively", "conditionally", "provisionally", "hypothetically",
        "theoretically", "speculatively", "arguably", "debatably",
    ]);
    
    // Negation adverbs (no/negative)
    count += add(lexicon, &[
        "no", "not", "never", "nay", "negative",
        "none", "nothing", "nowhere", "nope",
        "nah",
    ]);
    
    // Probability adverbs (certainty spectrum)
    count += add(lexicon, &[
        // 100% certain
        "absolutely", "definitely", "certainly", "undoubtedly", "indisputably",
        // 70-89%
        "likely", "probably", "presumably", "supposedly",
        // 50-69%
        "possibly", "perhaps", "maybe", "conceivably",
        // 30-49%
        "unlikely", "improbably", "doubtfully", "questionably",
    ]);
    
    // Degree of certainty
    count += add(lexicon, &[
        "arguably", "debatably", "controversially", "questionably",
        "disputably", "contentiously", "speculatively", "conjecturally",
        "hypothetically", "theoretically", "supposedly", "allegedly",
        "reportedly", "ostensibly", "purportedly", "reputedly",
    ]);
    
    // Epistemic modality adverbs
    count += add(lexicon, &[
        "necessarily", "inevitably", "unavoidably", "inescapably",
        "certainly", "definitely", "absolutely", "positively",
        "possibly", "potentially", "feasibly", "plausibly",
        "impossibly", "infeasibly", "implausibly", "unlikely",
    ]);
    
    // Rhetorical affirmation
    count += add(lexicon, &[
        "indeed", "truly", "certainly",
        "assuredly", "emphatically", "decidedly", "distinctly",
        "unequivocally", "unambiguously", "unmistakably",
    ]);
    
    count
}