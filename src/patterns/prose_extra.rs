// patterns/prose_extra.rs - High-frequency expository-prose shapes that the
// corpus reader kept rejecting: noun-phrase section titles, measure predicates,
// coordinated passive predicates, and clauses with two trailing prepositional
// phrases.
//
// These were the most common residual rejects in a frequency scan of the
// `history_files/` Markdown corpus (see examples/prose_freq.rs):
//
//   * Section headings are verbless noun phrases: "Conversion and the Nation of
//     Islam", "The Brotherhood of Sleeping Car Porters", "Freedom and a Mother's
//     Fight in Court". They are coordinated and/or PP-postmodified NPs with no
//     finite verb, so no sentence pattern could match. Registered as Fragments,
//     gated to require either a coordination or a PP so a bare "the cat" stays
//     invalid.
//   * Measure predicates: "He was approximately 77 years old" — copula + (adverb)
//     + number + plural measure noun + predicate adjective.
//   * Coordinated passive predicates: "he was convicted of burglary and sentenced
//     to prison" — be + past participle (+PP) and past participle (+PP).
//   * Two trailing PPs: "King won the prize in 1964 among several honors".
//
// Past/copular cores only, so the agreement walk imposes no extra gating.

use crate::lexicon::{Lexicon, WordType, Slot, PatternPurpose};
use super::{r, o};

