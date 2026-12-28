// src/utils/mod.rs - Utility functions for the grammar system

use colored::Colorize;
use std::io::Write;

mod log;
pub use log::ValidationLogger;

/// A dash used as PUNCTUATION rather than as part of a word.
///
/// English writes a parenthetical or an abrupt join with a dash — em, en, or a
/// spaced hyphen — and that dash is no more a word than the semicolon it stands
/// in for. Left in, it tokenizes as its own Unknown token and takes the whole
/// sentence with it: "The man left — the woman stayed." rejected while its
/// semicolon twin validated, because `;` was stripped and `—` was not.
///
/// A dash INSIDE a word is a different thing entirely and must survive:
/// "free-born", "self-sufficient", "nineteenth-century" are single tokens, and
/// the resolver reads a hyphenated compound as an attributive adjective. So the
/// test is whether anything alphanumeric is attached, not whether a dash is
/// present.
const DASHES: [char; 4] = ['—', '–', '-', '‒'];

pub(crate) fn is_bare_dash(word: &str) -> bool {
    !word.is_empty() && word.chars().all(|c| DASHES.contains(&c))
}

/// Split a sentence into words (handles punctuation).
///
/// A GLUED dash splits the token it joins: prose writes "the U.S. Army—the
/// first Black man" with no spaces, and treating that as one word leaves two
/// perfectly ordinary words unrecognisable.
pub fn split_words(sentence: &str) -> Vec<String> {
    sentence
        .split_whitespace()
        // A dash between two characters joins two tokens that were never one
        // word. Split there first, then punctuation-strip the pieces.
        .flat_map(|word| {
            if is_bare_dash(word) || !word.chars().any(|c| DASHES.contains(&c)) {
                return vec![word.to_string()];
            }
            // Only EM/EN dashes split a glued token. A plain hyphen inside a
            // word is a compound ("free-born") and must stay whole.
            if word.contains('—') || word.contains('–') || word.contains('‒') {
                word.split(['—', '–', '‒'])
                    .filter(|p| !p.is_empty())
                    .map(|p| p.to_string())
                    .collect()
            } else {
                vec![word.to_string()]
            }
        })
        .map(|word| {
            // Keep the possessive clitic "'s" as an intact token; for everything
            // else strip surrounding punctuation (including stray apostrophes).
            if word == "'s" {
                return word;
            }
            word.trim_matches(&[',', '.', '!', '?', ';', ':', '"', '\'', '(', ')'][..])
                .to_string()
        })
        .filter(|w| !w.is_empty() && !is_bare_dash(w))
        .collect()
}

/// Titles and suffixes whose full stop is an ABBREVIATION mark, never a
/// sentence terminator. After one of these the next word is capitalised by
/// convention ("Dr. King", "Martin Luther King Jr. died"), so the capital
/// carries no boundary information and a splitter that trusts it is wrong every
/// time.
const ABBREVIATIONS: &[&str] = &[
    "mr", "mrs", "ms", "dr", "prof", "rev", "hon", "st", "sr", "jr",
    "lt", "col", "gen", "sgt", "capt", "maj", "cmdr", "adm", "gov", "sen", "rep",
    "vs", "etc", "eg", "ie", "cf", "al",
    "ave", "blvd", "rd", "mt", "ft", "approx", "est", "inc", "ltd", "co",
];

/// Abbreviations that stand before a NUMBER and are ordinary words
/// otherwise: "No." is also the answer "No.".
pub(crate) const NUMBERED_ABBREVIATIONS: &[&str] = &["no", "vol", "pp", "fig"];

