//! Sense-specific concepts. The display label and search hints are not graph edges.
use super::{Edge, Step};
use once_cell::sync::Lazy;
use std::collections::HashMap;

pub struct Sense {
    pub word: &'static str,
    pub label: &'static str,
    pub hints: &'static str,
    pub gloss: &'static str,
    pub node: &'static str,
    pub facts: &'static [(Edge, &'static str)],
}

use Edge::{HasPart, HasProperty, IsA, PartOf};
use lexicon_grammaticae::lexicon::thesaurus::{
    CAN_ABILITY, CAN_PERMISSION, CAN_POSSIBILITY, CAN_PRESERVE,
};
pub static SENSES: &[Sense] = &[
    Sense {
        word: "can",
        label: "container",
        hints: "tin noun metal",
        gloss: "a cylindrical metal container",
        node: "metal can",
        facts: &[(IsA, "container"), (HasProperty, "metal")],
    },
    Sense {
        word: "can",
        label: "preservation",
        hints: "verb preserve canning food",
        gloss: CAN_PRESERVE,
        node: "food canning",
        facts: &[(IsA, "preservation method")],
    },
    Sense {
        word: "can",
        label: "ability",
        hints: "able capability skill",
        gloss: CAN_ABILITY,
        node: "ability modal",
        facts: &[
            (IsA, "modal verb"),
            (HasProperty, "used to express ability"),
        ],
    },
    Sense {
        word: "can",
        label: "permission",
        hints: "allowed permitted",
        gloss: CAN_PERMISSION,
        node: "permission modal",
        facts: &[
            (IsA, "modal verb"),
            (HasProperty, "used to express permission"),
        ],
    },
    Sense {
        word: "can",
        label: "possibility",
        hints: "possible",
        gloss: CAN_POSSIBILITY,
        node: "possibility modal",
        facts: &[
            (IsA, "modal verb"),
            (HasProperty, "used to express possibility"),
        ],
    },
    Sense {
        word: "bat",
        label: "animal",
        hints: "mammal flying wings flew flies cave nocturnal",
        gloss: "a flying mammal with wings made of skin",
        node: "flying bat",
        facts: &[(IsA, "mammal"), (HasProperty, "winged"), (HasPart, "wing")],
    },
    Sense {
        word: "bat",
        label: "sports equipment",
        hints: "sport sports baseball cricket equipment swung batter",
        gloss: "a club used to hit a ball in sports such as baseball or cricket",
        node: "sports bat",
        facts: &[
            (IsA, "piece of sports equipment"),
            (HasProperty, "handheld"),
            (HasPart, "handle"),
        ],
    },
    Sense {
        word: "bank",
        label: "financial institution",
        hints: "money finance financial deposit savings loan",
        gloss: "an institution that accepts deposits and lends money",
        node: "financial bank",
        facts: &[(IsA, "financial institution"), (HasProperty, "regulated")],
    },
    Sense {
        word: "bank",
        label: "riverbank",
        hints: "river water shore stream",
        gloss: "the land along the edge of a river",
        node: "riverbank",
        facts: &[(IsA, "landform"), (HasProperty, "alongside water")],
    },
    Sense {
        word: "spring",
        label: "season",
        hints: "season weather winter summer flowers",
        gloss: "the season between winter and summer",
        node: "spring season",
        facts: &[(IsA, "season"), (HasProperty, "between winter and summer")],
    },
    Sense {
        word: "spring",
        label: "water source",
        hints: "water stream",
        gloss: "a place where water flows naturally out of the ground",
        node: "natural spring",
        facts: &[(IsA, "water source"), (HasProperty, "naturally occurring")],
    },
    Sense {
        word: "spring",
        label: "mechanical spring",
        hints: "coil metal mechanical",
        gloss: "an elastic device that stores energy when compressed or stretched",
        node: "mechanical spring",
        facts: &[(IsA, "elastic device"), (HasProperty, "elastic")],
    },
    Sense {
        word: "crane",
        label: "bird",
        hints: "animal wings",
        gloss: "a long-legged bird with a long neck",
        node: "crane bird",
        facts: &[
            (IsA, "bird"),
            (HasProperty, "long-legged"),
            (HasPart, "wing"),
        ],
    },
    Sense {
        word: "crane",
        label: "machine",
        hints: "construction equipment lifting hoisted",
        gloss: "a machine that lifts and moves heavy loads",
        node: "lifting crane",
        facts: &[(IsA, "machine"), (HasProperty, "used for lifting")],
    },
    Sense {
        word: "mouse",
        label: "animal",
        hints: "rodent",
        gloss: "a small rodent with a pointed snout",
        node: "house mouse",
        facts: &[(IsA, "rodent"), (HasProperty, "small"), (HasPart, "tail")],
    },
    Sense {
        word: "mouse",
        label: "computer device",
        hints: "computer computing device clicked cursor",
        gloss: "a handheld device used to move a pointer on a screen",
        node: "computer mouse",
        facts: &[(IsA, "computer device"), (HasProperty, "handheld")],
    },
    Sense {
        word: "bark",
        label: "tree covering",
        hints: "tree wood",
        gloss: "the protective outer covering of a tree",
        node: "tree bark",
        facts: &[
            (IsA, "tree covering"),
            (HasProperty, "protective"),
            (PartOf, "tree"),
        ],
    },
    Sense {
        word: "bark",
        label: "animal sound",
        hints: "dog sound noise",
        gloss: "a short, sharp sound made by a dog or another animal",
        node: "dog bark",
        facts: &[(IsA, "animal sound"), (HasProperty, "audible")],
    },
];

pub fn readings(word: &str) -> impl Iterator<Item = &'static Sense> + '_ {
    SENSES.iter().filter(move |s| s.word == word)
}

// Index both directions once. Shipped facts survive memory rebuilds and
// never acquire the provenance of facts taught by a user.
pub(super) static LINKS: Lazy<HashMap<&'static str, Vec<Step>>> = Lazy::new(|| {
    let mut links = HashMap::<_, Vec<Step>>::new();
    let mut add = |from: &'static str, edge: Edge, to: &'static str| {
        links.entry(from).or_default().push(Step {
            edge,
            to: to.into(),
        });
        if edge == HasProperty {
            return;
        }
        links.entry(to).or_default().push(Step {
            edge: edge.inverse(),
            to: from.into(),
        });
    };
    for sense in SENSES {
        for &(edge, to) in sense.facts {
            add(sense.node, edge, to);
        }
    }
    for (child, parent) in [
        ("piece of sports equipment", "artifact"),
        ("elastic device", "artifact"),
        ("computer device", "artifact"),
        ("machine", "artifact"),
        ("rodent", "mammal"),
    ] {
        add(child, IsA, parent);
    }
    links
});
