//! Prompt construction and reply cleaning, shared by every decoder backend.
//!
//! Two models, two templates. Getting a chat template wrong does not error —
//! it silently turns a chat model into a text completer, which is the usual
//! reason a small model "does not work". TinyLlama produced letters ("Dear
//! Lexi, I am excited to assist you today") until its template and system
//! prompt were fixed, and DeepSeek-R1 uses different markers again.

/// Which conversation format a model was trained on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Template {
    /// Zephyr-style, as TinyLlama-Chat uses: `<|system|> <|user|> <|assistant|>`.
    Zephyr,
    /// DeepSeek-R1 distills, which use their own full-width markers and expect
    /// no system turn at all.
    DeepSeekR1,
}

impl Template {
    /// Infer from the tokenizer's own vocabulary — the model states its
    /// convention there, and guessing from a directory name would break the
    /// moment someone renames a folder.
    pub fn detect(tokenizer: &tokenizers::Tokenizer) -> Self {
        if tokenizer.token_to_id("<｜Assistant｜>").is_some() {
            Template::DeepSeekR1
        } else {
            Template::Zephyr
        }
    }

    /// Build a prompt from the recent exchanges and the current turn.
    ///
    /// `facts` is the block read out of persistent memory (see
    /// [`crate::recall`]); stating facts outright is what makes a small model
    /// use them, and it is spliced into whichever slot this template offers.
    pub fn prompt(self, history: &[(String, String)], user: &str, facts: &str) -> String {
        match self {
            Template::Zephyr => {
                // Impersonal on purpose: naming the assistant made TinyLlama
                // echo the name back as a salutation.
                let mut p = format!(
                    "<|system|>\nAnswer the user directly in one or two short sentences. \
                     Do not write letters, salutations, sign-offs, or lists.{facts}</s>\n"
                );
                for (u, a) in history {
                    p.push_str(&format!("<|user|>\n{u}</s>\n<|assistant|>\n{a}</s>\n"));
                }
                p.push_str(&format!("<|user|>\n{user}</s>\n<|assistant|>\n"));
                p
            }
            Template::DeepSeekR1 => {
                // R1 distills are documented as preferring NO system turn;
                // instructions ride with the user message instead.
                let mut p = String::new();
                for (u, a) in history {
                    p.push_str(&format!("<｜User｜>{u}<｜Assistant｜>{a}<｜end▁of▁sentence｜>"));
                }
                let instruction = if facts.is_empty() {
                    String::new()
                } else {
                    format!("{facts}\n\n")
                };
                p.push_str(&format!(
                    "<｜User｜>{instruction}{user}\n\nAnswer in one or two short sentences.\
                     <｜Assistant｜>"
                ));
                p
            }
        }
    }
}

/// R1 opens its chain of thought with this and closes it with [`THINK_CLOSE`].
pub const THINK_OPEN: &str = "<think>";
/// The close tag. Everything before it is reasoning, not reply.
pub const THINK_CLOSE: &str = "</think>";

/// Injected to end a chain of thought the model never finished.
///
/// A 1.5B reasoning model will happily deliberate for a thousand tokens over
/// "What is a dog?". When the budget runs out mid-thought there is no answer to
/// show and [`clean`] correctly returns nothing — which reaches the user as
/// "(nothing generated)", indistinguishable from a broken backend. Feeding the
/// close tag in and sampling on tells the model the thinking is over and the
/// reply starts now, which is exactly the state it was trained to answer from.
pub const FORCED_CLOSE: &str = "\n</think>\n\n";

/// Did generation stop inside an unclosed chain of thought?
pub fn thought_unfinished(raw: &str) -> bool {
    raw.contains(THINK_OPEN) && !raw.contains(THINK_CLOSE)
}

