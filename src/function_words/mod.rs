// src/function_words/ — Structured knowledge of English function words.
//
// The lexicon knows a word's *part of speech* ("must" is an Auxiliary, "unless"
// a Conjunction). That is enough to VALIDATE a sentence, but not enough to make
// a principled CHOICE when generating one: a POS tag cannot tell you that "must"
// expresses obligation while "can" expresses ability, or that "unless" states a
// negative condition ("if ... not") rather than a plain one. Without that, the
// generator picks function words by `rng.gen_range` over a POS bucket — random.
//
// This module models the *function* of function words so decisions can be made
// by intent instead of by dice: for each closed-class word it records what
// grammatical job it does (`Function`), what it combines with (`Frame`), its
// polarity, and its near-synonyms/contrasts. `select(Function)` then returns the
// canonical word for a communicative intent (Obligation -> "must").
//
// Scope note: only genuine *function* (closed-class) words live here — modals,
// conjunctions, determiners, core prepositions, degree words, negators, the
// infinitive marker, and wh-words. Open-class lexical words are NOT function
// words and stay in the lexicon/thesaurus: e.g. "return" is a lexical verb, not
// a function word, so it is deliberately absent even though it is a common word.

use once_cell::sync::Lazy;
use std::collections::HashMap;

/// The grammatical class of a function word. Coarser than a full POS tag — it
/// groups words by the syntactic role that constrains how they may be chosen.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Category {
    /// Modal auxiliary: "can", "must", "should" — combines with a bare infinitive.
    Modal,
    /// Coordinating conjunction: "and", "but", "or" — joins equals (FANBOYS).
    Coordinator,
    /// Subordinating conjunction: "if", "unless", "because" — heads a subclause.
    Subordinator,
    /// Determiner / quantifier: "the", "a", "some", "every" — introduces a noun.
    Determiner,
    /// Preposition: "in", "to", "with" — relates a noun phrase to the rest.
    Preposition,
    /// Degree word / intensifier: "very", "too", "quite" — grades an adjective/adverb.
    Degree,
    /// Negator: "not", "never", "no" — reverses polarity.
    Negator,
    /// The infinitive marker "to" — introduces a to-infinitive.
    InfinitiveMarker,
    /// Wh-word: "who", "which", "when" — questions or relativises.
    WhWord,
    /// Auxiliary verb: "do", "have", "be" — carries tense/aspect/voice.
    Auxiliary,
    /// Pronoun: "she", "myself", "someone" — stands in for a noun phrase.
    Pronoun,
    /// Expletive / dummy subject: existential "there", anticipatory "it".
    Expletive,
    /// Conjunctive adverb: "however", "therefore" — links to the previous clause.
    ConjunctiveAdverb,
    /// Focusing adverb: "only", "even", "also" — narrows or adds focus.
    FocusAdverb,
    /// Correlative conjunction: "either…or", "neither…nor" — a paired connective.
    Correlative,
}

impl Category {
    pub fn label(self) -> &'static str {
        match self {
            Category::Modal => "modal auxiliary",
            Category::Coordinator => "coordinating conjunction",
            Category::Subordinator => "subordinating conjunction",
            Category::Determiner => "determiner / quantifier",
            Category::Preposition => "preposition",
            Category::Degree => "degree word",
            Category::Negator => "negator",
            Category::InfinitiveMarker => "infinitive marker",
            Category::WhWord => "wh-word",
            Category::Auxiliary => "auxiliary verb",
            Category::Pronoun => "pronoun",
            Category::Expletive => "expletive / dummy subject",
            Category::ConjunctiveAdverb => "conjunctive adverb",
            Category::FocusAdverb => "focusing adverb",
            Category::Correlative => "correlative conjunction",
        }
    }
}

/// The grammatical/semantic *job* a function word does. This is the vocabulary of
/// communicative intent: to generate "obligation", ask the KB for a word whose
/// function is `Obligation` and get "must". A single word may serve several
/// functions (e.g. "can" is `Ability`, `Permission`, and `Possibility`); the
/// first in its `senses` list is its primary one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Function {
    // --- Modal senses ---
    Ability,          // "can", "could": the subject is capable.
    Permission,       // "may", "can": the subject is allowed.
    Possibility,      // "may", "might", "could": it is possible.
    Obligation,       // "must", "shall": it is required.
    Advisability,     // "should", "ought": it is advisable.
    Necessity,        // "must", "need": it is necessary.
    LogicalNecessity, // "must": it follows by deduction ("she must be home").
    Prediction,       // "will", "would": a forecast.
    Futurity,         // "will", "shall": simple future.
    Volition,         // "will", "would": willingness / intention.
    HabitualPast,     // "would", "used to": a past habit.

    // --- Clause-linking senses ---
    Addition,          // "and": adds a conjunct.
    Alternative,       // "or": offers a choice.
    NegativeAlternative, // "nor": adds a negative conjunct.
    Contrast,          // "but", "yet", "whereas": opposes.
    Concession,        // "although", "though": grants a counterpoint.
    Cause,             // "because", "since", "for": gives a reason.
    Result,            // "so": states a consequence.
    Purpose,           // "lest", "so that": states an aim.
    Condition,         // "if", "provided": states a prerequisite.
    NegativeCondition, // "unless": states an exception ("if ... not").
    Comparison,        // "than", "as": compares.
    Time,              // "when", "before", "until": locates in time.
    Manner,            // "as": states how.
    Complementizer,    // "that": introduces a content clause.
    EmbeddedQuestion,  // "whether", "if": introduces an indirect yes/no question.

    // --- Determiner / quantification senses ---
    DefiniteReference,   // "the": identifiable referent.
    IndefiniteReference, // "a"/"an": non-specific singular referent.
    Demonstrative,       // "this", "that", "these", "those": points.
    UniversalQuantity,   // "every", "each", "all": the whole set.
    ExistentialQuantity, // "some", "any": part of the set.
    NegativeQuantity,    // "no": the empty set.
    PartitiveQuantity,   // "many", "few", "much", "little": an amount.

    // --- Degree ---
    Degree, // "very", "too", "quite": grades a gradable word.

    // --- Negation ---
    Negation, // "not", "never": reverses polarity.

    // --- Marker ---
    InfinitiveMarker, // "to": heads a to-infinitive.

    // --- Prepositional relational roles ---
    Location,         // "in", "on", "at": where.
    Direction,        // "to", "into", "toward": whither.
    Source,           // "from", "off": whence.
    Accompaniment,    // "with": alongside whom.
    Instrument,       // "with", "by": by what means.
    Agent,            // "by": who did it (passive).
    Possession,       // "of": whose / what relation.
    Beneficiary,      // "for": for whom.
    Topic,            // "about", "on": concerning what.
    TemporalRelation, // "before", "after", "during", "until": when, relationally.

    // --- Wh ---
    Interrogative, // "who", "what", "when": asks.
    RelativeLink,  // "who", "which", "that": relativises.

    // --- Auxiliary (tense / aspect / voice) ---
    DoSupport,        // "do", "does", "did": carries tense in Qs/negatives/emphasis.
    PerfectAspect,    // "have", "has", "had": forms the perfect.
    ProgressiveAspect,// "be" + -ing: forms the progressive.
    PassiveVoice,     // "be" + past participle: forms the passive.
    Copula,           // "be": links subject to predicate.

    // --- Pronoun reference ---
    PersonalReference,  // "she", "him", "they": stands for a known referent.
    PossessiveReference,// "mine", "theirs", "my": marks a possessor.
    ReflexiveReference, // "myself", "themselves": co-refers with the subject.
    IndefinitePronoun,  // "someone", "nothing": an unspecified referent.
    ReciprocalReference,// "each other": mutual reference.

    // --- Expletive ---
    ExistentialThere, // "there is/are ...": introduces existence.
    DummyIt,          // "it is raining": a subjectless-clause placeholder.

    // --- Focus ---
    Focus, // "only", "even", "just": narrows or adds emphasis to a constituent.
}

