// patterns/log_august2.rs - the shapes the RESOLUTION fixes uncovered.
//
// The first August wave (`log_august.rs`) could only be authored for sentences
// whose tags were already right; thirteen others were held back because a word
// in each was read as the wrong part of speech, and a pattern over wrong tags
// breaks the moment the tagger is fixed. Once those fifteen mis-taggings were
// fixed (see `examples/probe_log_tagging.rs` and the `august_log_resolution_
// fixes` test), every one of the thirteen turned out to be a plain pattern gap
// with correct tags — which is the sequencing the house rules ask for, seen
// working: fix resolution first, and the pattern work that remains is honest.
//
// Four families, all of them ordinary English:
//
//   * a fronted ADVERB before a full clause, with or without a comma
//     ("Now we are poor people.", "Finally a man of another race came by.");
//   * a sentence-initial COORDINATOR, which speech and quotation are full of
//     ("And I have seen the promised land.", "And what is the other company?");
//   * a wh-question whose do-operator sits behind that fronted adverb
//     ("Now, what does all of this mean?"), and the bare "What does this mean?"
//     that shares its shape;
//   * a coordinated wh-question over a passive, which is the single commonest
//     rejected row in the whole log — sixteen "When and Where Was X Born?".

use crate::lexicon::{Lexicon, PatternPurpose, Slot, WordType};
use super::{o, r};

/// Subject noun phrases, including the multi-token proper-noun runs the
/// resolver now produces for full names.
fn subjects() -> Vec<(&'static str, Vec<Slot>)> {
    use WordType::*;
    vec![
        ("pron", vec![r(PronounSubj)]),
        ("det_noun", vec![r(Determiner), r(NounSg)]),
        ("det_nounpl", vec![r(Determiner), r(NounPl)]),
        ("det_adj_noun", vec![r(Determiner), r(Adjective), r(NounSg)]),
        ("proper", vec![r(ProperNoun)]),
        ("proper2", vec![r(ProperNoun), r(ProperNoun)]),
    ]
}

/// Predicates a clause can carry after its subject. Kept to the shapes the log
/// actually produced rather than a full cross product.
fn predicates() -> Vec<(&'static str, Vec<Slot>)> {
    use WordType::*;
    vec![
        ("be_adj_nounpl", vec![r(VerbBe), r(Adjective), r(NounPl)]),
        ("be_det_adj_nounpl", vec![r(VerbBe), r(Determiner), r(Adjective), r(NounPl)]),
        ("be_det_noun", vec![r(VerbBe), r(Determiner), r(NounSg)]),
        ("be_adj", vec![r(VerbBe), r(Adjective)]),
        ("vpast", vec![r(VerbPast)]),
        ("vpast_pp", vec![r(VerbPast), r(Preposition), r(Determiner), r(NounSg)]),
        ("vpast_det_noun", vec![r(VerbPast), r(Determiner), r(NounSg)]),
        // A phrasal particle closing the clause: "came BY", "sat DOWN". The
        // particle tags Preposition with nothing after it, which is exactly how
        // a stranded particle looks and is why "a man of another race came by."
        // matched nothing.
        ("vpast_particle", vec![r(VerbPast), r(Preposition)]),
        ("have_vpast_det_noun", vec![r(VerbPl), r(VerbPast), r(Determiner), r(NounSg)]),
        // "have seen the PROMISED land" — the perfect with a modifier in its
        // object, which is most perfects in real prose.
        ("have_vpast_det_adj_noun", vec![
            r(VerbPl), r(VerbPast), r(Determiner), r(Adjective), r(NounSg),
        ]),
        ("vsg_adj_nounpl", vec![r(VerbSg), r(Adjective), r(NounPl)]),
        ("vpl_adj_nounpl", vec![r(VerbPl), r(Adjective), r(NounPl)]),
    ]
}

