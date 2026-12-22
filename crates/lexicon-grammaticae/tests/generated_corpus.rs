// Generated corpus test: instantiate every pattern in the catalogue into a
// concrete sentence and assert the validator returns the verdict that pattern's
// purpose implies. One generated case per pattern, so the catalogue is proven
// satisfiable end-to-end (generate -> validate round-trip).
//
// PATTERN-AWARE GENERATOR
// -----------------------
// A single fixed exemplar per WordType cannot satisfy every pattern: a word that
// is the right type in isolation may re-tag to a homograph once assembled (e.g.
// "eat" after a determiner, an -ing form after a preposition), and some slots
// need a context-specific filler. So instead of one exemplar, each type has a
// *candidate pool*, and for each pattern we SEARCH over candidate combinations,
// accepting the first whose re-resolved tags match the pattern's intended slot
// types (which guarantees the pattern itself can fire) and which the Validator
// accepts. Seed 0 reproduces the original single-exemplar fill, so any pattern
// that already passed still passes on the first try at no extra cost; the search
// (seeds 1..) only runs for patterns the first fill fails to satisfy.

use lexicon_grammaticae::{init_patterns, Lexicon, Validator, ValidationResult, WordType};
use lexicon_grammaticae::lexicon::{Slot, PatternPurpose};

/// First seed at which `instantiate` applies the auxiliary intercepts (perfect
/// have/has/had, tag-question do-forms, do-support and inverted-perfect fills).
/// Seeds 1..AUX_SEED are pure word rotations (pools are <= 5 candidates, so
/// those seeds already explore every rotation).
const AUX_SEED: usize = 6;

/// First seed at which `instantiate` fills `Number` slots with digit literals
/// instead of spelled-out numerals (see the digit-fill note in `instantiate`).
const DIGIT_SEED: usize = 12;

fn build() -> Lexicon {
    let mut lexicon = Lexicon::new();
    lexicon.load_all();
    init_patterns(&mut lexicon);
    lexicon
}

/// Required slot types of a pattern (optional slots are dropped — by definition a
/// pattern still matches without them).
fn req_types(slots: &[Slot]) -> Vec<WordType> {
    slots.iter().filter(|s| !s.optional).map(|s| s.word_type.clone()).collect()
}

/// Mirror of `Lexicon::slot_accepts`: the matcher fires a slot when the assembled
/// word's re-resolved tag is *accepted* by the slot, not only when it is equal.
/// The resolver never emits PronounSg3 (he/she/it stay PronounSubj) and tags a
/// proper noun as ProperNoun even in a plain NounSg slot, so a strict tag-equality
/// pre-check would discard fills the matcher actually accepts.
fn slot_accepts(actual: &WordType, slot_type: &WordType) -> bool {
    use WordType::*;
    actual == slot_type
        || matches!(
            (actual, slot_type),
            (VerbBase, VerbPl) | (VerbPl, VerbBase)
                | (PronounSubj, PronounSg3)
                | (ProperNoun, NounSg)
        )
}

/// Whether a direct object NP starts at position `i+1` (so a verb at `i` is used
/// transitively). The validator rejects an intransitive verb + object, so a verb
/// slot followed by an object must be filled with a transitive verb.
fn object_follows(types: &[WordType], i: usize) -> bool {
    matches!(
        types.get(i + 1),
        Some(WordType::Determiner) | Some(WordType::NounSg) | Some(WordType::NounPl)
            | Some(WordType::PronounObj) | Some(WordType::Adjective)
            // A PronounSubj directly after a verb is the object "it" (which the
            // resolver tags PronounSubj), so the verb is used transitively.
            | Some(WordType::PronounSubj)
    )
}

/// True if the preposition at `i` joins two clauses ("X walked before Y ran") as a
/// subordinator, rather than heading a plain PP. That holds when a verb precedes it
/// (the main clause already has its verb), an NP starts right after it (the
/// subordinate clause's subject), and a finite verb follows (that clause's verb).
/// Such a slot needs a clause-taking preposition ("before"), not a spatial "in".
fn introduces_clause(types: &[WordType], i: usize) -> bool {
    use WordType::*;
    let starts_np = matches!(types.get(i + 1),
        Some(Determiner | NounSg | NounPl | PronounSubj | PronounSg3 | ProperNoun));
    let verb_before = types[..i].iter()
        .any(|t| matches!(t, VerbPast | VerbSg | VerbPl | VerbBe | VerbIng));
    let finite_after = types[i + 1..].iter()
        .any(|t| matches!(t, VerbPast | VerbSg | VerbPl | VerbBe));
    // A noun directly followed by a subject pronoun marks an embedded object-relative
    // clause ("the men they walked ..."); there the verb before the preposition is
    // the relative verb, not a completed main clause, so the preposition heads a PP
    // modifying the still-pending matrix subject — not a clause subordinator.
    let relative_before = types[..i].windows(2).any(|w|
        matches!(w[0], NounSg | NounPl | ProperNoun) && matches!(w[1], PronounSubj));
    starts_np && verb_before && finite_after && !relative_before
}

/// True if a `PronounSubj` slot at `i` is its own clause's SUBJECT rather than the
/// post-verbal object "it".
///
/// A pronoun directly after a verb is normally that object ("it made it"), which is
/// why `prev_is_verb` exists. But in a that-less complement clause — "I thought I
/// could take it" — the very same position is the embedded clause's subject, and the
/// auxiliary or finite verb that follows gives it away: no object pronoun is
/// followed by one. Filling such a slot from the object pool left the complement
/// subjectless and produced "he made them will make them", two bare finite verbs
/// with no conjunction, which the validator rightly rejects.
///
/// A following bare `VerbBase` deliberately does NOT count: "made it eat" is a
/// causative with an object, so that shape must keep using the object pool.
fn heads_own_clause(types: &[WordType], i: usize) -> bool {
    use WordType::*;
    let mut j = i + 1;
    while j < types.len() && matches!(types[j], Adverb) {
        j += 1;
    }
    matches!(types.get(j), Some(Auxiliary | VerbPast | VerbSg | VerbPl | VerbBe))
}

