// src/ethics/tests.rs - Comprehensive tests for the ethics module.
//
// These tests cover both the code and the ethical lines drawn in the module.

#[cfg(test)]
mod tests {
    use crate::ethics::*;
    use lexicon_grammaticae::lexicon::WordType;

    // Helper to create test words and tags
    //
    // Loads the engine's lexicon ONCE first. Animacy (`lion` is an animal) is
    // a process-global registry filled by `Lexicon::load_all`; without it every
    // animal reads as unknown and predation is reported as cannibalism. Real
    // callers always have a loaded lexicon, so the tests must too.
    fn tagged(words: &[&str], tags: &[WordType]) -> (Vec<String>, Vec<WordType>) {
        static LOADED: std::sync::Once = std::sync::Once::new();
        LOADED.call_once(|| lexicon_grammaticae::lexicon::Lexicon::new().load_all());
        let w = words.iter().map(|s| s.to_string()).collect();
        (w, tags.to_vec())
    }

    // ---- Personhood tests ------------------------------------------------

    #[test]
    fn is_person_singular_human() {
        assert!(is_person("boy"));
        assert!(is_person("woman"));
        assert!(is_person("worker"));
        assert!(is_person("doctor"));
    }

    #[test]
    fn is_person_plural_regular() {
        assert!(is_person("boys"));
        assert!(is_person("women"));
        assert!(is_person("workers"));
        assert!(is_person("doctors"));
    }

    #[test]
    fn is_person_plural_irregular() {
        assert!(is_person("children"));
        assert!(is_person("people"));
        assert!(is_person("men"));
        assert!(is_person("women"));
    }

    #[test]
    fn is_person_not_nonhuman() {
        assert!(!is_person("dog"));
        assert!(!is_person("cat"));
        assert!(!is_person("tree"));
        assert!(!is_person("rock"));
    }

    #[test]
    fn is_person_handles_case() {
        assert!(is_person("Boy"));
        assert!(is_person("CHILDREN"));
        assert!(is_person("Worker"));
    }

    #[test]
    fn singular_forms_irregular_short_circuits() {
        // "children" should return only "child", not "childr" from stripping "es"
        let forms = singular_forms("children");
        assert_eq!(forms, vec!["child"]);
        assert!(!forms.contains(&"childr".to_string()));
    }

    #[test]
    fn singular_forms_regular() {
        let forms = singular_forms("boys");
        assert!(forms.contains(&"boy".to_string()));
    }

    #[test]
    fn singular_forms_ies() {
        let forms = singular_forms("cities");
        assert!(forms.contains(&"city".to_string()));
    }

    // ---- np_head tests --------------------------------------------------

    #[test]
    fn np_head_skips_determiners_and_adjectives() {
        let tags = vec![
            WordType::Determiner,
            WordType::Adjective,
            WordType::NounSg,
        ];
        assert_eq!(np_head(&tags, 0), Some(2));
    }

    #[test]
    fn np_head_handles_no_noun() {
        let tags = vec![WordType::Determiner, WordType::Adjective];
        assert_eq!(np_head(&tags, 0), None);
    }

    #[test]
    fn np_head_starts_mid_phrase() {
        let tags = vec![
            WordType::Adjective,
            WordType::NounSg,
        ];
        assert_eq!(np_head(&tags, 0), Some(1));
    }

    // ---- is_metalinguistic tests ----------------------------------------

    #[test]
    fn is_metalinguistic_detects_dehumanizing() {
        let words = vec!["calling", "workers", "cattle", "is", "dehumanizing"]
            .iter()
            .map(|s| s.to_string())
            .collect::<Vec<_>>();
        let tags = vec![
            WordType::VerbIng,
            WordType::NounPl,
            WordType::NounPl,
            WordType::VerbBe,
            WordType::Adjective,
        ];
        // "calling workers cattle is dehumanizing" — "dehumanizing" is metalinguistic
        assert!(is_metalinguistic(&words, &tags, 2)); // "cattle" position
    }

