// patterns/log_august.rs - shapes harvested from logs/2026-03-08_August.md.
//
// 902 rejected rows, triaged by `examples/probe_log_triage.rs` into what would
// have to change: 0 blocked on vocabulary, 153 markdown headings that SHOULD
// reject, 15 stopped by a reject check, and 412 that every word of was known,
// no check objected to, and nothing matched. This module is the part of that
// last bucket where the TAGS are right and the pattern is genuinely missing.
//
// `examples/probe_log_august.rs` is what separated the two, because a recurring
// tag sequence is equally consistent with a missing pattern and with a mis-read
// word. Each family below is here because a control differing in exactly one
// slot already validates:
//
//   "He has many connections."      ok   |  "He has numerous connections."   no
//   "When did he die?"              ok   |  "When did Martin Luther King die?" no
//   "He won some of the cases."     ok   |  "He won 14 of the 19 cases."      no
//   "He was never confronted by X." ok   |  ProperNoun subject + two adverbs  no
//
// Families whose control ALSO failed are deliberately absent — those are
// resolution bugs and are listed at the end of the probe instead. Authoring
// patterns against a mis-tagging is how a tagger fix later breaks a pattern.

use crate::lexicon::{Lexicon, PatternPurpose, Slot, WordType};
use super::{o, r};

/// Subject noun phrases, including the multi-token proper-noun runs a corpus of
/// biography is full of ("Martin Luther King", "Henry Box Brown").
fn subjects() -> Vec<(&'static str, Vec<Slot>)> {
    use WordType::*;
    vec![
        ("pron", vec![r(PronounSubj)]),
        ("proper", vec![r(ProperNoun)]),
        ("proper2", vec![r(ProperNoun), r(ProperNoun)]),
        ("proper3", vec![r(ProperNoun), r(ProperNoun), r(ProperNoun)]),
        ("detnoun", vec![r(Determiner), r(NounSg)]),
        ("detnounpl", vec![r(Determiner), r(NounPl)]),
    ]
}

/// What can follow a base-form main verb in a question or a hortative.
fn complements() -> Vec<(&'static str, Vec<Slot>)> {
    use WordType::*;
    vec![
        ("none", vec![]),
        ("pp_pron", vec![r(Preposition), r(PronounObj)]),
        ("pp_det_noun", vec![r(Preposition), r(Determiner), r(NounSg)]),
        ("pp_det_nounpl", vec![r(Preposition), r(Determiner), r(NounPl)]),
        ("det_noun", vec![r(Determiner), r(NounSg)]),
        ("det_nounpl", vec![r(Determiner), r(NounPl)]),
        ("det_adj_noun", vec![r(Determiner), r(Adjective), r(NounSg)]),
        ("pron_obj", vec![r(PronounObj)]),
    ]
}