/// Is the full stop at `i` an abbreviation mark rather than a terminator?
///
/// Three shapes, all of them cases where a following capital letter is normal
/// and so cannot be used as evidence of a boundary:
///   * a known title or suffix — "Dr.", "Jr.", "vs.";
///   * a single-letter initial — "Franklin D. Roosevelt";
///   * an acronym with INTERNAL periods — "U.S.", "Ph.D.". Tested by looking
///     for a period followed by a letter inside the token, which is what
///     distinguishes "U.S." from an ellipsis ("waited..."), whose periods are
///     all trailing.
/// `i` is the index of the full stop; the token tested is the run of non-space
/// characters ending just before it.
///
/// Public because the markdown reader needs exactly this judgement and used to
/// carry its own copy. Two implementations of one rule is how they drift — the
/// lists had already diverged by twenty entries when they were merged here.
pub fn is_abbreviation(chars: &[char], i: usize) -> bool {
    // The run of non-space characters ending at this period.
    let mut start = i;
    while start > 0 && !chars[start - 1].is_whitespace() {
        start -= 1;
    }
    let token: String = chars[start..i].iter().collect();
    if token.is_empty() {
        return false;
    }
    let raw = token.trim_end_matches('.');
    if ABBREVIATIONS.contains(&raw.to_lowercase().as_str()) {
        return true;
    }
    // "No. 5", "Fig. 3", "Vol. 2", "pp. 12": abbreviations only before a
    // number. "No. A boy is a mammal." is two sentences.
    if NUMBERED_ABBREVIATIONS.contains(&raw.to_lowercase().as_str()) {
        let next = chars[i + 1..].iter().find(|c| !c.is_whitespace());
        return next.is_some_and(|c| c.is_ascii_digit());
    }
    // A single-letter initial: "Franklin D. Roosevelt", "Edward G. Robinson".
    // The letter must be UPPERCASE — a lone lowercase letter before a full stop
    // is a list marker or a typo, not an initial, and treating it as one would
    // silently glue two sentences together.
    if raw.chars().count() == 1 && raw.chars().next().is_some_and(|c| c.is_uppercase()) {
        return true;
    }
    // An acronym: a period with a letter directly after it, inside the token.
    // This is what separates "U.S." from an ellipsis ("waited..."), whose
    // periods are all trailing.
    let t: Vec<char> = token.chars().collect();
    t.windows(2).any(|w| w[0] == '.' && w[1].is_alphabetic())
}

/// Split a block of text into individual sentences on terminal punctuation
/// (`.`, `?`, `!`), keeping the terminator attached to its sentence so that
/// downstream question/exclamation detection still works. A `.` flanked by
/// digits ("2.5") is treated as a decimal point, not a sentence boundary, and a
/// run of terminators ("?!", "...") closes a single sentence. Returns the
/// trimmed, non-empty sentences; input with no terminator yields one element
/// (the whole trimmed input).
///
/// An ABBREVIATION's full stop does not close a sentence — see
/// [`is_abbreviation`]. Without that, "Martin Luther King Jr. died in 1968."
/// split into a name and "died in 1968.", and the second half is not a
/// sentence: splitting turned a valid input into a rejected one. That matters
/// most to a caller that splits BEFORE judging, which is what `lexi_test` now
/// does with every turn.
///
/// Known limitation, deliberate: a sentence genuinely ending in an acronym
/// ("I live in the U.S. It is big.") is not split, because nothing local
/// distinguishes it from "the U.S. government". The trade is chosen on
/// frequency — abbreviations mid-sentence are common, sentences ending in one
/// are rare — and `abbreviations_do_not_end_a_sentence` pins both directions.
pub fn split_sentences(text: &str) -> Vec<String> {
    let chars: Vec<char> = text.chars().collect();
    let mut sentences = Vec::new();
    let mut current = String::new();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        current.push(c);
        if matches!(c, '.' | '?' | '!') {
            // A '.' between two digits is a decimal point, not a terminator.
            let is_decimal = c == '.'
                && i > 0
                && chars[i - 1].is_ascii_digit()
                && i + 1 < chars.len()
                && chars[i + 1].is_ascii_digit();
            // An abbreviation mark closes nothing — but only mid-text. At the
            // very end of the input the period IS the sentence's terminator
            // however the token is spelled, or "She works for the U.S." would
            // never close at all.
            let is_abbrev = c == '.'
                && i + 1 < chars.len()
                && is_abbreviation(&chars, i);
            if !is_decimal && !is_abbrev {
                // Absorb any run of further terminators ("?!", "...").
                while i + 1 < chars.len() && matches!(chars[i + 1], '.' | '?' | '!') {
                    i += 1;
                    current.push(chars[i]);
                }
                // Close the sentence only at end-of-input or before whitespace,
                // so an abbreviation glued to the next token isn't split.
                if i + 1 >= chars.len() || chars[i + 1].is_whitespace() {
                    let trimmed = current.trim();
                    if !trimmed.is_empty() {
                        sentences.push(trimmed.to_string());
                    }
                    current.clear();
                }
            }
        }
        i += 1;
    }
    let trimmed = current.trim();
    if !trimmed.is_empty() {
        sentences.push(trimmed.to_string());
    }
    sentences
}