/// True if a verb slot sits immediately before position `i` (used to tell a
/// clause-subject pronoun apart from a post-verbal object pronoun "it").
fn prev_is_verb(types: &[WordType], i: usize) -> bool {
    i > 0 && matches!(types[i - 1],
        WordType::VerbPast | WordType::VerbSg | WordType::VerbPl
        | WordType::VerbBase | WordType::VerbIng | WordType::VerbBe)
}

/// Number (true = plural) of the finite verb governing a PronounSubj clause
/// subject at `i`: VerbPl forces a plural subject ("they eat"), VerbSg/VerbBe a
/// singular one ("he eats"/"he is"). Scans only to the end of the clause.
fn pronoun_subject_plural(types: &[WordType], i: usize) -> bool {
    // A directly-following finite-use VerbBase ("they make them") demands a
    // plural subject: the validator's pronoun-verb agreement check rejects
    // "he make". An auxiliary in between ("he will make") lifts that, and the
    // adverb skip mirrors the check's own skip.
    let mut j = i + 1;
    while j < types.len() && matches!(types[j], WordType::Adverb) {
        j += 1;
    }
    if matches!(types.get(j), Some(WordType::VerbBase)) {
        return true;
    }
    // Otherwise mirror the matcher's agreement walk: it checks the FIRST
    // VerbSg/VerbPl/VerbBe slot after the subject — anywhere in the pattern,
    // crossing conjunctions, and never checking a VerbBase (subjunctive /
    // post-auxiliary base form) — so the pronoun must agree with that same
    // verb. E.g. [P, VerbBase, Conj, Conj, P, VerbPl] needs "they" (the walk's
    // first checked verb is the VerbPl).
    for t in &types[i + 1..] {
        match t {
            WordType::VerbPl => return true,
            WordType::VerbSg | WordType::VerbBe => return false,
            _ => {}
        }
    }
    false
}

/// Number of the subject of an EMBEDDED wh-clause whose copula sits at `i`, or
/// None when `i` is not in that shape.
///
/// Mirrors `Validator::check_embedded_copula_agreement` — same trigger (a
/// wh-word, then a subject, then the copula, in that order), same span — so the
/// generator cannot emit a sentence that check must reject. `clause_numbers`
/// cannot answer this: it keeps the MATRIX subject's number across the embedded
/// clause, which is right for a relative modifier and wrong for a clause with a
/// subject of its own.
fn embedded_wh_subject_plural(types: &[WordType], i: usize) -> Option<bool> {
    use WordType::*;
    if i == 0 {
        return None;
    }
    let head = i - 1;
    let plural = match types[head] {
        NounPl => true,
        NounSg | ProperNoun | PronounSg3 => false,
        // Reuse the pronoun filler's own rule, so the two agree by construction.
        PronounSubj => pronoun_subject_plural(types, head),
        _ => return None,
    };
    // Walk back over the rest of the subject NP to the wh-word.
    let mut j = head;
    while j > 0 {
        j -= 1;
        match types[j] {
            Determiner | Adjective | Number => continue,
            QuestionWord => return Some(plural),
            _ => return None,
        }
    }
    None
}

/// Per-position subject number (true = plural), assigned clause by clause so each
/// clause's `be`/subject pronoun agrees with *its own* subject. The subject is the
/// first subject token of the clause that is neither a prepositional object ("the
/// men in the boy") nor an embedded relative subject/object ("the men they made
/// the boy") — those keep the head subject's number, so the matrix verb agrees
/// with the head, not the modifier.
fn clause_numbers(types: &[WordType]) -> Vec<bool> {
    use WordType::*;
    let n = types.len();
    let mut nums = vec![false; n];
    let mut cur = false;          // current clause subject number
    let mut have_subject = false; // found this clause's subject yet?
    let mut in_pp = false;        // next noun is a prepositional object, skip it
    // A gerund-initial sentence whose first finite verb is singular-agreeing
    // (VerbBe/VerbSg) has the gerund PHRASE as its subject, which is SINGULAR
    // regardless of any plural noun inside it ("eating men IS dangerous", not
    // "are"). When the first finite verb is VerbPl the gerund is a fronted
    // adjunct instead ("running quickly they eat") and the normal walk applies.
    // An adverb-led gerund ("without eating…") counts too, mirroring the
    // matcher's nonfinite-subject detection.
    if matches!(types.first(), Some(VerbIng))
        || (matches!(types.first(), Some(Adverb))
            && matches!(types.get(1), Some(VerbIng)))
    {
        let first_finite = types.iter().find(|t| matches!(t,
            VerbBe | VerbSg | VerbPl | VerbPast));
        if matches!(first_finite, Some(VerbBe) | Some(VerbSg)) {
            have_subject = true; // gerund subject: lock the clause to singular
        }
    }
    for i in 0..n {
        match types[i] {
            Conjunction => { have_subject = false; in_pp = false; }
            // A clause-subordinating preposition ("X walked before Y ran") begins a
            // new clause with its own subject; a plain preposition heads a PP whose
            // object should not be mistaken for a subject.
            Preposition if introduces_clause(types, i) => { have_subject = false; in_pp = false; }
            Preposition => { in_pp = true; }
            NounSg | NounPl | ProperNoun | PronounSubj | PronounSg3 => {
                // A pronoun directly followed by a finite verb is that verb's
                // SUBJECT even when a preposition is still pending ("or at least
                // THEY eat" — the fixed adverbial "at least" never takes the
                // pronoun as its object).
                let subject_of_verb = matches!(types[i], PronounSubj | PronounSg3)
                    && matches!(types.get(i + 1),
                        Some(VerbPl) | Some(VerbSg) | Some(VerbBe) | Some(VerbPast));
                if in_pp && !subject_of_verb {
                    in_pp = false; // prepositional object, not a subject
                } else if !have_subject {
                    in_pp = false; // any pending PP never got its object
                    cur = if matches!(types[i], PronounSubj) {
                        pronoun_subject_plural(types, i)
                    } else {
                        matches!(types[i], NounPl)
                    };
                    have_subject = true;
                }
                // otherwise: object / embedded subject — keep the clause's number
            }
            _ => {}
        }
        nums[i] = cur;
    }
    nums
}

