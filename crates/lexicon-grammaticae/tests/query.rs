// The query language over the engine's three surfaces.
//
// These assert BEHAVIOUR, not just that parsing succeeds: a query language
// whose tests only check the parser will happily ship an evaluator that
// returns nothing. Each case names a fact about the engine that must hold.

use lexicon_grammaticae::{init_patterns, query, Domain, Lexicon, Query};

fn engine() -> Lexicon {
    let mut lex = Lexicon::new();
    lex.load_all();
    init_patterns(&mut lex);
    lex
}

fn items(lex: &Lexicon, q: &str, sentences: &[String]) -> Vec<String> {
    query(lex, q, sentences)
        .unwrap_or_else(|e| panic!("{q:?} failed to parse: {e}"))
        .rows
        .into_iter()
        .map(|r| r.item)
        .collect()
}

#[test]
fn words_can_be_queried_through_the_taxonomy() {
    let lex = engine();
    let no_prose: &[String] = &[];

    // kind_of is transitive: a dog is a canine is a mammal.
    let mammals = items(&lex, "words where kind_of mammal", no_prose);
    for expected in ["dog", "cat", "whale", "wolf"] {
        assert!(mammals.contains(&expected.to_string()), "mammals should include {expected}");
    }
    assert!(!mammals.contains(&"salmon".to_string()), "a salmon is not a mammal");

    // The intermediate orders added for similarity are queryable too.
    let canines = items(&lex, "words where kind_of canine", no_prose);
    assert!(canines.contains(&"wolf".to_string()));
    assert!(!canines.contains(&"whale".to_string()), "a whale is not a canine");

    // Conjunction narrows.
    let warm = items(&lex, "words where kind_of mammal and property warm-blooded", no_prose);
    assert!(!warm.is_empty(), "mammals have a stated warm-blooded property");
    assert!(warm.len() <= mammals.len());

    // `not` excludes.
    let non_canine =
        items(&lex, "words where kind_of mammal and not kind_of canine", no_prose);
    assert!(non_canine.contains(&"whale".to_string()));
    assert!(!non_canine.contains(&"wolf".to_string()));
}

#[test]
fn similarity_queries_carry_their_derivation() {
    let lex = engine();
    let answer = query(&lex, "words where similar_to puppy > 0.7", &[]).unwrap();
    assert!(!answer.is_empty());
    let dog = answer
        .rows
        .iter()
        .find(|r| r.item == "dog")
        .expect("a dog is close to a puppy");
    // A bare score is not a derivation — the shared ancestor comes with it.
    let detail = dog.detail.as_deref().unwrap_or("");
    assert!(detail.contains("via"), "expected the justifying ancestor, got {detail:?}");

    // The threshold actually binds.
    let loose = query(&lex, "words where similar_to puppy > 0.1", &[]).unwrap().total;
    let tight = query(&lex, "words where similar_to puppy > 0.9", &[]).unwrap().total;
    assert!(tight < loose, "a higher threshold must match fewer words");
}

#[test]
fn patterns_can_be_queried_by_shape() {
    let lex = engine();
    let answer = query(&lex, "patterns where purpose Question and slot VerbBe", &[]).unwrap();
    assert!(answer.total > 0, "the catalogue has be-questions");
    // `len` binds, and the two together narrow further.
    let short = query(&lex, "patterns where purpose Question and slot VerbBe and len < 4", &[])
        .unwrap()
        .total;
    assert!(short < answer.total, "a length bound must narrow the result");
}

#[test]
fn sentences_are_queried_over_caller_supplied_prose() {
    let lex = engine();
    let prose: Vec<String> = [
        "The dog barked.",
        "Because the cat slept, the dog barked.",
        "The dog eat the bone.",
    ]
    .iter()
    .map(|s| s.to_string())
    .collect();

    assert_eq!(items(&lex, "sentences where valid", &prose).len(), 2);
    assert_eq!(items(&lex, "sentences where not valid", &prose), vec!["The dog eat the bone."]);

    // `contains` matches TOKENS: "Because" is capitalised and comma-adjacent in
    // the source, and must still be found.
    assert_eq!(
        items(&lex, "sentences where contains because", &prose),
        vec!["Because the cat slept, the dog barked."]
    );
}

#[test]
fn limit_truncates_but_reports_the_true_total() {
    let lex = engine();
    let full = query(&lex, "words where kind_of mammal", &[]).unwrap();
    let capped = query(&lex, "words where kind_of mammal limit 3", &[]).unwrap();
    assert_eq!(capped.rows.len(), 3);
    assert_eq!(capped.total, full.total, "limit must not change the reported total");
    assert!(capped.truncated());
    assert!(!full.truncated());
}

/// A predicate from the wrong domain is REFUSED. Silently returning nothing
/// would leave the caller unable to tell a typo from an empty result — the
/// single worst failure mode a query language can have.
#[test]
fn cross_domain_predicates_are_rejected_not_ignored() {
    for bad in [
        "sentences where tag NounSg",
        "words where valid",
        "patterns where contains dog",
    ] {
        let e = Query::parse(bad).unwrap_err();
        assert!(
            e.message.contains("is not a condition on"),
            "{bad:?} should be refused by domain, got {}",
            e.message
        );
    }
    // ...and the domain itself must be known.
    assert!(Query::parse("verbs where tag NounSg").is_err());
    assert_eq!(Query::parse("words").unwrap().domain, Domain::Words);
}
