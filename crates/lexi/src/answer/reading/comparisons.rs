//! Each property has its own strict ordering. Edges run from greater to
//! lesser, even when the original sentence used the inverse adjective.
use lexicon_logos::rankings::{Ranking, Rankings};

pub(super) const FORMS: &[[&str; 4]] = &[
    ["taller", "shorter", "tallest", "shortest"],
    ["older", "younger", "oldest", "youngest"],
    ["faster", "slower", "fastest", "slowest"],
    ["heavier", "lighter", "heaviest", "lightest"],
    ["bigger", "smaller", "biggest", "smallest"],
    ["stronger", "weaker", "strongest", "weakest"],
    ["higher", "lower", "highest", "lowest"],
    ["hotter", "colder", "hottest", "coldest"],
    ["louder", "quieter", "loudest", "quietest"],
    ["deeper", "shallower", "deepest", "shallowest"],
    ["wider", "narrower", "widest", "narrowest"],
];

fn property(word: &str, superlative: bool) -> Option<(usize, bool)> {
    let start = if superlative { 2 } else { 0 };
    FORMS.iter().enumerate().find_map(|(axis, forms)| {
        let pair = &forms[start..start + 2];
        pair.iter()
            .position(|w| word.eq_ignore_ascii_case(w))
            .map(|i| (axis, i == 1))
    })
}

#[derive(Clone, Debug, Default)]
pub(in crate::answer) struct Comparisons(Rankings);

impl Comparisons {
    fn participant(name: &str) -> bool {
        name.starts_with(char::is_uppercase)
            && name.chars().all(char::is_alphabetic)
            && !matches!(name, "He" | "She" | "It" | "They")
    }

    pub(super) fn parse(raw: &str) -> Option<Self> {
        let mut graph = Self::default();
        for line in raw.split_terminator('.').map(str::trim) {
            let words: Vec<_> = line.split_whitespace().collect();
            let [a, "is", word, "than", b] = words.as_slice() else {
                return None;
            };
            let (axis, inverse) = property(word, false)?;
            if !Self::participant(a) || !Self::participant(b) {
                return None;
            }
            let (high, low) = if inverse { (b, a) } else { (a, b) };
            graph.0.record(axis, high, low, format!("{line}."));
        }
        Some(graph)
    }

    pub(super) fn answer(&self, q: &str) -> Option<(String, String)> {
        let words: Vec<_> = q.split_whitespace().collect();
        let (axis, inverse, pair) = match words.as_slice() {
            ["who", "is", word] | ["who", "is", "the", word] => {
                let (axis, inv) = property(word, true)?;
                (axis, inv, None)
            }
            ["is", a, word, "than", b] | ["who", "is", word, a, "or", b] => {
                let (axis, inv) = property(word.trim_end_matches(','), false)?;
                (axis, inv, Some((*a, *b)))
            }
            _ => return None,
        };
        match self.0.rank(axis, inverse, pair) {
            Ranking::Unknown => Some((
                "The passage doesn't say enough to decide.".into(),
                "There isn't a chain of comparisons that settles this question.".into(),
            )),
            Ranking::Conflict(proof) => Some((
                "The comparisons conflict. Can you check the passage?".into(),
                proof,
            )),
            Ranking::Known { winner, evidence } => {
                if let Some((left, right)) = pair.filter(|_| q.starts_with("is ")) {
                    let yes = winner.eq_ignore_ascii_case(left);
                    let adj = FORMS[axis][usize::from(inverse ^ !yes)];
                    let label = if yes { "Yes" } else { "No" };
                    return Some((
                        format!(
                            "{label}, {} is {adj} than {}.",
                            self.0.name(left)?,
                            self.0.name(right)?
                        ),
                        evidence,
                    ));
                }
                Some((format!("{winner}."), evidence))
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rankings_are_independent_of_sentence_order_and_direction() {
        for [greater, lesser, most, least] in FORMS {
            let facts = [
                format!("Ada is {greater} than Bo."),
                format!("Cal is {lesser} than Bo."),
                format!("Dee is {lesser} than Cal."),
            ];
            for [a, b, c] in [
                [0, 1, 2],
                [0, 2, 1],
                [1, 0, 2],
                [1, 2, 0],
                [2, 0, 1],
                [2, 1, 0],
            ] {
                let story = format!("{} {} {}", facts[a], facts[b], facts[c]);
                let graph = Comparisons::parse(&story).unwrap();
                for (question, expected) in [
                    (format!("who is {most}"), "Ada."),
                    (format!("who is {least}"), "Dee."),
                    (format!("who is {lesser}, ada or dee"), "Dee."),
                    (format!("who is {greater}, dee or ada"), "Ada."),
                ] {
                    assert_eq!(
                        graph.answer(&question).unwrap().0,
                        expected,
                        "{story} {question}"
                    );
                }
            }
        }
    }

    #[test]
    fn conflicts_are_local_to_the_property_and_shorter_proofs_win() {
        let graph=Comparisons::parse("Kim is older than Pat. Pat is older than Kim. Kim is faster than Pat. Pat is faster than Ren. Kim is faster than Ren.").unwrap();
        let (reply, proof) = graph.answer("is ren slower than kim").unwrap();
        assert_eq!(reply, "Yes, Ren is slower than Kim.");
        assert_eq!(proof, "Kim is faster than Ren.");
        assert!(
            graph
                .answer("who is oldest")
                .unwrap()
                .0
                .contains("conflict")
        );
        assert!(
            graph
                .answer("who is strongest")
                .unwrap()
                .0
                .contains("doesn't say")
        );
    }
}