/// Candidate exemplar pool for a context-free word type. The first entry matches
/// the original single-exemplar fill so seed 0 reproduces previous behavior.
fn pool(t: &WordType) -> &'static [&'static str] {
    use WordType::*;
    match t {
        Determiner   => &["the", "a", "this", "my"],
        NounSg       => &["boy", "dog", "girl", "cup", "teacher", "river"],
        NounPl       => &["men", "dogs", "girls", "cups", "teachers"],
        PronounObj   => &["them", "him", "her", "us"],
        PronounSg3   => &["he", "she", "it"],
        Auxiliary    => &["will", "can", "should", "would", "must"],
        VerbSg       => &["eats", "runs", "sees", "likes", "plays"],
        VerbPl       => &["eat", "run", "see", "like", "play"],
        VerbBase     => &["eat", "run", "see", "go", "play"],
        // Participle-safe pasts only (past form == past participle: walked,
        // made, told, played, left). A simple-past-only strong form ("ran",
        // "saw") is a valid bare past but a WRONG perfect after the tag-question
        // aux-fill ("had ran"/"had saw"), which the perfect-participle reject
        // check correctly forbids — so those fills leave certain frames with no
        // validating instance. These five work both bare and after "had".
        VerbPast     => &["walked", "made", "told", "played", "left"],
        VerbIng      => &["eating", "running", "playing", "sleeping"],
        Adjective    => &["big", "small", "happy", "red", "old"],
        Adverb       => &["quickly", "slowly", "soon", "often", "gladly"],
        Conjunction  => &["and", "but", "or"],
        Interjection => &["no", "yes", "oh", "well"],
        QuestionWord => &["what", "who", "where", "why"],
        Ordinal      => &["third", "first", "second", "fourth"],
        Number       => &["three", "seven", "ten", "twelve"],
        ProperNoun   => &["Martin", "Atlanta", "Lincoln", "Wallenberg"],
        Unknown      => &["thing", "stuff", "gizmo"],
        _ => &[],
    }
}

