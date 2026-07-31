// patterns/advanced/multi_clause_extras.rs - second systematic multi-clause wave.
//
// Extends multi_clause.rs with a richer clause inventory: adjective-modified
// subject NPs ("the big dog"), bare-plural subjects ("dogs"), plural
// progressives ("the dogs were running"), and pronoun predicate adjectives
// ("he was cold"). The frame shapes crossed (the "clause PREP clause" shape was
// removed — see multi_clause.rs — because POS-only Preposition matching accepted
// any preposition between two clauses):
//   - two-clause coordination          clause CONJ clause
//   - coordination + final PP adjunct  clause CONJ clause PREP NP
//   - three-clause polysyndetic chains clause CONJ clause CONJ clause
//
// Same construction discipline as multi_clause.rs: every member clause is a
// number-neutral, verified-valid standalone clause (past tense / VerbBe frames
// only), so subject-verb agreement can never be spuriously violated, and the
// matcher still enforces agreement centrally. The known matcher rejections
// (leading subordination, asyndetic chains, present perfect) are not generated.
//
// Signatures already in the catalogue (multi_clause.rs and the hand-written
// coordination modules) are skipped via the same dedup, so every frame added
// here is genuinely new. COMPLETE SENTENCES.

use crate::lexicon::{Lexicon, WordType, PatternPurpose, Slot};
use std::collections::HashSet;
use super::super::r;

pub fn load(lexicon: &mut Lexicon) {
    use WordType::*;

    // The full clause pool: the six shapes multi_clause.rs chains over, plus
    // four new number-neutral shapes. Two-clause frames cross the whole pool
    // (old x new pairs are new signatures and survive the dedup); the
    // three-clause cube re-spans the union, with the old-only sub-cube deduped
    // away.
    let pool: Vec<Vec<Slot>> = vec![
        // -- shapes shared with multi_clause.rs (kept for the cross terms) --
        vec![r(Determiner), r(NounSg), r(VerbPast)],             // the dog slept
        vec![r(Determiner), r(NounPl), r(VerbPast)],             // the dogs slept
        vec![r(PronounSubj), r(VerbPast)],                       // he slept
        vec![r(Determiner), r(NounSg), r(VerbBe), r(VerbIng)],   // the dog was running
        vec![r(PronounSubj), r(VerbBe), r(VerbIng)],             // he was running
        vec![r(Determiner), r(NounSg), r(VerbBe), r(Adjective)], // the dog was cold
        // -- new members --
        vec![r(Determiner), r(Adjective), r(NounSg), r(VerbPast)], // the big dog slept
        vec![r(NounPl), r(VerbPast)],                              // dogs slept
        vec![r(Determiner), r(NounPl), r(VerbBe), r(VerbIng)],     // the dogs were running
        vec![r(PronounSubj), r(VerbBe), r(Adjective)],             // he was cold
    ];

    let mut seen: HashSet<Vec<WordType>> = lexicon
        .patterns
        .iter()
        .map(|p| p.slots.iter().map(|s| s.word_type.clone()).collect())
        .collect();

    let s = PatternPurpose::Sentence;
    let mut n = 0usize;
    let emit = |lexicon: &mut Lexicon, seen: &mut HashSet<Vec<WordType>>, slots: Vec<Slot>, n: &mut usize| {
        let sig: Vec<WordType> = slots.iter().map(|s| s.word_type.clone()).collect();
        if seen.insert(sig) {
            lexicon.add_pattern_with_purpose(&format!("mcx_{:04}", *n), slots, s.clone());
            *n += 1;
        }
    };

    // Two-clause frames over the full pool (old-old pairs dedup away).
    for ci in &pool {
        for cj in &pool {
            let mut coord = ci.clone();
            coord.push(r(Conjunction));
            coord.extend(cj.iter().cloned());
            emit(lexicon, &mut seen, coord, &mut n);

            // The "clause PREP clause" frame is deliberately omitted — see
            // multi_clause.rs: a POS-only `r(Preposition)` accepts any preposition
            // between two clauses ("…slept by the cat ran"), which is ungrammatical.
            // Real subordinators are handled by word in the validator.
        }
    }

    // Two-clause coordination with a sentence-final PP adjunct
    // ("he slept and she ran in the park") — the adjunct attaches to the
    // whole coordination, a shape neither catalogue had.
    let pp: Vec<Slot> = vec![r(Preposition), r(Determiner), r(NounSg)];
    for ci in &pool {
        for cj in &pool {
            let mut coord_pp = ci.clone();
            coord_pp.push(r(Conjunction));
            coord_pp.extend(cj.iter().cloned());
            coord_pp.extend(pp.iter().cloned());
            emit(lexicon, &mut seen, coord_pp, &mut n);
        }
    }

    // Three-clause polysyndetic chains over the full pool; the existing
    // 6x6x6 old-member cube from multi_clause.rs dedups away, leaving every
    // chain that touches at least one new member.
    for ci in &pool {
        for cj in &pool {
            for ck in &pool {
                let mut chain = ci.clone();
                chain.push(r(Conjunction));
                chain.extend(cj.iter().cloned());
                chain.push(r(Conjunction));
                chain.extend(ck.iter().cloned());
                emit(lexicon, &mut seen, chain, &mut n);
            }
        }
    }
}