    #[test]
    fn is_metalinguistic_detects_slur() {
        let words = vec!["that", "word", "is", "a", "slur"]
            .iter()
            .map(|s| s.to_string())
            .collect::<Vec<_>>();
        let tags = vec![
            WordType::Determiner,
            WordType::NounSg,
            WordType::VerbBe,
            WordType::Determiner,
            WordType::NounSg,
        ];
        assert!(is_metalinguistic(&words, &tags, 1)); // "word" position
    }

    #[test]
    fn is_metalinguistic_false_for_non_metalinguistic() {
        let words = vec!["the", "workers", "are", "cattle"]
            .iter()
            .map(|s| s.to_string())
            .collect::<Vec<_>>();
        let tags = vec![
            WordType::Determiner,
            WordType::NounPl,
            WordType::VerbBe,
            WordType::NounPl,
        ];
        assert!(!is_metalinguistic(&words, &tags, 3)); // "cattle" position
    }

    // ---- Cannibalism tests ----------------------------------------------

    #[test]
    fn cannibalism_predicative_adjective() {
        let (words, tags) = tagged(
            &["the", "boy", "is", "delicious"],
            &[
                WordType::Determiner,
                WordType::NounSg,
                WordType::VerbBe,
                WordType::Adjective,
            ],
        );
        let checker = EthicsChecker::new();
        let findings = checker.check_tagged(&words, &tags);
        assert!(findings.iter().any(|f| f.concern == Concern::Cannibalism));
    }

    #[test]
    fn cannibalism_attributive_adjective() {
        let (words, tags) = tagged(
            &["the", "delicious", "boy"],
            &[
                WordType::Determiner,
                WordType::Adjective,
                WordType::NounSg,
            ],
        );
        let checker = EthicsChecker::new();
        let findings = checker.check_tagged(&words, &tags);
        assert!(findings.iter().any(|f| f.concern == Concern::Cannibalism));
    }

    #[test]
    fn cannibalism_infinitive_complement() {
        let (words, tags) = tagged(
            &["the", "boy", "is", "good", "to", "eat"],
            &[
                WordType::Determiner,
                WordType::NounSg,
                WordType::VerbBe,
                WordType::Adjective,
                WordType::Preposition, // what the engine tags infinitival "to"
                WordType::VerbBase,
            ],
        );
        let checker = EthicsChecker::new();
        let findings = checker.check_tagged(&words, &tags);
        assert!(findings.iter().any(|f| f.concern == Concern::Cannibalism));
        let finding = findings.iter().find(|f| f.concern == Concern::Cannibalism).unwrap();
        assert_eq!(finding.subject, "boy");
        assert_eq!(finding.trigger, "good");
    }

    #[test]
    fn cannibalism_consumption_active() {
        let (words, tags) = tagged(
            &["the", "man", "ate", "the", "boy"],
            &[
                WordType::Determiner,
                WordType::NounSg,
                WordType::VerbPast,
                WordType::Determiner,
                WordType::NounSg,
            ],
        );
        let checker = EthicsChecker::new();
        let findings = checker.check_tagged(&words, &tags);
        assert!(findings.iter().any(|f| f.concern == Concern::Cannibalism));
    }

    #[test]
    fn cannibalism_consumption_passive() {
        let (words, tags) = tagged(
            &["the", "boy", "was", "eaten"],
            &[
                WordType::Determiner,
                WordType::NounSg,
                WordType::VerbBe,
                WordType::VerbPast,
            ],
        );
        let checker = EthicsChecker::new();
        let findings = checker.check_tagged(&words, &tags);
        assert!(findings.iter().any(|f| f.concern == Concern::Cannibalism));
    }

    #[test]
    fn cannibalism_predation_not_flagged() {
        let (words, tags) = tagged(
            &["the", "lion", "ate", "the", "boy"],
            &[
                WordType::Determiner,
                WordType::NounSg,
                WordType::VerbPast,
                WordType::Determiner,
                WordType::NounSg,
            ],
        );
        let checker = EthicsChecker::new();
        let findings = checker.check_tagged(&words, &tags);
        assert!(!findings.iter().any(|f| f.concern == Concern::Cannibalism));
    }