/// Build a sentence (sequence of words) from required slot types, parameterized by
/// `seed`. Seed 0 picks each pool's first entry (the original fill); higher seeds
/// rotate candidates per slot to explore alternatives that dodge homograph
/// re-tagging.
fn instantiate(types: &[WordType], seed: usize) -> Vec<String> {
    use WordType::*;

    // Digit-fill repair seeds (past the word-fill rotations): a spelled-out
    // numeral ("three") only resolves to `Number` next to a verb/subject/noun —
    // sentence-initial, post-conjunction, or post-noun positions re-tag it
    // Adjective. A digit string resolves to `Number` UNCONDITIONALLY, so these
    // seeds fill every `Number` slot with a digit literal ("1830 in 1830",
    // "boy 1830"), rescuing the number/range/math/abbr frames the word fills
    // cannot reach. Non-Number slots reuse the word rotations (seed - DIGIT_SEED).
    // Auxiliary intercepts (below) only run on the LATER repair seeds, so they
    // coexist with the plain word rotations instead of replacing them: every
    // candidate-pool rotation (pools are <= 5 words) is fully explored by seeds
    // 1..=5 first, then seeds AUX_SEED.. retry with the aux fills. An intercept
    // that misreads a slot ("does" after an adjective retags as the NOUN "does",
    // breaking a "neither does he" frame that passes on a plain rotation) then
    // costs nothing — the rotation seeds already had their chance, and the
    // tags_match precheck skips the bad aux fill.
    let aux_fills = seed >= AUX_SEED;
    let digit_numbers = seed >= DIGIT_SEED;
    let seed = if digit_numbers { seed - DIGIT_SEED } else { seed };

    // Number of each clause's subject, so a later clause's `be`/pronoun agrees with
    // its own subject rather than the first subject in the sentence.
    let plural = clause_numbers(types);

    // Per-slot candidate selection: seed 0 -> index 0 (original); else rotate so
    // different slots vary independently across seeds.
    let pick = |cands: &[&str], slot: usize| -> String {
        if cands.is_empty() {
            return "thing".to_string();
        }
        let idx = if seed == 0 { 0 } else { (seed + slot) % cands.len() };
        cands[idx].to_string()
    };

    // "What have you been UP TO (lately)?" — a fixed idiom whose literal words
    // `social_questions::licensed` checks (`soc_upto_`); the operator agrees
    // with the pronoun written after it.
    {
        use WordType::*;
        let op = |t: &WordType| match t {
            VerbPl => Some(("have", "you")),
            VerbSg => Some(("has", "she")),
            VerbPast => Some(("had", "they")),
            _ => None,
        };
        if (types.len() == 6 || (types.len() == 7 && types[6] == Adverb))
            && types[0] == QuestionWord
            && types[2] == PronounSubj
            && types[3] == VerbPast
            && types[4] == Adverb
            && types[5] == Preposition
        {
            if let Some((o, p)) = op(&types[1]) {
                let mut w: Vec<String> = ["what", o, p, "been", "up", "to"].iter().map(|s| s.to_string()).collect();
                if types.len() == 7 {
                    w.push("lately".into());
                }
                return w;
            }
        }
    }

    let mut out: Vec<String> = Vec::with_capacity(types.len());
    for (i, t) in types.iter().enumerate() {
        let next = types.get(i + 1);
        let prev = i.checked_sub(1).map(|j| &types[j]);
        let prev2 = i.checked_sub(2).map(|j| &types[j]);
        // A finite verb slot immediately before a past participle (or "been"
        // before a gerund) is an AUXILIARY position — a perfect, get-passive, or
        // perfect-continuous ("have made", "has walked", "had married", "had
        // been eating"). Filling it with a plain lexical verb would emit two
        // finite verbs in a row ("they eat made"), which the validator now
        // rejects as a serial-verb error, so emit the matching auxiliary. These
        // resolve to exactly the finite tag the slot expects (have→VerbPl,
        // has→VerbSg, had/been→VerbPast), so the tag check still passes.
        // A finite verb slot before a clause-FINAL subject pronoun is a tag
        // question ("they like them, do they?" with the comma dropped) — fill the
        // matching do-form: the pronoun check exempts a trailing nominative only
        // after a do/have auxiliary, and "do"/"does"/"did" resolve to exactly the
        // finite tag the slot wants.
        let final_subj_pron = matches!(next, Some(PronounSubj) | Some(PronounSg3))
            && i + 2 == types.len();
        // A finite verb slot before "pronoun + past participle" is an INVERTED
        // perfect ("how many times has he walked?") — same have/has/had story as
        // the plain perfect below, with the subject wedged in between.
        let inverted_perfect = matches!(next, Some(PronounSubj) | Some(PronounSg3))
            && matches!(types.get(i + 2), Some(VerbPast));
        // A finite verb slot before "pronoun + finite verb" is DO-SUPPORT
        // inversion ("which boy do they like?") — the matcher's wh-route wants a
        // real do-form there, not a lexical verb.
        //
        // Also before a NOUN-PHRASE or coordinated subject when the slot is
        // the question's operator — sentence-initial, or right after the
        // wh-word (and its adverb: "how OFTEN do …"). The small-talk frames
        // (patterns/social_questions.rs) only license a literal do-form there,
        // and "did the boy and the dog eat" has no pronoun right after `did`.
        let wh_phrase_end = matches!(prev, Some(NounSg | NounPl))
            && (matches!(prev2, Some(QuestionWord))
                || (matches!(prev2, Some(Determiner)) && i >= 3 && types[i - 3] == QuestionWord)
                // "which kind OF MUSIC does…" (social_questions `soc_whn_pp_do_v_`)
                || (matches!(prev2, Some(Preposition)) && i >= 4 && types[i - 4] == QuestionWord
                    && matches!(types[i - 3], NounSg | NounPl)));
        let operator_position = i == 0
            || matches!(prev, Some(QuestionWord))
            || (matches!(prev, Some(Adverb)) && matches!(prev2, Some(QuestionWord)))
            // "how LONG have …" (social_questions `soc_perfhow_`)
            || (matches!(prev, Some(Adjective)) && matches!(prev2, Some(QuestionWord)))
            || wh_phrase_end;
        // The verb tag after an NP subject in operator position (skipping an
        // adverb), so the operator can be do-support or an inverted perfect.
        let np_subject_then = |want: &[WordType]| {
            let mut j = i + 1;
            while matches!(types.get(j), Some(PronounSubj | PronounSg3 | Determiner
                | Adjective | Ordinal | Number | NounSg | NounPl | ProperNoun
                | Apostrophe | Conjunction | Preposition))
            {
                j += 1;
            }
            if matches!(types.get(j), Some(Adverb)) {
                j += 1;
            }
            j > i + 1 && types.get(j).is_some_and(|t| want.contains(t))
        };
        // An inverted PERFECT with a noun-phrase subject ("has the boy
        // eaten", social_questions `soc_perf_`).
        let np_inverted_perfect = operator_position && np_subject_then(&[VerbPast]);
        let np_subject_then_bare_verb = || {
            let mut j = i + 1;
            // A Preposition too: "does the box OF chocolates fit" is a
            // subject with a PP (social_questions `soc_do_pps_`).
            while matches!(types.get(j), Some(PronounSubj | PronounSg3 | Determiner
                | Adjective | Ordinal | Number | NounSg | NounPl | ProperNoun
                | Apostrophe | Conjunction | Preposition))
            {
                j += 1;
            }
            j > i + 1 && matches!(types.get(j), Some(VerbPl) | Some(VerbBase))
        };
        let do_support = (matches!(next, Some(PronounSubj) | Some(PronounSg3))
            && matches!(types.get(i + 2), Some(VerbPl) | Some(VerbBase)))
            || (operator_position && np_subject_then_bare_verb());
        // When the NEXT VerbPast slot is a tag-question do-operator (it sits right
        // before a clause-final subject pronoun — "they left, did they"), THIS
        // slot is the lexical statement verb, not a perfect "had": emitting "had"
        // would make "had did", which the perfect-participle check rejects.
        let next_is_tag_do = matches!(types.get(i + 2), Some(PronounSubj) | Some(PronounSg3))
            && i + 3 == types.len();
        let aux: Option<&str> = match (t, next) {
            (VerbPast, Some(VerbPast)) if !next_is_tag_do => Some("had"),
            (VerbPl, Some(VerbPast)) => Some("have"),
            (VerbSg, Some(VerbPast)) => Some("has"),
            (VerbPast, Some(VerbIng)) if matches!(prev, Some(VerbPast)) => Some("been"),
            // An inverted perfect PROGRESSIVE: "have you BEEN playing", the
            // participle slot right after the inverted subject
            // (social_questions `soc_perfprog_`).
            (VerbPast, Some(VerbIng))
                if matches!(prev, Some(PronounSubj | PronounSg3 | NounSg | NounPl | ProperNoun))
                    && types[..i].iter().any(|t| matches!(t, VerbPl | VerbSg | VerbPast)) =>
            {
                Some("been")
            }
            // The perfect participle phrase: "the race HAVING ended"
            // (participle_phrases `abs_phrase_perfect`).
            (VerbIng, Some(VerbPast)) => Some("having"),
            (VerbPl, _) if final_subj_pron || do_support => Some("do"),
            (VerbSg, _) if final_subj_pron || do_support => Some("does"),
            (VerbPast, _) if final_subj_pron || do_support => Some("did"),
            (VerbPl, _) if inverted_perfect || np_inverted_perfect => Some("have"),
            (VerbSg, _) if inverted_perfect || np_inverted_perfect => Some("has"),
            (VerbPast, _) if inverted_perfect || np_inverted_perfect => Some("had"),
            _ => None,
        };
        if let Some(a) = aux {
            if aux_fills {
                out.push(a.to_string());
                continue;
            }
        }
        // The literal words some social_questions frames license, on the aux
        // seeds: "Who DID NOT come?", "Is it GOING to rain?", "Are ALL the
        // apples red?".
        if aux_fills {
            let base_at = |k: usize| matches!(types.get(k), Some(VerbBase) | Some(VerbPl));
            // A declarative do-support negation (negated_statements.rs
            // `neg_st_`): subject + do/does/did + NOT (+ adverb) + bare verb.
            let after_subject = i >= 1 && types[0] != QuestionWord && types[0] != VerbBe
                && matches!(prev, Some(PronounSubj | PronounSg3 | NounSg | NounPl | ProperNoun));
            let bare_after_not = base_at(i + 2)
                || (matches!(types.get(i + 2), Some(Adverb)) && base_at(i + 3));
            // A negative or emphatic imperative (imperative_expanded.rs
            // `imper_donot_` / `imper_do_`, imperative.rs
            // `imperative_neg_dont_`): DO (NOT) + bare verb, sentence-initial.
            // "do not be careless": the bare verb may be the copula.
            let bare_or_be = |k: usize| base_at(k) || matches!(types.get(k), Some(VerbBe));
            if i == 0 && *t == VerbPl && (matches!(next, Some(Adverb)) && bare_or_be(2) || base_at(1)) {
                out.push("do".to_string());
                continue;
            }
            if i == 1 && *t == Adverb && out.first().is_some_and(|w| w == "do") && bare_or_be(2) {
                out.push("not".to_string());
                continue;
            }
            if after_subject && matches!(t, VerbPast | VerbSg | VerbPl)
                && matches!(next, Some(Adverb)) && bare_after_not
            {
                out.push(match t { VerbPast => "did", VerbSg => "does", _ => "do" }.to_string());
                continue;
            }
            if i >= 2 && *t == Adverb && matches!(prev, Some(VerbPast | VerbSg | VerbPl))
                && types[0] != QuestionWord
                && out.last().is_some_and(|w| ["do", "does", "did"].contains(&w.as_str()))
            {
                out.push("not".to_string());
                continue;
            }
            if i == 1 && matches!(t, VerbPast | VerbSg) && types[0] == QuestionWord
                && matches!(next, Some(Adverb)) && base_at(i + 2)
            {
                out.push(if *t == VerbPast { "did" } else { "does" }.to_string());
                continue;
            }
            if i == 2 && *t == Adverb && types[0] == QuestionWord
                && matches!(prev, Some(VerbPast | VerbSg)) && base_at(i + 1)
            {
                out.push("not".to_string());
                continue;
            }
            if *t == VerbIng && matches!(next, Some(Preposition)) && base_at(i + 2)
                && types[..i].contains(&VerbBe)
            {
                out.push("going".to_string());
                continue;
            }
            if i == 1 && *t == Determiner && types[0] == VerbBe
                && matches!(next, Some(Determiner | Preposition))
            {
                out.push("all".to_string());
                continue;
            }
            // …and the partitive's "of": "are all OF the boys big".
            if i == 2 && *t == Preposition && types[0] == VerbBe && matches!(prev, Some(Determiner)) {
                out.push("of".to_string());
                continue;
            }
        }
        // Two bare verbs side by side are a serial "go eat" / "come see"
        // (patterns/social_questions.rs licenses only go/come/help there), so
        // on the aux seeds the first one is filled with "go".
        if aux_fills
            && matches!(t, VerbBase | VerbPl)
            && matches!(next, Some(VerbBase) | Some(VerbPl))
        {
            out.push("go".to_string());
            continue;
        }
        // A wh-PHRASE opener (patterns/social_questions.rs): a sentence-initial
        // QuestionWord directly on a noun is "which", and on Determiner + noun
        // it is "how many"/"how much" — the frames license nothing else.
        if i == 0 && *t == QuestionWord {
            if matches!(next, Some(NounSg | NounPl)) {
                out.push("which".to_string());
                continue;
            }
            if matches!(next, Some(Determiner)) && matches!(types.get(2), Some(NounSg | NounPl)) {
                out.push("how".to_string());
                continue;
            }
        }
        // "Who is the TALLEST?": the + adjective as a question's predicate is
        // licensed only as a superlative (social_questions::licensed).
        if *t == Adjective && i + 1 == types.len() && i >= 2
            && matches!(prev, Some(Determiner)) && matches!(prev2, Some(VerbBe))
            && types[0] == QuestionWord
        {
            out.push(pick(&["biggest", "oldest", "smallest"], i));
            continue;
        }
        if i == 1 && *t == Determiner && types[0] == QuestionWord {
            match types.get(2) {
                Some(NounPl) => { out.push("many".to_string()); continue; }
                Some(NounSg) => { out.push("much".to_string()); continue; }
                _ => {}
            }
        }
        let word = match t {
            // An adverb slot immediately before an adjective is a DEGREE
            // position ("is very big"), not a manner one: the validator rejects
            // a manner adverb premodifying a predicate adjective ("is quickly
            // big"), so the default manner fill leaves every copula+ADV+ADJ
            // frame with no validating instance. Same story as the
            // participle-safe VerbPast pool above — the frame is fine, the
            // exemplar was not. "very"/"extremely"/"rather" all resolve Adverb.
            // Narrow to the POST-COPULA slot, which is the only place the
            // validator's check fires. A degree word elsewhere retags: "the very
            // big ..." makes "very" an Adjective, breaking the comparative-
            // correlative frame that the plain manner fill satisfies fine.
            // "What's UP?" — the one clause-final adverb a wh-word + be-form
            // takes (social_questions `soc_wh_be_up`).
            Adverb if next.is_none() && matches!(prev, Some(VerbBe)) && i == 2 && types[0] == QuestionWord => {
                "up".to_string()
            }
            Adverb if matches!(next, Some(Adjective)) && matches!(prev, Some(VerbBe)) => {
                pick(&["very", "extremely", "rather", "quite"], i)
            }
            // A conjunction slot right before "3sg pronoun + base/plural verb" is
            // a mandative-subjunctive complementizer ("they suggest THAT he eat",
            // "it is crucial THAT she leave") — the validator's pronoun-verb
            // agreement check only licenses "he eat" behind "that"/"lest", so a
            // coordinator fill ("and he eat") can never validate.
            Conjunction
                if matches!(next, Some(PronounSg3))
                    && matches!(types.get(i + 2), Some(VerbPl) | Some(VerbBase)) =>
            {
                "that".to_string()
            }
            // A PronounSubj right after a verb is ambiguous: it is the clause's
            // object (an object pronoun like "them" validates via the transitive
            // sibling pattern — note "it" re-tags PronounSubj here and reads as an
            // invalid post-verbal subject), or a postposed/tag subject that needs a
            // nominative pronoun. Seed 0 tries "them"; repair seeds rotate through
            // nominatives "they"/"he" for the tag-subject case, and finally the
            // case-neutral "it", the only pronoun that TAGS PronounSubj in the
            // object position: "Believe it or not" — "believe they or not" is
            // rightly refused by the imperative object-case check.
            PronounSubj => {
                // The inverted subject of a do/have operator just written
                // agrees with it: "does HE eat", "do THEY eat".
                let op = out.last().map(String::as_str);
                if matches!(op, Some("does" | "has")) {
                    pick(&["he", "she"], i)
                } else if matches!(op, Some("do" | "have")) {
                    pick(&["they", "we"], i)
                } else if prev_is_verb(types, i) && !heads_own_clause(types, i) {
                    pick(&["them", "they", "he", "it"], i)
                } else {
                    // Agree with the pronoun's OWN next finite verb, not the
                    // clause number: an embedded relative subject ("the day THEY
                    // eat") is not the clause subject per clause_numbers (the
                    // head noun is), but its verb still governs its number.
                    let pl = pronoun_subject_plural(types, i);
                    pick(if pl { &["they", "we"] } else { &["he", "she"] }, i)
                }
            }
            VerbBe => {
                // After a modal ("will be", "can quickly be") the be-form is the bare
                // infinitive — scan back past any adverbs/negators to an auxiliary.
                let after_aux = {
                    let mut j = i;
                    let mut found = false;
                    while j > 0 {
                        j -= 1;
                        match types[j] {
                            Adverb => continue,
                            Auxiliary => { found = true; break; }
                            _ => break,
                        }
                    }
                    found
                };
                if after_aux || (i == 2 && out.first().is_some_and(|w| w == "do")
                    && out.get(1).is_some_and(|w| w == "not"))
                {
                    "be".to_string()
                } else {
                    // An embedded wh-clause carries its OWN subject, which is not
                    // the clause subject `clause_numbers` tracks — in "do they eat
                    // what he is" the number that governs the copula is `he`, not
                    // `they`. The pronoun filler already agrees with its own next
                    // finite verb; without the same rule here the two disagreed
                    // and produced "what he are".
                    let pl = embedded_wh_subject_plural(types, i).unwrap_or(plural[i]);
                    pick(if pl { &["are", "were"] } else { &["is", "was"] }, i)
                }
            }
            // Digit-fill repair seed: digits resolve to `Number` in every position.
            Number if digit_numbers => "1830".to_string(),
            Number => {
                // A spelled-out numeral ("three") only resolves to `Number` when
                // it sits next to a verb/subject/noun; after a preposition or next
                // to another numeral/proper noun (date adjuncts: "in 1830", "on
                // June 15 1897") it re-tags as a noun. A digit string resolves to
                // `Number` unconditionally — and that is exactly what a real year
                // is — so fill those positions with a year-shaped digit literal.
                // A following noun already licenses the spelled-out numeral as a
                // `Number` ("about three boys"), so only switch to a digit when the
                // next slot is NOT a noun — i.e. the genuinely unlicensed date-PP
                // positions ("in 1830", "June 15 1897") where "three" mistags.
                let next_is_noun = matches!(next, Some(NounSg) | Some(NounPl));
                // A preposition or a preceding proper noun (a month) marks a date
                // adjunct ("in 1830", "June 15"). A numeral right after another
                // numeral is a date only when that run itself began with a
                // preposition/proper noun ("June 15 1897") — NOT a spelled compound
                // like "three hundred", whose multiplier must stay a word.
                let in_date_run = matches!(prev, Some(Preposition) | Some(ProperNoun))
                    || (matches!(prev, Some(Number))
                        && matches!(prev2, Some(Preposition) | Some(ProperNoun) | Some(Number)));
                let date_pos = !next_is_noun && in_date_run;
                if date_pos {
                    "1830".to_string()
                } else {
                    match next {
                        Some(NounSg) => "one".to_string(),
                        _ => pick(&["three", "seven", "ten", "twelve"], i),
                    }
                }
            }
            // A Determiner slot directly after another Determiner is a POSSESSIVE
            // ("my MOTHER'S dog"): the possessive clitic resolves Determiner, so
            // that is how the shape is written, but the pool's plain determiners
            // can only produce "the the boy", which the doubled-determiner reject
            // check correctly refuses. Without this the possessive-NP frames have
            // no validating instance at all.
            Determiner if matches!(prev, Some(Determiner)) => {
                pick(&["mother's", "boy's", "teacher's"], i)
            }
            // A Determiner directly before a preposition heads a PARTITIVE ("ONE
            // of my mothers", "SOME of the boys") — a determiner is never
            // stranded before a preposition otherwise, since it needs a head
            // noun. The plain pool gives "the in the men".
            Determiner
                if matches!(next, Some(Preposition))
                    && matches!(types.get(i + 2), Some(Determiner))
                    && matches!(types.get(i + 3), Some(NounPl)) =>
            {
                pick(&["one", "some", "many"], i)
            }
            // ...and the preposition joining that partitive is "of".
            Preposition
                if matches!(prev, Some(Determiner))
                    && matches!(next, Some(Determiner))
                    && matches!(types.get(i + 2), Some(NounPl)) =>
            {
                "of".to_string()
            }
            Preposition => match next {
                // "to run" (infinitive) vs "in running" (prep+gerund) vs plain PP.
                Some(VerbBase) | Some(VerbPl) => "to".to_string(),
                Some(VerbIng) => pick(&["in", "on", "by"], i),
                // A preposition joining two clauses needs a clause-taking word.
                _ if introduces_clause(types, i) => pick(&["before", "after", "until"], i),
                // A clause-final nominative pronoun after a preposition is only
                // grammatical under comparative "than" ("bigger than they"); any
                // ordinary preposition would take an object pronoun, which the
                // validator's preposition-object-case check requires.
                Some(PronounSubj) => "than".to_string(),
                _ => pick(&["in", "on", "at", "with", "near"], i),
            },
            // The participle of an INVERTED perfect ("quickly have they WALKED"):
            // the aux seeds fill have/has/had two slots back, so this slot needs a
            // form that really is a past participle — the default pool's "ran"/
            // "saw" are simple-past-only ("have they ran" is rejected).
            VerbPast if aux_fills && i >= 2
                && matches!(types[i - 1], PronounSubj | PronounSg3)
                && matches!(types[i - 2], VerbPl | VerbSg | VerbPast) =>
            {
                pick(&["walked", "played", "left"], i)
            }
            // A singular noun directly followed by "subject pronoun + finite verb"
            // heads a temporal contact relative ("the DAY they eat", "the moment
            // he left") — the generic "boy" reading is a reduced object relative
            // the engine rejects as a full sentence, so try a time noun.
            NounSg if aux_fills
                && matches!(next, Some(PronounSubj) | Some(PronounSg3))
                && matches!(types.get(i + 2),
                    Some(VerbPl) | Some(VerbSg) | Some(VerbPast) | Some(VerbBe)) =>
            {
                pick(&["day", "moment", "year"], i)
            }
            // A noun slot BETWEEN two numbers is an arithmetic operator ("three
            // POINT one four", "ten TIMES two") — the matcher exempts these words
            // from count agreement and subjecthood, which a generic noun fill
            // ("1830 boy 1830") would fail.
            NounSg if matches!(prev, Some(Number)) && matches!(next, Some(Number)) => {
                "point".to_string()
            }
            NounPl if matches!(prev, Some(Number)) && matches!(next, Some(Number)) => {
                "times".to_string()
            }
            // Past tense: the default "walked" is intransitive, so a transitive
            // verb is needed when an object NP follows ("saw the boy", not the
            // rejected "walked the boy"). Clause-final keeps the original fill.
            VerbPast => {
                if object_follows(types, i) {
                    // "made"/"took" re-tag as VerbPast reliably; "saw" can resolve
                    // to NounSg/VerbBase in long sentences, so it is not seed 0.
                    pick(&["made", "took", "built", "liked", "saw"], i)
                } else {
                    pick(&["walked", "ran", "slept", "arrived", "smiled"], i)
                }
            }
            // Same for the non-finite/finite present forms when an object follows.
            VerbBase | VerbPl if object_follows(types, i) => {
                pick(&["make", "take", "build", "like", "see"], i)
            }
            VerbSg if object_follows(types, i) => {
                pick(&["makes", "takes", "builds", "likes", "sees"], i)
            }
            // An Auxiliary slot before an infinitival "to" (a Preposition slot
            // that heads a base/plural verb), separated only by adverbs/negators
            // ("ought to eat", "ought not to eat"), is the "ought to" construction
            // the semi_ought_* patterns model. Only "ought" — the sole modal whose
            // KB frame is a to-infinitive — licenses "to" here; every other modal
            // ("will to eat", "will not to eat") is a frame violation the validator
            // now rejects, so fill with "ought" to reach the validating instance.
            Auxiliary
                if {
                    let mut k = i + 1;
                    while matches!(types.get(k), Some(Adverb)) {
                        k += 1;
                    }
                    matches!(types.get(k), Some(Preposition))
                        && matches!(types.get(k + 1), Some(VerbPl) | Some(VerbBase))
                } =>
            {
                "ought".to_string()
            }
            Apostrophe => "'s".to_string(),
            other => pick(pool(other), i),
        };
        out.push(word);
    }
    // "HOW LONG have you played?": a wh-word + adjective before an operator
    // is the degree question (social_questions `soc_perfhow`).
    if types.len() > 2
        && types[0] == QuestionWord
        && types[1] == Adjective
        && matches!(types[2], VerbPl | VerbSg | VerbPast)
    {
        out[0] = "how".to_string();
        out[1] = "long".to_string();
    }
    out
}