pub fn load(lexicon: &mut Lexicon) {
    use WordType::*;
    let s = PatternPurpose::Sentence;
    let q = PatternPurpose::Question;

    // ---- fronted adverb, and/or a sentence-initial coordinator -------------
    //
    // "Now we are poor people.", "And I have seen the promised land.",
    // "Finally a man of another race came by."
    //
    // Both openers are OPTIONAL slots rather than four families: a coordinator
    // and a fronted adverb stack freely ("And finally a man …"), and neither
    // changes anything else about the clause. The comma is invisible here —
    // `split_words` strips it — which is why "Now, we are poor people." already
    // validated while "Now we are poor people." did not: the comma routed it
    // through a different family entirely.
    for (subj_name, subj) in subjects() {
        for (pred_name, pred) in predicates() {
            // Agreement the slot language cannot state: a singular subject
            // never licenses the bare plural present, and vice versa.
            // The perfect's "have" (VerbPl) is the same case: "the boy have
            // seen the land" is the agreement error check_np_have_agreement
            // rejects.
            if (pred_name == "vpl_adj_nounpl" || pred_name.starts_with("have_"))
                && matches!(subj_name, "det_noun" | "det_adj_noun" | "proper" | "proper2")
            {
                continue;
            }
            if pred_name == "vsg_adj_nounpl" && subj_name == "det_nounpl" {
                continue;
            }
            let mut slots = vec![o(Conjunction), o(Adverb)];
            slots.extend(subj.iter().cloned());
            slots.extend(pred.iter().cloned());
            lexicon.add_pattern_with_purpose(
                &format!("logfront_{subj_name}_{pred_name}"),
                slots,
                s.clone(),
            );

            // The same clause with a prepositional-phrase subject modifier,
            // which is what "a man OF ANOTHER RACE came by" needs.
            let mut with_pp = vec![o(Conjunction), o(Adverb)];
            with_pp.extend(subj.iter().cloned());
            with_pp.push(r(Preposition));
            with_pp.push(r(Determiner));
            with_pp.push(r(NounSg));
            with_pp.extend(pred.iter().cloned());
            lexicon.add_pattern_with_purpose(
                &format!("logfront_{subj_name}_pp_{pred_name}"),
                with_pp,
                s.clone(),
            );
        }
    }

    // ---- wh-questions behind an optional coordinator / fronted adverb ------
    //
    // "And what is the other bread company?", "Now, what does all of this
    // mean?", and the bare "What does this mean?" that shares its shape.
    let wh_tails: Vec<(&str, Vec<Slot>)> = vec![
        ("be_det_noun", vec![r(VerbBe), r(Determiner), r(NounSg)]),
        ("be_det_noun_noun", vec![r(VerbBe), r(Determiner), r(NounSg), r(NounSg)]),
        ("be_det_adj_noun", vec![r(VerbBe), r(Determiner), r(Adjective), r(NounSg)]),
        // "the other BREAD COMPANY" — a compound-noun head under a modifier.
        ("be_det_adj_noun_noun", vec![
            r(VerbBe), r(Determiner), r(Adjective), r(NounSg), r(NounSg),
        ]),
        // "does this mean", "did the man take"
        ("do_det_v", vec![r(VerbSg), r(Determiner), r(VerbPl)]),
        // No `do` + bare-determiner subject: a determiner standing alone as a
        // subject ("What do THESE mean?") cannot be instantiated by the corpus
        // generator, which fills a Determiner slot with "the" and then reads the
        // following word as its noun. Authoring a pattern nothing can satisfy
        // would spend the zero ratchet's budget on a shape the engine can never
        // demonstrate.
        ("do_past_det_v", vec![r(VerbPast), r(Determiner), r(VerbPl)]),
        // "does all of this mean" — a partitive subject after the operator
        ("do_partitive_v", vec![
            r(VerbSg), r(Determiner), r(Preposition), r(Determiner), r(VerbPl),
        ]),
        ("do_pl_partitive_v", vec![
            r(VerbPl), r(Determiner), r(Preposition), r(Determiner), r(VerbPl),
        ]),
    ];
    for (tail_name, tail) in &wh_tails {
        let mut slots = vec![o(Conjunction), o(Adverb), r(QuestionWord)];
        slots.extend(tail.iter().cloned());
        lexicon.add_pattern_with_purpose(
            &format!("logwhq_{tail_name}"),
            slots,
            q.clone(),
        );
    }

    // ---- "that is all <NP> is about" --------------------------------------
    //
    // A pseudo-cleft whose relative pronoun is omitted and whose preposition is
    // stranded at the end, where it tags Adverb because nothing follows it:
    // [PronounSubj, VerbBe, Determiner, Determiner, Adjective, NounSg, VerbBe,
    // Adverb]. Authored as a named shape rather than folded into the tables
    // above, because the doubled determiner ("all THIS whole thing") and the
    // stranded particle are both specific to it.
    for (name, np) in [
        ("det_adj_noun", vec![r(Determiner), r(Adjective), r(NounSg)]),
        ("det_noun", vec![r(Determiner), r(NounSg)]),
        // No plural inner NP: "that is all these THINGS are about" needs the
        // plural be-form, and the singular pattern with a plural noun in it is
        // an agreement error the walk correctly refuses to instantiate.
    ] {
        let mut slots = vec![o(Conjunction), r(PronounSubj), r(VerbBe), r(Determiner)];
        slots.extend(np);
        slots.push(r(VerbBe));
        slots.push(r(Adverb));
        lexicon.add_pattern_with_purpose(
            &format!("logcleft_all_{name}_be_stranded"),
            slots,
            s.clone(),
        );
    }

    // ---- coordinated wh-question over a passive ---------------------------
    //
    // "When and where was David Walker born?" — sixteen rows of the log, more
    // than any other single shape. Two wh-words joined by a conjunction front
    // one clause; the subject is a proper-noun run of one to four tokens.
    for names in 1..=4 {
        for (be_name, be) in [("was", VerbBe)] {
            let mut slots = vec![
                r(QuestionWord),
                r(Conjunction),
                r(QuestionWord),
                r(be.clone()),
            ];
            for _ in 0..names {
                slots.push(r(ProperNoun));
            }
            slots.push(r(VerbPast));
            lexicon.add_pattern_with_purpose(
                &format!("logcoordwh_{be_name}_{names}name"),
                slots,
                q.clone(),
            );

            // The single-wh control, with the same subject shapes, so a name
            // run of any length works for both.
            let mut single = vec![r(QuestionWord), r(be.clone())];
            for _ in 0..names {
                single.push(r(ProperNoun));
            }
            single.push(r(VerbPast));
            lexicon.add_pattern_with_purpose(
                &format!("logwh_{be_name}_{names}name_passive"),
                single,
                q.clone(),
            );
        }
    }
}