pub fn load(lexicon: &mut Lexicon) {
    use WordType::*;
    let sent = PatternPurpose::Sentence;
    let frag = PatternPurpose::Fragment;

    let nouns: &[(&str, WordType)] = &[("sg", NounSg), ("pl", NounPl)];

    // A noun phrase: (det) (adverb) (adj) noun. The optional adverb covers
    // pre-adjectival "later"/"earlier"/"deeply" that the tagger keeps as Adverb
    // ("Later Years", "the deeply religious woman").
    let np = |slots: &mut Vec<Slot>, head: WordType| {
        slots.push(o(Determiner));
        slots.push(o(Adverb));
        slots.push(o(Adjective));
        slots.push(r(head));
    };
    // A prepositional postmodifier: prep (det) (adj) noun.
    let pp = |slots: &mut Vec<Slot>, head: WordType| {
        slots.push(r(Preposition));
        slots.push(o(Determiner));
        slots.push(o(Adjective));
        slots.push(r(head));
    };

    // --- 1. Noun-phrase section titles (Fragment) --------------------------
    // Coordinated NPs, optionally with a trailing PP, and PP-postmodified NPs.
    for (h1l, h1) in nouns {
        for (h2l, h2) in nouns {
            // NP and NP
            let mut s = Vec::new();
            np(&mut s, h1.clone());
            s.push(r(Conjunction));
            np(&mut s, h2.clone());
            lexicon.add_pattern_with_purpose(
                &format!("ptitle_{h1l}_and_{h2l}"), s.clone(), frag.clone());

            // NP and NP + PP  ("Freedom and a Mother's Fight in Court")
            let mut s_pp = s.clone();
            pp(&mut s_pp, NounSg);
            lexicon.add_pattern_with_purpose(
                &format!("ptitle_{h1l}_and_{h2l}_pp"), s_pp, frag.clone());
        }

        // NP + PP  ("The Brotherhood of Sleeping Car Porters", "Speech at the March")
        let mut s = Vec::new();
        np(&mut s, h1.clone());
        pp(&mut s, NounSg);
        lexicon.add_pattern_with_purpose(
            &format!("ptitle_{h1l}_pp"), s, frag.clone());

        // NP + PP whose object is a proper noun ("Speech on Washington")
        let mut s_pn = Vec::new();
        np(&mut s_pn, h1.clone());
        s_pn.push(r(Preposition));
        s_pn.push(o(Determiner));
        s_pn.push(r(ProperNoun));
        lexicon.add_pattern_with_purpose(
            &format!("ptitle_{h1l}_pppn"), s_pn, frag.clone());
    }

    // --- 2. Measure predicate (Sentence) -----------------------------------
    // subject + be + (adverb) + number + plural measure noun + adjective.
    let subjects: &[(&str, &[WordType])] = &[
        ("pro", &[PronounSubj]),
        ("name", &[ProperNoun]),
        ("nsg", &[NounSg]),
        ("detn", &[Determiner, NounSg]),
        ("detnp", &[Determiner, NounPl]),
        ("nounpl", &[NounPl]),
    ];
    for (sl, ss) in subjects {
        let mut s: Vec<Slot> = ss.iter().map(|t| r(t.clone())).collect();
        s.push(r(VerbBe));
        s.push(o(Adverb));
        s.push(r(Number));
        s.push(r(NounPl));
        s.push(r(Adjective));
        lexicon.add_pattern_with_purpose(&format!("pmeasure_{sl}"), s, sent.clone());
    }

    // --- 3. Coordinated passive predicate (Sentence) -----------------------
    // subject + be + past-participle + (PP) + and + past-participle + (PP).
    //   "he was convicted of burglary and sentenced to prison"
    //   "co-conspirators were tried and hanged"
    for (sl, ss) in subjects {
        let mut s: Vec<Slot> = ss.iter().map(|t| r(t.clone())).collect();
        s.push(r(VerbBe));
        s.push(o(Adverb));        // "were later tried and hanged"
        s.push(r(VerbPast));
        pp_opt(&mut s);           // optional first PP
        s.push(r(Conjunction));
        s.push(r(VerbPast));
        pp_opt(&mut s);           // optional second PP
        lexicon.add_pattern_with_purpose(&format!("ppasscoord_{sl}"), s, sent.clone());
    }

    // --- 3b. Bare transitive S+V+O for proper-noun & bare-noun subjects -----
    // The base transitive frames cover "Mary saw a dog" (proper-noun subject +
    // determined singular object) but not a plural or bare object ("Lincoln
    // freed the slaves", "Mary studied medicine") — biography's bread and
    // butter. prose_frames requires a trailing PP, so a bare clause fell
    // through. Fill {proper-noun, bare singular/plural noun} subject + past verb
    // + object NP (determiner and adjective optional), object number both ways
    // and a proper-noun object ("Douglass met Lincoln"). Past tense only.
    // An optional pre-verbal adverb covers "She later founded a school",
    // "Lincoln quickly freed the slaves", "She often visited the prison".
    let bare_subjects: &[(&str, &[WordType])] = &[
        ("pro", &[PronounSubj]),
        ("name", &[ProperNoun]),
        ("nsg", &[NounSg]),
        ("npl", &[NounPl]),
        ("detn", &[Determiner, NounSg]),
        ("detnp", &[Determiner, NounPl]),
    ];
    for (sl, ss) in bare_subjects {
        for (ol, ot) in nouns {
            let mut s: Vec<Slot> = ss.iter().map(|t| r(t.clone())).collect();
            s.push(o(Adverb));
            s.push(r(VerbPast));
            s.push(o(Determiner));
            s.push(o(Adjective));
            s.push(r(ot.clone()));
            lexicon.add_pattern_with_purpose(
                &format!("psvo_{sl}_obj{ol}"), s, sent.clone());
        }
        // Proper-noun object ("Douglass met Lincoln", "King admired Gandhi").
        let mut s: Vec<Slot> = ss.iter().map(|t| r(t.clone())).collect();
        s.push(o(Adverb));
        s.push(r(VerbPast));
        s.push(r(ProperNoun));
        lexicon.add_pattern_with_purpose(
            &format!("psvo_{sl}_objpn"), s, sent.clone());
    }

    // --- 3d. Predicate adjective with a pre-verbal adverb (Sentence) -------
    // "He soon became famous", "She gradually grew tired", "He was always
    // proud." The bare copular + predicate-adjective frame ("he became famous")
    // already validates; this only adds the optional pre-verbal adverb slot, so
    // it introduces no acceptance the engine did not already allow. Both the
    // copula (was/were) and a past copular verb (became/grew/remained) head it.
    let copulas: &[(&str, WordType)] = &[("be", VerbBe), ("past", VerbPast)];
    for (sl, ss) in bare_subjects {
        for (cl, ct) in copulas {
            let mut s: Vec<Slot> = ss.iter().map(|t| r(t.clone())).collect();
            s.push(o(Adverb));
            s.push(r(ct.clone()));
            s.push(r(Adjective));
            lexicon.add_pattern_with_purpose(
                &format!("ppredadj_{sl}_{cl}"), s, sent.clone());
        }
    }

    // --- 3c. Bare intransitive clause with optional adverbs (Sentence) -----
    // "Walker died.", "They eventually settled.", "She quickly left.", "Walker
    // died suddenly." A subject, an optional pre-verbal adverb, a past verb, and
    // an optional post-verbal adverb. Some subject/adverb combinations already
    // had patterns; enumerating the rectangle closes the gaps (bare proper/common
    // noun subjects, pronoun + adverb + verb). Past tense only.
    let intrans_subjects: &[(&str, &[WordType])] = &[
        ("pro", &[PronounSubj]),
        ("name", &[ProperNoun]),
        ("nsg", &[NounSg]),
        ("nounpl", &[NounPl]),
        ("detn", &[Determiner, NounSg]),
        ("detnp", &[Determiner, NounPl]),
    ];
    for (sl, ss) in intrans_subjects {
        let mut s: Vec<Slot> = ss.iter().map(|t| r(t.clone())).collect();
        s.push(o(Adverb));
        s.push(r(VerbPast));
        s.push(o(Adverb));
        lexicon.add_pattern_with_purpose(&format!("pintr_{sl}"), s, sent.clone());
    }

    // --- 3e. Fronted bare temporal adjunct + past clause (Sentence) --------
    // "Around 1844 she married John Tubman" — a year adjunct headed by an adverb
    // ("around"/"later") tags Adverb+Number, not a PP, so no fronted-PP pattern
    // matched. Frame: prepositional-or-adverbial year opener + subject + past verb
    // + optional object NP. Restricted to a PRONOUN subject and a determiner-headed
    // object: a bare-noun subject right after a leading Number is ambiguous (the
    // generator reads "1844 men" as one NP) and made the frame unsatisfiable, so
    // it is intentionally excluded to keep every instance validatable.
    for (ol, ot) in [("none", None), ("sg", Some(NounSg)), ("pl", Some(NounPl))] {
        let mut s: Vec<Slot> = Vec::new();
        s.push(o(Adverb));
        s.push(r(Number));
        s.push(r(PronounSubj));
        s.push(o(Adverb));
        s.push(r(VerbPast));
        if let Some(obj) = ot {
            s.push(r(Determiner));
            s.push(o(Adjective));
            s.push(r(obj));
        }
        lexicon.add_pattern_with_purpose(
            &format!("pfrontyear_pro_obj{ol}"), s, sent.clone());
    }

    // --- 4. Two trailing prepositional phrases (Sentence) ------------------
    // subject + past verb + (object NP) + PP + PP.
    //   "Randolph pioneered the strategy of the march as leverage"
    for (sl, ss) in subjects {
        for (ol, ot) in nouns {
            let mut s: Vec<Slot> = ss.iter().map(|t| r(t.clone())).collect();
            s.push(r(VerbPast));
            // object noun phrase (det)(adj) noun
            s.push(o(Determiner));
            s.push(o(Adjective));
            s.push(r(ot.clone()));
            pp(&mut s, NounSg);
            pp(&mut s, NounSg);
            lexicon.add_pattern_with_purpose(
                &format!("p2pp_{sl}_obj{ol}"), s, sent.clone());
        }
    }
}

/// An optional prepositional phrase: (prep) (det) (adj) (noun), every slot
/// optional so the whole phrase can be absent. Used inside the coordinated
/// passive frame where each conjunct may or may not carry a complement.
fn pp_opt(slots: &mut Vec<Slot>) {
    use WordType::*;
    slots.push(o(Preposition));
    slots.push(o(Determiner));
    slots.push(o(Adjective));
    slots.push(o(NounSg));
}
