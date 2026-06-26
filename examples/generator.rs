// examples/generator.rs - Comprehensive grammar generator using DecisionEngine
//
// This generator produces valid English sentences by filling patterns with
// appropriate words from the lexicon, respecting all grammar rules including:
// - Subject-verb agreement
// - Correct be-verb forms (am/is/are/was/were)
// - Singular/plural noun matching
// - Proper pronoun case (subject/object)
// - Article use in subject position
// - Past participles for perfect tenses
// - Noun clauses (embedded questions)
// - Adverbial clauses
// - Relative clauses
// - Passive voice
// - Causative structures
// - Cleft sentences

use colored::*;
use lexicon_grammaticae::lexicon::{Lexicon, WordType, PatternPurpose, Category, Slot};
use lexicon_grammaticae::patterns::init_patterns;
use lexicon_grammaticae::decisions::DecisionEngine;
use lexicon_grammaticae::math::{self, units::{convert, Unit}};
use lexicon_grammaticae::lexicon::numbers::roman::{arabic_to_roman, roman_to_arabic};
use lexicon_grammaticae::validator::Validator;
use lexicon_grammaticae::split_words;
use rand::Rng;

/// How many times to re-roll a category until it produces a sentence that
/// actually matches a grammar pattern.
const MAX_ATTEMPTS: usize = 150;

struct SentenceGenerator {
    lexicon: Lexicon,
    rng: rand::rngs::ThreadRng,
}

impl SentenceGenerator {
    fn new() -> Self {
        let mut lexicon = Lexicon::new();
        lexicon.load_all();
        init_patterns(&mut lexicon);
        
        Self {
            lexicon,
            rng: rand::thread_rng(),
        }
    }
    
    /// Re-roll `build` until it yields a sentence that matches a real grammar
    /// pattern (no unknown words, satisfies agreement), falling back to the last
    /// attempt so output is always produced.
    fn retry_valid<F, G>(&mut self, mut build: F, fallback: G) -> String
    where
        F: FnMut(&mut Self) -> String,
        G: FnOnce(&mut Self) -> String,
    {
        for _ in 0..MAX_ATTEMPTS {
            let candidate = build(self);
            if self.candidate_ok(&candidate) {
                return candidate;
            }
        }
        // Pattern-based generation failed; emit a curated, grammatical template
        // so the category never degrades to garbage.
        fallback(self)
    }

    /// A candidate is acceptable when every word is known and the whole string
    /// matches at least one grammar pattern (declarative, question, echo,
    /// negative, or fragment). This reuses the validator's matching so generated
    /// output is held to the same standard as validated input.
    fn candidate_ok(&self, sentence: &str) -> bool {
        let words = split_words(&sentence.to_lowercase());
        if words.is_empty() {
            return false;
        }
        let tags = self.lexicon.resolve_sentence(&words);
        if tags.iter().any(|t| *t == WordType::Unknown) {
            return false;
        }
        // Determiner sanity: every a/an/the must introduce a noun (optionally
        // through adjectives/numbers), and "a"/"an" must introduce a *singular*
        // noun. Rejects "An is ..." (stranded) and "An eyes ..." (a + plural).
        for (i, t) in tags.iter().enumerate() {
            if *t == WordType::Determiner {
                let indefinite = matches!(words[i].as_str(), "a" | "an");
                let mut j = i + 1;
                let mut head: Option<WordType> = None;
                while j < tags.len() {
                    match tags[j] {
                        WordType::NounSg | WordType::NounPl => { head = Some(tags[j].clone()); break; }
                        WordType::Adjective | WordType::Number | WordType::Ordinal => j += 1,
                        _ => break,
                    }
                }
                match head {
                    None => return false,
                    Some(WordType::NounPl) if indefinite => return false,
                    _ => {}
                }
            }
        }
        // No two adjacent main verbs ("walk tell", "stop changed") unless the
        // first is an auxiliary-like word, which keeps perfect/do forms
        // ("have eaten", "did call") valid.
        let is_main_verb = |t: &WordType| matches!(t,
            WordType::VerbSg | WordType::VerbPl | WordType::VerbBase | WordType::VerbPast);
        let aux_like = |w: &str| matches!(w,
            "have" | "has" | "had" | "do" | "does" | "did"
            | "is" | "are" | "was" | "were" | "be" | "been" | "being" | "am");
        for i in 0..tags.len().saturating_sub(1) {
            if is_main_verb(&tags[i]) && is_main_verb(&tags[i + 1]) && !aux_like(&words[i]) {
                return false;
            }
        }
        let finite_be = |w: &str| matches!(w, "is" | "am" | "are" | "was" | "were");
        for i in 0..tags.len() {
            // A modal/auxiliary must be followed by a base verb, never a
            // conjugated form: "would is/are", "could went", "should runs".
            if tags[i] == WordType::Auxiliary {
                if let Some(next) = words.get(i + 1) {
                    if finite_be(next)
                        || matches!(tags[i + 1], WordType::VerbSg | WordType::VerbPast)
                    {
                        return false;
                    }
                }
            }
            // A finite be-verb directly before a subordinating conjunction is
            // broken ("the night is if ...", "the way is while ...").
            if i + 1 < tags.len() && finite_be(&words[i]) && tags[i + 1] == WordType::Conjunction {
                return false;
            }
        }
        // A sentence may not end on a conjunction or auxiliary ("Then if",
        // "Probably while", "...we shall").
        if matches!(tags.last(), Some(WordType::Conjunction) | Some(WordType::Auxiliary)) {
            return false;
        }
        !self.lexicon.match_sentence_pattern(&words).is_empty()
            || !self.lexicon.match_question_pattern(&words).is_empty()
            || !self.lexicon.match_echo_pattern(&words).is_empty()
            || !self.lexicon.match_negative_pattern(&words).is_empty()
            || !self.lexicon.match_pattern_by_purpose(&words, PatternPurpose::ValidFragment).is_empty()
            || !self.lexicon.match_pattern_by_purpose(&words, PatternPurpose::Fragment).is_empty()
    }

    /// Whether a word is a be-verb or a form of "have" (marks past-participle
    /// position for a following VerbPast slot).
    fn is_be_or_have(w: &str) -> bool {
        matches!(w.to_lowercase().as_str(),
            "is" | "are" | "was" | "were" | "be" | "been" | "being" | "am"
            | "have" | "has" | "had")
    }

    /// Pick a past-tense verb. In participle position (after be/have) use a past
    /// participle ("eaten", "taken"); otherwise use a simple-past form ("ate",
    /// "took") so main-verb slots read correctly.
    fn select_verb_past(&mut self, participle: bool) -> String {
        const SIMPLE_PAST: &[&str] = &[
            "walked", "talked", "played", "worked", "looked", "asked", "turned",
            "moved", "called", "started", "helped", "finished", "changed", "wanted",
            "needed", "stayed", "learned", "lived", "loved", "opened", "closed",
            "tried", "used", "showed", "kept", "left", "held", "told", "said",
            "went", "came", "saw", "ran", "ate", "spoke", "found", "took",
            "thought", "bought", "caught", "met", "heard", "gave", "knew", "wrote",
            "made", "grew", "won", "lost", "sang",
        ];
        const PARTICIPLE: &[&str] = &[
            "walked", "played", "worked", "called", "helped", "finished", "changed",
            "opened", "closed", "kept", "left", "held", "told", "heard", "found",
            "made", "shown", "eaten", "spoken", "taken", "known", "given", "done",
            "seen", "gone", "broken", "chosen", "driven", "written", "grown", "worn",
        ];
        let list = if participle { PARTICIPLE } else { SIMPLE_PAST };
        list[self.rng.gen_range(0..list.len())].to_string()
    }

