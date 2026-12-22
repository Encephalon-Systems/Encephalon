// Regression tests for the validator's reject-only constraint checks added to
// improve generated-speech quality: modal + base-form agreement and
// subject-pronoun-as-object case. Each check must reject the clear error while
// leaving valid constructions (including subject-auxiliary inversion) alone.

use lexicon_grammaticae::{init_patterns, resolve_like_validator, Lexicon, Validator, WordType};

fn validator(lex: &Lexicon) -> Validator<'_> {
    Validator::new(lex)
}

fn build() -> Lexicon {
    let mut lexicon = Lexicon::new();
    lexicon.load_all();
    init_patterns(&mut lexicon);
    lexicon
}

#[test]
fn modal_requires_base_form() {
    let lex = build();
    let v = validator(&lex);

    // A modal followed by a finite verb is rejected ("could were", "can are").
    assert!(!v.is_valid("tall systems could were fearless"));
    assert!(!v.is_valid("the dogs can are running"));

    // The base form after a modal is fine — including "be" itself.
    assert!(v.is_valid("the dog could be happy"));
    assert!(v.is_valid("the dogs can run"));

    // Homograph safety: a base form that coincides with a past form must NOT be
    // flagged ("could read" is correct, not "could reads").
    assert!(v.is_valid("she could read"));
}

#[test]
fn bare_infinitive_modal_rejects_stray_to() {
    // KB-driven frame check: a modal whose function-word frame is a *bare*
    // infinitive (can/could/will/would/shall/should/may/might/must) never
    // combines with the infinitive marker "to".
    let lex = build();
    let v = validator(&lex);

    // "will to eat" / "can to swim" are frame violations — rejected.
    assert!(!v.is_valid("they will to eat"));
    assert!(!v.is_valid("you can to swim"));

    // "ought" is exempt: its KB frame IS a to-infinitive, so "ought to" is fine
    // and must not be swept up by the same check.
    assert!(v.is_valid("they ought to eat"));

    // Plain bare-infinitive modals are unaffected (no "to" after the modal).
    assert!(v.is_valid("they can eat"));
    assert!(v.is_valid("she must go"));
    assert!(v.is_valid("we should be ready"));

    // The infinitive marker is only flagged directly after the modal: a modal +
    // verb + "to"-infinitive elsewhere in the clause is fine.
    assert!(v.is_valid("they will want to eat"));
}

#[test]
fn to_infinitive_modal_requires_its_to() {
    // The mirror of the bare-infinitive rule: "ought", whose KB frame IS a
    // to-infinitive, must NOT appear with a bare verb — "he ought go" is a frame
    // violation, rejected with the "to" restored.
    let lex = build();
    let v = validator(&lex);

    // Bare verb after "ought" is rejected (both subject persons, incl. an adverb).
    assert!(!v.is_valid("they ought eat"));
    assert!(!v.is_valid("he ought run"));
    assert!(!v.is_valid("they ought eat quickly"));

    // With "to" it validates — for I/you/we/they AND he/she/it, and under
    // negation. ("she ought to apologize" is the case the PronounSubj-only
    // patterns used to miss.)
    assert!(v.is_valid("they ought to eat"));
    assert!(v.is_valid("he ought to eat"));
    assert!(v.is_valid("she ought to apologize"));
    assert!(v.is_valid("they ought not to eat"));
    assert!(v.is_valid("he ought not to eat"));

    // The added "ought to" patterns use a generic Auxiliary slot, but a
    // bare-infinitive modal in that same shape stays rejected by the frame check
    // — the acceptance did not open a hole for "will to" / "should not to".
    assert!(!v.is_valid("he will to eat"));
    assert!(!v.is_valid("he should not to eat"));
}

#[test]
fn subject_pronoun_as_object_is_rejected() {
    let lex = build();
    let v = validator(&lex);

    // SVO with a subject-form pronoun in object position is rejected, including
    // inside a coordinated clause.
    assert!(!v.is_valid("the dog barked but the cat chased they"));

    // The object form is accepted.
    assert!(v.is_valid("the dog barked but the cat chased them"));
    assert!(v.is_valid("the cat chased them"));

    // A present participle is transitive too ("chasing they" -> them).
    assert!(!v.is_valid("the boy is chasing they"));
    assert!(v.is_valid("the boy is chasing them"));
}

#[test]
fn subject_auxiliary_inversion_is_not_a_case_error() {
    let lex = build();
    let v = validator(&lex);

    // "So do I" / "Neither do they" invert the auxiliary before the subject —
    // the trailing pronoun is correctly the subject, not an object.
    assert!(v.is_valid("So do I."));
    assert!(v.is_valid("Neither do they."));
}

#[test]
fn subject_be_form_must_agree() {
    let lex = build();
    let v = validator(&lex);

    // Plural subject + singular be-form is rejected (including in a coordinated
    // clause, which is how the generator slipped "they was" through).
    assert!(!v.is_valid("the dogs was running"));
    assert!(!v.is_valid("we is ready"));
    assert!(!v.is_valid("the blueprint is essaying or they was frying"));
    // "I" / 3rd-sg pronoun mismatches.
    assert!(!v.is_valid("i are late"));
    assert!(!v.is_valid("she are happy"));

    // Correct agreement stays valid.
    assert!(v.is_valid("the dogs were running"));
    assert!(v.is_valid("we are ready"));
    assert!(v.is_valid("i am late"));
    assert!(v.is_valid("she is happy"));
}

#[test]
fn be_agreement_spares_subjunctive_and_gerund_subjects() {
    let lex = build();
    let v = validator(&lex);

    // Subjunctive "were" with a singular subject is not a disagreement.
    assert!(v.is_valid("if i were you i would go"));
    // A gerund-phrase subject is notionally singular, so a plural object noun
    // inside it must not force "are": "reading books is useful".
    assert!(v.is_valid("reading books is useful"));
    // 2nd-person "you" always takes were/are.
    assert!(v.is_valid("you were late"));
}

// Capitalization rule (d) in `resolve_sentence`: a mid-sentence capitalized
// token that the names module registers takes its name reading, even though its
// common-word reading is primary. Before this, "the house that Jack built"
// tagged "jack" as a verb (to jack) and the sentence was rejected.

#[test]
fn mid_sentence_capitalized_homograph_names_resolve_as_names() {
    let lex = build();
    let v = validator(&lex);

    // Object-gap relative: the name is the embedded subject, the position where
    // a verb reading is locally plausible and used to win.
    assert!(v.is_valid("The house that Jack built collapsed."));
    assert!(v.is_valid("The book that Bill wrote sold well."));
    assert!(v.is_valid("The dog that Mark trained won."));
    assert!(v.is_valid("The letter that Dawn signed arrived."));

    // Object position.
    assert!(v.is_valid("She thanked Grant warmly."));
    assert!(v.is_valid("I saw Jack yesterday."));
}

#[test]
fn name_promotion_spares_the_ordinary_word_reading() {
    let lex = build();
    let v = validator(&lex);

    // Rule (d) is keyed on a mid-sentence capital, so lowercase homographs keep
    // their common-word reading and still parse as verbs/nouns.
    assert!(v.is_valid("the nurses chase the dog"));
    assert!(v.is_valid("i mark the paper"));
    assert!(v.is_valid("she rose from the chair"));
    assert!(v.is_valid("he paid the bill today"));

    // A promoted name is still a 3rd-singular subject, so it must not buy
    // acceptance for a disagreeing verb.
    assert!(!v.is_valid("Jack own a house."));
    assert!(!v.is_valid("Him saw Jack yesterday."));
}

// Prepositional "for" + a plural-noun/3sg-verb homograph object. This was
// chicken-and-egg: "details" tagged as a finite verb because "for" was still a
// conjunction (a conjunction predicts a clause), and "for" stayed a conjunction
// because its object did not look like a noun phrase. Rule 1c now accepts a
// noun-capable verb-tagged object and repairs its tag.

#[test]
fn prepositional_for_takes_a_homograph_noun_object() {
    let lex = build();
    let v = validator(&lex);

    assert!(v.is_valid("She asked for details."));
    assert!(v.is_valid("They fought for jobs."));
    assert!(v.is_valid("He gained vocational skills."));

    // The verb reading of the same words must survive — these are homographs,
    // and the noun reading must not become the only one.
    assert!(v.is_valid("she details the plan"));
    assert!(v.is_valid("he rights the wrong"));
    assert!(v.is_valid("he acts strangely"));

    // Scrub fallout guard: "skilled" must stay taggable as an adjective now
    // that "skill" is no longer a verb it could inflect from.
    assert!(v.is_valid("the skilled worker left"));
}

// Lexicon/thesaurus drift: 55 everyday adjectives (obvious, worthy, safe,
// fellow, still…) had no Adjective reading in the word lists even though most
// were already adjective headwords in the thesaurus. Adding them exposed rule
// 0-np (headless determiner phrase) — see resolve_sentence.

#[test]
fn infinitival_to_retags_a_noun_verb_homograph_as_a_verb() {
    // Resolver rule 0-inf: after an infinitival "to", a noun/verb homograph
    // ("run", "work") that used to default to its NOUN reading — silently
    // breaking the infinitive — now tags as a verb. Assert the TAGS, not
    // is_valid: most of these validate either way, so only a tag check proves the
    // rule fires. (v.validate re-resolves via the exact validator path.)
    use WordType::*;
    let lex = build();
    let v = validator(&lex);

    // Licensed by a modal / verb / predicate adjective -> "run" is a verb.
    assert_eq!(v.validate("they ought to run").tags[3], VerbPl, "ought to RUN");
    assert_eq!(v.validate("they want to run").tags[3], VerbPl, "want to RUN");
    assert_eq!(v.validate("he tries to run").tags[3], VerbPl, "tries to RUN");
    assert_eq!(v.validate("it is easy to run").tags[4], VerbPl, "easy to RUN");

    // A pure verb after "to" was already a verb — unchanged.
    assert_eq!(v.validate("they want to eat").tags[3], VerbPl, "want to EAT");

    // Guard 1: a determiner right after "to" keeps the prepositional noun reading.
    assert_eq!(v.validate("he went to the store").tags[4], NounSg, "to the STORE");

    // Guard 2: a noun before "to" is not an infinitive licensor, so the SAME
    // homograph stays a noun ("the key to run" = a prepositional phrase).
    assert_eq!(v.validate("the key to run").tags[3], NounSg, "the key to RUN");
}

#[test]
fn everyday_adjectives_have_an_adjective_reading() {
    let lex = build();
    let v = validator(&lex);

    assert!(v.is_valid("the obvious answer arrived"));
    assert!(v.is_valid("a worthy cause"));
    assert!(v.is_valid("the safe place"));
    assert!(v.is_valid("a fellow traveler arrived"));
    assert!(v.is_valid("he is stupid"));
    assert!(v.is_valid("a lively debate followed"));
}

#[test]
fn a_determiner_phrase_keeps_a_head_and_a_verb() {
    let lex = build();
    let v = validator(&lex);

    // The adjective is the head; the word after it is the clause's verb. Both
    // "left" and "holds" have noun senses, which is what fooled the tagger.
    assert!(v.is_valid("the fellow left"));
    assert!(v.is_valid("a safe holds the gold"));

    // Genuinely-headed phrases must be untouched.
    assert!(v.is_valid("the quick brown fox jumped"));
    assert!(v.is_valid("the civil rights movement grew"));
    assert!(v.is_valid("a box holds the gold"));

    // "the + comparative" is headless BY DESIGN — rule 0-np must not nominalize
    // the comparative here.
    assert!(v.is_valid("The harder you work the luckier you get."));
    assert!(v.is_valid("The taller the better."));

    // The pre-existing noun/verb/adverb senses of the new adjectives survive.
    assert!(v.is_valid("he is still here"));
    assert!(v.is_valid("they live in london"));
    assert!(v.is_valid("the sound carries"));
    assert!(v.is_valid("she can direct the film"));
}

// Roman numerals read as numbers, and the postposed identifying numeral
// ("chapter 4", "volume III") that makes them usable. The numeral is absorbed
// into its head by collapse_np_runs, so every existing NounSg/ProperNoun slot
// accepts a designation without the shape being re-authored per clause frame.

#[test]
fn roman_numerals_are_numbers() {
    let lex = build();
    let v = validator(&lex);

    // Assert the TAG, not just validity: these sentences also validate when the
    // numeral is mis-read as a name (the caps rule would claim "IV" as an
    // acronym), so asserting is_valid alone would pass either way and test
    // nothing.
    let tag_of = |s: &str, i: usize| v.validate(s).tags[i].clone();
    assert_eq!(tag_of("Article IV protects the right.", 1), WordType::Number);
    assert_eq!(tag_of("Chapter IV explains the method.", 1), WordType::Number);
    assert_eq!(tag_of("The book has volume III.", 4), WordType::Number);
    assert_eq!(tag_of("She counted to XII.", 3), WordType::Number);
    assert_eq!(tag_of("Henry VIII had six wives.", 1), WordType::Number);

    assert!(v.is_valid("Article IV protects the right."));
    assert!(v.is_valid("The book has volume III."));
    assert!(v.is_valid("She counted to XII."));
    assert!(v.is_valid("Chapter IV explains the method."));
    // A regnal number is absorbed into the name it identifies.
    assert!(v.is_valid("Henry VIII had six wives."));
    assert!(v.is_valid("Pope John XXIII opened the council."));
}

#[test]
fn roman_numerals_do_not_eat_names_or_initials() {
    let lex = build();
    let v = validator(&lex);

    // Two-letter capitalized tokens are how novel names are inferred; "Xi" is a
    // name, "XI" is 11. Only ALL CAPS marks the numeral, and the durable
    // per-word path is restricted to 3+ characters.
    assert_eq!(v.validate("Xi Jinping spoke.").tags[0], WordType::ProperNoun);
    assert_eq!(v.validate("Li Wei arrived.").tags[0], WordType::ProperNoun);
    assert!(v.is_valid("Xi Jinping spoke."));
    assert!(v.is_valid("Li Wei arrived."));
    assert!(v.is_valid("Malcolm X spoke there."));
    assert!(v.is_valid("Martin Luther King spoke."));

    // Ordinary words that happen to parse as Roman numerals keep their real
    // reading — "mix" is MIX = 1009, but the registered lookup wins.
    assert!(v.is_valid("she can mix the paint"));
}

#[test]
fn a_postposed_numeral_identifies_its_head() {
    let lex = build();
    let v = validator(&lex);

    assert!(v.is_valid("He opened volume 3."));
    assert!(v.is_valid("The teacher explained chapter 4."));
    assert!(v.is_valid("They boarded flight 19."));
    assert!(v.is_valid("The soldier joined division 5."));

    // A numeral that PREMODIFIES a following noun is a quantifier, not an
    // identifier, and must not be absorbed into the preceding noun.
    assert!(v.is_valid("She bought four books."));
    // A spoken decimal is Number + NounSg + Number; "point three" must not
    // collapse or the decimal patterns stop matching.
    assert!(v.is_valid("the boy is one point three"));
}

#[test]
fn singular_article_on_plural_noun_is_rejected() {
    let lex = build();
    let v = validator(&lex);

    // "a"/"an" cannot head a plural noun phrase.
    assert!(!v.is_valid("a dogs ran fast"));
    assert!(!v.is_valid("an apples fell"));
    assert!(!v.is_valid("a cats slept"));
    // Also caught inside a coordinated clause (the multi-clause reject gate).
    assert!(!v.is_valid("the cat slept and a dogs ran"));

    // Invariant / uncountable nouns carry a plural-form surface but take "a":
    // these must NOT be swept up.
    assert!(v.is_valid("a species survived"));
    assert!(v.is_valid("a crossroads appeared"));
    // A collective irregular plural with a singular count sense — "a people" (a
    // nation) — is valid; "people" is the plural of "person" but heads a
    // singular NP here. (Real corpus false-reject: "we, as a people, will...")
    assert!(v.is_valid("we are a people"));

    // A plural PREMODIFIER of a singular head is fine ("a police officer", "a
    // sports car") — the head, not the modifier, sets the number.
    assert!(v.is_valid("a police officer came"));
    assert!(v.is_valid("a sports car raced"));

    // Quantifier between the article and the noun is fine ("a few dogs", "a
    // dozen eggs"), as are the number-neutral determiners and the singular.
    assert!(v.is_valid("a few dogs ran fast"));
    assert!(v.is_valid("a dozen eggs broke"));
    assert!(v.is_valid("the dogs ran fast"));
    assert!(v.is_valid("some dogs ran fast"));
    assert!(v.is_valid("a dog ran fast"));
}

