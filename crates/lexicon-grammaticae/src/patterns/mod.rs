// patterns/mod.rs - Pattern coordinator

mod fragments;
mod copular;
mod proper_noun;
mod corpus_gaps;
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
mod embedded_questions;
mod pseudo_cleft;
mod additive_responses;
mod semi_modals;
mod relative_clauses_expanded;
mod temporal_clauses_expanded;
mod conditional_extended;
mod exclamative;
mod gerund_subject;
mod perception_causative;
mod there_quantified;
mod comparative_than;
mod infinitive_subject;
mod negative_inversion;
mod that_complement;
mod object_complement;
mod fronted_adverbial;
mod inverted_conditional;
mod correlative_conjunction;
mod purpose_infinitive;
mod for_to_infinitive;
mod phrasal_prepositional;
mod reduced_relative;
mod imperative_expanded;
mod discourse_connective;
mod emphatic_do;
mod comparative_correlative;
mod reverse_pseudo_cleft;
mod as_clauses;
mod so_that_result;
mod wh_ever_clauses;
mod prepositional_dative;
mod get_passive;
mod need_want_gerund;
mod locative_inversion;
mod whether_clauses;
mod enough_too_infinitive;
mod preposition_gerund;
mod raising_verbs;
mod ecm_raising;
mod tough_movement;
mod one_of_superlative;
mod concessive_fronted;
mod as_if_clause;
mod free_relative_subject;
mod comparative_than_clause;
mod multiplicative_comparison;
mod tag_question;
mod additive_so_neither;
mod not_only_but_also;
mod far_instead_gerund;
mod in_case_clause;
mod given_that_clause;
mod all_cleft;
mod modal_idiom;
mod be_used_to_gerund;
mod be_about_to;
mod quantifier_float;
mod purpose_final_infinitive;
mod measure_duration;
mod existential_relative;
mod existential_indefinite;
mod aspectual_phasal_noun;
mod adjective_that_clause;
mod let_us_imperative;
mod imperative_coordination;
mod imperative_infinitive;
mod degree_inversion;
mod comparative_the_the;
mod reciprocal_resultative;
mod verb_that_clause_expanded;
mod embedded_wh_expanded;
mod embedded_wh_crossed;
mod log_august;
mod log_august2;
mod due_owing_to;
mod temporal_nominal_relative;
mod now_that_clause;
mod as_long_as_clause;
mod whereas_contrast;
mod pseudo_coordination;
mod would_rather_than;
mod no_use_point_gerund;
mod rather_than_verb;
mod as_well_as_coord;
mod with_absolute;
mod however_adj_clause;
mod provided_that_clause;
mod so_as_to_infinitive;
mod be_to_future;
mod middle_voice;
mod cognate_object;
mod in_order_that;

// NEW MODULES - Seventh wave additions
mod double_comparatives;
mod have_got;
mod conversational_hedges;
mod far_way_comparative;

// NEW MODULES - Eighth wave additions (log/probe-discovered gaps)
mod passive_ditransitive;
mod passive_naming;
mod passive_raising;
mod object_extraposition;
mod fact_that_subject;
mod participial_adverbial;
mod ing_subordinator;
mod complex_subordinator_noun;
mod negative_adverbial_inversion;
mod alternative_question;
mod each_of_partitive;
mod comparative_idioms;
mod many_a_singular;
mod serial_verb_motion;
mod optative_formula;
mod subjunctive_formulas;
mod no_matter_wh;
mod minor_interrogatives;
mod as_for_topic;
mod not_that_clause;
mod absolute_extended;
mod concessive_formula;
mod had_best;
mod view_to_gerund;
mod exclamatory_inversion;

// Ninth wave - residual probe gaps (declarative questions, semi-modal dare,
// object topicalization, gapping coordination)
mod declarative_question;
mod dare_semimodal;
mod topicalization;
mod gapping_ellipsis;