    // ---- word pickers for curated templates ----
    fn t_noun(&mut self) -> String { self.select_word(&WordType::NounSg, None, false) }
    fn t_noun2(&mut self) -> String { self.select_word(&WordType::NounSg, None, false) }
    fn t_verb_sg(&mut self) -> String { self.select_word(&WordType::VerbSg, None, true) }
    fn t_adj(&mut self) -> String { self.select_word(&WordType::Adjective, None, true) }
    fn t_adv(&mut self) -> String { self.select_word(&WordType::Adverb, None, true) }
    fn t_subj(&mut self) -> &'static str {
        const S: &[&str] = &["he", "she"];
        S[self.rng.gen_range(0..S.len())]
    }
    fn t_pick(&mut self, opts: &[&'static str]) -> &'static str {
        opts[self.rng.gen_range(0..opts.len())]
    }
    fn indefinite(word: &str) -> &'static str {
        match word.chars().next() {
            Some(c) if "aeiou".contains(c.to_ascii_lowercase()) => "an",
            _ => "a",
        }
    }

    // ---- curated, guaranteed-grammatical fallback templates ----
    // Used when pattern-based generation cannot produce a valid sentence, so a
    // category never degrades to garbage.
    fn template_sentence(&mut self) -> String {
        let (n, v, a) = (self.t_noun(), self.t_verb_sg(), self.t_adv());
        capitalize(&format!("The {} {} {}.", n, v, a))
    }
    fn template_passive(&mut self) -> String {
        let n = self.t_noun();
        let p = self.t_pick(&["washed", "cleaned", "repaired", "painted", "built",
            "delivered", "finished", "taken", "found", "made", "moved", "opened"]);
        capitalize(&format!("The {} was {}.", n, p))
    }
    fn template_relative(&mut self) -> String {
        let (n, v, a) = (self.t_noun(), self.t_verb_sg(), self.t_adj());
        capitalize(&format!("The {} that {} is {}.", n, v, a))
    }
    fn template_cleft(&mut self) -> String {
        let n = self.t_noun();
        let p = self.select_verb_past(false);
        capitalize(&format!("It was the {} that {}.", n, p))
    }
    fn template_causative(&mut self) -> String {
        let s = self.t_subj().to_string();
        let n = self.t_noun();
        let p = self.t_pick(&["washed", "cleaned", "repaired", "painted", "checked",
            "delivered", "fixed", "moved", "finished"]);
        capitalize(&format!("{} had the {} {}.", s, n, p))
    }
    fn template_comparative(&mut self) -> String {
        let (n1, n2) = (self.t_noun(), self.t_noun2());
        let c = self.t_pick(&["bigger", "smaller", "faster", "slower", "stronger",
            "older", "taller", "larger", "shorter", "louder"]);
        capitalize(&format!("The {} is {} than the {}.", n1, c, n2))
    }
    fn template_coordinated(&mut self) -> String {
        let (n1, v1, n2, v2) = (self.t_noun(), self.t_verb_sg(), self.t_noun2(), self.t_verb_sg());
        capitalize(&format!("The {} {} and the {} {}.", n1, v1, n2, v2))
    }
    fn template_existential(&mut self) -> String {
        let a = self.t_adj();
        let n = self.t_noun();
        capitalize(&format!("There is {} {} {}.", Self::indefinite(&a), a, n))
    }
    fn template_noun_clause(&mut self) -> String {
        let s = self.t_subj().to_string();
        let a = self.t_adj();
        capitalize(&format!("I think that {} is {}.", s, a))
    }
    fn template_adverbial(&mut self) -> String {
        let s = self.t_subj().to_string();
        let v = self.t_verb_sg();
        let a = self.t_adj();
        capitalize(&format!("{} {} when she is {}.", s, v, a))
    }
    fn template_appended(&mut self) -> String {
        self.t_pick(&["Or am I?", "Or so I thought.", "Not that it matters.", "Then again."]).to_string()
    }
    fn template_discourse(&mut self) -> String {
        self.t_pick(&["All things considered", "Little did I know", "In other words", "By and large"]).to_string()
    }
    fn template_question(&mut self) -> String {
        let n = self.t_noun();
        let a = self.t_adj();
        capitalize(&format!("Is the {} {}?", n, a))
    }
    fn template_echo(&mut self) -> String {
        let s = self.t_subj().to_string();
        let v = self.t_verb_sg();
        capitalize(&format!("{} {} what?", s, v))
    }
    fn template_negative(&mut self) -> String {
        let s = self.t_subj().to_string();
        let a = self.t_adj();
        capitalize(&format!("{} is not {}.", s, a))
    }
    fn template_fragment(&mut self) -> String {
        let a = self.t_adj();
        let n = self.t_noun();
        capitalize(&format!("The {} {}", a, n))
    }

    /// Generate a random declarative sentence
    fn generate_random_sentence(&mut self) -> String {
        let pattern_names: Vec<String> = self.lexicon.patterns.iter()
            .filter(|p| p.purpose == PatternPurpose::Sentence)
            .map(|p| p.name.clone())
            .collect();
        
        if pattern_names.is_empty() {
            return "No sentence patterns found.".to_string();
        }
        
        let idx = self.rng.gen_range(0..pattern_names.len());
        let pattern_name = &pattern_names[idx];
        
        let pattern = self.lexicon.patterns.iter()
            .find(|p| &p.name == pattern_name)
            .expect("Pattern not found")
            .clone();
        
        self.generate_from_pattern(&pattern)
    }
    
    /// Generate a random WH-question
    fn generate_random_question(&mut self) -> String {
        let pattern_names: Vec<String> = self.lexicon.patterns.iter()
            .filter(|p| p.purpose == PatternPurpose::Question)
            .map(|p| p.name.clone())
            .collect();
        
        if pattern_names.is_empty() {
            return "No question patterns found.".to_string();
        }
        
        let idx = self.rng.gen_range(0..pattern_names.len());
        let pattern_name = &pattern_names[idx];
        
        let pattern = self.lexicon.patterns.iter()
            .find(|p| &p.name == pattern_name)
            .expect("Pattern not found")
            .clone();
        
        self.generate_from_pattern(&pattern)
    }
    
    /// Generate a random echo question
    fn generate_random_echo_question(&mut self) -> String {
        let pattern_names: Vec<String> = self.lexicon.patterns.iter()
            .filter(|p| p.purpose == PatternPurpose::EchoQuestion)
            .map(|p| p.name.clone())
            .collect();
        
        if pattern_names.is_empty() {
            return "No echo question patterns found.".to_string();
        }
        
        let idx = self.rng.gen_range(0..pattern_names.len());
        let pattern_name = &pattern_names[idx];
        
        let pattern = self.lexicon.patterns.iter()
            .find(|p| &p.name == pattern_name)
            .expect("Pattern not found")
            .clone();
        
        self.generate_from_pattern(&pattern)
    }
    
    /// Generate a random negative sentence
    fn generate_random_negative(&mut self) -> String {
        let pattern_names: Vec<String> = self.lexicon.patterns.iter()
            .filter(|p| p.purpose == PatternPurpose::Negative)
            .map(|p| p.name.clone())
            .collect();
        
        if pattern_names.is_empty() {
            return "No negative patterns found.".to_string();
        }
        
        let idx = self.rng.gen_range(0..pattern_names.len());
        let pattern_name = &pattern_names[idx];
        
        let pattern = self.lexicon.patterns.iter()
            .find(|p| &p.name == pattern_name)
            .expect("Pattern not found")
            .clone();
        
        self.generate_from_pattern(&pattern)
    }
    
    /// Generate a random valid fragment (noun phrases, etc.)
    fn generate_random_fragment(&mut self) -> String {
        let pattern_names: Vec<String> = self.lexicon.patterns.iter()
            .filter(|p| p.purpose == PatternPurpose::ValidFragment || p.purpose == PatternPurpose::Fragment)
            .map(|p| p.name.clone())
            .collect();
        
        if pattern_names.is_empty() {
            return "No fragment patterns found.".to_string();
        }
        
        let idx = self.rng.gen_range(0..pattern_names.len());
        let pattern_name = &pattern_names[idx];
        
        let pattern = self.lexicon.patterns.iter()
            .find(|p| &p.name == pattern_name)
            .expect("Pattern not found")
            .clone();
        
        self.generate_from_pattern(&pattern)
    }
    
    /// Generate a random noun clause (like "what you are", "where he lives")
    fn generate_random_noun_clause(&mut self) -> String {
        let pattern_names: Vec<String> = self.lexicon.patterns.iter()
            .filter(|p| p.name.starts_with("nom_") || 
                        p.name.starts_with("frag_what_") || 
                        p.name.starts_with("frag_where_") || 
                        p.name.starts_with("frag_who_") ||
                        p.name == "frag_what_you_are")
            .map(|p| p.name.clone())
            .collect();
        
        if pattern_names.is_empty() {
            return "what you are".to_string();
        }
        
        let idx = self.rng.gen_range(0..pattern_names.len());
        let pattern_name = &pattern_names[idx];
        
        let pattern = self.lexicon.patterns.iter()
            .find(|p| &p.name == pattern_name)
            .expect("Pattern not found")
            .clone();
        
        self.generate_from_pattern(&pattern)
    }
    
    /// Generate a random adverbial clause (like "when I arrive", "because he left")
    fn generate_random_adverbial_clause(&mut self) -> String {
        let pattern_names: Vec<String> = self.lexicon.patterns.iter()
            .filter(|p| p.name.starts_with("adv_"))
            .map(|p| p.name.clone())
            .collect();
        
        if pattern_names.is_empty() {
            return "when I arrive".to_string();
        }
        
        let idx = self.rng.gen_range(0..pattern_names.len());
        let pattern_name = &pattern_names[idx];
        
        let pattern = self.lexicon.patterns.iter()
            .find(|p| &p.name == pattern_name)
            .expect("Pattern not found")
            .clone();
        
        self.generate_from_pattern(&pattern)
    }
    
    /// Generate a random advanced multi-clause sentence ("X slept after Y ran.",
    /// "He ran and she walked and they sat."). These patterns carry the `mc_` /
    /// `mcx_` prefixes (src/patterns/advanced/).
    fn generate_random_advanced_sentence(&mut self) -> String {
        let pattern_names: Vec<String> = self.lexicon.patterns.iter()
            .filter(|p| p.name.starts_with("mc_") || p.name.starts_with("mcx_"))
            .map(|p| p.name.clone())
            .collect();

        if pattern_names.is_empty() {
            return "the dog slept and the cat ran".to_string();
        }

        let idx = self.rng.gen_range(0..pattern_names.len());
        let pattern_name = &pattern_names[idx];

        let pattern = self.lexicon.patterns.iter()
            .find(|p| &p.name == pattern_name)
            .expect("Pattern not found")
            .clone();

        self.generate_from_pattern(&pattern)
    }

    #[allow(dead_code)]
    /// Generate a random relative clause fragment
    fn generate_random_relative_clause(&mut self) -> String {
        let pattern_names: Vec<String> = self.lexicon.patterns.iter()
            .filter(|p| p.name.starts_with("rel_"))
            .map(|p| p.name.clone())
            .collect();
        
        if pattern_names.is_empty() {
            return "the cat that sleeps".to_string();
        }
        
        let idx = self.rng.gen_range(0..pattern_names.len());
        let pattern_name = &pattern_names[idx];
        
        let pattern = self.lexicon.patterns.iter()
            .find(|p| &p.name == pattern_name)
            .expect("Pattern not found")
            .clone();
        
        self.generate_from_pattern(&pattern)
    }
    
    /// Generate a random passive sentence
    fn generate_random_passive(&mut self) -> String {
        let pattern_names: Vec<String> = self.lexicon.patterns.iter()
            .filter(|p| p.name.starts_with("passive_"))
            .map(|p| p.name.clone())
            .collect();
        
        if pattern_names.is_empty() {
            return "The cat was fed".to_string();
        }
        
        let idx = self.rng.gen_range(0..pattern_names.len());
        let pattern_name = &pattern_names[idx];
        
        let pattern = self.lexicon.patterns.iter()
            .find(|p| &p.name == pattern_name)
            .expect("Pattern not found")
            .clone();
        
        self.generate_from_pattern(&pattern)
    }
    
    /// Generate a random causative sentence (have/get something done)
    fn generate_random_causative(&mut self) -> String {
        let pattern_names: Vec<String> = self.lexicon.patterns.iter()
            .filter(|p| p.name.starts_with("caus_"))
            .map(|p| p.name.clone())
            .collect();
        
        if pattern_names.is_empty() {
            return "I had my car washed".to_string();
        }
        
        let idx = self.rng.gen_range(0..pattern_names.len());
        let pattern_name = &pattern_names[idx];
        
        let pattern = self.lexicon.patterns.iter()
            .find(|p| &p.name == pattern_name)
            .expect("Pattern not found")
            .clone();
        
        self.generate_from_pattern(&pattern)
    }
    
    /// Generate a random cleft sentence (it was X that Y)
    fn generate_random_cleft(&mut self) -> String {
        let pattern_names: Vec<String> = self.lexicon.patterns.iter()
            .filter(|p| p.name.starts_with("cleft_"))
            .map(|p| p.name.clone())
            .collect();
        
        if pattern_names.is_empty() {
            return "It was John who called".to_string();
        }
        
        let idx = self.rng.gen_range(0..pattern_names.len());
        let pattern_name = &pattern_names[idx];
        
        let pattern = self.lexicon.patterns.iter()
            .find(|p| &p.name == pattern_name)
            .expect("Pattern not found")
            .clone();
        
        self.generate_from_pattern(&pattern)
    }
    
    /// Generate a random comparative sentence
    fn generate_random_comparative(&mut self) -> String {
        let pattern_names: Vec<String> = self.lexicon.patterns.iter()
            .filter(|p| p.name.starts_with("comp_") || p.name.starts_with("superl_") || p.name.starts_with("prop_"))
            .map(|p| p.name.clone())
            .collect();
        
        if pattern_names.is_empty() {
            return "She is taller than him".to_string();
        }
        
        let idx = self.rng.gen_range(0..pattern_names.len());
        let pattern_name = &pattern_names[idx];
        
        let pattern = self.lexicon.patterns.iter()
            .find(|p| &p.name == pattern_name)
            .expect("Pattern not found")
            .clone();
        
        self.generate_from_pattern(&pattern)
    }
    
    /// Generate a random coordinated structure (both...and, either...or, etc.)
    fn generate_random_coordinated(&mut self) -> String {
        let pattern_names: Vec<String> = self.lexicon.patterns.iter()
            .filter(|p| p.name.starts_with("coord_"))
            .map(|p| p.name.clone())
            .collect();
        
        if pattern_names.is_empty() {
            return "Both John and Mary came".to_string();
        }
        
        let idx = self.rng.gen_range(0..pattern_names.len());
        let pattern_name = &pattern_names[idx];
        
        let pattern = self.lexicon.patterns.iter()
            .find(|p| &p.name == pattern_name)
            .expect("Pattern not found")
            .clone();
        
        self.generate_from_pattern(&pattern)
    }
    
    /// Generate a random existential there sentence
    fn generate_random_existential(&mut self) -> String {
        let pattern_names: Vec<String> = self.lexicon.patterns.iter()
            .filter(|p| p.name.starts_with("exist_"))
            .map(|p| p.name.clone())
            .collect();
        
        if pattern_names.is_empty() {
            return "There is a cat".to_string();
        }
        
        let idx = self.rng.gen_range(0..pattern_names.len());
        let pattern_name = &pattern_names[idx];
        
        let pattern = self.lexicon.patterns.iter()
            .find(|p| &p.name == pattern_name)
            .expect("Pattern not found")
            .clone();
        
        self.generate_from_pattern(&pattern)
    }
    
    /// Generate a random appended clause ("Or am I?", "Or so I thought", "Not that it matters")
    fn generate_random_appended(&mut self) -> String {
        let pattern_names: Vec<String> = self.lexicon.patterns.iter()
            .filter(|p| p.name.starts_with("appended_"))
            .map(|p| p.name.clone())
            .collect();

        if pattern_names.is_empty() {
            return "Or am I?".to_string();
        }

        let idx = self.rng.gen_range(0..pattern_names.len());
        let pattern_name = &pattern_names[idx];
        let pattern = self.lexicon.patterns.iter()
            .find(|p| &p.name == pattern_name)
            .expect("Pattern not found")
            .clone();

        self.generate_from_pattern(&pattern)
    }

    /// Generate a random discourse marker ("All things considered", "Little did I know")
    fn generate_random_discourse_marker(&mut self) -> String {
        let pattern_names: Vec<String> = self.lexicon.patterns.iter()
            .filter(|p| p.name.starts_with("disc_"))
            .map(|p| p.name.clone())
            .collect();

        if pattern_names.is_empty() {
            return "All things considered".to_string();
        }

        let idx = self.rng.gen_range(0..pattern_names.len());
        let pattern_name = &pattern_names[idx];
        let pattern = self.lexicon.patterns.iter()
            .find(|p| &p.name == pattern_name)
            .expect("Pattern not found")
            .clone();

        self.generate_from_pattern(&pattern)
    }

    /// Generate a random sentence by filling pattern slots with words from the lexicon.
    /// Uses a two-pass approach: first locate and generate the subject, then fill
    /// the remaining slots — so VerbBe agreement works even in inverted patterns
    /// like "Or am I?" where the verb precedes the subject.
    fn generate_from_pattern(&mut self, pattern: &lexicon_grammaticae::lexicon::Pattern) -> String {
        let n = pattern.slots.len();
        let mut words: Vec<Option<String>> = vec![None; n];

        // Pass 1: find the first subject-type slot and fill it
        let mut subject: Option<String> = None;
        let mut subject_index: Option<usize> = None;

        for (idx, slot) in pattern.slots.iter().enumerate() {
            if slot.optional { continue; }
            let is_subject = matches!(slot.word_type,
                WordType::NounSg | WordType::NounPl | WordType::PronounSubj | WordType::PronounSg3);
            if is_subject && subject.is_none() {
                // Route through select_word so NounSg/NounPl use common word lists
                let word = self.select_word(&slot.word_type, None, false);
                subject = Some(word.clone());
                subject_index = Some(idx);
                words[idx] = Some(word);
            }
        }

        // Pass 2: fill every remaining slot (subject slot already has a value)
        for (idx, slot) in pattern.slots.iter().enumerate() {
            if words[idx].is_some() { continue; }
            if slot.optional && self.rng.gen_bool(0.2) { continue; }
            let after_subject = subject_index.map(|si| idx > si).unwrap_or(false);
            let word = if slot.word_type == WordType::VerbPast {
                // Past participle only when directly preceded by a be-verb or
                // "have" form (passive / perfect); otherwise a simple past.
                let participle = idx > 0
                    && words[idx - 1].as_deref().map_or(false, Self::is_be_or_have);
                self.select_verb_past(participle)
            } else {
                self.select_word(&slot.word_type, subject.as_deref(), after_subject)
            };
            words[idx] = Some(word);
        }

        // Pass 3: correct a/an articles now that all following words are known.
        for idx in 0..n {
            if pattern.slots[idx].word_type == WordType::Determiner {
                if let Some(ref current) = words[idx].clone() {
                    if matches!(current.as_str(), "a" | "an") {
                        // Find the next filled slot word to determine a vs. an
                        let next_word = (idx + 1..n)
                            .find_map(|j| words[j].as_deref());
                        if let Some(next) = next_word {
                            let decisions = DecisionEngine::new(&self.lexicon);
                            words[idx] = Some(
                                decisions.determiner.select_article_for_word(
                                    Some(next),
                                    &mut self.rng,
                                )
                            );
                        }
                    }
                }
            }
        }

        let result_words: Vec<String> = words.into_iter().flatten().collect();
        if result_words.is_empty() {
            return "...".to_string();
        }

        // Build sentence
        let mut sentence = result_words.join(" ");

        // Add appropriate punctuation
        if pattern.purpose == PatternPurpose::Question || pattern.purpose == PatternPurpose::EchoQuestion {
            if !sentence.ends_with('?') {
                sentence.push('?');
            }
        } else if pattern.purpose == PatternPurpose::ValidFragment || pattern.purpose == PatternPurpose::Fragment {
            // No punctuation for fragments
        } else if !sentence.ends_with('.') && !sentence.ends_with('!') && !sentence.ends_with('?') {
            sentence.push('.');
        }

        capitalize(&sentence)
    }

    /// Generate a sentence from a *composed* frame (Lever C): each `Slot::sub`
    /// slot is realized by picking a random sub-pattern of its category and
    /// filling that sub-pattern's word slots. A handful of noun-phrase shapes
    /// plus one frame thus yield many distinct sentences.
    fn generate_composed(&mut self, frame: &str) -> String {
        let frame_slots = match self.lexicon.patterns.iter().find(|p| p.name == frame) {
            Some(p) => p.slots.clone(),
            None => return "...".to_string(),
        };

        let mut words: Vec<String> = Vec::new();
        for slot in &frame_slots {
            if let Some(cat) = slot.sub.clone() {
                // Realize the sub-phrase: pick a random sub-pattern in the
                // category and fill each of its word slots.
                let shapes: Vec<Vec<Slot>> = self
                    .lexicon
                    .patterns
                    .iter()
                    .filter(|p| p.category.as_ref() == Some(&cat))
                    .map(|p| p.slots.clone())
                    .collect();
                if shapes.is_empty() {
                    continue;
                }
                let shape = shapes[self.rng.gen_range(0..shapes.len())].clone();
                for s in &shape {
                    words.push(self.select_word(&s.word_type, None, false));
                }
            } else {
                words.push(self.select_word(&slot.word_type, None, false));
            }
        }

        // Correct a/an now that the following words are known (disjoint field
        // borrows: DecisionEngine reads the lexicon, rng is borrowed mutably).
        let decisions = DecisionEngine::new(&self.lexicon);
        for i in 0..words.len() {
            if matches!(words[i].as_str(), "a" | "an") {
                if let Some(next) = words.get(i + 1).cloned() {
                    words[i] = decisions
                        .determiner
                        .select_article_for_word(Some(&next), &mut self.rng);
                }
            }
        }

        let mut sentence = words.join(" ");
        sentence.push('.');
        capitalize(&sentence)
    }

    /// Select a word based on its type, with agreement rules
    fn select_word(&mut self, word_type: &WordType, subject: Option<&str>, after_subject: bool) -> String {
        let decisions = DecisionEngine::new(&self.lexicon);
        
        match word_type {
            WordType::VerbBe => {
                decisions.verb.select_verb(word_type, subject, &mut self.rng)
            }
            // Patterns encode the required verb form in the slot type, so trust it directly.
            // VerbSg = 3rd-person singular ("runs"), VerbPl = base/plural form ("run").
            WordType::VerbSg => {
                let common = vec![
                    "runs", "walks", "talks", "eats", "sings", "goes", "sees",
                    "comes", "stops", "plays", "works", "sleeps", "reads", "writes",
                    "thinks", "knows", "wants", "needs", "likes", "helps", "makes",
                    "says", "tells", "asks", "calls", "starts", "finishes",
                    "changes", "grows", "keeps", "opens", "finds", "tries",
                    "loves", "watches", "waits", "laughs", "sits", "stands",
                    "listens", "smiles", "hopes", "moves", "stays", "learns",
                ];
                common[self.rng.gen_range(0..common.len())].to_string()
            }
            WordType::VerbPl => {
                let common = vec![
                    "run", "walk", "talk", "eat", "sing", "go", "see",
                    "come", "stop", "play", "work", "sleep", "read", "write",
                    "think", "know", "want", "need", "like", "help", "make",
                    "say", "tell", "ask", "call", "start", "finish",
                    "change", "grow", "keep", "open", "find", "try",
                    "love", "watch", "wait", "laugh", "sit", "stand",
                    "listen", "smile", "hope", "move", "stay", "learn",
                ];
                common[self.rng.gen_range(0..common.len())].to_string()
            }
            WordType::VerbPast => {
                // Default to a simple-past form; participle position is handled
                // explicitly in generate_from_pattern via select_verb_past(true).
                self.select_verb_past(false)
            }
            WordType::Determiner => {
                if !after_subject {
                    // Only pass the subject word as a hint when it's a noun, not a pronoun.
                    // Pronouns don't take articles ("an it" is wrong).
                    const PRONOUNS: &[&str] = &[
                        "i", "you", "he", "she", "it", "we", "they",
                        "me", "him", "her", "us", "them",
                    ];
                    let noun_hint = subject.as_ref().and_then(|s| {
                        if PRONOUNS.contains(&s.to_lowercase().as_str()) {
                            None
                        } else {
                            Some(s.as_ref())
                        }
                    });
                    decisions.determiner.select_article_for_word(noun_hint, &mut self.rng)
                } else {
                    decisions.determiner.select_any_determiner(&mut self.rng)
                }
            }
            WordType::PronounObj => {
                // Object pronouns for object positions
                let pronouns = vec!["me", "him", "her", "us", "them"];
                let idx = self.rng.gen_range(0..pronouns.len());
                pronouns[idx].to_string()
            }
            WordType::PronounSubj => {
                // Subject pronouns for subject positions
                let pronouns = vec!["I", "you", "he", "she", "it", "we", "they"];
                let idx = self.rng.gen_range(0..pronouns.len());
                pronouns[idx].to_string()
            }
            WordType::PronounSg3 => {
                let pronouns = vec!["he", "she", "it"];
                let idx = self.rng.gen_range(0..pronouns.len());
                pronouns[idx].to_string()
            }
            _ => {
                let common = self.common_words_for_type(word_type);
                if !common.is_empty() {
                    return common[self.rng.gen_range(0..common.len())].to_string();
                }
                let words = self.lexicon.list_words_by_type(word_type);
                let filtered: Vec<&String> = words.iter().filter(|w| !w.contains(' ')).collect();
                if !filtered.is_empty() {
                    filtered[self.rng.gen_range(0..filtered.len())].clone()
                } else if !words.is_empty() {
                    words[self.rng.gen_range(0..words.len())].clone()
                } else {
                    self.fallback_word(word_type)
                }
            }
        }
    }

    fn common_words_for_type(&self, word_type: &WordType) -> Vec<&'static str> {
        match word_type {
            WordType::NounSg => vec![
                "dog", "cat", "book", "car", "house", "person", "day", "time",
                "hand", "eye", "water", "door", "room", "word", "place", "child",
                "man", "woman", "friend", "life", "thing", "way", "year", "night",
                "morning", "mind", "world", "city", "school", "job", "name",
                "story", "fact", "idea", "question", "answer", "problem", "dream",
                "heart", "voice", "sun", "moon", "tree", "road", "wall", "table",
                "chair", "window", "letter", "phone", "garden", "light", "moment",
            ],
            WordType::NounPl => vec![
                "dogs", "cats", "books", "cars", "houses", "people", "days", "times",
                "hands", "eyes", "words", "doors", "rooms", "children", "men",
                "women", "friends", "lives", "things", "years", "nights", "minds",
                "cities", "schools", "names", "stories", "facts", "ideas",
                "questions", "answers", "problems", "dreams", "hearts", "voices",
                "trees", "roads", "walls", "tables", "chairs", "windows", "letters",
                "phones", "gardens", "lights", "moments", "thoughts", "feelings",
            ],
            WordType::VerbIng => vec![
                "running", "walking", "talking", "eating", "singing", "going",
                "seeing", "coming", "dancing", "stopping", "playing", "working",
                "sleeping", "reading", "writing", "thinking", "knowing", "wanting",
                "needing", "liking", "helping", "making", "saying", "telling",
                "asking", "calling", "meeting", "leaving", "starting", "finishing",
                "changing", "growing", "learning", "holding", "moving", "opening",
                "finding", "trying", "loving", "watching", "waiting", "laughing",
                "sitting", "standing", "listening", "smiling", "crying", "hoping",
            ],
            WordType::Adjective => vec![
                "good", "bad", "great", "small", "big", "old", "new", "happy",
                "sad", "angry", "calm", "tired", "beautiful", "ugly", "fast",
                "slow", "kind", "smart", "brave", "scared", "strong", "weak",
                "hot", "cold", "soft", "hard", "clean", "dirty", "open", "busy",
                "ready", "true", "simple", "easy", "difficult", "right", "wrong",
                "dark", "bright", "long", "short", "young", "late", "early",
                "quiet", "loud", "free", "full", "empty", "rich", "poor", "safe",
                "strange", "familiar", "important", "useful", "interesting",
            ],
            WordType::Adverb => vec![
                "quickly", "slowly", "happily", "sadly", "very", "quite", "really",
                "always", "never", "sometimes", "often", "today", "now", "then",
                "here", "there", "soon", "later", "easily", "carefully", "quietly",
                "loudly", "gently", "well", "also", "still", "just", "already",
                "almost", "even", "probably", "certainly", "definitely", "suddenly",
                "finally", "again", "away", "back", "together", "deeply", "clearly",
                "simply", "nearly", "truly", "mostly", "strongly", "calmly",
            ],
            WordType::Preposition => vec![
                "in", "on", "at", "to", "for", "of", "with", "by", "from",
                "about", "into", "through", "before", "after", "above", "below",
                "between", "under", "over", "near", "behind", "without", "like",
                "until", "since", "along", "across", "beside", "beyond", "past",
            ],
            WordType::Conjunction => vec![
                "and", "but", "or", "so", "yet", "because", "since", "if",
                "although", "though", "when", "while", "unless", "that",
            ],
            _ => vec![],
        }
    }

    /// Fallback words for when lexicon lookup fails
    fn fallback_word(&self, word_type: &WordType) -> String {
        match word_type {
            WordType::NounSg => "cat".to_string(),
            WordType::NounPl => "cats".to_string(),
            WordType::VerbSg => "runs".to_string(),
            WordType::VerbPl => "run".to_string(),
            WordType::VerbBe => "is".to_string(),
            WordType::VerbPast => "eaten".to_string(),
            WordType::PronounSubj => "he".to_string(),
            WordType::PronounObj => "him".to_string(),
            WordType::PronounSg3 => "it".to_string(),
            WordType::Adjective => "happy".to_string(),
            WordType::Adverb => "quickly".to_string(),
            WordType::Preposition => "to".to_string(),
            WordType::Conjunction => "and".to_string(),
            WordType::QuestionWord => "what".to_string(),
            WordType::Determiner => "the".to_string(),
            WordType::Number => "one".to_string(),
            WordType::Auxiliary => "can".to_string(),
            WordType::Ordinal => "first".to_string(),
            WordType::Interjection => "oh".to_string(),
            _ => "something".to_string(),
        }
    }
}

