//! Keep imagined situations outside autobiographical memory.
use super::{bare, knowledge::properties};
use lexicon_logos::consequences::{Effect, Surface, impact};

#[derive(Clone, Debug)]
pub(super) struct DropScenario {
    noun: String,
    material: String,
    property: String,
    landing: Surface,
}

impl DropScenario {
    fn parse(text: &str) -> Option<Self> {
        let (object, place) = text
            .split_once(" on ")
            .or_else(|| text.split_once(" onto "))
            .unwrap_or((text, ""));
        let noun = bare(object).strip_prefix("my ").unwrap_or(bare(object));
        if noun.is_empty()
            || noun.len() > 60
            || !noun.chars().all(|c| c.is_alphabetic() || c == ' ')
        {
            return None;
        }
        let material = properties("made_of", noun)
            .into_iter()
            .next()
            .unwrap_or_default();
        let property = properties("material_property", &material)
            .into_iter()
            .next()
            .unwrap_or_default();
        Some(Self {
            noun: noun.into(),
            material,
            property,
            landing: surface(place),
        })
    }
    fn predict(&self) -> (String, String) {
        if self.property.is_empty() {
            return (
                "What is it made of?".into(),
                "The material affects how it reacts to impact.".into(),
            );
        }
        let effect = match impact(&self.property, self.landing) {
            Effect::MayBreak => "might break on impact",
            Effect::Cushioned => "might survive because the soft surface could cushion the impact",
            Effect::MayBounce => "might bounce",
            Effect::Uncertain => "could be damaged, but I can't predict the outcome confidently",
        };
        (
            format!("The {} {effect}.", self.noun),
            format!(
                "I assumed the {} was made of {}. That material is usually {}. The height of the fall also matters.",
                self.noun, self.material, self.property
            ),
        )
    }
}

fn surface(place: &str) -> Surface {
    match properties("surface_type", bare(place))
        .first()
        .map(String::as_str)
    {
        Some("hard") => Surface::Hard,
        Some("soft") => Surface::Soft,
        _ => Surface::Unknown,
    }
}

pub(super) fn respond(active: &mut Option<DropScenario>, q: &str) -> Option<(String, String)> {
    if let Some(material) = super::after(
        q,
        &[
            "what if it was made of ",
            "what if it were made of ",
            "it is made of ",
            "it's made of ",
        ],
    ) {
        let scenario = active.as_mut()?;
        let material = material.trim_end_matches(" instead");
        let Some(property) = properties("material_property", material).into_iter().next() else {
            return Some((
                "I don't know how that material would react.".into(),
                "I don't have a typical property for that material.".into(),
            ));
        };
        scenario.material = material.into();
        scenario.property = property;
        return Some(scenario.predict());
    }
    if matches!(
        q,
        "what would have happened if i hadn't dropped it" | "what if i hadn't dropped it"
    ) {
        let object = active.as_ref()?;
        return Some((
            format!(
                "The {} would have avoided that impact. It could still have been damaged another way.",
                object.noun
            ),
            "Without the drop, there would be no impact from that fall.".into(),
        ));
    }
    if let Some(place) = super::after(
        q,
        &[
            "what if it landed on ",
            "what if i dropped it on ",
            "what if i had dropped it on ",
            "what if it had landed on ",
        ],
    ) {
        let scenario = active.as_mut()?;
        scenario.landing = surface(place.trim_end_matches(" instead"));
        return Some(scenario.predict());
    }
    if let Some(rest) = q.strip_prefix("i dropped ") {
        let scenario = DropScenario::parse(rest)?;
        let (mut reply, reason) = scenario.predict();
        if scenario.property.is_empty() {
            return None;
        }
        if impact(&scenario.property, scenario.landing) == Effect::MayBreak {
            reply = format!(
                "Did the {} break? Watch out for sharp pieces before walking there.",
                scenario.noun
            );
        }
        *active = Some(scenario);
        return Some((reply, reason));
    }
    let rest = super::after(
        q,
        &[
            "what if i drop ",
            "what if i dropped ",
            "what would happen if i dropped ",
            "what happens if i drop ",
            "what if i had dropped ",
            "what would have happened if i had dropped ",
        ],
    )?;
    *active = None;
    let Some(scenario) = DropScenario::parse(rest) else {
        return Some((
            "What is it made of, and what would it land on?".into(),
            "The material and landing surface affect the outcome.".into(),
        ));
    };
    let answer = scenario.predict();
    *active = Some(scenario);
    Some(answer)
}
