// lexicon/adjectives/mod.rs - Adjective module

mod quality;
mod color;
mod size;
mod age;
mod shape;
mod origin;
mod material;
mod personality;
mod emotion;
mod condition;
mod quantity;
mod time;
mod sensory;
mod value;
mod relational;
mod literary;

use super::{Lexicon, WordType};

pub fn load_adjectives(lexicon: &mut Lexicon) {
    println!("   Loading adjectives...");
    
    let mut total = 0;
    
    total += quality::load(lexicon);
    total += color::load(lexicon);
    total += size::load(lexicon);
    total += age::load(lexicon);
    total += shape::load(lexicon);
    total += origin::load(lexicon);
    total += material::load(lexicon);
    total += personality::load(lexicon);
    total += emotion::load(lexicon);
    total += condition::load(lexicon);
    total += quantity::load(lexicon);
    total += time::load(lexicon);
    total += sensory::load(lexicon);
    total += value::load(lexicon);
    total += relational::load(lexicon);
    total += literary::load(lexicon);
    total += load_bulk(lexicon);
    let gaps = load_thesaurus_gap_adjectives(lexicon);

    println!("   ✓ Loaded {} adjectives (+{} from the thesaurus)", total, gaps);
}

/// The adjective twin of the noun gap-filler: every adjective the thesaurus
/// DEFINES gains an Adjective reading if no list registered one. Without it
/// "She was so cranky." read cranky as a noun — the dictionary called it an
/// adjective and the tagger had never heard so. Added as an EXTRA reading
/// (never the primary), so a word's existing readings still compete and
/// context decides; single lowercase tokens only.
///
/// Participles and adverbs are NOT filled (troubled, overwhelming,
/// overnight): the participle rules already read "a troubled man", and a
/// competing adjective reading on ~340 verb forms would change verb
/// analysis far beyond the gap this closes. What is filled is the noun-only
/// (cranky, pallid), the base-verb (cozy) and the wholly unknown (vulgar,
/// unpopular — which counted as UNKNOWN words and blocked validation).
fn load_thesaurus_gap_adjectives(lexicon: &mut Lexicon) -> usize {
    let mut added = 0;
    for word in crate::lexicon::thesaurus::adjective_headwords() {
        if !word.bytes().all(|b| b.is_ascii_lowercase()) || lexicon.has_type(word, &WordType::Adjective) {
            continue;
        }
        // Regular -ed/-ing forms and -ly adverbs are recognised DYNAMICALLY,
        // never registered, so an unregistered word must be asked of the
        // detector too: "learned" has no stored reading, and filling it made
        // "She learned the song." an adjective with no verb at all.
        let is_participle_or_adverb = |t: &WordType| matches!(t, WordType::VerbPast | WordType::VerbIng | WordType::Adverb);
        let participle_or_adverb = match lexicon.get_types(word) {
            Some(ts) => ts.iter().any(is_participle_or_adverb),
            None => is_participle_or_adverb(&lexicon.get_type_dynamic(word)),
        };
        if participle_or_adverb {
            continue;
        }
        if std::env::var_os("LEXI_ADJ_GAPS").is_some() {
            eprintln!("ADJ-GAP {word} {:?}", lexicon.get_types(word));
        }
        lexicon.add_word(word, WordType::Adjective);
        added += 1;
    }
    added
}

/// Dynamic -er/-est inflection detection: an unregistered word like "fastest"
/// or "greener" tags as Adjective when stripping the suffix — with
/// e-restoration ("largest" → "large"), consonant de-doubling ("biggest" →
/// "big"), or y-restoration ("happiest" → "happy") — yields a registered
/// adjective. Mirrors `detect_noun_form`/`detect_verb_form` for inflections
/// the sublexicons only list in base form.
pub fn detect_adjective_inflection(lexicon: &Lexicon, word: &str) -> Option<WordType> {
    let lower = word.to_lowercase();
    let base = lower
        .strip_suffix("est")
        .or_else(|| lower.strip_suffix("er"))?;
    if base.len() < 2 {
        return None;
    }

    let mut candidates = vec![base.to_string(), format!("{base}e")];
    let b = base.as_bytes();
    if base.len() >= 3 && b[base.len() - 1] == b[base.len() - 2] {
        candidates.push(base[..base.len() - 1].to_string());
    }
    if let Some(pre) = base.strip_suffix('i') {
        candidates.push(format!("{pre}y"));
    }

    candidates
        .iter()
        .any(|c| lexicon.has_type(c, &WordType::Adjective))
        .then_some(WordType::Adjective)
}

/// Register the adjective-classified bulk vocabulary (suffixes like -ous/-ive/
/// -able). See `crate::lexicon::bulk_vocab`.
fn load_bulk(lexicon: &mut Lexicon) -> usize {
    use crate::lexicon::bulk_vocab::{self, BulkPos};
    let mut n = 0;
    for &w in bulk_vocab::WORDS {
        if bulk_vocab::classify(w) == BulkPos::Adjective {
            lexicon.add_word(w, WordType::Adjective);
            n += 1;
        }
    }
    n
}