impl Function {
    /// A short human-readable name.
    pub fn label(self) -> &'static str {
        use Function::*;
        match self {
            Ability => "ability",
            Permission => "permission",
            Possibility => "possibility",
            Obligation => "obligation",
            Advisability => "advisability",
            Necessity => "necessity",
            LogicalNecessity => "logical necessity (deduction)",
            Prediction => "prediction",
            Futurity => "futurity",
            Volition => "volition",
            HabitualPast => "past habit",
            Addition => "addition",
            Alternative => "alternative",
            NegativeAlternative => "negative alternative",
            Contrast => "contrast",
            Concession => "concession",
            Cause => "cause / reason",
            Result => "result",
            Purpose => "purpose",
            Condition => "condition",
            NegativeCondition => "negative condition",
            Comparison => "comparison",
            Time => "time",
            Manner => "manner",
            Complementizer => "complementiser",
            EmbeddedQuestion => "embedded question",
            DefiniteReference => "definite reference",
            IndefiniteReference => "indefinite reference",
            Demonstrative => "demonstrative",
            UniversalQuantity => "universal quantity",
            ExistentialQuantity => "existential quantity",
            NegativeQuantity => "negative quantity",
            PartitiveQuantity => "partitive quantity",
            Degree => "degree",
            Negation => "negation",
            InfinitiveMarker => "infinitive marker",
            Location => "location",
            Direction => "direction",
            Source => "source",
            Accompaniment => "accompaniment",
            Instrument => "instrument / means",
            Agent => "agent",
            Possession => "possession / relation",
            Beneficiary => "beneficiary",
            Topic => "topic",
            TemporalRelation => "temporal relation",
            Interrogative => "interrogative",
            RelativeLink => "relative link",
            DoSupport => "do-support",
            PerfectAspect => "perfect aspect",
            ProgressiveAspect => "progressive aspect",
            PassiveVoice => "passive voice",
            Copula => "copula (linking verb)",
            PersonalReference => "personal reference",
            PossessiveReference => "possessive reference",
            ReflexiveReference => "reflexive reference",
            IndefinitePronoun => "indefinite pronoun",
            ReciprocalReference => "reciprocal reference",
            ExistentialThere => "existential 'there'",
            DummyIt => "dummy 'it'",
            Focus => "focus",
        }
    }
}

/// What a function word syntactically combines with — the shape it licenses to
/// its right. A modal licenses a bare infinitive; a subordinator a finite clause.
/// This is what makes a choice grammatical, as distinct from `Function` (which
/// makes it meaningful).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Frame {
    /// A bare infinitive (base verb): "must **go**", "can **swim**".
    BareInfinitive,
    /// A to-infinitive: "ought **to go**"; and the marker "to" itself.
    ToInfinitive,
    /// A finite clause (subject + tensed verb): "unless **it rains**".
    FiniteClause,
    /// Two constituents of the same kind, joined: "cats **and** dogs".
    Coordinand,
    /// A noun phrase: prepositions and determiners head one ("in **the house**").
    NounPhrase,
    /// A gradable adjective or adverb: "very **tall**", "too **quickly**".
    GradableWord,
    /// A verb phrase / clause, whose polarity it scopes: "does **not** run".
    Clause,
    /// A past participle: "have **eaten**", "was **taken**".
    PastParticiple,
    /// A predicate — adjective, noun, participle, or PP: "is **happy**".
    Predicate,
    /// Nothing further: the word fills a noun-phrase slot on its own (pronouns).
    Standalone,
    /// A clause, linked to the preceding sentence: "**however**, it failed".
    SentenceLink,
    /// The constituent it focuses: "**only** on Monday".
    FocusedConstituent,
}

impl Frame {
    /// A description of what must follow, for the REPL and for documentation.
    pub fn licenses(self) -> &'static str {
        match self {
            Frame::BareInfinitive => "a bare infinitive (base verb): \"must go\"",
            Frame::ToInfinitive => "a to-infinitive: \"ought to go\"",
            Frame::FiniteClause => "a finite clause (subject + tensed verb): \"unless it rains\"",
            Frame::Coordinand => "another constituent of the same kind: \"cats and dogs\"",
            Frame::NounPhrase => "a noun phrase: \"in the house\"",
            Frame::GradableWord => "a gradable adjective or adverb: \"very tall\"",
            Frame::Clause => "a verb phrase / clause, whose polarity it scopes",
            Frame::PastParticiple => "a past participle: \"have eaten\", \"was taken\"",
            Frame::Predicate => "a predicate — adjective, noun, participle, or PP: \"is happy\"",
            Frame::Standalone => "nothing further — it fills a noun-phrase slot on its own",
            Frame::SentenceLink => "a clause, linked to the preceding sentence: \"however, ...\"",
            Frame::FocusedConstituent => "the constituent it focuses: \"only on Monday\"",
        }
    }
}

/// The polarity a function word carries. Negative words ("not", "never", "no",
/// "nor", "unless", "lest") flip or exclude; most function words are neutral.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Polarity {
    Positive,
    Neutral,
    Negative,
}

impl Polarity {
    pub fn label(self) -> &'static str {
        match self {
            Polarity::Positive => "positive",
            Polarity::Neutral => "neutral",
            Polarity::Negative => "negative",
        }
    }
}

/// One function word and everything the engine needs to choose it deliberately.
#[derive(Debug, Clone)]
pub struct FunctionWord {
    pub word: &'static str,
    pub category: Category,
    /// The senses this word can carry, most typical first. `senses[0]` is the
    /// word's primary function — the one `select` treats as canonical.
    pub senses: &'static [Function],
    /// What the word combines with to its right.
    pub frame: Frame,
    pub polarity: Polarity,
    /// A plain-language gloss of what the word does.
    pub gloss: &'static str,
    /// Words that do a similar job (near-synonyms / paraphrases).
    pub similar: &'static [&'static str],
    /// Words that do the opposite or a contrasting job.
    pub contrast: &'static [&'static str],
}

impl FunctionWord {
    /// The word's primary (most typical) function.
    pub fn primary(&self) -> Function {
        self.senses[0]
    }

    /// Whether this word can serve `f`.
    pub fn serves(&self, f: Function) -> bool {
        self.senses.contains(&f)
    }

    /// A multi-line, human-readable summary for a REPL or report.
    pub fn describe(&self) -> String {
        let also: Vec<&str> = self.senses[1..].iter().map(|f| f.label()).collect();
        let also_line = if also.is_empty() {
            "—".to_string()
        } else {
            also.join(", ")
        };
        let similar = if self.similar.is_empty() { "—".to_string() } else { self.similar.join(", ") };
        let contrast = if self.contrast.is_empty() { "—".to_string() } else { self.contrast.join(", ") };
        format!(
            "{} ({})\n  \
             function:  {}\n  \
             also:      {}\n  \
             licenses:  {}\n  \
             polarity:  {}\n  \
             gloss:     {}\n  \
             similar:   {}\n  \
             contrast:  {}",
            self.word,
            self.category.label(),
            self.primary().label(),
            also_line,
            self.frame.licenses(),
            self.polarity.label(),
            self.gloss,
            similar,
            contrast,
        )
    }
}

