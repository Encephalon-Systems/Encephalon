// src/lexicon/thesaurus/adjectives/q.rs - Adjective thesaurus data (Q).

use super::super::adj;
use super::super::WordSense;

pub(super) fn entries() -> Vec<(&'static str, WordSense)> {
    vec![
        ("quadruple", adj("four times as much or as many",
            &["fourfold"],
            &[])),
        ("quaint", adj("attractively old-fashioned",
            &["charming", "picturesque", "old-fashioned"],
            &["modern", "contemporary"])),
        ("quantum", adj("relating to the smallest discrete quantities in physics",
            &[],
            &[])),
        ("quarterly", adj("happening once every three months",
            &[],
            &[])),
        ("queasy", adj("feeling slightly nauseous or uneasy",
            &["nauseous", "sick", "squeamish"],
            &["settled", "comfortable"])),
        ("querulous", adj("complaining in a petulant way",
            &["peevish", "petulant", "fretful"],
            &["contented", "agreeable"])),
        ("quick", adj("moving fast or done in a short time",
            &["fast", "rapid", "swift", "speedy"],
            &["slow", "sluggish"])),
        ("quicker", adj("comparative of quick; more quick",
            &[],
            &[])),
        ("quiet", adj("making little or no noise",
            &["silent", "hushed", "soft", "faint", "noiseless"],
            &["loud", "noisy", "deafening"])),
        ("quirky", adj("having peculiar or unexpected traits",
            &["eccentric", "offbeat", "idiosyncratic"],
            &["conventional", "ordinary"])),
        ("quizzical", adj("indicating mild or amused puzzlement",
            &["questioning", "puzzled", "curious"],
            &["certain", "understanding"])),
        ("quotidian", adj("ordinary or everyday",
            &["everyday", "mundane", "commonplace"],
            &["extraordinary", "exceptional"])),
    ]
}