/// Expand contracted forms into their full multi-token equivalents so that the
/// authored patterns (which are written for the expanded forms, e.g.
/// `Pro.subj + VerbBe + Adj` for "I'm ready", or `VerbBe + Adverb + Pro` for
/// "isn't he") actually match. Without this step every contraction tokenises as
/// a single Unknown atom and the whole contraction / negative-question pattern
/// family is dead.
///
/// Only an explicit whitelist is expanded. Possessive/ambiguous `'s` on common
/// nouns ("the dog's bone") is deliberately left untouched — we expand `'s` only
/// on the closed set of pronoun/expletive hosts where it can only be is/has.
/// Genuinely ambiguous hosts ('d = would/had, 's = is/has) are expanded to one
/// reading; both readings share the same coarse POS shape, so grammaticality is
/// unaffected.
pub fn expand_contractions(words: Vec<String>) -> Vec<String> {
    let mut out: Vec<String> = Vec::with_capacity(words.len() + 2);
    for w in words {
        match expand_one(&w) {
            Some(parts) => out.extend(parts.into_iter().map(String::from)),
            None => out.push(w),
        }
    }
    out
}

/// Returns the expansion of a single contracted token, or `None` if it is not a
/// recognised contraction (and should pass through unchanged).
pub(crate) fn expand_one(w: &str) -> Option<Vec<&'static str>> {
    let parts: Vec<&'static str> = match w {
        // --- n't (negation) -------------------------------------------------
        "isn't"      => vec!["is", "not"],
        "aren't"     => vec!["are", "not"],
        "wasn't"     => vec!["was", "not"],
        "weren't"    => vec!["were", "not"],
        "don't"      => vec!["do", "not"],
        "doesn't"    => vec!["does", "not"],
        "didn't"     => vec!["did", "not"],
        "haven't"    => vec!["have", "not"],
        "hasn't"     => vec!["has", "not"],
        "hadn't"     => vec!["had", "not"],
        "won't"      => vec!["will", "not"],
        "wouldn't"   => vec!["would", "not"],
        "can't"      => vec!["can", "not"],
        "cannot"     => vec!["can", "not"],
        "couldn't"   => vec!["could", "not"],
        "shouldn't"  => vec!["should", "not"],
        "mustn't"    => vec!["must", "not"],
        "mightn't"   => vec!["might", "not"],
        "needn't"    => vec!["need", "not"],
        "shan't"     => vec!["shall", "not"],
        "daren't"    => vec!["dare", "not"],
        "ain't"      => vec!["is", "not"],
        // Informal reductions. Not contractions in the apostrophe sense, but
        // the same job: without these "Don't you wanna see?" tags `wanna` as a
        // NOUN and the clause loses its verb. `ain't` above already sets the
        // policy that nonstandard-but-real forms are expanded rather than
        // refused; these follow it.
        "wanna"      => vec!["want", "to"],
        "gonna"      => vec!["going", "to"],
        "gotta"      => vec!["got", "to"],
        // --- 'm / 're / 've / 'll / 'd / 's ---------------------------------
        "i'm"        => vec!["i", "am"],
        "you're"     => vec!["you", "are"],
        "we're"      => vec!["we", "are"],
        "they're"    => vec!["they", "are"],
        "who're"     => vec!["who", "are"],
        "i've"       => vec!["i", "have"],
        "you've"     => vec!["you", "have"],
        "we've"      => vec!["we", "have"],
        "they've"    => vec!["they", "have"],
        "would've"   => vec!["would", "have"],
        "could've"   => vec!["could", "have"],
        "should've"  => vec!["should", "have"],
        "might've"   => vec!["might", "have"],
        "must've"    => vec!["must", "have"],
        "i'll"       => vec!["i", "will"],
        "you'll"     => vec!["you", "will"],
        "he'll"      => vec!["he", "will"],
        "she'll"     => vec!["she", "will"],
        "it'll"      => vec!["it", "will"],
        "we'll"      => vec!["we", "will"],
        "they'll"    => vec!["they", "will"],
        "that'll"    => vec!["that", "will"],
        "who'll"     => vec!["who", "will"],
        "i'd"        => vec!["i", "would"],
        "you'd"      => vec!["you", "would"],
        "he'd"       => vec!["he", "would"],
        "she'd"      => vec!["she", "would"],
        "it'd"       => vec!["it", "would"],
        "we'd"       => vec!["we", "would"],
        "they'd"     => vec!["they", "would"],
        // 's hosts limited to pronouns/expletives (never possessive nouns)
        "he's"       => vec!["he", "is"],
        "she's"      => vec!["she", "is"],
        "it's"       => vec!["it", "is"],
        "that's"     => vec!["that", "is"],
        "who's"      => vec!["who", "is"],
        "what's"     => vec!["what", "is"],
        "there's"    => vec!["there", "is"],
        "here's"     => vec!["here", "is"],
        "let's"      => vec!["let", "us"],
        _ => return None,
    };
    Some(parts)
}

