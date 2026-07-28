// lexicon/adverbs/degree.rs - Degree adverbs (to what extent)

use super::super::{Lexicon, WordType};

fn add(lexicon: &mut Lexicon, words: &[&str]) -> usize {
    for w in words {
        lexicon.add_word(w, WordType::Adverb);
    }
    super::category::tag_many(words, super::category::AdvCategory::DEGREE);
    words.len()
}

pub fn load(lexicon: &mut Lexicon) -> usize {
    let mut count = 0;
    
    // Basic degree adverbs
    count += add(lexicon, &[
        // "far" is a degree adverb ("far better", "far more", "by far") and
        // needs the tag so the 0-prep retag in lexicon/mod.rs leaves it alone:
        // it also has a preposition reading, and "by far the best player" puts
        // it right before a determiner, which is exactly that rule's trigger.
        "far",
        "very", "quite", "rather", "pretty", "extremely", "terribly",
        "awfully", "incredibly", "unbelievably", "remarkably", "surprisingly",
        "absolutely", "completely", "totally", "utterly", "entirely",
        "thoroughly", "perfectly", "exactly", "precisely", "almost", "nearly",
        "barely", "hardly", "scarcely", "merely", "just", "only", "even",
        "too", "enough", "so", "such", "as", "more", "less", "most", "least",
        "overmuch",
        "increasingly", "decreasingly", "significantly", "substantially",
        "moderately", "reasonably", "fairly", "somewhat",
    ]);
    
    // Intensifiers (strong degree)
    count += add(lexicon, &[
        "highly", "extraordinarily", "exceptionally", "exceedingly", "immensely",
        "vastly", "enormously", "tremendously", "profoundly", "deeply", "intensely", "powerfully",
        "strongly", "mightily", "potently", "forcefully", "vehemently",
        "passionately", "fervently", "ardently", "zealously", "eagerly",
        "desperately", "urgently", "critically", "vitally", "essentially",
        "considerably", "drastically", "exponentially", "radically",
        "phenomenally", "astoundingly", "staggeringly",
        "stupendously", "marvelously", "fantastically",
    ]);
    
    // Manner adverbs with an established DEGREE reading. Each of these is also
    // a true manner adverb ("he argued violently"), but each also intensifies or
    // scopes an adjective ("violently hostile", "purely financial", "wholly
    // cynical", "seriously defective", "largely unmotivated"). They are listed
    // here so the category registry gives them the degree bit and
    // `category::is_manner_only` stops treating them as manner-only — all five
    // were found premodifying adjectives in the real corpus by
    // `examples/probe_adv_adj.rs`.
    count += add(lexicon, &[
        "largely", "purely", "wholly", "seriously", "violently",
        "solely", "entirely", "utterly", "bitterly",
        "hopelessly", "desperately", "painfully", "woefully", "acutely",
        "richly", "sharply", "starkly", "keenly",
    ]);

    // Diminishers (weak degree)
    count += add(lexicon, &[
        "slightly", "marginally", "minimally", "negligibly", "insignificantly",
        "trivially", "moderately", "partially", "somewhat", "fairly",
        "reasonably", "comparatively", "relatively", "proportionally",
        "subtly", "faintly", "vaguely",
        "ambiguously", "indistinctly", "dimly", "remotely", "distantly",
        "nominally", "superficially",
    ]);
    
    // Approximators
    count += add(lexicon, &[
        "approximately", "roughly", "about", "around", "circa", "nearly",
        "almost", "practically", "virtually", "essentially", "basically",
        "fundamentally", "substantially", "considerably", "appreciably",
        "nearly", "just about",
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
        "fractionally",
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