#[test]
fn perfect_tense_requires_the_past_participle() {
    let lex = build();
    let v = validator(&lex);

    // have/has/had + simple-past-only form is rejected (use the participle).
    assert!(!v.is_valid("I have saw the movie"));
    assert!(!v.is_valid("she has went home"));
    assert!(!v.is_valid("they had ate the meal"));
    assert!(!v.is_valid("I have never saw it"));

    // The correct perfect (with the participle) validates.
    assert!(v.is_valid("I have seen the movie"));
    assert!(v.is_valid("she has gone home"));
    assert!(v.is_valid("they had eaten the meal"));
    assert!(v.is_valid("I have never seen it"));

    // Possessive "have" + a noun that happens to spell a simple past is untouched.
    assert!(v.is_valid("I have a saw"));
    assert!(v.is_valid("she had a book"));

    // "have got" is a standard idiom (possession / "have got to") — never demand
    // "gotten". (Real corpus false-reject: "we've got to stay together".)
    assert!(v.is_valid("we have got to stay together"));
    assert!(v.is_valid("I have got a car"));

    // A verb with two pasts takes its regular one as a participle too. These
    // were rejected with "Did you mean 'wrought'" (corpus: "Marta had worked
    // at the bakery for eleven years, ...").
    for s in ["she had worked hard", "she had worked at the bakery for years",
              "she had showed us the way", "he had mowed the lawn", "she had proved the point",
              "the plants had thrived in the sun", "the river had swelled after the rain"] {
        assert!(v.is_valid(s), "{s}");
    }
    // The strong forms still validate, and a strong verb's simple past is
    // still caught.
    assert!(v.is_valid("she had shown us the way"));
    assert!(v.is_valid("he had mown the lawn"));
    assert!(!v.is_valid("she had swam across"));
    assert!(!v.is_valid("he had wrote a letter"));
}

#[test]
fn bare_past_participle_needs_an_auxiliary() {
    let lex = build();
    let v = validator(&lex);

    // A participle-only form as a finite past, on a pronoun subject, is rejected.
    assert!(!v.is_valid("I seen it yesterday"));
    assert!(!v.is_valid("she gone home"));
    assert!(!v.is_valid("they done it"));

    // The two grammatical repairs both validate.
    assert!(v.is_valid("I saw it yesterday"));
    assert!(v.is_valid("I have seen it"));
    assert!(v.is_valid("she has gone home"));

    // A participle after a real auxiliary (perfect OR passive) is fine, and a
    // reduced relative on a NOUN (not a pronoun) must NOT be swept up.
    assert!(v.is_valid("the movie was seen by millions"));
    assert!(v.is_valid("the book seen by many is old"));

    // Forms whose participle equals the simple past stay valid as finite pasts.
    assert!(v.is_valid("I slept well"));
    assert!(v.is_valid("I bent the rod"));

    // Forms whose participle equals the BASE ("become", "run", "come") are valid
    // PRESENT tense on a pronoun subject and must not be flagged. (Real corpus
    // false-reject: "the day we become silent".)
    assert!(v.is_valid("we become silent"));
    assert!(v.is_valid("they run every day"));
    assert!(v.is_valid("we come here often"));
}

#[test]
fn singular_determiner_makes_an_invariant_noun_singular() {
    // Resolver rule 0-pn2b: "species", "means", "series", "crossroads" have one
    // form for both numbers and the lexicon registers it as NounPl, so "a
    // species survives" put a NounPl subject before a singular verb and the
    // agreement walk rejected it — with EMPTY grammar_issues, which is what made
    // this false-reject so hard to spot. The determiner is the only number
    // signal such a noun carries, so it decides.
    //
    // Assert the TAGS: the point of the rule is the noun's number, and an
    // is_valid-only test would pass for the wrong reason if some other pattern
    // happened to match the plural tagging.
    use WordType::*;
    let lex = build();
    let v = validator(&lex);

    // Singular determiner -> NounSg, and the singular verb now agrees.
    assert_eq!(v.validate("a species survives").tags[1], NounSg, "A species");
    assert_eq!(v.validate("a means exists").tags[1], NounSg, "A means");
    assert_eq!(v.validate("every species survives").tags[1], NounSg, "EVERY species");

    // The determiner is found past an adjective run.
    assert_eq!(
        v.validate("a rare species survives").tags[2],
        NounSg,
        "a rare SPECIES",
    );

    // Explicitly plural determiner -> NounPl.
    assert_eq!(v.validate("these species survive").tags[1], NounPl, "THESE species");
    assert_eq!(v.validate("many species survive").tags[1], NounPl, "MANY species");

    // Guard: "the" is number-neutral and must not be touched — both readings of
    // "the species survive(s)" are correct English.
    assert_eq!(v.validate("the species survives").tags[1], NounPl, "THE species");

    // Guard: a normal count noun is unaffected by the rule.
    assert_eq!(v.validate("a dog barks").tags[1], NounSg, "a DOG");
    assert_eq!(v.validate("these dogs bark").tags[1], NounPl, "these DOGS");

    // The verdict the tag change was for.
    assert!(v.is_valid("a species survives"), "a species survives");
}

#[test]
fn manner_adverbs_cannot_premodify_a_predicate_adjective() {
    // Validator::check_manner_adverb_predicate, reading the adverb category
    // registry. Only degree / affirmation / viewpoint adverbs may fill the slot.
    let lex = build();
    let v = validator(&lex);

    // Manner-of-action adverb -> reject.
    assert!(!v.is_valid("my editor is gently bad"), "is GENTLY bad");
    assert!(!v.is_valid("the soup was loudly hot"), "was LOUDLY hot");

    // The three licensed classes -> accept. These are the minimal pairs; a rule
    // that fails them is over-firing, not stricter.
    assert!(v.is_valid("my editor is very bad"), "degree");
    assert!(v.is_valid("my editor is truly bad"), "affirmation");
    assert!(v.is_valid("the movement was politically hostile"), "viewpoint");
    assert!(v.is_valid("his motives were purely financial"), "degree reading");

    // Guard: only the POST-COPULAR slot is checked, so an adverb modifying a
    // verb is untouched even when an adjective follows it.
    assert!(v.is_valid("the editor writes badly"), "adverb on a verb");
}

#[test]
fn adverb_category_registry_knows_the_licensed_classes() {
    // The knowledge the check above is built on. `is_manner_only` is a REJECT
    // predicate, so its safe answer is false; verify it says false for every
    // class that licenses adjective premodification, and for unknown words.
    use lexicon_grammaticae::lexicon::adverbs::category;
    let _lex = build(); // load_all() populates the registry

    assert!(category::is_manner_only("gently"), "gently is manner-only");
    assert!(category::is_manner_only("loudly"), "loudly is manner-only");

    assert!(!category::is_manner_only("very"), "very is degree");
    assert!(!category::is_manner_only("politically"), "politically is viewpoint");
    assert!(!category::is_manner_only("notoriously"), "notoriously is evaluative");
    assert!(!category::is_manner_only("purely"), "purely has a degree reading");
    assert!(!category::is_manner_only("zzzznotaword"), "unknown -> no opinion");

    assert!(category::is_degree("very"));
    assert!(category::is_degree("extremely"));
}

#[test]
fn invariant_past_verb_after_a_singular_subject_reads_as_past() {
    // Resolver rule 0-pn2c. A few verbs spell the simple past exactly like the
    // base (read, put, cut, set, hit). For "read" the VerbPl reading wins the
    // type-priority contest, so "He read the book." tagged PronounSubj + VerbPl
    // and the agreement walk rejected it with EMPTY grammar_issues — while
    // "They read the book." was fine, which is what made it hard to spot.
    //
    // Assert TAGS: the whole rule is about which reading the verb gets.
    use WordType::*;
    let lex = build();
    let v = validator(&lex);

    assert_eq!(v.validate("he read the book").tags[1], VerbPast, "HE read");
    assert_eq!(v.validate("she read the letter").tags[1], VerbPast, "SHE read");
    assert_eq!(
        v.validate("the teacher read the book").tags[2],
        VerbPast,
        "the teacher READ",
    );

    // Plural subject keeps the present reading — the rule must not fire.
    assert_eq!(v.validate("they read the book").tags[1], VerbPl, "THEY read");

    // Guard: a modal or infinitival "to" selects the BASE form.
    assert_eq!(v.validate("he can read the book").tags[2], VerbPl, "can READ");
    assert_eq!(
        v.validate("he wants to read the book").tags[3],
        VerbPl,
        "to READ",
    );

    // Guard against the first draft's bug: "run" has a VerbPast reading, but
    // that is its PARTICIPLE (run/ran/run) — the simple past is "ran", so a 3sg
    // subject with the base form stays an agreement error.
    assert!(!v.is_valid("she run quickly"), "SHE RUN must stay rejected");

    // The verdict the tag change was for.
    assert!(v.is_valid("he read the book"), "he read the book");
}

#[test]
fn past_do_support_negation_takes_a_noun_object() {
    // patterns/negation.rs: the past do-support family only ever had
    // PRONOUN-object patterns ("She did not call him"), so an ordinary noun
    // object was rejected — while the exact present-tense counterpart
    // ("He does not eat the bread") validated, which is what made the hole easy
    // to miss. Recovered 3 real corpus sentences.
    let lex = build();
    let v = validator(&lex);

    // Determined object.
    assert!(v.is_valid("he did not eat the bread"), "did not eat the bread");
    assert!(v.is_valid("she did not read the book"), "did not read the book");
    // Bare object (the Determiner slot is optional).
    assert!(v.is_valid("he did not walk home"), "did not walk home");
    assert!(v.is_valid("he did not eat bread"), "did not eat bread");
    // Full NP subject, and a plural one.
    assert!(v.is_valid("the teacher did not eat the bread"), "NP subject");
    assert!(v.is_valid("the students did not read the book"), "plural NP subject");
    // The present-tense bare-object hole, fixed alongside.
    assert!(v.is_valid("he does not walk home"), "does not walk home");
    // Contraction path (expand_contractions runs pre-resolution).
    assert!(v.is_valid("he didn't walk home"), "didn't walk home");

    // Controls: the operator still selects a BASE form, and "not" alone is not
    // do-support.
    assert!(!v.is_valid("he did not walks home"), "did not WALKS");
    assert!(!v.is_valid("he not walk home"), "bare not");
}

#[test]
fn attributive_participles_are_adjectives() {
    // Resolver rule 1f, extended. A past participle premodifying a noun is an
    // adjective, not a finite verb. The base case (determiner + participle +
    // noun) was already handled; the extensions cover an ADVERB between the
    // determiner and the participle, a BARE object NP, and a sentence-initial
    // bare NP. Assert TAGS — the point of the rule is the participle's category,
    // and retagging is what unlocks the thousands of existing Det+Adj+Noun
    // frames.
    use WordType::*;
    let lex = build();
    let v = validator(&lex);

    // Adverb between determiner and participle.
    assert_eq!(
        v.validate("the carefully written books sold").tags[2],
        Adjective,
        "the carefully WRITTEN books",
    );
    // Bare object NP.
    assert_eq!(
        v.validate("they saw written books").tags[2],
        Adjective,
        "saw WRITTEN books",
    );
    // Sentence-initial bare NP.
    assert_eq!(
        v.validate("carefully written books sold").tags[1],
        Adjective,
        "carefully WRITTEN books sold",
    );

    // Guard: a perfect/passive auxiliary selects a participle, so the perfect
    // reading must survive. "gone" is participle-only, which is exactly why the
    // participle-only test alone could not protect this.
    assert_eq!(v.validate("she has gone home").tags[2], VerbPast, "has GONE home");
    assert!(v.is_valid("she has gone home"));

    // Guard: an ambiguous form (past == participle) keeps its perfect reading in
    // the bare-object position, so "have made" is not reanalysed.
    assert_eq!(v.validate("they have made bread").tags[2], VerbPast, "have MADE");

    // Guard: with no other finite verb the participle IS the predicate.
    assert!(!v.is_valid("carefully written books"), "no finite verb -> fragment");
}

#[test]
fn bare_object_noun_phrases_take_two_premodifiers() {
    // patterns/object_modifiers.rs. A determiner-less object NP with TWO
    // premodifiers matched nothing, while one modifier ("they saw big dogs"),
    // the determined form ("they saw the very big dogs") and the same shapes in
    // SUBJECT position all worked. Mapped by examples/probe_bare_np.rs.
    let lex = build();
    let v = validator(&lex);

    assert!(v.is_valid("they saw very big dogs"), "adv + adj + NounPl");
    assert!(v.is_valid("they saw big red dogs"), "adj + adj + NounPl");
    assert!(v.is_valid("they ate very fresh bread"), "adv + adj + NounSg");
    assert!(v.is_valid("they saw carefully written books"), "adv + participle");
    assert!(v.is_valid("they saw the carefully written books"), "det + adv + participle");
    assert!(v.is_valid("the teacher saw very big dogs"), "NP subject");
    assert!(v.is_valid("the teachers saw big red dogs"), "plural NP subject");

    // Controls that already worked and must keep working.
    assert!(v.is_valid("they saw big dogs"), "single modifier");
    assert!(v.is_valid("they saw the very big dogs"), "determined object");
    assert!(v.is_valid("very big dogs barked"), "subject position");
}

/// A place adverb that also has a PREPOSITION reading resolves as a preposition
/// when a noun phrase follows it, and stays an adverb when nothing does.
///
/// Asserting TAGS is the whole point here (CLAUDE.md): "the soup beside the boy
/// is delicious" validates under EITHER tagging, so an is_valid-only test would
/// pass with the rule stubbed out and prove nothing. The mis-tagging was
/// invisible at the validity level but broke every layer that looks for a PP —
/// the matcher saw no postmodifier, and the head-noun walks in semantics/ethics
/// blamed the wrong noun.
#[test]
fn place_adverbs_with_a_preposition_reading_retag_before_a_noun_phrase() {
    let lex = build();
    let v = validator(&lex);
    let tag_of = |s: &str, i: usize| v.validate(s).tags[i].clone();

    // Followed by an NP → preposition.
    for w in [
        "beside", "behind", "inside", "outside", "within", "without", "above",
        "below", "beneath", "beyond", "alongside",
    ] {
        let s = format!("The soup {w} the boy is delicious.");
        assert_eq!(
            tag_of(&s, 2),
            WordType::Preposition,
            "{w:?} should be a preposition before an NP (tags={:?})",
            v.validate(&s).tags
        );
    }

    // Nothing after it → the adverb reading is correct and must stand.
    assert_eq!(tag_of("He waited inside.", 2), WordType::Adverb);
    assert_eq!(tag_of("He stayed outside.", 2), WordType::Adverb);
    assert_eq!(tag_of("The man inside was tall.", 2), WordType::Adverb);

    // DEGREE adverbs are exempt even though they have a preposition reading and
    // sit before a determiner — retagging them broke "by far" and "as many
    // ... as" outright.
    assert_eq!(tag_of("He is by far the best player.", 3), WordType::Adverb);
    assert_eq!(tag_of("He ate as many apples as she did.", 2), WordType::Adverb);
}

