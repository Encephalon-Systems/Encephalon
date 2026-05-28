// patterns/conditional.rs - Conditional patterns (if/then, unless, provided that, as long as)
// Includes: zero/first/second/third conditionals, wish/hope patterns, as if/as though

use crate::lexicon::{Lexicon, WordType};
use super::{r, o};

pub fn load(lexicon: &mut Lexicon) {
    // =====================================================
    // BASIC IF-CLAUSE + MAIN CLAUSE (present simple)
    // =====================================================
    
    lexicon.add_pattern_slots("cond_if_present_simple", vec![
        r(WordType::Conjunction),     // "if"
        r(WordType::PronounSubj),     // "you"
        r(WordType::VerbPl),          // "run"
        o(WordType::Adverb),          // "fast"
        o(WordType::Conjunction),     // "then"
        o(WordType::PronounSubj),     // "you"
        r(WordType::VerbPl),          // "win"
    ]);
    
    // if + noun + verb (singular)
    lexicon.add_pattern_slots("cond_if_noun_sg_verb", vec![
        r(WordType::Conjunction),     // "if"
        o(WordType::Determiner),      // "the"
        o(WordType::Adjective),       // "red"
        r(WordType::NounSg),          // "car"
        r(WordType::VerbSg),          // "starts"
        o(WordType::Conjunction),     // "then"
        o(WordType::Determiner),      // "the"
        r(WordType::NounSg),          // "race"
        r(WordType::VerbSg),          // "begins"
    ]);
    
    // if + noun + verb (plural)
    lexicon.add_pattern_slots("cond_if_noun_pl_verb", vec![
        r(WordType::Conjunction),     // "if"
        o(WordType::Determiner),      // "the"
        o(WordType::Adjective),       // "loud"
        r(WordType::NounPl),          // "dogs"
        r(WordType::VerbPl),          // "bark"
        o(WordType::Conjunction),     // "then"
        o(WordType::Determiner),      // "the"
        r(WordType::NounSg),          // "neighbor"
        r(WordType::VerbSg),          // "complains"
    ]);
    
    // =====================================================
    // FIRST CONDITIONAL (if + present + will)
    // =====================================================
    
    lexicon.add_pattern_slots("cond_first_if_present_will", vec![
        r(WordType::Conjunction),     // "if"
        r(WordType::PronounSg3),      // "it"
        r(WordType::VerbSg),          // "rains"
        o(WordType::Conjunction),     // "then"
        r(WordType::PronounSubj),     // "we"
        r(WordType::Auxiliary),       // "will"
        r(WordType::VerbPl),          // "stay"
        r(WordType::Preposition),     // "inside"
    ]);
    
    lexicon.add_pattern_slots("cond_first_if_present_will_noun", vec![
        r(WordType::Conjunction),     // "if"
        r(WordType::PronounSubj),     // "you"
        r(WordType::VerbPl),          // "study"
        o(WordType::Conjunction),     // "then"
        r(WordType::PronounSubj),     // "you"
        r(WordType::Auxiliary),       // "will"
        r(WordType::VerbPl),          // "pass"
        r(WordType::Determiner),      // "the"
        r(WordType::NounSg),          // "exam"
    ]);
    
    // Negative first conditional (won't)
    lexicon.add_pattern_slots("cond_first_if_present_wont", vec![
        r(WordType::Conjunction),     // "if"
        r(WordType::PronounSubj),     // "you"
        r(WordType::VerbPl),          // "hurry"
        o(WordType::Conjunction),     // "then"
        r(WordType::PronounSubj),     // "you"
        r(WordType::Auxiliary),       // "will"
        r(WordType::Adverb),          // "not"
        r(WordType::VerbPl),          // "be"
        r(WordType::Preposition),     // "on"
        r(WordType::Determiner),      // "time"
    ]);
    
    lexicon.add_pattern_slots("cond_first_if_present_wont_noun", vec![
        r(WordType::Conjunction),     // "if"
        r(WordType::PronounSg3),      // "she"
        r(WordType::VerbSg),          // "practices"
        o(WordType::Conjunction),     // "then"
        r(WordType::PronounSg3),      // "she"
        r(WordType::Auxiliary),       // "will"
        r(WordType::Adverb),          // "not"
        r(WordType::VerbPl),          // "improve"
    ]);
    
    // =====================================================
    // SECOND CONDITIONAL (if + past + would)
    // =====================================================
    
    lexicon.add_pattern_slots("cond_second_if_past_would", vec![
        r(WordType::Conjunction),     // "if"
        r(WordType::PronounSubj),     // "I"
        r(WordType::VerbPast),        // "had"
        r(WordType::NounSg),          // "time"
        o(WordType::Conjunction),     // "then"
        r(WordType::PronounSubj),     // "I"
        r(WordType::Auxiliary),       // "would"
        r(WordType::VerbPl),          // "help"
        r(WordType::PronounObj),      // "you"
    ]);
    
    lexicon.add_pattern_slots("cond_second_if_past_would_noun", vec![
        r(WordType::Conjunction),     // "if"
        r(WordType::PronounSubj),     // "they"
        r(WordType::VerbPast),        // "asked"
        o(WordType::Conjunction),     // "then"
        r(WordType::PronounSubj),     // "we"
        r(WordType::Auxiliary),       // "would"
        r(WordType::VerbPl),          // "consider"
        r(WordType::Determiner),      // "the"
        r(WordType::NounSg),          // "offer"
    ]);
    
    // Negative second conditional (wouldn't)
    lexicon.add_pattern_slots("cond_second_if_past_wouldnt", vec![
        r(WordType::Conjunction),     // "if"
        r(WordType::PronounSg3),      // "she"
        r(WordType::VerbPast),        // "knew"
        r(WordType::Determiner),      // "the"
        r(WordType::NounSg),          // "truth"
        o(WordType::Conjunction),     // "then"
        r(WordType::PronounSg3),      // "she"
        r(WordType::Auxiliary),       // "would"
        r(WordType::Adverb),          // "not"
        r(WordType::VerbPl),          // "be"
        r(WordType::Adjective),       // "angry"
    ]);
    
    // Second conditional with were (subjunctive)
    lexicon.add_pattern_slots("cond_second_if_were_would", vec![
        r(WordType::Conjunction),     // "if"
        r(WordType::PronounSubj),     // "I"
        r(WordType::VerbBe),          // "were"
        r(WordType::Determiner),      // "a"
        r(WordType::NounSg),          // "bird"
        o(WordType::Conjunction),     // "then"
        r(WordType::PronounSubj),     // "I"
        r(WordType::Auxiliary),       // "would"
        r(WordType::VerbPl),          // "fly"
        r(WordType::Preposition),     // "away"
    ]);
    
    // =====================================================
    // THIRD CONDITIONAL (if + had + past participle + would have)
    // =====================================================
    
    lexicon.add_pattern_slots("cond_third_if_had_pastpart_would_have", vec![
        r(WordType::Conjunction),     // "if"
        r(WordType::PronounSg3),      // "she"
        r(WordType::Auxiliary),       // "had"
        r(WordType::VerbPast),        // "studied"
        o(WordType::Adverb),          // "harder"
        o(WordType::Conjunction),     // "then"
        r(WordType::PronounSg3),      // "she"
        r(WordType::Auxiliary),       // "would"
        r(WordType::Auxiliary),       // "have"
        r(WordType::VerbPast),        // "passed"
        r(WordType::Determiner),      // "the"
        r(WordType::NounSg),          // "test"
    ]);
    
    lexicon.add_pattern_slots("cond_third_if_had_pastpart_would_have_noun", vec![
        r(WordType::Conjunction),     // "if"
        r(WordType::PronounSubj),     // "we"
        r(WordType::Auxiliary),       // "had"
        r(WordType::VerbPast),        // "left"
        r(WordType::Preposition),     // "at"
        r(WordType::NounSg),          // "noon"
        o(WordType::Conjunction),     // "then"
        r(WordType::PronounSubj),     // "we"
        r(WordType::Auxiliary),       // "would"
        r(WordType::Auxiliary),       // "have"
        r(WordType::VerbPast),        // "arrived"
        r(WordType::Preposition),     // "by"
        r(WordType::NounSg),          // "dinner"
    ]);
    
    // Negative third conditional (wouldn't have)
    lexicon.add_pattern_slots("cond_third_if_had_pastpart_wouldnt_have", vec![
        r(WordType::Conjunction),     // "if"
        r(WordType::PronounSg3),      // "he"
        r(WordType::Auxiliary),       // "had"
        r(WordType::VerbPast),        // "driven"
        r(WordType::Adverb),          // "fast"
        o(WordType::Conjunction),     // "then"
        r(WordType::PronounSg3),      // "he"
        r(WordType::Auxiliary),       // "would"
        r(WordType::Adverb),          // "not"
        r(WordType::Auxiliary),       // "have"
        r(WordType::VerbPast),        // "crashed"
    ]);
    
    // =====================================================
    // UNLESS CONDITIONAL (negative condition)
    // =====================================================
    
    lexicon.add_pattern_slots("cond_unless_present", vec![
        r(WordType::Conjunction),     // "unless"
        r(WordType::PronounSubj),     // "you"
        r(WordType::VerbPl),          // "leave"
        o(WordType::Conjunction),     // "then"
        r(WordType::PronounSubj),     // "I"
        r(WordType::VerbPl),          // "call"
        r(WordType::Determiner),      // "the"
        r(WordType::NounSg),          // "police"
    ]);
    
    lexicon.add_pattern_slots("cond_unless_present_noun", vec![
        r(WordType::Conjunction),     // "unless"
        r(WordType::PronounSg3),      // "it"
        r(WordType::VerbSg),          // "rains"
        o(WordType::Conjunction),     // "then"
        r(WordType::PronounSubj),     // "we"
        r(WordType::VerbPl),          // "go"
        r(WordType::Preposition),     // "to"
        r(WordType::Determiner),      // "the"
        r(WordType::NounSg),          // "park"
    ]);
    
    lexicon.add_pattern_slots("cond_unless_past", vec![
        r(WordType::Conjunction),     // "unless"
        r(WordType::PronounSubj),     // "they"
        r(WordType::VerbPast),        // "stopped"
        o(WordType::Conjunction),     // "then"
        r(WordType::PronounSubj),     // "we"
        r(WordType::Auxiliary),       // "would"
        r(WordType::VerbPl),          // "report"
        r(WordType::PronounObj),      // "them"
    ]);
    
    // =====================================================
    // AS LONG AS / PROVIDED THAT / PROVIDING THAT
    // =====================================================
    
    lexicon.add_pattern_slots("cond_as_long_as", vec![
        r(WordType::Conjunction),     // "as"
        r(WordType::Adverb),          // "long"
        r(WordType::Conjunction),     // "as"
        r(WordType::PronounSubj),     // "you"
        r(WordType::VerbPl),          // "pay"
        o(WordType::Conjunction),     // "then"
        r(WordType::PronounSubj),     // "you"
        r(WordType::Auxiliary),       // "can"
        r(WordType::VerbPl),          // "stay"
    ]);
    
    lexicon.add_pattern_slots("cond_provided_that", vec![
        r(WordType::VerbPast),        // "provided"
        r(WordType::Conjunction),     // "that"
        r(WordType::PronounSubj),     // "we"
        r(WordType::VerbPl),          // "arrive"
        r(WordType::Preposition),     // "on"
        r(WordType::Determiner),      // "time"
        o(WordType::Conjunction),     // "then"
        r(WordType::Determiner),      // "the"
        r(WordType::NounSg),          // "meeting"
        r(WordType::VerbSg),          // "starts"
    ]);
    
    lexicon.add_pattern_slots("cond_provided_that_noun", vec![
        r(WordType::VerbPast),        // "provided"
        r(WordType::Conjunction),     // "that"
        r(WordType::PronounSg3),      // "he"
        r(WordType::VerbSg),          // "agrees"
        o(WordType::Conjunction),     // "then"
        r(WordType::PronounSubj),     // "we"
        r(WordType::VerbPl),          // "sign"
        r(WordType::Determiner),      // "the"
        r(WordType::NounSg),          // "contract"
    ]);
    
    lexicon.add_pattern_slots("cond_providing_that", vec![
        r(WordType::VerbIng),         // "providing"
        r(WordType::Conjunction),     // "that"
        r(WordType::Determiner),      // "the"
        r(WordType::NounSg),          // "weather"
        r(WordType::VerbSg),          // "improves"
        o(WordType::Conjunction),     // "then"
        r(WordType::PronounSubj),     // "we"
        r(WordType::Auxiliary),       // "will"
        r(WordType::VerbPl),          // "go"
        r(WordType::Determiner),      // "the"
        r(WordType::NounSg),          // "beach"
    ]);
    
    // =====================================================
    // EVEN IF (concessive conditional)
    // =====================================================
    
    lexicon.add_pattern_slots("cond_even_if", vec![
        r(WordType::Adverb),          // "even"
        r(WordType::Conjunction),     // "if"
        r(WordType::PronounSg3),      // "it"
        r(WordType::VerbSg),          // "rains"
        o(WordType::Conjunction),     // "then"
        r(WordType::PronounSubj),     // "we"
        r(WordType::VerbPl),          // "go"
    ]);
    
    lexicon.add_pattern_slots("cond_even_if_noun", vec![
        r(WordType::Adverb),          // "even"
        r(WordType::Conjunction),     // "if"
        r(WordType::Determiner),      // "the"
        r(WordType::NounSg),          // "team"
        r(WordType::VerbSg),          // "loses"
        o(WordType::Conjunction),     // "then"
        r(WordType::PronounSubj),     // "we"
        r(WordType::Auxiliary),       // "will"
        r(WordType::VerbPl),          // "cheer"
    ]);
    
    lexicon.add_pattern_slots("cond_even_if_past", vec![
        r(WordType::Adverb),          // "even"
        r(WordType::Conjunction),     // "if"
        r(WordType::PronounSubj),     // "they"
        r(WordType::VerbPast),        // "refused"
        o(WordType::Conjunction),     // "then"
        r(WordType::PronounSubj),     // "we"
        r(WordType::Auxiliary),       // "would"
        r(WordType::VerbPl),          // "try"
        r(WordType::Conjunction),     // "again"
    ]);
    
    // =====================================================
    // ONLY IF (restrictive conditional)
    // =====================================================
    
    lexicon.add_pattern_slots("cond_only_if", vec![
        r(WordType::Adverb),          // "only"
        r(WordType::Conjunction),     // "if"
        r(WordType::PronounSubj),     // "you"
        r(WordType::VerbPl),          // "invite"
        r(WordType::PronounObj),      // "me"
        o(WordType::Conjunction),     // "then"
        r(WordType::PronounSubj),     // "I"
        r(WordType::VerbPl),          // "attend"
    ]);
    
    lexicon.add_pattern_slots("cond_only_if_noun", vec![
        r(WordType::Adverb),          // "only"
        r(WordType::Conjunction),     // "if"
        r(WordType::Determiner),      // "the"
        r(WordType::NounSg),          // "price"
        r(WordType::VerbSg),          // "drops"
        o(WordType::Conjunction),     // "then"
        r(WordType::PronounSubj),     // "we"
        r(WordType::Auxiliary),       // "will"
        r(WordType::VerbPl),          // "buy"
        r(WordType::Determiner),      // "the"
        r(WordType::NounSg),          // "house"
    ]);
    
    // =====================================================
    // IF + IMPERATIVE (command conditional)
    // =====================================================
    
    lexicon.add_pattern_slots("cond_if_imperative", vec![
        r(WordType::Conjunction),     // "if"
        r(WordType::PronounSubj),     // "you"
        r(WordType::VerbPl),          // "see"
        r(WordType::PronounObj),      // "him"
        o(WordType::Conjunction),     // "then"
        r(WordType::VerbPl),          // "tell"
        r(WordType::PronounObj),      // "him"
        r(WordType::PronounSubj),     // "I"
        r(WordType::VerbPl),          // "said"
        r(WordType::Preposition),     // "hello"
    ]);
    
    lexicon.add_pattern_slots("cond_if_be_adj_imperative", vec![
        r(WordType::Conjunction),     // "if"
        r(WordType::PronounSubj),     // "you"
        r(WordType::VerbBe),          // "are"
        r(WordType::Adjective),       // "tired"
        o(WordType::Conjunction),     // "then"
        r(WordType::VerbPl),          // "rest"
    ]);
    
    lexicon.add_pattern_slots("cond_if_hungry_imperative", vec![
        r(WordType::Conjunction),     // "if"
        r(WordType::PronounSubj),     // "you"
        r(WordType::VerbBe),          // "are"
        r(WordType::Adjective),       // "hungry"
        o(WordType::Conjunction),     // "then"
        r(WordType::VerbPl),          // "eat"
        r(WordType::NounSg),          // "something"
    ]);
    
    // =====================================================
    // MIXED CONDITIONALS (past condition + present result)
    // =====================================================
    
    lexicon.add_pattern_slots("cond_mixed_past_present", vec![
        r(WordType::Conjunction),     // "if"
        r(WordType::PronounSg3),      // "she"
        r(WordType::Auxiliary),       // "had"
        r(WordType::VerbPast),        // "studied"
        o(WordType::Conjunction),     // "then"
        r(WordType::PronounSg3),      // "she"
        r(WordType::Auxiliary),       // "would"
        r(WordType::VerbBe),          // "be"
        r(WordType::Adjective),       // "confident"
        r(WordType::Preposition),     // "now"
    ]);
    
    // Present condition + past result
    lexicon.add_pattern_slots("cond_mixed_present_past", vec![
        r(WordType::Conjunction),     // "if"
        r(WordType::PronounSubj),     // "I"
        r(WordType::VerbBe),          // "were"
        r(WordType::Adjective),       // "richer"
        o(WordType::Conjunction),     // "then"
        r(WordType::PronounSubj),     // "I"
        r(WordType::Auxiliary),       // "would"
        r(WordType::Auxiliary),       // "have"
        r(WordType::VerbPast),        // "bought"
        r(WordType::Determiner),      // "that"
        r(WordType::NounSg),          // "house"
        r(WordType::Preposition),     // "yesterday"
    ]);
    
    // =====================================================
    // IN CASE / IN THE EVENT THAT (precautionary condition)
    // =====================================================
    
    lexicon.add_pattern_slots("cond_in_case", vec![
        r(WordType::Preposition),     // "in"
        r(WordType::NounSg),          // "case"
        r(WordType::PronounSubj),     // "you"
        r(WordType::VerbPl),          // "forget"
        o(WordType::Conjunction),     // "then"
        r(WordType::PronounSubj),     // "I"
        r(WordType::Auxiliary),       // "will"
        r(WordType::VerbPl),          // "remind"
        r(WordType::PronounObj),      // "you"
    ]);
    
    lexicon.add_pattern_slots("cond_in_the_event_that", vec![
        r(WordType::Preposition),     // "in"
        r(WordType::Determiner),      // "the"
        r(WordType::NounSg),          // "event"
        r(WordType::Conjunction),     // "that"
        r(WordType::Determiner),      // "the"
        r(WordType::NounSg),          // "meeting"
        r(WordType::VerbSg),          // "is"
        r(WordType::VerbPast),        // "canceled"
        o(WordType::Conjunction),     // "then"
        r(WordType::PronounSubj),     // "we"
        r(WordType::Auxiliary),       // "will"
        r(WordType::VerbPl),          // "reschedule"
    ]);
    
    // =====================================================
    // IF SO / IF NOT (elliptical conditionals)
    // =====================================================
    
    lexicon.add_pattern_slots("cond_if_so", vec![
        r(WordType::Conjunction),     // "if"
        r(WordType::Adverb),          // "so"
        o(WordType::Conjunction),     // "then"
        r(WordType::VerbPl),          // "proceed"
    ]);
    
    lexicon.add_pattern_slots("cond_if_not", vec![
        r(WordType::Conjunction),     // "if"
        r(WordType::Adverb),          // "not"
        o(WordType::Conjunction),     // "then"
        r(WordType::VerbPl),          // "stop"
    ]);
    
    // =====================================================
    // SUPPOSING / ASSUMING (hypothetical condition)
    // =====================================================
    
    lexicon.add_pattern_slots("cond_supposing", vec![
        r(WordType::VerbIng),         // "supposing"
        r(WordType::Conjunction),     // "that"
        r(WordType::Determiner),      // "the"
        r(WordType::NounSg),          // "plan"
        r(WordType::VerbSg),          // "fails"
        o(WordType::Conjunction),     // "then"
        r(WordType::PronounSubj),     // "we"
        r(WordType::Auxiliary),       // "would"
        r(WordType::VerbPl),          // "need"
        r(WordType::Determiner),      // "a"
        r(WordType::NounSg),          // "backup"
    ]);
    
    lexicon.add_pattern_slots("cond_assuming", vec![
        r(WordType::VerbIng),         // "assuming"
        r(WordType::Conjunction),     // "that"
        r(WordType::PronounSubj),     // "they"
        r(WordType::VerbPl),          // "agree"
        o(WordType::Conjunction),     // "then"
        r(WordType::PronounSubj),     // "we"
        r(WordType::VerbPl),          // "can"
        r(WordType::VerbPl),          // "start"
    ]);
    
    // =====================================================
    // ZERO CONDITIONAL (if + present + present - general truths)
    // =====================================================
    
    lexicon.add_pattern_slots("cond_zero_if_present_present_pronoun", vec![
        r(WordType::Conjunction),     // "if"
        r(WordType::PronounSubj),     // "you"
        r(WordType::VerbPl),          // "heat"
        r(WordType::NounSg),          // "ice"
        o(WordType::Conjunction),     // "then"
        r(WordType::PronounSg3),      // "it"
        r(WordType::VerbSg),          // "melts"
    ]);
    
    lexicon.add_pattern_slots("cond_zero_if_present_present_pronoun_pl", vec![
        r(WordType::Conjunction),     // "if"
        r(WordType::PronounSubj),     // "they"
        r(WordType::VerbPl),          // "run"
        o(WordType::Conjunction),     // "then"
        r(WordType::PronounSubj),     // "they"
        r(WordType::VerbPl),          // "get"
        r(WordType::Adjective),       // "tired"
    ]);
    
    lexicon.add_pattern_slots("cond_zero_if_noun_sg_present", vec![
        r(WordType::Conjunction),     // "if"
        r(WordType::Determiner),      // "the"
        r(WordType::NounSg),          // "sun"
        r(WordType::VerbSg),          // "shines"
        o(WordType::Conjunction),     // "then"
        r(WordType::Determiner),      // "the"
        r(WordType::NounPl),          // "plants"
        r(WordType::VerbPl),          // "grow"
    ]);
    
    lexicon.add_pattern_slots("cond_zero_if_noun_pl_present", vec![
        r(WordType::Conjunction),     // "if"
        r(WordType::Determiner),      // "the"
        r(WordType::NounPl),          // "lights"
        r(WordType::VerbPl),          // "are"
        r(WordType::Adverb),          // "on"
        o(WordType::Conjunction),     // "then"
        r(WordType::Determiner),      // "the"
        r(WordType::NounSg),          // "room"
        r(WordType::VerbSg),          // "is"
        r(WordType::Adjective),       // "bright"
    ]);
    
    lexicon.add_pattern_slots("cond_zero_if_adj_present", vec![
        r(WordType::Conjunction),     // "if"
        r(WordType::PronounSg3),      // "it"
        r(WordType::VerbBe),          // "is"
        r(WordType::Adjective),       // "cold"
        o(WordType::Conjunction),     // "then"
        r(WordType::PronounSg3),      // "it"
        r(WordType::VerbSg),          // "freezes"
    ]);
    
    lexicon.add_pattern_slots("cond_zero_if_water_boils", vec![
        r(WordType::Conjunction),     // "if"
        r(WordType::NounSg),          // "water"
        r(WordType::VerbSg),          // "reaches"
        r(WordType::Number),          // "100"
        r(WordType::NounPl),          // "degrees"
        o(WordType::Conjunction),     // "then"
        r(WordType::PronounSg3),      // "it"
        r(WordType::VerbSg),          // "boils"
    ]);
    
    lexicon.add_pattern_slots("cond_zero_when_present_present", vec![
        r(WordType::Conjunction),     // "when"
        r(WordType::PronounSubj),     // "you"
        r(WordType::VerbPl),          // "mix"
        r(WordType::NounSg),          // "blue"
        r(WordType::Conjunction),     // "and"
        r(WordType::NounSg),          // "yellow"
        o(WordType::Conjunction),     // "then"
        r(WordType::PronounSubj),     // "you"
        r(WordType::VerbPl),          // "get"
        r(WordType::NounSg),          // "green"
    ]);
    
    lexicon.add_pattern_slots("cond_zero_when_noun_sg_verb", vec![
        r(WordType::Conjunction),     // "when"
        r(WordType::Determiner),      // "a"
        r(WordType::NounSg),          // "student"
        r(WordType::VerbSg),          // "studies"
        o(WordType::Conjunction),     // "then"
        r(WordType::PronounSg3),      // "they" (as singular they)
        r(WordType::VerbPl),          // "succeed"
    ]);
    
    lexicon.add_pattern_slots("cond_zero_if_present_negative", vec![
        r(WordType::Conjunction),     // "if"
        r(WordType::PronounSubj),     // "you"
        r(WordType::VerbPl),          // "don't"
        r(WordType::VerbPl),          // "water"
        r(WordType::NounPl),          // "plants"
        o(WordType::Conjunction),     // "then"
        r(WordType::PronounSubj),     // "they"
        r(WordType::VerbPl),          // "die"
    ]);
    
    // =====================================================
    // WISH PATTERNS (expressing desires about unreal situations)
    // =====================================================
    
    lexicon.add_pattern_slots("wish_past_simple", vec![
        r(WordType::PronounSubj),     // "I"
        r(WordType::VerbPl),          // "wish"
        r(WordType::PronounSubj),     // "I"
        r(WordType::VerbPast),        // "had"
        r(WordType::NounSg),          // "time"
    ]);
    
    lexicon.add_pattern_slots("wish_past_simple_pronoun", vec![
        r(WordType::PronounSubj),     // "she"
        r(WordType::VerbSg),          // "wishes"
        r(WordType::PronounSg3),      // "she"
        r(WordType::VerbPast),        // "were"
        r(WordType::Adjective),       // "taller"
    ]);
    
    lexicon.add_pattern_slots("wish_past_simple_noun", vec![
        r(WordType::PronounSubj),     // "we"
        r(WordType::VerbPl),          // "wish"
        r(WordType::PronounSubj),     // "we"
        r(WordType::VerbPast),        // "lived"
        r(WordType::Preposition),     // "in"
        r(WordType::Determiner),      // "a"
        r(WordType::NounSg),          // "castle"
    ]);
    
    lexicon.add_pattern_slots("wish_would", vec![
        r(WordType::PronounSubj),     // "I"
        r(WordType::VerbPl),          // "wish"
        r(WordType::PronounSubj),     // "you"
        r(WordType::Auxiliary),       // "would"
        r(WordType::VerbPl),          // "listen"
    ]);
    
    lexicon.add_pattern_slots("wish_would_noun", vec![
        r(WordType::PronounSg3),      // "he"
        r(WordType::VerbSg),          // "wishes"
        r(WordType::PronounSubj),     // "they"
        r(WordType::Auxiliary),       // "would"
        r(WordType::VerbPl),          // "stop"
        r(WordType::VerbIng),         // "talking"
    ]);
    
    lexicon.add_pattern_slots("wish_would_negative", vec![
        r(WordType::PronounSubj),     // "she"
        r(WordType::VerbSg),          // "wishes"
        r(WordType::PronounSg3),      // "it"
        r(WordType::Auxiliary),       // "would"
        r(WordType::Adverb),          // "not"
        r(WordType::VerbPl),          // "rain"
    ]);
    
    lexicon.add_pattern_slots("wish_past_perfect", vec![
        r(WordType::PronounSubj),     // "I"
        r(WordType::VerbPl),          // "wish"
        r(WordType::PronounSubj),     // "I"
        r(WordType::Auxiliary),       // "had"
        r(WordType::VerbPast),        // "studied"
        r(WordType::Adverb),          // "harder"
    ]);
    
    lexicon.add_pattern_slots("wish_past_perfect_noun", vec![
        r(WordType::PronounSubj),     // "they"
        r(WordType::VerbPl),          // "wish"
        r(WordType::PronounSubj),     // "they"
        r(WordType::Auxiliary),       // "had"
        r(WordType::VerbPast),        // "bought"
        r(WordType::Determiner),      // "the"
        r(WordType::NounSg),          // "tickets"
        r(WordType::Preposition),     // "in"
        r(WordType::NounSg),          // "advance"
    ]);
    
    lexicon.add_pattern_slots("wish_past_perfect_negative", vec![
        r(WordType::PronounSg3),      // "she"
        r(WordType::VerbSg),          // "wishes"
        r(WordType::PronounSg3),      // "she"
        r(WordType::Auxiliary),       // "had"
        r(WordType::Adverb),          // "not"
        r(WordType::VerbPast),        // "said"
        r(WordType::Determiner),      // "that"
    ]);
    
    lexicon.add_pattern_slots("wish_were_subjunctive", vec![
        r(WordType::PronounSubj),     // "I"
        r(WordType::VerbPl),          // "wish"
        r(WordType::PronounSubj),     // "I"
        r(WordType::VerbBe),          // "were"
        r(WordType::Adjective),       // "richer"
    ]);
    
    lexicon.add_pattern_slots("wish_were_subjunctive_pronoun", vec![
        r(WordType::PronounSubj),     // "you"
        r(WordType::VerbPl),          // "wish"
        r(WordType::PronounSubj),     // "you"
        r(WordType::VerbBe),          // "were"
        r(WordType::Preposition),     // "there"
    ]);
    
    // =====================================================
    // HOPE PATTERNS (expressing desires about possible situations)
    // =====================================================
    
    lexicon.add_pattern_slots("hope_present", vec![
        r(WordType::PronounSubj),     // "I"
        r(WordType::VerbPl),          // "hope"
        r(WordType::PronounSubj),     // "you"
        r(WordType::VerbPl),          // "are"
        r(WordType::Adjective),       // "well"
    ]);
    
    lexicon.add_pattern_slots("hope_present_noun", vec![
        r(WordType::PronounSubj),     // "we"
        r(WordType::VerbPl),          // "hope"
        r(WordType::Determiner),      // "the"
        r(WordType::NounSg),          // "weather"
        r(WordType::VerbSg),          // "improves"
    ]);
    
    lexicon.add_pattern_slots("hope_present_pronoun_verb", vec![
        r(WordType::PronounSg3),      // "she"
        r(WordType::VerbSg),          // "hopes"
        r(WordType::PronounSg3),      // "she"
        r(WordType::VerbSg),          // "passes"
        r(WordType::Determiner),      // "the"
        r(WordType::NounSg),          // "test"
    ]);
    
    lexicon.add_pattern_slots("hope_will", vec![
        r(WordType::PronounSubj),     // "I"
        r(WordType::VerbPl),          // "hope"
        r(WordType::PronounSubj),     // "they"
        r(WordType::Auxiliary),       // "will"
        r(WordType::VerbPl),          // "come"
    ]);
    
    lexicon.add_pattern_slots("hope_will_noun", vec![
        r(WordType::PronounSubj),     // "we"
        r(WordType::VerbPl),          // "hope"
        r(WordType::Determiner),      // "the"
        r(WordType::NounSg),          // "plan"
        r(WordType::Auxiliary),       // "will"
        r(WordType::VerbPl),          // "work"
    ]);
    
    lexicon.add_pattern_slots("hope_will_negative", vec![
        r(WordType::PronounSubj),     // "they"
        r(WordType::VerbPl),          // "hope"
        r(WordType::PronounSg3),      // "it"
        r(WordType::Auxiliary),       // "will"
        r(WordType::Adverb),          // "not"
        r(WordType::VerbPl),          // "rain"
        r(WordType::Preposition),     // "during"
        r(WordType::Determiner),      // "the"
        r(WordType::NounSg),          // "game"
    ]);
    
    lexicon.add_pattern_slots("hope_past_perfect", vec![
        r(WordType::PronounSubj),     // "I"
        r(WordType::VerbPl),          // "hope"
        r(WordType::PronounSubj),     // "they"
        r(WordType::Auxiliary),       // "had"
        r(WordType::VerbPast),        // "arrived"
        r(WordType::Preposition),     // "safely"
    ]);
    
    lexicon.add_pattern_slots("hope_so", vec![
        r(WordType::PronounSubj),     // "I"
        r(WordType::VerbPl),          // "hope"
        r(WordType::Adverb),          // "so"
    ]);
    
    lexicon.add_pattern_slots("hope_not", vec![
        r(WordType::PronounSubj),     // "I"
        r(WordType::VerbPl),          // "hope"
        r(WordType::Adverb),          // "not"
    ]);
    
    // =====================================================
    // IF ONLY (emphatic wish)
    // =====================================================
    
    lexicon.add_pattern_slots("if_only_past", vec![
        r(WordType::Conjunction),     // "if"
        r(WordType::Adverb),          // "only"
        r(WordType::PronounSubj),     // "I"
        r(WordType::VerbPast),        // "knew"
        r(WordType::Determiner),      // "the"
        r(WordType::NounSg),          // "answer"
    ]);
    
    lexicon.add_pattern_slots("if_only_would", vec![
        r(WordType::Conjunction),     // "if"
        r(WordType::Adverb),          // "only"
        r(WordType::PronounSubj),     // "he"
        r(WordType::Auxiliary),       // "would"
        r(WordType::VerbPl),          // "call"
    ]);
    
    lexicon.add_pattern_slots("if_only_past_perfect", vec![
        r(WordType::Conjunction),     // "if"
        r(WordType::Adverb),          // "only"
        r(WordType::PronounSubj),     // "we"
        r(WordType::Auxiliary),       // "had"
        r(WordType::VerbPast),        // "left"
        r(WordType::Adverb),          // "earlier"
    ]);
    
    // =====================================================
    // AS IF / AS THOUGH (hypothetical comparison)
    // =====================================================
    
    lexicon.add_pattern_slots("as_if_past_subjunctive", vec![
        r(WordType::Conjunction),     // "as"
        r(WordType::Conjunction),     // "if"
        r(WordType::PronounSg3),      // "he"
        r(WordType::VerbPast),        // "knew"
        r(WordType::Determiner),      // "the"
        r(WordType::NounSg),          // "secret"
    ]);
    
    lexicon.add_pattern_slots("as_if_were_subjunctive", vec![
        r(WordType::Conjunction),     // "as"
        r(WordType::Conjunction),     // "if"
        r(WordType::PronounSg3),      // "she"
        r(WordType::VerbBe),          // "were"
        r(WordType::Adjective),       // "invisible"
    ]);
    
    lexicon.add_pattern_slots("as_though_past_subjunctive", vec![
        r(WordType::Conjunction),     // "as"
        r(WordType::Conjunction),     // "though"
        r(WordType::PronounSubj),     // "they"
        r(WordType::VerbPast),        // "had"
        r(WordType::VerbPast),        // "seen"
        r(WordType::Determiner),      // "a"
        r(WordType::NounSg),          // "ghost"
    ]);
}