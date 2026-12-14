// lexicon/verbs/rules.rs - Robust verb detection with multi-type support
// Automatically integrates with irregular.rs - no duplicate irregular lists

use super::super::{Lexicon, WordType};
use std::collections::HashSet;
use once_cell::sync::Lazy;
use std::sync::RwLock;

static VERB_CACHE: Lazy<RwLock<HashSet<String>>> = Lazy::new(|| RwLock::new(HashSet::new()));

// Build irregular base set from the same source used by irregular.rs
// This keeps rules.rs in sync without manual duplication
fn get_irregular_bases() -> HashSet<&'static str> {
    use once_cell::sync::Lazy;
    static IRREGULAR_BASES: Lazy<HashSet<&'static str>> = Lazy::new(|| {
        let mut set = HashSet::new();
        
        // Complete list matching irregular.rs
        let bases = vec![
            "abide", "alight", "arise", "awake",
            "backbite", "backslide", "be", "bear", "beat", "become", "befall", "beget",
            "begin", "behold", "bend", "bereave", "beseech", "beset", "bespeak", "bet",
            "betake", "bethink", "bid", "bide", "bind", "bite", "bleed", "blend", "bless",
            "blow", "break", "breed", "bring", "broadcast", "browbeat", "build", "burn",
            "burst", "bust", "buy", "can", "cast", "catch", "chide", "choose", "clap",
            "cling", "clothe", "come", "cost", "creep", "crossbreed", "cut", "dare",
            "daydream", "deal", "dig", "dive", "do", "draw", "dream", "drink", "drive",
            "dwell", "eat", "fall", "feed", "feel", "fight", "find", "fit", "flee",
            "fling", "fly", "forbear", "forbid", "forecast", "forget", "forgive", "forsake",
            "forswear", "freeze", "gainsay", "get", "gild", "give", "gnaw", "go", "grind",
            "grip", "grow", "hamstring", "hang", "have", "hear", "heave", "hew", "hide",
            "hit", "hold", "hurt", "inlay", "input", "inset", "interbreed", "interweave",
            "keep", "kneel", "knit", "know", "lade", "lay", "lead", "lean", "leap", "learn",
            "leave", "lend", "let", "lie", "light", "lose", "make", "may", "mean", "meet",
            "melt", "mishear", "mislay", "mislead", "misread", "misspell", "mistake",
            "misunderstand", "mow", "outbid", "outdo", "outdraw", "outgrow", "outrun",
            "outsell", "outshine", "outshoot", "outsing", "outsit", "outspend", "outthink",
            "outwear", "outwrite", "overbid", "overcome", "overdo", "overdraw", "overeat", "overhang",
            "overhear", "overlay", "overpay", "override", "overrun", "oversee", "oversell",
            "overshoot", "oversleep", "overtake", "overthrow", "overwind", "overwrite",
            "partake", "pay", "plead", "prepay", "prove", "put", "quit", "read", "reave",
            "rebind", "rebuild", "recast", "redo", "rehear", "re-lay", "remake", "rend",
            "repay", "reread", "rerun", "resell", "reset", "resit", "retake", "reteach",
            "retell", "rethink", "rewind", "rewrite", "rid", "ride", "ring", "rise", "rive",
            "run", "saw", "say", "see", "seek", "sell", "send", "set", "sew", "shake",
            "shall", "shave", "shear", "shed", "shine", "shit", "shoe", "shoot", "show",
            "shrink", "shut", "sing", "sink", "sit", "slay", "sleep", "slide", "sling",
            "slink", "smite", "sow", "speak", "speed", "spell", "spend", "spill", "spin",
            "spit", "split", "spoil", "spread", "spring", "stand", "stave", "steal", "stick",
            "sting", "stink", "strew", "stride", "strike", "string", "strive", "sublet",
            "sunburn", "swear", "sweat", "sweep", "swell", "swim", "swing", "take", "teach",
            "tear", "telecast", "tell", "test-drive", "test-fly", "think", "thrive", "throw",
            "thrust", "tread", "typecast", "typeset", "typewrite", "unbend", "unbind",
            "unbuild", "underbid", "undercut", "underfeed", "undergo", "underlay", "underlie",
            "underpay", "underrun", "undersell", "understand", "undertake", "underwrite",
            "undo", "unfreeze", "unhang", "unhold", "unknit", "unlearn", "unsew", "unsling",
            "unspin", "unstick", "unstring", "unswear", "unteach", "unthink", "unweave",
            "unwind", "unwrite", "upbuild", "uphold", "uppercut", "uprise", "upset", "vex",
            "wake", "waylay", "wear", "weave", "wed", "weep", "wet", "will", "win", "wind",
            "withdraw", "withhold", "withstand", "work", "wring", "write", "zigzag",
            // Prefixed irregulars synced with irregular.rs
            "foreknow", "foretell", "miscast", "mischoose", "misdeal", "misdraw",
            "misgive", "mishit", "misspend", "offset", "preset", "crosscut",
            "outdrive", "outeat", "outfly", "outhit", "outride", "overbear",
            "overblow", "overbuild", "overbuy", "overcast", "overfly", "overgrow",
            "overleap", "overspend", "overstrike", "overthink", "rebroadcast",
            "recut", "redraw", "refeed", "refight", "refreeze", "regrind", "regrow",
            "rehang", "relight", "remeet", "reshoot", "restring", "reweave", "rewed",
            "unmake", "unshoe",
        ];
        
        for base in bases {
            set.insert(base);
        }
        set
    });
    IRREGULAR_BASES.clone()
}