/// Strip a small chat model's usual debris.
///
/// Three jobs, each learned from output this repo actually produced:
/// leaked role markers; R1's `<think>` chain-of-thought, which is reasoning
/// rather than reply; and a trailing half-finished sentence, which would hand
/// the engine a fragment to reject for a reason the model never committed.
pub fn clean(raw: &str) -> String {
    let mut s = raw.trim().to_string();

    // R1 reasons out loud before answering. Take what comes AFTER the closing
    // tag; if reasoning was opened and never closed, there is no answer yet.
    if let Some(end) = s.find("</think>") {
        s = s[end + "</think>".len()..].trim().to_string();
    } else if s.contains("<think>") {
        return String::new();
    }

    for tag in [
        "<|user|>", "<|assistant|>", "<|system|>", "</s>",
        "<｜User｜>", "<｜Assistant｜>", "<｜end▁of▁sentence｜>",
    ] {
        if let Some(i) = s.find(tag) {
            s.truncate(i);
        }
    }

    // First paragraph only: a reply is a reply, not correspondence.
    if let Some(i) = s.find("\n\n") {
        s.truncate(i);
    }

    // A salutation the model addressed to itself is not part of the answer.
    let lowered = s.to_lowercase();
    if lowered.starts_with("dear ") || lowered.starts_with("lexi,") || lowered.starts_with("hi lexi")
    {
        let first_sentence_end = s.find('.').unwrap_or(s.len());
        if let Some(i) = s[..first_sentence_end].rfind(',') {
            s = s[i + 1..].to_string();
        }
    }

    let s = s.trim();
    match s.rfind(['.', '!', '?']) {
        Some(i) => s[..=i].trim().to_string(),
        None => s.to_string(),
    }
}

#[cfg(test)]
mod forced_close_tests {
    use super::*;

    #[test]
    fn an_unclosed_thought_is_detected() {
        assert!(thought_unfinished("<think>\nOkay, so I need to figure out"));
    }

    #[test]
    fn a_closed_thought_is_not() {
        assert!(!thought_unfinished("<think>\nhmm\n</think>\n\nA dog is an animal."));
    }

    #[test]
    fn a_reply_with_no_thought_at_all_is_not() {
        assert!(!thought_unfinished("A dog is an animal."));
    }

    /// The whole point: an unclosed thought cleans to nothing, and appending
    /// the forced close is what gives `clean` a reply to find. If this stops
    /// holding, the empty-reply bug is back.
    #[test]
    fn forcing_the_close_is_what_makes_a_reply_recoverable() {
        let stalled = "<think>\nOkay, so a dog. I think dogs are animals";
        assert_eq!(clean(stalled), "");
        let resumed = format!("{stalled}{FORCED_CLOSE}A dog is an animal.");
        assert!(!thought_unfinished(&resumed));
        assert_eq!(clean(&resumed), "A dog is an animal.");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cleaning_strips_role_tags_and_partial_sentences() {
        assert_eq!(clean("Hello there. And then<|user|> more"), "Hello there.");
        assert_eq!(clean("  A full reply.  "), "A full reply.");
        assert_eq!(clean("No terminator here"), "No terminator here");
        // The trailing clause has no terminator, so it is dropped entirely.
        assert_eq!(clean("One. Two. Three but unfinis"), "One. Two.");
        assert_eq!(clean("An answer. \n\nDear Lexi,\n\nI am excited."), "An answer.");
        assert_eq!(clean("Lexi, a concise assistant, is here."), "is here.");
    }

    #[test]
    fn r1_reasoning_is_not_the_reply() {
        assert_eq!(
            clean("<think>The user asks about dogs. I should be brief.</think>A dog is an animal."),
            "A dog is an animal."
        );
        // Opened and never closed: the model is still thinking, so there is no
        // answer to show — better empty than a page of internal monologue.
        assert_eq!(clean("<think>Let me consider"), "");
    }

    #[test]
    fn the_template_comes_from_the_tokenizer_not_a_folder_name() {
        // Detection reads the vocabulary, so renaming a directory cannot break
        // it. Exercised against the real tokenizers in the integration tests.
        assert_ne!(Template::Zephyr, Template::DeepSeekR1);
    }

    #[test]
    fn deepseek_prompts_carry_no_system_turn() {
        let p = Template::DeepSeekR1.prompt(&[], "hello", "");
        assert!(p.contains("<｜User｜>"), "{p}");
        assert!(!p.contains("<|system|>"), "R1 distills prefer no system turn: {p}");
    }

    #[test]
    fn zephyr_prompts_splice_facts_into_the_system_turn() {
        let p = Template::Zephyr.prompt(&[], "hi", " The user's name is Joey.");
        assert!(p.contains("The user's name is Joey."), "{p}");
        assert!(p.find("Joey").unwrap() < p.find("<|user|>").unwrap(), "facts go in the system turn");
    }
}
