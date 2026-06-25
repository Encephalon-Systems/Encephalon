// src/lexicon/thesaurus/adjectives/corpus.rs - Adjective thesaurus data harvested
// from the history_files corpus (2026-06-24/25). Kept in one batch (rather than
// scattered across the per-letter files) since they are a single coherent
// vocab-coverage addition; mirrors the lexicon additions in adjectives/{quality,
// condition,origin}.rs so the thesaurus-coverage drift guard stays green.

use super::super::adj;
use super::super::WordSense;

pub(super) fn entries() -> Vec<(&'static str, WordSense)> {
    vec![
        ("ablaze", adj("burning fiercely; brightly lit or glowing",
            &["on fire", "aflame", "blazing"], &["extinguished"])),
        ("aglow", adj("glowing with warmth, light, or emotion",
            &["glowing", "radiant", "luminous"], &["dull"])),
        ("astir", adj("in a state of movement or activity; awake and out of bed",
            &["active", "moving", "bustling"], &["still", "quiet"])),
        ("bourgeois", adj("belonging to the middle class; conventionally materialistic",
            &["middle-class", "conventional", "materialistic"], &["proletarian"])),
        ("coloured", adj("having a colour other than black or white; (dated) of non-white descent",
            &["coloured", "tinted"], &["colourless"])),
        ("complicit", adj("involved with others in wrongdoing",
            &["conspiring", "collusive", "implicated"], &["innocent", "uninvolved"])),
        ("disadvantaged", adj("lacking the resources or opportunities available to others",
            &["deprived", "underprivileged", "marginalized"], &["privileged", "advantaged"])),
        ("famed", adj("known about by many people; famous",
            &["famous", "renowned", "celebrated", "noted"], &["unknown", "obscure"])),
        ("gandhian", adj("relating to Mahatma Gandhi or his principles of nonviolence",
            &["nonviolent"], &[])),
        ("grassroots", adj("originating among ordinary people at a local level",
            &["local", "popular", "bottom-up"], &["top-down"])),
        ("homoerotic", adj("concerning or arousing same-sex desire",
            &[], &[])),
        ("investigative", adj("inquiring into and examining a matter systematically",
            &["inquiring", "probing", "exploratory"], &[])),
        ("latina", adj("relating to a woman of Latin American origin or descent",
            &["latin american"], &[])),
        ("ordained", adj("appointed to the ministry of a church; officially ordered",
            &["consecrated", "appointed"], &[])),
        ("presbyterian", adj("relating to a Protestant church governed by elders",
            &["reformed"], &[])),
        ("schizophrenic", adj("relating to schizophrenia; (informal) inconsistent or contradictory",
            &["contradictory", "inconsistent"], &["coherent"])),
        ("textual", adj("relating to or contained in a written text",
            &["written", "documentary", "literary"], &[])),
        ("transformative", adj("causing a marked or dramatic change",
            &["transforming", "revolutionary", "life-changing"], &["negligible"])),
        ("uncontrolled", adj("not regulated, restrained, or kept in check",
            &["unrestrained", "unchecked", "rampant"], &["controlled", "regulated"])),
        ("undetected", adj("not noticed or discovered",
            &["unnoticed", "unseen", "hidden"], &["detected", "discovered"])),
        ("unearned", adj("not gained or deserved through work or merit",
            &["undeserved", "unmerited"], &["earned", "deserved"])),
        ("unexamined", adj("not inspected, scrutinized, or questioned",
            &["unquestioned", "unscrutinized"], &["examined", "scrutinized"])),
        ("uniformed", adj("wearing a uniform",
            &["liveried"], &["plainclothes"])),
        ("unnamed", adj("not identified or referred to by name",
            &["anonymous", "unidentified", "nameless"], &["named", "identified"])),
        ("unverified", adj("not confirmed or proven to be true",
            &["unconfirmed", "unsubstantiated"], &["verified", "confirmed"])),
    ]
}