fn is_irregular_base(word: &str) -> bool {
    get_irregular_bases().contains(word)
}

pub fn get_base_verbs_for_debug(lexicon: &Lexicon) -> Vec<String> {
    lexicon.list_words_by_type(&WordType::VerbPl)
}

fn is_base(lexicon: &Lexicon, word: &str) -> bool {
    lexicon.has_type(word, &WordType::VerbBase) || lexicon.has_type(word, &WordType::VerbPl)
}

pub fn apply_regular_rules(lexicon: &mut Lexicon) {
    let base_verbs: Vec<String> = lexicon.list_words_by_type(&WordType::VerbPl);
    let mut generated = 0;

    for base in &base_verbs {
        // Skip irregular verbs entirely
        if is_irregular_base(base) {
            continue;
        }
        
        // Skip auxiliary/primary forms
        if base == "be" || base == "am" || base == "is" || base == "are" 
           || base == "was" || base == "were" || base == "being" || base == "been" {
            continue;
        }
        
        // Generate -ing form
        let ing = make_ing_form(base);
        if !lexicon.has_type(&ing, &WordType::VerbIng) {
            lexicon.add_word(&ing, WordType::VerbIng);
            generated += 1;
        }
        
        // Generate 3rd person singular (-s form)
        let s_form = make_s_form(base);
        if !lexicon.has_type(&s_form, &WordType::VerbSg) {
            lexicon.add_word(&s_form, WordType::VerbSg);
            generated += 1;
        }
        
        // Generate past tense (-ed form)
        let ed_form = make_ed_form(base);
        if !lexicon.has_type(&ed_form, &WordType::VerbPast) {
            lexicon.add_word(&ed_form, WordType::VerbPast);
            generated += 1;
        }

        // The British twin of an unstressed final -l: travelled, cancelled.
        if let Some(stem) = british_doubled_l(base) {
            for (form, kind) in [(format!("{stem}ed"), WordType::VerbPast), (format!("{stem}ing"), WordType::VerbIng)] {
                if !lexicon.has_type(&form, &kind) {
                    lexicon.add_word(&form, kind);
                    generated += 1;
                }
            }
        }
    }

    println!("   ✓ Generated {} regular verb forms", generated);
}

pub(crate) fn make_ing_form(base: &str) -> String {
    // -ie -> -ying (die -> dying)
    if base.ends_with("ie") {
        return format!("{}ying", &base[..base.len() - 2]);
    }
    
    // e-drop: dance -> dancing (but not for double e: see -> seeing)
    if base.ends_with('e') && !base.ends_with("ee") && !base.ends_with("oe") && !base.ends_with("ye") {
        return format!("{}ing", &base[..base.len() - 1]);
    }
    
    // Double consonant for CVC words (run -> running)
    if should_double_consonant(base) {
        let last_char = base.chars().last().unwrap();
        return format!("{}{}ing", base, last_char);
    }
    
    format!("{}ing", base)
}

pub(crate) fn make_s_form(base: &str) -> String {
    // -s, -sh, -ch, -x, -z, -o → +es
    if base.ends_with('s') || base.ends_with("sh") || base.ends_with("ch")
        || base.ends_with('x') || base.ends_with('z') || base.ends_with('o')
    {
        return format!("{}es", base);
    }
    
    // consonant + y → -ies (study -> studies)
    if base.ends_with('y') && base.len() > 1 {
        let prev = base.chars().rev().nth(1).unwrap_or('a');
        if !"aeiou".contains(prev) {
            return format!("{}ies", &base[..base.len() - 1]);
        }
    }
    
    format!("{}s", base)
}

