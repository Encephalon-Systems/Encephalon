// patterns/mod.rs - Pattern coordinator

mod fragments;
mod copular;
mod negation;
mod questions;
mod progressive;
mod transitive;
mod passive;
mod complex;
mod possessive;
mod existential;
mod imperative;
mod comparative;
mod medical;
mod numbers;
mod numbers_extended;
mod relative_clauses;
mod cleft;
mod ellipsis;
mod exclamations;
mod correlative;
mod appositive;
mod parenthetical;
mod interjections;
mod errors;
mod adverbs;
mod quantity;
mod causative;
mod future_perfect;
mod past_perfect_continuous;
mod reported_speech;
mod gerund_infinitive;
mod clauses;
mod compound_sentences;
mod participle_phrases;
mod conditional_expanded;
mod parallelism;
mod emphasis;
mod subjunctive;
mod phrasal_verbs;
mod idioms;
mod fixed_expressions;
mod quasi_modals;
mod contractions;
mod collocations;
mod preposition_stranding;
mod hedging;
mod intensifiers;
mod formulaic_language;
mod redundancy;
mod corpus_ngrams;
mod abbreviations;
mod adverbial_clauses;
mod nominal_clauses;
mod causative_expanded;
mod cleft_expanded;
mod passive_expanded;
mod inversion;
mod comparatives_expanded;
mod verb_patterns;
mod prepositional_phrases;
mod coordinated_structures;
mod ellipsis_expanded;
mod existential_expanded;
mod comparatives_proportional;
mod gerund_infinitive_expanded;
mod modal_perfect;
mod quantifiers_expanded;
mod appended_clauses;
mod discourse_markers;
mod sentence_extensions;
mod negation_extended;
mod ditransitive;
mod verb_complementation;
mod light_verb;
mod wish_preference;
mod frequency_temporal;
mod prepositional_verbs;
mod it_extraposition;
mod degree_result;
mod stative_mental;
mod adjective_complementation;
mod spatial_motion;
mod subordinate_expanded;
mod comparison_equative;
mod reflexive_emphatic;
mod partitive;
mod existential_modal;
mod measure_predicates;
mod compound_predicates;
mod aspectual_phase;
mod future_habitual;
mod clause_expansion;

use crate::lexicon::{Lexicon, WordType, Slot, PatternPurpose};

pub fn init_patterns(lexicon: &mut Lexicon) {
    lexicon.patterns.clear();
    
    // Load all pattern modules
    fragments::load(lexicon);
    copular::load(lexicon);
    negation::load(lexicon);
    questions::load(lexicon);
    progressive::load(lexicon);
    transitive::load(lexicon);
    passive::load(lexicon);
    complex::load(lexicon);
    possessive::load(lexicon);
    existential::load(lexicon);
    imperative::load(lexicon);
    comparative::load(lexicon);
    medical::load(lexicon);
    numbers::load(lexicon);
    numbers_extended::load(lexicon);
    relative_clauses::load(lexicon);
    cleft::load(lexicon);
    ellipsis::load(lexicon);
    exclamations::load(lexicon);
    correlative::load(lexicon);
    appositive::load(lexicon);
    parenthetical::load(lexicon);
    interjections::load(lexicon);
    errors::load(lexicon);
    adverbs::load(lexicon);
    quantity::load(lexicon);
    causative::load(lexicon);
    future_perfect::load(lexicon);
    past_perfect_continuous::load(lexicon);
    reported_speech::load(lexicon);
    gerund_infinitive::load(lexicon);
    clauses::load(lexicon);
    compound_sentences::load(lexicon);
    participle_phrases::load(lexicon);
    conditional_expanded::load(lexicon);
    parallelism::load(lexicon);
    emphasis::load(lexicon);
    subjunctive::load(lexicon);
    phrasal_verbs::load(lexicon);
    idioms::load(lexicon);
    fixed_expressions::load(lexicon);
    quasi_modals::load(lexicon);
    contractions::load(lexicon);
    collocations::load(lexicon);
    preposition_stranding::load(lexicon);
    hedging::load(lexicon);
    intensifiers::load(lexicon);
    formulaic_language::load(lexicon);
    redundancy::load(lexicon);
    corpus_ngrams::load(lexicon);
    abbreviations::load(lexicon);
    adverbial_clauses::load(lexicon);
    nominal_clauses::load(lexicon);
    complex::fix_conditional_patterns(lexicon); // Fix conditional patterns to be Fragments
    causative_expanded::load(lexicon);
    cleft_expanded::load(lexicon);
    passive_expanded::load(lexicon);
    inversion::load(lexicon);
    comparatives_expanded::load(lexicon);
    verb_patterns::load(lexicon);
    prepositional_phrases::load(lexicon);
    coordinated_structures::load(lexicon);
    ellipsis_expanded::load(lexicon);
    existential_expanded::load(lexicon);
    comparatives_proportional::load(lexicon);
    gerund_infinitive_expanded::load(lexicon);
    modal_perfect::load(lexicon);
    quantifiers_expanded::load(lexicon);
    appended_clauses::load(lexicon);
    discourse_markers::load(lexicon);
    sentence_extensions::load(lexicon);
    negation_extended::load(lexicon);
    ditransitive::load(lexicon);
    verb_complementation::load(lexicon);
    light_verb::load(lexicon);
    wish_preference::load(lexicon);
    frequency_temporal::load(lexicon);
    prepositional_verbs::load(lexicon);
    it_extraposition::load(lexicon);
    degree_result::load(lexicon);
    stative_mental::load(lexicon);
    adjective_complementation::load(lexicon);
    spatial_motion::load(lexicon);
    subordinate_expanded::load(lexicon);
    comparison_equative::load(lexicon);
    reflexive_emphatic::load(lexicon);
    partitive::load(lexicon);
    existential_modal::load(lexicon);
    measure_predicates::load(lexicon);
    compound_predicates::load(lexicon);
    aspectual_phase::load(lexicon);
    future_habitual::load(lexicon);

    // Runs last: systematic clause frames that top the count up to a round number.
    clause_expansion::load(lexicon);

    println!("✓ Loaded {} patterns", lexicon.patterns.len());
}

