// Negative ratchet: known-UNGRAMMATICAL sentences the validator must REJECT.
//
// This is the companion to `generated_corpus.rs`. That test is a ratchet at
// zero for FALSE REJECTS — it instantiates every pattern and fails if a
// satisfiable one stops validating. But, as CLAUDE.md notes, it "cannot see
// over-acceptance": nothing there fails when the engine starts waving GARBAGE
// through. This file closes that blind spot from the other side.
//
// A probe pass (mirroring Validator::validate exactly — downcase, split_words,
// expand_contractions, caps mask, via `is_valid`) found the engine wrongly
// ACCEPTS a real fraction of plainly-ungrammatical sentences. So there are two
// lists, and the test treats them differently:
//
//   MUST_REJECT       — the enforced ratchet at zero. Every sentence here is
//                       ungrammatical and is rejected today. If ANY of them
//                       starts validating, precision has regressed: a
//                       constraint check weakened, or a new/loosened pattern now
//                       matches junk. Fix the engine, not this list.
//
//   KNOWN_OVER_ACCEPTED — a documented QUARANTINE of sentences the engine
//                       wrongly accepts *right now* (open precision bugs). The
//                       test asserts each one still accepts, so the suite stays
//                       green — but the moment one starts rejecting (i.e. you
//                       fixed the bug), the test FAILS and tells you to PROMOTE
//                       it into MUST_REJECT. The quarantine can therefore only
//                       ever shrink; it is a to-do list with teeth.
//
// Every sentence uses only common, in-lexicon words, so a rejection reflects a
// GRAMMAR verdict, not an unknown-word artifact.

use lexicon_grammaticae::{init_patterns, Lexicon, Validator};

fn build() -> Lexicon {
    let mut lexicon = Lexicon::new();
    lexicon.load_all();
    init_patterns(&mut lexicon);
    lexicon
}

