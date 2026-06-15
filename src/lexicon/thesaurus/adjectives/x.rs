// src/lexicon/thesaurus/adjectives/x.rs - Adjective thesaurus data (X).

use super::super::adj;
use super::super::WordSense;

pub(super) fn entries() -> Vec<(&'static str, WordSense)> {
    vec![
        ("xanthic", adj("of or tending toward a yellow color",
            &["yellowish", "xanthous", "golden"],
            &[])),
        ("xanthous", adj("yellow or yellowish in color",
            &["yellow", "yellowish", "golden"],
            &[])),
        ("xenial", adj("relating to hospitality between host and guest",
            &["hospitable", "welcoming", "cordial"],
            &["inhospitable", "unwelcoming"])),
        ("xenogenic", adj("originating outside the organism; of foreign origin",
            &["exogenous", "foreign", "external"],
            &["endogenous", "native"])),
        ("xenophobic", adj("having a deep dislike of foreigners or strangers",
            &["intolerant", "insular", "parochial"],
            &["tolerant", "welcoming"])),
        ("xeric", adj("characterized by or adapted to very dry conditions",
            &["arid", "dry", "parched"],
            &["moist", "humid"])),
        ("xerographic", adj("relating to dry-copying reproduction of images",
            &["photocopied", "reprographic"],
            &[])),
        ("xerophilous", adj("thriving in or adapted to a dry environment",
            &["drought-tolerant", "arid-adapted"],
            &["hydrophilous"])),
        ("xerothermic", adj("characterized by dry heat",
            &["hot-dry", "torrid", "parched"],
            &["cool", "humid"])),
        ("xiphoid", adj("shaped like a sword; ensiform",
            &["sword-shaped", "ensiform"],
            &[])),
        ("xylographic", adj("relating to engraving on or printing from wood",
            &["woodcut", "engraved"],
            &[])),
        ("xyloid", adj("resembling wood in texture or substance",
            &["woody", "ligneous"],
            &[])),
    ]
}