/// Convert a string to lowercase for consistent processing
pub fn downcase_atom(s: &str) -> String {
    s.to_lowercase()
}

/// Capitalize the first letter of a string
pub fn capitalize(s: &str) -> String {
    let mut chars = s.chars();
    match chars.next() {
        None => s.to_string(),
        Some(first) => {
            let mut result = first.to_uppercase().to_string();
            result.extend(chars);
            result
        }
    }
}

/// Fix article usage (a/an) based on the following word's sound
/// Converts "a apple" → "an apple" and "an cat" → "a cat"
pub fn fix_articles(sentence: &str) -> String {
    let words: Vec<&str> = sentence.split_whitespace().collect();
    let mut result = Vec::new();
    let mut i = 0;
    
    while i < words.len() {
        let word = words[i];
        
        // Check for "a" followed by a vowel sound
        if word.to_lowercase() == "a" && i + 1 < words.len() {
            let next_word = words[i + 1];
            if starts_with_vowel_sound(next_word) {
                result.push("an".to_string());
                i += 1;
                continue;
            }
        }
        
        // Check for "an" followed by a consonant sound
        if word.to_lowercase() == "an" && i + 1 < words.len() {
            let next_word = words[i + 1];
            if !starts_with_vowel_sound(next_word) {
                result.push("a".to_string());
                i += 1;
                continue;
            }
        }
        
        result.push(word.to_string());
        i += 1;
    }
    
    result.join(" ")
}

/// Words whose first LETTER is a vowel but whose first SOUND is not: the "yoo"
/// words (a university, a uniform) and the "w" words (a one-way street).
///
/// Matched as prefixes so inflections come along, which means each entry has to
/// be cut short of any word that diverges. `unif`/`unio`/`unic` rather than a
/// blanket `uni`, because un- + i- words (unimportant, uninterested) are plain
/// /ʌn/ and take "an". Bare `eu` is safe: every English eu- word is /juː/.
const CONSONANT_SOUND_PREFIXES: &[&str] = &[
    "eu", "ubiquit", "ukulele", "unan", "unic", "unif", "unil", "unio", "uniqu",
    "unis", "unit", "univers", "uranium", "urea", "ureth", "urin", "usab",
    "usag", "use", "usual", "usur", "utensil", "uter", "utili", "utopia",
];

