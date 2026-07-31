// patterns/transitive.rs - Subject-Verb-Object patterns
// FIXED: All transitive patterns REQUIRE an object (no optional objects)
// FIXED: Proper subject-verb agreement
// FIXED: No multiple verbs in sequence

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::{r, o};

pub fn load(lexicon: &mut Lexicon) {
    // =====================================================
    // TRANSITIVE PATTERNS - ALL REQUIRE OBJECTS
    // No optional objects - objects are REQUIRED
    // =====================================================
    
    // Pronoun subject + verb + noun object (with determiner)
    lexicon.add_pattern_with_purpose("trans_pronoun_verbpl_det_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), 
        r(WordType::Determiner), r(WordType::NounSg)
    ], PatternPurpose::Sentence);
    
    // 3rd person pronoun + singular verb + noun object (with determiner)
    lexicon.add_pattern_with_purpose("trans_sg3_verbsg_det_noun", vec![
        r(WordType::PronounSg3), r(WordType::VerbSg), 
        r(WordType::Determiner), r(WordType::NounSg)
    ], PatternPurpose::Sentence);
    
    // Determiner + noun subject + verb + object (with determiner)
    lexicon.add_pattern_with_purpose("trans_det_noun_sg_verbsg_det_noun", vec![
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbSg),
        r(WordType::Determiner), r(WordType::NounSg)
    ], PatternPurpose::Sentence);
    
    lexicon.add_pattern_with_purpose("trans_det_noun_pl_verbpl_det_noun", vec![
        r(WordType::Determiner), r(WordType::NounPl), r(WordType::VerbPl),
        r(WordType::Determiner), r(WordType::NounSg)
    ], PatternPurpose::Sentence);
    
    // Pronoun subject + verb + pronoun object
    lexicon.add_pattern_with_purpose("trans_pronoun_verbpl_pronoun", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::PronounObj)
    ], PatternPurpose::Sentence);
    
    lexicon.add_pattern_with_purpose("trans_sg3_verbsg_pronoun", vec![
        r(WordType::PronounSg3), r(WordType::VerbSg), r(WordType::PronounObj)
    ], PatternPurpose::Sentence);

    // =====================================================
    // SUBJECT PRONOUN + SINGULAR VERB + OBJECT
    // he/she/it resolve to PronounSubj, so they need VerbSg variants of the
    // PronounSubj patterns. Subject-verb agreement in match_slots still rejects
    // "I/you/we/they + VerbSg", so only 3rd-person-singular subjects match here.
    // "She eats the apple." / "He likes her." / "It needs a battery."
    // =====================================================

    lexicon.add_pattern_with_purpose("trans_pronoun_verbsg_det_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbSg),
        r(WordType::Determiner), r(WordType::NounSg)
    ], PatternPurpose::Sentence);

    lexicon.add_pattern_with_purpose("trans_pronoun_verbsg_pronoun", vec![
        r(WordType::PronounSubj), r(WordType::VerbSg), r(WordType::PronounObj)
    ], PatternPurpose::Sentence);

    lexicon.add_pattern_with_purpose("trans_pronoun_verbsg_adv_det_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbSg), o(WordType::Adverb),
        r(WordType::Determiner), r(WordType::NounSg)
    ], PatternPurpose::Sentence);

    lexicon.add_pattern_with_purpose("trans_pronoun_verbsg_det_compound", vec![
        r(WordType::PronounSubj), r(WordType::VerbSg),
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::NounSg)
    ], PatternPurpose::Sentence);

    lexicon.add_pattern_with_purpose("ditrans_pronoun_verbsg_pronoun_det_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbSg), r(WordType::PronounObj),
        r(WordType::Determiner), r(WordType::NounSg)
    ], PatternPurpose::Sentence);

    lexicon.add_pattern_with_purpose("ditrans_pronoun_verbsg_det_noun_pronoun", vec![
        r(WordType::PronounSubj), r(WordType::VerbSg),
        r(WordType::Determiner), r(WordType::NounSg),
        r(WordType::PronounObj)
    ], PatternPurpose::Sentence);

    lexicon.add_pattern_with_purpose("prep_verb_pronoun_verbsg_prep_det_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbSg),
        r(WordType::Preposition), r(WordType::Determiner), r(WordType::NounSg)
    ], PatternPurpose::Sentence);

    // Past tense with object
    lexicon.add_pattern_with_purpose("trans_past_pronoun_verbpast_det_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), 
        r(WordType::Determiner), r(WordType::NounSg)
    ], PatternPurpose::Sentence);
    
    lexicon.add_pattern_with_purpose("trans_past_sg3_verbpast_det_noun", vec![
        r(WordType::PronounSg3), r(WordType::VerbPast), 
        r(WordType::Determiner), r(WordType::NounSg)
    ], PatternPurpose::Sentence);
    
    lexicon.add_pattern_with_purpose("trans_past_det_noun_sg_verbpast_det_noun", vec![
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbPast),
        r(WordType::Determiner), r(WordType::NounSg)
    ], PatternPurpose::Sentence);
    
    // With adverb between verb and object
    lexicon.add_pattern_with_purpose("trans_pronoun_verbpl_adv_det_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), o(WordType::Adverb),
        r(WordType::Determiner), r(WordType::NounSg)
    ], PatternPurpose::Sentence);
    
    // =====================================================
    // DITRANSITIVE (Subject + Verb + Object + Object)
    // Both objects are REQUIRED
    // =====================================================
    
    lexicon.add_pattern_with_purpose("ditrans_pronoun_verbpl_pronoun_det_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::PronounObj),
        r(WordType::Determiner), r(WordType::NounSg)
    ], PatternPurpose::Sentence);
    
    lexicon.add_pattern_with_purpose("ditrans_sg3_verbsg_pronoun_det_noun", vec![
        r(WordType::PronounSg3), r(WordType::VerbSg), r(WordType::PronounObj),
        r(WordType::Determiner), r(WordType::NounSg)
    ], PatternPurpose::Sentence);
    
    lexicon.add_pattern_with_purpose("ditrans_pronoun_verbpl_det_noun_pronoun", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), 
        r(WordType::Determiner), r(WordType::NounSg),
        r(WordType::PronounObj)
    ], PatternPurpose::Sentence);
    
    // =====================================================
    // PREPOSITIONAL VERBS (Subject + Verb + Preposition + Object)
    // =====================================================
    
    lexicon.add_pattern_with_purpose("prep_verb_pronoun_verbpl_prep_det_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl),
        r(WordType::Preposition), r(WordType::Determiner), r(WordType::NounSg)
    ], PatternPurpose::Sentence);
    
    lexicon.add_pattern_with_purpose("prep_verb_sg3_verbsg_prep_det_noun", vec![
        r(WordType::PronounSg3), r(WordType::VerbSg),
        r(WordType::Preposition), r(WordType::Determiner), r(WordType::NounSg)
    ], PatternPurpose::Sentence);
    
    // =====================================================
    // INTRANSITIVE + ADVERB (Subject + Verb + Adverb)
    // "She runs quickly."  "He sleeps soundly."  "They work hard."
    // =====================================================

    // PronounSubj + VerbSg + Adverb  ("She runs quickly.")
    lexicon.add_pattern_with_purpose("intrans_pro_verbsg_adv", vec![
        r(WordType::PronounSubj), r(WordType::VerbSg), r(WordType::Adverb)
    ], PatternPurpose::Sentence);

    // PronounSg3 + VerbSg + Adverb  (explicit 3rd-person form)
    lexicon.add_pattern_with_purpose("intrans_sg3_verbsg_adv", vec![
        r(WordType::PronounSg3), r(WordType::VerbSg), r(WordType::Adverb)
    ], PatternPurpose::Sentence);

    // PronounSubj + VerbPl + Adverb  ("I run quickly." / "They run quickly.")
    lexicon.add_pattern_with_purpose("intrans_pro_verbpl_adv", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Adverb)
    ], PatternPurpose::Sentence);

    // Det + NounSg + VerbSg + Adverb  ("The cat runs quickly.")
    lexicon.add_pattern_with_purpose("intrans_det_noun_sg_verbsg_adv", vec![
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbSg), r(WordType::Adverb)
    ], PatternPurpose::Sentence);

    // Det + NounPl + VerbPl + Adverb  ("The cats run quickly.")
    lexicon.add_pattern_with_purpose("intrans_det_noun_pl_verbpl_adv", vec![
        r(WordType::Determiner), r(WordType::NounPl), r(WordType::VerbPl), r(WordType::Adverb)
    ], PatternPurpose::Sentence);

    // =====================================================
    // COMPOUND-NOUN OBJECTS (noun + noun head)
    // "The dog chases the newspaper boy." / "She reads the police report."
    // The trailing object noun is the head; the preceding noun modifies it.
    // =====================================================

    // Det + NounSg + VerbSg + Det + NounSg + NounSg
    lexicon.add_pattern_with_purpose("trans_det_noun_sg_verbsg_det_compound", vec![
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbSg),
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::NounSg)
    ], PatternPurpose::Sentence);

    // Det + NounPl + VerbPl + Det + NounSg + NounSg
    lexicon.add_pattern_with_purpose("trans_det_noun_pl_verbpl_det_compound", vec![
        r(WordType::Determiner), r(WordType::NounPl), r(WordType::VerbPl),
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::NounSg)
    ], PatternPurpose::Sentence);

    // PronounSg3 + VerbSg + Det + NounSg + NounSg  ("She reads the police report.")
    lexicon.add_pattern_with_purpose("trans_sg3_verbsg_det_compound", vec![
        r(WordType::PronounSg3), r(WordType::VerbSg),
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::NounSg)
    ], PatternPurpose::Sentence);

    // PronounSubj + VerbPl + Det + NounSg + NounSg  ("They read the police report.")
    lexicon.add_pattern_with_purpose("trans_pronoun_verbpl_det_compound", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl),
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::NounSg)
    ], PatternPurpose::Sentence);

    // Past tense: Det + NounSg + VerbPast + Det + NounSg + NounSg
    lexicon.add_pattern_with_purpose("trans_past_det_noun_sg_verbpast_det_compound", vec![
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbPast),
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::NounSg)
    ], PatternPurpose::Sentence);

    // =====================================================
    // PRENOMINAL ADJECTIVES on noun-phrase subjects/objects
    // Up to two stacked adjectives ("the old man", "the quick brown fox").
    // Optional slots, so the zero-adjective case is covered too.
    // =====================================================

    // Det + Adj* + NounSg + VerbSg + Adverb  ("The old man walks slowly.")
    lexicon.add_pattern_with_purpose("intrans_det_adj_noun_sg_verbsg_adv", vec![
        r(WordType::Determiner), o(WordType::Adjective), o(WordType::Adjective),
        r(WordType::NounSg), r(WordType::VerbSg), r(WordType::Adverb)
    ], PatternPurpose::Sentence);

    // Det + Adj* + NounPl + VerbPl + Adverb  ("The little kids play quietly.")
    lexicon.add_pattern_with_purpose("intrans_det_adj_noun_pl_verbpl_adv", vec![
        r(WordType::Determiner), o(WordType::Adjective), o(WordType::Adjective),
        r(WordType::NounPl), r(WordType::VerbPl), r(WordType::Adverb)
    ], PatternPurpose::Sentence);

    // Det + Adj* + NounSg + VerbSg + Det + Adj* + NounSg
    // "The big dog chases the small cat."
    lexicon.add_pattern_with_purpose("trans_det_adj_noun_sg_verbsg_det_adj_noun", vec![
        r(WordType::Determiner), o(WordType::Adjective), o(WordType::Adjective), r(WordType::NounSg),
        r(WordType::VerbSg),
        r(WordType::Determiner), o(WordType::Adjective), o(WordType::Adjective), r(WordType::NounSg)
    ], PatternPurpose::Sentence);

    // Past tense: Det + Adj* + NounSg + VerbPast + Det + Adj* + NounSg
    // "The hungry fox caught a small rabbit."
    lexicon.add_pattern_with_purpose("trans_det_adj_noun_sg_verbpast_det_adj_noun", vec![
        r(WordType::Determiner), o(WordType::Adjective), o(WordType::Adjective), r(WordType::NounSg),
        r(WordType::VerbPast),
        r(WordType::Determiner), o(WordType::Adjective), o(WordType::Adjective), r(WordType::NounSg)
    ], PatternPurpose::Sentence);

    // =====================================================
    // DETERMINER-LESS SUBJECTS (generic plurals / mass nouns)
    // "Dogs run." / "Dogs run fast." / "Light travels fast." / "Water boils."
    // =====================================================

    // Trailing slot allows an adverb ("Dogs run quickly") or an adjective-tagged
    // manner word like "fast"/"hard" ("Dogs run fast").
    lexicon.add_pattern_with_purpose("bare_noun_pl_verbpl", vec![
        r(WordType::NounPl), r(WordType::VerbPl), o(WordType::Adverb), o(WordType::Adjective)
    ], PatternPurpose::Sentence);

    lexicon.add_pattern_with_purpose("bare_noun_sg_verbsg", vec![
        r(WordType::NounSg), r(WordType::VerbSg), o(WordType::Adverb), o(WordType::Adjective)
    ], PatternPurpose::Sentence);

    lexicon.add_pattern_with_purpose("bare_noun_pl_verbpl_det_noun", vec![
        r(WordType::NounPl), r(WordType::VerbPl),
        r(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg)
    ], PatternPurpose::Sentence);

    // =====================================================
    // COMPOUND-NOUN SUBJECTS ("the police report ...", "the newspaper boy ...")
    // A noun modifier before the subject head noun, with optional adjectives.
    // =====================================================

    // Declarative: Det + Adj* + NounSg(modifier) + NounSg(head) + VerbSg + (object)
    lexicon.add_pattern_with_purpose("trans_det_compound_subj_verbsg_det_noun", vec![
        r(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg), r(WordType::NounSg),
        r(WordType::VerbSg),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg)
    ], PatternPurpose::Sentence);

    // Passive: Det + NounSg(modifier) + NounSg(head) + VerbBe + VerbPast + (by-phrase)
    // "The police report was filed." / "The fire alarm was triggered by smoke."
    lexicon.add_pattern_with_purpose("passive_compound_subj", vec![
        r(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg), r(WordType::NounSg),
        r(WordType::VerbBe), r(WordType::VerbPast),
        o(WordType::Preposition), o(WordType::Determiner), o(WordType::NounSg)
    ], PatternPurpose::Sentence);
}