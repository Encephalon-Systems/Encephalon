// patterns/social_questions.rs - The questions people ask in small talk.
//
// Found by validating Lingua's replies (examples/probe_lingua_triage.rs): every
// one is ordinary English and every one rejected with correct tags, so these
// are missing CONSTRUCTIONS, not tagging bugs. Each frame below was rejected
// together with its plain-noun control ("How did the game go?" passed, "How
// did rowing go?" did not; "What do you enjoy?" passed, "...about music?" did
// not). Subjects are composed noun phrases, so the matcher's agreement walk
// still pairs each operator with its subject; the negative cases are pinned in
// tests/validator_constraints.rs.

use crate::lexicon::{Category, Lexicon, PatternPurpose, Slot, WordType};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    use WordType::*;
    // A main verb after an operator tags VerbBase or VerbPl by word.
    let bases = [VerbBase, VerbPl];
    // An object: a composed noun phrase, or an object pronoun ("enjoy it").
    let objects: [fn() -> Slot; 2] = [|| Slot::sub(Category::NounPhrase), || r(PronounObj)];
    // A subject: one noun phrase, or two coordinated ("you and Ada").
    let subjects: [fn() -> Vec<Slot>; 2] = [
        || vec![Slot::sub(Category::NounPhrase)],
        || vec![Slot::sub(Category::NounPhrase), r(Conjunction), Slot::sub(Category::NounPhrase)],
    ];
    // The do-operator: do (VerbPl), does (VerbSg), did (VerbPast).
    let operators = [VerbPl, VerbSg, VerbPast];

    let mut frames: Vec<(String, Vec<Slot>)> = Vec::new();
    let mut add = |name: String, slots: Vec<Slot>| frames.push((name, slots));

    for (si, subj) in subjects.iter().enumerate() {
        for (oi, op) in operators.iter().enumerate() {
            // A coordinated subject is plural, so "does" cannot front it:
            // "Does you and Ada like it?" is the error, not a frame.
            if si == 1 && *op == VerbSg {
                continue;
            }
            for (vi, v) in bases.iter().enumerate() {
                let tag = format!("{si}{oi}{vi}");
                // How did rowing go? / What do you and Ada like?
                add(format!("soc_wh_do_v_{tag}"),
                    [vec![r(QuestionWord), Slot::opt(Adverb), r(op.clone())], subj(), vec![r(v.clone())]].concat());
                // Does music help? — the yes/no twin had no frame; only
                // "Does THE music help?" passed, through a determiner frame.
                add(format!("soc_do_v_bare_{tag}"),
                    [vec![r(op.clone())], subj(), vec![r(v.clone())]].concat());
                // What do you like to cook? / Where did she want to go? — the
                // wh-word is the infinitive's object or adjunct (Eternity's
                // port found it: "Do you like to cook?" passed, this did not).
                for (wi, w) in bases.iter().enumerate() {
                    add(format!("soc_wh_do_v_to_v_{tag}{wi}"),
                        [vec![r(QuestionWord), Slot::opt(Adverb), r(op.clone())], subj(),
                         vec![r(v.clone()), r(Preposition), r(w.clone())]].concat());
                }
                // Did he stop running? / Why did he stop eating lunch? — an
                // -ing complement ("He stopped running." always passed).
                for (wi, wh) in [vec![], vec![r(QuestionWord), Slot::opt(Adverb)]].into_iter().enumerate() {
                    let pre = if wi == 0 { "soc_do_v_ing" } else { "soc_wh_do_v_ing" };
                    add(format!("{pre}_{tag}"),
                        [wh.clone(), vec![r(op.clone())], subj(), vec![r(v.clone()), r(VerbIng)]].concat());
                    add(format!("{pre}_obj_{tag}"),
                        [wh, vec![r(op.clone())], subj(), vec![r(v.clone()), r(VerbIng), Slot::sub(Category::NounPhrase)]].concat());
                }
                for (bi, obj) in objects.iter().enumerate() {
                    // Did you and Ada enjoy it?
                    add(format!("soc_do_v_obj_{tag}{bi}"),
                        [vec![r(op.clone())], subj(), vec![r(v.clone()), obj()]].concat());
                    // How often do you practice music?
                    add(format!("soc_wh_do_v_obj_{tag}{bi}"),
                        [vec![r(QuestionWord), Slot::opt(Adverb), r(op.clone())], subj(), vec![r(v.clone()), obj()]].concat());
                    // Does it take long? / Does it look good? / Why did he seem sad?
                    if bi == 0 {
                        add(format!("soc_do_v_adj_{tag}"),
                            [vec![r(op.clone())], subj(), vec![r(v.clone()), r(Adjective)]].concat());
                        add(format!("soc_wh_do_v_adj_{tag}"),
                            [vec![r(QuestionWord), Slot::opt(Adverb), r(op.clone())], subj(), vec![r(v.clone()), r(Adjective)]].concat());
                    }
                    // Who did Bill give the apple to? / What did you put it in?
                    // (a stranded preposition AFTER the object)
                    add(format!("soc_wh_do_v_strand_{tag}{bi}"),
                        [vec![r(QuestionWord), Slot::opt(Adverb), r(op.clone())], subj(),
                         vec![r(v.clone()), obj(), r(Preposition)]].concat());
                    if bi == 1 {
                        // `it`/`you` tag PronounSubj after a verb.
                        add(format!("soc_wh_do_v_strand_it_{tag}"),
                            [vec![r(QuestionWord), Slot::opt(Adverb), r(op.clone())], subj(),
                             vec![r(v.clone()), r(PronounSubj), r(Preposition)]].concat());
                    }
                    // What do you enjoy about music?
                    add(format!("soc_wh_do_v_pp_{tag}{bi}"),
                        [vec![r(QuestionWord), r(op.clone())], subj(), vec![r(v.clone()), r(Preposition), obj()]].concat());
                }
            }
        }
        for (vi, v) in bases.iter().enumerate() {
            // Would you rather stay? / What would you rather do?
            add(format!("soc_modal_rather_{si}{vi}"),
                [vec![Slot::opt(QuestionWord), r(Auxiliary)], subj(), vec![r(Adverb), r(v.clone())]].concat());
            for (wi, w) in bases.iter().enumerate() {
                // What would you like to do?
                add(format!("soc_wh_modal_v_to_v_{si}{vi}{wi}"),
                    [vec![r(QuestionWord), r(Auxiliary)], subj(), vec![r(v.clone()), r(Preposition), r(w.clone())]].concat());
                for (bi, obj) in objects.iter().enumerate() {
                    // Would you like to take a break?
                    add(format!("soc_modal_v_to_v_obj_{si}{vi}{wi}{bi}"),
                        [vec![r(Auxiliary)], subj(), vec![r(v.clone()), r(Preposition), r(w.clone()), obj()]].concat());
                }
            }
        }
        // Did he go eat? / Will you come see it? / Did you help clean?
        // go/come/help + a bare verb, the one English shape with two bare
        // verbs side by side. `licensed` requires one of the three.
        let vv_tails: [fn() -> Vec<Slot>; 3] = [
            || vec![r(VerbBase), r(VerbBase)],
            || vec![r(VerbBase), r(VerbBase), Slot::sub(Category::NounPhrase)],
            || vec![r(VerbBase), r(VerbBase), r(PronounObj)],
        ];
        for (ti, tail) in vv_tails.iter().enumerate() {
            for (oi, op) in operators.iter().enumerate() {
                if si == 1 && *op == VerbSg {
                    continue;
                }
                add(format!("soc_do_vv_{si}{oi}{ti}"),
                    [vec![r(op.clone())], subj(), tail()].concat());
                add(format!("soc_wh_do_vv_{si}{oi}{ti}"),
                    [vec![r(QuestionWord), Slot::opt(Adverb), r(op.clone())], subj(), tail()].concat());
            }
            add(format!("soc_modal_vv_{si}{ti}"),
                [vec![Slot::opt(QuestionWord), r(Auxiliary)], subj(), tail()].concat());
        }
        for (vi, v) in bases.iter().enumerate() {
            // Where will John go? / Will the boy eat it? (a modal question with
            // a NOUN-PHRASE subject; only pronoun-subject ones existed)
            add(format!("soc_modalq_{si}{vi}"),
                [vec![Slot::opt(QuestionWord), r(Auxiliary)], subj(), vec![r(v.clone())]].concat());
            for (bi, obj) in objects.iter().enumerate() {
                add(format!("soc_modalq_obj_{si}{vi}{bi}"),
                    [vec![Slot::opt(QuestionWord), r(Auxiliary)], subj(), vec![r(v.clone()), obj()]].concat());
            }
            // Is it going to rain? / Was he going to leave the house?
            add(format!("soc_be_going_{si}{vi}"),
                [vec![Slot::opt(QuestionWord), r(VerbBe)], subj(), vec![r(VerbIng), r(Preposition), r(v.clone())]].concat());
            for (bi, obj) in objects.iter().enumerate() {
                add(format!("soc_be_going_obj_{si}{vi}{bi}"),
                    [vec![Slot::opt(QuestionWord), r(VerbBe)], subj(),
                     vec![r(VerbIng), r(Preposition), r(v.clone()), obj()]].concat());
            }
            // Does she have a library card? (a noun-noun compound object)
            for (oi, op) in operators.iter().enumerate() {
                if si == 1 && *op == VerbSg {
                    continue;
                }
                for (ni, n) in [NounSg, NounPl].iter().enumerate() {
                    let cmp = || vec![r(v.clone()), r(Determiner), r(NounSg), r(n.clone())];
                    add(format!("soc_do_v_obj_cmp_{si}{oi}{vi}{ni}"), [vec![r(op.clone())], subj(), cmp()].concat());
                    add(format!("soc_wh_do_v_obj_cmp_{si}{oi}{vi}{ni}"),
                        [vec![r(QuestionWord), Slot::opt(Adverb), r(op.clone())], subj(), cmp()].concat());
                }
            }
        }
        // Has he gone? / Where has John gone? / Had the dog eaten it? — the
        // inverted PERFECT, which had no frame with a noun-phrase subject (and
        // none at all for "Has he gone?", whose bare twin "Has he go?" rode
        // the do-frames until `check_perfect_operator_bare`).
        for (oi, op) in operators.iter().enumerate() {
            if si == 1 && *op == VerbSg {
                continue;
            }
            // (an adverb may sit before the participle: "Has he NOT left?",
            // "Have you EVER seen it?")
            for (wi, opener) in [vec![r(op.clone())], vec![r(QuestionWord), Slot::opt(Adverb), r(op.clone())]]
                .into_iter()
                .enumerate()
            {
                add(format!("soc_perf_{si}{oi}{wi}"),
                    [opener.clone(), subj(), vec![Slot::opt(Adverb), r(VerbPast)]].concat());
                for (bi, obj) in objects.iter().enumerate() {
                    add(format!("soc_perf_obj_{si}{oi}{wi}{bi}"),
                        [opener.clone(), subj(), vec![Slot::opt(Adverb), r(VerbPast), obj()]].concat());
                }
            }
            // How long have you played? / How long have you been here?
            // ("long" tags Adjective, so the wh-adverb opener above missed it.)
            let how = || vec![r(QuestionWord), r(Adjective), r(op.clone())];
            add(format!("soc_perfhow_{si}{oi}"), [how(), subj(), vec![Slot::opt(Adverb), r(VerbPast)]].concat());
            add(format!("soc_perfhow_adv_{si}{oi}"), [how(), subj(), vec![r(VerbPast), r(Adverb)]].concat());
            for (bi, obj) in objects.iter().enumerate() {
                add(format!("soc_perfhow_obj_{si}{oi}{bi}"),
                    [how(), subj(), vec![Slot::opt(Adverb), r(VerbPast), obj()]].concat());
            }
            // Have you been playing (the piano)? / How long has she been reading?
            // (The how-opener frames are "soc_perfhowprog_": `licensed`
            // checks their degree word like the other "soc_perfhow" frames.)
            for (wi, opener) in [vec![r(op.clone())], vec![r(QuestionWord), Slot::opt(Adverb), r(op.clone())], how()]
                .into_iter()
                .enumerate()
            {
                let prefix = if wi == 2 { "soc_perfhowprog" } else { "soc_perfprog" };
                add(format!("{prefix}_{si}{oi}{wi}"),
                    [opener.clone(), subj(), vec![r(VerbPast), r(VerbIng)]].concat());
                for (bi, obj) in objects.iter().enumerate() {
                    add(format!("{prefix}_obj_{si}{oi}{wi}{bi}"),
                        [opener.clone(), subj(), vec![r(VerbPast), r(VerbIng), obj()]].concat());
                }
            }
        }
        // Was Ella awake and happy? / Was Ella awake and full of energy?
        add(format!("soc_be_adj_and_{si}"),
            [vec![r(VerbBe)], subj(), vec![r(Adjective), r(Conjunction), r(Adjective)]].concat());
        add(format!("soc_be_adj_and_pp_{si}"),
            [vec![r(VerbBe)], subj(),
             vec![r(Adjective), r(Conjunction), r(Adjective), r(Preposition), Slot::sub(Category::NounPhrase)]].concat());
        // What is Daniel carrying? / What are the children eating?
        // (only the PRONOUN-subject progressive question existed)
        add(format!("soc_wh_be_ing_{si}"),
            [vec![r(QuestionWord), r(VerbBe)], subj(), vec![r(VerbIng)]].concat());
        // A wh-PHRASE opener: which/what/whose + noun, or how many/much +
        // noun ("many"/"much" tag Determiner). `licensed` checks the words.
        for (ni, n) in [NounSg, NounPl].iter().enumerate() {
            let whp = || vec![r(QuestionWord), Slot::opt(Determiner), r(n.clone())];
            // How many objects is Daniel carrying? / Which book is she reading?
            add(format!("soc_whn_be_ing_{si}{ni}"),
                [whp(), vec![r(VerbBe)], subj(), vec![r(VerbIng)]].concat());
            // How many marbles does Max have? / Which book did the boy read?
            for (oi, op) in operators.iter().enumerate() {
                if si == 1 && *op == VerbSg {
                    continue;
                }
                for (vi, v) in bases.iter().enumerate() {
                    add(format!("soc_whn_do_v_{si}{ni}{oi}{vi}"),
                        [whp(), vec![r(op.clone())], subj(), vec![r(v.clone())]].concat());
                }
            }
        }
        // What are you talking about?   (stranded preposition after a progressive)
        add(format!("soc_wh_be_ing_stranded_{si}"),
            [vec![r(QuestionWord), r(VerbBe)], subj(), vec![r(VerbIng), r(Preposition)]].concat());
    }

    // What kind of music do you like? / Which book about cats did she want?
    // A wh-noun with a prepositional phrase, then do-support. The subject is
    // a PRONOUN: the operator then sits where the generator writes a do-form
    // (before pronoun + bare verb), and `licensed` checks that word.
    for (ni, n) in [NounSg, NounPl].iter().enumerate() {
        for (mi, m) in [NounSg, NounPl].iter().enumerate() {
            for (oi, op) in operators.iter().enumerate() {
                for (vi, v) in bases.iter().enumerate() {
                    add(format!("soc_whn_pp_do_v_{ni}{mi}{oi}{vi}"),
                        vec![r(QuestionWord), r(n.clone()), r(Preposition), r(m.clone()),
                             r(op.clone()), r(PronounSubj), r(v.clone())]);
                }
            }
        }
    }

    // Who is tall? / Who is the tallest? / Which box is the lightest?
    // A wh-SUBJECT copular question with an adjectival predicate; the
    // superlative takes `the`. Agreement for the wh + noun frames is judged by
    // the matcher's walk and the inverted-copula check, not by the slots.
    add("soc_wh_be_adj".into(), vec![r(QuestionWord), r(VerbBe), r(Adjective)]);
    add("soc_wh_be_the_adj".into(), vec![r(QuestionWord), r(VerbBe), r(Determiner), r(Adjective)]);
    for (ni, n) in [NounSg, NounPl].iter().enumerate() {
        let whp = || vec![r(QuestionWord), Slot::opt(Determiner), r(n.clone()), r(VerbBe)];
        // How many seats are empty? / Which box is the lightest?
        add(format!("soc_whn_be_adj_{ni}"), [whp(), vec![r(Adjective)]].concat());
        add(format!("soc_whn_be_the_adj_{ni}"), [whp(), vec![r(Determiner), r(Adjective)]].concat());
        // How many dogs are there? / How many slices are left?
        add(format!("soc_whn_be_adv_{ni}"), [whp(), vec![r(Adverb)]].concat());
        add(format!("soc_whn_be_past_{ni}"), [whp(), vec![r(VerbPast)]].concat());
    }

    // What have you been up to (lately)? / What has she been up to? —
    // `licensed` checks "been up to" and that the operator agrees with the
    // pronoun.
    for (oi, op) in operators.iter().enumerate() {
        let frame = vec![r(QuestionWord), r(op.clone()), r(PronounSubj), r(VerbPast), r(Adverb), r(Preposition)];
        add(format!("soc_upto_{oi}"), frame.clone());
        add(format!("soc_upto_adv_{oi}"), [frame, vec![r(Adverb)]].concat());
    }
    // What's up? — the greeting question; `licensed` takes only "up".
    add("soc_wh_be_up".into(), vec![r(QuestionWord), r(VerbBe), r(Adverb)]);
    // What is going on? / Who is coming in? — a wh-SUBJECT progressive with a
    // particle; `licensed` checks the particle.
    add("soc_wbe_ing_prt".into(), vec![r(QuestionWord), r(VerbBe), r(VerbIng), r(Preposition)]);

    // What is the passage (mostly) about? — a stranded preposition after a
    // be + noun-phrase question.
    add("soc_wh_be_strand".into(),
        vec![r(QuestionWord), r(VerbBe), Slot::sub(Category::NounPhrase), Slot::opt(Adverb), r(Preposition)]);
    // Are all (of) the apples red? — a quantifier before the subject.
    add("soc_be_quant_adj".into(),
        vec![r(VerbBe), r(Determiner), Slot::sub(Category::NounPhrase), r(Adjective)]);
    add("soc_be_quant_of_adj".into(),
        vec![r(VerbBe), r(Determiner), r(Preposition), Slot::sub(Category::NounPhrase), r(Adjective)]);
    // Is the box of chocolates big? (and, through the adjunct peel, "…bigger
    // than the box?") — a subject with a PP. It used to validate only by the
    // peel misreading "of chocolates bigger" as the PP.
    add("soc_be_pps_adj".into(),
        vec![r(VerbBe), Slot::sub(Category::NounPhrase), r(Preposition), Slot::sub(Category::NounPhrase), r(Adjective)]);
    // Does the box of chocolates fit (in the box)? — a subject with a PP.
    for (oi, op) in operators.iter().enumerate() {
        for (vi, v) in bases.iter().enumerate() {
            let pps = || vec![Slot::sub(Category::NounPhrase), r(Preposition), Slot::sub(Category::NounPhrase), r(v.clone())];
            add(format!("soc_do_pps_{oi}{vi}"), [vec![r(op.clone())], pps()].concat());
            add(format!("soc_wh_do_pps_{oi}{vi}"),
                [vec![r(QuestionWord), Slot::opt(Adverb), r(op.clone())], pps()].concat());
        }
    }
    // Wh-SUBJECT questions: Who understood fractions? / Who wanted to go? /
    // Who did not come? / Who did not understand fractions?
    for (ti, t) in [VerbPast, VerbSg].iter().enumerate() {
        for (bi, obj) in objects.iter().enumerate() {
            add(format!("soc_whsubj_v_obj_{ti}{bi}"), vec![r(QuestionWord), r(t.clone()), obj()]);
        }
        for (vi, v) in bases.iter().enumerate() {
            add(format!("soc_whsubj_to_{ti}{vi}"), vec![r(QuestionWord), r(t.clone()), r(Preposition), r(v.clone())]);
            add(format!("soc_whsubj_not_{ti}{vi}"), vec![r(QuestionWord), r(t.clone()), r(Adverb), r(v.clone())]);
            for (bi, obj) in objects.iter().enumerate() {
                add(format!("soc_whsubj_to_obj_{ti}{vi}{bi}"),
                    vec![r(QuestionWord), r(t.clone()), r(Preposition), r(v.clone()), obj()]);
                add(format!("soc_whsubj_not_obj_{ti}{vi}{bi}"),
                    vec![r(QuestionWord), r(t.clone()), r(Adverb), r(v.clone()), obj()]);
            }
        }
    }

    // What made you happy? / What made you leave? / What made you want to try it?
    // Wh-subject + causative + object pronoun + complement.
    add("soc_wh_made_adj".into(), vec![r(QuestionWord), r(VerbPast), r(PronounObj), r(Adjective)]);
    for (vi, v) in bases.iter().enumerate() {
        add(format!("soc_wh_made_v_{vi}"), vec![r(QuestionWord), r(VerbPast), r(PronounObj), r(v.clone())]);
        for (bi, obj) in objects.iter().enumerate() {
            add(format!("soc_wh_made_v_obj_{vi}{bi}"),
                vec![r(QuestionWord), r(VerbPast), r(PronounObj), r(v.clone()), obj()]);
            for (wi, w) in bases.iter().enumerate() {
                // (bi is only the object's kind, so the objectless frames are
                // added once, beside its first.)
                if bi == 0 {
                    // What made you decide to go? / ...to go sailing?
                    add(format!("soc_wh_made_v_to_v_{vi}{wi}"),
                        vec![r(QuestionWord), r(VerbPast), r(PronounObj), r(v.clone()), r(Preposition), r(w.clone())]);
                    add(format!("soc_wh_made_v_to_v_ing_{vi}{wi}"),
                        vec![r(QuestionWord), r(VerbPast), r(PronounObj), r(v.clone()), r(Preposition), r(w.clone()), r(VerbIng)]);
                }
                add(format!("soc_wh_made_v_to_v_obj_{vi}{wi}{bi}"),
                    vec![r(QuestionWord), r(VerbPast), r(PronounObj), r(v.clone()), r(Preposition), r(w.clone()), obj()]);
            }
        }
    }

    for (name, slots) in frames {
        lexicon.add_pattern_with_purpose(&name, slots, PatternPurpose::Question);
    }
}