/// Words whose first LETTER is a consonant but whose first SOUND is a vowel:
/// silent h. `honor` covers honorable/honorary, `hour` covers hourly.
/// The herb- words are NOT here: see [`article_is_dialectal`].
const VOWEL_SOUND_PREFIXES: &[&str] =
    &["hour", "honor", "honour", "honest", "heir"];

/// Words whose h is silent in one dialect and sounded in another: American
/// "an herb", British "a herb". The family's derived words are mostly sounded
/// everywhere (a herbivore, a herbicide), so a writer chooses "an" only for
/// the bare word and its adjective. The validator accepts either article
/// before any of them ("an herbivore" is in print too); see
/// [`article_is_dialectal`]. As a prefix "herb" used to make "The koala is a
/// herbivore." a reject.
const DIALECTAL_H_PREFIXES: &[&str] = &["herb"];
const DIALECTAL_H_SILENT: &[&str] = &["herb", "herbs", "herbal", "herbalist", "herbalists"];

/// Is the a/an choice before `word` a matter of dialect, so that neither
/// article is an error? The writer side still picks one
/// ([`starts_with_vowel_sound`]); only a judge should consult this.
pub fn article_is_dialectal(word: &str) -> bool {
    let lower = word.to_lowercase();
    DIALECTAL_H_PREFIXES.iter().any(|p| lower.starts_with(p))
}

/// Does `word` begin with a vowel SOUND? This is the a/an rule.
///
/// The exceptions are consulted BEFORE the vowel-letter test, and that ordering
/// is the whole point. Every entry in `CONSONANT_SOUND_PREFIXES` starts with a
/// vowel letter, so a leading `matches!(first, 'a'|'e'|'i'|'o'|'u')` returns
/// early and makes the list unreachable — which is exactly the bug this
/// function was consolidated to fix. Three copies of it had drifted apart and
/// all three had that dead branch, so the engine demanded "an university" and
/// rejected "A university opened." See `examples/probe_vowel_sound.rs`.
pub fn starts_with_vowel_sound(word: &str) -> bool {
    let lower = word.to_lowercase();

    // "one"/"once" sound like wun-/wuns-, but only as themselves: a prefix test
    // would also swallow onerous (/ˈɒn-/), which takes "an".
    let stem = lower.trim_end_matches(|c: char| !c.is_ascii_alphabetic());
    if matches!(stem, "one" | "ones" | "once" | "oneself") || stem.starts_with("one-") {
        return false;
    }

    if CONSONANT_SOUND_PREFIXES.iter().any(|p| lower.starts_with(p)) {
        return false;
    }
    if VOWEL_SOUND_PREFIXES.iter().any(|p| lower.starts_with(p)) {
        return true;
    }
    if DIALECTAL_H_SILENT.contains(&stem) {
        return true;
    }

    matches!(
        lower.chars().next().unwrap_or(' '),
        'a' | 'e' | 'i' | 'o' | 'u'
    )
}

/// Levenshtein distance for spelling suggestions
pub fn levenshtein_distance(a: &str, b: &str) -> usize {
    // Only the previous row and its old diagonal are needed.
    let mut row: Vec<usize> = (0..=b.chars().count()).collect();
    for (i, left) in a.chars().enumerate() {
        let mut diagonal = row[0];
        row[0] = i + 1;
        for (j, right) in b.chars().enumerate() {
            let above = row[j + 1];
            let substitution = diagonal + usize::from(left != right);
            row[j + 1] = substitution.min(1 + above.min(row[j]));
            diagonal = above;
        }
    }
    row[row.len() - 1]
}

// ============================================================================
// CONSOLE MODE
// ============================================================================

/// Simple console for interactive mode
pub struct Console {
    running: bool,
}

impl Console {
    pub fn new() -> Self {
        Self { running: false }
    }
    