/// "near" is a preposition, an adverb, an adjective AND a verb ("the ship
/// neared the shore"). Verbs load first, so it took a VerbBase primary and "the
/// soup near the boy" read as two verbs. Scrubbing it from the verb list would
/// be wrong — the verb is real and it would orphan neared/nearing — so the
/// retag is guarded instead, and this pins down exactly where each guard bites.
#[test]
fn near_resolves_as_a_preposition_except_where_the_verb_is_licensed() {
    let lex = build();
    let v = validator(&lex);
    let tag_of = |s: &str, i: usize| v.validate(s).tags[i].clone();

    // Preposition before an NP, with another finite verb carrying the clause.
    assert_eq!(tag_of("The soup near the boy is delicious.", 2), WordType::Preposition);
    assert_eq!(tag_of("He walked near the house.", 2), WordType::Preposition);

    // A modal licenses the verb reading...
    assert_eq!(tag_of("The ship will near the shore.", 3), WordType::VerbBase);
    // ...so does infinitival "to"...
    assert_eq!(tag_of("He wants to near the shore.", 3), WordType::VerbBase);
    // ...and with no NP after it there is nothing to be a preposition of.
    assert_eq!(tag_of("Come near.", 1), WordType::VerbBase);

    // Inflected forms were never affected.
    assert_eq!(tag_of("The ship neared the shore.", 2), WordType::VerbPast);
    // The attributive adjective reading still wins before a noun.
    assert_eq!(tag_of("The near side was dark.", 1), WordType::Adjective);

    // The other-finite-verb guard is what protects verbs whose object looks
    // like a PP object. "like" and "round" are verbs AND prepositions; with no
    // second verb in the clause they must keep the verb reading, or the clause
    // would be left with no predicate at all.
    assert!(matches!(
        tag_of("I round the number.", 1),
        WordType::VerbBase | WordType::VerbPl
    ));
    assert!(matches!(
        tag_of("I like the boy.", 1),
        WordType::VerbBase | WordType::VerbPl
    ));
}

/// A do-operator followed by a subject is the OPERATOR, never a noun.
///
/// "does" carries a plural-noun reading — the plural of the deer, *doe* — and
/// two separate rules were taking it: rule 0-pre sentence-initially, and the
/// wh-fronted case whenever the main verb did not itself tag as a finite verb.
/// That is why "Where does it work?" (work → VerbPl) resolved while
/// "What does it take?" (take → VerbBase) did not, and it rejected some of the
/// commonest questions in English. Found in a real reject log; see
/// examples/probe_logs.rs.
///
/// Asserts TAGS, not `is_valid`: several of these validate under either
/// tagging, so an is_valid-only test would pass with the rule stubbed out.
#[test]
fn a_do_operator_before_a_subject_is_never_a_noun() {
    let lexicon = build();

    let operator_tag = |s: &str| {
        let (words, tags) = resolve_like_validator(&lexicon, s);
        let i = words.iter().position(|w: &String| matches!(w.as_str(), "do" | "does" | "did"))
            .unwrap_or_else(|| panic!("no do-operator in {s:?}"));
        tags[i].clone()
    };

    for s in [
        // Sentence-initial (rule 0-pre used to nominalize this).
        "Does it take long?",
        "Did the man take it?",
        // Wh-fronted, main verb NOT tagged as a finite verb — the case that broke.
        "What does it take?",
        "What does it cost?",
        "What does it mean?",
        "What does the man take?",
        // Wh-fronted with a finite main verb — these always worked; they are the
        // controls proving the fix did not simply blanket-force a verb reading.
        "Where does it work?",
        "Who does it help?",
        // Declarative order.
        "He does not care.",
    ] {
        assert!(
            matches!(operator_tag(s), WordType::VerbSg | WordType::VerbPl | WordType::VerbPast | WordType::VerbBase),
            "{s:?}: do-operator resolved as {:?}, not a verb",
            operator_tag(s)
        );
    }

    // The noun reading must survive where there IS no subject after it — "does"
    // as the plural of doe. Guards against the rule over-reaching.
    let (words, tags) = resolve_like_validator(&lexicon, "The does grazed quietly.");
    let i = words.iter().position(|w: &String| w == "does").unwrap();
    assert_eq!(
        tags[i], WordType::NounPl,
        "\"The does grazed quietly.\" — after a determiner, does is the deer"
    );
}

/// A leading vocative is an ADDRESS, not the clause's verb.
///
/// "Girl, you are my angel." tagged `girl` as VerbBase — it sits in
/// verbs/sublexicon.rs — and the imperative reading then forced `you` into
/// object case. `split_words` strips the comma, so the resolver could not see
/// the boundary at all until `comma_mask` carried it through, the same way
/// `caps_mask` carries capitalization. From a real reject log; see
/// examples/probe_logs.rs.
///
/// Asserts TAGS, not `is_valid`, and holds the imperative side too: the rule
/// must not nominalize "Run, Forrest!".
#[test]
fn a_leading_vocative_is_a_noun_not_an_imperative_verb() {
    let lexicon = build();

    let first_two = |s: &str| {
        let (_, tags) = resolve_like_validator(&lexicon, s);
        (tags[0].clone(), tags.get(1).cloned())
    };

    // Vocative + clause: the address is nominal, and the pronoun after it is
    // the clause SUBJECT (the imperative misreading had made it an object).
    for s in [
        "Girl, you are my angel.",
        "Girl, you're my angel.",
        "Doctor, you are late.",
    ] {
        let (head, second) = first_two(s);
        assert!(
            matches!(head, WordType::NounSg | WordType::NounPl | WordType::ProperNoun),
            "{s:?}: vocative resolved as {head:?}, not a noun"
        );
        assert_eq!(
            second,
            Some(WordType::PronounSubj),
            "{s:?}: the word after a vocative is the clause subject"
        );
    }

    // IMPERATIVE + vocative — the mirror case. The comma is present, but what
    // follows it is a bare address with no finite verb, so the leading word
    // must keep its verb reading.
    //
    // NB "Run, Forrest!" is deliberately NOT here. It resolves `run` as a
    // ProperNoun, but that is the caps-driven name-run promotion ("BULL
    // Connor") reading Run+Forrest as a name pair — a separate, pre-existing
    // behaviour. The vocative rule cannot reach it: it requires three or more
    // tokens, and that sentence has two.
    for s in ["Stop, thief!", "Look, a bird!", "Wait, my friend!", "Sing, my child!"] {
        let (head, _) = first_two(s);
        assert!(
            matches!(
                head,
                WordType::VerbBase | WordType::VerbSg | WordType::VerbPl | WordType::VerbPast
            ),
            "{s:?}: imperative resolved as {head:?}; the vocative rule over-reached"
        );
    }
}

/// The sense checker distinguishes ODD from WRONG.
///
/// Selectional checks were binary: "The dog ate the bone." and "The dog ate the
/// theorem." both scored 1.00, because the concreteness gate deliberately skips
/// abstract objects. That gate is load-bearing — it is what lets "devour a book"
/// and "eat your words" through — so the grading is additive: a NOTE lowers
/// plausibility and must never flip the verdict.
///
/// See crates/lexicon-grammaticae/examples/probe_sense_grading.rs.
#[test]
fn abstract_objects_are_odd_but_never_rejected() {
    use lexicon_grammaticae::CoherenceChecker;
    let lexicon = build();
    let checker = CoherenceChecker::new();

    let judge = |s: &str| {
        let (words, tags) = resolve_like_validator(&lexicon, s);
        checker.check_tagged(&words, &tags)
    };

    // Abstract object: a misgiving, WITH its reason, and still plausible.
    for s in ["The dog ate the theorem.", "The man drank the idea."] {
        let r = judge(s).unwrap_or_else(|| panic!("{s:?} should be judged"));
        assert!(r.plausible, "{s:?} must NOT be rejected — metaphor lives here");
        assert!(r.violations.is_empty(), "{s:?} is odd, not wrong");
        assert!(!r.notes.is_empty(), "{s:?} should carry a note saying why it is odd");
        assert!(r.plausibility < 1.0, "{s:?} should score below a canonical object");
    }

    // Canonical objects stay silent. These are the regression guard: grading
    // passers by taxonomic similarity flagged "meat" and "water" at 0.67,
    // because Wu-Palmer is depth-sensitive and those sit in shallow branches.
    for s in [
        "The dog ate the bone.",
        "The dog ate the meat.",
        "The man drank the water.",
        "The man read the book.",
        // UNCLASSIFIED is not abstract. "pill" is in neither the field map nor
        // the taxonomy; reading that silence as abstractness produced the note
        // "'pill' is abstract", which is false. Positive evidence is required.
        "He swallowed the pill.",
        "The man poured the water.",
        "She buttoned the shirt.",
    ] {
        if let Some(r) = judge(s) {
            assert!(r.plausible, "{s:?} must stay plausible");
            assert!(
                r.notes.is_empty(),
                "{s:?} drew an unearned misgiving: {:?}",
                r.notes
            );
            assert_eq!(r.plausibility, 1.0, "{s:?} is a canonical object");
        }
    }

    // Genuine violations still reject, and now grade by distance.
    for s in ["The dog ate the wrench.", "The man read the rock."] {
        let r = judge(s).unwrap_or_else(|| panic!("{s:?} should be judged"));
        assert!(!r.plausible, "{s:?} is a real selectional violation");
        assert!(!r.violations.is_empty());
    }
}

/// An age noun does not eat the clause's verb.
///
/// `child`/`baby`/`infant`/`adult`/`teen` are registered as ADJECTIVES so that
/// attributive uses work ("child care", "infant mortality"). That made
/// `Det + [adj-capable] + [noun∩verb homograph]` resolve as Adjective + Noun,
/// and with the homograph taken as the head the clause had no predicate at all:
/// "The child hit the ball." came out [Det, NounSg, NounSg, Det, NounSg] and was
/// rejected. Rule 0-np fixed the HEAD but left the follower nominal.
///
/// Asserts TAGS, not `is_valid`: the point is that the clause acquires a
/// predicate, and an is_valid-only test would pass under either tagging for
/// several of these.
#[test]
fn an_age_noun_does_not_swallow_the_verb() {
    let lexicon = build();
    let verb_at = |s: &str, idx: usize| {
        let (_, tags) = resolve_like_validator(&lexicon, s);
        tags[idx].clone()
    };
    let is_verb = |t: &WordType| {
        matches!(t, WordType::VerbPast | WordType::VerbBase | WordType::VerbSg | WordType::VerbPl)
    };

    // The age nouns, each with a noun∩verb homograph as the predicate.
    for s in [
        "The child hit the ball.",
        "The baby saw the dog.",
        "The adult cut the rope.",
        "The infant felt the blanket.",
        "The teen read the book.",
    ] {
        let t = verb_at(s, 2);
        assert!(is_verb(&t), "{s:?}: predicate resolved as {t:?}, leaving no verb");
    }

    // Controls that were ALWAYS clean and must stay so — they are what isolated
    // the cause. `kid`/`man` are not in the age-adjective list; `grabbed` has no
    // noun reading, so it never needed the promotion.
    for s in ["The kid hit the ball.", "The man cut the rope.", "The child grabbed the ball."] {
        let t = verb_at(s, 2);
        assert!(is_verb(&t), "{s:?}: control regressed to {t:?}");
    }

    // The ATTRIBUTIVE reading is why these words are adjectives at all, and the
    // promotion must not take it: it fires only in a clause with no finite verb,
    // and these have one.
    for (s, idx) in [("The young man walked.", 1), ("The old dog slept.", 1)] {
        assert_eq!(
            verb_at(s, idx),
            WordType::Adjective,
            "{s:?}: attributive adjective lost its reading"
        );
    }
}

