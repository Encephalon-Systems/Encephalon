// src/planning/ - Goal-directed planning.
//
// Memory records what is true, the concept graph records how things relate, and
// reasoning derives what follows. None of them can answer "what should I DO to
// get from here to there?" — that is this module.
//
// A deliberately classical design: a world state is a set of atoms, an action
// declares the atoms it REQUIRES and the atoms it ESTABLISHES, and planning is
// a search from the initial state to one satisfying the goal. Small, total, and
// explainable, in keeping with the rest of the engine — no ML on the main path.
//
// FORWARD SEARCH, BREADTH-FIRST. Breadth-first means the first plan found is a
// SHORTEST plan, which matters because a plan is something a user reads: an
// eight-step route to a two-step goal is a bug even when every step is valid.
// Depth-first would return whatever it stumbled into.
//
// UNREACHABLE MEANS NONE. If no sequence of the available actions establishes
// the goal, the planner returns None rather than a partial or best-effort plan.
// A plan that does not actually reach the goal is worse than no plan, because a
// caller cannot tell the difference without re-checking every step — the same
// reason src/reasoning reports Unknown instead of guessing.
//
// The search is bounded on both depth and visited states, so a domain with
// cyclic actions ("open" / "close") terminates instead of spinning.

pub mod knowledge;

use std::collections::{BTreeSet, HashSet, VecDeque};

/// A world state: the set of atoms currently true.
///
/// BTreeSet rather than HashSet so a state has one canonical serialization,
/// which is what makes the visited-set check sound — two states with the same
/// atoms in different insertion orders must compare equal.
pub type State = BTreeSet<String>;

/// Build a state from string atoms.
pub fn state<I, S>(atoms: I) -> State
where
    I: IntoIterator<Item = S>,
    S: AsRef<str>,
{
    atoms.into_iter().map(|a| a.as_ref().trim().to_lowercase()).collect()
}

/// Something the agent can do: it applies when its preconditions hold, and
/// establishes its effects.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Action {
    pub name: String,
    pub requires: Vec<String>,
    pub establishes: Vec<String>,
    /// Removed from the state when the action runs. Lets a domain express
    /// change rather than only accumulation ("leave the room" un-establishes
    /// being in it).
    pub removes: Vec<String>,
}

impl Action {
    pub fn new(name: &str) -> Self {
        Self {
            name: name.trim().to_string(),
            requires: Vec::new(),
            establishes: Vec::new(),
            removes: Vec::new(),
        }
    }

    pub fn requiring(mut self, atoms: &[&str]) -> Self {
        self.requires = atoms.iter().map(|a| a.trim().to_lowercase()).collect();
        self
    }

    pub fn establishing(mut self, atoms: &[&str]) -> Self {
        self.establishes = atoms.iter().map(|a| a.trim().to_lowercase()).collect();
        self
    }

    pub fn removing(mut self, atoms: &[&str]) -> Self {
        self.removes = atoms.iter().map(|a| a.trim().to_lowercase()).collect();
        self
    }

    /// Does this action apply in `s`?
    pub fn applicable(&self, s: &State) -> bool {
        self.requires.iter().all(|r| s.contains(r))
    }

    /// The state after running it. Effects are added after removals, so an
    /// action that both removes and establishes the same atom ends with it
    /// present — the effect is what the action is FOR.
    pub fn apply(&self, s: &State) -> State {
        let mut next = s.clone();
        for r in &self.removes {
            next.remove(r);
        }
        for e in &self.establishes {
            next.insert(e.clone());
        }
        next
    }
}

/// An ordered route from the initial state to the goal.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Plan {
    pub steps: Vec<Action>,
}

impl Plan {
    pub fn len(&self) -> usize {
        self.steps.len()
    }

    /// True when the goal already held and nothing needs doing. This is a
    /// SUCCESS, distinct from having no plan at all.
    pub fn is_empty(&self) -> bool {
        self.steps.is_empty()
    }