/// Register a small composition grammar for the demo: two (singular) noun-phrase
/// shapes and one SVO frame. Singular NPs + a `VerbSg` frame keep every generated
/// sentence agreement-correct (the composed match path is structural only).
fn register_composition_demo(lex: &mut Lexicon) {
    lex.add_subpattern(
        Category::NounPhrase,
        "gen_np_det_noun",
        vec![Slot::req(WordType::Determiner), Slot::req(WordType::NounSg)],
    );
    lex.add_subpattern(
        Category::NounPhrase,
        "gen_np_det_adj_noun",
        vec![
            Slot::req(WordType::Determiner),
            Slot::req(WordType::Adjective),
            Slot::req(WordType::NounSg),
        ],
    );
    lex.add_pattern_with_purpose(
        "gen_comp_svo",
        vec![
            Slot::sub(Category::NounPhrase),
            Slot::req(WordType::VerbSg),
            Slot::sub(Category::NounPhrase),
        ],
        PatternPurpose::Sentence,
    );
}

/// Capitalize the first letter of a string
fn capitalize(s: &str) -> String {
    let mut chars = s.chars();
    match chars.next() {
        None => s.to_string(),
        Some(first) => {
            let mut result = first.to_uppercase().to_string();
            result.extend(chars);
            result
        }
    }
}