pub fn load(lexicon: &mut Lexicon) {
    use WordType::*;
    let s = PatternPurpose::Sentence;
    let q = PatternPurpose::Question;

    // ---- do-support questions -----------------------------------------------
    // "Did he go to the store?", "Did you ever think about that?",
    // "When did Martin Luther King die?"
    //
    // The engine already had the wh + do + PRONOUN case ("When did he die?").
    // What it lacked was every other subject — a proper-noun run above all,
    // which is most of what a biography corpus asks about — and a complement
    // after the main verb. The mid-position adverb is an OPTIONAL slot rather
    // than a second family: "ever"/"really"/"never" sit between subject and
    // verb and change nothing else about the shape.
    for (do_name, do_form) in [("do", VerbPl), ("does", VerbSg), ("did", VerbPast)] {
        for (subj_name, subj) in subjects() {
            for (comp_name, comp) in complements() {
                // With no wh-word and no complement the question is bare
                // ("Did he go?"), which existing patterns already cover for a
                // pronoun subject; still authored for the other subjects.
                for wh in [false, true] {
                    let mut slots: Vec<Slot> = Vec::new();
                    if wh {
                        slots.push(r(QuestionWord));
                    }
                    slots.push(r(do_form.clone()));
                    slots.extend(subj.iter().cloned());
                    slots.push(o(Adverb));
                    slots.push(r(VerbPl));
                    slots.extend(comp.iter().cloned());
                    let prefix = if wh { "wh" } else { "yn" };
                    lexicon.add_pattern_with_purpose(
                        &format!("logq_{prefix}_{do_name}_{subj_name}_{comp_name}"),
                        slots,
                        q.clone(),
                    );
                }
            }
        }
    }

    // ---- adjective-modified bare plural object ------------------------------
    // "He has numerous connections." The determiner twin ("many connections")
    // already validated, so the gap is precisely Adjective + NounPl with no
    // determiner in front of it — an ordinary indefinite plural object.
    for (subj_name, subj) in subjects() {
        for (v_name, v) in [("vsg", VerbSg), ("vpl", VerbPl), ("vpast", VerbPast)] {
            // A proper noun or a singular noun phrase is third-singular, so it
            // never licenses VerbPl; a plural noun phrase never licenses VerbSg.
            if matches!(subj_name, "proper" | "proper2" | "proper3" | "detnoun") && v_name == "vpl" {
                continue;
            }
            if subj_name == "detnounpl" && v_name == "vsg" {
                continue;
            }
            let mut slots = subj.clone();
            slots.push(r(v.clone()));
            slots.push(r(Adjective));
            slots.push(r(NounPl));
            lexicon.add_pattern_with_purpose(
                &format!("logs_{subj_name}_{v_name}_adj_nounpl"),
                slots,
                s.clone(),
            );

            // The same object with a second adjective ("numerous close
            // connections") and with a trailing PP ("connections in the party").
            let mut stacked = subj.clone();
            stacked.push(r(v.clone()));
            stacked.push(r(Adjective));
            stacked.push(r(Adjective));
            stacked.push(r(NounPl));
            lexicon.add_pattern_with_purpose(
                &format!("logs_{subj_name}_{v_name}_adj2_nounpl"),
                stacked,
                s.clone(),
            );

            let mut with_pp = subj.clone();
            with_pp.push(r(v));
            with_pp.push(r(Adjective));
            with_pp.push(r(NounPl));
            with_pp.push(r(Preposition));
            with_pp.push(r(Determiner));
            with_pp.push(r(NounSg));
            lexicon.add_pattern_with_purpose(
                &format!("logs_{subj_name}_{v_name}_adj_nounpl_pp"),
                with_pp,
                s.clone(),
            );
        }
    }

    // ---- adjective-modified bare SINGULAR (mass) object ---------------------
    // "She drinks cold water.", "He makes fresh bread.", "erupts molten rock
    // and gas" — the twin of the plural family above. "He makes bread." has
    // always validated; with the adjective nothing did. The engine does not
    // judge count vs mass ("He makes car." already passes), so this adds no
    // new kind of acceptance. Found when Lexi's own description of a volcano
    // was refused. Also with a coordinated second noun and a trailing PP.
    for (subj_name, subj) in subjects() {
        for (v_name, v) in [("vsg", VerbSg), ("vpl", VerbPl), ("vpast", VerbPast)] {
            if matches!(subj_name, "proper" | "proper2" | "proper3" | "detnoun") && v_name == "vpl" {
                continue;
            }
            if subj_name == "detnounpl" && v_name == "vsg" {
                continue;
            }
            let tails: Vec<(&str, Vec<Slot>)> = vec![
                ("", vec![]),
                ("_and_sg", vec![r(Conjunction), o(Adjective), r(NounSg)]),
                ("_and_pl", vec![r(Conjunction), o(Adjective), r(NounPl)]),
                ("_pp", vec![r(Preposition), o(Determiner), r(NounSg)]),
            ];
            for (t_name, tail) in tails {
                let mut slots = subj.clone();
                slots.push(r(v.clone()));
                slots.push(r(Adjective));
                slots.push(o(Adjective));
                slots.push(r(NounSg));
                slots.extend(tail);
                lexicon.add_pattern_with_purpose(
                    &format!("logs_{subj_name}_{v_name}_adj_nounsg{t_name}"),
                    slots,
                    s.clone(),
                );
            }
        }
    }

    // ---- let-us hortative with a complement ---------------------------------
    // "Let us develop a kind of dangerous unselfishness.", "Let us keep the
    // issues where they are.", "Secondly, let us keep the issues."
    //
    // The bare form ("Let us go.") already validated; everything the speaker
    // actually said after it did not. The optional leading adverb covers the
    // fronted "Secondly," / "Now,".
    let hortative_tails: Vec<(&str, Vec<Slot>)> = vec![
        ("det_nounpl", vec![r(Determiner), r(NounPl)]),
        ("det_noun", vec![r(Determiner), r(NounSg)]),
        ("det_adj_noun", vec![r(Determiner), r(Adjective), r(NounSg)]),
        // "a kind of dangerous unselfishness"
        ("det_noun_of_adj_noun", vec![
            r(Determiner), r(NounSg), r(Preposition), r(Adjective), r(NounSg),
        ]),
        // "the issues where they are"
        ("det_nounpl_wh_clause", vec![
            r(Determiner), r(NounPl), r(QuestionWord), r(PronounSubj), r(VerbBe),
        ]),
        ("pp", vec![r(Preposition), r(Determiner), r(NounSg)]),
        ("pron_obj", vec![r(PronounObj)]),
    ];
    for (tail_name, tail) in &hortative_tails {
        let mut slots = vec![o(Adverb), r(VerbBase), r(PronounObj), r(VerbBase)];
        slots.extend(tail.iter().cloned());
        lexicon.add_pattern_with_purpose(
            &format!("loghort_let_us_{tail_name}"),
            slots,
            s.clone(),
        );
    }

    // ---- passive with adverbs and an optional by-agent -----------------------
    // "Rodenberg was never publicly confronted by medical associations."
    // The pronoun-subject single-adverb form already validated; a PROPER-NOUN
    // subject and a SECOND adverb each broke it, so both dimensions are opened
    // here rather than guessing which one mattered.
    for (subj_name, subj) in subjects() {
        for (be_name, be) in [("be", VerbBe)] {
            for (agent_name, agent) in [
                ("bare", vec![]),
                ("by_np", vec![r(Preposition), r(NounSg), r(NounPl)]),
                ("by_det_np", vec![r(Preposition), r(Determiner), r(NounSg)]),
                ("by_proper", vec![r(Preposition), r(ProperNoun)]),
            ] {
                let mut slots = subj.clone();
                slots.push(r(be.clone()));
                slots.push(o(Adverb));
                slots.push(o(Adverb));
                slots.push(r(VerbPast));
                slots.extend(agent);
                lexicon.add_pattern_with_purpose(
                    &format!("logpass_{subj_name}_{be_name}_{agent_name}"),
                    slots,
                    s.clone(),
                );
            }
        }
    }

    // ---- partitive with numerals --------------------------------------------
    // "He won 14 of the 19 cases." The quantifier twin ("some of the cases")
    // validated, so what is missing is a NUMBER where the quantifier goes, and
    // a second one inside the partitive's own noun phrase.
    for (subj_name, subj) in subjects() {
        for (v_name, v) in [("vsg", VerbSg), ("vpast", VerbPast)] {
            if subj_name == "detnounpl" && v_name == "vsg" {
                continue;
            }
            for (tail_name, tail) in [
                ("of_det_num_nounpl", vec![
                    r(Preposition), r(Determiner), r(Number), r(NounPl),
                ]),
                ("of_det_nounpl", vec![r(Preposition), r(Determiner), r(NounPl)]),
                ("of_nounpl", vec![r(Preposition), r(NounPl)]),
            ] {
                let mut slots = subj.clone();
                slots.push(r(v.clone()));
                slots.push(r(Number));
                slots.extend(tail);
                lexicon.add_pattern_with_purpose(
                    &format!("logpart_{subj_name}_{v_name}_{tail_name}"),
                    slots,
                    s.clone(),
                );
            }
        }
    }
}