    pub fn start(&mut self) {
        self.running = true;
        println!("🎮 Entering console mode. Type 'exit' to return.");
        
        while self.running {
            print!("{} ", "console>".purple().bold());
            let _ = std::io::stdout().flush();
            
            let mut input = String::new();
            std::io::stdin().read_line(&mut input).unwrap();
            let input = input.trim();
            
            if input == "exit" || input == ":exit" {
                self.running = false;
            } else if !input.is_empty() {
                println!("  Console received: {}", input);
            }
        }
    }
}
#[cfg(test)]
mod sentence_split_tests {
    use super::split_sentences;

    #[test]
    fn splits_on_each_terminator() {
        assert_eq!(
            split_sentences("The cat sleeps. The dogs run! Where is the station?"),
            vec![
                "The cat sleeps.",
                "The dogs run!",
                "Where is the station?",
            ]
        );
    }

    #[test]
    fn single_sentence_passes_through() {
        assert_eq!(split_sentences("The cat sleeps."), vec!["The cat sleeps."]);
        // No terminator at all still yields the whole trimmed input.
        assert_eq!(split_sentences("  hello world  "), vec!["hello world"]);
    }

    #[test]
    fn decimal_point_is_not_a_boundary() {
        assert_eq!(split_sentences("3.5 + 1.5 = 5"), vec!["3.5 + 1.5 = 5"]);
    }

    #[test]
    fn terminator_run_closes_one_sentence() {
        assert_eq!(
            split_sentences("Really?! Yes... Sure."),
            vec!["Really?!", "Yes...", "Sure."]
        );
    }

    #[test]
    fn period_not_followed_by_whitespace_does_not_split() {
        // Periods glued to the surrounding letters (an abbreviation) are not
        // sentence boundaries.
        assert_eq!(split_sentences("U.S.A is big"), vec!["U.S.A is big"]);
    }

    /// An abbreviation's full stop is not a terminator.
    ///
    /// This matters to any caller that splits BEFORE judging: without it,
    /// "Martin Luther King Jr. died in 1968." — a sentence the validator
    /// accepts whole — split into a name and "died in 1968.", which is not a
    /// sentence at all, so splitting manufactured a reject.
    #[test]
    fn abbreviations_do_not_end_a_sentence() {
        for s in [
            "Martin Luther King Jr. died in 1968.",
            "Dr. King spoke there.",
            "She works for the U.S. government.",
            "Franklin D. Roosevelt was president.",
            "The cat vs. the dog is an old story.",
            "He bought milk, bread, etc. yesterday.",
        ] {
            assert_eq!(split_sentences(s), vec![s], "{s:?} was split");
        }

        // "No." abbreviates "number" only before a number; otherwise it is
        // the answer, and ends its sentence.
        assert_eq!(split_sentences("Read No. 5 and Fig. 3 first."), vec!["Read No. 5 and Fig. 3 first."]);
        assert_eq!(split_sentences("No. A boy is a mammal."), vec!["No.", "A boy is a mammal."]);

        // An ellipsis is NOT an abbreviation: its periods are all trailing,
        // with no letter after one, which is exactly the test that separates
        // "waited..." from "U.S.".
        assert_eq!(
            split_sentences("I waited... then I left."),
            vec!["I waited...", "then I left."]
        );

        // At the END of the input the period terminates whatever the token is,
        // or a sentence closing on an abbreviation would never close at all.
        assert_eq!(split_sentences("She works for the U.S."), vec!["She works for the U.S."]);
        assert_eq!(
            split_sentences("I met Dr. King. He spoke."),
            vec!["I met Dr. King.", "He spoke."]
        );

        // And genuine boundaries still split.
        assert_eq!(
            split_sentences("I am interested. Where does my name originate?"),
            vec!["I am interested.", "Where does my name originate?"]
        );
    }

