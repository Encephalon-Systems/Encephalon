// src/lexicon/thesaurus/adjectives/q.rs - Adjective thesaurus data (Q).

use super::super::adj;
use super::super::WordSense;

pub(super) fn entries() -> Vec<(&'static str, WordSense)> {
    vec![
        ("quiet", adj("making little or no noise",
            &["silent", "hushed", "soft", "faint", "noiseless"],
            &["loud", "noisy", "deafening"])),
        ("quick", adj("moving fast or done in a short time",
            &["fast", "rapid", "swift", "speedy"],
            &["slow", "sluggish"])),
        ("quantum", adj("relating to the smallest discrete quantities in physics",
            &[],
            &[])),
        ("quicker", adj("comparative of quick; more quick",
            &[],
            &[])),
        ("quaint", adj("attractively old-fashioned",
            &["charming", "picturesque", "old-fashioned"],
            &["modern", "contemporary"])),
        ("queasy", adj("feeling slightly nauseous or uneasy",
            &["nauseous", "sick", "squeamish"],
            &["settled", "comfortable"])),
        ("quirky", adj("having peculiar or unexpected traits",
            &["eccentric", "offbeat", "idiosyncratic"],
            &["conventional", "ordinary"])),
        ("querulous", adj("complaining in a petulant way",
            &["peevish", "petulant", "fretful"],
            &["contented", "agreeable"])),
        ("quizzical", adj("indicating mild or amused puzzlement",
            &["questioning", "puzzled", "curious"],
            &["certain", "understanding"])),
        ("quotidian", adj("ordinary or everyday",
            &["everyday", "mundane", "commonplace"],
            &["extraordinary", "exceptional"])),
    ]
}