// A terse constructor to keep the table below readable.
const fn fw(
    word: &'static str,
    category: Category,
    senses: &'static [Function],
    frame: Frame,
    polarity: Polarity,
    gloss: &'static str,
    similar: &'static [&'static str],
    contrast: &'static [&'static str],
) -> FunctionWord {
    FunctionWord { word, category, senses, frame, polarity, gloss, similar, contrast }
}

use Category::*;
use Frame::*;
use Function as F;
use Polarity::*;

/// The function-word table. Grouped by category; within a category the ordering
/// is by frequency/centrality so listings read naturally.
static FUNCTION_WORDS: Lazy<Vec<FunctionWord>> = Lazy::new(|| {
    vec![
        // =========================== MODALS ===========================
        // All take a bare infinitive. Senses ordered primary-first.
        fw("can", Modal, &[F::Ability, F::Permission, F::Possibility], BareInfinitive, Neutral,
           "expresses that the subject is able to (or is allowed to) do something",
           &["is able to", "could"], &["cannot", "must"]),
        fw("could", Modal, &[F::Ability, F::Possibility, F::Permission], BareInfinitive, Neutral,
           "past or tentative ability; a softer, more hypothetical 'can'",
           &["was able to", "might"], &["couldn't"]),
        fw("may", Modal, &[F::Permission, F::Possibility], BareInfinitive, Neutral,
           "grants permission, or marks something as possible",
           &["might", "can"], &["may not", "must not"]),
        fw("might", Modal, &[F::Possibility, F::Permission], BareInfinitive, Neutral,
           "marks a weaker possibility than 'may'",
           &["may", "could"], &["will"]),
        fw("must", Modal, &[F::Obligation, F::Necessity, F::LogicalNecessity], BareInfinitive, Neutral,
           "states a strong obligation or a necessary/deduced conclusion",
           &["have to", "need to", "should"], &["may not", "need not", "can"]),
        fw("shall", Modal, &[F::Futurity, F::Obligation], BareInfinitive, Neutral,
           "formal or legal futurity (first person), or an imposed requirement",
           &["will"], &["shall not"]),
        fw("should", Modal, &[F::Advisability, F::Obligation, F::Prediction], BareInfinitive, Neutral,
           "gives advice or a mild obligation; a weaker 'must'",
           &["ought", "had better"], &["should not", "must"]),
        fw("will", Modal, &[F::Futurity, F::Prediction, F::Volition], BareInfinitive, Neutral,
           "marks the simple future, a prediction, or willingness",
           &["shall", "would"], &["will not", "would"]),
        fw("would", Modal, &[F::Prediction, F::Volition, F::HabitualPast], BareInfinitive, Neutral,
           "conditional/hypothetical futurity, politeness, or a past habit",
           &["will", "used to"], &["would not"]),
        fw("ought", Modal, &[F::Advisability, F::Obligation], ToInfinitive, Neutral,
           "advisability, like 'should' — but takes a to-infinitive ('ought to go')",
           &["should", "had better"], &["ought not"]),
        fw("need", Modal, &[F::Necessity], BareInfinitive, Neutral,
           "necessity, as a modal in negatives/questions ('need not', 'need he?')",
           &["must", "have to"], &["need not"]),

        // ===================== COORDINATORS (FANBOYS) =====================
        fw("and", Coordinator, &[F::Addition], Coordinand, Neutral,
           "joins two elements as an additive pair",
           &["as well as", "plus"], &["but", "or"]),
        fw("or", Coordinator, &[F::Alternative], Coordinand, Neutral,
           "offers a choice between alternatives",
           &["either"], &["and", "nor"]),
        fw("but", Coordinator, &[F::Contrast], Coordinand, Neutral,
           "joins two elements while marking a contrast between them",
           &["yet", "however"], &["and"]),
        fw("nor", Coordinator, &[F::NegativeAlternative], Coordinand, Negative,
           "adds a further negative alternative after a negative clause",
           &["neither"], &["or", "and"]),
        fw("yet", Coordinator, &[F::Contrast], Coordinand, Neutral,
           "joins with an adversative, concessive sense ('small yet strong')",
           &["but", "still"], &["and"]),
        fw("so", Coordinator, &[F::Result], Coordinand, Neutral,
           "introduces a consequence of the preceding clause",
           &["therefore", "thus"], &["because"]),
        fw("for", Coordinator, &[F::Cause], Coordinand, Neutral,
           "introduces a reason (literary): 'he stayed, for it was late'",
           &["because", "since"], &["so"]),

        // ======================= SUBORDINATORS =======================
        fw("if", Subordinator, &[F::Condition, F::EmbeddedQuestion], FiniteClause, Neutral,
           "states the condition under which the main clause holds",
           &["provided", "as long as"], &["unless"]),
        fw("unless", Subordinator, &[F::NegativeCondition], FiniteClause, Negative,
           "states the exception that would prevent the main clause; means 'if ... not'",
           &["except if"], &["if"]),
        fw("because", Subordinator, &[F::Cause], FiniteClause, Neutral,
           "gives the reason for the main clause",
           &["since", "as", "for"], &["so", "therefore"]),
        fw("since", Subordinator, &[F::Cause, F::Time], FiniteClause, Neutral,
           "gives a reason, or marks a starting point in time",
           &["because", "as"], &["until"]),
        fw("as", Subordinator, &[F::Cause, F::Time, F::Manner, F::Comparison], FiniteClause, Neutral,
           "reason, simultaneity, manner, or the second term of a comparison",
           &["because", "while", "like"], &[]),
        fw("although", Subordinator, &[F::Concession], FiniteClause, Neutral,
           "grants a fact that runs counter to the main clause",
           &["though", "even though", "while"], &["because"]),
        fw("though", Subordinator, &[F::Concession], FiniteClause, Neutral,
           "a lighter 'although'; can also close a sentence adverbially",
           &["although", "even though"], &[]),
        fw("while", Subordinator, &[F::Time, F::Concession, F::Contrast], FiniteClause, Neutral,
           "simultaneity in time, or a concessive/contrastive link",
           &["as", "whereas", "although"], &[]),
        fw("whereas", Subordinator, &[F::Contrast], FiniteClause, Neutral,
           "directly contrasts the two clauses (formal)",
           &["while", "but"], &[]),
        fw("when", Subordinator, &[F::Time], FiniteClause, Neutral,
           "locates the main clause at the time of the subclause",
           &["whenever", "as", "once"], &["before", "after"]),
        fw("whenever", Subordinator, &[F::Time], FiniteClause, Neutral,
           "at any/every time that something happens",
           &["when", "every time"], &[]),
        fw("before", Subordinator, &[F::Time], FiniteClause, Neutral,
           "the main clause precedes the subclause in time",
           &["until"], &["after"]),
        fw("after", Subordinator, &[F::Time], FiniteClause, Neutral,
           "the main clause follows the subclause in time",
           &["once", "when"], &["before"]),
        fw("until", Subordinator, &[F::Time], FiniteClause, Neutral,
           "up to the time that the subclause happens",
           &["till", "before"], &["since"]),
        fw("once", Subordinator, &[F::Time], FiniteClause, Neutral,
           "as soon as / from the moment that",
           &["when", "after", "as soon as"], &[]),
        fw("than", Subordinator, &[F::Comparison], FiniteClause, Neutral,
           "introduces the second term of a comparative ('taller than I am')",
           &["as"], &[]),
        fw("whether", Subordinator, &[F::EmbeddedQuestion, F::Condition], FiniteClause, Neutral,
           "introduces an indirect yes/no question or a two-way condition",
           &["if"], &[]),
        fw("that", Subordinator, &[F::Complementizer], FiniteClause, Neutral,
           "introduces a content clause as complement ('says that it works')",
           &[], &[]),
        fw("lest", Subordinator, &[F::Purpose], FiniteClause, Negative,
           "negative purpose: 'in order that ... not' ('spoke softly lest he wake')",
           &["so that ... not", "for fear that"], &["so that"]),
        fw("provided", Subordinator, &[F::Condition], FiniteClause, Neutral,
           "on the condition that (a stronger, explicit 'if')",
           &["as long as", "if", "providing"], &["unless"]),

        // ======================== DETERMINERS ========================
        fw("the", Determiner, &[F::DefiniteReference], NounPhrase, Neutral,
           "marks the noun as identifiable / already known",
           &["this", "that"], &["a", "an"]),
        fw("a", Determiner, &[F::IndefiniteReference], NounPhrase, Neutral,
           "marks a non-specific singular noun (before a consonant sound)",
           &["an", "one", "some"], &["the"]),
        fw("an", Determiner, &[F::IndefiniteReference], NounPhrase, Neutral,
           "marks a non-specific singular noun (before a vowel sound)",
           &["a", "one", "some"], &["the"]),
        fw("this", Determiner, &[F::Demonstrative], NounPhrase, Neutral,
           "points to a nearby / just-mentioned singular referent",
           &["that", "the"], &["that", "these"]),
        fw("that", Determiner, &[F::Demonstrative], NounPhrase, Neutral,
           "points to a distant singular referent",
           &["this", "the"], &["this", "those"]),
        fw("these", Determiner, &[F::Demonstrative], NounPhrase, Neutral,
           "points to nearby plural referents",
           &["those"], &["those", "this"]),
        fw("those", Determiner, &[F::Demonstrative], NounPhrase, Neutral,
           "points to distant plural referents",
           &["these"], &["these", "that"]),
        fw("some", Determiner, &[F::ExistentialQuantity], NounPhrase, Neutral,
           "an unspecified positive quantity (assertive contexts)",
           &["a few", "several"], &["any", "no"]),
        fw("any", Determiner, &[F::ExistentialQuantity], NounPhrase, Neutral,
           "quantity in non-assertive contexts (questions, negatives, conditions)",
           &["some"], &["no"]),
        fw("every", Determiner, &[F::UniversalQuantity], NounPhrase, Neutral,
           "each member of the set, viewed collectively",
           &["each", "all"], &["no", "some"]),
        fw("each", Determiner, &[F::UniversalQuantity], NounPhrase, Neutral,
           "each member of the set, viewed individually",
           &["every"], &["all"]),
        fw("all", Determiner, &[F::UniversalQuantity], NounPhrase, Neutral,
           "the entire set, taken together",
           &["every"], &["no", "none"]),
        fw("no", Determiner, &[F::NegativeQuantity], NounPhrase, Negative,
           "the empty set — zero of the noun",
           &["none of", "not any"], &["some", "every", "all"]),
        fw("many", Determiner, &[F::PartitiveQuantity], NounPhrase, Neutral,
           "a large count quantity",
           &["a lot of", "numerous"], &["few"]),
        fw("few", Determiner, &[F::PartitiveQuantity], NounPhrase, Negative,
           "a small (and implicitly insufficient) count quantity",
           &["not many"], &["many"]),
        fw("much", Determiner, &[F::PartitiveQuantity], NounPhrase, Neutral,
           "a large mass/uncountable quantity",
           &["a lot of"], &["little"]),
        fw("little", Determiner, &[F::PartitiveQuantity], NounPhrase, Negative,
           "a small (and implicitly insufficient) mass quantity",
           &["not much"], &["much"]),

        // ===================== CORE PREPOSITIONS =====================
        fw("in", Preposition, &[F::Location, F::TemporalRelation], NounPhrase, Neutral,
           "containment in space or time ('in the box', 'in June')",
           &["inside", "within"], &["out of", "on"]),
        fw("on", Preposition, &[F::Location, F::TemporalRelation, F::Topic], NounPhrase, Neutral,
           "contact with a surface, a day, or a subject ('on Monday', 'on grammar')",
           &["upon", "about"], &["off", "under"]),
        fw("at", Preposition, &[F::Location, F::TemporalRelation], NounPhrase, Neutral,
           "a point in space or time ('at the door', 'at noon')",
           &["by"], &[]),
        fw("to", Preposition, &[F::Direction, F::Beneficiary], NounPhrase, Neutral,
           "movement toward a goal, or the recipient of an action",
           &["toward", "into"], &["from"]),
        fw("from", Preposition, &[F::Source], NounPhrase, Neutral,
           "the origin or starting point",
           &["out of", "off"], &["to"]),
        fw("with", Preposition, &[F::Accompaniment, F::Instrument], NounPhrase, Neutral,
           "accompaniment, or the instrument used",
           &["alongside", "using"], &["without"]),
        fw("without", Preposition, &[F::Accompaniment], NounPhrase, Negative,
           "the absence of accompaniment or means",
           &["lacking"], &["with"]),
        fw("by", Preposition, &[F::Agent, F::Instrument, F::Location], NounPhrase, Neutral,
           "the agent of a passive, the means, or proximity",
           &["through", "beside"], &[]),
        fw("of", Preposition, &[F::Possession], NounPhrase, Neutral,
           "possession, composition, or relation ('the roof of the house')",
           &["'s"], &[]),
        fw("for", Preposition, &[F::Beneficiary, F::Purpose], NounPhrase, Neutral,
           "the beneficiary or the purpose ('a gift for you', 'for safety')",
           &["to", "toward"], &["against"]),
        fw("about", Preposition, &[F::Topic], NounPhrase, Neutral,
           "the subject matter ('a book about birds')",
           &["on", "concerning", "regarding"], &[]),
        fw("into", Preposition, &[F::Direction], NounPhrase, Neutral,
           "movement to the inside of something",
           &["to", "in"], &["out of"]),
        fw("through", Preposition, &[F::Direction, F::Instrument], NounPhrase, Neutral,
           "movement from one side to the other, or the means",
           &["via", "by"], &[]),
        fw("during", Preposition, &[F::TemporalRelation], NounPhrase, Neutral,
           "throughout the span of a period",
           &["in", "throughout"], &[]),

        // ======================== DEGREE WORDS ========================
        fw("very", Degree, &[F::Degree], GradableWord, Neutral,
           "intensifies a gradable adjective or adverb to a high degree",
           &["really", "extremely"], &["slightly"]),
        fw("too", Degree, &[F::Degree], GradableWord, Neutral,
           "excessive degree — more than is wanted ('too hot')",
           &["excessively", "overly"], &["enough"]),
        fw("quite", Degree, &[F::Degree], GradableWord, Neutral,
           "a moderating or (with absolutes) a maximising degree",
           &["fairly", "rather"], &[]),
        fw("rather", Degree, &[F::Degree], GradableWord, Neutral,
           "a moderate degree, often mildly negative ('rather cold')",
           &["quite", "somewhat"], &[]),
        fw("so", Degree, &[F::Degree], GradableWord, Neutral,
           "an intensifying degree, often before a result clause ('so tall that')",
           &["very", "such"], &[]),
        fw("enough", Degree, &[F::Degree], GradableWord, Neutral,
           "a sufficient degree — follows its adjective ('tall enough')",
           &["sufficiently"], &["too"]),
        fw("almost", Degree, &[F::Degree], GradableWord, Neutral,
           "nearly but not completely",
           &["nearly", "practically"], &["completely"]),

        // ========================== NEGATORS ==========================
        fw("not", Negator, &[F::Negation], Clause, Negative,
           "reverses the polarity of a verb phrase or clause",
           &["never"], &[]),
        fw("never", Negator, &[F::Negation, F::Time], Clause, Negative,
           "negation across all times — 'at no time'",
           &["not ever"], &["always"]),

        // ====================== INFINITIVE MARKER ======================
        fw("to", InfinitiveMarker, &[F::InfinitiveMarker], ToInfinitive, Neutral,
           "heads a to-infinitive ('wants to go'); not the preposition 'to'",
           &[], &[]),

        // ========================== WH-WORDS ==========================
        fw("who", WhWord, &[F::Interrogative, F::RelativeLink], FiniteClause, Neutral,
           "asks about, or relativises, a human subject",
           &["whom", "that"], &[]),
        fw("whom", WhWord, &[F::Interrogative, F::RelativeLink], FiniteClause, Neutral,
           "asks about, or relativises, a human object (formal)",
           &["who"], &[]),
        fw("whose", WhWord, &[F::Interrogative, F::RelativeLink], FiniteClause, Neutral,
           "asks about, or relativises, a possessor",
           &[], &[]),
        fw("which", WhWord, &[F::Interrogative, F::RelativeLink], FiniteClause, Neutral,
           "asks about, or relativises, a non-human within a known set",
           &["that", "what"], &[]),
        fw("what", WhWord, &[F::Interrogative], FiniteClause, Neutral,
           "asks about a thing from an open set",
           &["which"], &[]),
        fw("where", WhWord, &[F::Interrogative, F::RelativeLink], FiniteClause, Neutral,
           "asks about, or relativises, a place",
           &[], &[]),
        fw("when", WhWord, &[F::Interrogative, F::RelativeLink], FiniteClause, Neutral,
           "asks about, or relativises, a time",
           &[], &[]),
        fw("why", WhWord, &[F::Interrogative], FiniteClause, Neutral,
           "asks about a reason",
           &[], &[]),
        fw("how", WhWord, &[F::Interrogative], FiniteClause, Neutral,
           "asks about manner, means, or degree",
           &[], &[]),

        // ========================= AUXILIARIES =========================
        // Tense/aspect/voice carriers. "do" takes a bare infinitive; "have" a
        // past participle; "be" a predicate (adjective, -ing, participle, or PP).
        fw("do", Auxiliary, &[F::DoSupport], BareInfinitive, Neutral,
           "carries tense/agreement in questions, negatives, and emphasis when no other auxiliary is present",
           &["does", "did"], &[]),
        fw("does", Auxiliary, &[F::DoSupport], BareInfinitive, Neutral,
           "third-person-singular do-support ('does she know?')",
           &["do"], &[]),
        fw("did", Auxiliary, &[F::DoSupport], BareInfinitive, Neutral,
           "past-tense do-support ('did they leave?')",
           &["do"], &[]),
        fw("have", Auxiliary, &[F::PerfectAspect], PastParticiple, Neutral,
           "forms the perfect: completed action with present relevance ('have eaten')",
           &["has", "had"], &[]),
        fw("has", Auxiliary, &[F::PerfectAspect], PastParticiple, Neutral,
           "third-person-singular perfect ('she has gone')",
           &["have"], &[]),
        fw("had", Auxiliary, &[F::PerfectAspect], PastParticiple, Neutral,
           "past perfect: an event before another past event ('had eaten')",
           &["have"], &[]),
        fw("be", Auxiliary, &[F::Copula, F::ProgressiveAspect, F::PassiveVoice], Predicate, Neutral,
           "links a subject to a predicate, or forms the progressive (+ -ing) / passive (+ participle)",
           &["is", "are", "was", "were", "am"], &[]),
        fw("am", Auxiliary, &[F::Copula, F::ProgressiveAspect], Predicate, Neutral,
           "first-person-singular present of 'be'",
           &["be", "is", "are"], &[]),
        fw("is", Auxiliary, &[F::Copula, F::ProgressiveAspect, F::PassiveVoice], Predicate, Neutral,
           "third-person-singular present of 'be'",
           &["be", "are", "am"], &[]),
        fw("are", Auxiliary, &[F::Copula, F::ProgressiveAspect, F::PassiveVoice], Predicate, Neutral,
           "plural / second-person present of 'be'",
           &["be", "is", "am"], &[]),
        fw("was", Auxiliary, &[F::Copula, F::ProgressiveAspect, F::PassiveVoice], Predicate, Neutral,
           "singular past of 'be'",
           &["were", "is"], &[]),
        fw("were", Auxiliary, &[F::Copula, F::ProgressiveAspect, F::PassiveVoice], Predicate, Neutral,
           "plural past of 'be' (and the subjunctive 'if I were')",
           &["was", "are"], &[]),

        // =================== PREPOSITIONS (top-up) ===================
        fw("above", Preposition, &[F::Location], NounPhrase, Neutral,
           "higher than, in space", &["over"], &["below", "under"]),
        fw("below", Preposition, &[F::Location], NounPhrase, Neutral,
           "lower than, in space", &["under", "beneath"], &["above", "over"]),
        fw("under", Preposition, &[F::Location], NounPhrase, Neutral,
           "directly beneath / covered by", &["beneath", "below"], &["over", "above"]),
        fw("over", Preposition, &[F::Location, F::TemporalRelation], NounPhrase, Neutral,
           "above and across, or throughout a span ('over the weekend')", &["above"], &["under"]),
        fw("beneath", Preposition, &[F::Location], NounPhrase, Neutral,
           "underneath (formal)", &["under", "below"], &["above"]),
        fw("between", Preposition, &[F::Location], NounPhrase, Neutral,
           "in the space or relation separating two things", &["amid"], &["among"]),
        fw("among", Preposition, &[F::Location], NounPhrase, Neutral,
           "surrounded by (three or more)", &["amid", "amongst"], &["between"]),
        fw("against", Preposition, &[F::Direction], NounPhrase, Neutral,
           "in contact with, or in opposition to", &[], &["for", "with"]),
        fw("toward", Preposition, &[F::Direction], NounPhrase, Neutral,
           "in the direction of", &["towards", "to"], &["away from"]),
        fw("towards", Preposition, &[F::Direction], NounPhrase, Neutral,
           "in the direction of (British spelling)", &["toward", "to"], &["away from"]),
        fw("upon", Preposition, &[F::Location], NounPhrase, Neutral,
           "on (formal or after certain verbs)", &["on"], &[]),
        fw("within", Preposition, &[F::Location, F::TemporalRelation], NounPhrase, Neutral,
           "inside the limits of (space, time, or a set)", &["inside", "in"], &["beyond", "outside"]),
        fw("beyond", Preposition, &[F::Location], NounPhrase, Neutral,
           "on the far side of; past the limit of", &["past"], &["within"]),
        fw("beside", Preposition, &[F::Location], NounPhrase, Neutral,
           "next to", &["next to", "by"], &[]),
        fw("behind", Preposition, &[F::Location], NounPhrase, Neutral,
           "at the back of", &[], &["in front of", "before"]),
        fw("across", Preposition, &[F::Direction], NounPhrase, Neutral,
           "from one side to the other of", &["over"], &[]),
        fw("along", Preposition, &[F::Direction], NounPhrase, Neutral,
           "following the length of", &[], &[]),
        fw("around", Preposition, &[F::Location, F::Direction], NounPhrase, Neutral,
           "surrounding, or in a circular path", &["round", "about"], &[]),
        fw("near", Preposition, &[F::Location], NounPhrase, Neutral,
           "close to", &["by", "beside"], &["far from"]),
        fw("off", Preposition, &[F::Source], NounPhrase, Neutral,
           "away from a surface or position", &["from"], &["on", "onto"]),
        fw("past", Preposition, &[F::Direction, F::TemporalRelation], NounPhrase, Neutral,
           "beyond a point in space or time ('past noon')", &["beyond", "after"], &["before"]),
        fw("like", Preposition, &[F::Manner, F::Comparison], NounPhrase, Neutral,
           "resembling; in the manner of", &["as"], &["unlike"]),
        fw("unlike", Preposition, &[F::Comparison], NounPhrase, Negative,
           "different from; in contrast to", &[], &["like"]),
        fw("despite", Preposition, &[F::Concession], NounPhrase, Neutral,
           "in spite of — concession before a noun phrase", &["in spite of", "notwithstanding"], &[]),
        fw("besides", Preposition, &[F::Addition], NounPhrase, Neutral,
           "in addition to; apart from", &["in addition to"], &[]),
        fw("via", Preposition, &[F::Direction, F::Instrument], NounPhrase, Neutral,
           "by way of; by means of", &["through", "by"], &[]),
        fw("because of", Preposition, &[F::Cause], NounPhrase, Neutral,
           "the reason, before a noun phrase ('because of the rain')", &["due to", "owing to"], &[]),
        fw("due to", Preposition, &[F::Cause], NounPhrase, Neutral,
           "caused by; because of", &["because of", "owing to"], &[]),
        fw("instead of", Preposition, &[F::Alternative], NounPhrase, Neutral,
           "in place of; as a substitute for", &["rather than", "in place of"], &[]),
        fw("out of", Preposition, &[F::Source], NounPhrase, Neutral,
           "from the inside of; from a source", &["from"], &["into"]),

        // =================== SUBORDINATORS (top-up) ===================
        fw("even if", Subordinator, &[F::Condition, F::Concession], FiniteClause, Neutral,
           "a condition granted for the sake of argument ('even if it fails')",
           &["if"], &[]),
        fw("even though", Subordinator, &[F::Concession], FiniteClause, Neutral,
           "a stronger, emphatic 'although'",
           &["although", "though"], &[]),
        fw("as if", Subordinator, &[F::Manner], FiniteClause, Neutral,
           "in the way it would be if — a hypothetical manner ('acts as if he knows')",
           &["as though", "like"], &[]),
        fw("as though", Subordinator, &[F::Manner], FiniteClause, Neutral,
           "as if — hypothetical manner",
           &["as if"], &[]),
        fw("so that", Subordinator, &[F::Purpose, F::Result], FiniteClause, Neutral,
           "in order that; with the result that",
           &["in order that"], &["lest"]),
        fw("in order that", Subordinator, &[F::Purpose], FiniteClause, Neutral,
           "for the purpose that (formal)",
           &["so that"], &["lest"]),
        fw("in case", Subordinator, &[F::Condition], FiniteClause, Neutral,
           "as a precaution against the possibility that",
           &["lest"], &[]),
        fw("as long as", Subordinator, &[F::Condition, F::Time], FiniteClause, Neutral,
           "provided that; for the whole time that",
           &["provided", "so long as", "if"], &["unless"]),
        fw("now that", Subordinator, &[F::Cause, F::Time], FiniteClause, Neutral,
           "given the new fact that ('now that you're here')",
           &["since", "because"], &[]),
        fw("rather than", Subordinator, &[F::Alternative], FiniteClause, Neutral,
           "in preference to; instead of",
           &["instead of", "sooner than"], &[]),

        // ===================== PRONOUNS + EXPLETIVES =====================
        // Personal (subject / object). "you" and "it" serve both roles.
        fw("i", Pronoun, &[F::PersonalReference], Standalone, Neutral,
           "first-person-singular subject", &["me"], &[]),
        fw("you", Pronoun, &[F::PersonalReference], Standalone, Neutral,
           "second person, subject or object, singular or plural", &[], &[]),
        fw("he", Pronoun, &[F::PersonalReference], Standalone, Neutral,
           "third-person-singular masculine subject", &["him"], &["she", "they"]),
        fw("she", Pronoun, &[F::PersonalReference], Standalone, Neutral,
           "third-person-singular feminine subject", &["her"], &["he", "they"]),
        fw("it", Pronoun, &[F::PersonalReference], Standalone, Neutral,
           "third-person-singular neuter subject or object", &[], &[]),
        fw("we", Pronoun, &[F::PersonalReference], Standalone, Neutral,
           "first-person-plural subject", &["us"], &[]),
        fw("they", Pronoun, &[F::PersonalReference], Standalone, Neutral,
           "third-person-plural (or singular epicene) subject", &["them"], &[]),
        fw("me", Pronoun, &[F::PersonalReference], Standalone, Neutral,
           "first-person-singular object", &["i"], &[]),
        fw("him", Pronoun, &[F::PersonalReference], Standalone, Neutral,
           "third-person-singular masculine object", &["he"], &["her", "them"]),
        fw("her", Pronoun, &[F::PersonalReference, F::PossessiveReference], Standalone, Neutral,
           "third-person-singular feminine object, or possessive determiner ('her book')",
           &["she", "hers"], &[]),
        fw("us", Pronoun, &[F::PersonalReference], Standalone, Neutral,
           "first-person-plural object", &["we"], &[]),
        fw("them", Pronoun, &[F::PersonalReference], Standalone, Neutral,
           "third-person-plural object", &["they"], &[]),
        // Possessive pronouns (independent).
        fw("mine", Pronoun, &[F::PossessiveReference], Standalone, Neutral,
           "belonging to me (independent possessive)", &["my"], &[]),
        fw("yours", Pronoun, &[F::PossessiveReference], Standalone, Neutral,
           "belonging to you", &[], &[]),
        fw("hers", Pronoun, &[F::PossessiveReference], Standalone, Neutral,
           "belonging to her", &[], &[]),
        fw("ours", Pronoun, &[F::PossessiveReference], Standalone, Neutral,
           "belonging to us", &[], &[]),
        fw("theirs", Pronoun, &[F::PossessiveReference], Standalone, Neutral,
           "belonging to them", &[], &[]),
        // Reflexive / emphatic.
        fw("myself", Pronoun, &[F::ReflexiveReference], Standalone, Neutral,
           "reflexive of 'I' — co-refers with the subject", &[], &[]),
        fw("yourself", Pronoun, &[F::ReflexiveReference], Standalone, Neutral,
           "reflexive of singular 'you'", &[], &[]),
        fw("himself", Pronoun, &[F::ReflexiveReference], Standalone, Neutral,
           "reflexive of 'he'", &[], &[]),
        fw("herself", Pronoun, &[F::ReflexiveReference], Standalone, Neutral,
           "reflexive of 'she'", &[], &[]),
        fw("itself", Pronoun, &[F::ReflexiveReference], Standalone, Neutral,
           "reflexive of 'it'", &[], &[]),
        fw("ourselves", Pronoun, &[F::ReflexiveReference], Standalone, Neutral,
           "reflexive of 'we'", &[], &[]),
        fw("themselves", Pronoun, &[F::ReflexiveReference], Standalone, Neutral,
           "reflexive of 'they'", &[], &[]),
        // Indefinite.
        fw("someone", Pronoun, &[F::IndefinitePronoun], Standalone, Neutral,
           "an unspecified person (assertive)", &["somebody"], &["no one", "anyone"]),
        fw("something", Pronoun, &[F::IndefinitePronoun], Standalone, Neutral,
           "an unspecified thing (assertive)", &[], &["nothing", "anything"]),
        fw("anyone", Pronoun, &[F::IndefinitePronoun], Standalone, Neutral,
           "any person (non-assertive: questions, negatives)", &["anybody"], &["no one"]),
        fw("anything", Pronoun, &[F::IndefinitePronoun], Standalone, Neutral,
           "any thing (non-assertive)", &[], &["nothing"]),
        fw("everyone", Pronoun, &[F::IndefinitePronoun, F::UniversalQuantity], Standalone, Neutral,
           "every person", &["everybody"], &["no one"]),
        fw("everything", Pronoun, &[F::IndefinitePronoun, F::UniversalQuantity], Standalone, Neutral,
           "every thing", &[], &["nothing"]),
        fw("nobody", Pronoun, &[F::IndefinitePronoun, F::NegativeQuantity], Standalone, Negative,
           "no person", &["no one"], &["everyone", "somebody"]),
        fw("nothing", Pronoun, &[F::IndefinitePronoun, F::NegativeQuantity], Standalone, Negative,
           "no thing", &[], &["everything", "something"]),
        fw("none", Pronoun, &[F::IndefinitePronoun, F::NegativeQuantity], Standalone, Negative,
           "not any of a set", &["no one"], &["all", "some"]),
        fw("one", Pronoun, &[F::IndefinitePronoun], Standalone, Neutral,
           "a generic person, or a substitute for a countable noun ('the red one')",
           &["you"], &[]),
        // Reciprocal.
        fw("each other", Pronoun, &[F::ReciprocalReference], Standalone, Neutral,
           "mutual reference between two parties", &["one another"], &[]),
        // Expletives.
        fw("there", Expletive, &[F::ExistentialThere], Standalone, Neutral,
           "existential subject placeholder ('there is a problem'); not the place adverb",
           &[], &[]),
        fw("it", Expletive, &[F::DummyIt], Standalone, Neutral,
           "dummy subject for weather/time/distance or an extraposed clause ('it is raining', 'it seems that ...')",
           &[], &[]),

        // ==================== CONJUNCTIVE ADVERBS ====================
        fw("however", ConjunctiveAdverb, &[F::Contrast], SentenceLink, Neutral,
           "links with a contrast to the previous sentence", &["nevertheless", "but"], &["therefore"]),
        fw("therefore", ConjunctiveAdverb, &[F::Result], SentenceLink, Neutral,
           "links a conclusion to its premise", &["thus", "hence", "so"], &["however"]),
        fw("thus", ConjunctiveAdverb, &[F::Result], SentenceLink, Neutral,
           "as a result; in this way", &["therefore", "hence"], &[]),
        fw("hence", ConjunctiveAdverb, &[F::Result], SentenceLink, Neutral,
           "for this reason (formal)", &["therefore", "thus"], &[]),
        fw("moreover", ConjunctiveAdverb, &[F::Addition], SentenceLink, Neutral,
           "adds a further, reinforcing point", &["furthermore", "besides"], &[]),
        fw("furthermore", ConjunctiveAdverb, &[F::Addition], SentenceLink, Neutral,
           "adds a further point (formal)", &["moreover"], &[]),
        fw("nevertheless", ConjunctiveAdverb, &[F::Concession], SentenceLink, Neutral,
           "concedes the previous point yet asserts the main one", &["nonetheless", "still"], &[]),
        fw("nonetheless", ConjunctiveAdverb, &[F::Concession], SentenceLink, Neutral,
           "in spite of that", &["nevertheless"], &[]),
        fw("otherwise", ConjunctiveAdverb, &[F::Condition], SentenceLink, Neutral,
           "or else — the consequence if the condition fails", &["or else"], &[]),
        fw("instead", ConjunctiveAdverb, &[F::Alternative], SentenceLink, Neutral,
           "as an alternative to what was said", &["rather"], &[]),
        fw("meanwhile", ConjunctiveAdverb, &[F::Time], SentenceLink, Neutral,
           "at the same time; in the interim", &["in the meantime"], &[]),
        fw("consequently", ConjunctiveAdverb, &[F::Result], SentenceLink, Neutral,
           "as a consequence", &["therefore", "as a result"], &[]),

        // ====================== FOCUSING ADVERBS ======================
        fw("only", FocusAdverb, &[F::Focus], FocusedConstituent, Neutral,
           "restricts focus to the marked constituent and no other", &["just", "merely"], &[]),
        fw("even", FocusAdverb, &[F::Focus], FocusedConstituent, Neutral,
           "marks the focus as surprising or extreme", &[], &[]),
        fw("also", FocusAdverb, &[F::Focus, F::Addition], FocusedConstituent, Neutral,
           "adds the focus to what was already asserted", &["too", "as well"], &[]),
        fw("just", FocusAdverb, &[F::Focus], FocusedConstituent, Neutral,
           "exactly / only — a restrictive focus", &["only", "simply"], &[]),
        fw("merely", FocusAdverb, &[F::Focus], FocusedConstituent, Neutral,
           "only; nothing more than", &["just", "only", "simply"], &[]),
        fw("simply", FocusAdverb, &[F::Focus], FocusedConstituent, Neutral,
           "just; plainly", &["merely", "just"], &[]),
        fw("hardly", FocusAdverb, &[F::Negation], FocusedConstituent, Negative,
           "almost not — an approximate negator", &["scarcely", "barely"], &[]),
        fw("barely", FocusAdverb, &[F::Negation], FocusedConstituent, Negative,
           "only just; almost not", &["hardly", "scarcely"], &[]),
        fw("scarcely", FocusAdverb, &[F::Negation], FocusedConstituent, Negative,
           "almost not (formal)", &["hardly", "barely"], &[]),
        fw("seldom", FocusAdverb, &[F::Negation, F::Time], FocusedConstituent, Negative,
           "almost never; rarely", &["rarely"], &["often"]),
        fw("rarely", FocusAdverb, &[F::Negation, F::Time], FocusedConstituent, Negative,
           "not often", &["seldom"], &["often"]),

        // ======================== CORRELATIVES ========================
        fw("either...or", Correlative, &[F::Alternative], Coordinand, Neutral,
           "paired connective offering two alternatives ('either stay or go')",
           &["or"], &["neither...nor"]),
        fw("neither...nor", Correlative, &[F::NegativeAlternative], Coordinand, Negative,
           "paired connective excluding both alternatives ('neither here nor there')",
           &["nor"], &["either...or"]),
        fw("both...and", Correlative, &[F::Addition], Coordinand, Neutral,
           "paired connective joining two elements emphatically",
           &["and"], &[]),
        fw("not only...but also", Correlative, &[F::Addition], Coordinand, Neutral,
           "paired connective adding an emphatic second element",
           &["and", "as well as"], &[]),
    ]
});

