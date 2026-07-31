// lexicon/adverbs/time.rs - Time adverbs (when something happens)

use super::super::{Lexicon, WordType};

fn add(lexicon: &mut Lexicon, words: &[&str]) -> usize {
    for w in words {
        lexicon.add_word(w, WordType::Adverb);
    }
    super::category::tag_many(words, super::category::AdvCategory::TIME);
    words.len()
}

pub fn load(lexicon: &mut Lexicon) -> usize {
    let mut count = 0;
    
    // Point in time adverbs
    count += add(lexicon, &[
        "now", "then", "today", "tomorrow", "yesterday", "tonight",
        "soon", "sooner", "later", "earlier", "immediately", "instantly", "suddenly",
        "eventually", "finally", "ultimately", "already", "yet", "still",
        "just", "recently", "lately", "shortly", "presently",
        "momentarily",
        "concurrently", "simultaneously", "contemporaneously",
    ]);
    
    // Past time adverbs
    count += add(lexicon, &[
        "before", "previously", "formerly", "once", "historically",
        "originally", "initially", "prematurely", "belatedly",
        "ago", "back", "earlier", "prior",
        "traditionally", "conventionally",
    ]);
    
    // Future time adverbs
    count += add(lexicon, &[
        "afterwards", "subsequently", "thereafter", "henceforth",
        "henceforward",
        "eventually", "ultimately", "presently",
    ]);
    
    // Duration adverbs
    count += add(lexicon, &[
        "briefly", "momentarily", "temporarily", "permanently",
        "forever", "eternally", "endlessly", "perpetually", "incessantly",
        "continuously", "constantly", "continually", "uninterruptedly",
        "intermittently", "sporadically", "occasionally", "frequently",
        "lastingly", "persistently",
    ]);
    
    // Frequency with time periods
    count += add(lexicon, &[
        "annually", "biannually", "bimonthly", "biweekly", "daily",
        "fortnightly", "hourly", "minutely", "monthly", "nightly",
        "quarterly", "seasonally", "weekly", "yearly", "centennially",
        "decadally", "millennially", "semiannually", "semimonthly",
        "semiweekly", "triannually", "trimonthly", "triweekly",
        "perennially", "cyclically", "periodically",
        "diurnally", "nocturnally", "annually",
    ]);
    
    // Sequence/time order adverbs
    count += add(lexicon, &[
        "first", "firstly", "second", "secondly", "third", "thirdly",
        "fourth", "fourthly", "fifth", "fifthly", "next", "then",
        "afterwards", "subsequently", "thereafter", "previously",
        "initially", "originally", "formerly", "consequently",
        "last", "lastly", "finally", "ultimately", "eventually",
        "priorly", "subsequently", "consecutively", "sequentially",
        "successively", "progressively", "subsequently",
    ]);
    
    // Approximate time adverbs
    count += add(lexicon, &[
        "approximately", "roughly", "about", "around", "circa",
        "nearly", "almost", "practically", "virtually", "essentially",
        "generally", "broadly", "loosely",
        "or so",
    ]);
    
    // Relative time adverbs
    count += add(lexicon, &[
        "simultaneously", "concurrently", "contemporaneously", "synchronously",
        "asynchronously", "sequentially", "successively", "consecutively",
        "alternately", "rotatingly", "cyclically", "periodically",
        "recurrently", "repetitively", "iteratively",
        "coincidentally", "contemporarily",
        "simultaneously", "concomitantly",
    ]);
    
    // Time relationship adverbs
    count += add(lexicon, &[
        "meanwhile", "meantime", "concurrently", "simultaneously",
        "subsequently", "consequently", "following", "preceding",
        "priorly", "posteriorly", "antecedently", "subsequently",
        "previously", "prematurely", "belatedly", "fashionably",
        "unfashionably", "punctually", "untimely", "timely",
        "thereupon", "whereupon", "hereupon",
        "thereafter", "therebefore", "thereon",
    ]);
    
    // Relative past
    count += add(lexicon, &[
        "recently", "lately", "of late", "newly", "freshly",
        "latterly", "just now", "a moment ago", "not long ago",
        "formerly", "previously", "earlier",
    ]);
    
    // Relative future
    count += add(lexicon, &[
        "soon", "shortly", "presently", "directly", "momentarily",
        "in a moment", "in a while", "before long", "any minute now",
    ]);
    
    count
}