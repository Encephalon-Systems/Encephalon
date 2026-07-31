// src/lexicon/thesaurus/nouns/diseases.rs - authored noun entries (diseases).
//
// A dedicated medical-disease thesaurus file, separate from the broader `health`
// domain, mirroring the lexicon's `nouns/sublexicon/diseases.rs`.

use crate::lexicon::thesaurus::{noun, WordSense};

pub(super) fn entries() -> Vec<(&'static str, WordSense)> {
    vec![
        ("tuberculosis", noun("an infectious bacterial disease chiefly affecting the lungs",
            &["consumption", "tb", "phthisis"], &[])),
        ("cholera", noun("an infectious and often fatal disease of the small intestine",
            &["plague"], &[])),
        ("smallpox", noun("an acute contagious viral disease marked by pustules",
            &["pox", "variola"], &[])),
        ("malaria", noun("a disease transmitted by mosquitoes, causing recurrent fever",
            &["ague", "marsh fever"], &[])),
        ("influenza", noun("a contagious viral infection of the respiratory passages",
            &["flu", "grippe"], &[])),
        // Definition merged from the former duplicate in health.rs (the more
        // specific of the two). "pleurisy" was listed as a synonym and is not
        // one — it inflames the pleura, not the air sacs — so it is dropped
        // rather than carried over.
        ("pneumonia", noun("an infection that inflames the air sacs of the lungs",
            &[], &[])),
        ("typhoid", noun("an infectious bacterial fever spread by contaminated food or water",
            &["enteric fever"], &[])),
        ("dysentery", noun("infection of the intestines causing severe diarrhea",
            &["flux"], &[])),
        ("measles", noun("an infectious viral disease causing fever and a red rash",
            &["rubeola"], &[])),
        ("polio", noun("an infectious viral disease that can cause paralysis",
            &["poliomyelitis", "infantile paralysis"], &[])),
        ("cancer", noun("a disease caused by uncontrolled division of abnormal cells",
            &["tumor", "malignancy", "carcinoma"], &[])),
        ("diabetes", noun("a disorder marked by high blood sugar levels",
            &[], &[])),
        ("leprosy", noun("a chronic infectious disease affecting the skin and nerves",
            &["hansen's disease"], &[])),
        ("plague", noun("a contagious epidemic disease with a high death rate",
            &["pestilence", "epidemic", "scourge"], &[])),
        ("scurvy", noun("a disease caused by a deficiency of vitamin C",
            &[], &[])),
    ]
}