/// A word -> index map so `get` is O(1). Because a few spellings are shared
/// across categories (e.g. "that" is both a subordinator and a determiner; "for"
/// both a coordinator and a preposition; "to" both a preposition and the
/// infinitive marker), the map records the FIRST entry for a spelling and
/// `get_all` returns every entry.
static BY_WORD: Lazy<HashMap<&'static str, usize>> = Lazy::new(|| {
    let mut m = HashMap::new();
    for (i, w) in FUNCTION_WORDS.iter().enumerate() {
        m.entry(w.word).or_insert(i);
    }
    m
});

/// Every function word in the table.
pub fn all() -> &'static [FunctionWord] {
    &FUNCTION_WORDS
}

/// Look up a function word by spelling (case-insensitive). Returns the primary
/// entry when a spelling is shared across categories; use `get_all` for every
/// reading.
pub fn get(word: &str) -> Option<&'static FunctionWord> {
    let w = word.trim().to_lowercase();
    BY_WORD.get(w.as_str()).map(|&i| &FUNCTION_WORDS[i])
}

/// Every entry for a spelling — a spelling like "that" or "for" appears under
/// more than one category.
pub fn get_all(word: &str) -> Vec<&'static FunctionWord> {
    let w = word.trim().to_lowercase();
    FUNCTION_WORDS.iter().filter(|e| e.word == w).collect()
}