/// The resolution bugs behind the August log's residual rejects
/// (`examples/probe_log_tagging.rs` is the working battery).
///
/// These assert TAGS, not `is_valid`, because most of these sentences validate
/// under either tagging once a pattern exists — an `is_valid` test here passes
/// with every one of these fixes stubbed out and so tests nothing.
#[test]
fn august_log_resolution_fixes() {
    let lexicon = build();
    let tag_of = |s: &str, w: &str| -> WordType {
        let (words, tags) = resolve_like_validator(&lexicon, s);
        let i = words
            .iter()
            .position(|x| x == w)
            .unwrap_or_else(|| panic!("{w:?} not in {s:?} -> {words:?}"));
        tags[i].clone()
    };
    // VerbBase and VerbPl are interchangeable in `slot_accepts`, so a test that
    // distinguishes them reports a failure the engine cannot act on.
    let is_base_verb = |t: &WordType| matches!(t, WordType::VerbBase | WordType::VerbPl);

    // `another` and `other` were absent from the lexicon entirely, so
    // `detect_noun_form` read both as nouns wherever they appeared.
    assert_eq!(tag_of("Finally a man of another race came by.", "another"), WordType::Determiner);
    assert_eq!(tag_of("Another race came by.", "another"), WordType::Determiner);
    assert_eq!(tag_of("And what is the other bread company?", "other"), WordType::Adjective);

    // A modifier after a copula is not the head of the phrase it modifies.
    // "are poor PEOPLE" — taking the noun reading of `poor` stranded `people`.
    assert_eq!(tag_of("Now we are poor people.", "poor"), WordType::Adjective);
    assert_eq!(tag_of("These are some practical things.", "some"), WordType::Determiner);
    assert_eq!(tag_of("That is all this whole thing is about.", "all"), WordType::Determiner);
    // The degree-adverb exclusion that guards it: `very` has a marginal
    // adjective reading and must keep its adverb one.
    assert_eq!(tag_of("The boy will be very big.", "very"), WordType::Adverb);

    // A noun/verb homograph closing a noun phrase. Verbs load first, so all
    // three of these are verb-primary.
    assert_eq!(tag_of("And I have seen the promised land.", "land"), WordType::NounSg);
    assert_eq!(tag_of("He was convicted on all 15 counts.", "counts"), WordType::NounPl);
    assert_eq!(tag_of("He died behind bars in 2001.", "bars"), WordType::NounPl);
    // ...and the preposition that was blocked by it, retagged in the same pass.
    assert_eq!(tag_of("He died behind bars in 2001.", "behind"), WordType::Preposition);
    // The infinitival-"to" exclusion. Without it every "to <verb>" became a
    // prepositional object and the infinitive was lost.
    assert!(is_base_verb(&tag_of("He learned how to drive a car.", "drive")));

    // "a KIND of thing" — `kind` had no noun reading at all.
    assert_eq!(tag_of("Let us develop a kind of dangerous unselfishness.", "kind"), WordType::NounSg);
    assert_eq!(tag_of("The kind person helped.", "kind"), WordType::Adjective);

    // A bare quantifier subject, where the quantifier is adverb-primary and its
    // verb was read as an attributive participle. Neither moved alone.
    assert_eq!(tag_of("Most resumed their careers.", "most"), WordType::PronounSubj);
    assert_eq!(tag_of("Most resumed their careers.", "resumed"), WordType::VerbPast);

    // A do-operator behind a fronted adverb, with a determiner subject: the
    // clause's only main verb is the last word, and it is adjective-primary.
    assert!(is_base_verb(&tag_of("Now, what does all of this mean?", "mean")));
    assert!(is_base_verb(&tag_of("What does this mean?", "mean")));

    // Name runs whose parts are ordinary words. `still` is adverb-primary,
    // `little` determiner-primary, `louise` verb-primary.
    assert_eq!(tag_of("Who was William Still?", "still"), WordType::ProperNoun);
    for w in ["louise", "little"] {
        assert_eq!(tag_of("Louise Little was born in Grenada.", w), WordType::ProperNoun, "{w}");
    }
    // The guards on the sentence-initial name run: a capitalised CONJUNCTION
    // and the always-capitalised pronoun "I" must never join one, and a leading
    // article is not part of the name.
    let (_, tags) = resolve_like_validator(&lexicon, "If I were you I would leave.");
    assert_eq!(tags[0], WordType::Conjunction, "leading 'if' joined a name run");
    assert_eq!(tags[1], WordType::PronounSubj, "'I' joined a name run");
    assert_eq!(tag_of("The Great Depression began.", "the"), WordType::Determiner);

    // A name run must not swallow the clause's PARTICIPLE. In title case every
    // word is capitalised, so the signal the name-run rules read is absent, and
    // the run ate whatever ended the heading: "When and Where Was David Walker
    // Born?" tagged `born` ProperNoun and rejected while its sentence-case twin
    // validated. Same words, opposite verdict, decided by a capital that means
    // nothing there. 17 rows of one August log, 16 of the other.
    for s in [
        "When and Where Was David Walker Born?",
        "When Was David Walker Born?",
        "When and Where Was Henry Box Brown Born?",
    ] {
        assert_eq!(tag_of(s, "born"), WordType::VerbPast, "{s:?}");
    }
    // The guard is gated on a preceding copula/auxiliary, so ordinary name runs
    // are untouched — including one whose surname IS an adverb.
    assert_eq!(tag_of("Emmett Till was murdered in Mississippi.", "till"), WordType::ProperNoun);
    assert_eq!(tag_of("Who Was William Still?", "still"), WordType::ProperNoun);
    assert_eq!(tag_of("Bull Connor ordered the attack.", "connor"), WordType::ProperNoun);
    assert_eq!(tag_of("The house that Jack built collapsed.", "jack"), WordType::ProperNoun);

    // After infinitival "to" the next word is a bare verb, which is why the
    // noun-phrase demotion skips that position. The exception has its own
    // exception, and it is exact: an infinitive is the BASE form, never the -s
    // form. So "gave rise to rumors" — where `rumors` took the verb reading of
    // "rumor" and left the prepositional phrase with no object — is safe, while
    // every real infinitive is untouched.
    assert_eq!(tag_of("His sudden death gave rise to rumors.", "rumors"), WordType::NounPl);
    assert!(is_base_verb(&tag_of("He learned how to drive a car.", "drive")));
    assert!(is_base_verb(&tag_of("She left early so as to catch the train.", "catch")));

    // 0-modfr. A clause-initial modifier is not the clause's predicate. A
    // past-tagged word sitting directly on a noun, where a finite verb follows
    // further along, is attributive — the clause already has its verb. This is
    // a FRAME decision, not a capitalisation one, which is why it reaches the
    // words the capital cannot help with at position 0.
    for (s, w) in [
        ("Rose petals covered the path.", "rose"),
        ("Freed slaves built the church.", "freed"),
        ("Enslaved people worked the fields.", "enslaved"),
        ("Covered wagons crossed the plains.", "covered"),
        ("Left hands moved quickly.", "left"),
    ] {
        assert_eq!(tag_of(s, w), WordType::Adjective, "{s:?}");
    }
    // Two sentences differing only by an article must not disagree: the
    // determiner twin is what settles ADJECTIVE as the target reading.
    assert_eq!(tag_of("The freed slaves built the church.", "freed"), WordType::Adjective);

    // The guards. The next token must be a bare NOUN, so a name before its own
    // predicate keeps the name reading, quotative inversion (a determiner
    // follows) and a fronted participle before a copula (a verb follows) are
    // both untouched.
    assert_eq!(tag_of("Rose bloomed early.", "rose"), WordType::ProperNoun);
    assert_eq!(tag_of("Rose planted flowers.", "rose"), WordType::ProperNoun);
    assert_eq!(tag_of("Said the man who arrived.", "said"), WordType::VerbPast);
    assert_eq!(tag_of("Gone are the days of slavery.", "gone"), WordType::VerbPast);

    // 0-premod. The same frame one tense over: a VERB-primary opener that also
    // has an adjective reading, on a noun, with the finite verb later. "Brave
    // men arrived." read as an imperative with object `men` and stranded the
    // real predicate. 14 of 34 tested adjective/verb homographs did this, and
    // every one of them ONLY without a determiner —
    // examples/probe_bare_premod.rs.
    for w in ["brave", "secure", "humble", "idle", "level", "sound", "clear", "quiet"] {
        let s = format!("{w} men arrived.");
        let (ws, tags) = resolve_like_validator(&lexicon, &s);
        let i = ws.iter().position(|x| x == w).expect("opener present");
        assert_eq!(tags[i], WordType::Adjective, "{s:?}");
    }
    // The guard is the finite verb LATER in the clause, which is what separates
    // this from a genuine imperative. A determiner object, and a bare noun
    // phrase with no predicate after it, are both untouched.
    assert_eq!(tag_of("Free the slaves.", "free"), WordType::VerbBase);
    assert_eq!(tag_of("Clean the room.", "clean"), WordType::VerbBase);
    assert_eq!(tag_of("Empty the box.", "empty"), WordType::VerbBase);
    let (_, np) = resolve_like_validator(&lexicon, "Free men");
    assert_eq!(np[0], WordType::Adjective, "a bare NP keeps its modifier reading");
}

/// British spelling doubles an unstressed final -l (travel -> travelled), and
/// the generator only registered the American form. `travelled` still tagged
/// VerbPast through the dynamic detector, but the name rule reads the
/// REGISTERED types of the following word, found none, and gave `Bill` its
/// verb reading — while "Bill traveled…" was fine. The American spelling is
/// the control; the two must tag alike. Found by bAbI, which spells British.
#[test]
fn british_doubled_l_pasts_are_verbs_and_keep_the_name_a_name() {
    let lexicon = build();
    for s in ["Bill travelled to the park.", "Bill traveled to the park.", "Bill cancelled the trip."] {
        let (words, tags) = resolve_like_validator(&lexicon, s);
        assert_eq!(tags[0], WordType::ProperNoun, "{s:?}: {words:?} {tags:?}");
        assert!(
            matches!(tags[1], WordType::VerbPast),
            "{s:?}: {words:?} {tags:?}"
        );
    }
    for w in ["travelled", "cancelled", "labelled", "travelling"] {
        assert!(lexicon.get_types(w).is_some(), "{w} is not registered");
    }
    // A vowel digraph does not double in either spelling, and a final-stress
    // verb already doubled in both: neither may gain a second form.
    assert!(lexicon.get_types("concealled").is_none());
    assert!(lexicon.get_types("controlled").is_some());
}

/// An invariant noun (sheep, deer, fish) has one form for both numbers, and
/// the resolver always took the singular — so EVERY plural use as a subject
/// rejected: "Sheep are afraid of mice.", "Fish swim in the river.", "The
/// sheep are white." With no number-marking determiner, the verb it agrees
/// with is the only number signal. Controls: a singular determiner still wins
/// ("A sheep are white" rejects), an uncountable is not an invariant ("The
/// news are good" rejects), and an ambiguous object still validates.
#[test]
fn invariant_nouns_take_their_number_from_the_verb() {
    let lexicon = build();
    let v = validator(&lexicon);
    let tag_of = |s: &str, w: &str| {
        let (words, tags) = resolve_like_validator(&lexicon, s);
        tags[words.iter().position(|x| x == w).unwrap()].clone()
    };
    for s in ["Sheep are afraid of mice.", "The sheep are white.", "Fish swim in the river."] {
        let head = s.split(' ').find(|w| matches!(w.to_lowercase().as_str(), "sheep" | "fish")).unwrap().to_lowercase();
        assert_eq!(tag_of(s, &head), WordType::NounPl, "{s:?}");
        assert!(v.is_valid(s), "{s:?} should validate");
    }
    for s in ["The sheep is white.", "Fish swims in the river."] {
        assert!(v.is_valid(s), "{s:?} should validate");
    }
    for s in ["A sheep are white.", "The news are good.", "A fish swim in the river."] {
        assert!(!v.is_valid(s), "{s:?} should reject");
    }
    // "deer" is genuinely number-ambiguous here (one deer or several); the
    // sentence must simply survive whichever reading the resolver takes.
    assert!(v.is_valid("I saw the deer run."));
}

/// Inverted copular yes/no questions with a noun-phrase subject — "Is the dog
/// big?", "Is the dog in the box?" — had NO pattern (only a pronoun subject
/// with a bare adjective did), so ordinary questions a child asks rejected.
/// `patterns/polar_copula.rs` adds them, and slot patterns cannot enforce
/// agreement, so `check_inverted_copula_agreement` must reject the mismatches:
/// both halves are pinned here, since the wave without the check would pass
/// the first half alone. The pronoun mismatches ("Is they big?") leaked long
/// before the wave, through `q_is_he_adj`.
#[test]
fn inverted_copular_questions_validate_and_agree() {
    let lexicon = build();
    let v = validator(&lexicon);
    for s in [
        "Is the dog big?", "Is the dog very big?", "Is the dog in the box?", "Is he in the box?",
        "Is the dog a mammal?", "Is the chocolate bigger than the box?", "Are the dogs big?",
        "Were the boys happy?", "Is John here?", "Are John and Mary here?", "Is John or Mary here?",
        "Is the car to the left of the house?", "Are the sheep white?", "Am I late?",
    ] {
        assert!(v.is_valid(s), "{s:?} should validate");
    }
    for s in [
        "Is the dogs big?", "Are the dog big?", "Is they big?", "Are he big?", "Was they happy?",
        "Is I late?", "Is John and Mary here?", "Is the cat and the dog big?", "Were the boy happy?",
    ] {
        assert!(!v.is_valid(s), "{s:?} should reject");
    }
}

/// Words that tagged as verbs where only the noun can stand. `left` had no
/// noun sense, so "to the left of" put a past-tense verb after `the`;
/// `sphere` was a noun in the thesaurus that never became TAGGABLE as one,
/// because the gap filler read only `thesaurus::nouns`; `were` sat in the
/// regular verb list, which made "Were the boys…" an imperative. The verb
/// uses of `left` are the control.
#[test]
fn left_sphere_and_were_take_their_real_readings() {
    let lexicon = build();
    let tag = |s: &str, w: &str| {
        let (words, tags) = resolve_like_validator(&lexicon, s);
        tags[words.iter().position(|x| x == w).unwrap()].clone()
    };
    assert_eq!(tag("The car is to the left of the house.", "left"), WordType::NounSg);
    assert_eq!(tag("The car is on the left.", "left"), WordType::NounSg);
    assert_eq!(tag("He left the house.", "left"), WordType::VerbPast);
    assert_eq!(tag("The red sphere is above the blue square.", "sphere"), WordType::NounSg);
    assert_eq!(tag("Were the boys happy?", "were"), WordType::VerbBe);
}

/// A do-operator carries the tense, and its subject's head is a noun. Rule 2b
/// promoted the first verb-capable word after a determiner — the HEAD itself —
/// so "Did the man hit the ball?" read `man` as the verb and `hit` as a noun;
/// and the main verb of "Does the dog fit in the box?" kept its invariant-past
/// reading. Controls: a lone demonstrative subject ("What does this mean?")
/// still ends in its verb, and a real past after the operator still rejects.
#[test]
fn do_support_reads_the_subject_head_as_a_noun_and_the_verb_as_base() {
    let lexicon = build();
    let v = validator(&lexicon);
    let tags_of = |s: &str| resolve_like_validator(&lexicon, s).1;
    let t = tags_of("Did the man hit the ball?");
    assert_eq!((t[2].clone(), t[3].clone()), (WordType::NounSg, WordType::VerbPl), "{t:?}");
    assert_eq!(tags_of("Does the dog fit in the box?")[3], WordType::VerbBase);
    for s in ["Did the man hit the ball?", "Does the dog fit in the box?", "What does this mean?", "Did the dog bark?"] {
        assert!(v.is_valid(s), "{s:?} should validate");
    }
    assert!(!v.is_valid("Did he went home?"));
}

/// Map questions (bAbI 4 and 19, and ordinary English): a wh-subject copular
/// question with an adjective + PP, a stranded preposition, and a how-question
/// with two PPs all rejected; and a compass word after a noun ("Is the kitchen
/// NORTH of the garden?") took its noun reading. The fronted-operator
/// agreement check now also reads an operator AFTER a wh-word and do/does,
/// so the mismatches below reject — each of them validated the moment the
/// patterns went in. The determiner twin keeps the noun ("The north of
/// England is cold.").
#[test]
fn compass_questions_validate_and_their_operators_agree() {
    let lexicon = build();
    let v = validator(&lexicon);
    for s in [
        "What is west of the kitchen?", "What is the bathroom east of?",
        "How do you go from the bathroom to the hallway?", "How does she go from the bathroom to the hallway?",
        "Is the kitchen north of the garden?", "The north of England is cold.", "He lives north of the river.",
        "Where are the dogs?", "Where were the dogs?", "What are your names?", "Where was the dog?",
    ] {
        assert!(v.is_valid(s), "{s:?} should validate");
    }
    for s in [
        "How does you go from the bathroom to the hallway?", "How do she go from the bathroom to the hallway?",
        "What are the bathroom east of?", "What is the bathrooms east of?", "Why does they cry?",
        "What does I need?", "Where is the dogs?", "Where are the dog?", "Who is they?",
    ] {
        assert!(!v.is_valid(s), "{s:?} should reject");
    }
    let (words, tags) = resolve_like_validator(&lexicon, "Is the kitchen north of the garden?");
    assert_eq!(tags[words.iter().position(|w| w == "north").unwrap()], WordType::Adjective);
    let (words, tags) = resolve_like_validator(&lexicon, "The north of England is cold.");
    assert_eq!(tags[words.iter().position(|w| w == "north").unwrap()], WordType::NounSg);
}

/// Given names the bulk dictionary import registered as COMMON nouns read as
/// kinds of thing: "Antoine is bored." was a statement about an antoine. They
/// are names now; the control is the bulk word beside them in that list.
#[test]
fn given_names_from_the_bulk_import_are_names() {
    let lexicon = build();
    for (s, word, tag) in [
        ("Antoine is bored.", "antoine", WordType::ProperNoun),
        ("I saw Anton yesterday.", "anton", WordType::ProperNoun),
        ("The antonym is short.", "antonym", WordType::NounSg),
    ] {
        let (words, tags) = resolve_like_validator(&lexicon, s);
        assert_eq!(tags[words.iter().position(|w| w == word).unwrap()], tag, "{s}");
    }
}

/// A sentence-opening adverb is not the first half of a name: position 0's
/// capital is the sentence's. "Then John left." made `then` a ProperNoun.
/// Controls: a surname that is an ordinary adverb still joins its name.
#[test]
fn an_opening_adverb_does_not_join_the_name_after_it() {
    let lexicon = build();
    for (s, word, tag) in [
        ("Then John left.", "then", WordType::Adverb),
        ("Later Mary went to the kitchen.", "later", WordType::Adverb),
        ("William Still helped them.", "still", WordType::ProperNoun),
        ("Louise Little was born in Grenada.", "little", WordType::ProperNoun),
    ] {
        let (words, tags) = resolve_like_validator(&lexicon, s);
        assert_eq!(tags[words.iter().position(|w| w == word).unwrap()], tag, "{s}");
    }
}

/// Names the lexicon misread. The bulk import listed given names as common
/// nouns (nora, chris, carlo — so carlos was its PLURAL), and a name in no
/// list (mia) counted as an unknown word, which several validator routes
/// refuse. Census given names fix both: an added ProperNoun reading for the
/// bulk residue, and a registration for names nothing else claims.
/// Controls: a lowercase use keeps the common-noun reading.
#[test]
fn census_given_names_read_as_names() {
    let lexicon = build();
    let v = validator(&lexicon);
    for (s, word, tag) in [
        ("Carlos gave Mia a book.", "carlos", WordType::ProperNoun),
        ("Carlos gave Mia a book.", "mia", WordType::ProperNoun),
        ("Nora helped her brother.", "nora", WordType::ProperNoun),
        ("Chris went home.", "chris", WordType::ProperNoun),
    ] {
        let (words, tags) = resolve_like_validator(&lexicon, s);
        assert_eq!(tags[words.iter().position(|w| w == word).unwrap()], tag, "{s}: {word}");
    }
    assert!(lexicon.has_type("carlo", &WordType::NounSg), "the bulk noun reading stays");
    assert!(v.is_valid("Carlos gave Mia a book because she liked to read."));
}

