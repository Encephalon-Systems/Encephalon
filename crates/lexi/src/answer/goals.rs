//! Goal-directed conversation. The same need and location facts support
//! tentative predictions about characters and interactive first-person plans.
use super::{
    knowledge::properties,
    realize::{Mode, clause},
};
use lexicon_logos::planning::{Action, Planner, state};

fn need(word: &str) -> Option<&'static str> {
    Some(match word {
        "hungry" => "food",
        "thirsty" => "drink",
        "tired" | "sleepy" => "rest",
        "bored" => "play",
        "cold" => "warmth",
        "dirty" => "wash",
        "read" => "reading",
        "write" => "writing",
        "see in the dark" => "light",
        _ => return None,
    })
}
fn lookup(relation: &str, goal: &str) -> Option<String> {
    properties(relation, goal).into_iter().next()
}
fn item_phrase(item: &str) -> String {
    if matches!(item, "water" | "milk" | "bread" | "soap" | "pajamas") {
        item.into()
    } else if item.starts_with(['a', 'e', 'i', 'o', 'u']) {
        format!("an {item}")
    } else {
        format!("a {item}")
    }
}

#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub(super) struct Dialogue {
    goal: String,
    place: String,
    item: String,
    here: bool,
    equipped: bool,
    asked_item: bool,
}
impl Dialogue {
    pub fn start(q: &str) -> Option<Self> {
        let request = ["help me ", "i need to ", "i want to ", "i'm ", "i am "]
            .iter()
            .find_map(|p| q.strip_prefix(p))?;
        let goal = need(request)?;
        Some(Self {
            goal: goal.into(),
            place: lookup("usual_place", goal)?,
            item: lookup("useful_item", goal)?,
            here: false,
            equipped: false,
            asked_item: false,
        })
    }
    pub fn question(&self) -> String {
        if self.asked_item {
            return format!("Are you in the {} now?", self.place);
        }
        format!("Do you already have {}?", item_phrase(&self.item))
    }
    pub fn respond(&mut self, q: &str) -> Option<(String, bool)> {
        if matches!(q, "stop" | "cancel" | "never mind" | "nevermind") {
            return Some(("Okay, I've dropped that plan.".into(), true));
        }
        let answer = match q.split_once(',') {
            Some((answer, detail)) if !detail.contains('?') => answer.trim(),
            _ => q,
        };
        let item = item_phrase(&self.item);
        let place = format!("in the {}", self.place);
        let location = ["i'm ", "i am "].iter().find_map(|p| q.strip_prefix(p));
        let outside = matches!(
            location,
            Some("outside" | "still outside" | "away from home" | "not home" | "not at home")
        );
        let found = [
            "i have ",
            "i found ",
            "i already have ",
            "actually, i have ",
        ]
        .iter()
        .any(|p| q.strip_prefix(p) == Some(&item));
        let yes = match answer {
            _ if found => {
                self.equipped = true;
                true
            }
            _ if self.asked_item && outside && self.goal == "drink" => false,
            _ if self.asked_item && location == Some(&place) => true,
            _ if !self.asked_item && q == format!("i don't have {item}") => false,
            "yes" | "yes please" | "yes i do" | "yes i am" | "i do" | "i am" => true,
            "no" | "nope" | "no i don't" | "no i'm not" => false,
            _ => return None,
        };
        if !yes
            && self.goal == "drink"
            && (outside
                || [
                    "i'm outside",
                    "i'm still outside",
                    "i'm away from home",
                    "i'm not home",
                    "i'm not at home",
                ]
                .iter()
                .any(|detail| q.ends_with(detail)))
        {
            return Some((
                "You could look for a drinking fountain or get water at a nearby shop.".into(),
                true,
            ));
        }
        if !self.asked_item {
            self.asked_item = true;
            self.equipped = yes;
            if !yes {
                return Some((self.question(), false));
            }
        } else {
            self.here = yes;
        }
        let finish = match self.goal.as_str() {
            "food" => "eat the sandwich",
            "drink" => "drink the water",
            "rest" => "get ready for bed",
            "play" => "play with the football",
            "warmth" => "wrap up in the blanket",
            "wash" => "wash with the soap",
            "reading" => "start reading",
            "writing" => "start writing",
            "light" => "turn on the flashlight",
            _ => return None,
        };
        let planner = Planner::new(vec![
            Action::new(&format!("go to the {}", self.place)).establishing(&["here"]),
            Action::new(&format!("get {}", item_phrase(&self.item)))
                .requiring(&["here"])
                .establishing(&["equipped"]),
            Action::new(finish)
                .requiring(&["equipped"])
                .establishing(&["done"]),
        ]);
        let mut initial = state(Vec::<String>::new());
        if self.here {
            initial.insert("here".into());
        }
        if self.equipped {
            initial.insert("equipped".into());
        }
        let plan = planner.plan(&initial, &["done"]).ok()?;
        Some((format!("You could {}.", plan.names().join(", then ")), true))
    }
}

