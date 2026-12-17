// patterns/gap_closers2.rs - Second gap-closer wave (examples/probe_wave3.rs).
//
// The families probe_wave3 left open once the wh-subject questions were split
// out into wh_subject_questions.rs: present-perfect continuous, negative /
// degree inversion openers, a free-relative adjunct, gerund-phrase subjects,
// correlative coordination, and comparative ellipsis ("than she did").
//
// As in gap_closers.rs, each signature quotes the resolver's ACTUAL output for
// the intended sentence. Several of these tags are counter-intuitive and are
// the whole reason the frames were missing — they are called out inline.

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    use WordType::*;
    let s = PatternPurpose::Sentence;

    // ── Present-perfect continuous ──────────────────────────────────────────
    // "They have been waiting." → [PronounSubj, VerbPl, VerbPast, VerbIng]
    // "have" tags VerbPl and "been" tags VerbPast, so the perfect-continuous
    // stack is a plain three-verb run. The transitive variant ("She has been
    // reading the book.") already validates; only the intransitive tail was
    // missing.
    lexicon.add_pattern_with_purpose("perfcont_pron_vpl_been_ving", vec![
        r(PronounSubj), r(VerbPl), r(VerbPast), r(VerbIng)
    ], s.clone());
    // "She has been waiting." — VerbSg "has" for a singular subject.
    lexicon.add_pattern_with_purpose("perfcont_pron_vsg_been_ving", vec![
        r(PronounSubj), r(VerbSg), r(VerbPast), r(VerbIng)
    ], s.clone());
    // "They have been waiting quietly."
    lexicon.add_pattern_with_purpose("perfcont_pron_vpl_been_ving_adv", vec![
        r(PronounSubj), r(VerbPl), r(VerbPast), r(VerbIng), r(Adverb)
    ], s.clone());
    // "The boy has been waiting." — full NP subject.
    lexicon.add_pattern_with_purpose("perfcont_det_nsg_vsg_been_ving", vec![
        r(Determiner), r(NounSg), r(VerbSg), r(VerbPast), r(VerbIng)
    ], s.clone());

    // ── Negative / degree inversion openers ─────────────────────────────────
    // "Only then did he realize the truth."
    //   → [Adverb, NounSg, VerbPast, PronounSubj, VerbBase, Determiner, NounSg]
    // NOTE "then" resolves NounSg (not Adverb) after "only" — authoring this
    // against an imagined [Adverb, Adverb, ...] is precisely why it never fired.
    lexicon.add_pattern_with_purpose("onlythen_did_subj_vbase_obj", vec![
        r(Adverb), r(NounSg), r(VerbPast), r(PronounSubj), r(VerbBase),
        r(Determiner), r(NounSg)
    ], s.clone());
    // "Only then did he realize."
    lexicon.add_pattern_with_purpose("onlythen_did_subj_vbase", vec![
        r(Adverb), r(NounSg), r(VerbPast), r(PronounSubj), r(VerbBase)
    ], s.clone());
    // "Never have I seen such a thing."
    //   → [Adverb, VerbPl, PronounSubj, VerbPast, Adverb, Determiner, NounSg]
    // ("such" comes back Adverb, not Determiner.)
    lexicon.add_pattern_with_purpose("neverhave_subj_vpast_such_np", vec![
        r(Adverb), r(VerbPl), r(PronounSubj), r(VerbPast), r(Adverb),
        r(Determiner), r(NounSg)
    ], s.clone());
    // "Never have I seen the dog."
    lexicon.add_pattern_with_purpose("neverhave_subj_vpast_det_nsg", vec![
        r(Adverb), r(VerbPl), r(PronounSubj), r(VerbPast), r(Determiner), r(NounSg)
    ], s.clone());

    // ── Free-relative adjunct ───────────────────────────────────────────────
    // "They go where the food is." → [PronounSubj, VerbPl, QuestionWord,
    //  Determiner, NounSg, VerbBe] — "where" heads a clause-final free relative.
    lexicon.add_pattern_with_purpose("freerel_where_det_nsg_be", vec![
        r(PronounSubj), r(VerbPl), r(QuestionWord), r(Determiner), r(NounSg), r(VerbBe)
    ], s.clone());
    // "They go where the boys are." — plural inside the free relative.
    lexicon.add_pattern_with_purpose("freerel_where_det_npl_be", vec![
        r(PronounSubj), r(VerbPl), r(QuestionWord), r(Determiner), r(NounPl), r(VerbBe)
    ], s.clone());

    // ── Gerund-phrase subject with its own object ───────────────────────────
    // "Reading books improves the mind." → [VerbIng, NounPl, VerbSg,
    //  Determiner, NounSg]. A bare gerund subject already had frames; a gerund
    // that takes an object did not. The gerund phrase is 3sg → VerbSg.
    lexicon.add_pattern_with_purpose("gerundobj_subj_vsg_det_nsg", vec![
        r(VerbIng), r(NounPl), r(VerbSg), r(Determiner), r(NounSg)
    ], s.clone());
    // "Reading books improves them."
    lexicon.add_pattern_with_purpose("gerundobj_subj_vsg_pronobj", vec![
        r(VerbIng), r(NounPl), r(VerbSg), r(PronounObj)
    ], s.clone());
    // "Reading the book improves the mind."
    lexicon.add_pattern_with_purpose("gerundobj_det_subj_vsg_det_nsg", vec![
        r(VerbIng), r(Determiner), r(NounSg), r(VerbSg), r(Determiner), r(NounSg)
    ], s.clone());

    // ── Correlative coordination with an elliptical second clause ───────────
    // "Either he leaves or I do." → [Conjunction, PronounSubj, VerbSg,
    //  Conjunction, PronounSubj, VerbPl] — "either"/"or" both tag Conjunction
    // and the stranded "do" tags VerbPl.
    lexicon.add_pattern_with_purpose("either_vsg_or_subj_do", vec![
        r(Conjunction), r(PronounSubj), r(VerbSg), r(Conjunction), r(PronounSubj),
        r(VerbPl)
    ], s.clone());
    // "Either they leave or I do."
    lexicon.add_pattern_with_purpose("either_vpl_or_subj_do", vec![
        r(Conjunction), r(PronounSubj), r(VerbPl), r(Conjunction), r(PronounSubj),
        r(VerbPl)
    ], s.clone());

    // ── Comparative correlative ("the more …, the …er …") ───────────────────
    // "The more he ate, the fatter he got."
    //   → [Determiner, Adverb, PronounSubj, VerbPast, Determiner, NounSg,
    //      PronounSubj, VerbPast]
    // NOTE the second comparative ("fatter") resolves NounSg, not Adjective —
    // the -er form has no adjective reading here.
    lexicon.add_pattern_with_purpose("themore_vpast_the_comp_vpast", vec![
        r(Determiner), r(Adverb), r(PronounSubj), r(VerbPast), r(Determiner),
        r(NounSg), r(PronounSubj), r(VerbPast)
    ], s.clone());

    // ── Comparative ellipsis ("than she did") ───────────────────────────────
    // "He ate more food than she did." → [PronounSubj, VerbPast, Adjective,
    //  NounSg, Preposition, PronounSubj, VerbPast] — "more" before a noun is
    // its quantity modifier (rule 0-more; it used to tag Adverb, and these two
    // patterns were authored against that) and "than" tags Preposition. (This
    // shape only became reachable once "food" was scrubbed from the verb
    // sublexicon; it used to tag VerbBase.)
    lexicon.add_pattern_with_purpose("compell_more_nsg_than_subj_did", vec![
        r(PronounSubj), r(VerbPast), r(Adjective), r(NounSg), r(Preposition),
        r(PronounSubj), r(VerbPast)
    ], s.clone());
    // "He ate more apples than she did."
    lexicon.add_pattern_with_purpose("compell_more_npl_than_subj_did", vec![
        r(PronounSubj), r(VerbPast), r(Adjective), r(NounPl), r(Preposition),
        r(PronounSubj), r(VerbPast)
    ], s.clone());
    // "He ate as many apples as she did." → [PronounSubj, VerbPast, Adverb,
    //  Determiner, NounPl, Conjunction, PronounSubj, VerbPast]
    // ("as" tags Adverb first, then Conjunction; "many" tags Determiner.)
    lexicon.add_pattern_with_purpose("compell_asmany_npl_as_subj_did", vec![
        r(PronounSubj), r(VerbPast), r(Adverb), r(Determiner), r(NounPl),
        r(Conjunction), r(PronounSubj), r(VerbPast)
    ], s.clone());
}