/// `else` was a bulk-import NOUN. It is an adverb; a wh-word + else is judged
/// as the question without it, and the fronted-operator agreement check
/// steps over it — the peel let "What else do she want?" through until then.
/// A bare operator + subject ("Who else are he?") is judged too.
#[test]
fn else_is_an_adverb_and_wh_else_questions_agree() {
    let lexicon = build();
    let v = validator(&lexicon);
    for s in ["Nobody else came.", "Someone else took it.", "Who else came?", "What else did he say?",
              "Where else can we go?", "What else do they want?", "Who else is he?", "Is it?", "Are they?"] {
        assert!(v.is_valid(s), "{s:?} should validate");
    }
    for s in ["What else do she want?", "Who else are he?", "Are he?", "What else the did say?"] {
        assert!(!v.is_valid(s), "{s:?} should reject");
    }
    let (words, tags) = resolve_like_validator(&lexicon, "Nobody else came.");
    assert_eq!(tags[words.iter().position(|w| w == "else").unwrap()], WordType::Adverb);
}

/// Gender for pronoun resolution: a closed set of gendered nouns, and given
/// names by the census lists at a 10:1 frequency ratio. Carlos sits on the
/// female list at 0.001 against 0.229 male — by mere membership he had no
/// gender. Unisex names and generic nouns stay unmarked.
#[test]
fn gender_comes_from_marked_nouns_and_predominant_name_use() {
    use lexicon_grammaticae::lexicon::gender::{gender_of, Gender};
    for (w, g) in [
        ("grandmother", Some(Gender::Female)), ("brother", Some(Gender::Male)), ("sisters", Some(Gender::Female)),
        ("men", Some(Gender::Male)), ("mia", Some(Gender::Female)), ("carlos", Some(Gender::Male)),
        ("teacher", None), ("lion", None), ("jordan", None), ("cat", None),
    ] {
        assert_eq!(gender_of(w), g, "{w}");
    }
}

/// 0-plsubj: an animate subject followed by a noun/verb homograph that can
/// agree with it and a verb/noun homograph that can be its object is a
/// clause, not a compound: "Bees visit flowers." read "bees visit" as a
/// compound with `flowers` the verb. Controls: inanimate plural modifiers
/// really do form compounds.
#[test]
fn an_animate_subject_is_not_a_compound_modifier() {
    let lexicon = build();
    for (s, word, tag) in [
        ("Bees visit flowers to drink nectar.", "visit", WordType::VerbPl),
        ("Bees visit flowers to drink nectar.", "flowers", WordType::NounPl),
        ("The bee visits flowers.", "visits", WordType::VerbSg),
        ("The arms race starts.", "race", WordType::NounSg),
        ("The sales team meets.", "meets", WordType::VerbSg),
    ] {
        let (words, tags) = resolve_like_validator(&lexicon, s);
        assert_eq!(tags[words.iter().position(|w| w == word).unwrap()], tag, "{s}: {word}");
    }
}

/// 0-link: a linking verb's complement is a predicate adjective. Verbs load
/// first, so warm, clean, calm and cozy are verb-primary, and "They felt
/// cozy." read cozy as a verb (calm as a noun); "She seemed calm." worked
/// only because seemed has no object reading. Controls: an object after the
/// verb, and the same words as verbs.
#[test]
fn a_linking_verb_or_degree_adverb_takes_a_predicate_adjective() {
    let lexicon = build();
    for (s, word, tag) in [
        ("They felt cozy together.", "cozy", WordType::Adjective),
        ("They felt calm.", "calm", WordType::Adjective),
        ("The soup tasted sour.", "sour", WordType::Adjective),
        ("She felt warm.", "warm", WordType::Adjective),
        ("The room was cosy.", "cosy", WordType::Adjective),
        // A degree adverb settles it even after a plain copula, for a word
        // the dictionary defines as an adjective but no list registered:
        // the thesaurus gap-filler supplies the reading.
        ("She was so cranky.", "cranky", WordType::Adjective),
        ("She was very grumpy.", "grumpy", WordType::Adjective),
        ("He is unpopular.", "unpopular", WordType::Adjective),
        ("It rained, so people stayed home.", "people", WordType::NounPl),
        ("She felt the cloth.", "cloth", WordType::NounSg),
        ("She felt pain.", "pain", WordType::NounSg),
        ("They warm their hands.", "warm", WordType::VerbBase),
        ("Clean the room.", "clean", WordType::VerbBase),
    ] {
        let (words, tags) = resolve_like_validator(&lexicon, s);
        assert_eq!(tags[words.iter().position(|w| w == word).unwrap()], tag, "{s}: {word}");
    }
}

/// The tag `resolve_like_validator` gives `word` in `sentence`.
fn tag_in(lex: &Lexicon, sentence: &str, word: &str) -> WordType {
    let (words, tags) = resolve_like_validator(lex, sentence);
    let i = words.iter().position(|w| w == word).unwrap_or_else(|| panic!("{word} not in {words:?}"));
    tags[i].clone()
}

/// Found by talking to Lexi: "Earth is bigger than Mars." rejected because
/// `mars` had only the derived reading "mar" + s, while "Jupiter is bigger than
/// Earth." passed. And `tom` had no name reading at all (only "tomcat"), so
/// "Tom gives 2 apples to Ann." rejected.
#[test]
fn planets_and_tom_are_names_where_capitalised() {
    let lex = build();
    let v = validator(&lex);
    for s in ["Earth is bigger than Mars.", "Mars is smaller than Earth.", "Mars rotates slowly."] {
        assert_eq!(tag_in(&lex, s, "mars"), WordType::ProperNoun, "{s}");
        assert!(v.is_valid(s), "{s}");
    }
    for s in ["Tom gives 2 apples to Ann.", "Tom had 5 apples."] {
        assert_eq!(tag_in(&lex, s, "tom"), WordType::ProperNoun, "{s}");
    }
    // Controls: the ordinary readings survive where nothing marks a name.
    assert_eq!(tag_in(&lex, "Rust mars the surface.", "mars"), WordType::VerbSg);
    assert_eq!(tag_in(&lex, "The tom chased the hen.", "tom"), WordType::NounSg);
    assert_eq!(tag_in(&lex, "Parks are open on Sunday.", "parks"), WordType::NounPl);
}

/// "The book that I read yesterday was good." rejected twice over: the
/// deictic time word took its NOUN reading as the verb's object, and the
/// object-gap check filled the gap at the END ("I read yesterday it") rather
/// than after the verb.
#[test]
fn an_object_relative_may_carry_an_adverbial_after_its_verb() {
    let lex = build();
    let v = validator(&lex);
    assert_eq!(tag_in(&lex, "The book that I read yesterday was good.", "yesterday"), WordType::Adverb);
    for s in [
        "The book that I read yesterday was interesting.",
        "The book that I read quickly was good.",
        "The book that I read in the park was good.",
        "The book I read yesterday was good.",
        "The man that I saw yesterday was tall.",
    ] {
        assert!(v.is_valid(s), "{s}");
    }
    // Controls: agreement still binds, and a filled gap is not a gap.
    for s in [
        "The book that I read yesterday were good.",
        "The book that I read it yesterday was good.",
        "The book that I reads quickly was good.",
    ] {
        assert!(!v.is_valid(s), "{s}");
    }
    // A copula keeps the noun reading: the time word is the predicate.
    assert_eq!(tag_in(&lex, "The meeting is today.", "today"), WordType::NounSg);
}

/// Found by talking to Lexi: "I feel sad today." rejected while "I feel sad."
/// and "I am sad today." passed. After a linking verb's predicate adjective
/// the time word took its noun reading, a stray second complement. Past-tense
/// twins passed only through a pattern authored against that noun tag.
#[test]
fn a_time_word_after_a_linking_predicate_is_an_adverb() {
    let lex = build();
    let v = validator(&lex);
    for (s, w) in [
        ("I feel sad today.", "today"),
        ("She seems tired today.", "today"),
        ("You look great tonight.", "tonight"),
        ("He looked happy yesterday.", "yesterday"),
    ] {
        assert_eq!(tag_in(&lex, s, w), WordType::Adverb, "{s}");
        assert!(v.is_valid(s), "{s}");
    }
    // Agreement still binds through the new tagging.
    for s in ["She feel happy today.", "I feels sad today."] {
        assert!(!v.is_valid(s), "{s}");
    }
}

/// -ly adverbs are derived from their adjective: "furiously" and
/// "beautifully" were Unknown, so "Colorless green ideas sleep furiously." was
/// a warning about an unfamiliar word.
#[test]
fn ly_adverbs_are_derived_from_registered_adjectives() {
    let lex = build();
    for (s, w) in [
        ("Colorless green ideas sleep furiously.", "furiously"),
        ("She sang beautifully.", "beautifully"),
        ("He smiled gently.", "gently"),
        ("She answered humbly.", "humbly"),
    ] {
        assert_eq!(tag_in(&lex, s, w), WordType::Adverb, "{s}");
    }
    // Controls: -ly words that are not adverbs keep their own readings.
    assert_eq!(tag_in(&lex, "The bully ran.", "bully"), WordType::NounSg);
    assert_eq!(tag_in(&lex, "The ugly dog barked.", "ugly"), WordType::Adjective);
    assert_eq!(tag_in(&lex, "The jelly melted.", "jelly"), WordType::NounSg);
}

/// Found in the second conversation with Lexi: every coordinated PRONOUN
/// subject rejected ("He and I went to the park.", "You and I are friends.")
/// while the wrong-case "Me and him went to the park." was accepted as a
/// noun-phrase "title".
#[test]
fn coordinated_pronoun_subjects_take_subject_case() {
    let lex = build();
    let v = validator(&lex);
    for s in [
        "He and I went to the park.",
        "She and he went home.",
        "John and I went home.",
        "The boy and I went home.",
        "You and I are friends.",
        "He and I are friends.",
    ] {
        assert!(v.is_valid(s), "{s}");
    }
    for s in ["Me and him went to the park.", "Him and I went home.", "John and her arrived.", "He and I is friends.", "I are late."] {
        assert!(!v.is_valid(s), "{s}");
    }
    // The reject says why, and the correction puts "I" last.
    let d = v.validate("Me and him went to the park.");
    assert!(d.grammar_issues.iter().any(|i| i.contains("He and I went to the park")), "{:?}", d.grammar_issues);
}

/// "Each of the students have a book." and "The informations are wrong."
/// validated; "The data are inconclusive." rejected.
#[test]
fn partitives_uncountables_and_data_agree() {
    let lex = build();
    let v = validator(&lex);
    for s in ["Each of the students has a book.", "One of my friends is here.", "The information is wrong.",
              "The data are inconclusive.", "The data is inconclusive.", "She researches history.",
              "He told each of the boys they were late."] {
        assert!(v.is_valid(s), "{s}");
    }
    for s in ["Each of the students have a book.", "One of my friends are here.", "The informations are wrong.", "He gave me some advices."] {
        assert!(!v.is_valid(s), "{s}");
    }
    let d = v.validate("The informations are wrong.");
    assert!(d.grammar_issues.iter().any(|i| i.contains("uncountable")), "{:?}", d.grammar_issues);
}

/// Imperatives had no to-infinitive at all: "Remind me to call John
/// tomorrow.", "Ask him to leave.", "Try to leave." all rejected. And "Ask he
/// to leave." validated through older patterns.
#[test]
fn imperatives_take_a_to_infinitive_and_an_object_case_object() {
    let lex = build();
    let v = validator(&lex);
    assert_eq!(tag_in(&lex, "Remind me to call John tomorrow.", "call"), WordType::VerbPl);
    for s in ["Remind me to call John tomorrow.", "Remind me to call my mom tomorrow.", "Ask him to leave.",
              "Ask him to leave the room.", "Try to leave.", "Remember to call.", "Tell the boys to wait."] {
        assert!(v.is_valid(s), "{s}");
    }
    for s in ["Ask he to leave.", "Tell she to wait.", "Remind me to calls John."] {
        assert!(!v.is_valid(s), "{s}");
    }
    // Controls: a destination is not an infinitive, and inversion is not an imperative.
    assert!(v.is_valid("Give it to me."));
    assert!(v.is_valid("Let us go."));
    // mom and dad are words.
    assert!(v.is_valid("My mom is a teacher."));
    assert!(v.is_valid("My dad is here."));
}

/// The engine rejected 11 of Lingua's 16 small-talk replies, all ordinary
/// English (examples/probe_lingua_triage.rs pairs each with controls). Four
/// were TAGGING: a gerund object read as a verb, `about` before `it` or a
/// gerund left an adverb, a stranded `about` never a preposition, and `fun`
/// absent from the lexicon. Asserted as tags, since the frames below would
/// otherwise mask them.
#[test]
fn small_talk_tagging() {
    let lex = build();
    for (s, w, t) in [
        ("Ada likes rowing.", "rowing", WordType::NounSg),
        ("What do you enjoy about rowing?", "rowing", WordType::NounSg),
        ("What do you enjoy about it?", "about", WordType::Preposition),
        ("What are you excited about?", "about", WordType::Preposition),
        ("Rowing is fun.", "fun", WordType::Adjective),
        ("Did Ada and Bo enjoy it?", "did", WordType::VerbPast),
        // Controls: a gerund that takes its own object, and a progressive,
        // keep the verb reading.
        ("He avoids eating the cake.", "eating", WordType::VerbIng),
        ("She is rowing.", "rowing", WordType::VerbIng),
        ("He talked about leaving the city.", "leaving", WordType::VerbIng),
        // An aspectual verb's -ing is its own verb phrase, not an object.
        ("He keeps running to the store.", "running", WordType::VerbIng),
        ("She stopped talking to him.", "talking", WordType::VerbIng),
        ("They started running.", "running", WordType::VerbIng),
    ] {
        assert_eq!(tag_in(&lex, s, w), t, "{s}");
    }
}

/// The other seven had correct tags and no frame (patterns/social_questions.rs
/// plus the trailing vocative). Each new frame is paired with the agreement
/// error it must still reject.
#[test]
fn small_talk_questions_validate_and_still_agree() {
    let lex = build();
    let v = validator(&lex);
    for s in [
        "How did rowing go?",
        "What do you like about rowing, Ada?",
        "Nice to meet you, Ada. ",
        "How often do you practice rowing?",
        "Did you and Ada enjoy rowing?",
        "What do you and Ada like about rowing?",
        "What made you want to try rowing?",
        "What are you talking about?",
        "Would you like to take a break?",
        "What would you rather do?",
        "Do he and Ada like it?",
        "John, come here.",
    ] {
        assert!(v.is_valid(s.trim()), "{s}");
    }
    for s in [
        "Does you and Ada like it?",
        "Did you and Ada enjoyed it?",
        "What do he enjoy about music?",
        "How does rowing goes?",
        "How often does you practice music?",
        "How often do he practice music?",
        "Would you rather stays?",
        "What are he talking about?",
        "Nice to meet he, Ada.",
        // A name with no comma after it is the SUBJECT, not an addressee, so
        // it agrees: this validated through the vocative guard.
        "Ada like music.",
        "Ada like rowing.",
        // ...and still not once a comma elsewhere sends the clause through a
        // re-match of a SPAN, where the guard used to see no mask at all.
        "Ada like music, Bo.",
        "Ada like music, my friend.",
        "Yesterday, Ada like music.",
        // The frames' operator and causative slots are tags; the WORD must be
        // a do-form / make-let. Both of these validated through them.
        "What wanted they like about music?",
        "What liked you eat?",
    ] {
        assert!(!v.is_valid(s), "{s}");
    }
}