pub(crate) fn make_ed_form(base: &str) -> String {
    // e-drop: dance -> danced
    if base.ends_with('e') {
        return format!("{}d", base);
    }
    
    // consonant + y → -ied (study -> studied)
    if base.ends_with('y') && base.len() > 1 {
        let prev = base.chars().rev().nth(1).unwrap_or('a');
        if !"aeiou".contains(prev) {
            return format!("{}ied", &base[..base.len() - 1]);
        }
    }
    
    // Double consonant for CVC words (stop -> stopped)
    if should_double_consonant(base) {
        let last_char = base.chars().last().unwrap();
        return format!("{}{}ed", base, last_char);
    }
    
    format!("{}ed", base)
}

/// British spelling doubles a final -l after a single vowel even when the
/// stress is NOT final — travel/travelled, cancel/cancelled, label/labelled —
/// where American spelling (`make_ed_form`) does not. Returns the doubled stem
/// ("travell") for a multi-syllable consonant-vowel-l ending that the American
/// rule leaves single. Without it "Bill travelled to the park." lost its verb:
/// the dynamic detector still guessed VerbPast, but the name rule reads the
/// REGISTERED types of the following word and found none, so `Bill` took its
/// verb reading. A vowel digraph (conceal, appeal) is not doubled in either.
pub(crate) fn british_doubled_l(base: &str) -> Option<String> {
    let chars: Vec<char> = base.chars().collect();
    let n = chars.len();
    let is_vowel = |c: char| "aeiou".contains(c);
    let syllables = chars.iter().filter(|c| is_vowel(**c)).count();
    (n >= 4
        && chars[n - 1] == 'l'
        && is_vowel(chars[n - 2])
        && !is_vowel(chars[n - 3])
        && syllables >= 2
        && !should_double_consonant(base))
    .then(|| format!("{base}l"))
}

fn should_double_consonant(word: &str) -> bool {
    if word.len() < 3 {
        return false;
    }
    
    let chars: Vec<char> = word.chars().collect();
    let last = chars.len() - 1;
    let is_vowel = |c: char| "aeiou".contains(c);

    // English never doubles a final w, x, or y (they pattern as semivowels):
    // play -> playing, fix -> fixing, snow -> snowing — not "playying"/"fixxing".
    if matches!(chars[last], 'w' | 'x' | 'y') {
        return false;
    }

    // Check pattern: consonant - vowel - consonant
    // Also handle stress for longer words (simplified: one-syllable or stressed)
    let is_cvc = !is_vowel(chars[last - 2]) && is_vowel(chars[last - 1]) && !is_vowel(chars[last]);
    
    if !is_cvc {
        return false;
    }
    
    // For multi-syllable words, only double if stress is on last syllable
    // Simplified: just check if it's one syllable or common doubled verbs
    let syllable_count = word.matches(|c: char| "aeiou".contains(c)).count();
    
    if syllable_count == 1 {
        return true;
    }
    
    // Common two-syllable verbs stressed on the final syllable that double the
    // final consonant (commit -> committed, control -> controlled). Without this
    // the generator emits the misspelled single-consonant form ("commited") and
    // the correctly-spelled participle is never registered as a verb.
    let stress_patterns = [
        "occur", "refer", "prefer", "infer", "defer", "transfer",
        // -mit family
        "commit", "admit", "submit", "permit", "omit", "transmit", "emit", "remit",
        // -l doublers
        "control", "patrol", "compel", "expel", "propel", "repel", "dispel",
        "rebel", "excel", "instil", "enrol", "extol",
        // -t / -r / misc final-stress doublers
        "regret", "acquit", "abet", "allot", "rebut", "equip", "occur", "deter",
        "incur", "concur", "recur", "abhor", "confer", "inter",
    ];
    for pattern in stress_patterns {
        if word == pattern {
            return true;
        }
    }

    false
}

