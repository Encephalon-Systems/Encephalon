// src/lexicon/thesaurus/adverbs/e.rs - Adverb thesaurus data (E).

use super::super::adv;
use super::super::WordSense;

pub(super) fn entries() -> Vec<(&'static str, WordSense)> {
    vec![
        ("eagerly", adv("with keen interest or enthusiasm",
            &["keenly", "enthusiastically", "avidly", "readily"],
            &["reluctantly", "unwillingly"])),
        ("easily", adv("without difficulty or effort",
            &["effortlessly", "readily", "smoothly", "comfortably"],
            &["hardly", "barely"])),
        ("elsewhere", adv("in, at, or to some other place",
            &["somewhere else"],
            &["here"])),
        ("enough", adv("to the required degree or extent",
            &["sufficiently", "adequately", "satisfactorily"],
            &["insufficiently"])),
        ("entirely", adv("completely and without exception",
            &["wholly", "fully", "totally", "altogether"],
            &["partly", "partially"])),
        ("eventually", adv("in the end, especially after a long delay",
            &["ultimately", "finally", "in time", "at last"],
            &["immediately", "now"])),
        ("everywhere", adv("in or to all places",
            &["all over", "throughout", "ubiquitously"],
            &["nowhere"])),
    ]
}
