use lexicon_grammaticae::{Lexicon, Validator, init_patterns, roles::Role};

#[test]
fn roles_use_token_positions_and_preserve_voice() {
    let mut lex = Lexicon::new();
    lex.load_all();
    init_patterns(&mut lex);
    let v = Validator::new(&lex);
    let parse = |s| v.validate(s).clauses(&lex);
    let active = &parse("A mammal held a baseball bat.")[0];
    assert_eq!((active.subject.head, active.subject.role), (1, Role::Agent));
    assert_eq!(active.lemma, "hold");
    let object = active.object.as_ref().unwrap();
    assert_eq!((object.head, object.role), (5, Role::Theme));
    assert_eq!(object.modifiers, [4]);

    let passive = &parse("A baseball bat was held by a mammal.")[0];
    assert!(passive.passive);
    assert_eq!(passive.subject.role, Role::Theme);
    assert_eq!(passive.subject.modifiers, [1]);
    assert_eq!(passive.by_agent.as_ref().unwrap().head, 7);
    assert!(passive.object.is_none());
    assert!(parse("The ball was held.")[0].by_agent.is_none());

    let giving = &parse("The girl gave the boy a book.")[0];
    assert_eq!(
        giving.indirect_object.as_ref().unwrap().role,
        Role::Recipient
    );
    assert_eq!(giving.object.as_ref().unwrap().head, 6);
    let clauses = parse("A bat flew and a mammal held a baseball bat.");
    assert_eq!(clauses.len(), 2);
    assert_eq!(clauses[0].lemma, "fly");
    assert_eq!(clauses[1].object.as_ref().unwrap().modifiers, [8]);

    let possession = &parse("The bat had wings.")[0];
    assert_eq!(possession.subject.role, Role::Possessor);
    assert_eq!(possession.object.as_ref().unwrap().head, 3);
    assert!(parse("").is_empty());
    assert!(parse("A baseball bat.").is_empty());
}