/// Ungrammatical sentences the validator correctly rejects today.
/// (sentence, error-category). Ratcheted at zero — see `must_reject_all`.
const MUST_REJECT: &[(&str, &str)] = &[
    // The embedded wh-gap fallback (2026-12-28) must not take these.
    ("She told me what happen.", "embedded-wh-gap"),
    ("She knows what the cats eats.", "embedded-wh-gap"),
    ("You told me what your sister are called.", "embedded-wh-gap"),
    ("She told me what the dog.", "embedded-wh-gap"),
    ("The dog eat the bone.", "subj-verb-agreement"),
    ("The cats is hungry.", "subj-verb-agreement"),
    ("He walk to school every day.", "3sg-agreement"),
    ("The women is here.", "irregular-plural-agreement"),
    ("She have three cat.", "have-agreement"),
    ("She don't likes it.", "do-support-agreement"),
    ("They doesn't know.", "do-support-agreement"),
    ("He did not went home.", "do-support-tense"),
    ("Him went to the store.", "subj-pronoun-case"),
    ("Me and him is friends.", "coord-subject-case"),
    ("Between you and I this works.", "coord-pronoun-case"),
    ("Whom shall dance tonight?", "wh-subject-case"),
    ("The man who run the shop is kind.", "relative-agreement"),
    ("The books on the shelf is dusty.", "pp-separated-agreement"),
    ("She wants to goes home.", "infinitive-finite"),
    ("He is more taller than me.", "double-comparative"),
    ("They was walking slowly.", "was-were-agreement"),
    ("There is many problems.", "existential-agreement"),
    ("A information about the case is needed.", "mass-noun-article"),
    ("The the dog ran.", "doubled-determiner"),
    // invented-past-tense: the regular -ed past of an irregular verb is a
    // non-word, exactly as the regular -s plural of a suppletive noun is.
    // The noun side was already guarded (is_invalid_s_plural); the verb side
    // was not, so the dynamic -ed detector manufactured a past for any base.
    // Found by crates/lexi_test chasing a model/engine disagreement, fixed by
    // verbs::is_invalid_ed_past, promoted here from KNOWN_OVER_ACCEPTED.
    ("He runned home.", "invented-past-tense"),
    ("She goed home.", "invented-past-tense"),
    ("They eated the bread.", "invented-past-tense"),
    ("The child hitted the ball.", "invented-past-tense"),
    ("She taked the book.", "invented-past-tense"),
    ("He writed a letter.", "invented-past-tense"),
    // The minimal pair for the trailing-vocative exemption. WITHOUT a comma
    // this really is an intransitive verb reaching for a direct object, and
    // must keep rejecting — the comma is the only thing that makes the
    // accepted form an address rather than an object.
    ("Wait my friend!", "intransitive-object-no-comma"),
    ("He waits the train.", "intransitive-object"),
    // wh-fronted COPULAR questions escaped agreement entirely: check_be_agreement
    // is gated behind !is_question, and the pattern that matched these is a bare
    // [QuestionWord, VerbBe, PronounSubj] slot sequence which cannot express
    // "these two must agree". Fixed by Validator::check_wh_copula_agreement.
    ("What are I?", "wh-copula-agreement"),
    ("Who are I?", "wh-copula-agreement"),
    ("What is I?", "wh-copula-agreement"),
    ("How are I?", "wh-copula-agreement"),
    ("What am they?", "wh-copula-agreement"),
    ("Who is we?", "wh-copula-agreement"),
    // The same gate hid the copula of an EMBEDDED clause inside a question.
    // The embedded-wh wave (patterns/embedded_wh_crossed.rs) authored
    // [QuestionWord, Determiner, NounSg, VerbBe] so that "Do you know what my
    // name is?" would validate, and slot patterns cannot say "these two must
    // agree" — so without Validator::check_embedded_copula_agreement the wave
    // would have made every one of these grammatical too. Caught by a negative
    // probe run against a stubbed-out wave BEFORE the patterns were committed,
    // which is the only way to tell a new leak from an old one.
    // Bare QUANTIFIER subjects. Resolver rule 0e retags these PronounSubj, but
    // the agreement table only knew we/they/you, so every one of them was
    // judged third-singular and "Both were young." rejected with the same tags
    // as "They were young.". Teaching the table both/many/several/few fixed the
    // false reject AND bought this precision: the disagreeing form must now
    // reject, where before neither direction was judged.
    ("Both was young.", "quantifier-subject-agreement"),
    ("Many was young.", "quantifier-subject-agreement"),
    ("Several was executed during the purge.", "quantifier-subject-agreement"),
    // Plural DEMONSTRATIVES reach the same arm of the agreement table as bare
    // quantifiers, and were third-singular for the same reason.
    ("These is some practical things.", "demonstrative-subject-agreement"),
    ("Those was young.", "demonstrative-subject-agreement"),
    // Numeral-noun agreement survives the loosening that let DIGITS through.
    // `check_number_agreement` now treats a numeral it cannot read as unjudged
    // rather than wrong — but a numeral it CAN read is still enforced.
    ("He won one cases.", "numeral-noun-agreement"),
    ("He won three case.", "numeral-noun-agreement"),
    ("Do you know what my name are?", "embedded-copula-agreement"),
    ("Do you know what he are?", "embedded-copula-agreement"),
    ("Did you know where they is?", "embedded-copula-agreement"),
    ("Do you remember what the dogs is?", "embedded-copula-agreement"),
    // Stripping a leading vocative must not smuggle the clause past the
    // agreement walk — the address is removed, the grammar still judged.
    ("Girl, you is my angel.", "vocative-does-not-bypass-agreement"),
    ("Doctor, they was late.", "vocative-does-not-bypass-agreement"),
    // a/an by SOUND, not by letter. These guard the fix that consolidated the
    // three copies of `starts_with_vowel_sound` into `utils`: each copy kept its
    // u-/eu-/one- exceptions BELOW an early return on the vowel letter, so the
    // exceptions never ran and the engine demanded "an university". Making them
    // reachable loosened the accept side ("A university opened." now validates),
    // so these pin the reject side. See examples/probe_vowel_sound.rs.
    ("An university opened.", "an-before-consonant-sound"),
    ("An uniform arrived.", "an-before-consonant-sound"),
    ("An european city grew.", "an-before-consonant-sound"),
    ("An one-way street appeared.", "an-before-consonant-sound"),
    ("A hour passed.", "a-before-vowel-sound"),
    ("A honest man spoke.", "a-before-vowel-sound"),
    ("A umbrella broke.", "a-before-vowel-sound"),
    // invented-plural: the regular "-s" plural of a native suppletive noun is a
    // non-word (child->children, foot->feet). Fixed 2026-07-26 by guarding both
    // the dynamic plural detector and the article+"-s"-verb nominalization rule
    // with nouns::is_invalid_s_plural; promoted here from KNOWN_OVER_ACCEPTED.
    ("The childs played outside.", "invented-plural"),
    ("The womans left.", "invented-plural"),
    ("The foots hurt.", "invented-plural"),
    ("The tooths ache.", "invented-plural"),
    ("The mouses ran.", "invented-plural"),
    ("The mans worked.", "invented-plural"),
    // det-noun-number: a singular indefinite article cannot head a plural noun.
    // Fixed 2026-07-26 by Validator::check_det_noun_number (exempts invariant
    // nouns "a species"/"a means" and premodifiers "a police officer");
    // promoted here from KNOWN_OVER_ACCEPTED.
    ("A dogs ran fast.", "det-noun-number"),
    ("An apples fell.", "det-noun-number"),
    // manner-adverb-premodifying-adjective: only degree ("very"), affirmation
    // ("truly") and viewpoint ("politically") adverbs may premodify a predicate
    // adjective — a manner-of-action adverb cannot. Fixed 2026-07-26 by
    // Validator::check_manner_adverb_predicate, which reads the new
    // lexicon::adverbs::category registry; promoted here from
    // KNOWN_OVER_ACCEPTED. The controls below guard the three licensed classes.
    ("My editor is gently bad.", "manner-adverb-premodifying-adjective"),
    ("The soup was loudly hot.", "manner-adverb-premodifying-adjective"),
    ("The teacher seems clumsily happy.", "manner-adverb-premodifying-adjective"),
    ("A cats slept.", "det-noun-number"),
    // perfect-participle: perfect aspect needs the past participle, not the
    // simple past. Fixed 2026-07-26 (Validator::check_perfect_participle);
    // promoted from KNOWN_OVER_ACCEPTED. ("...ate the meal", not "...ate lunch",
    // to dodge a separate pre-existing bare-object pattern gap.)
    ("I have saw that movie.", "perfect-participle"),
    ("She has went home.", "perfect-participle"),
    ("They had ate the meal.", "perfect-participle"),
    // bare-participle-past: a participle-only form as a finite past-tense verb
    // needs an auxiliary. Fixed 2026-07-26 (Validator::check_bare_participle_past).
    // do-support-without-main-verb: a NEGATED do-form operator requires a main
    // verb. Without the check "did"/"not" fill the VerbPast+Adverb slots of an
    // unrelated phasal-verb pattern and the string validates with no predicate.
    // Fixed 2026-07-27 by Validator::check_do_support_main_verb; promoted here
    // from KNOWN_OVER_ACCEPTED. Restricted to the NEGATED operator because "do"
    // is also a lexical verb — see the MUST_ACCEPT controls.
    ("He did not the bread.", "do-support-without-main-verb"),
    ("She does not the book.", "do-support-without-main-verb"),
    ("They do not the work.", "do-support-without-main-verb"),
    // the-the-correlative: the verbless proportional correlative is "the
    // COMPARATIVE the COMPARATIVE" ("The taller the better"). Its pattern is
    // written over bare POS slots, which cannot express "must be a comparative",
    // so it swallowed any Det+Adj+Det+Noun. Fixed 2026-07-27 by
    // Validator::check_the_the_correlative; promoted here from
    // KNOWN_OVER_ACCEPTED. Controls for the real construction are in MUST_ACCEPT.
    ("The happy the dog.", "the-the-correlative"),
    ("The red the house.", "the-the-correlative"),
    ("The humid the climate.", "the-the-correlative"),
    // trailing_embedded_question (2026-12-23) re-judges both halves; each
    // half's own error must still reject.
    ("It does not say where he live.", "embedded-question-body-agreement"),
    ("It do not say where he lives.", "embedded-question-head-agreement"),
    ("It does not says whether he lives.", "embedded-question-do-support"),
    ("She wonders whether they is ready.", "embedded-question-body-agreement"),
    // ppred compound modifier (2026-12-23): agreement still holds.
    ("Its habitat are eucalyptus forest.", "compound-predicate-agreement"),
    ("The habitats is a eucalyptus forest.", "compound-predicate-agreement"),
    // bare_compound_predicate: a verb gloss is not a compound.
    ("Booze is drink alcohol heavily.", "verb-gloss-as-compound"),
    ("Beckon is signal someone to approach.", "verb-gloss-as-compound"),
    ("The green the tree.", "the-the-correlative"),
    // stative-progressive: stative verbs resist the progressive. Fixed
    // 2026-07-27 by Validator::check_stative_progressive. Found by reading :gen
    // output ("These dark laborers were loving this book under a window.").
    // The verb list was priced against the corpus first — see
    // examples/probe_stative.rs — and excludes every stative with a common
    // dynamic sense (have/see/think/feel/taste/look/appear/weigh).
    ("He is knowing the answer.", "stative-progressive"),
    ("She is owning a car.", "stative-progressive"),
    ("They are believing the story.", "stative-progressive"),
    ("They were loving this book.", "stative-progressive"),
    // coordinated-verb-agreement: a coordinated predicate shares the subject, so
    // the second conjunct's finite verb must agree with it. Fixed 2026-07-27 in
    // TWO steps, because this was a TAGGING bug wearing an agreement hat:
    // resolver rule 5 stops mis-tagging the second conjunct's verb as a noun,
    // and then Validator::check_coordinated_verb_agreement can finally see it.
    // Promoted here from KNOWN_OVER_ACCEPTED, leaving one entry
    // (manner-adverb-on-nominal-predicate).
    ("Her donkey plays my tune and change a table.", "coordinated-verb-agreement"),
    ("The cat sleeps and open the door.", "coordinated-verb-agreement"),
    ("The teacher reads books and write a letter.", "coordinated-verb-agreement"),
    ("I seen it yesterday.", "bare-participle-past"),
    ("She gone home.", "bare-participle-past"),
    ("They done it.", "bare-participle-past"),
    // Guards the 16th systematic wave (clause_frames_extended6). A perfect
    // frame would be [VerbSg|VerbPl, VerbPast], which matches "has eaten" but
    // equally "eats made" — so that wave deliberately omits the perfect. These
    // rejected BEFORE the wave and must keep rejecting: if one starts
    // validating, a generated frame has gone too generic.
    ("The boy eats made the apple.", "bogus-perfect"),
    ("They eat made the big boy.", "bogus-perfect"),
    ("The boy is eat the apple.", "progressive-needs-participle"),
    // 2026-12-22: imperative do-not frames are licensed on a literal
    // "do not"; before that, any verb + adverb + verb matched them.
    ("Run quickly eat the cake.", "unlicensed-imperative-do-not"),
    ("Sing loudly dance.", "unlicensed-imperative-do-not"),
    // A bare "be" may follow "do not"; a finite copula may not.
    ("Do not is careless.", "do-not-finite-copula"),
    // check_demonstrative_agreement now covers "that" + a final plural.
    ("I like that cars.", "that-plural"),
    ("We stayed in that old houses.", "that-plural"),
    // Guards the Eternity-port fixes (2026-12-22): the interjection lead, the
    // zero-that complement and the new question frames judge their remainder,
    // so a bad remainder must still reject.
    ("Oh, the dogs is happy.", "interjection-lead-bad-rest"),
    ("Well, him go home.", "interjection-lead-bad-rest"),
    ("Oh, how were it?", "interjection-lead-bad-rest"),
    ("I'm sure you has a great time.", "zero-that-bad-clause"),
    ("I'm sure him will come.", "zero-that-bad-clause"),
    ("What does you like to cook?", "wh-do-to-v-agreement"),
    ("What do he like to cook?", "wh-do-to-v-agreement"),
    ("What run you like to cook?", "wh-do-to-v-operator"),
    ("How is quickly?", "wh-be-up-licensed"),
    ("What is going at?", "wh-be-ing-particle"),
    ("Those sounds fun.", "linking-that-pair-plural"),
    ("What has you been up to?", "up-to-operator-agreement"),
    ("What have he been up to?", "up-to-operator-agreement"),
    ("What have you been up in?", "up-to-literal"),
    ("What saw you decide to go?", "wh-made-causative"),
];