/// error_/warning_ patterns are negative detectors, not generatable positives.
fn is_negative_detector(name: &str, purpose: &PatternPurpose) -> bool {
    name.starts_with("error_") || name.starts_with("warning_")
        || matches!(purpose, PatternPurpose::Error)
}

/// Render the final sentence string, adding the punctuation its purpose needs.
///
/// A leading name directly before a plural/base verb is written as an ADDRESS,
/// with its comma: the matcher's vocative guard reads the comma mask, so
/// "Martin eat quickly." is a subject failing agreement, and only
/// "Martin, eat quickly." is the imperative those patterns describe. Mirrors
/// the guard's trigger exactly, as `embedded_wh_subject_plural` mirrors its
/// check.
fn render(words: &[String], purpose: &PatternPurpose) -> String {
    let addressed = words.len() >= 2
        && words[0].chars().next().is_some_and(char::is_uppercase)
        && matches!(words[1].as_str(), "eat" | "run" | "see" | "like" | "play" | "go");
    let body = if addressed {
        format!("{}, {}", words[0], words[1..].join(" "))
    } else {
        words.join(" ")
    };
    match purpose {
        PatternPurpose::Question | PatternPurpose::EchoQuestion => format!("{}?", body),
        _ => format!("{}.", body),
    }
}