/// Question patterns name the operator by TAG, so any finite verb fronted
/// over he/she validated ("Where went he go?"). Judged only where a bare verb
/// after he/she rules out an embedded clause; the controls are the clause
/// readings and the object-pronoun causative that must stay valid.
#[test]
fn a_lexical_verb_is_not_a_do_operator() {
    let lex = build();
    let v = validator(&lex);
    for s in ["Where went he go?", "What wanted she eat?", "Why ran he leave?"] {
        assert!(!v.is_valid(s), "{s}");
    }
    for s in [
        "Where did he go?",
        "Who said he left?",
        "Who said they like it?",
        "How come he left?",
        "What made him leave?",
    ] {
        assert!(v.is_valid(s), "{s}");
    }
}

/// A gerund after a prep/adverb homograph opens a noun phrase only after
/// `about` ("about rowing"); after around/through it is a participial adjunct.
#[test]
fn only_about_takes_a_gerund_as_its_object() {
    let lex = build();
    for (s, w, t) in [
        ("What do you enjoy about rowing?", "about", WordType::Preposition),
        ("She walked around singing.", "around", WordType::Adverb),
        ("He came through smiling.", "through", WordType::Adverb),
    ] {
        assert_eq!(tag_in(&lex, s, w), t, "{s}");
    }
}

/// After a do-question's bare main verb, a noun/verb homograph is its OBJECT:
/// "Does he need help?" tagged `help` a verb (verbs load first). Not after a
/// verb that takes a bare verb ("Did he go eat?").
#[test]
fn a_do_questions_object_is_not_a_second_verb() {
    let lex = build();
    for (s, w, t) in [
        ("Does he need help?", "help", WordType::NounSg),
        ("Does it take time?", "time", WordType::NounSg),
        ("Does it take long?", "long", WordType::Adjective),
        ("Did he go eat?", "eat", WordType::VerbPl),
    ] {
        assert_eq!(tag_in(&lex, s, w), t, "{s}");
    }
}

/// No question frame carried a trailing adjunct, and nothing judged the tense
/// of the main verb under a do-operator. The wrong half includes adjunct-
/// carrying errors, which the new question fallback must not rescue.
#[test]
fn do_questions_take_adjuncts_and_a_base_main_verb() {
    let lex = build();
    let v = validator(&lex);
    for s in [
        "Does it take long?",
        "Does he need help?",
        "Did he give it to her?",
        "Did he put it there?",
        "Did you see it in the park?",
        "Did he put the cup down?",
        "Did he put it in the box?",
        "Where did you put it in the box?",
        "Had he walked?",
        "What are you talking about?",
    ] {
        assert!(v.is_valid(s), "{s}");
    }
    for s in [
        "Did he walked?",
        "Did the man walked?",
        "Did Martin walked?",
        "Did he not walked?",
        "Did he walked to the store?",
        "Does he eats in the park?",
    ] {
        assert!(!v.is_valid(s), "{s}");
    }
}

/// Two holes the question adjunct fallback exposed, because it judges a
/// stripped head that was only ever rejected for lack of a pattern:
/// `whom` as a subject, and a non-clause-taking verb fronted over they/we/you.
#[test]
fn whom_is_not_a_subject_and_want_is_not_an_operator() {
    let lex = build();
    let v = validator(&lex);
    for s in [
        "Whom shall dance?",
        "Whom shall dance tonight?",
        "Whom danced?",
        "What wanted they like?",
        "What wanted they like about music?",
        "What liked they eat?",
    ] {
        assert!(!v.is_valid(s), "{s}");
    }
    for s in [
        "Whom did you see?",
        "Whom shall we invite?",
        "Whom is she meeting?",
        "Who shall dance tonight?",
        "Who said they like it?",
        "What made you leave?",
        "What did they like?",
    ] {
        assert!(v.is_valid(s), "{s}");
    }
}

/// Tagging behind four everyday rejects. `now` after verb + adjective took
/// its noun reading (and so blocked 0-link from making `better` adjectival);
/// an embedded wh-subject was tagged by its verb's TENSE; an embedded
/// clause's verb took an adjective reading (`mean`); and after go/come/help
/// + bare verb the object was still read as a third verb.
#[test]
fn embedded_clauses_time_words_and_serial_verbs_tag_right() {
    let lex = build();
    for (s, w, t) in [
        ("I feel better now.", "now", WordType::Adverb),
        ("I feel better now.", "better", WordType::Adjective),
        ("Nobody knows what happens.", "what", WordType::QuestionWord),
        ("Nobody knows what happened.", "what", WordType::QuestionWord),
        ("I know what you mean.", "mean", WordType::VerbPl),
        ("When did they go eat lunch?", "lunch", WordType::NounSg),
        // Controls.
        ("Now is the time.", "now", WordType::NounSg),
        ("I know what he wants.", "what", WordType::QuestionWord),
    ] {
        assert_eq!(tag_in(&lex, s, w), t, "{s}");
    }
}

#[test]
fn embedded_clauses_time_words_and_serial_verbs_validate() {
    let lex = build();
    let v = validator(&lex);
    for s in [
        "I feel better now.",
        "I feel good now.",
        "Nobody knows what happens.",
        "I know what happens.",
        "I know what you mean.",
        "What happens next?",
        "Who came first?",
        "Did he go eat?",
        "Will he go eat?",
        "Did you help clean?",
        "When did they go eat lunch?",
        "I know what people like.",
        "Now is the time.",
    ] {
        assert!(v.is_valid(s), "{s}");
    }
    for s in [
        "Nobody knows what happen.",
        "I know what happen here.",
        "Will he see go?",
        "Does he goes eat?",
        "Did he went eat?",
        "Whom came first?",
    ] {
        assert!(!v.is_valid(s), "{s}");
    }
}

/// Found by validating the grade-5 and bAbI benchmarks' own sentences: 145 of
/// 3,668 rejected, most of them ordinary story prose and questions.
#[test]
fn benchmark_prose_tags_right() {
    let lex = build();
    for (s, w, t) in [
        // `afterward` was a bulk NOUN and "afterwards" its generated plural.
        ("Afterwards he went to the kitchen.", "afterwards", WordType::Adverb),
        ("Afterward he went to the kitchen.", "afterward", WordType::Adverb),
        // Verb-only stems: the plural object read as an -s verb.
        ("Does he have feathers?", "feathers", WordType::NounPl),
        ("They store fat in their humps.", "humps", WordType::NounPl),
        ("Birds build nests.", "nests", WordType::NounPl),
        ("Birds build their nests.", "their", WordType::Determiner),
        ("Two slices fell.", "slices", WordType::NounPl),
        // The noun of a wh-phrase (0-whn), and `much` with no noun.
        ("Which book is she reading?", "book", WordType::NounSg),
        ("Which box is the lightest?", "box", WordType::NounSg),
        ("How many objects is Daniel carrying?", "objects", WordType::NounPl),
        ("How much does it cost?", "much", WordType::Adverb),
        ("How much does it cost?", "cost", WordType::VerbBase),
        ("Which book did the boy read?", "read", WordType::VerbBase),
        // A clause-final participle after be (0-bepast).
        ("How many slices are left?", "left", WordType::VerbPast),
        // Controls: a free relative keeps its verb, a real -s verb stays one.
        ("What matters is love.", "matters", WordType::VerbSg),
        ("She slices the bread.", "slices", WordType::VerbSg),
        ("He objects to it.", "objects", WordType::VerbSg),
        ("I think it works.", "works", WordType::VerbSg),
        ("Sideways it slid.", "sideways", WordType::Adverb),
    ] {
        assert_eq!(tag_in(&lex, s, w), t, "{s}");
    }
}

#[test]
fn benchmark_prose_validates() {
    let lex = build();
    let v = validator(&lex);
    for s in [
        "Afterwards he went to the kitchen.",
        "Afterwards they journeyed to the bathroom.",
        "Does he have feathers?",
        "Does a robin have feathers?",
        "All birds have feathers.",
        "They store fat in their humps.",
        "Birds build their nests.",
        "Two slices are left.",
        "What is Daniel carrying?",
        "How many objects is Daniel carrying?",
        "Which book is she reading?",
        "Which books is she reading?",
        "Which book did the boy read?",
        "How many marbles does Max have?",
        "How many stickers does Sara have now?",
        "How much water is left?",
        "How many slices are left?",
        "How many seats are empty?",
        "How many dogs are there?",
        "How much does it cost?",
        "Who is tall?",
        "Who is the tallest?",
        "Which box is the lightest?",
        "Who did Bill give the apple to?",
        "What did you put it in?",
        "What matters is love.",
    ] {
        assert!(v.is_valid(s), "{s}");
    }
    for s in [
        "How many marbles do Max have?",
        "How many marbles does they have?",
        "How many objects are Daniel carrying?",
        "Which books are she reading?",
        "How many dogs is there?",
        "Which boxes is the lightest?",
        "Which dogs is big?",
        "What is the big?",
        "Who is the big?",
        "Which the box is big?",
        "How dogs are there?",
        "Who did he give they to?",
        "Who did he gave it to?",
        "How much does it costs?",
    ] {
        assert!(!v.is_valid(s), "{s}");
    }
}

/// Found when Lexi began consulting the engine on its own explanations
/// (lexi answer/dictionary.rs): "Like all mammals, it is warm-blooded." and
/// "An owl is a nocturnal bird of prey with large eyes." were refused.
#[test]
fn like_as_a_preposition_and_prey_as_a_noun() {
    let lex = build();
    for (s, w, t) in [
        ("Like all mammals, it is warm-blooded.", "like", WordType::Preposition),
        ("Like his father, he is tall.", "like", WordType::Preposition),
        ("He is like his father.", "like", WordType::Preposition),
        ("Like me, she reads.", "me", WordType::PronounObj),
        ("An owl is a bird of prey with large eyes.", "prey", WordType::NounSg),
        // Controls: the verb stays a verb.
        ("I like his father.", "like", WordType::VerbPl),
        ("They like all mammals.", "like", WordType::VerbPl),
    ] {
        assert_eq!(tag_in(&lex, s, w), t, "{s}");
    }
    let v = validator(&lex);
    for s in [
        "Like all mammals, it is warm-blooded and live-bearing.",
        "Like his father, he is tall.",
        "He is like his father.",
        "An owl is a nocturnal bird of prey with large forward-facing eyes.",
        "The wolf hunts its prey.",
        "I like his father.",
    ] {
        assert!(v.is_valid(s), "{s}");
    }
    for s in ["He are like his father.", "Like all mammals, it are warm-blooded.", "Like all mammals, him is warm-blooded."] {
        assert!(!v.is_valid(s), "{s}");
    }
}

/// The last 24 rejects among the benchmarks' own sentences (grade-5 + bAbI).
#[test]
fn benchmark_residue_tags_right() {
    let lex = build();
    for (s, w, t) in [
        ("None were absent today.", "none", WordType::PronounSubj),
        ("None of the students were absent today.", "none", WordType::Determiner),
        ("Are all of the apples red?", "all", WordType::Determiner),
        ("Max has 3 more marbles than Lee.", "more", WordType::Adjective),
        ("At first he made many mistakes.", "first", WordType::NounSg),
        ("What does happy mean?", "happy", WordType::NounSg),
        ("What does happy mean?", "does", WordType::VerbSg),
        ("Was the student absent today?", "today", WordType::Adverb),
        ("Why did the sky turn brown?", "turn", WordType::VerbBase),
        ("Why did the sky turn brown?", "brown", WordType::Adjective),
        // Controls.
        ("She is more beautiful.", "more", WordType::Adverb),
        ("The meeting is today.", "today", WordType::NounSg),
        ("Did the man hit the ball?", "man", WordType::NounSg),
        // A word right after a determiner is not the do-question's main verb.
        ("Did the dog of the girl run?", "girl", WordType::NounSg),
        ("Did the dog of the girl run?", "run", WordType::VerbPl),
        ("What does this mean?", "mean", WordType::VerbBase),
    ] {
        assert_eq!(tag_in(&lex, s, w), t, "{s}");
    }
}

#[test]
fn benchmark_residue_validates() {
    let lex = build();
    let v = validator(&lex);
    for s in [
        "Are all of the apples red?",
        "Are all the apples red?",
        "At first he made many mistakes.",
        "Does Priya have a library card?",
        "Does the box of chocolates fit in the box?",
        "Max has 3 more marbles than Lee.",
        "None of the students were absent today.",
        "The rest are green.",
        "The rest is history.",
        "Was Ella awake and full of energy?",
        "Was any student absent today?",
        "Was it going to rain?",
        "What did Ana do after she added the eggs?",
        "What does discombobulated mean?",
        "What is the passage mostly about?",
        "Where will jason go?",
        "Where will John go?",
        "Who did not understand fractions?",
        "Who liked to read?",
        "Who understood fractions?",
        "Why did the leaves turn brown?",
        "Did the dog of the girl run?",
        "He ate more food than she did.",
    ] {
        assert!(v.is_valid(s), "{s}");
    }
    for s in [
        "Is all the apples red?",
        "Is all of the apples red?",
        "Do the box of chocolates fit?",
        "Does the boxes of chocolates fit?",
        "Were Ella awake and happy?",
        "Are it going to rain?",
        "What are the passage about?",
        "Where will John goes?",
        "Who do not come?",
        "Who did not came?",
        "Who understand fractions?",
        "Where understood fractions?",
        "Who saw he?",
        "Who liked to reads?",
        "What did Ana do after she add the eggs?",
        "A rest are good.",
        "Did the dog of the girl ran?",
        // Each pins one lexical licence check in social_questions.rs: they
        // validate with it stubbed out.
        "Who did never come?",
        "Who ran quickly go?",
        "Ought the boy eat it?",
        "Are the the apples red?",
        "Is it eating to run?",
        "Was he running to leave the house?",
    ] {
        assert!(!v.is_valid(s), "{s}");
    }
}

/// Inverted perfects had no frame with a noun-phrase subject ("Has he
/// gone?" rejected), while the BARE verb ("Has he go?") rode do-frames.
#[test]
fn perfect_questions_tags_right() {
    let lex = build();
    for (s, w, t) in [
        ("Have the boys left?", "left", WordType::VerbPast),
        ("Has the boy run?", "run", WordType::VerbPast),
        ("Have you finished?", "you", WordType::PronounSubj),
        // Controls: a bare verb is kept for the check to judge, and "you"
        // before a noun phrase stays the object.
        ("Has the boy eat it?", "eat", WordType::VerbPl),
        ("Have you any money?", "you", WordType::PronounObj),
    ] {
        assert_eq!(tag_in(&lex, s, w), t, "{s}");
    }
}

#[test]
fn perfect_questions_and_final_prepositions() {
    let lex = build();
    let v = validator(&lex);
    for s in [
        "Has he gone?",
        "Where has John gone?",
        "Has the boy eaten the cake?",
        "Had the dog eaten it?",
        "Has Mary seen it?",
        "Where had the man gone?",
        "Have the boys left?",
        "Has the boy run?",
        "Has he come?",
        "Have you finished?",
        "Have you ever seen it?",
        "Has he not left?",
        "How often has he visited?",
        "He left after her.",
        "He left after she did.",
        "He is taller than she.",
        "Did he give it to her?",
        "Is it near the big house?",
        "Is the box of chocolates big?",
        "Is the box of chocolates bigger than the box?",
        "Are all of the boys big?",
    ] {
        assert!(v.is_valid(s), "{s}");
    }
    for s in [
        "Where has John go?",
        "Has the boy eat it?",
        "Has he go?",
        "Have they walk?",
        "Has they gone?",
        "Have he gone?",
        "Have the boy eaten?",
        "Has the boys left?",
        "What did Ana do after she?",
        "He left after she.",
        "Are these of the apples red?",
        "Are the box of chocolates big?",
        // Each pins a licence check: the operator is the literal word.
        "Where went John gone?",
        "Saw the boy eaten it?",
        "Wanted he gone?",
    ] {
        assert!(!v.is_valid(s), "{s}");
    }
}