    pub fn names(&self) -> Vec<&str> {
        self.steps.iter().map(|a| a.name.as_str()).collect()
    }

    /// The plan as numbered prose, for saying out loud.
    pub fn explain(&self) -> String {
        if self.steps.is_empty() {
            return "Nothing to do — that is already true.".to_string();
        }
        let body: Vec<String> = self
            .steps
            .iter()
            .enumerate()
            .map(|(i, a)| format!("{}. {}", i + 1, a.name))
            .collect();
        body.join("  ")
    }
}

/// Why planning failed, when it did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PlanError {
    /// No sequence of the available actions reaches the goal.
    Unreachable { goal: Vec<String> },
    /// The goal is reachable in principle but not within the search bounds.
    SearchExhausted { goal: Vec<String>, max_depth: usize },
}

impl PlanError {
    pub fn explain(&self) -> String {
        match self {
            PlanError::Unreachable { goal } => format!(
                "I can't see any way to bring about {} with what I can do.",
                goal.join(" and ")
            ),
            PlanError::SearchExhausted { goal, max_depth } => format!(
                "I couldn't find a route to {} within {max_depth} steps.",
                goal.join(" and ")
            ),
        }
    }
}

/// Searches for plans over a fixed set of actions.
pub struct Planner {
    actions: Vec<Action>,
    max_depth: usize,
    max_states: usize,
}

impl Planner {
    pub fn new(actions: Vec<Action>) -> Self {
        Self { actions, max_depth: 12, max_states: 20_000 }
    }

    pub fn with_limits(mut self, max_depth: usize, max_states: usize) -> Self {
        self.max_depth = max_depth;
        self.max_states = max_states;
        self
    }

    pub fn actions(&self) -> &[Action] {
        &self.actions
    }

    /// Plan from `initial` to a state containing every atom in `goal`.
    ///
    /// Returns the SHORTEST plan, or an error explaining which way it failed —
    /// genuinely unreachable, or merely beyond the bounds. Those need
    /// distinguishing: the first means the action set is missing something, the
    /// second means the limits are too tight.
    pub fn plan(&self, initial: &State, goal: &[&str]) -> Result<Plan, PlanError> {
        let goal: Vec<String> = goal.iter().map(|g| g.trim().to_lowercase()).collect();
        let satisfied = |s: &State| goal.iter().all(|g| s.contains(g));

        if satisfied(initial) {
            return Ok(Plan { steps: Vec::new() });
        }

        // BFS over states, carrying the plan that reached each one. Storing the
        // path per node keeps this simple and is affordable at these bounds.
        let mut seen: HashSet<State> = HashSet::from([initial.clone()]);
        let mut queue: VecDeque<(State, Vec<Action>)> = VecDeque::from([(initial.clone(), vec![])]);
        let mut exhausted = false;

        while let Some((current, path)) = queue.pop_front() {
            if path.len() >= self.max_depth {
                exhausted = true;
                continue;
            }
            for action in &self.actions {
                if !action.applicable(&current) {
                    continue;
                }
                let next = action.apply(&current);
                // A no-op transition would only pad the plan.
                if next == current || !seen.insert(next.clone()) {
                    continue;
                }
                let mut next_path = path.clone();
                next_path.push(action.clone());
                if satisfied(&next) {
                    return Ok(Plan { steps: next_path });
                }
                if seen.len() >= self.max_states {
                    exhausted = true;
                    break;
                }
                queue.push_back((next, next_path));
            }
        }

        Err(if exhausted {
            PlanError::SearchExhausted { goal, max_depth: self.max_depth }
        } else {
            PlanError::Unreachable { goal }
        })
    }

    /// Which goal atoms are already true, and which still need establishing.
    /// Useful for reporting progress without planning a route.
    pub fn outstanding(&self, current: &State, goal: &[&str]) -> Vec<String> {
        goal.iter()
            .map(|g| g.trim().to_lowercase())
            .filter(|g| !current.contains(g))
            .collect()
    }
}