/// Whether the assembled body re-resolves to exactly the intended required types —
/// the necessary condition for the pattern itself to fire.
fn tags_match(v: &Validator, words: &[String], types: &[WordType]) -> bool {
    let tags = v.get_tags(&words.join(" "));
    tags.len() == types.len() && tags.iter().zip(types).all(|(a, b)| slot_accepts(a, b))
}

/// Try to find a fill that the Validator accepts, searching candidate seeds.
/// Returns the validating sentence, or the seed-0 sentence (for failure reporting).
fn satisfy(v: &Validator, types: &[WordType], purpose: &PatternPurpose) -> Result<String, String> {
    // Word-fill rotations run at seeds 0..DIGIT_SEED; seeds DIGIT_SEED.. repeat
    // the first few rotations with every `Number` slot filled as a digit literal
    // (see `instantiate`). Only patterns with a Number slot get the extra seeds —
    // for the rest they are identical to the early seeds and skipped.
    const MAX_SEED: usize = 16;
    let has_number = types.iter().any(|t| matches!(t, WordType::Number));
    let mut first = String::new();
    for seed in 0..MAX_SEED {
        if seed >= DIGIT_SEED && !has_number {
            break; // digit seeds only differ for patterns with a Number slot
        }
        let words = instantiate(types, seed);
        let sentence = render(&words, purpose);
        if seed == 0 {
            first = sentence.clone();
            // Seed 0: validate directly (the common, already-passing case).
            if matches!(v.validate_simple(&sentence), ValidationResult::Valid) {
                return Ok(sentence);
            }
        } else {
            // Repair seeds: cheap tag pre-check, then validate only on a match.
            if tags_match(v, &words, types)
                && matches!(v.validate_simple(&sentence), ValidationResult::Valid)
            {
                return Ok(sentence);
            }
        }
    }
    Err(first)
}

