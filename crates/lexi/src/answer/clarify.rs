//! Local sense selection. A clarification is never a fact to learn.
use super::dictionary::pos_label;
use lexicon_grammaticae::Lexicon;

use crate::concepts::senses::readings;

#[derive(Debug, Clone)]
pub(super) struct Choice {
    word: String,
    options: Vec<(&'static str, &'static str, String)>,
    selected: Option<usize>,
}

impl Choice {
    pub fn lookup(lex: &Lexicon, word: &str, define: bool) -> Option<Self> {
        let mut options: Vec<_> = readings(word)
            .map(|s| (s.label, s.hints, s.gloss.to_owned()))
            .collect();
        if define && options.is_empty() {
            for (pos, gloss) in lex.define(word) {
                let label = match pos_label(&pos) {
                    "adj" => "adjective",
                    "adv" => "adverb",
                    other => other,
                };
                if label == "word" || lexicon_grammaticae::lexicon::thesaurus::is_placeholder_gloss(word, &gloss) {
                    continue;
                }
                if let Some((_, _, existing)) = options.iter_mut().find(|o| o.0 == label) {
                    existing.push_str("; ");
                    existing.push_str(&gloss);
                } else {
                    options.push((label, "", gloss));
                }
            }
        }
        (options.len() >= 2).then(|| Self {
            word: word.into(),
            options,
            selected: None,
        })
    }

    pub fn prompt(&self) -> String {
        let list: Vec<_> = self
            .options
            .iter()
            .enumerate()
            .map(|(i, o)| format!("{} ({})", o.0, i + 1))
            .collect();
        format!(
            "Which meaning of “{}” do you mean — {}?",
            self.word,
            list.join(" or ")
        )
    }

    fn matches(&self, key: &str) -> Option<usize> {
        self.options
            .iter()
            .position(|o| o.0 == key || o.1.split_whitespace().any(|h| h == key))
    }

    pub fn node(&self) -> Option<&'static str> {
        Some(readings(&self.word).nth(self.selected?)?.node)
    }

    pub fn follow_up(
        &self,
        input: &str,
        more: bool,
        graph: &crate::concepts::ConceptGraph,
        ctx: &mut super::Context,
    ) -> Option<String> {
        let predicate = input.strip_prefix("is it ").or_else(|| {
            let rest = input.strip_prefix("is ")?;
            let rest = rest
                .strip_prefix("a ")
                .or_else(|| rest.strip_prefix("the "))
                .unwrap_or(rest);
            rest.strip_prefix(&self.word)?.strip_prefix(' ')
        });
        let parts = matches!(input, "what parts does it have" | "what is it made of");
        let asks_part = input.strip_prefix("does it have ");
        if predicate.is_none() && asks_part.is_none() && !more && !parts && input != "what is it" {
            return None;
        }
        let Some(i) = self.selected else {
            return Some(self.prompt());
        };
        let (label, _, gloss) = &self.options[i];
        if input == "what is it" {
            return Some(format!("Here “{}” means {gloss}.", self.word));
        }
        let Some(node) = self.node() else {
            return Some(format!(
                "I don't have separate facts for the {label} meaning of “{}”.",
                self.word
            ));
        };
        let reasoner = crate::reasoning::Reasoner::new(graph);
        if more {
            return reasoner.describe(node);
        }
        if parts {
            let known = reasoner.parts(node);
            return Some(if known.is_empty() {
                format!("I don't have any parts recorded for {node}.")
            } else {
                format!("Known parts of {node}: {}.", known.join(", "))
            });
        }
        if let Some(part) = asks_part {
            let part = part
                .strip_prefix("a ")
                .or_else(|| part.strip_prefix("an "))
                .unwrap_or(part);
            // Only singularize when the graph actually contains the singular part.
            let known = reasoner.parts(node);
            let singular = part
                .strip_suffix('s')
                .filter(|s| known.iter().any(|p| p == s));
            return Some(ctx.sense_verdict(reasoner.part_of(singular.unwrap_or(part), node)));
        }
        let p = predicate?;
        let verdict = if let Some(whole) = p.strip_prefix("part of ") {
            reasoner.part_of(
                node,
                whole
                    .strip_prefix("a ")
                    .or_else(|| whole.strip_prefix("an "))
                    .unwrap_or(whole),
            )
        } else {
            let category = p.strip_prefix("a ").or_else(|| p.strip_prefix("an "));
            let key = category.unwrap_or(p);
            let key = if key == "sports equipment" {
                "piece of sports equipment"
            } else {
                key
            };
            let result = reasoner.is_a(node, key);
            if category.is_none() && result.is_unknown() {
                reasoner.has_property(node, p)
            } else {
                result
            }
        };
        // Restate the reading when correcting a misconception.
        let correction = matches!(verdict, crate::reasoning::Verdict::No(_));
        let reply = ctx.sense_verdict(verdict);
        Some(if correction {
            format!("{reply} Here “{}” means {gloss}.", self.word)
        } else {
            reply
        })
    }

    pub fn answer(&mut self, input: &str) -> Option<String> {
        let rest = input
            .strip_prefix("no, ")
            .or_else(|| input.strip_prefix("no "))
            .unwrap_or(input);
        let correction = ["i meant ", "i mean ", "i was referring to "]
            .iter()
            .find_map(|prefix| rest.strip_prefix(prefix));
        let phrase = correction.unwrap_or(rest);
        let phrase = phrase.strip_prefix("the ").unwrap_or(phrase);
        let key = phrase.strip_suffix(" one").unwrap_or(phrase);
        let index = match key {
            "other" | "other meaning" | "other sense" => {
                if self.options.len() != 2 || self.selected.is_none() {
                    return Some(self.prompt());
                }
                1 - self.selected?
            }
            "first" => 0,
            "second" => 1,
            "third" => 2,
            "fourth" => 3,
            "fifth" => 4,
            "last" => self.options.len() - 1,
            _ => {
                if let Some(i) = self.matches(key) {
                    i
                } else if let Ok(n) = key.parse::<usize>() {
                    n.checked_sub(1).unwrap_or(usize::MAX)
                } else if correction.is_some()
                    || input == "no"
                    || (input.starts_with("the ") && input.ends_with(" one"))
                {
                    return Some(self.prompt());
                } else {
                    return None;
                }
            }
        };
        let Some((label, _, gloss)) = self.options.get(index) else {
            return Some(self.prompt());
        };
        self.selected = Some(index);
        Some(format!(
            "In the {label} sense, “{}” means {}.",
            self.word,
            gloss.trim_end_matches('.')
        ))
    }
}