// Tenth wave - noun-phrase modifier coverage (PP postmodifiers, stacked
// adjectives, fronted PPs, coordinated subjects, intensified adjectives).
mod np_pp_postmodifier;
mod stacked_adjectives;
mod np_pp_transitive;
mod fronted_pp_clause;
mod coordinated_subjects;
mod intensified_adjective;
mod object_modifiers;
mod np_modifier_extras;

mod noun_phrase;
mod clause_coordination;
mod clause_expansion;
mod extended_clause_frames;
mod clause_frames_extended2;
mod clause_frames_extended3;
mod polar_copula;
mod compass_questions;
pub(crate) mod social_questions;
mod perfect_statements;
mod negated_statements;
mod clause_frames_extended4;
mod clause_frames_extended5;
mod clause_frames_extended6;
mod clause_frames_extended7;
mod colloquial_frames;

// Advanced, higher-complexity patterns - isolated tree, loaded additively last.
mod advanced;
mod log_gaps;
mod prose_frames;
mod prose_copular;
mod prose_dates;
mod prose_coord;
mod prose_extra;
mod prose_ditransitive;
mod prose_objcomp;
mod prose_predicative;
mod gap_closers;
mod gap_closers2;
mod predicate_complements;
mod wh_infinitive_complements;
mod copular_proper_predicates;
mod possessive_proper_predicates;
mod wh_subject_questions;
mod heading_fragments;

use crate::lexicon::{Lexicon, WordType, Slot, PatternPurpose};