/// The declarative perfect (rule 2b-perf2): a participle whose form is also
/// the base (come, become, run) read as a present verb after has/have/had, so
/// "Had I known, I would have come." and "She has come." rejected while their
/// "gone" twins passed.
#[test]
fn declarative_perfect_tags_right() {
    let lex = build();
    for (s, w, t) in [
        ("Had I known, I would have come.", "come", WordType::VerbPast),
        ("She has come.", "come", WordType::VerbPast),
        ("She has never come.", "come", WordType::VerbPast),
        ("They have become friends.", "become", WordType::VerbPast),
        ("Having come home, he slept.", "come", WordType::VerbPast),
        // Controls: "had better" takes a bare verb, and a bare verb that is
        // no participle keeps its form.
        ("He had better come.", "come", WordType::VerbPl),
        ("She has eat it.", "eat", WordType::VerbPl),
    ] {
        assert_eq!(tag_in(&lex, s, w), t, "{s}");
    }
}

/// perfect_statements.rs: noun-phrase subjects × has/have/had (after a modal
/// too) × one adverb or `not` × a complement.
#[test]
fn declarative_perfect_statements() {
    let lex = build();
    let v = validator(&lex);
    for s in [
        "Had I known, I would have come.",
        "I would have come.",
        "He would have come.",
        "She has come.",
        "They will have come.",
        "She has never come.",
        "He has not come home.",
        "They have become friends.",
        "She had seen it.",
        "They had gone home.",
        "She had never seen it.",
        "He has never gone home.",
        "They have not gone home.",
        "She had not seen it.",
        "She had not seen the man.",
        "He had better come.",
    ] {
        assert!(v.is_valid(s), "{s}");
    }
    for s in [
        "He has go.",
        "He have gone.",
        "They has gone.",
        "I has seen it.",
        "He have never gone home.",
        "He would has come.",
        // The licence: the auxiliary is the literal word, before a participle.
        "She saw ate it.",
        "She had saw it.",
        "She had ate the cake.",
        "He would like seen it.",
        "The dog likes eaten the bone.",
    ] {
        assert!(!v.is_valid(s), "{s}");
    }
}

/// A plural quantifier + "of" + a PLURAL noun phrase takes a plural verb.
/// "Some of you has come here." used to reject only because `come` was
/// mis-tagged; its "gone" twin validated through `trailing_adjunct`.
#[test]
fn plural_partitive_agreement() {
    let lex = build();
    let v = validator(&lex);
    for s in [
        "Some of you have come here.",
        "Some of the men have gone.",
        "Most of them are tall.",
        "Many of the boys were late.",
        // A singular noun phrase takes a singular verb; none/any go either way.
        "All of the cake is gone.",
        "Some of the water was cold.",
        "None of them is here.",
        "None of them are here.",
        "Each of the students has a book.",
    ] {
        assert!(v.is_valid(s), "{s}");
    }
    for s in [
        "Some of you has gone.",
        "Some of the men has come.",
        "Most of the boys is tall.",
        "All of them was happy.",
        "Both of us likes it.",
    ] {
        assert!(!v.is_valid(s), "{s}");
    }
}

/// A clause-opening noun-phrase subject agrees with has/have
/// (`check_np_have_agreement`), and a declarative has/have/had takes a
/// participle (`check_declarative_perfect_bare`).
#[test]
fn has_have_agreement_with_noun_phrases() {
    let lex = build();
    let v = validator(&lex);
    for s in [
        "The boys have left.",
        "The boy has left.",
        "John and Mary have left.",
        "The boys and I have left.",
        "Yesterday the boys have left.",
        // Notional plural, invariant and plural-only nouns, -s names.
        "The staff have decided.",
        "The team has won.",
        "The family have moved.",
        "The sheep has gone.",
        "The data have been checked.",
        "The scissors have gone.",
        "James has left.",
        "The Smiths have left.",
        "Ten dollars has been paid.",
        // The verb's subject is not the nearest noun.
        "The leader of the rebels has fled.",
        "The boys' teacher has left.",
        "The boy I have seen is tall.",
        // Possession and bare-verb idioms.
        "They have work.",
        "She has fun.",
        "He had better eat.",
        "I had rather eat.",
        "I have to go.",
        "She has let him go.",
        "They have run home.",
    ] {
        assert!(v.is_valid(s), "{s}");
    }
    for s in [
        "The boys has left.",
        "The boy have left.",
        "John and Mary has left.",
        "The man and the boy has gone.",
        "The big dogs has eaten.",
        "The children has gone.",
        "John have gone home.",
        "She has eat it.",
        "He has take it.",
        "I have eat.",
    ] {
        assert!(!v.is_valid(s), "{s}");
    }
}

/// A participle-only form after a lexical verb, or as the only verb of a
/// clause whose verb was read as a compound noun, needs an auxiliary
/// (`check_participle_without_auxiliary`); so does any participle after a
/// lexical verb + not/never (`check_serial_finite_verbs`).
#[test]
fn participles_need_an_auxiliary() {
    let lex = build();
    let v = validator(&lex);
    for s in [
        "She got married.",
        "He had gone.",
        "She was seen.",
        "I have never seen it.",
        "They have often gone home.",
        "It became known.",
        "The boy saw stolen goods.",
        "She found broken glass.",
        "Job done.",
        "The work done, he left.",
        "The man seen yesterday was tall.",
        "The bank guards seen yesterday were tall.",
        "The bank guards taken, the crowd left.",
        "He seemed never satisfied.",
        "They left, never returned.",
        "He said never mind.",
    ] {
        assert!(v.is_valid(s), "{s}");
    }
    for s in [
        "He walked gone home.",
        "I would want gone.",
        "She wants not seen it.",
        "The boy wants eaten the cake.",
        "The boys want gone home.",
        "She saw never left.",
    ] {
        assert!(!v.is_valid(s), "{s}");
    }
}

/// `smell` was registered only as a noun, so "We smell the bread." read it
/// as one and "smelled" had no stem — an Unknown word (found by Lexi).
#[test]
fn smell_is_a_verb() {
    let lex = build();
    for (s, w, t) in [
        ("We smell the bread.", "smell", WordType::VerbBase),
        ("We smelled the bread.", "smelled", WordType::VerbPast),
        ("It smells good.", "smells", WordType::VerbSg),
        // Control: the noun is still a noun.
        ("The smell was strong.", "smell", WordType::NounSg),
    ] {
        assert_eq!(tag_in(&lex, s, w), t, "{s}");
    }
}

/// Found by talking to Lexi (third session). A clause-final better/worse
/// after a verb is its adverb, after be/a linking verb its adjective; the
/// verb reading ("to better") needs an object (rule 0-better).
#[test]
fn better_after_a_verb_is_not_the_verb() {
    let lex = build();
    for (s, w, t) in [
        ("I could have done better.", "better", WordType::Adverb),
        ("You could do better.", "better", WordType::Adverb),
        ("He did better than me.", "better", WordType::Adverb),
        ("I could have been better.", "better", WordType::Adjective),
        ("Things got worse.", "worse", WordType::Adjective),
    ] {
        assert_eq!(tag_in(&lex, s, w), t, "{s}");
    }
    // Controls: the verb, and the "had better" idiom.
    assert_ne!(tag_in(&lex, "They want to better themselves.", "better"), WordType::Adverb);
    assert_ne!(tag_in(&lex, "You had better go.", "better"), WordType::Adverb);
    let v = validator(&lex);
    for s in ["I could have done better.", "She has done better.", "You could do better.", "I could have been better."] {
        assert!(v.is_valid(s), "{s}");
    }
}

/// The OBJECT of a finite verb that is a noun/verb homograph is the noun
/// (rule 0-vobj); `molten` is an adjective and `lava` a noun (they sat in
/// the verb list); and a singular-only noun ending in -s is not a plural.
/// Found when Lexi's own description of a volcano was refused.
#[test]
fn homograph_objects_are_nouns() {
    let lex = build();
    for (s, w, t) in [
        ("The volcano erupts rock and gas.", "rock", WordType::NounSg),
        ("The volcano erupts rock and gas.", "gas", WordType::NounSg),
        ("She bought milk and bread.", "milk", WordType::NounSg),
        ("It erupts molten rock.", "molten", WordType::Adjective),
        ("It erupts molten rock.", "rock", WordType::NounSg),
        ("The lava cooled.", "lava", WordType::NounSg),
        ("A volcano is a mountain that erupts molten rock and gas.", "gas", WordType::NounSg),
    ] {
        assert_eq!(tag_in(&lex, s, w), t, "{s}");
    }
    // Controls: a verb that takes a bare verb keeps it, and "melted" is the
    // past of melt (not "molten").
    assert_eq!(tag_in(&lex, "He did eat.", "eat"), WordType::VerbPl);
    assert_eq!(tag_in(&lex, "I let go.", "go"), WordType::VerbPl);
    assert_eq!(tag_in(&lex, "The ice has melted.", "melted"), WordType::VerbPast);
}

/// Adjective + bare singular (mass) object had no frame: "She drinks cold
/// water." rejected while "She drinks water." passed. The plural twin
/// existed (patterns/log_august.rs).
#[test]
fn adjective_mass_objects() {
    let lex = build();
    let v = validator(&lex);
    for s in [
        "She drinks cold water.",
        "He makes fresh bread.",
        "I like hot tea.",
        "She sells fresh bread and milk.",
        "A volcano is a mountain that erupts molten rock and gas.",
    ] {
        assert!(v.is_valid(s), "{s}");
    }
    for s in ["She drink cold water.", "He make fresh bread.", "The boys drinks cold water."] {
        assert!(!v.is_valid(s), "{s}");
    }
}

/// Imperative + indirect object + direct object + PP/adverb: "Give me a
/// synonym for big." had no frame (only the bare double object did).
#[test]
fn imperative_double_object_with_a_tail() {
    let lex = build();
    let v = validator(&lex);
    for s in [
        "Give me a book for John.",
        "Give me a synonym for big.",
        "Tell me a story about dogs.",
        "Show me the way to the park.",
        "Give me the book now.",
        "Give me 5 apples.",
        "Give me three red apples.",
    ] {
        assert!(v.is_valid(s), "{s}");
    }
    for s in ["Give he a book for John.", "Gives me a book for John.", "Give me a books for John.", "Give me a book for he."] {
        assert!(!v.is_valid(s), "{s}");
    }
}

/// Error explanations found by talking to Lexi: a coordinated object
/// pronoun with a NOUN PHRASE ("Me and my friends played" VALIDATED), "would
/// of", and their/there for they're.
#[test]
fn common_errors_are_named() {
    let lex = build();
    let v = validator(&lex);
    for (s, says) in [
        ("Me and my friends played soccer.", "My friends and I played soccer"),
        ("My friends and me played soccer.", "My friends and I played soccer"),
        ("Him and the boys left.", "He and the boys left"),
        ("She would of come.", "She would have come"),
        ("I could of done better.", "I could have done better"),
        ("Their going to the park tomorrow.", "They're going to the park tomorrow"),
    ] {
        let d = v.validate(s);
        assert!(!v.is_valid(s), "{s}");
        assert!(d.grammar_issues.iter().any(|i| i.contains(says)), "{s}: {:?}", d.grammar_issues);
    }
    for s in [
        "My friends and I played soccer.",
        "They saw me and my friends.",
        "The cat and the dog played.",
        "She would think of him.",
        "Their going away was sad.",
        "There is a dog.",
    ] {
        assert!(v.is_valid(s), "{s}");
    }
}

/// Found through Lingua's replies: "How did surfing go?" rejected while
/// "How did the game go?" passed — a gerund SUBJECT after a do-operator kept
/// its verb tag (rule 0-gersubj). An -ing verb's object is a noun too
/// ("stop eating LUNCH", rule 0-vobj).
#[test]
fn gerund_subjects_and_objects_of_ing_verbs() {
    let lex = build();
    assert_eq!(tag_in(&lex, "How did surfing go?", "surfing"), WordType::NounSg);
    assert_eq!(tag_in(&lex, "Did he stop eating lunch?", "lunch"), WordType::NounSg);
    // Controls: an -ing complement keeps its verb tag, and see/watch take a
    // NOUN object directly ("watching dance"), a bare verb only after one.
    assert_eq!(tag_in(&lex, "Did he stop running?", "running"), WordType::VerbIng);
    assert_eq!(tag_in(&lex, "She was watching dance.", "dance"), WordType::NounSg);
    assert_eq!(tag_in(&lex, "He did eat.", "eat"), WordType::VerbPl);
}

/// The yes/no do-question with a bare subject ("Does music help?") and an
/// -ing complement ("Did he stop running?") had no frames.
#[test]
fn do_questions_with_bare_subjects_and_ing_complements() {
    let lex = build();
    let v = validator(&lex);
    for s in [
        "How did surfing go?",
        "Does music help?",
        "Does swimming help?",
        "Did he stop running?",
        "Why did he stop eating lunch?",
    ] {
        assert!(v.is_valid(s), "{s}");
    }
    for s in [
        "Do music help?",
        "Do he stop running?",
        "Did he stops running?",
        "Stopped he running?",
        "Wanted he swimming?",
        "How did surfing went?",
    ] {
        assert!(!v.is_valid(s), "{s}");
    }
}

/// Found in a conversation with Lexi: music genres were verb-only (jazz, rap,
/// funk) or missing (blues, techno), so "Elena likes jazz." rejected.
#[test]
fn music_genres_are_nouns() {
    let lex = build();
    let v = validator(&lex);
    assert_eq!(tag_in(&lex, "Elena likes jazz.", "jazz"), WordType::NounSg);
    for s in ["Elena likes jazz.", "She loves the blues.", "He listens to rap.", "They played techno."] {
        assert!(v.is_valid(s), "{s}");
    }
    // Controls: the verbs survive.
    for s in ["She jazzed up the room.", "He raps on the door."] {
        assert!(v.is_valid(s), "{s}");
    }
}

/// concrete.rs nouns known only as ADJECTIVES (metal, plastic) or not at all
/// (arc) had no noun reading. Colours stay adjectives before a noun.
#[test]
fn material_nouns_are_nouns_but_colours_still_modify() {
    let lex = build();
    let v = validator(&lex);
    assert_eq!(tag_in(&lex, "Plastic is cheap.", "plastic"), WordType::NounSg);
    for s in ["Plastic is cheap.", "The bottle is made of plastic.", "The ball flew in an arc."] {
        assert!(v.is_valid(s), "{s}");
    }
    assert_eq!(tag_in(&lex, "The crimson ball rolled.", "crimson"), WordType::Adjective);
    assert_eq!(tag_in(&lex, "He bought a plastic cup.", "plastic"), WordType::Adjective);
}

/// A name + two -s homographs: "Sam watches films" read "Sam watches" as a
/// plural noun subject with `films` its verb (rule 0-plsubj, name case).
/// `movie` was in the verb list, so "movies" was a verb too.
#[test]
fn a_name_and_two_homographs() {
    let lex = build();
    let v = validator(&lex);
    assert_eq!(tag_in(&lex, "Sam watches films.", "watches"), WordType::VerbSg);
    assert_eq!(tag_in(&lex, "Sam watches films.", "films"), WordType::NounPl);
    assert_eq!(tag_in(&lex, "Sam and Ada watch films.", "watch"), WordType::VerbPl);
    assert_eq!(tag_in(&lex, "Sam watches movies.", "movies"), WordType::NounPl);
    // `movie` is not a verb (it sat in verbs/sublexicon.rs).
    assert!(!lex.has_type("movie", &WordType::VerbBase));
    for s in ["Sam watches films.", "Sam and Ada watch films.", "You and Ada watch films."] {
        assert!(v.is_valid(s), "{s}");
    }
    // The agreement errors stay errors.
    for s in ["Sam and Ada watches films.", "Sam and Ada films birds."] {
        assert!(!v.is_valid(s), "{s}");
    }
    // Control: a brand modifier before a plural noun is untouched.
    assert_eq!(tag_in(&lex, "The Rolex watches cost money.", "watches"), WordType::NounPl);
}