const DO_FORMS: [&str; 3] = ["do", "does", "did"];
const MODALS: [&str; 9] = ["can", "could", "will", "would", "should", "may", "might", "must", "shall"];
const CAUSATIVES: [&str; 5] = ["make", "makes", "made", "let", "lets"];

/// Whether a match of one of these frames is licensed by its WORDS, not just
/// its tags. A slot can only name a part of speech, so the operator slot of a
/// do-frame accepts any finite verb ("What wanted they like about music?",
/// "What liked you eat?" both validated) and the causative slot any past verb.
/// `Lexicon::match_question_pattern` drops a match this refuses, the same way
/// it already checks the modal frames lexically. Names outside this module
/// pass untouched.
pub(crate) fn licensed(name: &str, words: &[String]) -> bool {
    let is = |i: usize, set: &[&str]| {
        words.get(i).is_some_and(|w| set.iter().any(|s| w.eq_ignore_ascii_case(s)))
    };
    let has = |w: &str| words.iter().any(|x| x.eq_ignore_ascii_case(w));
    // go/come/help must be FOLLOWED by something — the bare verb it takes —
    // or "Will he see go?" passes on the word merely being present.
    let serial = || {
        words.iter().enumerate().any(|(j, w)| {
            ["go", "come", "help"].iter().any(|v| w.eq_ignore_ascii_case(v)) && j + 1 < words.len()
        })
    };
    // which/what/whose + noun, or how + many/much + noun: the opener's
    // optional Determiner slot is filled exactly when the second word is
    // many/much, so "how" never fronts a bare noun and "which" never a
    // determiner.
    let wh_phrase = || {
        (is(0, &["which", "what", "whose"])
            && !is(1, &["many", "much", "the", "a", "an", "this", "that", "these", "those",
                "my", "your", "his", "her", "its", "our", "their"]))
            || (is(0, &["how"]) && is(1, &["many", "much"]))
    };
    // "the" + adjective as a predicate heads a SUPERLATIVE ("Who is the
    // tallest?"); "What is the big?" is not English.
    let superlative = || {
        words.last().is_some_and(|w| {
            w.ends_with("est") || ["best", "worst", "first", "last", "most", "least"].contains(&w.as_str())
        })
    };
    const QUANTS: [&str; 10] = ["all", "both", "some", "any", "none", "most", "many", "few", "several", "each"];
    let nominative = |w: &str| ["i", "he", "she", "we", "they"].contains(&w);
    if name.starts_with("inv_cond_had_") {
        // inverted_conditional.rs names "had" by TAG (VerbPast), so "Wanted
        // he gone?" rode the "Had he gone…" inversion. Its words are
        // checked here, with this module's, because the matchers consult
        // this one function.
        is(0, &["had"])
    } else if name.starts_with("soc_whsubj_") {
        // Only who/what can be the subject ("Where understood fractions?"),
        // and an object is never nominative ("Who saw he?").
        is(0, &["who", "what"])
            && !words.iter().skip(2).any(|w| nominative(w))
            && (!name.starts_with("soc_whsubj_to_") || is(2, &["to"]))
            && (!name.starts_with("soc_whsubj_not_") || (is(1, &["does", "did"]) && is(2, &["not"])))
    } else if name.starts_with("imper_donot_") || name.starts_with("imperative_neg_dont_") {
        // imperative_expanded.rs / imperative.rs: a NEGATIVE imperative opens
        // with "do not" ("don't" expands to it). By tag alone the frame is any
        // verb + adverb + verb, so "Run quickly eat the cake." and "Sing loudly
        // dance." validated.
        is(0, &["do"]) && is(1, &["not"])
    } else if name.starts_with("imper_do_") {
        // The emphatic imperative opens with "do" ("Do sit down").
        is(0, &["do"])
    } else if name.starts_with("neg_st_") {
        // negated_statements.rs: do/does/did directly followed by "not".
        words.windows(2).any(|w| DO_FORMS.iter().any(|d| w[0].eq_ignore_ascii_case(d)) && w[1].eq_ignore_ascii_case("not"))
    } else if name.starts_with("perf_st_") {
        // perfect_statements.rs: has/have/had(/having) before a participle,
        // directly or across one word (not, never, just…).
        let participle = |j: usize| {
            words.get(j).is_some_and(|w| w.ends_with("ed") || crate::lexicon::is_irregular_participle(w))
        };
        words.iter().enumerate().any(|(i, w)| {
            ["has", "have", "had"].iter().any(|h| w.eq_ignore_ascii_case(h))
                && (participle(i + 1) || participle(i + 2))
        })
    } else if name.starts_with("soc_perfhow") || name.starts_with("soc_perfprog_") {
        // has/have/had in operator position: first or after a wh-word (and
        // its adverb), or — for the "soc_perfhow" frames — after "how" + a
        // degree word ("how LONG have…"). A progressive needs "been" + -ing.
        let k = words.iter().position(|w| ["has", "have", "had"].iter().any(|h| w.eq_ignore_ascii_case(h)));
        let operator = if name.starts_with("soc_perfhow") {
            is(0, &["how"]) && is(1, &["long", "often", "far", "much"]) && k == Some(2)
        } else {
            k.is_some_and(|k| k == 0 || (k <= 2 && is(0, &["who", "what", "where", "when", "why", "how", "which"])))
        };
        operator
            && (!name.contains("prog_")
                || words.windows(2).any(|w| w[0].eq_ignore_ascii_case("been") && w[1].ends_with("ing")))
    } else if name.starts_with("soc_perf_") {
        // has/have/had in operator position: first, or after the wh-word
        // and its adverb ("how often HAS he…").
        let k = words.iter().position(|w| ["has", "have", "had"].iter().any(|h| w.eq_ignore_ascii_case(h)));
        k.is_some_and(|k| k == 0 || (k <= 2 && is(0, &["who", "what", "where", "when", "why", "how", "which"])))
    } else if name.starts_with("soc_modalq_") {
        is(0, &MODALS) || is(1, &MODALS)
    } else if name.starts_with("soc_be_going_") {
        words.windows(2).any(|w| w[0] == "going" && w[1] == "to")
    } else if name.starts_with("soc_be_quant_") {
        is(1, &QUANTS) && (!name.starts_with("soc_be_quant_of_") || is(2, &["of"]))
    } else if name.starts_with("soc_do_pps_") {
        is(0, &DO_FORMS)
    } else if name.starts_with("soc_wh_do_pps_") {
        is(1, &DO_FORMS) || is(2, &DO_FORMS)
    } else if name.starts_with("soc_whn_") {
        wh_phrase()
            && (!name.starts_with("soc_whn_be_the_adj_") || superlative())
            && (!name.starts_with("soc_whn_do_v_") || words.iter().take(4).any(|w| DO_FORMS.contains(&w.as_str())))
            && (!name.starts_with("soc_whn_pp_do_v_") || is(4, &DO_FORMS))
    } else if name.starts_with("soc_wh_be_the_adj") {
        superlative()
    } else if name.starts_with("soc_do_vv_") {
        is(0, &DO_FORMS) && serial()
    } else if name.starts_with("soc_wh_do_vv_") {
        (is(1, &DO_FORMS) || is(2, &DO_FORMS)) && serial()
    } else if name.starts_with("soc_modal_vv_") {
        (is(0, &MODALS) || is(1, &MODALS)) && serial()
    } else if name.starts_with("soc_wh_made_") {
        // What made you leave? (and the infinitive's "to")
        is(1, &CAUSATIVES) && (!name.starts_with("soc_wh_made_v_to_v") || has("to"))
    } else if name.starts_with("soc_upto_") {
        // What have you been up to? — the perfect operator agrees with its
        // pronoun ("What has you been up to?" is the error), then "been up to".
        let agrees = match words.get(1).map(String::as_str) {
            Some("have") => is(2, &["i", "you", "we", "they"]),
            Some("has") => is(2, &["he", "she", "it"]),
            Some("had") => true,
            _ => false,
        };
        is(0, &["what", "who"]) && agrees && is(3, &["been"]) && is(4, &["up"]) && is(5, &["to"])
    } else if name.starts_with("soc_do_v_obj_")
        || name.starts_with("soc_do_v_adj_")
        // Defence in depth for the bare/-ing frames: check_lexical_operator
        // already rejects a fronted non-operator ("Wanted he stop running?"),
        // so stubbing these two lines leaks nothing today.
        || name.starts_with("soc_do_v_bare_")
        || name.starts_with("soc_do_v_ing")
    {
        // Did you and Ada enjoy it?
        is(0, &DO_FORMS)
    } else if name.starts_with("soc_wh_do_v_strand_") {
        // The object before the stranded preposition is never nominative:
        // "Who did he give THEY to?" is the case error.
        let n = words.len();
        (is(1, &DO_FORMS) || is(2, &DO_FORMS))
            && !(n >= 2 && ["i", "he", "she", "we", "they"].contains(&words[n - 2].as_str()))
    } else if name.starts_with("soc_wh_do_v_to_v_") {
        // What do you like to cook? (a do-operator, and the infinitive's "to")
        (is(1, &DO_FORMS) || is(2, &DO_FORMS)) && has("to")
    } else if name == "soc_wh_be_up" {
        // What's up? and nothing else: "How is quickly?" is not English.
        is(0, &["what"]) && words.last().is_some_and(|w| w == "up")
    } else if name == "soc_wbe_ing_prt" {
        // What is going on? — only who/what as subject, and a real particle
        // ("What is going at?" is not English).
        is(0, &["what", "who"])
            && words.last().is_some_and(|w| ["on", "in", "up", "out", "over", "down", "off", "back", "around"].contains(&w.as_str()))
    } else if name.starts_with("soc_wh_do_v_") {
        // (also soc_wh_do_v_adj_)
        // How did rowing go? / How OFTEN do you practice? (optional adverb)
        is(1, &DO_FORMS) || is(2, &DO_FORMS)
    } else if name.starts_with("soc_modal_rather_") {
        // Would you rather stay? / What would you rather do? Any adverb is
        // English here ("Will you quickly check?"), so only the modal is
        // checked — requiring "rather" left the coordinated-subject frames
        // with no instance the generator could build.
        is(0, &MODALS) || is(1, &MODALS)
    } else if name.starts_with("soc_wh_modal_v_to_v_") {
        // What would you like to do?
        is(1, &MODALS) && has("to")
    } else if name.starts_with("soc_modal_v_to_v_") {
        // Would you like to take a break?
        is(0, &MODALS) && has("to")
    } else if name == "q_what_are_pronoun" {
        // (patterns/questions/wh_questions.rs) An ELLIPTICAL do-question:
        // "I like rowing." — "Why do you?" The operator is a do-form and the
        // wh-word an adjunct; what/who/which need the object the ellipsis
        // took ("What do you?"), and a lexical verb cannot invert ("Why eat
        // they?"). A be-form tags VerbBe and is matched elsewhere.
        is(0, &["why", "where", "when"]) && is(1, &DO_FORMS)
    } else {
        true
    }
}
