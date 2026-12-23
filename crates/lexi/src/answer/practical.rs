//! Everyday predictions use typical materials, never a claim about a particular possession.
use super::{Context, knowledge::properties};

const PROCESSES: &[(&str, &str)] = &[
    ("absorb water", "water absorption"),
    ("soak up water", "water absorption"),
    ("retain heat", "heat retention"),
    ("keep you warm", "heat retention"),
    ("break if dropped", "fracture"),
    ("spring back after stretching", "elastic recovery"),
    ("float on water", "flotation"),
    ("let light through", "light transmission"),
    ("be attracted to a magnet", "magnetic attraction"),
    ("resist water", "water resistance"),
    ("conduct electricity", "electrical conduction"),
    ("conduct heat", "heat transfer"),
];

pub(super) fn selection(q: &str) -> Option<&'static str> {
    let action = [
        "which material can ",
        "which object can ",
        "which of these can ",
        "which item can ",
        "which of these is most likely to ",
        "which object is most likely to ",
    ]
    .iter()
    .find_map(|p| q.strip_prefix(p))?;
    PROCESSES
        .iter()
        .find_map(|&(phrase, process)| (action == phrase).then_some(process))
}

pub(super) fn support(noun: &str, process: &str) -> Option<String> {
    if noun.is_empty()
        || noun.len() > 64
        || !noun.bytes().all(|b| b.is_ascii_lowercase() || b == b' ')
    {
        return None;
    }
    let materials = properties("made_of", noun);
    for material in std::iter::once(noun).chain(materials.iter().map(String::as_str)) {
        for property in properties("material_property", material)
            .into_iter()
            .chain(properties("material_behavior", material))
        {
            if properties("property_process", &property)
                .iter()
                .any(|v| v == process)
            {
                let link = if material == noun {
                    String::new()
                } else {
                    let article = if lexicon_grammaticae::utils::starts_with_vowel_sound(noun) {
                        "An"
                    } else {
                        "A"
                    };
                    format!("{article} {noun} can be made of {material}. ")
                };
                let mechanism = match process {
                    "water absorption" => {
                        "Water sticks to the fibers and spreads through the tiny gaps between them."
                    }
                    "heat retention" => {
                        "Air trapped between the fibers slows the loss of body heat."
                    }
                    "fracture" => {
                        "A hard impact can make a crack spread before the material bends."
                    }
                    "elastic recovery" => {
                        "After a small stretch, the material pulls back toward its original shape."
                    }
                    "flotation" => "It is less dense than water, so it can float.",
                    "light transmission" => {
                        "Much of the visible light passes through instead of being absorbed or scattered."
                    }
                    "magnetic attraction" => {
                        "A magnet can line up tiny magnetic regions in the metal and attract it."
                    }
                    "water resistance" => {
                        "A continuous layer can keep liquid water from passing through."
                    }
                    "electrical conduction" => {
                        "Some electrons can move through the metal and carry electric charge."
                    }
                    "heat transfer" => {
                        "Energy moves through the metal from warmer areas to cooler ones."
                    }
                    _ => return None,
                };
                let mut subject = material.to_owned();
                subject.get_mut(..1)?.make_ascii_uppercase();
                return Some(format!("{link}{subject} is {property}. {mechanism}"));
            }
        }
    }
    None
}

pub(super) fn tools(q: &str) -> Option<(Vec<String>, String)> {
    let action = [
        "what can i use to ",
        "what would you use to ",
        "what could you use to ",
        "what can you use to ",
        "what should i use to ",
    ]
    .iter()
    .find_map(|p| q.strip_prefix(p))?;
    let task = match action {
        "dry my hands" | "dry your hands" | "dry off" => "drying",
        "sweep the floor" | "sweep" => "sweeping",
        "cut paper" | "cut a sheet of paper" => "cutting",
        "unlock a door" => "unlocking",
        "paint a picture" => "painting",
        "tell time" | "tell the time" => "timekeeping",
        "keep food cold" => "cooling",
        "stay dry in the rain" => "rain protection",
        "write a note" | "write on paper" => "writing",
        "see in the dark" => "light",
        "keep warm" => "warmth",
        "wash my hands" | "wash your hands" => "wash",
        _ => return None,
    };
    let items = properties("useful_item", task);
    if items.is_empty() {
        return None;
    }
    let proof = format!(
        "Lexicon Enkyklios lists {} as useful for {task}.",
        items.join(" and ")
    );
    Some((items, proof))
}

pub(super) fn respond(ctx: &mut Context, q: &str) -> Option<String> {
    if let Some((items, proof)) = tools(q) {
        let [item] = items.as_slice() else {
            return None;
        };
        ctx.set_topic(item);
        ctx.explanation = Some(proof);
        return Some(format!(
            "You could use {}.",
            super::goals::item_phrase(item)
        ));
    }
    let rest = q
        .strip_prefix("can ")
        .or_else(|| q.strip_prefix("why can "))?;
    let (subject, process) = PROCESSES.iter().find_map(|&(action, process)| {
        Some((rest.strip_suffix(action)?.strip_suffix(' ')?, process))
    })?;
    let noun = match subject {
        "it" => ctx.topic()?,
        s => ["a ", "an ", "the "]
            .iter()
            .find_map(|p| s.strip_prefix(p))
            .unwrap_or(s),
    };
    let proof = support(noun, process)?;
    ctx.set_topic(noun.to_string());
    ctx.explanation = Some(proof.clone());
    Some(if q.starts_with("why ") {
        proof
    } else {
        format!("Yes, under typical conditions. {proof}")
    })
}