#[derive(Clone, Debug, Default)]
pub(super) struct Motives {
    people: std::collections::BTreeMap<String, (String, String, Vec<String>)>,
}
impl Motives {
    pub fn parse(raw: &str) -> Option<Self> {
        let mut story = Self::default();
        for sentence in raw.split_terminator('.').map(str::trim) {
            let (name, action) = sentence.split_once(' ')?;
            if !name.starts_with(char::is_uppercase) || !name.chars().all(char::is_alphabetic) {
                return None;
            }
            let key = name.to_lowercase();
            if let Some(mood) = action.strip_prefix("is ") {
                need(mood)?;
                story
                    .people
                    .insert(key, (name.into(), mood.into(), Vec::new()));
            } else {
                let (_, _, acts) = story.people.get_mut(&key)?;
                let action = action.trim_end_matches(" there");
                let (verb, object) = [
                    "went back to ",
                    "went to ",
                    "journeyed to ",
                    "travelled to ",
                    "traveled to ",
                    "moved to ",
                ]
                .iter()
                .find_map(|p| action.strip_prefix(p).map(|s| ("go to", s)))
                .or_else(|| {
                    ["got ", "picked up ", "grabbed ", "took "]
                        .iter()
                        .find_map(|p| action.strip_prefix(p).map(|s| ("get", s)))
                })?;
                acts.push(format!("{verb} {object}"));
            }
        }
        (!story.people.is_empty()).then_some(story)
    }
    pub fn answer(&self, q: &str) -> Option<(String, String)> {
        let (who, action) = if let Some(w) = q
            .strip_prefix("where will ")
            .and_then(|s| s.strip_suffix(" go"))
        {
            (w, None)
        } else {
            let (w, a) = q.strip_prefix("why did ")?.split_once(' ')?;
            (w, Some(a))
        };
        let (name, mood, actions) = self.people.get(who)?;
        let goal = need(mood)?;
        let place = lookup("usual_place", goal)?;
        let evidence =
            format!("{name} is {mood}. The {place} is a plausible place to meet that need.");
        if let Some(act) = action {
            let related = act == format!("go to the {place}")
                || act.strip_prefix("get the ").is_some_and(|item| {
                    let uses = properties("everyday_use", item);
                    let expected = match goal {
                        "food" => "nutrition",
                        "drink" => "hydration",
                        "rest" => "sleeping",
                        "play" => "recreation",
                        _ => goal,
                    };
                    uses.iter().any(|u| u == expected)
                });
            if !related || !actions.iter().any(|a| a == act) {
                return Some((
                    "The passage doesn't say.".into(),
                    "I couldn't connect that action to a stated need.".into(),
                ));
            }
            Some((format!("Probably because {name} was {mood}."), evidence))
        } else {
            Some((
                clause(name, "go", &format!("to the {place}"), Mode::Prediction),
                evidence,
            ))
        }
    }
}