/// KNOWN OVER-ACCEPTANCE BUGS: ungrammatical sentences the engine wrongly
/// validates today. Each is a precision defect to be fixed and then PROMOTED to
/// MUST_REJECT. Do not add "fixes" that merely reject one string; fix the class.
///
/// The four seeded over-acceptances (invented-plural, det-noun-number,
/// perfect-participle, bare-participle-past) were all fixed and promoted into
/// MUST_REJECT on 2026-07-26. Add the next over-acceptance you find here, with a
/// one-line note on the class, so it stays visible until the engine catches it.
///
/// OPEN: the "the-the" correlative pattern accepts any Det+Adj+Det+Noun. It is
/// meant for comparative correlatives ("The harder you work, the luckier you
/// get"), where both halves are comparatives and the second is a clause. As
/// written it also swallows a bare adjective plus an unrelated noun phrase.
/// Found while bulk-importing vocabulary — the import made many more words reach
/// the pattern — but it is NOT caused by the import: these seeds use adjectives
/// the authored lexicon has always had. Fix the pattern to require comparative
/// forms, then promote all three.
/// OPEN: found by reading what the textgen generator emits. The
/// generator only speaks strings the validator accepts, so every odd sentence it
/// produces is an over-acceptance seed. Reproduce with
/// `cargo run --release --example probe_gen_quality`, which pairs each with a
/// minimal control.
///
/// Two mechanisms are already pinned down, both in `clause_is_valid`:
///   * "…and change a table" survives because the trailing "and <NP>" peel
///     (validator.rs, `is_np_tail`) accepts a run-on tail of TWO juxtaposed noun
///     phrases ([NounSg, Determiner, NounSg]) as one coordinated NP, so the whole
///     dangling conjunct is peeled away and the remainder validates.
///   * the shared-subject restore prepends a fixed "they"/"he" and accepts if
///     EITHER parses, so a 3sg subject never actually blocks a bare plural verb.
///
/// A fix for both was written and REVERTED after measurement: tightening the peel
/// alone fixed none of these, and tightening the restore as well cost 10 valid
/// corpus sentences ("Nonviolence holds that suffering … can educate and
/// transform" — after a modal the base form is right for any subject; "I was
/// compelled …" — "I" agrees like a singular for past be). A real fix has to make
/// the restore modal- and be-aware; a blunt one trades 10 false rejects for 2
/// true ones. Do not re-attempt without re-running prose_scan before/after.
const KNOWN_OVER_ACCEPTED: &[(&str, &str)] = &[
    // A manner adverb cannot postmodify a NOUN predicate — a state has no
    // manner. Still quarantined, and deliberately so: the fix was written,
    // measured, and REVERTED. Keying on `is_manner_only` correctly spared the
    // legitimate postmodifiers ("a teacher briefly / yesterday / once"), but a
    // copula + nominal + adverb pattern family is generated with "quickly" in
    // the adverb slot, so the zero ratchet broke on 16 instances, and the
    // corpus lost a real sentence (2442 -> 2441). One contrived sentence is not
    // worth a false reject in real prose.
    //
    // What would make it payable: teach the GENERATOR not to fill an adverb
    // slot after a copular nominal with a manner-only word — the pattern stays
    // satisfiable either way, it is the filler choice that is wrong — and then
    // find the corpus sentence that regressed before re-landing the check.
    ("Snow was art loudly.", "manner-adverb-on-nominal-predicate"),
];

