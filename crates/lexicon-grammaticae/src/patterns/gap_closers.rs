// patterns/gap_closers.rs - Constructions found missing by examples/probe_wave.rs
// (2026-07 gap battery). Every signature here is authored against what the
// resolver ACTUALLY produces for the intended sentence — the resolution is
// quoted next to each pattern — because the corpus ratchet sits at zero: a
// pattern the generator cannot satisfy is a test failure, and a pattern
// authored against imagined tags never fires on real input.
//
// Families: vocatives, determiner-wh subject questions, wh predicate/measure
// questions, negative-inversion openers (no sooner / hardly / scarcely),
// polite-question frames, and a few fixed minor clauses.

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    use WordType::*;
    let s = PatternPurpose::Sentence;
    let q = PatternPurpose::Question;
    let vf = PatternPurpose::ValidFragment;

    // ── Vocatives ────────────────────────────────────────────────────────────
    // The comma is dropped by the reader, so the name abuts the clause. A
    // leading name + plural/base verb is an ADDRESSED imperative ("John, come
    // here.") — the matcher's vocative guard keeps the name out of subject
    // agreement.
    // "John, come here." → [ProperNoun, VerbPl, Adverb]
    lexicon.add_pattern_with_purpose("voc_proper_imper_adv", vec![
        r(ProperNoun), r(VerbPl), r(Adverb)
    ], s.clone());
    // "Come here, John." → [VerbPl, Adverb, ProperNoun]
    lexicon.add_pattern_with_purpose("voc_imper_adv_proper", vec![
        r(VerbPl), r(Adverb), r(ProperNoun)
    ], s.clone());
    // "Martin, we found the box." → [ProperNoun, PronounSubj, VerbPast, Det, NounSg]
    lexicon.add_pattern_with_purpose("voc_proper_subj_vpast_obj", vec![
        r(ProperNoun), r(PronounSubj), r(VerbPast), r(Determiner), r(NounSg)
    ], s.clone());

    // ── Determiner-wh SUBJECT questions ─────────────────────────────────────
    // "Which boy eats the food?" — the wh word determines the subject noun, and
    // the noun agrees with the verb (no do-support, unlike the object question
    // "which boy do they like?", which lives in the wh-fronting frames).
    // "which boy eats the food" → [QuestionWord, NounSg, VerbSg, Det, NounSg]
    lexicon.add_pattern_with_purpose("whdet_sg_subj_vsg_det_obj", vec![
        r(QuestionWord), r(NounSg), r(VerbSg), r(Determiner), r(NounSg)
    ], q.clone());
    // "which boys eat the food" → [QuestionWord, NounPl, VerbPl, Det, NounSg]
    lexicon.add_pattern_with_purpose("whdet_pl_subj_vpl_det_obj", vec![
        r(QuestionWord), r(NounPl), r(VerbPl), r(Determiner), r(NounSg)
    ], q.clone());
    // "which boy likes them" → [QuestionWord, NounSg, VerbSg, PronounObj]
    lexicon.add_pattern_with_purpose("whdet_sg_subj_vsg_pronobj", vec![
        r(QuestionWord), r(NounSg), r(VerbSg), r(PronounObj)
    ], q.clone());

    // ── Bare-noun subject + object pronoun ───────────────────────────────────
    // "God blesses them." → [NounSg, VerbSg, PronounObj] — determinerless
    // singular subjects (God, nature, fortune) with a pronominal object had no
    // frame; the agreement walk still enforces NounSg + VerbSg.
    lexicon.add_pattern_with_purpose("baresubj_vsg_pronobj", vec![
        r(NounSg), r(VerbSg), r(PronounObj)
    ], s.clone());

    // ── Wh predicate / measure questions ────────────────────────────────────
    // "How old are you?" → [QuestionWord, NounSg, VerbBe, PronounSubj]
    // ("old" resolves NounSg here; the wh-predicate fronting guard re-keys
    // agreement to the post-copular pronoun subject).
    lexicon.add_pattern_with_purpose("howadj_be_pron", vec![
        r(QuestionWord), r(NounSg), r(VerbBe), r(PronounSubj)
    ], q.clone());
    // "How far is the station?" → [QuestionWord, Adverb, VerbBe, Det, NounSg]
    lexicon.add_pattern_with_purpose("howfar_be_det_noun", vec![
        r(QuestionWord), r(Adverb), r(VerbBe), r(Determiner), r(NounSg)
    ], q.clone());
    // "How much does it cost?" → [QuestionWord, Det, NounPl, PronounSubj, VerbPast]
    // ("much" resolves Determiner, "does" the NOUN homograph, "cost" VerbPast —
    // the frame matches the resolution the tagger actually emits).
    lexicon.add_pattern_with_purpose("howmuch_dosupport", vec![
        r(QuestionWord), r(Determiner), r(NounPl), r(PronounSubj), r(VerbPast)
    ], q.clone());
    // "How many people came?" → [QuestionWord, Det, NounPl, VerbPast]
    lexicon.add_pattern_with_purpose("howmany_vpast", vec![
        r(QuestionWord), r(Determiner), r(NounPl), r(VerbPast)
    ], q.clone());

    // ── "Why not …?" suggestions ─────────────────────────────────────────────
    // "Why not ask her?" → [QuestionWord, Adverb, VerbPl, PronounObj]
    lexicon.add_pattern_with_purpose("whynot_pronobj", vec![
        r(QuestionWord), r(Adverb), r(VerbPl), r(PronounObj)
    ], q.clone());
    // "Why not try the door?" → [QuestionWord, Adverb, VerbBase, Det, NounSg]
    lexicon.add_pattern_with_purpose("whynot_det_noun", vec![
        r(QuestionWord), r(Adverb), r(VerbBase), r(Determiner), r(NounSg)
    ], q.clone());

    // ── Negative-inversion openers ───────────────────────────────────────────
    // "No sooner had he left than she called."
    //   → [Interjection, Adverb, VerbPast, PronounSubj, VerbPast, Preposition,
    //      PronounSubj, VerbPast]  ("no"→Interjection, "than"→Preposition)
    lexicon.add_pattern_with_purpose("nosooner_than", vec![
        r(Interjection), r(Adverb), r(VerbPast), r(PronounSubj), r(VerbPast),
        r(Preposition), r(PronounSubj), r(VerbPast)
    ], s.clone());
    // "Hardly had he arrived when it started."
    //   → [Adverb, VerbPast, PronounSubj, VerbPast, QuestionWord, PronounSubj, VerbPast]
    lexicon.add_pattern_with_purpose("hardly_when", vec![
        r(Adverb), r(VerbPast), r(PronounSubj), r(VerbPast),
        r(QuestionWord), r(PronounSubj), r(VerbPast)
    ], s.clone());
    // "Scarcely had we sat down when the phone rang."
    //   → [Adverb, VerbPast, PronounSubj, VerbPast, Adverb, QuestionWord, Det,
    //      NounSg, VerbPast]
    lexicon.add_pattern_with_purpose("scarcely_when", vec![
        r(Adverb), r(VerbPast), r(PronounSubj), r(VerbPast), r(Adverb),
        r(QuestionWord), r(Determiner), r(NounSg), r(VerbPast)
    ], s.clone());

    // ── Discourse openers / polite frames ───────────────────────────────────
    // "Believe it or not, he won."
    //   → [VerbPl, PronounSubj, Conjunction, Adverb, PronounSubj, VerbPast]
    lexicon.add_pattern_with_purpose("believeit_or_not", vec![
        r(VerbPl), r(PronounSubj), r(Conjunction), r(Adverb),
        r(PronounSubj), r(VerbPast)
    ], s.clone());
    // "Don't you dare touch that." (expanded: "do not you dare touch that")
    //   → [VerbPl, Adverb, PronounSubj, VerbBase, VerbBase, PronounObj]
    lexicon.add_pattern_with_purpose("dontyou_dare_vbase", vec![
        r(VerbPl), r(Adverb), r(PronounSubj), r(VerbBase), r(VerbBase), r(PronounObj)
    ], s.clone());
    // "Pass the salt, will you?" → [VerbBase, Det, NounSg, VerbBase, PronounSubj]
    lexicon.add_pattern_with_purpose("impertag_will_you", vec![
        r(VerbBase), r(Determiner), r(NounSg), r(VerbBase), r(PronounSubj)
    ], q.clone());
    // "Would you mind closing the window?"
    //   → [Auxiliary, PronounSubj, VerbBase, VerbIng, Det, NounSg]
    lexicon.add_pattern_with_purpose("wouldmind_ing", vec![
        r(Auxiliary), r(PronounSubj), r(VerbBase), r(VerbIng), r(Determiner), r(NounSg)
    ], q.clone());
    // "Do you happen to know the answer?"
    //   → [VerbPl, PronounSubj, VerbPl, Preposition, VerbPl, Det, NounSg]
    lexicon.add_pattern_with_purpose("happento_know", vec![
        r(VerbPl), r(PronounSubj), r(VerbPl), r(Preposition), r(VerbPl),
        r(Determiner), r(NounSg)
    ], q.clone());

    // ── Fixed minor clauses ──────────────────────────────────────────────────
    // "If need be." → [Conjunction, NounSg, VerbBase]
    lexicon.add_pattern_with_purpose("ifneed_be", vec![
        r(Conjunction), r(NounSg), r(VerbBase)
    ], vf.clone());
    // "Better late than never." → [VerbBase, Adverb, Preposition, Adverb]
    // ("better" resolves as the verb homograph; "than" → Preposition)
    lexicon.add_pattern_with_purpose("betterlate_than", vec![
        r(VerbBase), r(Adverb), r(Preposition), r(Adverb)
    ], vf);

    // ── From the reject log (logs/2026-31-07_July.md) ────────────────────────
    // Real sentences a user typed at the shell. Each shape below is the one the
    // engine tagged correctly and then had no pattern for; the tag sequence in
    // the comment is what the resolver actually produces, taken from
    // examples/probe_logs.rs rather than guessed.

    // Wh-object question with do-support and a trailing adverb.
    // "What does it take now?" → [QuestionWord, VerbSg, PronounSubj, VerbBase, Adverb]
    lexicon.add_pattern_with_purpose("q_wh_do_obj_adv", vec![
        r(QuestionWord), r(VerbSg), r(PronounSubj), r(VerbBase), r(Adverb)
    ], q.clone());
    lexicon.add_pattern_with_purpose("q_wh_do_obj_adv_pl", vec![
        r(QuestionWord), r(VerbPl), r(PronounSubj), r(VerbBase), r(Adverb)
    ], q.clone());

    // Same, with an infinitival purpose tail. "to" tags Preposition here, and
    // the coordinated second verb keeps its base form.
    // "What does it take to reach out and touch your dreams?"
    //   → [QuestionWord, VerbSg, PronounSubj, VerbBase, Preposition, VerbPl,
    //      Adverb, Conjunction, VerbBase, Determiner, NounPl]
    lexicon.add_pattern_with_purpose("q_wh_do_obj_inf_tail", vec![
        r(QuestionWord), r(VerbSg), r(PronounSubj), r(VerbBase),
        r(Preposition), r(VerbPl), r(Adverb), r(Conjunction), r(VerbBase),
        r(Determiner), r(NounPl)
    ], q.clone());
    // The same question opened by a discourse marker ("So, what does it take…").
    lexicon.add_pattern_with_purpose("q_conj_wh_do_obj_inf_tail", vec![
        r(Conjunction), r(QuestionWord), r(VerbSg), r(PronounSubj), r(VerbBase),
        r(Preposition), r(VerbPl), r(Adverb), r(Conjunction), r(VerbBase),
        r(Determiner), r(NounPl)
    ], q.clone());

    // Negated inverted question with a to-infinitive complement. Contractions
    // are expanded before resolution, so "Don't" arrives as [do, not].
    // "Don't you want to see?" → [VerbPl, Adverb, PronounSubj, VerbPl, Preposition, VerbPl]
    lexicon.add_pattern_with_purpose("q_neg_inv_want_inf", vec![
        r(VerbPl), r(Adverb), r(PronounSubj), r(VerbPl), r(Preposition), r(VerbPl)
    ], q.clone());
    // …with a bare "be" as the complement: "Don't you want to be?"
    lexicon.add_pattern_with_purpose("q_neg_inv_want_inf_be", vec![
        r(VerbPl), r(Adverb), r(PronounSubj), r(VerbPl), r(Preposition), r(VerbBe)
    ], q.clone());
    // …and with an object: "Don't you want to see it?"
    lexicon.add_pattern_with_purpose("q_neg_inv_want_inf_obj", vec![
        r(VerbPl), r(Adverb), r(PronounSubj), r(VerbPl), r(Preposition), r(VerbPl),
        r(PronounObj)
    ], q.clone());

    // be-to future with a passive infinitive. "to" tags Preposition, and the
    // participle keeps VerbPast.
    // "I am to be forgotten." → [PronounSubj, VerbBe, Preposition, VerbBe, VerbPast]
    lexicon.add_pattern_with_purpose("be_to_passive_inf", vec![
        r(PronounSubj), r(VerbBe), r(Preposition), r(VerbBe), r(VerbPast)
    ], s.clone());
    // "I am not to be forgotten." — the negated counterpart.
    lexicon.add_pattern_with_purpose("be_to_passive_inf_neg", vec![
        r(PronounSubj), r(VerbBe), r(Adverb), r(Preposition), r(VerbBe), r(VerbPast)
    ], PatternPurpose::Negative);

    // Passive with a from-PP whose object carries a participial premodifier.
    // "We are made from broken hearts."
    //   → [PronounSubj, VerbBe, VerbPast, Preposition, VerbPast, NounPl]
    lexicon.add_pattern_with_purpose("passive_from_participial_np", vec![
        r(PronounSubj), r(VerbBe), r(VerbPast), r(Preposition), r(VerbPast), r(NounPl)
    ], s.clone());

    // Nominalized COORDINATED adjectives as the head of a prepositional object
    // ("the sick and rotten" = the people who are sick and rotten).
    // "This is the anthem for the sick and rotten."
    //   → [PronounSubj, VerbBe, Determiner, NounSg, Preposition, Determiner,
    //      Adjective, Conjunction, Adjective]
    lexicon.add_pattern_with_purpose("copular_pp_nominal_adj_coord", vec![
        r(PronounSubj), r(VerbBe), r(Determiner), r(NounSg), r(Preposition),
        r(Determiner), r(Adjective), r(Conjunction), r(Adjective)
    ], s.clone());

    // Free-relative predicate with a degree adverb between copula and clause.
    // Without the adverb this already validated, which is what isolated it.
    // "This is just who we are."
    //   → [PronounSubj, VerbBe, Adverb, QuestionWord, PronounSubj, VerbBe]
    lexicon.add_pattern_with_purpose("copular_adv_free_relative", vec![
        r(PronounSubj), r(VerbBe), r(Adverb), r(QuestionWord), r(PronounSubj), r(VerbBe)
    ], s.clone());
}
