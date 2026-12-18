//! One practical question in the current dialogue, outside saved events.
use super::knowledge::properties;
use lexicon_cosmos::{ExposureRisk, exposure_risk};

#[derive(Clone, Debug)]
pub(super) struct Scenario {
    item: String,
    hazard: &'static str,
    prolonged: bool,
    minutes: Option<i64>,
    pending: bool,
    protected: Option<bool>,
}

impl Scenario {
    fn parse(s: &str) -> Option<Self> {
        let text = s.strip_prefix("i left ")?;
        let text = text
            .strip_prefix("my ")
            .or_else(|| text.strip_prefix("the "))
            .unwrap_or(text);
        let (text, minutes) = match text.rsplit_once(" from ") {
            Some((body, range)) => (
                body,
                Some(lexicon_chronos::TimeRange::parse(range)?.minutes()),
            ),
            None => (text, None),
        };
        let (text, prolonged) = [
            " for an hour",
            " for two hours",
            " all afternoon",
            " all day",
        ]
        .iter()
        .find_map(|suffix| text.strip_suffix(suffix).map(|s| (s, true)))
        .unwrap_or((text, false));
        if prolonged && minutes.is_some() {
            return None;
        }
        let (item, hazard) = if let Some(item) = text.strip_suffix(" in the sun") {
            (item, "heat")
        } else {
            (text.strip_suffix(" in the rain")?, "rain")
        };
        let item = item.strip_suffix(" outside").unwrap_or(item);
        if !properties("vulnerable_to", item)
            .iter()
            .any(|v| v == hazard)
        {
            return None;
        }
        Some(Self {
            item: item.into(),
            hazard,
            prolonged: prolonged || minutes.is_some_and(|n| n >= 60),
            minutes,
            pending: true,
            protected: None,
        })
    }

    pub fn prompt(&self) -> Option<&'static str> {
        self.pending.then_some(if self.hazard == "heat" {
            "Was it in a cooler or an insulated bag?"
        } else {
            "Was it in a waterproof bag?"
        })
    }

    fn answer(&self) -> (String, String) {
        let (cause, result) = if self.hazard == "heat" {
            ("Heat", "melted")
        } else {
            ("Rain", "gotten wet")
        };
        let mut reply = match exposure_risk(self.protected, self.prolonged) {
            ExposureRisk::Reduced => format!(
                "That may have protected the {}. I'd check its condition.",
                self.item
            ),
            ExposureRisk::Likely => format!("The {} has probably {result}.", self.item),
            ExposureRisk::Possible => format!("The {} may have {result}.", self.item),
        };
        if let Some(prompt) = self.prompt() {
            reply.push(' ');
            reply.push_str(prompt);
        }
        if let Some(minutes) = self.minutes {
            reply = format!("That was {minutes} minutes. {reply}");
        }
        let evidence = match self.protected {
            Some(true) => "You mentioned protection, which can reduce exposure.",
            Some(false) if self.prolonged => {
                "You described prolonged exposure without that protection."
            }
            Some(false) => "You said it lacked that protection.",
            None => "I don't know whether it was protected.",
        };
        let timing = self
            .minutes
            .map(|n| format!(" The interval was {n} minutes."))
            .unwrap_or_default();
        (
            reply,
            format!(
                "{cause} can affect the {}.{timing} {evidence} I can't verify its condition.",
                self.item
            ),
        )
    }
}

pub(super) fn respond(
    state: &mut Option<Scenario>,
    s: &str,
    question: bool,
) -> Option<(String, String)> {
    if !question {
        if let Some(new) = Scenario::parse(s) {
            *state = Some(new);
            return Some(state.as_ref()?.answer());
        }
    }
    let scene = state.as_mut()?;
    let s = s.replace('’', "'");
    if matches!(s.as_str(), "why" | "how do you know" | "why do you ask") {
        let why = scene.answer().1;
        return Some((why.clone(), why));
    }
    if matches!(
        lexicon_dialogos::classify(&s),
        lexicon_dialogos::Move::RepeatPrompt
    ) {
        return None;
    }
    if !question {
        if let Some(answer) = lexicon_dialogos::confirmation(&s, scene.pending) {
            scene.pending = false;
            scene.protected = answer;
            return Some(scene.answer());
        }
        if let Some(container) = s
            .strip_prefix("it was in a ")
            .or_else(|| s.strip_prefix("it was in an "))
        {
            scene.protected = properties("protection_from", container)
                .iter()
                .any(|v| v == scene.hazard)
                .then_some(true);
            scene.pending = false;
            return Some(scene.answer());
        }
    }
    *state = None;
    None
}