/// Grammatical sentences that must KEEP validating. This is the recall
/// counterweight to `MUST_REJECT`: on its own a precision ratchet rewards an
/// engine that rejects everything, so every reject check added here should also
/// leave behind the minimal pairs it must NOT fire on.
///
/// Pair each entry with the reject-check it guards, and prefer a minimal pair
/// against a `MUST_REJECT` seed — one word different, opposite verdict.
const MUST_ACCEPT: &[(&str, &str)] = &[
    // Article check must read the TOKENIZED words, not the raw sentence.
    // `split_words` strips quotes/parens from token edges, so these have exactly
    // the same tags as their unpunctuated twins and must get the same verdict.
    // Before the fix, check_article_errors called sentence.split_whitespace(),
    // tested `"hour"` (leading quote → consonant sound) and rejected all four.
    // See examples/probe_bughunt.rs, which derives these as a property.
    // Controls for is_invalid_ed_past. The guard fires only where the table's
    // own past disagrees, so REGULAR pasts and the DUAL-past irregulars must
    // all survive — "dreamed"/"learned"/"burned" are ordinary English even
    // though the table records only dreamt/learnt/burnt, and "hanged" and
    // "lighted" differ from hung/lit in MEANING, not register.
    ("He walked home.", "regular-past"),
    ("She tried the cake.", "regular-past-ied"),
    ("He stopped the car.", "regular-past-doubled"),
    ("He dreamed of home.", "dual-past-irregular"),
    ("She learned the song.", "dual-past-irregular"),
    ("They burned the wood.", "dual-past-irregular"),
    ("He hanged the picture.", "dual-past-distinct-meaning"),
    ("She lighted the lamp.", "dual-past-distinct-meaning"),
    // Controls for manner_adverb_after_nominal: every OTHER adverb class may
    // postmodify a noun predicate quite happily — duration, time, affirmation,
    // frequency. Only manner is ruled out, and these prove the check knows it.
    ("She was a teacher briefly.", "duration-adverb-after-nominal"),
    ("She was a teacher yesterday.", "time-adverb-after-nominal"),
    ("He was a doctor once.", "frequency-adverb-after-nominal"),
    ("The man was a hero truly.", "affirmation-adverb-after-nominal"),
    // Controls for check_wh_copula_agreement — every correct pairing must pass,
    // or the check has simply learned to refuse wh-copular questions.
    ("What am I?", "wh-copula-agreement-control"),
    ("What are you?", "wh-copula-agreement-control"),
    ("What are they?", "wh-copula-agreement-control"),
    ("Who is he?", "wh-copula-agreement-control"),
    ("Where were they?", "wh-copula-agreement-control"),
    // Embedded wh-clauses, crossed. The matrix and embedded clauses have
    // separate subjects, so their verb forms are independent — the older
    // families varied them together and only ever authored the diagonal. Each
    // of these is a real reject a lexi_test session or probe_embedded_wh.rs
    // produced; see patterns/embedded_wh_crossed.rs.
    ("Do you know what my name is?", "embedded-wh-interrogative-matrix"),
    ("Do you remember where we met?", "embedded-wh-interrogative-matrix"),
    ("I know where he lives.", "embedded-wh-crossed-number"),
    ("I know how it works.", "embedded-wh-crossed-number"),
    ("Nobody knows what happened.", "embedded-wh-subject-gap"),
    // Controls for check_embedded_copula_agreement — the correct pairings must
    // survive, or the check has simply learned to refuse embedded copulas.
    ("Do you know what he is?", "embedded-copula-agreement-control"),
    ("Did you know where they were?", "embedded-copula-agreement-control"),
    // Harvested from logs/2026-03-08_August.md — see patterns/log_august.rs and
    // examples/probe_log_august.rs. Each was paired with a control differing in
    // one slot that already validated, which is what identified it as a missing
    // pattern rather than a mis-tagged word.
    ("Did he go to the store?", "do-support-question-complement"),
    ("Did you ever think about that?", "do-support-question-mid-adverb"),
    ("When did Martin Luther King die?", "wh-do-question-proper-noun-subject"),
    ("He has numerous connections.", "adjective-bare-plural-object"),
    ("Let us keep the issues where they are.", "let-us-hortative-complement"),
    ("Secondly, let us keep the issues where they are.", "let-us-fronted-adverb"),
    (
        "Rodenberg was never publicly confronted by medical associations.",
        "proper-noun-passive-two-adverbs",
    ),
    // Controls for the bare-quantifier agreement fix, from both sides: the
    // plural quantifiers now agree, and the AMBIGUOUS ones ("All is well" /
    // "All were freed") are left unjudged rather than forced either way, so
    // both readings must survive.
    ("Both were young.", "quantifier-subject-agreement-control"),
    ("Both were executed during the purge.", "quantifier-subject-agreement-control"),
    ("All is well.", "ambiguous-quantifier-unjudged"),
    ("All were freed.", "ambiguous-quantifier-unjudged"),
    // The numeral loosening. A DIGIT before a noun used to be reported as a
    // number-agreement failure, because the parser only reads spelled-out
    // cardinals and "cannot read" was returned as "disagrees".
    ("He won 14 of the 19 cases.", "digit-numeral-unjudged"),
    // The August RESOLUTION fixes, from the accept side. Each of these was a
    // false reject caused by one word being read as the wrong part of speech;
    // `august_log_resolution_fixes` in tests/validator_constraints.rs asserts
    // the TAGS, and these assert that the sentences now get through.
    ("Another race came by.", "another-is-a-determiner"),
    ("The other company failed.", "other-is-a-modifier"),
    ("Now we are poor people.", "modifier-after-a-copula"),
    ("And I have seen the promised land.", "noun-verb-homograph-closing-an-np"),
    ("He died behind bars in 2001.", "bare-pp-object"),
    ("Most resumed their careers.", "adverb-primary-quantifier-subject"),
    ("What does this mean?", "do-support-with-a-determiner-subject"),
    ("Louise Little was born in Grenada.", "sentence-initial-name-run"),
    ("Who was William Still?", "surname-that-is-an-ordinary-word"),
    ("Let us develop a kind of dangerous unselfishness.", "kind-of-partitive"),
    ("And what is the other bread company?", "sentence-initial-coordinator"),
    ("Finally a man of another race came by.", "fronted-adverb-plus-particle"),
    ("When and where was David Walker born?", "coordinated-wh-passive"),
    // Controls for the guards on those fixes — each is a sentence a nearby rule
    // would have broken. "very" must stay an adverb, infinitival "to" must keep
    // its verb, a capitalised conjunction and the pronoun "I" must never join a
    // name run, and a leading article is not part of a name.
    ("The boy will be very big.", "degree-adverb-control"),
    ("He learned how to drive a car.", "infinitival-to-control"),
    ("If I were you I would leave.", "name-run-excludes-function-words"),
    ("The Great Depression began.", "name-run-drops-a-leading-article"),
    // Patterns recovered from the reject log; see probe_logs.rs.
    ("What does it take now?", "wh-do-question-adverb-tail"),
    ("Don't you want to see?", "negated-inverted-question-infinitive"),
    ("Don't you want to see it?", "negated-inverted-question-infinitive"),
    ("Don't you wanna see?", "informal-reduction"),
    ("I am to be forgotten.", "be-to-passive-infinitive"),
    ("I am not to be forgotten.", "be-to-passive-infinitive"),
    ("We are made from broken hearts.", "passive-from-participial-np"),
    ("This is just who we are.", "free-relative-predicate"),
    // TRAILING vocatives. check_intransitive_object read the address as a
    // direct object of "wait"/"listen"; split_words strips the comma, so the
    // token run was identical to the must-reject pair above.
    ("Wait, my friend!", "trailing-vocative"),
    // Fronted subordinate clauses. The comma starts the MAIN clause, and
    // check_intransitive_object was reading its subject as an object of the
    // subordinate verb. Works for every subordinator, not just the ones that
    // happen to tag QuestionWord ("when") or Preposition ("after").
    ("Because the cat slept, the dog barked.", "fronted-subordination"),
    ("If the cat slept, the dog barked.", "fronted-subordination"),
    ("Although the cat slept, the dog barked.", "fronted-subordination"),
    ("While the cat slept, the dog barked.", "fronted-subordination"),
    ("Listen, my friend!", "trailing-vocative"),
    ("Sit, boy!", "trailing-vocative"),
    // Vocatives: a direct address prefixing a clause. See probe_logs.rs.
    ("Girl, you are my angel.", "leading-vocative"),
    ("Doctor, you are late.", "leading-vocative"),
    ("Son, what does it take?", "leading-vocative-question"),
    ("Stop, thief!", "imperative-plus-vocative"),
    // NOT listed: "Wait, my friend!". It rejects, but for an unrelated open
    // bug — check_intransitive_object reads the trailing vocative as a direct
    // object of "wait" and suggests "wait for my friend". The vocative work
    // here is about a LEADING address; a trailing one needs the reject checks
    // to learn about vocatives too.
    ("An \"hour\" passed.", "article-check-punctuation-invariance"),
    ("An (apple) fell.", "article-check-punctuation-invariance"),
    ("The man ate an \"apple\".", "article-check-punctuation-invariance"),
    ("The woman found an (heir).", "article-check-punctuation-invariance"),
    // Same class, sentence-type edition. A wholly-quoted question is how
    // dialogue appears in prose; the wrapping mark used to hide both the
    // terminal '?' and the wh-word from the raw-string tests, so the sentence
    // was not routed as a question at all. Fixed by Validator::unwrap_wrapped.
    // See examples/probe_invariance.rs family E.
    ("\"Did the dog bark?\"", "quoted-dialogue-question"),
    ("\"What did he say?\"", "quoted-dialogue-question"),
    // Negation must be read off the TOKENS. A raw contains(" not ") needs a
    // literal space on both sides, so a sentence-final negator was missed and
    // the sentence skipped the negative route. See probe_invariance family D.
    ("She is not here.", "sentence-final-negator-routing"),
    ("He does not care.", "sentence-final-negator-routing"),
    ("They were not late.", "sentence-final-negator-routing"),
    // check_manner_adverb_predicate: the three adverb classes that ARE licensed
    // to premodify a predicate adjective. Minimal pairs against
    // "My editor is gently bad." above — same frame, different adverb class.
    ("My editor is very bad.", "degree-adverb-premodifier"),
    ("My editor is extremely bad.", "degree-adverb-premodifier"),
    ("My editor is truly bad.", "affirmation-adverb-premodifier"),
    ("The movement was politically hostile.", "viewpoint-adverb-premodifier"),
    ("The planter was notoriously cruel.", "evaluative-adverb-premodifier"),
    ("His motives were purely financial.", "degree-reading-of-manner-adverb"),
    ("The soup was hot.", "bare-predicate-adjective"),
    // Do-support negation. The past family only had PRONOUN-object patterns, so
    // these were rejected while the present-tense counterpart validated; see
    // patterns/negation.rs. Recovered 3 real corpus sentences.
    ("He did not walk home.", "past-do-support-negation"),
    ("He did not eat the bread.", "past-do-support-negation"),
    ("The teacher did not eat the bread.", "past-do-support-negation"),
    ("He does not walk home.", "present-do-support-negation"),
    // check_do_support_main_verb controls: LEXICAL "do" (no negator) must pass,
    // as must ellipsis, adverb interposition, and negated inverted questions.
    ("He did the work.", "lexical-do"),
    ("She does the dishes.", "lexical-do"),
    ("He did not do the work.", "negated-lexical-do"),
    ("He did not really eat the bread.", "adverb-interposition"),
    ("Did he not eat the bread?", "negated-inverted-question"),
    // check_the_the_correlative controls: the genuine proportional correlative,
    // including the forms whose first half tags Adverb rather than Adjective.
    ("The taller the better.", "proportional-correlative"),
    ("The bigger the house.", "proportional-correlative"),
    ("The more the merrier.", "proportional-correlative"),
    ("The sooner the better.", "proportional-correlative"),
    ("The harder he tries the worse it gets.", "finite-correlative"),
    // check_stative_progressive controls: dynamic verbs take the progressive
    // freely, statives are fine in the simple tenses, the excluded verbs keep
    // their dynamic sense, and a GERUND PREDICATE NOMINAL is not a progressive.
    ("They were reading this book.", "dynamic-progressive"),
    ("He is building a house.", "dynamic-progressive"),
    ("They loved this book.", "stative-simple-past"),
    ("He knows the answer.", "stative-simple-present"),
    ("He is having lunch.", "dynamic-sense-of-have"),
    ("She was looking down.", "dynamic-sense-of-look"),
    ("The trick is owning the land.", "gerund-predicate-nominal"),
    ("The problem is knowing when to stop.", "gerund-predicate-nominal"),
    // check_coordinated_verb_agreement controls: the agreeing counterparts, a
    // shared modal licensing the base form, a second conjunct with its own
    // subject, and a coordinated NP whose member is a noun/verb homograph.
    ("Her donkey plays my tune and changes a table.", "coordinated-verb-agreement"),
    ("The cat sleeps and opens the door.", "coordinated-verb-agreement"),
    ("The cats sleep and open the door.", "coordinated-verb-agreement"),
    ("Suffering can educate and transform.", "shared-modal-base-form"),
    ("He can sing and dance.", "shared-modal-base-form"),
    ("The cat sleeps and the dog barks.", "own-subject-second-clause"),
    ("She wrote books and taught school.", "past-tense-no-agreement"),
    ("He bought bread and milk.", "coordinated-np"),
    // Resolver rule 0-pn2c: invariant-past verb after a singular subject.
    ("He read the book.", "invariant-past-verb"),
    // check_det_noun_number: invariant nouns and premodifiers keep "a".
    ("A species survives.", "invariant-noun-article"),
    ("A police officer arrived.", "plural-premodifier-article"),
    // check_perfect_participle / check_bare_participle_past.
    ("I have seen it.", "correct-perfect-participle"),
    ("I saw it.", "correct-simple-past"),
    // Controls for the 2026-12-22 seeds.
    ("Do not be careless.", "do-not-bare-copula"),
    ("Don't be silly.", "do-not-bare-copula"),
    ("I like that car.", "that-singular"),
    // The knowledge answers Aeterna hands Intellectus (2026-12-23).
    ("The koala is a herbivore.", "dialectal-h-article"),
    ("The koala is an herbivore.", "dialectal-h-article"),
    ("A bee likes an herb.", "dialectal-h-article"),
    ("The available information does not say whether a dog is a cat.", "embedded-question"),
    ("The available information does not say where the koala lives.", "embedded-question"),
    ("I wonder why she left.", "embedded-question"),
    ("Its habitat is eucalyptus forest.", "compound-predicate"),
    ("Its habitats are eucalyptus forest and woodland.", "compound-predicate"),
    ("A bovine is an ungulate.", "bovine-noun"),
    ("A bass is a fish.", "bass-noun"),
    ("Astonishment is great surprise.", "adjective-predicate-nominal"),
    ("A brat is a badly behaved child.", "adjective-predicate-nominal"),
    // A conversation with Aeterna, 2026-12-28: three of its replies.
    ("I don't know that one.", "pronoun-one"),
    ("That one is broken.", "pronoun-one"),
    ("I know that one person.", "pronoun-one-control"),
    ("She knows that one plus one is two.", "pronoun-one-control"),
    ("No — a whale is a mammal.", "interjection-dash"),
    ("No—a whale is a mammal.", "interjection-dash"),
    ("You haven't told me what your sister is called.", "embedded-wh-gap"),
    ("She told me what happened.", "embedded-wh-gap"),
];

