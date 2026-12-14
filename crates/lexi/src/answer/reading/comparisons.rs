//! Each property has its own strict ordering. Edges run from greater to
//! lesser, even when the original sentence used the inverse adjective.
use std::collections::VecDeque;

const FORMS: &[[&str; 4]] = &[
    ["taller", "shorter", "tallest", "shortest"],
    ["older", "younger", "oldest", "youngest"],
    ["faster", "slower", "fastest", "slowest"],
    ["heavier", "lighter", "heaviest", "lightest"],
    ["bigger", "smaller", "biggest", "smallest"],
    ["stronger", "weaker", "strongest", "weakest"],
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

#[derive(Clone, Debug)]
struct Edge {
    axis: usize,
    high: usize,
    low: usize,
    source: String,
}

#[derive(Clone, Debug, Default)]
pub(in crate::answer) struct Comparisons {
    names: Vec<String>,
    edges: Vec<Edge>,
}

impl Comparisons {
    fn index(&self, name: &str) -> Option<usize> {
        self.names.iter().position(|n| n.eq_ignore_ascii_case(name))
    }

    fn participant(&mut self, name: &str) -> Option<usize> {
        if !name.starts_with(char::is_uppercase)
            || !name.chars().all(char::is_alphabetic)
            || matches!(name, "He" | "She" | "It" | "They")
        {
            return None;
        }
        Some(self.index(name).unwrap_or_else(|| {
            self.names.push(name.into());
            self.names.len() - 1
        }))
    }

    pub(super) fn parse(raw: &str) -> Option<Self> {
        let mut graph = Self::default();
        for line in raw.split_terminator('.').map(str::trim) {
            let words: Vec<_> = line.split_whitespace().collect();
            let [a, "is", word, "than", b] = words.as_slice() else {
                return None;
            };
            let (axis, inverse) = property(word, false)?;
            let a = graph.participant(a)?;
            let b = graph.participant(b)?;
            let (high, low) = if inverse { (b, a) } else { (a, b) };
            graph.edges.push(Edge {
                axis,
                high,
                low,
                source: format!("{line}."),
            });
        }
        Some(graph)
    }

    // Return the shortest chain of original sentences. A path back to
    // the starting point must contain at least one edge to count as a cycle.
    fn path(&self, axis: usize, start: usize, end: usize) -> Option<Vec<usize>> {
        let mut queue = VecDeque::from([start]);
        let mut prev: Vec<Option<usize>> = vec![None; self.names.len()];
        while let Some(node) = queue.pop_front() {
            for (i, e) in self.edges.iter().enumerate() {
                if e.axis != axis || e.high != node || prev[e.low].is_some() {
                    continue;
                }
                prev[e.low] = Some(i);
                if e.low == end {
                    let mut proof = vec![i];
                    let mut from = node;
                    while from != start {
                        let step = prev[from]?;
                        proof.push(step);
                        from = self.edges[step].high;
                    }
                    proof.reverse();
                    return Some(proof);
                }
                queue.push_back(e.low);
            }
        }
        None
    }

    fn explain(&self, proof: &[usize]) -> String {
        proof
            .iter()
            .map(|&i| self.edges[i].source.as_str())
            .collect::<Vec<_>>()
            .join(" ")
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
        let unknown = || {
            Some((
                "The passage doesn't say enough to decide.".into(),
                "There isn't a chain of comparisons that settles this question.".into(),
            ))
        };
        for i in 0..self.names.len() {
            if let Some(proof) = self.path(axis, i, i) {
                return Some((
                    "The comparisons conflict. Can you check the passage?".into(),
                    self.explain(&proof),
                ));
            }
        }
        if let Some((left, right)) = pair {
            let (Some(a), Some(b)) = (self.index(left), self.index(right)) else {
                return unknown();
            };
            let (high, low) = if inverse { (b, a) } else { (a, b) };
            let (yes, proof) = if let Some(p) = self.path(axis, high, low) {
                (true, p)
            } else if let Some(p) = self.path(axis, low, high) {
                (false, p)
            } else {
                return unknown();
            };
            let reply = if q.starts_with("who ") {
                format!("{}.", self.names[if yes { a } else { b }])
            } else {
                let adj = FORMS[axis][usize::from(inverse ^ !yes)];
                format!(
                    "{}, {} is {adj} than {}.",
                    if yes { "Yes" } else { "No" },
                    self.names[a],
                    self.names[b]
                )
            };
            return Some((reply, self.explain(&proof)));
        }
        // In a finite acyclic order a unique source (sink) reaches every
        // other vertex (is reachable from all). Include isolated people.
        let candidates: Vec<_> = (0..self.names.len())
            .filter(|&i| {
                !self
                    .edges
                    .iter()
                    .any(|e| e.axis == axis && (if inverse { e.high } else { e.low }) == i)
            })
            .collect();
        let [winner] = candidates.as_slice() else {
            return unknown();
        };
        let evidence = self
            .edges
            .iter()
            .filter(|e| e.axis == axis)
            .map(|e| e.source.as_str())
            .collect::<Vec<_>>()
            .join(" ");
        Some((format!("{}.", self.names[*winner]), evidence))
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
