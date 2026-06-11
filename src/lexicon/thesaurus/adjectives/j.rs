// src/lexicon/thesaurus/adjectives/j.rs - Adjective thesaurus data (J).

use super::super::adj;
use super::super::WordSense;

pub(super) fn entries() -> Vec<(&'static str, WordSense)> {
    vec![
        ("judicious", adj("having or showing good judgment",
            &["wise", "prudent", "sensible", "sagacious"],
            &["foolish", "rash"])),
        ("juicy", adj("full of juice; richly interesting",
            &["succulent", "moist", "lush"],
            &["dry", "arid"])),
        ("jade", adj("of a bluish-green color",
            &["green"],
            &[])),
        ("jewel", adj("resembling a precious gem; ornamental",
            &["jeweled", "ornamental"],
            &[])),
        ("jumbo", adj("extremely large",
            &["huge", "giant", "oversized"],
            &["tiny"])),
        ("junior", adj("lower in rank or age",
            &["lower", "subordinate", "younger"],
            &["senior"])),
        ("jovial", adj("cheerful and friendly",
            &["cheerful", "jolly", "genial", "convivial"],
            &["morose", "sullen"])),
        ("jaded", adj("tired or bored after too much of something",
            &["weary", "blasé", "cynical"],
            &["fresh", "enthusiastic"])),
        ("jagged", adj("having rough, sharp, uneven edges",
            &["serrated", "ragged", "craggy"],
            &["smooth", "even"])),
        ("jubilant", adj("feeling or expressing great happiness",
            &["elated", "exultant", "triumphant"],
            &["despondent", "dejected"])),
        ("jocular", adj("fond of joking; humorous",
            &["playful", "jokey", "waggish"],
            &["serious", "solemn"])),
        ("jittery", adj("nervous or unable to relax",
            &["nervous", "edgy", "twitchy"],
            &["calm", "composed"])),
        ("jaunty", adj("having a lively, cheerful, confident manner",
            &["sprightly", "perky", "breezy"],
            &["glum", "listless"])),
    ]
}