    /// A dash is PUNCTUATION, not a word — and a dash inside a word is not
    /// punctuation. Both directions matter: leaving a bare dash in tokenizes it
    /// as its own Unknown token and takes the whole sentence down, while
    /// stripping a hyphen out of "free-born" destroys a compound the resolver
    /// reads as an adjective.
    #[test]
    fn dashes_are_punctuation_but_hyphens_inside_words_are_not() {
        use super::split_words;
        // Bare dashes vanish, whatever their flavour, so a dash-joined compound
        // reads exactly like its semicolon twin.
        for joined in [
            "The man left — the woman stayed.",
            "The man left – the woman stayed.",
            "The man left - the woman stayed.",
        ] {
            assert_eq!(
                split_words(joined),
                vec!["The", "man", "left", "the", "woman", "stayed"],
                "{joined:?}"
            );
        }

        // A hyphen INSIDE a word is part of it.
        assert_eq!(split_words("a free-born man"), vec!["a", "free-born", "man"]);
        assert_eq!(
            split_words("the nineteenth-century writer"),
            vec!["the", "nineteenth-century", "writer"]
        );

        // A GLUED em-dash joins two tokens that were never one word. Real prose
        // from the corpus: "the U.S. Army—the first Black man".
        assert_eq!(split_words("Army—the first"), vec!["Army", "the", "first"]);
        assert_eq!(split_words("terror–a warning"), vec!["terror", "a", "warning"]);
    }

    #[test]
    fn empty_input_yields_nothing() {
        assert!(split_sentences("   ").is_empty());
    }
}

#[cfg(test)]
mod vowel_sound_tests {
    use super::starts_with_vowel_sound;

    /// The exception lists must be REACHABLE. Every word here starts with a
    /// vowel letter, so each of these assertions failed while the lists sat
    /// below an early return on the first character.
    #[test]
    fn vowel_letter_with_consonant_sound_takes_a() {
        for w in [
            "university", "universities", "uniform", "union", "unicorn", "unit",
            "universe", "unique", "utility", "uterus", "utopia", "ukulele",
            "usual", "useful", "user", "uranium", "europe", "european", "euro",
            "euphemism", "eulogy", "one", "once", "one-way",
        ] {
            assert!(!starts_with_vowel_sound(w), "{w} should take 'a'");
        }
    }

    /// The control side: same initial letters, genuine vowel sounds. These
    /// passed before too — they are here so a future "fix" that simply deletes
    /// the exception lists cannot go unnoticed.
    #[test]
    fn vowel_letter_with_vowel_sound_takes_an() {
        for w in [
            "umbrella", "understanding", "uncle", "urge", "urn", "onion",
            "onerous", "evening", "orange", "apple", "hour", "honest",
            "honorable", "hourly", "heir",
        ] {
            assert!(starts_with_vowel_sound(w), "{w} should take 'an'");
        }
    }

    /// un- + i- words are /ʌn/, not /juː/ — the reason the u- entries are cut
    /// short of a blanket "uni" prefix.
    #[test]
    fn un_prefixed_words_are_not_yoo_words() {
        for w in ["unimportant", "uninterested", "uninformed", "unintended"] {
            assert!(starts_with_vowel_sound(w), "{w} should take 'an'");
        }
    }

    /// herb- is dialectal: the writer says "an herb" but "a herbivore",
    /// and the judge accepts either article before any of the family.
    #[test]
    fn herb_words_are_dialectal() {
        for w in ["herb", "herbs", "herbal"] {
            assert!(starts_with_vowel_sound(w), "{w} should take 'an'");
        }
        for w in ["herbivore", "herbivores", "herbicide", "herbaceous"] {
            assert!(!starts_with_vowel_sound(w), "{w} should take 'a'");
        }
        for w in ["herb", "herbal", "herbivore", "Herbicide"] {
            assert!(super::article_is_dialectal(w), "{w}");
        }
        for w in ["hour", "house", "heir", "honest", "her"] {
            assert!(!super::article_is_dialectal(w), "{w}");
        }
    }

    #[test]
    fn plain_consonants_take_a() {
        for w in ["cat", "house", "dog", "history"] {
            assert!(!starts_with_vowel_sound(w), "{w} should take 'a'");
        }
    }
}
