// src/decisions/agreement.rs - Subject-verb agreement rules

pub struct AgreementChecker;

impl AgreementChecker {
    pub fn new() -> Self {
        Self
    }
    
    /// Check if a subject is singular
    #[allow(dead_code)]
    pub fn is_singular_subject(&self, subject: &str) -> bool {
        let subj_lower = subject.to_lowercase();
        match subj_lower.as_str() {
            "he" | "she" | "it" => true,
            "i" | "you" | "we" | "they" => false,
            _ => {
                !subj_lower.ends_with('s') || subj_lower == "fish"
            }
        }
    }
    
    /// Get the correct be-verb form for a subject
    #[allow(dead_code)]
    pub fn get_be_verb(&self, subject: &str) -> &'static str {
        match subject.to_lowercase().as_str() {
            "i" => "am",
            "you" => "are",
            "he" | "she" | "it" => "is",
            "we" | "they" => "are",
            _ => {
                if subject.ends_with('s') && !subject.ends_with("fish") {
                    "are"
                } else {
                    "is"
                }
            }
        }
    }
}