pub fn init_patterns(lexicon: &mut Lexicon) {
    lexicon.patterns.clear();
    
    // Load all pattern modules
    // The noun-phrase inventory, registered before anything composes it.
    noun_phrase::load(lexicon);
    fragments::load(lexicon);
    copular::load(lexicon);
    proper_noun::load(lexicon);
    corpus_gaps::load(lexicon);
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
    complex::fix_conditional_patterns(lexicon);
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
    embedded_questions::load(lexicon);
    pseudo_cleft::load(lexicon);
    additive_responses::load(lexicon);
    semi_modals::load(lexicon);
    relative_clauses_expanded::load(lexicon);
    temporal_clauses_expanded::load(lexicon);
    conditional_extended::load(lexicon);
    exclamative::load(lexicon);
    gerund_subject::load(lexicon);
    perception_causative::load(lexicon);
    there_quantified::load(lexicon);
    comparative_than::load(lexicon);
    infinitive_subject::load(lexicon);
    negative_inversion::load(lexicon);
    that_complement::load(lexicon);
    object_complement::load(lexicon);
    fronted_adverbial::load(lexicon);
    inverted_conditional::load(lexicon);
    correlative_conjunction::load(lexicon);
    purpose_infinitive::load(lexicon);
    for_to_infinitive::load(lexicon);
    phrasal_prepositional::load(lexicon);
    reduced_relative::load(lexicon);
    imperative_expanded::load(lexicon);
    discourse_connective::load(lexicon);
    emphatic_do::load(lexicon);
    comparative_correlative::load(lexicon);
    reverse_pseudo_cleft::load(lexicon);
    as_clauses::load(lexicon);
    so_that_result::load(lexicon);
    wh_ever_clauses::load(lexicon);
    prepositional_dative::load(lexicon);
    get_passive::load(lexicon);
    need_want_gerund::load(lexicon);
    locative_inversion::load(lexicon);
    whether_clauses::load(lexicon);
    enough_too_infinitive::load(lexicon);
    preposition_gerund::load(lexicon);
    raising_verbs::load(lexicon);
    ecm_raising::load(lexicon);
    tough_movement::load(lexicon);
    one_of_superlative::load(lexicon);
    concessive_fronted::load(lexicon);
    as_if_clause::load(lexicon);
    free_relative_subject::load(lexicon);
    comparative_than_clause::load(lexicon);
    multiplicative_comparison::load(lexicon);
    tag_question::load(lexicon);
    additive_so_neither::load(lexicon);
    not_only_but_also::load(lexicon);
    far_instead_gerund::load(lexicon);
    in_case_clause::load(lexicon);
    given_that_clause::load(lexicon);
    all_cleft::load(lexicon);
    modal_idiom::load(lexicon);
    be_used_to_gerund::load(lexicon);
    be_about_to::load(lexicon);
    quantifier_float::load(lexicon);
    purpose_final_infinitive::load(lexicon);
    measure_duration::load(lexicon);
    existential_relative::load(lexicon);
    existential_indefinite::load(lexicon);
    aspectual_phasal_noun::load(lexicon);
    adjective_that_clause::load(lexicon);
    let_us_imperative::load(lexicon);
    imperative_coordination::load(lexicon);
    imperative_infinitive::load(lexicon);
    degree_inversion::load(lexicon);
    comparative_the_the::load(lexicon);
    reciprocal_resultative::load(lexicon);
    verb_that_clause_expanded::load(lexicon);
    embedded_wh_expanded::load(lexicon);
    embedded_wh_crossed::load(lexicon);
    log_august::load(lexicon);
    log_august2::load(lexicon);
    due_owing_to::load(lexicon);
    temporal_nominal_relative::load(lexicon);
    now_that_clause::load(lexicon);
    as_long_as_clause::load(lexicon);
    whereas_contrast::load(lexicon);
    pseudo_coordination::load(lexicon);
    would_rather_than::load(lexicon);
    no_use_point_gerund::load(lexicon);
    rather_than_verb::load(lexicon);
    as_well_as_coord::load(lexicon);
    with_absolute::load(lexicon);
    however_adj_clause::load(lexicon);
    provided_that_clause::load(lexicon);
    so_as_to_infinitive::load(lexicon);
    be_to_future::load(lexicon);
    middle_voice::load(lexicon);
    cognate_object::load(lexicon);
    in_order_that::load(lexicon);

    // Seventh wave - conversational and colloquial patterns
    double_comparatives::load(lexicon);
    have_got::load(lexicon);
    conversational_hedges::load(lexicon);
    far_way_comparative::load(lexicon);

    // Eighth wave - log/probe-discovered gaps
    passive_ditransitive::load(lexicon);
    passive_naming::load(lexicon);
    passive_raising::load(lexicon);
    object_extraposition::load(lexicon);
    fact_that_subject::load(lexicon);
    participial_adverbial::load(lexicon);
    ing_subordinator::load(lexicon);
    complex_subordinator_noun::load(lexicon);
    negative_adverbial_inversion::load(lexicon);
    alternative_question::load(lexicon);
    each_of_partitive::load(lexicon);
    comparative_idioms::load(lexicon);
    many_a_singular::load(lexicon);
    serial_verb_motion::load(lexicon);
    optative_formula::load(lexicon);
    subjunctive_formulas::load(lexicon);
    no_matter_wh::load(lexicon);
    minor_interrogatives::load(lexicon);
    as_for_topic::load(lexicon);
    not_that_clause::load(lexicon);
    absolute_extended::load(lexicon);
    concessive_formula::load(lexicon);
    had_best::load(lexicon);
    view_to_gerund::load(lexicon);
    exclamatory_inversion::load(lexicon);

    // Ninth wave - residual probe gaps
    declarative_question::load(lexicon);
    dare_semimodal::load(lexicon);
    topicalization::load(lexicon);
    gapping_ellipsis::load(lexicon);

    // Tenth wave - noun-phrase modifier coverage.
    np_pp_postmodifier::load(lexicon);
    stacked_adjectives::load(lexicon);
    np_pp_transitive::load(lexicon);
    fronted_pp_clause::load(lexicon);
    coordinated_subjects::load(lexicon);
    intensified_adjective::load(lexicon);
    object_modifiers::load(lexicon);
    np_modifier_extras::load(lexicon);

    clause_coordination::load(lexicon);
    clause_expansion::load(lexicon);

    // Eleventh wave - systematic past-tense / pronoun-subject / possessive /
    // numeral-subject clause frames, distinct from the clx_* set.
    extended_clause_frames::load(lexicon);

    // Twelfth wave - second systematic generator: more subjects/predicates, an
    // optional fronted adverb, and trailing PP adjuncts.
    clause_frames_extended2::load(lexicon);

    // Thirteenth wave - post-verbal gap shapes (trailing adverb after object,
    // modifier-bearing / plural prepositional phrases, numeral+adjective
    // objects) the eleventh/twelfth waves never enumerated.
    clause_frames_extended3::load(lexicon);
    polar_copula::load(lexicon);
    compass_questions::load(lexicon);
    social_questions::load(lexicon);
    perfect_statements::load(lexicon);
    negated_statements::load(lexicon);

    // Fourteenth wave - predicate-internal and clause-combining shapes:
    // infinitive complements, object complements, coordinated verb phrases,
    // passive-with-agent, modal+passive, and trailing subordinate clauses.
    clause_frames_extended4::load(lexicon);

    // Fifteenth wave - relative-clause-modified subject and object noun phrases,
    // a dimension the earlier systematic waves never used (subject-gap relatives).
    clause_frames_extended5::load(lexicon);
    clause_frames_extended6::load(lexicon);
    clause_frames_extended7::load(lexicon);
    colloquial_frames::load(lexicon);

    // Advanced multi-clause frames, additive on top of the core catalogue.
    advanced::load(lexicon);

    // Gaps recovered from validation logs (real sentences the engine rejected).
    log_gaps::load(lexicon);

    // Subject + transitive verb + object + prepositional adjunct (prose frames).
    prose_frames::load(lexicon);

    // Copular subject + be + prepositional complement ("he was in his thirties").
    prose_copular::load(lexicon);

    // Clauses with date/place adjuncts ("he died on June 15 1897 in Boston").
    prose_dates::load(lexicon);

    // Clauses with a coordinated object ("he studied law and medicine").
    prose_coord::load(lexicon);

    // NP-fragment titles, measure predicates, coordinated passives, two-PP frames.
    prose_extra::load(lexicon);

    // Double-object (ditransitive) clauses: "gave women the vote".
    prose_ditransitive::load(lexicon);

    // Object-complement clauses: "the people elected him president".
    prose_objcomp::load(lexicon);

    // Predicate-nominal copular with post-copula adverb / trailing PP:
    // "Douglass was also a committed advocate for women's rights".
    prose_predicative::load(lexicon);

    // Gap battery closers (examples/probe_wave.rs): vocatives, determiner-wh
    // subject questions, wh measure questions, negative-inversion openers,
    // polite frames, fixed minor clauses.
    gap_closers::load(lexicon);
    gap_closers2::load(lexicon);
    // Composite predicate complements: coordinated predicate adjectives with
    // their own PPs, copula + participle + to-infinitive, partitive subjects.
    predicate_complements::load(lexicon);
    // "know how to <VP>" where the infinitive takes its own complement.
    wh_infinitive_complements::load(lexicon);
    // Possessive subject + copula + proper-noun predicate ("my mother's name is X").
    possessive_proper_predicates::load(lexicon);
    copular_proper_predicates::load(lexicon);
    wh_subject_questions::load(lexicon);

    // Log-mined heading/NP fragments (coordinated bare nouns, gerund titles,
    // noun compounds, imperative+adverb) + the modal-phrasal sentence shape
    // ("We cannot turn back").
    heading_fragments::load(lexicon);

    // Forty-odd modules author patterns as nested loops over overlapping
    // tables, and nothing ever checked. One sweep at the end, where every
    // module has had its say and `fix_conditional_patterns` has finished
    // rewriting purposes in place, removes every shape a matcher could never
    // have reached. See `Lexicon::dedup_patterns`.
    let dropped = lexicon.dedup_patterns();
    if dropped > 0 {
        println!("   ✓ Dropped {dropped} duplicate pattern(s)");
    }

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