#[test]
fn must_accept_all() {
    let lexicon = build();
    let v = Validator::new(&lexicon);

    let mut lost: Vec<(&str, &str)> = Vec::new();
    for &(sentence, category) in MUST_ACCEPT {
        if !v.is_valid(sentence) {
            lost.push((category, sentence));
        }
    }

    if !lost.is_empty() {
        eprintln!(
            "\n=== RECALL REGRESSION: {} grammatical sentence(s) now reject ===",
            lost.len()
        );
        for (cat, s) in &lost {
            eprintln!("  [{}] {:?}  -> {:?}", cat, s, v.validate(s).grammar_issues);
        }
        eprintln!(
            "\nA reject check is over-firing. Each of these is grammatical and is the \n\
             minimal-pair CONTROL for one of the checks guarding MUST_REJECT — tighten \n\
             the check's guards rather than deleting the seed."
        );
    }

    assert!(
        lost.is_empty(),
        "{} grammatical sentence(s) wrongly rejected (budget 0) — see stderr above.",
        lost.len()
    );
}

#[test]
fn must_reject_all() {
    let lexicon = build();
    let v = Validator::new(&lexicon);

    let mut leaked: Vec<(&str, &str)> = Vec::new();
    for &(sentence, category) in MUST_REJECT {
        if v.is_valid(sentence) {
            leaked.push((category, sentence));
        }
    }

    if !leaked.is_empty() {
        eprintln!("\n=== OVER-ACCEPTANCE REGRESSION: {} garbage sentence(s) now validate ===", leaked.len());
        for (cat, s) in &leaked {
            eprintln!("  [{}] {:?}", cat, s);
        }
        eprintln!(
            "\nThese are ungrammatical and used to be rejected. Some constraint check \n\
             weakened, or a pattern was loosened enough to match junk. Fix the engine \n\
             (find the responsible check/pattern) rather than deleting the seed."
        );
    }

    // Ratchet at zero: every MUST_REJECT sentence must stay rejected.
    assert!(
        leaked.is_empty(),
        "{} known-bad sentence(s) wrongly validated (budget 0) — see stderr above.",
        leaked.len()
    );
}