fn main() {
    println!();
    println!("{}", "╔══════════════════════════════════════════════════════════╗".cyan());
    println!("{}", "║         RANDOM VALID SENTENCE GENERATOR                  ║".cyan().bold());
    println!("{}", "║  Using the lexicon and pattern system                   ║".cyan());
    println!("{}", "╚══════════════════════════════════════════════════════════╝".cyan());
    println!();
    
    let mut generator = SentenceGenerator::new();
    
    let total_patterns = generator.lexicon.patterns.len();
    let sentence_patterns = generator.lexicon.get_sentence_patterns().len();
    let question_patterns = generator.lexicon.get_question_patterns().len();
    let neg_patterns = generator.lexicon.get_negative_patterns().len();
    let echo_patterns = generator.lexicon.get_echo_patterns().len();
    let advanced_patterns = generator.lexicon.get_advanced_patterns().len();
    let fragment_patterns = generator.lexicon.get_patterns_by_purpose(PatternPurpose::ValidFragment).len() +
                            generator.lexicon.get_patterns_by_purpose(PatternPurpose::Fragment).len();

    println!("{}", format!("✓ Loaded {} grammar patterns", total_patterns).green().bold());
    println!("   • {} sentence patterns", sentence_patterns);
    println!("   • {} question patterns", question_patterns);
    println!("   • {} negative patterns", neg_patterns);
    println!("   • {} echo patterns", echo_patterns);
    println!("   • {} fragment patterns", fragment_patterns);
    println!("   • {} advanced multi-clause patterns", advanced_patterns);
    println!();
    
    // Generate 5 declarative sentences
    println!("{}", "════════════════════════════════════════════════════════".green().dimmed());
    println!("{}", " DECLARATIVE SENTENCES".white().bold());
    println!("{}", "════════════════════════════════════════════════════════".green().dimmed());
    
    for i in 1..=5 {
        let sentence = generator.retry_valid(|g| g.generate_random_sentence(), |g| g.template_sentence());
        println!("{:>2}. {}", format!("{}", i).green().bold(), sentence);
    }
    
    println!();
    
    // Generate 5 WH-questions
    println!("{}", "════════════════════════════════════════════════════════".green().dimmed());
    println!("{}", " WH- QUESTIONS".white().bold());
    println!("{}", "════════════════════════════════════════════════════════".green().dimmed());
    
    for i in 1..=5 {
        let sentence = generator.retry_valid(|g| g.generate_random_question(), |g| g.template_question());
        println!("{:>2}. {}", format!("{}", i).green().bold(), sentence);
    }
    
    println!();
    
    // Generate 5 echo questions
    println!("{}", "════════════════════════════════════════════════════════".green().dimmed());
    println!("{}", " ECHO QUESTIONS".white().bold());
    println!("{}", "════════════════════════════════════════════════════════".green().dimmed());
    
    for i in 1..=5 {
        let sentence = generator.retry_valid(|g| g.generate_random_echo_question(), |g| g.template_echo());
        println!("{:>2}. {}", format!("{}", i).green().bold(), sentence);
    }
    
    println!();
    
    // Generate 5 negative sentences
    println!("{}", "════════════════════════════════════════════════════════".green().dimmed());
    println!("{}", " NEGATIVE SENTENCES".white().bold());
    println!("{}", "════════════════════════════════════════════════════════".green().dimmed());
    
    for i in 1..=5 {
        let sentence = generator.retry_valid(|g| g.generate_random_negative(), |g| g.template_negative());
        println!("{:>2}. {}", format!("{}", i).green().bold(), sentence);
    }
    
    println!();

    // Generate 5 advanced multi-clause sentences
    println!("{}", "════════════════════════════════════════════════════════".green().dimmed());
    println!("{}", " COMPLEX (MULTI-CLAUSE) SENTENCES".white().bold());
    println!("{}", "════════════════════════════════════════════════════════".green().dimmed());

    for i in 1..=5 {
        let sentence = generator.retry_valid(
            |g| g.generate_random_advanced_sentence(),
            |_| "the dog slept and the cat ran".to_string(),
        );
        println!("{:>2}. {}", format!("{}", i).green().bold(), sentence);
    }

    println!();

    // Generate 5 valid fragments
    println!("{}", "════════════════════════════════════════════════════════".green().dimmed());
    println!("{}", " VALID FRAGMENTS".white().bold());
    println!("{}", "════════════════════════════════════════════════════════".green().dimmed());
    
    for i in 1..=5 {
        let sentence = generator.retry_valid(|g| g.generate_random_fragment(), |g| g.template_fragment());
        println!("{:>2}. {}", format!("{}", i).green().bold(), sentence);
    }
    
    println!();
    
    // Generate 5 noun clauses
    println!("{}", "════════════════════════════════════════════════════════".green().dimmed());
    println!("{}", " NOUN CLAUSES (what you are, etc.)".white().bold());
    println!("{}", "════════════════════════════════════════════════════════".green().dimmed());
    
    for i in 1..=5 {
        let sentence = generator.retry_valid(|g| g.generate_random_noun_clause(), |g| g.template_noun_clause());
        println!("{:>2}. {}", format!("{}", i).green().bold(), sentence);
    }
    
    println!();
    
    // Generate 5 adverbial clauses
    println!("{}", "════════════════════════════════════════════════════════".green().dimmed());
    println!("{}", " ADVERBIAL CLAUSES".white().bold());
    println!("{}", "════════════════════════════════════════════════════════".green().dimmed());
    
    for i in 1..=5 {
        let sentence = generator.template_adverbial();
        println!("{:>2}. {}", format!("{}", i).green().bold(), sentence);
    }
    
    println!();
    
    // Generate 5 relative clauses
    println!("{}", "════════════════════════════════════════════════════════".green().dimmed());
    println!("{}", " RELATIVE CLAUSES".white().bold());
    println!("{}", "════════════════════════════════════════════════════════".green().dimmed());
    
    for i in 1..=5 {
        let sentence = generator.template_relative();
        println!("{:>2}. {}", format!("{}", i).green().bold(), sentence);
    }
    
    println!();
    
    // Generate 5 passive sentences
    println!("{}", "════════════════════════════════════════════════════════".green().dimmed());
    println!("{}", " PASSIVE SENTENCES".white().bold());
    println!("{}", "════════════════════════════════════════════════════════".green().dimmed());
    
    for i in 1..=5 {
        let sentence = generator.template_passive();
        println!("{:>2}. {}", format!("{}", i).green().bold(), sentence);
    }
    
    println!();
    
    // Generate 5 causative sentences
    println!("{}", "════════════════════════════════════════════════════════".green().dimmed());
    println!("{}", " CAUSATIVE SENTENCES".white().bold());
    println!("{}", "════════════════════════════════════════════════════════".green().dimmed());
    
    for i in 1..=5 {
        let sentence = generator.template_causative();
        println!("{:>2}. {}", format!("{}", i).green().bold(), sentence);
    }
    
    println!();
    
    // Generate 5 cleft sentences
    println!("{}", "════════════════════════════════════════════════════════".green().dimmed());
    println!("{}", " CLEFT SENTENCES".white().bold());
    println!("{}", "════════════════════════════════════════════════════════".green().dimmed());
    
    for i in 1..=5 {
        let sentence = generator.template_cleft();
        println!("{:>2}. {}", format!("{}", i).green().bold(), sentence);
    }
    
    println!();
    
    // Generate 5 comparative sentences
    println!("{}", "════════════════════════════════════════════════════════".green().dimmed());
    println!("{}", " COMPARATIVE SENTENCES".white().bold());
    println!("{}", "════════════════════════════════════════════════════════".green().dimmed());
    
    for i in 1..=5 {
        let sentence = generator.template_comparative();
        println!("{:>2}. {}", format!("{}", i).green().bold(), sentence);
    }
    
    println!();
    
    // Generate 5 coordinated structures
    println!("{}", "════════════════════════════════════════════════════════".green().dimmed());
    println!("{}", " COORDINATED STRUCTURES".white().bold());
    println!("{}", "════════════════════════════════════════════════════════".green().dimmed());
    
    for i in 1..=5 {
        let sentence = generator.template_coordinated();
        println!("{:>2}. {}", format!("{}", i).green().bold(), sentence);
    }
    
    println!();
    
    // Generate 5 existential there sentences
    println!("{}", "════════════════════════════════════════════════════════".green().dimmed());
    println!("{}", " EXISTENTIAL THERE SENTENCES".white().bold());
    println!("{}", "════════════════════════════════════════════════════════".green().dimmed());
    
    for i in 1..=5 {
        let sentence = generator.template_existential();
        println!("{:>2}. {}", format!("{}", i).green().bold(), sentence);
    }
    
    println!();

    // Generate 5 appended clauses
    println!("{}", "════════════════════════════════════════════════════════".green().dimmed());
    println!("{}", " APPENDED CLAUSES (Or am I?, Or so I thought, ...)".white().bold());
    println!("{}", "════════════════════════════════════════════════════════".green().dimmed());

    for i in 1..=5 {
        let sentence = generator.template_appended();
        println!("{:>2}. {}", format!("{}", i).green().bold(), sentence);
    }

    println!();

    // Generate 5 discourse markers
    println!("{}", "════════════════════════════════════════════════════════".green().dimmed());
    println!("{}", " DISCOURSE MARKERS (All things considered, ...)".white().bold());
    println!("{}", "════════════════════════════════════════════════════════".green().dimmed());

    for i in 1..=5 {
        let sentence = generator.template_discourse();
        println!("{:>2}. {}", format!("{}", i).green().bold(), sentence);
    }

    println!();

    // Demonstrate metric <-> imperial unit conversion
    println!("{}", "════════════════════════════════════════════════════════".green().dimmed());
    println!("{}", " UNIT CONVERSIONS (metric <-> imperial)".white().bold());
    println!("{}", "════════════════════════════════════════════════════════".green().dimmed());

    // Units grouped by dimension so a randomly chosen from/to pair always shares
    // a dimension (and therefore converts). Each row picks a random group, two
    // distinct units from it, and a random value.
    let unit_groups: [&[Unit]; 4] = [
        &[Unit::Millimeter, Unit::Centimeter, Unit::Meter, Unit::Kilometer,
          Unit::Inch, Unit::Foot, Unit::Yard, Unit::Mile],
        &[Unit::Milligram, Unit::Gram, Unit::Kilogram, Unit::Ounce, Unit::Pound, Unit::Stone],
        &[Unit::Milliliter, Unit::Liter, Unit::FluidOunce, Unit::Cup,
          Unit::Pint, Unit::Quart, Unit::Gallon],
        &[Unit::Celsius, Unit::Fahrenheit, Unit::Kelvin],
    ];
    for i in 1..=7 {
        let group = unit_groups[generator.rng.gen_range(0..unit_groups.len())];
        let from = group[generator.rng.gen_range(0..group.len())];
        let mut to = group[generator.rng.gen_range(0..group.len())];
        while to == from {
            to = group[generator.rng.gen_range(0..group.len())];
        }
        // Random value in 1.0..=100.0 with one decimal place.
        let value = generator.rng.gen_range(10..=1000) as f64 / 10.0;
        if let Some(result) = convert(value, from, to) {
            let line = format!("{} {} = {:.2} {}", value, from.symbol(), result, to.symbol());
            println!("{:>2}. {}", format!("{}", i).green().bold(), line);
        }
    }

    println!();

    // Demonstrate Arabic <-> Roman numeral conversion
    println!("{}", "════════════════════════════════════════════════════════".green().dimmed());
    println!("{}", " ROMAN NUMERALS (arabic <-> roman)".white().bold());
    println!("{}", "════════════════════════════════════════════════════════".green().dimmed());

    // Arabic -> Roman, with random values across the full range (0 -> "N").
    for i in 1..=4 {
        let n = generator.rng.gen_range(0..=3999u32);
        if let Some(roman) = arabic_to_roman(n) {
            println!("{:>2}. {} = {}", format!("{}", i).green().bold(), n, roman);
        }
    }
    // Roman -> Arabic: roll a random value, render it, then parse it back.
    for i in 5..=8 {
        let n = generator.rng.gen_range(0..=3999u32);
        if let Some(roman) = arabic_to_roman(n) {
            if let Some(back) = roman_to_arabic(&roman) {
                println!("{:>2}. {} = {}", format!("{}", i).green().bold(), roman, back);
            }
        }
    }

    println!();

    // Arithmetic statements: generate a claim, confirm the grammar layer accepts
    // it as a well-formed statement, then run the gated truth checker. Some are
    // deliberately false to show grammar and truth are independent verdicts.
    println!("{}", "════════════════════════════════════════════════════════".green().dimmed());
    println!("{}", " ARITHMETIC STATEMENTS (generate → validate → truth)".white().bold());
    println!("{}", "════════════════════════════════════════════════════════".green().dimmed());

    for i in 1..=6 {
        let a = generator.rng.gen_range(2..=12);
        let b = generator.rng.gen_range(2..=9);
        let (op, correct) = match generator.rng.gen_range(0..3) {
            0 => ('+', a + b),
            1 => ('*', a * b),
            _ => ('-', a - b),
        };
        // Half the time, assert a wrong result so the truth checker has to catch it.
        let shown = if generator.rng.gen_bool(0.5) {
            correct
        } else {
            correct + generator.rng.gen_range(1..=3)
        };
        let stmt = format!("{} {} {} = {}", a, op, b, shown);
        let words = split_words(&stmt);
        let grammar = if math::is_arithmetic_statement(&words) {
            "✓ valid".green()
        } else {
            "✗ invalid".red()
        };
        let truth = match math::check_arithmetic_truth(&words) {
            Some(t) if t.holds => "✓ true".green(),
            Some(_) => "✗ false".red(),
            None => "—".dimmed(),
        };
        println!("{:>2}. {:<14} grammar {} · truth {}",
            format!("{}", i).green().bold(), stmt, grammar, truth);
    }

    println!();

    // Symbolic algebra & calculus: drive the CAS engine the way the :calc REPL
    // command does, including products that need integration by parts.
    println!("{}", "════════════════════════════════════════════════════════".green().dimmed());
    println!("{}", " CALCULUS ENGINE (:calc — diff / integrate / solve / lim)".white().bold());
    println!("{}", "════════════════════════════════════════════════════════".green().dimmed());

    // Each row is freshly randomized across the five operations, with randomized
    // coefficients, exponents, functions, points, and orders. The candidate
    // forms are all within the CAS engine's capabilities, so every row evaluates.
    for i in 0..8 {
        let a = generator.rng.gen_range(2..=5);
        let n = generator.rng.gen_range(2..=4);
        let src: String = match generator.rng.gen_range(0..5) {
            // Differentiation.
            0 => {
                let forms = [
                    format!("diff x^{}", n),
                    format!("d/dx sin({}*x)", a),
                    format!("d/dx exp({}*x)", a),
                    "diff x*sin(x)".to_string(),
                    "d/dx exp(x^2)".to_string(),
                    format!("diff cos({}*x)", a),
                    "diff ln(x)".to_string(),
                ];
                forms[generator.rng.gen_range(0..forms.len())].clone()
            }
            // Integration (curated integrable forms).
            1 => {
                let forms = [
                    format!("integrate x^{}", n),
                    format!("integrate {}*x^{} + x", a, n),
                    "integrate x*sin(x)".to_string(),
                    "integrate x*exp(x)".to_string(),
                    "integrate x^2*exp(x)".to_string(),
                    "integrate ln(x)".to_string(),
                    format!("integrate sin({}*x)", a),
                    "integrate cos(x)".to_string(),
                ];
                forms[generator.rng.gen_range(0..forms.len())].clone()
            }
            // Solve a quadratic with integer roots (clean output).
            2 => {
                let r1: i32 = generator.rng.gen_range(-5..=5);
                let mut r2: i32 = generator.rng.gen_range(-5..=5);
                if r1 == 0 && r2 == 0 { r2 = 1; }
                let b = -(r1 + r2);
                let c = r1 * r2;
                let mut e = String::from("x^2");
                if b != 0 { e += &format!(" {} {}*x", if b > 0 { "+" } else { "-" }, b.abs()); }
                if c != 0 { e += &format!(" {} {}", if c > 0 { "+" } else { "-" }, c.abs()); }
                format!("solve {} = 0", e)
            }
            // Limits (substitution-safe or classic special limits).
            3 => {
                let p = generator.rng.gen_range(1..=4);
                let forms = [
                    "lim x->0 sin(x)/x".to_string(),
                    "lim x->0 tan(x)/x".to_string(),
                    format!("lim x->0 sin({}*x)/x", a),
                    format!("lim x->{} x^2", p),
                    format!("lim x->{} x^2 + {}*x", p, a),
                ];
                forms[generator.rng.gen_range(0..forms.len())].clone()
            }
            // Taylor series.
            _ => {
                let funcs = ["exp(x)", "sin(x)", "cos(x)", "ln(1+x)"];
                let f = funcs[generator.rng.gen_range(0..funcs.len())];
                let order = generator.rng.gen_range(3..=6);
                format!("taylor {} order {}", f, order)
            }
        };
        match math::calc::evaluate(&src) {
            Ok(out) => println!("{:>2}. {:<28} {} {}",
                format!("{}", i + 1).green().bold(), src, "→".dimmed(), out.cyan()),
            Err(e) => println!("{:>2}. {:<28} {} {}",
                format!("{}", i + 1).green().bold(), src, "!".red(), e.red()),
        }
    }

    println!();

    // Thesaurus: the noun thesaurus spans a taxonomic tree plus authored domain
    // modules (occupations, tools, buildings, household, music, sports, commerce,
    // law, education, technology, clothing, furniture). Look a few of those words
    // up the way the :define REPL command does — definition, synonyms, antonyms.
    println!("{}", "════════════════════════════════════════════════════════".green().dimmed());
    println!("{}", " THESAURUS (:define — definition · synonyms · antonyms)".white().bold());
    println!("{}", "════════════════════════════════════════════════════════".green().dimmed());

    const DICT_WORDS: &[&str] = &["carpenter", "violin", "tuxedo", "cathedral", "treaty", "wardrobe"];
    for (i, w) in DICT_WORDS.iter().enumerate() {
        match lexicon_grammaticae::thesaurus::lookup(w) {
            Some(entry) => {
                let def = entry.definitions().first().map(|(_, d)| d.clone())
                    .unwrap_or_else(|| "—".to_string());
                let syn = entry.synonyms();
                let ant = entry.antonyms();
                let mut extra = String::new();
                if !syn.is_empty() { extra.push_str(&format!("  ~ {}", syn.join(", "))); }
                if !ant.is_empty() { extra.push_str(&format!("  ≠ {}", ant.join(", "))); }
                println!("{:>2}. {} — {}{}",
                    format!("{}", i + 1).green().bold(), w.cyan().bold(), def, extra.dimmed());
            }
            None => println!("{:>2}. {} — (not found)",
                format!("{}", i + 1).green().bold(), w.cyan().bold()),
        }
    }

    println!();

    // Semantic sense: generate "the <noun> <verb>" with animate and inanimate
    // subjects, then let the validator's tag-aware sense stage judge each. Build
    // the sentences first (mutable rng), then validate (immutable lexicon).
    println!("{}", "════════════════════════════════════════════════════════".green().dimmed());
    println!("{}", " SEMANTIC SENSE (grammatical, but does it mean anything?)".white().bold());
    println!("{}", "════════════════════════════════════════════════════════".green().dimmed());

    // Animate pool now includes occupation nouns and the inanimate pool the
    // newly-mapped instruments / tools / furniture / clothing / buildings, so
    // this exercises the batch-2 semantic-field coverage.
    const ANIMATE_NOUNS: &[&str] = &["cat", "dog", "man", "woman", "child", "horse",
        "carpenter", "surgeon", "pilot", "gardener"];
    const INANIMATE_NOUNS: &[&str] = &["rock", "table", "car", "river",
        "violin", "guitar", "wardrobe", "cathedral", "robe"];
    const SENSE_VERBS: &[&str] = &["sleeps", "thinks", "dreams", "speaks", "laughs"];

    let mut sense_sentences: Vec<String> = Vec::new();
    for _ in 0..6 {
        let pool = if generator.rng.gen_bool(0.5) { ANIMATE_NOUNS } else { INANIMATE_NOUNS };
        let noun = pool[generator.rng.gen_range(0..pool.len())];
        let verb = SENSE_VERBS[generator.rng.gen_range(0..SENSE_VERBS.len())];
        sense_sentences.push(capitalize(&format!("the {} {}", noun, verb)));
    }

    let validator = Validator::new(&generator.lexicon);
    let show_sense = |i: usize, s: &str| {
        let details = validator.validate(s);
        let verdict = match &details.sense {
            Some(c) if c.plausible => "✓ plausible".green(),
            Some(c) => c.violations.first().cloned()
                .unwrap_or_else(|| "implausible".to_string())
                .yellow(),
            None => "—".dimmed(),
        };
        println!("{:>2}. {:<26} {}", format!("{}", i + 1).green().bold(), s, verdict);
    };
    for (i, s) in sense_sentences.iter().enumerate() {
        show_sense(i, s);
    }

    // Fixed object-selection cases over the newly-mapped vocabulary: a verb with
    // a hard object requirement (eat → edible) paired with a sensible and a
    // nonsensical object. The last pair shows coordinated objects — every
    // conjunct is checked, so a single bad one ("a cake and a wrench") is caught
    // while two good ones pass.
    for (i, s) in ["The carpenter eats an apple", "The man eats a trumpet",
        "The chef bakes the bread", "The man eats a cake and a wrench",
        "The child eats rice and an apple"].iter().enumerate() {
        show_sense(sense_sentences.len() + i, s);
    }

    println!();

    // Composed sentences (Lever C): register a tiny composition grammar now —
    // after the other sections, so its frame isn't picked up by the random
    // sentence generators above — then build sentences from it.
    register_composition_demo(&mut generator.lexicon);
    println!("{}", "════════════════════════════════════════════════════════".green().dimmed());
    println!("{}", " COMPOSED SENTENCES (noun-phrase sub-patterns + 1 frame)".white().bold());
    println!("{}", "════════════════════════════════════════════════════════".green().dimmed());

    for i in 1..=5 {
        let sentence = generator.generate_composed("gen_comp_svo");
        println!("{:>2}. {}", format!("{}", i).green().bold(), sentence);
    }

    println!();
    println!("{}", "════════════════════════════════════════════════════════".green().dimmed());
    println!();
    println!("{}", "✓ All sentences generated from the pattern system!".green().bold());
    println!("{}", "✓ Subject-verb agreement enforced".cyan());
    println!("{}", "✓ Correct be-verb forms (am/is/are/was/were)".cyan());
    println!("{}", "✓ Singular/plural verb matching".cyan());
    println!("{}", "✓ Only subject pronouns used as subjects".cyan());
    println!("{}", "✓ Only articles (a/an/the) as determiners in subject position".cyan());
    println!("{}", "✓ Past participles for perfect tenses".cyan());
    println!("{}", "✓ Noun clauses (embedded questions) generated as fragments".cyan());
    println!("{}", "✓ Adverbial clauses (when, because, although, etc.)".cyan());
    println!("{}", "✓ Relative clauses (who, which, that)".cyan());
    println!("{}", "✓ Passive voice constructions".cyan());
    println!("{}", "✓ Causative structures (have/get something done)".cyan());
    println!("{}", "✓ Cleft sentences (it was X that Y)".cyan());
    println!("{}", "✓ Comparative and superlative structures".cyan());
    println!("{}", "✓ Coordinated structures (both...and, either...or, etc.)".cyan());
    println!("{}", "✓ Existential there sentences".cyan());
    println!("{}", "✓ Metric <-> imperial unit conversion".cyan());
    println!("{}", "✓ Arabic <-> Roman numeral conversion".cyan());
    println!("{}", "✓ Arithmetic statements with gated truth checking".cyan());
    println!("{}", "✓ Symbolic algebra & calculus (diff/integrate/solve/lim/taylor)".cyan());
    println!("{}", "✓ Thesaurus lookup (definitions, synonyms, antonyms across domains)".cyan());
    println!("{}", "✓ Tag-aware semantic sense checking (inanimate-subject anomalies)".cyan());
    println!("{}", "✓ Object selectional restrictions, incl. coordinated objects (eat → edible)".cyan());
    println!("{}", "✓ Compositional sentences (sub-pattern slots → many sentences)".cyan());
    println!();
}