pub fn show_patterns(lexicon: &crate::lexicon::Lexicon) {
    use colored::Colorize;
    
    println!("========================================");
    println!("PATTERNS ({} total)", lexicon.patterns.len());
    println!("========================================");
    
    let mut categories: std::collections::HashMap<String, Vec<&crate::lexicon::Pattern>> = std::collections::HashMap::new();
    
    for pattern in &lexicon.patterns {
        let category = pattern.name.split('_').next().unwrap_or("other").to_string();
        categories.entry(category).or_insert_with(Vec::new).push(pattern);
    }
    
    let mut sorted_categories: Vec<&String> = categories.keys().collect();
    sorted_categories.sort();
    
    for category in sorted_categories {
        if let Some(patterns) = categories.get(category) {
            println!("\n{}:", category.to_uppercase().cyan().bold());
            for pattern in patterns {
                let slot_str: Vec<String> = pattern.slots.iter().map(|s| {
                    let t = format!("{:?}", s.word_type);
                    if s.optional { format!("[{}?]", t) } else { t }
                }).collect();
                let purpose_marker = match pattern.purpose {
                    PatternPurpose::Fragment => " [FRAGMENT]".yellow(),
                    PatternPurpose::Question => " [QUESTION]".green(),
                    PatternPurpose::Negative => " [NEGATIVE]".red(),
                    PatternPurpose::ValidFragment => " [VALID FRAGMENT]".green(),
                    PatternPurpose::EchoQuestion => " [ECHO]".cyan(),
                    _ => "".normal(),
                };
                println!("  • {}{}: {}", pattern.name, purpose_marker, slot_str.join(" "));
            }
        }
    }
    
    println!("\n{}", "💡 AGREEMENT RULES".bold());
    println!("   • I + am");
    println!("   • He/She/It + is");
    println!("   • You/We/They + are");
    println!("   • This/That + is");
    println!("   • These/Those + are");
    println!("   • Singular noun + is/was");
    println!("   • Plural noun + are/were");
    println!("   • I/He/She/It + was");
    println!("   • You/We/They + were");
    println!("   • Did + subject (short question)");
    println!("   • Did + subject + base verb (past questions)");
    println!("   • Subject + did + base verb (past with auxiliary)");
    println!("   • NOT negation: Subject + be + not, Subject + do/does + not");
    println!("   • Modal verbs (can, will, etc.) + base form for all subjects");
    println!("   • Imperatives: verb first (no subject)");
    println!("   • Existential: there + is/are + noun phrase");
    println!("   • Fragments: bare nouns, noun phrases, bare pronouns accepted");
    println!("   • Progressive: be + VerbIng for ongoing actions");
    println!("   • Passive: be + past participle");
    println!("   • Infinitives: to + base verb");
    println!("   • Gerunds: VerbIng as noun");
    println!("   • Conditionals: if... then...");
    println!("   • Causative: have/get + object + past participle");
    println!("   • Future perfect: will have + past participle");
    println!("   • Past perfect continuous: had been + verb-ing");
    println!("   • Reported speech: said/told + (that) + clause");
    println!("   • Gerunds/Infinitives: verb + ing / to + verb");
    println!("   • Adverbial clauses: when, while, because, although, etc.");
    println!("   • Compound sentences: and, but, or, so, for");
    println!("   • Participle phrases: -ing and -ed phrases");
    println!("   • Phrasal verbs: verb + particle");
    println!("   • Idioms and fixed expressions");
    println!("   • Quasi-modals: used to, going to, supposed to");
    println!("   • Contractions: 'm, 're, 's, 've, 'll, 'd, n't");
    println!("   • Collocations: common word pairings");
    println!("   • Preposition stranding: Who did you talk to?");
    println!("   • Hedging: perhaps, maybe, I think");
    println!("   • Intensifiers: very, extremely, absolutely");
    println!("   • Formulaic language: How do you do? See you later");
    println!("   • Redundancy: again and again, more and more");
    println!("   • Corpus n-grams: common word sequences");
    println!("   • Abbreviations: e.g., i.e., etc., a.m., p.m.");
    println!();
}

// Helper functions for pattern modules
pub fn r(t: WordType) -> Slot { Slot::req(t) }
pub fn o(t: WordType) -> Slot { Slot::opt(t) }