#[test]
fn known_over_acceptance_quarantine_is_honest() {
    let lexicon = build();
    let v = Validator::new(&lexicon);

    // Each quarantined sentence must STILL wrongly accept. If one now rejects,
    // the underlying precision bug was (at least partly) fixed — great — but the
    // ratchet has to record that: promote it to MUST_REJECT so a future
    // regression is caught.
    let mut fixed: Vec<(&str, &str)> = Vec::new();
    for &(sentence, category) in KNOWN_OVER_ACCEPTED {
        if !v.is_valid(sentence) {
            fixed.push((category, sentence));
        }
    }

    if !fixed.is_empty() {
        eprintln!("\n=== GOOD NEWS: {} quarantined sentence(s) now correctly REJECT ===", fixed.len());
        for (cat, s) in &fixed {
            eprintln!("  [{}] {:?}", cat, s);
        }
        eprintln!(
            "\nMove each of these from KNOWN_OVER_ACCEPTED into MUST_REJECT so the \n\
             gain is protected as a ratchet. The quarantine only ever shrinks."
        );
    }

    assert!(
        fixed.is_empty(),
        "{} quarantined over-acceptance(s) are now fixed — promote them to MUST_REJECT (see stderr).",
        fixed.len()
    );
}

#[test]
fn lists_are_disjoint() {
    // Hygiene: a sentence cannot be both an enforced reject and a known bug.
    for &(bad, _) in KNOWN_OVER_ACCEPTED {
        assert!(
            !MUST_REJECT.iter().any(|&(s, _)| s == bad),
            "{:?} appears in both MUST_REJECT and KNOWN_OVER_ACCEPTED",
            bad
        );
    }
}