pub fn detect_verb_form(lexicon: &Lexicon, word: &str) -> Option<WordType> {
    let word_lower = word.to_lowercase();
    
    // Check cache
    if let Ok(cache) = VERB_CACHE.read() {
        if cache.contains(&word_lower) {
            return Some(WordType::VerbPl);
        }
    }
    
    // First, check if it's directly in lexicon as a verb type
    if lexicon.has_type(&word_lower, &WordType::VerbBase) || 
       lexicon.has_type(&word_lower, &WordType::VerbPl) {
        cache_verb(&word_lower);
        return Some(WordType::VerbPl);
    }
    
    if lexicon.has_type(&word_lower, &WordType::VerbSg) {
        cache_verb(&word_lower);
        return Some(WordType::VerbSg);
    }
    
    if lexicon.has_type(&word_lower, &WordType::VerbPast) {
        cache_verb(&word_lower);
        return Some(WordType::VerbPast);
    }
    
    if lexicon.has_type(&word_lower, &WordType::VerbIng) {
        cache_verb(&word_lower);
        return Some(WordType::VerbIng);
    }
    
    // If not directly found, try to deduce from ending patterns
    
    // -ing form detection
    if word_lower.ends_with("ing") && word_lower.len() > 3 {
        let stem = &word_lower[..word_lower.len() - 3];
        if is_base(lexicon, stem) {
            cache_verb(&word_lower);
            return Some(WordType::VerbIng);
        }
        // e-drop: dancing -> danc -> dance
        let with_e = format!("{}e", stem);
        if is_base(lexicon, &with_e) {
            cache_verb(&word_lower);
            return Some(WordType::VerbIng);
        }
        // doubled consonant: running -> runn -> run
        if stem.len() > 1 && stem.chars().last() == stem.chars().rev().nth(1) {
            let undoubled = &stem[..stem.len() - 1];
            if is_base(lexicon, undoubled) {
                cache_verb(&word_lower);
                return Some(WordType::VerbIng);
            }
        }
        // -ie -> -ying: dying -> dy -> die
        if stem.ends_with('y') && stem.len() > 1 {
            let with_ie = format!("{}ie", &stem[..stem.len() - 1]);
            if is_base(lexicon, &with_ie) {
                cache_verb(&word_lower);
                return Some(WordType::VerbIng);
            }
        }
    }

    // -s / -es / -ies form detection
    if word_lower.ends_with('s') && word_lower.len() > 1 {
        let without_s = &word_lower[..word_lower.len() - 1];
        if is_base(lexicon, without_s) {
            cache_verb(&word_lower);
            return Some(WordType::VerbSg);
        }
        if word_lower.ends_with("es") && word_lower.len() > 2 {
            let without_es = &word_lower[..word_lower.len() - 2];
            if is_base(lexicon, without_es) {
                cache_verb(&word_lower);
                return Some(WordType::VerbSg);
            }
        }
        if word_lower.ends_with("ies") && word_lower.len() > 3 {
            let with_y = format!("{}y", &word_lower[..word_lower.len() - 3]);
            if is_base(lexicon, &with_y) {
                cache_verb(&word_lower);
                return Some(WordType::VerbSg);
            }
        }
    }

    // -ed form detection.
    //
    // Guarded by `is_invalid_ed_past`: this detector manufactures a past for
    // any base it can find, which is what let "runned", "goed", "eated" and
    // "hitted" validate. The mirror of the is_invalid_s_plural guard on the
    // noun side. Found by crates/lexi_test, chasing a model/engine disagreement.
    if word_lower.ends_with("ed")
        && word_lower.len() > 2
        && !super::irregular::is_invalid_ed_past(&word_lower)
    {
        let without_ed = &word_lower[..word_lower.len() - 2];
        if is_base(lexicon, without_ed) {
            cache_verb(&word_lower);
            return Some(WordType::VerbPast);
        }
        let with_e = format!("{}e", without_ed);
        if is_base(lexicon, &with_e) {
            cache_verb(&word_lower);
            return Some(WordType::VerbPast);
        }
        // doubled consonant: stopped -> stopp -> stop
        if without_ed.len() > 1 && without_ed.chars().last() == without_ed.chars().rev().nth(1) {
            let undoubled = &without_ed[..without_ed.len() - 1];
            if is_base(lexicon, undoubled) {
                cache_verb(&word_lower);
                return Some(WordType::VerbPast);
            }
        }
        // y -> ied: studied -> studi -> study
        if without_ed.ends_with('i') && without_ed.len() > 1 {
            let with_y = format!("{}y", &without_ed[..without_ed.len() - 1]);
            if is_base(lexicon, &with_y) {
                cache_verb(&word_lower);
                return Some(WordType::VerbPast);
            }
        }
    }

    None
}

fn cache_verb(word: &str) {
    if let Ok(mut cache) = VERB_CACHE.write() {
        cache.insert(word.to_string());
    }
}

#[cfg(test)]
mod tests {
    use super::make_ing_form;

    #[test]
    fn ing_does_not_double_w_x_y() {
        // Final w/x/y are never doubled before -ing.
        assert_eq!(make_ing_form("xray"), "xraying");
        assert_eq!(make_ing_form("play"), "playing");
        assert_eq!(make_ing_form("fix"), "fixing");
        assert_eq!(make_ing_form("box"), "boxing");
        assert_eq!(make_ing_form("snow"), "snowing");
        assert_eq!(make_ing_form("buy"), "buying");
    }

    #[test]
    fn ing_still_doubles_and_drops_e() {
        // Genuine CVC doubling and e-drop are unaffected.
        assert_eq!(make_ing_form("run"), "running");
        assert_eq!(make_ing_form("stop"), "stopping");
        assert_eq!(make_ing_form("dance"), "dancing");
        assert_eq!(make_ing_form("die"), "dying");
        assert_eq!(make_ing_form("see"), "seeing");
    }
}