/// All function words in a category.
pub fn by_category(category: Category) -> Vec<&'static FunctionWord> {
    FUNCTION_WORDS.iter().filter(|e| e.category == category).collect()
}

/// Every function word that can serve `f`, primary-function entries first so the
/// most typical choice is at the front.
pub fn by_function(f: Function) -> Vec<&'static FunctionWord> {
    let mut v: Vec<&'static FunctionWord> =
        FUNCTION_WORDS.iter().filter(|e| e.serves(f)).collect();
    v.sort_by_key(|e| if e.primary() == f { 0 } else { 1 });
    v
}

/// The canonical function word for a communicative intent — the word whose
/// *primary* function is `f`, else the first word that serves `f` at all. This
/// is the deliberate alternative to picking a random word from a POS bucket:
/// `select(Function::Obligation)` -> "must", `select(NegativeCondition)` ->
/// "unless".
pub fn select(f: Function) -> Option<&'static FunctionWord> {
    FUNCTION_WORDS
        .iter()
        .find(|e| e.primary() == f)
        .or_else(|| FUNCTION_WORDS.iter().find(|e| e.serves(f)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn known_words_resolve_to_the_expected_function() {
        assert_eq!(get("must").unwrap().primary(), Function::Obligation);
        assert_eq!(get("can").unwrap().primary(), Function::Ability);
        assert_eq!(get("unless").unwrap().primary(), Function::NegativeCondition);
        assert_eq!(get("because").unwrap().primary(), Function::Cause);
        assert_eq!(get("the").unwrap().primary(), Function::DefiniteReference);
        assert_eq!(get("very").unwrap().primary(), Function::Degree);
    }

    #[test]
    fn lookup_is_case_insensitive_and_trims() {
        assert_eq!(get("  MUST ").unwrap().word, "must");
    }

    #[test]
    fn return_is_not_a_function_word() {
        // "return" is a lexical verb; it must not have leaked into the KB.
        assert!(get("return").is_none());
    }

    #[test]
    fn select_by_intent_returns_the_canonical_word() {
        assert_eq!(select(Function::Obligation).unwrap().word, "must");
        assert_eq!(select(Function::Ability).unwrap().word, "can");
        assert_eq!(select(Function::NegativeCondition).unwrap().word, "unless");
        assert_eq!(select(Function::DefiniteReference).unwrap().word, "the");
    }

    #[test]
    fn every_modal_licenses_an_infinitive() {
        for m in by_category(Category::Modal) {
            assert!(
                matches!(m.frame, Frame::BareInfinitive | Frame::ToInfinitive),
                "modal {} should license an infinitive, got {:?}",
                m.word, m.frame,
            );
        }
    }

    #[test]
    fn every_subordinator_licenses_a_finite_clause() {
        for s in by_category(Category::Subordinator) {
            assert_eq!(
                s.frame, Frame::FiniteClause,
                "subordinator {} should head a finite clause", s.word,
            );
        }
    }

    #[test]
    fn negative_words_are_tagged_negative() {
        for w in ["not", "never", "no", "nor", "unless", "lest", "without"] {
            assert_eq!(
                get(w).unwrap().polarity, Polarity::Negative,
                "{} should be negative polarity", w,
            );
        }
    }

    #[test]
    fn unless_and_if_are_mutual_contrasts() {
        assert!(get("unless").unwrap().contrast.contains(&"if"));
        assert!(get("if").unwrap().contrast.contains(&"unless"));
    }

    #[test]
    fn shared_spellings_have_multiple_readings() {
        // "that": subordinator (complementiser) + determiner (demonstrative).
        let readings = get_all("that");
        assert!(readings.len() >= 2, "'that' should have >=2 readings");
        assert!(readings.iter().any(|r| r.category == Category::Subordinator));
        assert!(readings.iter().any(|r| r.category == Category::Determiner));
    }

    #[test]
    fn by_function_puts_primary_senses_first() {
        let obligation = by_function(Function::Obligation);
        assert_eq!(obligation[0].word, "must", "must is the primary obligation word");
    }

    #[test]
    fn auxiliaries_carry_tense_aspect_voice() {
        assert_eq!(get("do").unwrap().primary(), Function::DoSupport);
        assert!(get("have").unwrap().serves(Function::PerfectAspect));
        assert_eq!(get("have").unwrap().frame, Frame::PastParticiple);
        let be = get("be").unwrap();
        assert!(be.serves(Function::ProgressiveAspect));
        assert!(be.serves(Function::PassiveVoice));
        assert!(be.serves(Function::Copula));
    }

    #[test]
    fn pronouns_and_expletives_are_present() {
        assert_eq!(get("she").unwrap().category, Category::Pronoun);
        assert_eq!(get("myself").unwrap().primary(), Function::ReflexiveReference);
        assert_eq!(get("someone").unwrap().primary(), Function::IndefinitePronoun);
        assert_eq!(get("each other").unwrap().primary(), Function::ReciprocalReference);
        // "it" is both a personal pronoun and a dummy expletive.
        let it = get_all("it");
        assert!(it.iter().any(|r| r.category == Category::Pronoun));
        assert!(it.iter().any(|r| r.category == Category::Expletive));
        assert_eq!(get("there").unwrap().primary(), Function::ExistentialThere);
    }

    #[test]
    fn negative_indefinites_and_approximators_are_negative() {
        for w in ["nobody", "nothing", "none", "hardly", "barely", "scarcely", "seldom"] {
            assert_eq!(
                get(w).unwrap().polarity, Polarity::Negative,
                "{} should be negative polarity", w,
            );
        }
    }

    #[test]
    fn conjunctive_and_focus_adverbs_reuse_clause_functions() {
        assert_eq!(get("however").unwrap().category, Category::ConjunctiveAdverb);
        assert!(get("however").unwrap().serves(Function::Contrast));
        assert!(get("therefore").unwrap().serves(Function::Result));
        assert_eq!(get("only").unwrap().primary(), Function::Focus);
    }

    #[test]
    fn multiword_function_words_resolve() {
        assert_eq!(get("because of").unwrap().primary(), Function::Cause);
        assert_eq!(get("so that").unwrap().category, Category::Subordinator);
        assert_eq!(get("either...or").unwrap().category, Category::Correlative);
        assert!(get("neither...nor").unwrap().serves(Function::NegativeAlternative));
    }

    #[test]
    fn canonical_selections_survive_the_expansion() {
        // The core words were authored before the batches, so `select` must still
        // return them as canonical rather than a newly-added synonym.
        assert_eq!(select(Function::Obligation).unwrap().word, "must");
        assert_eq!(select(Function::Contrast).unwrap().word, "but");
        assert_eq!(select(Function::Result).unwrap().word, "so");
        assert_eq!(select(Function::Addition).unwrap().word, "and");
    }
}