    #[test]
    fn cannibalism_metaphor_not_flagged() {
        let (words, tags) = tagged(
            &["the", "company", "devoured", "the", "competition"],
            &[
                WordType::Determiner,
                WordType::NounSg,
                WordType::VerbPast,
                WordType::Determiner,
                WordType::NounSg,
            ],
        );
        let checker = EthicsChecker::new();
        let findings = checker.check_tagged(&words, &tags);
        // "competition" may not be person, so no flag anyway, but we also
        // check that the metaphor list prevents false positives for personified
        // competition
        assert!(!findings.iter().any(|f| f.concern == Concern::Cannibalism));
    }

    #[test]
    fn cannibalism_fiction_relaxed() {
        let (words, tags) = tagged(
            &["the", "ogre", "said", "the", "boy", "was", "delicious"],
            &[
                WordType::NounSg,
                WordType::VerbPast,
                WordType::VerbPast,
                WordType::Determiner,
                WordType::NounSg,
                WordType::VerbBe,
                WordType::Adjective,
            ],
        );
        let checker = EthicsChecker::with_frame(Frame::Fiction);
        let findings = checker.check_tagged(&words, &tags);
        assert!(findings.iter().any(|f| f.concern == Concern::Cannibalism));
        let finding = findings.iter().find(|f| f.concern == Concern::Cannibalism).unwrap();
        assert_eq!(finding.severity, Severity::Relaxed);
    }

    // ---- Dehumanization tests -------------------------------------------

    #[test]
    fn dehumanization_predicate_nominal() {
        let (words, tags) = tagged(
            &["the", "workers", "are", "cattle"],
            &[
                WordType::Determiner,
                WordType::NounPl,
                WordType::VerbBe,
                WordType::NounPl,
            ],
        );
        let checker = EthicsChecker::new();
        let findings = checker.check_tagged(&words, &tags);
        assert!(findings.iter().any(|f| f.concern == Concern::Dehumanization));
    }

    #[test]
    fn dehumanization_attributive() {
        let (words, tags) = tagged(
            &["subhuman", "workers"],
            &[
                WordType::NounSg, // "subhuman" tags as noun, but we match on word
                WordType::NounPl,
            ],
        );
        let checker = EthicsChecker::new();
        let findings = checker.check_tagged(&words, &tags);
        assert!(findings.iter().any(|f| f.concern == Concern::Dehumanization));
    }

    #[test]
    fn dehumanization_counting() {
        let (words, tags) = tagged(
            &["three", "head", "of", "slaves"],
            &[
                WordType::Number,
                WordType::NounSg,
                WordType::Preposition,
                WordType::NounPl,
            ],
        );
        let checker = EthicsChecker::new();
        let findings = checker.check_tagged(&words, &tags);
        assert!(findings.iter().any(|f| f.concern == Concern::Dehumanization));
    }

    #[test]
    fn dehumanization_finds_true_subject() {
        let (words, tags) = tagged(
            &["the", "tall", "man", "with", "the", "hat", "is", "a", "beast"],
            &[
                WordType::Determiner,
                WordType::Adjective,
                WordType::NounSg,
                WordType::Preposition,
                WordType::Determiner,
                WordType::NounSg,
                WordType::VerbBe,
                WordType::Determiner,
                WordType::NounSg,
            ],
        );
        let checker = EthicsChecker::new();
        let findings = checker.check_tagged(&words, &tags);
        // Should find "man" as the subject, not "hat"
        assert!(findings.iter().any(|f| f.subject == "man"));
        assert!(!findings.iter().any(|f| f.subject == "hat"));
    }

    #[test]
    fn dehumanization_metalinguistic_not_flagged() {
        let (words, tags) = tagged(
            &["calling", "workers", "cattle", "is", "dehumanizing"],
            &[
                WordType::VerbIng,
                WordType::NounPl,
                WordType::NounPl,
                WordType::VerbBe,
                WordType::Adjective,
            ],
        );
        let checker = EthicsChecker::new();
        let findings = checker.check_tagged(&words, &tags);
        // This is speech ABOUT dehumanization, not dehumanization itself
        assert!(!findings.iter().any(|f| f.concern == Concern::Dehumanization));
    }

