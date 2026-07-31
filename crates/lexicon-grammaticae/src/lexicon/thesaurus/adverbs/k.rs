// src/lexicon/thesaurus/adverbs/k.rs - Adverb thesaurus data (K).

use super::super::adv;
use super::super::WordSense;

pub(super) fn entries() -> Vec<(&'static str, WordSense)> {
    vec![
        ("keenly", adv("with great eagerness or sharp intensity",
            &["eagerly", "acutely", "intensely", "sharply"],
            &["indifferently", "dully"])),
        ("kindly", adv("in a kind and considerate manner",
            &["benevolently", "considerately", "graciously", "warmly"],
            &["unkindly", "cruelly"])),
        ("knowingly", adv("in a deliberate and aware manner",
            &["deliberately", "consciously", "wittingly", "intentionally"],
            &["unknowingly", "unwittingly"])),
        ("kaleidoscopically", adv("in a constantly and brilliantly changing manner",
            &["variably", "shiftingly", "multifariously"],
            &["uniformly", "monotonously"])),
        ("kinetically", adv("in a way relating to or producing motion",
            &["dynamically", "energetically", "actively"],
            &["statically", "inertly"])),
        ("knavishly", adv("in a dishonest or roguish manner",
            &["roguishly", "deceitfully", "slyly"],
            &["honestly", "uprightly"])),
        ("knottily", adv("in an intricate or perplexing manner",
            &["intricately", "perplexingly", "tortuously"],
            &["simply", "plainly"])),
        ("knowledgeably", adv("in a way that shows great knowledge or understanding",
            &["expertly", "authoritatively", "competently"],
            &["ignorantly", "cluelessly"])),
        ("kiddingly", adv("in a teasing, joking manner",
            &["teasingly", "jokingly", "playfully"],
            &["seriously", "earnestly"])),
        ("kindheartedly", adv("in a kind and sympathetic way",
            &["compassionately", "benevolently", "tenderly"],
            &["callously", "cruelly"])),
    ]
}
