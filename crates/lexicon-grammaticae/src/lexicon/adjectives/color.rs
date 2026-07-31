// lexicon/adjectives/color.rs - Color adjectives

use super::super::{Lexicon, WordType};

fn add(lexicon: &mut Lexicon, words: &[&str]) -> usize {
    for w in words {
        lexicon.add_word(w, WordType::Adjective);
    }
    words.len()
}

pub fn load(lexicon: &mut Lexicon) -> usize {
    let mut count = 0;
    
    // Primary colors
    count += add(lexicon, &[
        "red", "blue", "green", "yellow", "orange", "purple", "pink",
        "brown", "black", "white", "gray", "grey", "cyan", "magenta",
        "violet", "indigo", "turquoise", "teal", "maroon", "navy",
        "olive", "lime", "lavender", "coral", "salmon", "peach",
        "mint", "beige", "tan", "ivory", "cream", "silver", "gold",
        "bronze", "copper", "brass",
    ]);
    
    // Color variations
    count += add(lexicon, &[
        "light", "dark", "pale", "deep", "bright", "dull", "vivid",
        "pastel", "neon", "fluorescent", "metallic", "translucent",
        "transparent", "opaque", "clear", "cloudy", "milky", "foggy",
        "rainbow", "multicolored", "monochrome", "colorless",
        "reddish", "bluish", "greenish", "yellowish", "purplish",
        "brownish", "grayish", "whitish", "blackish",
    ]);

    // Additional shades and named colors (expansion).
    count += add(lexicon, &[
        "scarlet", "crimson", "ruby", "burgundy", "claret", "rose", "blush",
        "fuchsia", "amber", "saffron", "mustard", "ochre", "sepia", "umber",
        "russet", "rust", "chestnut", "auburn", "ginger", "hazel", "emerald",
        "jade", "sage", "chartreuse", "azure", "cerulean", "cobalt", "sapphire",
        "periwinkle", "aquamarine", "mauve", "lilac", "plum", "amethyst",
        "charcoal", "slate", "ash", "pewter", "platinum", "ebony", "jet",
        "khaki", "taupe", "apricot", "tangerine", "vermilion", "wine",
    ]);

    count
}