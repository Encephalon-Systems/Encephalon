// Tests for src/planning/ — goal-directed planning.
//
// The properties that matter are the ones a caller cannot check for itself: a
// returned plan must actually REACH the goal, must be the shortest such plan,
// and an unreachable goal must come back as an error rather than a best-effort
// route. The last one is why several tests assert on failure rather than
// success.

use lexicon_grammaticae::planning::{state, Action, PlanError, Planner};

/// A tiny domain: to make tea you need water and a heated kettle.
fn tea_domain() -> Planner {
    Planner::new(vec![
        Action::new("fill the kettle")
            .requiring(&["have kettle"])
            .establishing(&["kettle full"]),
        Action::new("boil the kettle")
            .requiring(&["kettle full"])
            .establishing(&["water hot"]),
        Action::new("steep the tea")
            .requiring(&["water hot", "have teabag"])
            .establishing(&["tea made"]),
    ])
}

#[test]
fn a_plan_reaches_the_goal_and_every_step_is_applicable_in_turn() {
    let p = tea_domain();
    let start = state(["have kettle", "have teabag"]);
    let plan = p.plan(&start, &["tea made"]).expect("tea should be reachable");

    assert_eq!(plan.names(), vec!["fill the kettle", "boil the kettle", "steep the tea"]);

    // Re-run the plan: each step must apply when reached, and the goal must
    // actually hold at the end. A plan that does not survive this is not a plan.
    let mut s = start.clone();
    for step in &plan.steps {
        assert!(step.applicable(&s), "step {:?} not applicable in {s:?}", step.name);
        s = step.apply(&s);
    }
    assert!(s.contains("tea made"), "plan did not reach the goal: {s:?}");
}

#[test]
fn an_already_satisfied_goal_is_an_empty_plan_not_a_failure() {
    let p = tea_domain();
    let plan = p
        .plan(&state(["tea made"]), &["tea made"])
        .expect("an already-true goal is a success");
    assert!(plan.is_empty());
    assert!(plan.explain().contains("already"));
}

#[test]
fn an_unreachable_goal_returns_an_error_not_a_partial_plan() {
    let p = tea_domain();
    // No teabag, and no action establishes one.
    let err = p
        .plan(&state(["have kettle"]), &["tea made"])
        .expect_err("must not invent a plan");
    match err {
        PlanError::Unreachable { goal } => assert_eq!(goal, vec!["tea made".to_string()]),
        other => panic!("expected Unreachable, got {other:?}"),
    }

    // A goal atom no action mentions at all.
    assert!(p.plan(&state(["have kettle", "have teabag"]), &["fly to mars"]).is_err());
}

#[test]
fn breadth_first_search_returns_the_shortest_plan() {
    // Two routes to the goal: one step, or three. BFS must take the short one.
    let p = Planner::new(vec![
        Action::new("shortcut").requiring(&["start"]).establishing(&["done"]),
        Action::new("long a").requiring(&["start"]).establishing(&["a"]),
        Action::new("long b").requiring(&["a"]).establishing(&["b"]),
        Action::new("long c").requiring(&["b"]).establishing(&["done"]),
    ]);
    let plan = p.plan(&state(["start"]), &["done"]).expect("reachable");
    assert_eq!(plan.len(), 1, "should take the shortcut: {:?}", plan.names());
    assert_eq!(plan.names(), vec!["shortcut"]);
}

#[test]
fn cyclic_actions_terminate_instead_of_spinning() {
    // "open" and "close" undo each other; the goal is unreachable. Without the
    // visited-state check this search would never end.
    let p = Planner::new(vec![
        Action::new("open").requiring(&["closed"]).establishing(&["open"]).removing(&["closed"]),
        Action::new("close").requiring(&["open"]).establishing(&["closed"]).removing(&["open"]),
    ]);
    assert!(p.plan(&state(["closed"]), &["flying"]).is_err(), "must terminate");
}

#[test]
fn actions_can_remove_atoms_so_a_domain_can_express_change() {
    let p = Planner::new(vec![
        Action::new("leave")
            .requiring(&["inside"])
            .establishing(&["outside"])
            .removing(&["inside"]),
    ]);
    let plan = p.plan(&state(["inside"]), &["outside"]).expect("reachable");
    assert_eq!(plan.len(), 1);
    let after = plan.steps[0].apply(&state(["inside"]));
    assert!(after.contains("outside"));
    assert!(!after.contains("inside"), "removals must actually take effect");
}

#[test]
fn multi_atom_goals_and_outstanding_reporting() {
    let p = tea_domain();
    let start = state(["have kettle", "have teabag"]);

    // Every goal atom must hold, not just one.
    let plan = p.plan(&start, &["tea made", "water hot"]).expect("reachable");
    let mut s = start.clone();
    for step in &plan.steps {
        s = step.apply(&s);
    }
    assert!(s.contains("tea made") && s.contains("water hot"));

    // Progress reporting without planning a route.
    let missing = p.outstanding(&start, &["have kettle", "tea made"]);
    assert_eq!(missing, vec!["tea made".to_string()]);
    assert!(p.outstanding(&start, &["have kettle"]).is_empty());
}

#[test]
fn tight_limits_report_exhaustion_rather_than_unreachability() {
    // The distinction matters: Unreachable means the action set is missing
    // something, SearchExhausted means the bounds are too tight.
    let p = tea_domain().with_limits(1, 20_000);
    let err = p
        .plan(&state(["have kettle", "have teabag"]), &["tea made"])
        .expect_err("3 steps needed, 1 allowed");
    match err {
        PlanError::SearchExhausted { max_depth, .. } => assert_eq!(max_depth, 1),
        other => panic!("expected SearchExhausted, got {other:?}"),
    }
}