/// Mass nouns take no plural and no article — "a shoe is clothing".
#[test]
fn mass_nouns() {
    use lexicon_grammaticae::lexicon::is_mass_noun;
    for w in ["clothing", "furniture", "jewelry", "music", "advice"] {
        assert!(is_mass_noun(w), "{w}");
    }
    // Invariant and plural-only nouns DO count.
    for w in ["sheep", "scissors", "dog"] {
        assert!(!is_mass_noun(w), "{w}");
    }
    let lex = build();
    let v = validator(&lex);
    assert!(!v.is_valid("The clothings are dirty."));
}

/// A subject that disagrees with its verb is rejected WITH a reason and a
/// correction (it used to be rejected in silence). Explain-only: the
/// verdicts are unchanged, and a correct sentence gets no such issue.
#[test]
fn agreement_rejects_say_why() {
    use lexicon_grammaticae::ValidationResult;
    let lex = build();
    let v = validator(&lex);
    for (bad, fix) in [
        ("The cats is sleeping.", "The cats are sleeping"),
        ("The children was playing outside.", "The children were playing outside"),
        ("They is happy.", "They are happy"),
        ("The boy run fast.", "The boy runs fast"),
        ("Tom and Ann was here.", "'Tom and Ann' is plural"),
    ] {
        let d = v.validate(bad);
        assert_eq!(d.result, ValidationResult::Error, "{bad}");
        assert!(d.grammar_issues.iter().any(|i| i.contains(fix)), "{bad}: {:?}", d.grammar_issues);
    }
    for good in ["The cats are sleeping.", "The sheep is white.", "The team are winning."] {
        assert!(!v.validate(good).grammar_issues.iter().any(|i| i.contains("so the verb is")), "{good}");
    }
}

/// Do-support negation with any subject and a plural object: "I don't like
/// dogs." and "Tom doesn't like dogs." rejected (negation.rs never had the
/// shapes) while "I don't like broccoli." passed. negated_statements.rs.
#[test]
fn negated_statements_take_any_subject_and_object() {
    let lex = build();
    let v = validator(&lex);
    for ok in [
        "I don't like dogs.",
        "He doesn't like dogs.",
        "Tom doesn't like dogs.",
        "The man doesn't like dogs.",
        "Tom and Mary don't like dogs.",
        "The boys didn't eat the apples.",
        "She does not really want to go home.",
        "They don't talk to me.",
    ] {
        assert!(v.is_valid(ok), "{ok}");
    }
    // The operator is licensed by its WORDS, and agreement still holds.
    for bad in [
        "He wants not eat apples.",
        "He likes never eat apples.",
        "He don't like dogs.",
        "The boys doesn't like dogs.",
        "Tom and Mary doesn't like dogs.",
        "He doesn't likes dogs.",
        "She doesn't liked dogs.",
    ] {
        assert!(!v.is_valid(bad), "{bad}");
    }
}

/// A clause re-judged alone is re-resolved lowercase, so a name the lexicon
/// does not know ("Kenji") came back Unknown there: "I'm Kenji and I'm a
/// nurse." rejected while the "Sam" twin validated with identical tags.
#[test]
fn an_unknown_name_survives_a_clause_split() {
    let lex = build();
    let v = validator(&lex);
    for ok in ["I'm Kenji and I'm a nurse.", "Kenji is tall and Kenji is kind.", "I'm Kenji and I like tea."] {
        assert!(v.is_valid(ok), "{ok}");
    }
    for bad in ["I'm Kenji and I is a nurse.", "Kenji are tall and Kenji is kind."] {
        assert!(!v.is_valid(bad), "{bad}");
    }
}

/// A suggestion is built from the expanded words; where the user wrote a
/// contraction it is given back contracted.
#[test]
fn suggestions_keep_the_users_contractions() {
    let lex = build();
    let v = validator(&lex);
    let issues = v.validate("She don't like coffee.").grammar_issues;
    assert!(issues.iter().any(|i| i.contains("\"She doesn't like coffee\"")), "{issues:?}");
    let issues = v.validate("She do not like coffee.").grammar_issues;
    assert!(issues.iter().any(|i| i.contains("\"She does not like coffee\"")), "{issues:?}");
}

/// "last" before a time noun is its modifier, not the verb "to last" — the
/// TAG, since "Tom moved to Paris last year." validated either way.
#[test]
fn last_before_a_time_noun_modifies_it() {
    let lex = build();
    assert_eq!(tag_in(&lex, "He moved to Canada last year.", "last"), WordType::Adjective);
    assert_eq!(tag_in(&lex, "I saw him last night.", "last"), WordType::Adjective);
    // The verb keeps its reading before an article or a plural.
    assert_eq!(tag_in(&lex, "It will last a year.", "last"), WordType::VerbBase);
    let v = validator(&lex);
    for ok in ["I saw him last night.", "Amara moved to Canada last year.", "We will meet next week.", "She calls me every evening."] {
        assert!(v.is_valid(ok), "{ok}");
    }
}

/// An object pronoun followed by an adjunct was invisible to the case
/// check: "I saw she yesterday." validated (on main).
#[test]
fn object_case_is_judged_before_an_adjunct() {
    let lex = build();
    let v = validator(&lex);
    for bad in ["I saw she yesterday.", "I saw she last night.", "She called he again."] {
        assert!(!v.is_valid(bad), "{bad}");
    }
    for ok in ["I saw her last night.", "So do I now.", "I love you too."] {
        assert!(v.is_valid(ok), "{ok}");
    }
}

/// Tag questions: every one rejected, positive or negative.
#[test]
fn tag_questions() {
    let lex = build();
    let v = validator(&lex);
    for ok in [
        "You like tea, don't you?",
        "The weather is nice today, isn't it?",
        "They left, did they?",
        "She can swim, can't she?",
        "I'm right, aren't I?",
    ] {
        assert!(v.is_valid(ok), "{ok}");
    }
    for bad in [
        "You like tea, doesn't you?",
        "The weather is nice, aren't it?",
        "The weather are nice, isn't it?",
        "He go home, didn't he?",
    ] {
        assert!(!v.is_valid(bad), "{bad}");
    }
}

/// Given names in the bulk word list: "sofia" was a common noun, so "Sofia
/// loves horses." read the compound "sofia loves" with `horses` its verb.
#[test]
fn sofia_is_a_name() {
    let lex = build();
    assert_eq!(tag_in(&lex, "Sofia loves horses.", "sofia"), WordType::ProperNoun);
    assert_eq!(tag_in(&lex, "Sofia loves horses.", "loves"), WordType::VerbSg);
    assert_eq!(tag_in(&lex, "Nigel likes tea.", "nigel"), WordType::ProperNoun);
    // "Rufus loves chasing squirrels." read "rufus loves" as a compound.
    assert_eq!(tag_in(&lex, "Rufus loves chasing squirrels.", "loves"), WordType::VerbSg);
}

/// A number predicate after a name or noun phrase: "Sofia is seven."
/// rejected (only the pronoun subject had a frame).
#[test]
fn an_age_predicate_takes_any_subject() {
    let lex = build();
    let v = validator(&lex);
    for ok in ["Maria is seven.", "My granddaughter is seven.", "The boys are ten."] {
        assert!(v.is_valid(ok), "{ok}");
    }
    for bad in ["The boys is ten.", "The boy are ten.", "Maria are seven."] {
        assert!(!v.is_valid(bad), "{bad}");
    }
}

/// A name or noun-phrase subject + verb + gerund + object: "Maria loves
/// drawing horses." read `loves` as a noun and `horses` as the verb. TAGS:
/// it validated either way.
#[test]
fn a_gerund_object_after_a_named_subject() {
    let lex = build();
    assert_eq!(tag_in(&lex, "Maria loves drawing horses.", "loves"), WordType::VerbSg);
    assert_eq!(tag_in(&lex, "Maria loves drawing horses.", "horses"), WordType::NounPl);
    assert_eq!(tag_in(&lex, "The girl loves drawing horses.", "loves"), WordType::VerbSg);
    assert_eq!(tag_in(&lex, "The boys love painting houses.", "love"), WordType::VerbPl);
}

/// "childrens" was generated as the plural of a stray singular reading of
/// "children", and "The childrens are playing outside." validated.
#[test]
fn a_double_plural_is_not_a_word() {
    let lex = build();
    let v = validator(&lex);
    assert!(!v.is_valid("The childrens are playing outside."));
    assert!(v.is_valid("The children are playing outside."));
    assert!(v.is_valid("The peoples of Europe are diverse."));
    assert_eq!(lexicon_grammaticae::lexicon::correct_double_plural("childrens"), Some("children"));
}

/// A coordinated plural object before a time phrase: "I grew tomatoes and
/// peppers this summer." read `peppers` as a verb with "this summer" its
/// object. TAGS: the sentence validated either way.
#[test]
fn a_coordinated_object_before_a_time_phrase() {
    let lex = build();
    assert_eq!(tag_in(&lex, "I grew tomatoes and peppers this summer.", "peppers"), WordType::NounPl);
    assert_eq!(tag_in(&lex, "We bought eggs and plants yesterday.", "plants"), WordType::NounPl);
    // Two predicates stay two: the second verb agrees with the first.
    assert_eq!(tag_in(&lex, "She sells eggs and milks cows.", "milks"), WordType::VerbSg);
    // …even before a time phrase, where only that agreement tells them apart.
    assert_eq!(tag_in(&lex, "She sells eggs and milks every morning.", "milks"), WordType::VerbSg);
}

/// A name opening the clause, then an -s noun/verb homograph: "John WALKS to
/// school." read the plural noun "John walks" and left the clause verbless
/// — "John works hard." and "John plays the piano." REJECTED while their
/// pronoun twins passed. Coordination and a later finite verb keep the
/// compound reading.
#[test]
fn a_name_before_an_s_homograph_is_its_subject() {
    let lex = build();
    let v = validator(&lex);
    for s in ["John walks to school.", "Priya works as a nurse.", "John works hard."] {
        let w = s.split(' ').nth(1).unwrap();
        assert_eq!(tag_in(&lex, s, w), WordType::VerbSg, "{s}");
    }
    for ok in ["John works hard.", "John walks to school.", "John plays the piano."] {
        assert!(v.is_valid(ok), "{ok}");
    }
    assert!(!v.is_valid("Sam and Ada walks to school."));
}

/// A regular -ed participle after a linking verb is its predicate adjective,
/// though the lexicon lists none: "I feel stressed." REJECTED (`stressed`
/// tagged VerbPast) while "I feel worried." passed. An object after it keeps
/// the verb reading, and so the error.
#[test]
fn a_participle_after_a_linking_verb_is_adjectival() {
    let lex = build();
    let v = validator(&lex);
    assert_eq!(tag_in(&lex, "I feel stressed about work.", "stressed"), WordType::Adjective);
    for ok in ["I feel stressed.", "He felt betrayed.", "They stayed married.", "He remained seated."] {
        assert!(v.is_valid(ok), "{ok}");
    }
    assert!(!v.is_valid("I feel stressed the dog."));
}

/// A wh-noun with a prepositional phrase before do-support: "What kind of
/// music do you like?" was REJECTED (no frame, and the agreement walk read
/// "music do" as subject and verb) while "What music do you like?" passed.
/// The operator still agrees with the pronoun after it.
#[test]
fn a_wh_noun_with_a_pp_takes_do_support() {
    let lex = build();
    let v = validator(&lex);
    for ok in [
        "What kind of music do you like?",
        "What kinds of books do you read?",
        "What sort of food did they eat?",
        "What type of music does she like?",
    ] {
        assert!(v.is_valid(ok), "{ok}");
    }
    for bad in [
        "What kind of music does you like?",
        "What kind of music do she like?",
        "What kinds of books does they read?",
        "What kind of music do you liked?",
        "What kind of music do I likes?",
    ] {
        assert!(!v.is_valid(bad), "{bad}");
    }
}

/// "What do you?" and "Why eat they?" VALIDATED through `q_what_are_pronoun`
/// (QuestionWord + any plural verb + pronoun), found when Sermo, the
/// conversational model, proposed "What do you?" as a reply. Only the
/// elliptical do-question with an adjunct wh-word is English.
#[test]
fn an_elliptical_do_question_needs_do_and_an_adjunct_wh_word() {
    let lex = build();
    let v = validator(&lex);
    for ok in ["Why do you?", "Where do they?", "When do we?", "What are you?", "Who are they?"] {
        assert!(v.is_valid(ok), "{ok}");
    }
    for bad in ["What do you?", "Who do you?", "How do you?", "Why eat they?"] {
        assert!(!v.is_valid(bad), "{bad}");
    }
}

/// "That sounds hard." was REJECTED: "that sounds" tagged determiner + plural
/// noun, as in "those sounds" ("That seems hard." passed: "seems" has no noun
/// reading). A singular demonstrative before a linking-verb homograph and a
/// predicate is pronoun + verb; a plural demonstrative, or a following verb,
/// keeps the noun.
#[test]
fn that_sounds_is_a_pronoun_and_a_linking_verb() {
    let lex = build();
    let v = validator(&lex);
    for s in ["That sounds hard.", "This looks great.", "That sounds like fun.", "That works."] {
        let demonstrative = s.split(' ').next().unwrap().to_lowercase();
        assert_eq!(tag_in(&lex, s, &demonstrative), WordType::PronounSubj, "{s}");
        assert!(v.is_valid(s), "{s}");
    }
    assert_eq!(tag_in(&lex, "That sounds tiring.", "sounds"), WordType::VerbSg);
    assert_eq!(tag_in(&lex, "Those sounds are loud.", "sounds"), WordType::NounPl);
    assert_eq!(tag_in(&lex, "I know that dogs bark.", "dogs"), WordType::NounPl);
    // "fun" is a mass noun: no plural.
    assert!(v.is_valid("We had fun."));
    assert!(!v.is_valid("They had funs."));
}

/// "I hope you can rest." was REJECTED: "you" after a content verb was always
/// its object, though here it is the subject of a that-less complement clause
/// ("I hope SHE can rest." passed). After a verb of thinking, before a modal,
/// a be-form or a finite verb, it is the subject; elsewhere still the object.
#[test]
fn you_opens_a_complement_clause_after_a_verb_of_thinking() {
    let lex = build();
    let v = validator(&lex);
    for s in ["I hope you can rest after work.", "I think you are right.", "I know you can do it."] {
        assert_eq!(tag_in(&lex, s, "you"), WordType::PronounSubj, "{s}");
        assert!(v.is_valid(s), "{s}");
    }
    for s in ["I know you.", "I know you well.", "I told you."] {
        assert_eq!(tag_in(&lex, s, "you"), WordType::PronounObj, "{s}");
    }
    assert!(!v.is_valid("I hope you can rests."));
    assert!(!v.is_valid("I think you is right."));
}

/// "How long have you been playing the piano?" was REJECTED: no frame took
/// an inverted perfect PROGRESSIVE, nor "how long" (an adjective) before the
/// operator; and "you" after "have" read as its object before "been".
/// Agreement must still hold after "how long".
#[test]
fn perfect_progressive_and_how_long_questions() {
    let lex = build();
    let v = validator(&lex);
    for ok in [
        "How long have you been playing the piano?", "Have you been playing?", "How long have you played?",
        "How long have you been here?", "Has she been playing the piano?", "How long has she been reading?",
    ] {
        assert!(v.is_valid(ok), "{ok}");
    }
    for bad in [
        "Have you been plays the piano?", "How long has you played the piano?", "How long has you been playing?",
        "Have you been play the piano?", "Has they been playing?", "How long have you play?",
        "How big have you been playing?", "Have you playing the piano?", "Have you been played the piano?",
    ] {
        assert!(!v.is_valid(bad), "{bad}");
    }
}
