// src/decisions/agreement.rs - Subject-verb agreement rules.
//
// This is the single place that decides whether a subject is grammatically
// singular. It used to be a surface heuristic — "does the word end in -s" —
// duplicated in five places across this module and `verb_selector`, and it was
// wrong in BOTH directions:
//
//   * irregular plurals carry no "-s"  (children, men, women, mice, feet,
//     teeth, geese, people)  -> decided singular, giving "the children is"
//   * plenty of singulars do carry one (news, physics, mathematics, a class,
//     a bus, a glass, a species)       -> decided plural, giving "the news are"
//
// A probe over 23 representative subjects had 15 of them wrong. The fix is not a
// longer word list: the lexicon already knows every noun's number, so ask it.
// The "-s" rule survives only as a last resort for words the lexicon has never
// heard of.

use crate::lexicon::{Lexicon, WordType};

pub struct AgreementChecker<'a> {
    lexicon: &'a Lexicon,
}

impl<'a> AgreementChecker<'a> {
    pub fn new(lexicon: &'a Lexicon) -> Self {
        Self { lexicon }
    }

    /// Whether `subject` takes singular agreement ("the dog RUNS", "the news IS").
    ///
    /// Note that first and second person are reported as NOT singular: "I" and
    /// "you" take the same verb form as a plural subject ("I run", "you run"),
    /// which is what callers selecting a verb form actually need. `get_be_verb`
    /// handles "I am" separately, since be is the one verb that distinguishes it.
    pub fn is_singular_subject(&self, subject: &str) -> bool {
        let subj = subject.trim().to_lowercase();
        // Use the head of a noun phrase: "the tall children" agrees with
        // "children", not with "the".
        let head = subj.split_whitespace().last().unwrap_or(&subj);

        match head {
            "he" | "she" | "it" | "this" | "that" | "someone" | "somebody"
            | "anyone" | "anybody" | "everyone" | "everybody" | "nobody"
            | "no one" | "something" | "anything" | "everything" | "nothing" => return true,
            "i" | "you" | "we" | "they" | "these" | "those" | "both" | "many"
            | "few" | "several" => return false,
            _ => {}
        }

        // An irregular plural is plural, whatever its surface looks like. This
        // has to come FIRST: "children" and "people" are registered under BOTH
        // NounSg and NounPl, so the type check below cannot separate them, and
        // the "-s" fallback then called them singular.
        if crate::lexicon::is_irregular_plural(head) {
            return false;
        }
        // An invariant noun takes singular agreement by default ("a species is",
        // "the news is"). Also before the type check, since "species" is
        // registered NounPl only.
        if crate::lexicon::takes_no_regular_plural(head) {
            return true;
        }
        // Otherwise ask the lexicon; an unambiguous reading settles it.
        let is_pl = self.lexicon.has_type(head, &WordType::NounPl);
        let is_sg = self.lexicon.has_type(head, &WordType::NounSg);
        match (is_sg, is_pl) {
            (false, true) => return false,
            (true, false) => return true,
            _ => {}
        }

        // Last resort for a word the lexicon does not know at all.
        !head.ends_with('s')
    }

    /// The be-form agreeing with `subject`.
    pub fn get_be_verb(&self, subject: &str) -> &'static str {
        let head = subject
            .trim()
            .to_lowercase()
            .split_whitespace()
            .last()
            .unwrap_or("")
            .to_string();
        // "I" is the one subject where be distinguishes first person.
        if head == "i" {
            return "am";
        }
        if self.is_singular_subject(subject) {
            "is"
        } else {
            "are"
        }
    }

    /// The past-tense be-form agreeing with `subject` ("I/he was", "they were").
    pub fn get_past_be_verb(&self, subject: &str) -> &'static str {
        let head = subject
            .trim()
            .to_lowercase()
            .split_whitespace()
            .last()
            .unwrap_or("")
            .to_string();
        // First person singular patterns with the singular here: "I was".
        if head == "i" || self.is_singular_subject(subject) {
            "was"
        } else {
            "were"
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lex() -> Lexicon {
        let mut l = Lexicon::new();
        l.load_all();
        l
    }

    #[test]
    fn irregular_plurals_are_plural() {
        // The "-s" heuristic called every one of these singular.
        let l = lex();
        let a = AgreementChecker::new(&l);
        for w in ["children", "men", "women", "mice", "feet", "teeth", "geese", "people"] {
            assert!(!a.is_singular_subject(w), "{w} should be plural");
            assert_eq!(a.get_be_verb(w), "are", "{w}");
        }
    }

    #[test]
    fn singulars_ending_in_s_are_singular() {
        // ... and every one of these plural.
        let l = lex();
        let a = AgreementChecker::new(&l);
        for w in ["news", "physics", "mathematics", "class", "bus", "glass", "species"] {
            assert!(a.is_singular_subject(w), "{w} should be singular");
            assert_eq!(a.get_be_verb(w), "is", "{w}");
        }
    }

    #[test]
    fn regular_cases_and_pronouns_still_work() {
        let l = lex();
        let a = AgreementChecker::new(&l);
        assert!(a.is_singular_subject("dog"));
        assert!(!a.is_singular_subject("dogs"));
        assert!(a.is_singular_subject("he"));
        assert!(!a.is_singular_subject("they"));
        assert_eq!(a.get_be_verb("i"), "am");
        assert_eq!(a.get_be_verb("you"), "are");
        assert_eq!(a.get_past_be_verb("i"), "was");
        assert_eq!(a.get_past_be_verb("they"), "were");
    }

    #[test]
    fn agreement_uses_the_noun_phrase_head() {
        let l = lex();
        let a = AgreementChecker::new(&l);
        assert!(!a.is_singular_subject("the tall children"));
        assert!(a.is_singular_subject("the tall boy"));
    }
}
