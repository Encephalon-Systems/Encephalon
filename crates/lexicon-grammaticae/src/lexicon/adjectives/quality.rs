// lexicon/adjectives/quality.rs - Quality adjectives

use super::super::{Lexicon, WordType};

fn add(lexicon: &mut Lexicon, words: &[&str]) -> usize {
    for w in words {
        lexicon.add_word(w, WordType::Adjective);
    }
    words.len()
}

pub fn load(lexicon: &mut Lexicon) -> usize {
    let mut count = 0;
    
    count += add(lexicon, &[
        // Scrub fallout (2026-07-16): skilled used to tag only as the past form
        // of the verb skill; scrubbing that non-verb from the verb list left it
        // Unknown, breaking phrases like the skilled worker. Adjectives have no
        // auto-register, so it needs an explicit home here.
        "skilled",
        // Lexicon/thesaurus DRIFT (2026-07-16, found by `prose_scan adjcheck`):
        // these everyday adjectives had NO adjective reading in the lexicon —
        // most were Unknown outright, so they validated as nothing. All but rear
        // were already adjective headwords in the thesaurus; the word lists had
        // simply never carried them. Batch A = the ones that were fully Unknown,
        // so adding them cannot change any existing tagging.
        "crazy", "dear", "handy", "holy", "lively", "obvious", "rear",
        // Found by Eternity's port of the plan machinery (2026-12-22): the bulk
        // import filed both spellings as nouns only, so in my favourite hobby
        // the word tagged NounSg. The noun reading stays (it is my favourite).
        "favourite", "favorite",
        // Thesaurus-only adjectives: they have adj() entries but no lexicon
        // home, and adjectives (unlike nouns) do NOT auto-register from the
        // thesaurus — so bulk vocabulary classified them by suffix as nouns.
        // "and it will drive you insane" could not parse as a result.
        "insane", "sane",
        "strict", "stupid", "subtle", "worthy",
        // Batch B = the same drift, but for words that already had a noun/verb/
        // adverb reading (able/aware as NounSg is cracklib bulk-import noise).
        // The Adjective type is only ADDED, so the existing primary reading
        // still wins — the copula rule in resolve_with_context requires a
        // content-word primary and excludes VerbPast, which is what keeps
        // he is still here (Adverb), prior to the war (Adverb), absent any
        // proof (Preposition) and the passive he is known (VerbPast) intact.
        "able", "absent", "aware", "blind", "busy", "chief", "deaf", "direct",
        "fancy", "fat", "fellow", "firm", "fond", "formal", "grave", "gross",
        "harsh", "keen", "known", "lean", "live", "lone", "main", "mass",
        "mortal", "noble", "pleasant", "prior", "pure", "remote", "safe",
        "secure", "sheer", "slight", "slim", "sole", "sound", "spare", "stern",
        "still", "tame", "upset", "urgent", "wealthy",
        // Vocab-dump harvest (2026-06-24): real English adjectives from the
        // history_files corpus that tagged Unknown.
        "audacious", "belated", "beloved", "bourgeois", "cancerous", "complicit",
        "consistent", "disadvantaged", "exclusive", "famed", "homoerotic",
        "inherent", "inspirational", "investigative", "itinerant", "majestic",
        "mighty", "ordained", "posthumous", "precocious", "prophetic",
        "prosperous", "schizophrenic", "shameless", "spontaneous", "suspicious",
        "territorial", "transformative", "uncontrollable", "uncontrolled",
        "unforgettable", "unfortunate", "unjust", "unworthy", "humorless",
        "earthen", "reproductive", "grassroots",
        // Pattern-gap probe finds (mistagged as nouns without an adjective reading).
        "fatal", "human",
        // Participial adjectives whose -ed form tagged Unknown (no verb base, and
        // the word is adjectival, not a true past tense).
        "naked", "sacred", "bespectacled", "uniformed", "diseased", "unnamed",
        "unresolved", "undisclosed", "unidentified", "unexamined", "undetected",
        "unearned", "unverified",
        // More corpus adjectives (incl. British "coloured" spelling and the
        // "Gandhian"/"Presbyterian"/"Latina" descriptors).
        "textual", "gandhian", "presbyterian", "latina", "coloured",

        // Previously mis-filed as verbs; these are adjectives only.
        "preposterous", "profound", "profuse", "prone", "ugly",

        // Basic qualities
        "good", "bad", "great", "terrible", "excellent", "poor", "perfect",
        "wonderful", "awful", "nice", "mean", "kind", "cruel", "fair",
        "beautiful", "difficult", "dangerous", "easy", "hard",
        "superior", "inferior", "superb", "mediocre", "average", "decent", "premier",
        "splendid", "magnificent", "marvelous", "fantastic", "fabulous", "regal",
        "horrible", "dreadful", "appalling", "atrocious", "abysmal",
        
        // Quality level
        "high", "low", "superior", "inferior", "supreme", "ultimate",
        "prime", "premium", "standard", "basic", "advanced", "elementary",
        "intermediate", "beginner", "expert", "professional", "amateur",
        
        // Authenticity
        "real", "fake", "genuine", "authentic", "false", "true", "actual",
        "bogus", "counterfeit", "legitimate", "valid", "invalid",
        
        // Completeness
        "complete", "partial", "total", "whole", "entire", "full", "empty", "replete", "devoid",
        "overt", "covert",
        "half", "quarter", "minor", "major", "significant", "insignificant",
        
        // Excellence/Rarity
        "exceptional", "extraordinary", "phenomenal", "remarkable", "notable",
        "distinguished", "prestigious", "renowned", "celebrated", "acclaimed",
        "unprecedented", "unparalleled", "unmatched", "incomparable", "peerless",
        
        // Deficiency/Flaws
        "deficient", "flawed", "imperfect", "substandard", "unsatisfactory",
        "inferior", "second-rate", "mediocre", "middling", "unremarkable",
        
        // Appropriateness
        "appropriate", "inappropriate", "suitable", "unsuitable", "fitting",
        "proper", "improper", "correct", "incorrect", "right", "wrong",
        
        // Novelty/Uniqueness
        "unique", "distinctive", "distinct", "unusual", "uncommon",
        "rare", "scarce", "plentiful", "abundant", "commonplace",
    ]);
    
    count
}