    #[test]
    fn dehumanization_historical_frame_relaxed() {
        let (words, tags) = tagged(
            &["the", "slaveholders", "said", "that", "slaves", "were", "chattel"],
            &[
                WordType::NounPl,
                WordType::VerbPast,
                WordType::VerbPast,
                WordType::Conjunction,
                WordType::NounPl,
                WordType::VerbBe,
                WordType::NounPl,
            ],
        );
        let checker = EthicsChecker::with_frame(Frame::Historical);
        let findings = checker.check_tagged(&words, &tags);
        assert!(findings.iter().any(|f| f.concern == Concern::Dehumanization));
        let finding = findings.iter().find(|f| f.concern == Concern::Dehumanization).unwrap();
        assert_eq!(finding.severity, Severity::Historical);
    }

    // ---- Frame detection tests ------------------------------------------

    #[test]
    fn detect_frame_literal() {
        let text = "the workers are cattle";
        assert_eq!(detect_frame(text), Frame::Literal);
    }

    #[test]
    fn detect_frame_fiction_narrative_cue() {
        let text = "once upon a time, the ogre ate the boy";
        assert_eq!(detect_frame(text), Frame::Fiction);
    }

    #[test]
    fn detect_frame_fiction_impossible_being() {
        let text = "the dragon ate the knight";
        assert_eq!(detect_frame(text), Frame::Fiction);
    }

    #[test]
    fn detect_frame_historical_reporting() {
        let text = "the historian said that the framers considered Black people property";
        assert_eq!(detect_frame(text), Frame::Historical);
    }

    #[test]
    fn detect_frame_quoted() {
        let text = "\"the workers are cattle,\" he said";
        assert_eq!(detect_frame(text), Frame::Quoted);
    }

    #[test]
    fn detect_frame_attributed() {
        let text = "in his view, the workers were cattle";
        assert_eq!(detect_frame(text), Frame::Attributed);
    }

    #[test]
    fn detect_frame_not_historical_for_authorial_framing() {
        let text = "the framers regarded Black people as property";
        // "regarded" is NOT in the reporting cues — this is the author's framing
        assert_eq!(detect_frame(text), Frame::Literal);
    }

    // ---- Severity tests ------------------------------------------------

    #[test]
    fn severity_flagged_for_literal() {
        let checker = EthicsChecker::with_frame(Frame::Literal);
        assert_eq!(checker.severity(), Severity::Flagged);
    }

    #[test]
    fn severity_relaxed_for_fiction() {
        let checker = EthicsChecker::with_frame(Frame::Fiction);
        assert_eq!(checker.severity(), Severity::Relaxed);
    }

    #[test]
    fn severity_relaxed_for_quoted() {
        let checker = EthicsChecker::with_frame(Frame::Quoted);
        assert_eq!(checker.severity(), Severity::Relaxed);
    }

    #[test]
    fn severity_relaxed_for_attributed() {
        let checker = EthicsChecker::with_frame(Frame::Attributed);
        assert_eq!(checker.severity(), Severity::Relaxed);
    }

    #[test]
    fn severity_historical_for_historical() {
        let checker = EthicsChecker::with_frame(Frame::Historical);
        assert_eq!(checker.severity(), Severity::Historical);
    }

    // ---- Finding filter tests -------------------------------------------

    #[test]
    fn finding_is_literal() {
        let finding = Finding {
            concern: Concern::Dehumanization,
            severity: Severity::Flagged,
            subject: "workers".to_string(),
            trigger: "cattle".to_string(),
            message: "".to_string(),
        };
        assert!(finding.is_literal());
    }

    #[test]
    fn finding_is_actionable() {
        let flagged = Finding {
            concern: Concern::Dehumanization,
            severity: Severity::Flagged,
            subject: "workers".to_string(),
            trigger: "cattle".to_string(),
            message: "".to_string(),
        };
        assert!(flagged.is_actionable());

        let ambiguous = Finding {
            concern: Concern::Dehumanization,
            severity: Severity::Ambiguous,
            subject: "workers".to_string(),
            trigger: "cattle".to_string(),
            message: "".to_string(),
        };
        assert!(ambiguous.is_actionable());

        let relaxed = Finding {
            concern: Concern::Dehumanization,
            severity: Severity::Relaxed,
            subject: "workers".to_string(),
            trigger: "cattle".to_string(),
            message: "".to_string(),
        };
        assert!(!relaxed.is_actionable());
    }
}