/// Sentence TYPE must be a property of the sentence, not of the punctuation
/// wrapped around it or of where the negator happens to sit.
///
/// This asserts the classification directly rather than `is_valid`, because
/// both bugs it guards left the verdict alone for most inputs — an
/// `is_valid`-only test passes with the fix stubbed out and tests nothing.
/// The pairing is the control: each wrapped/edge form is checked against the
/// bare twin that resolves to identical tags.
#[test]
fn sentence_type_ignores_wrapping_and_negator_position() {
    let lexicon = build();
    let v = Validator::new(&lexicon);

    // A wholly-quoted question is still a question (Validator::unwrap_wrapped).
    for bare in [
        "What did he say?",
        "Where did they go?",
        "Who broke the window?",
        "Did the dog bark?",
        "Is she running?",
    ] {
        assert!(v.validate(bare).is_question, "{bare:?} should be a question");
        for wrapped in [format!("\"{bare}\""), format!("'{bare}'"), format!("({bare})")] {
            assert!(
                v.validate(&wrapped).is_question,
                "{wrapped:?} lost its question type; sentence type must be read off \
                 the unwrapped sentence, not the raw string"
            );
        }
    }

    // ...but only a WHOLE-sentence wrapper is stripped. A narrative clause that
    // merely CONTAINS a quoted question stays declarative.
    assert!(
        !v.validate("He asked, \"What did he say?\"").is_question,
        "a declarative that quotes a question must not become a question itself"
    );

    // The ARITHMETIC path returns early, before the sentence-type block, so it
    // needs the same unwrapped string — otherwise a quoted sum reports a
    // different is_exclamation from its bare twin.
    for bare in ["2 + 2 = 4!", "two plus two equals four!"] {
        assert!(v.validate(bare).is_exclamation, "{bare:?} should be an exclamation");
        let wrapped = format!("\"{bare}\"");
        assert!(
            v.validate(&wrapped).is_exclamation,
            "{wrapped:?} lost its exclamation flag: the arithmetic early return \
             must read the unwrapped sentence too"
        );
    }
    assert!(!v.validate("2 + 2 = 4").is_exclamation);

    // A negator is a negator wherever it falls (is_negative reads the tokens).
    for s in [
        "She is not.",
        "She is not here.",
        "They were not.",
        "He does not care.",
        "He doesn't care.",
        "The dog never barked.",
        "There is no problem.",
    ] {
        assert!(v.validate(s).is_negative, "{s:?} should be negative");
    }
    for s in ["She is here.", "The dog barked.", "He cares."] {
        assert!(!v.validate(s).is_negative, "{s:?} should not be negative");
    }
}
