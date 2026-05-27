// lexicon/adverbs/degree.rs - Degree adverbs (to what extent)

use super::super::{Lexicon, WordType};

fn add(lexicon: &mut Lexicon, words: &[&str]) -> usize {
    for w in words {
        lexicon.add_word(w, WordType::Adverb);
    }
    words.len()
}

pub fn load(lexicon: &mut Lexicon) -> usize {
    let mut count = 0;
    
    // Basic degree adverbs
    count += add(lexicon, &[
        "very", "quite", "rather", "pretty", "extremely", "terribly",
        "awfully", "incredibly", "unbelievably", "remarkably", "surprisingly",
        "absolutely", "completely", "totally", "utterly", "entirely",
        "thoroughly", "perfectly", "exactly", "precisely", "almost", "nearly",
        "barely", "hardly", "scarcely", "merely", "just", "only", "even",
        "too", "enough", "so", "such", "as", "more", "less", "most", "least",
        "increasingly", "decreasingly", "significantly", "substantially",
        "moderately", "reasonably", "fairly", "somewhat",
    ]);
    
    // Intensifiers (strong degree)
    count += add(lexicon, &[
        "highly", "extraordinarily", "exceptionally", "exceedingly", "immensely",
        "vastly", "enormously", "tremendously", "colossally", "gigantically",
        "monumentally", "profoundly", "deeply", "intensely", "powerfully",
        "strongly", "mightily", "potently", "forcefully", "vehemently",
        "passionately", "fervently", "ardently", "zealously", "eagerly",
        "desperately", "urgently", "critically", "vitally", "essentially",
        "considerably", "drastically", "exponentially", "radically",
        "phenomenally", "astoundingly", "staggeringly", "mind-bogglingly",
        "stupendously", "prodigiously", "marvelously", "fantastically",
    ]);
    
    // Diminishers (weak degree)
    count += add(lexicon, &[
        "slightly", "marginally", "minimally", "negligibly", "insignificantly",
        "trivially", "moderately", "partially", "somewhat", "fairly",
        "reasonably", "comparatively", "relatively", "proportionally",
        "infinitesimally", "imperceptibly", "subtly", "faintly", "vaguely",
        "ambiguously", "indistinctly", "dimly", "remotely", "distantly",
        "nominally", "superficially", "tangentially", "peripherally",
    ]);
    
    // Approximators
    count += add(lexicon, &[
        "approximately", "roughly", "about", "around", "circa", "nearly",
        "almost", "practically", "virtually", "essentially", "basically",
        "fundamentally", "substantially", "considerably", "appreciably",
        "more or less", "give or take", "roughly speaking", "approximately",
        "close to", "nearly", "just about", "all but",
        "in the neighborhood of", "in the ballpark of",
    ]);
    
    // Comparative degree adverbs
    count += add(lexicon, &[
        "more", "less", "most", "least", "increasingly", "decreasingly",
        "progressively", "regressively", "cumulatively", "additively",
        "exponentially", "logarithmically", "linearly", "geometrically",
        "arithmetically", "proportionally", "disproportionately",
        "comparatively", "relatively", "analogously", "correspondingly",
        "inversely", "reciprocally", "proportionately",
    ]);
    
    // Emphasizers
    count += add(lexicon, &[
        "definitely", "certainly", "undoubtedly", "indisputably", "unquestionably",
        "indeed", "truly", "really", "actually", "literally", "figuratively",
        "honestly", "frankly", "candidly", "openly", "bluntly", "directly",
        "plainly", "simply", "clearly", "obviously", "evidently",
        "manifestly", "patently", "visibly", "noticeably", "markedly",
        "decidedly", "distinctly", "emphatically", "unequivocally",
    ]);
    
    // Maximal degree
    count += add(lexicon, &[
        "utmost", "supreme", "ultimate", "paramount", "preeminent",
        "unsurpassably", "unbeatably", "incomparably", "unparalleledly",
        "matchlessly", "peerlessly", "unequaled", "unmatched", "unrivaled",
        "consummately", "perfectly", "ideally", "optimally",
        "quintessentially", "archetypally", "paradigmatically",
    ]);
    
    // Minimal degree
    count += add(lexicon, &[
        "minimally", "least", "minimally", "basically", "elementarily",
        "fundamentally", "essentially", "intrinsically", "inherently",
        "innately", "naturally", "characteristically", "typically",
        "marginally", "barely", "hardly", "scarcely",
        "fractionally", "infinitesimally", "imperceptibly",
    ]);
    
    // Excessiveness
    count += add(lexicon, &[
        "overly", "excessively", "immoderately", "inordinately", "unduly",
        "disproportionately", "unreasonably", "extravagantly", "exorbitantly",
        "exaggeratedly", "hyperbolically", "superfluously", "redundantly",
    ]);
    
    // Sufficiency
    count += add(lexicon, &[
        "sufficiently", "adequately", "enough", "plenty", "amply", "abundantly",
        "copiously", "plentifully", "satisfactorily", "acceptably",
        "tolerably", "passably", "decently", "competently",
    ]);
    
    count
}