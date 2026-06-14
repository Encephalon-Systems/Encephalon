// src/lexicon/thesaurus/nouns/living_things/plants/mod.rs - generated taxonomic noun thesaurus node.

use crate::lexicon::thesaurus::{noun, WordSense};

mod ferns;
mod flowers;
mod grass;
mod trees;
mod weeds;

pub(super) fn entries() -> Vec<(&'static str, WordSense)> {
    let mut v = vec![
        ("shrub", noun("a woody plant smaller than a tree, with several stems",
            &["bush"],
            &[])),
        ("bush", noun("a low densely branched shrub",
            &["shrub"],
            &[])),
        ("vine", noun("a climbing or trailing plant with a long flexible stem",
            &["creeper"],
            &[])),
        ("moss", noun("a small soft green plant that grows in dense mats",
            &[],
            &[])),
        ("herb", noun("a plant valued for flavor, scent, or medicine",
            &[],
            &[])),
        ("sapling", noun("a young, slender tree",
            &["seedling"],
            &[])),
        ("seedling", noun("a young plant grown from a seed",
            &["sapling"],
            &[])),
        ("blossom", noun("the flower of a plant, especially a fruit tree",
            &["bloom"],
            &[])),
    ];
    v.extend(ferns::entries());
    v.extend(flowers::entries());
    v.extend(grass::entries());
    v.extend(trees::entries());
    v.extend(weeds::entries());
    v
}