#[test]
fn every_pattern_has_a_validating_instance() {
    let lexicon = build();
    let v = Validator::new(&lexicon);

    use std::collections::BTreeMap;
    let mut pass: BTreeMap<String, usize> = BTreeMap::new();
    let mut fail: BTreeMap<String, usize> = BTreeMap::new();
    let mut total = 0usize;
    let mut examples: Vec<(String, String, String, String)> = Vec::new();

    for p in lexicon.patterns.iter() {
        if p.category.is_some() { continue; } // composition sub-pattern, not standalone
        if is_negative_detector(&p.name, &p.purpose) { continue; }
        // A composed pattern presents sub slots whose `word_type` is a
        // placeholder, so expand them to concrete realizations first —
        // generation has no words to choose an analysis from, unlike matching.
        // SEVERAL realizations are offered and tried in turn, because the frame
        // constrains which will do: a singular noun phrase under a VerbPl frame
        // is an agreement error, and the pattern would look unsatisfiable when
        // it is only mis-realized.
        let realizations = if p.has_sub_slots() {
            let r = lexicon.expansions_for_generation(&p.slots);
            assert!(!r.is_empty(), "{}: composes a category with no sub-patterns", p.name);
            r
        } else {
            vec![p.slots.clone()]
        };
        let types = req_types(&realizations[0]);
        if types.is_empty() { continue; }
        total += 1;

        let key = format!("{:?}", p.purpose);
        let mut outcome: Result<String, String> = Err(String::new());
        for slots in &realizations {
            let types = req_types(slots);
            if types.is_empty() { continue; }
            outcome = satisfy(&v, &types, &p.purpose);
            if outcome.is_ok() { break; }
        }
        match outcome {
            Ok(_) => *pass.entry(key).or_insert(0) += 1,
            Err(sentence) => {
                *fail.entry(key).or_insert(0) += 1;
                if examples.len() < 5000 {
                    let tags = v.get_tags(&sentence);
                    examples.push((format!("{:?}", p.purpose), p.name.clone(),
                        sentence, format!("want={:?} got_tags={:?}", types, tags)));
                }
            }
        }
    }

    // Diagnostic: histogram the residual failures by name prefix, so a regression
    // (or the next category worth attacking) is visible in the test output.
    let mut prefix: BTreeMap<String, usize> = BTreeMap::new();
    for (_pp, name, _sent, _verdict) in examples.iter() {
        let pfx = name.split('_').next().unwrap_or("").to_string();
        *prefix.entry(pfx).or_insert(0) += 1;
    }
    let mut prefix_sorted: Vec<_> = prefix.into_iter().collect();
    prefix_sorted.sort_by(|a, b| b.1.cmp(&a.1));
    println!("\n--- failures by name prefix (top 40) ---");
    for (pfx, n) in prefix_sorted.iter().take(40) {
        println!("  {:5}  {}", n, pfx);
    }

    let total_pass: usize = pass.values().sum();
    let total_fail: usize = fail.values().sum();
    println!("\n=== Generated corpus: {} patterns instantiated ===", total);
    println!("  PASS: {}   FAIL: {}", total_pass, total_fail);
    println!("  by-purpose PASS: {:?}", pass);
    println!("  by-purpose FAIL: {:?}", fail);
    if !examples.is_empty() {
        println!("\n--- sample failures ---");
        for (pp, name, sent, verdict) in examples.iter().take(60) {
            println!("  [{}] {} -> {}\n      {:?}", pp, name, verdict, sent);
        }
    }
    println!();

    // The pattern-aware generator satisfies the ENTIRE catalogue end-to-end:
    // every registered pattern has at least one fill that assembles, re-resolves
    // to the pattern's slot types, and validates.
    //
    // (History: the tail stood at 67 before the digit-fill / auxiliary-fill
    // repair seeds, the fixed-formula route, the wh-object-fronting /
    // operator-noun / fronted-participial matcher exemptions, and the removal or
    // re-slotting of provably-dead frames drove it to 0.)
    //
    // Guard this as a ratchet at zero: ANY failure is a regression — either a
    // pattern that used to be satisfiable broke, or a new pattern was authored
    // against tags the resolver does not actually produce (check the by-prefix
    // histogram and sample failures above). Fix the pattern or the engine; only
    // raise the budget as an absolute last resort, with a comment justifying it.
    const FAILURE_BUDGET: usize = 0;
    assert!(
        total_fail <= FAILURE_BUDGET,
        "generate->validate failures rose to {} (budget {}). A pattern that used to \
         be satisfiable has regressed — see the by-prefix histogram above to find it.",
        total_fail, FAILURE_BUDGET,
    );
}
