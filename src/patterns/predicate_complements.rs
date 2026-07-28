// patterns/predicate_complements.rs - Predicate-complement gaps found by
// examples/probe_wave_composite.rs.
//
// The simple adjunct shapes (trailing/leading participials, appositives,
// serial coordination, fronted PPs, comma relatives) all ALREADY validate —
// probe_wave_adjuncts.rs cleared 14 of 15. The rejection mass that
// `prose_scan buckets` attributes to "coordination" and "one-comma" is really
// in COMPOSITE predicate complements: a copula whose complement stacks two
// licensed pieces at once.
//
// Three families survived a controlled probe (each candidate paired with a
// control that removes exactly one piece and still validates):
//
//   A  coordinated predicate ADJECTIVES that each carry their own PP.
//      The predicate-NOUN twin already validated ("a teacher in the city and a
//      farmer in the country"), which is what pins this down as a real gap
//      rather than a coordination limit.
//   B  copula + past participle + to-infinitive ("is expected to be a
//      teacher"). The bare-infinitive twin ("was forced to leave the city")
//      already validated; only the `to be` + predicate-complement tail was
//      missing.
//   C  partitive quantifier subject + a plural verb group ("some of you have
//      come here"). The copular twin ("some of you are here") already
//      validated, so only the VerbPl route was missing.
//
// As in gap_closers2.rs every signature quotes the resolver's ACTUAL output.
// Two tags are counter-intuitive and are the whole reason these never fired:
// infinitival `to` resolves Preposition (not a particle), and the perfect
// participle `come` resolves VerbPl (not VerbPast).

use crate::lexicon::{Lexicon, PatternPurpose, WordType};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    use WordType::*;
    let s = PatternPurpose::Sentence;

    // ── A. Coordinated predicate adjectives, each with its own PP ───────────
    // "The room was cold in winter and warm in summer."
    //   → [Determiner, NounSg, VerbBe, Adjective, Preposition, NounSg,
    //      Conjunction, Adjective, Preposition, NounSg]
    lexicon.add_pattern_with_purpose("predadj_coord_pp_det_nsg", vec![
        r(Determiner), r(NounSg), r(VerbBe), r(Adjective), r(Preposition), r(NounSg),
        r(Conjunction), r(Adjective), r(Preposition), r(NounSg)
    ], s.clone());
    // "The rooms were cold in winter and warm in summer."
    lexicon.add_pattern_with_purpose("predadj_coord_pp_det_npl", vec![
        r(Determiner), r(NounPl), r(VerbBe), r(Adjective), r(Preposition), r(NounSg),
        r(Conjunction), r(Adjective), r(Preposition), r(NounSg)
    ], s.clone());
    // "It was cold in winter and warm in summer."
    lexicon.add_pattern_with_purpose("predadj_coord_pp_pron", vec![
        r(PronounSubj), r(VerbBe), r(Adjective), r(Preposition), r(NounSg),
        r(Conjunction), r(Adjective), r(Preposition), r(NounSg)
    ], s.clone());
    // "The room was cold in the winter and warm in the summer." — determined
    // PP objects.
    lexicon.add_pattern_with_purpose("predadj_coord_ppdet_det_nsg", vec![
        r(Determiner), r(NounSg), r(VerbBe), r(Adjective), r(Preposition),
        r(Determiner), r(NounSg), r(Conjunction), r(Adjective), r(Preposition),
        r(Determiner), r(NounSg)
    ], s.clone());
    // "It was cold in the winter and warm in the summer."
    lexicon.add_pattern_with_purpose("predadj_coord_ppdet_pron", vec![
        r(PronounSubj), r(VerbBe), r(Adjective), r(Preposition), r(Determiner),
        r(NounSg), r(Conjunction), r(Adjective), r(Preposition), r(Determiner),
        r(NounSg)
    ], s.clone());
    // "The house was cold in winter and warm in the summer." — mixed, since a
    // writer rarely keeps the two conjuncts parallel.
    lexicon.add_pattern_with_purpose("predadj_coord_pp_mixed_det_nsg", vec![
        r(Determiner), r(NounSg), r(VerbBe), r(Adjective), r(Preposition), r(NounSg),
        r(Conjunction), r(Adjective), r(Preposition), r(Determiner), r(NounSg)
    ], s.clone());

    // ── B. Copula + past participle + to-infinitive complement ─────────────
    // "We are determined to be teachers."
    //   → [PronounSubj, VerbBe, VerbPast, Preposition, VerbBe, NounPl]
    // NOTE infinitival "to" comes back Preposition, so the frame reads
    // VerbBe-VerbPast-Preposition-VerbBe — authoring it against an imagined
    // infinitive marker is why it never matched.
    lexicon.add_pattern_with_purpose("becop_part_tobe_npl_pron", vec![
        r(PronounSubj), r(VerbBe), r(VerbPast), r(Preposition), r(VerbBe), r(NounPl)
    ], s.clone());
    // "She is expected to be a teacher."
    lexicon.add_pattern_with_purpose("becop_part_tobe_detnsg_pron", vec![
        r(PronounSubj), r(VerbBe), r(VerbPast), r(Preposition), r(VerbBe),
        r(Determiner), r(NounSg)
    ], s.clone());
    // "The man is said to be a teacher."
    lexicon.add_pattern_with_purpose("becop_part_tobe_detnsg_np", vec![
        r(Determiner), r(NounSg), r(VerbBe), r(VerbPast), r(Preposition), r(VerbBe),
        r(Determiner), r(NounSg)
    ], s.clone());
    // "The men are said to be teachers."
    lexicon.add_pattern_with_purpose("becop_part_tobe_npl_np", vec![
        r(Determiner), r(NounPl), r(VerbBe), r(VerbPast), r(Preposition), r(VerbBe),
        r(NounPl)
    ], s.clone());
    // "She is expected to be a teacher in the city." — the complement NP takes
    // the usual PP postmodifier.
    lexicon.add_pattern_with_purpose("becop_part_tobe_detnsg_pp_pron", vec![
        r(PronounSubj), r(VerbBe), r(VerbPast), r(Preposition), r(VerbBe),
        r(Determiner), r(NounSg), r(Preposition), r(Determiner), r(NounSg)
    ], s.clone());

    // ── C. Partitive quantifier subject + plural verb group ────────────────
    // "Some of you have come here."
    //   → [Determiner, Preposition, PronounObj, VerbPl, VerbPl, Adverb]
    // NOTE the perfect participle "come" resolves VerbPl, not VerbPast, so the
    // perfect reads as a bare two-verb run.
    lexicon.add_pattern_with_purpose("partitive_pron_vpl_vpl_adv", vec![
        r(Determiner), r(Preposition), r(PronounObj), r(VerbPl), r(VerbPl), r(Adverb)
    ], s.clone());
    // "Some of you have come."
    lexicon.add_pattern_with_purpose("partitive_pron_vpl_vpl", vec![
        r(Determiner), r(Preposition), r(PronounObj), r(VerbPl), r(VerbPl)
    ], s.clone());
    // "Some of you have a book."
    lexicon.add_pattern_with_purpose("partitive_pron_vpl_obj", vec![
        r(Determiner), r(Preposition), r(PronounObj), r(VerbPl), r(Determiner), r(NounSg)
    ], s.clone());
    // "Some of you have come to the city."
    lexicon.add_pattern_with_purpose("partitive_pron_vpl_vpl_pp", vec![
        r(Determiner), r(Preposition), r(PronounObj), r(VerbPl), r(VerbPl),
        r(Preposition), r(Determiner), r(NounSg)
    ], s.clone());
}
