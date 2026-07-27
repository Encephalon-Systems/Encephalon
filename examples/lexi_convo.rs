// examples/lexi_convo.rs - A conversational Lexi that speaks its own sentences.
//
// Run with:  cargo run --example lexi_convo --features ml
//
// A simple factual question — arithmetic, a science fact, a definition, a
// synonym/antonym — is answered for real from the knowledge base (`answer::answer`).
// For everything else, Lexi speaks a sentence it GENERATES itself via the
// quarantined textgen model — sampled as a POS skeleton, realized from the live
// lexicon, then filtered to be grammatical (Validator) and semantically plausible
// (the tag-aware coherence checker). The convo dialogue-act classifier reads each
// user turn so Lexi can frame its self-composed reply to fit the move (greeting,
// statement, farewell…).
//
// This is an ml-only example (`required-features = ["ml"]`): the generator is the
// whole point, so there is no rule-only fallback path.

// Pull in the two sealed model modules without touching src/lib.rs.
#[path = "../src/textgen/mod.rs"]
mod textgen;
#[path = "../src/convo/mod.rs"]
mod convo;

use std::io::{self, BufRead, Write};

use colored::*;
use rand::Rng;

use lexicon_grammaticae::lexicon::semantics::CoherenceChecker;
use lexicon_grammaticae::lexicon::thesaurus;
use lexicon_grammaticae::{answer, init_patterns, Lexicon, Validator, WordType};

use convo::guard::Understanding;
use convo::Act;

fn main() {
    // Build the lexicon and grammar, then a validator over them.
    let mut lexicon = Lexicon::new();
    lexicon.load_all();
    init_patterns(&mut lexicon);
    let validator = Validator::new(&lexicon);

    // convo: understands each user turn (a confident dialogue-act read lets Lexi
    // frame its reply). Optional — without it Lexi still talks, just unframed.
    let convo_model = convo::train::load(convo::MODEL_PATH, convo::features::FEATURE_DIM);
    match &convo_model {
        Some(_) => println!("{}", "(understanding model loaded — I'll read each turn's intent)".dimmed()),
        None => println!("{}", "(no understanding model — run: cargo run --example convo --features ml)".dimmed()),
    }

    // textgen: the generator that gives Lexi its own voice. Without it there is
    // nothing to say, so we stop.
    let textgen_model = textgen::train::load(textgen::MODEL_PATH);
    let realizer = textgen::realize::Realizer::from_lexicon(&lexicon);
    let Some(textgen_model) = textgen_model else {
        println!(
            "{}",
            "(no text generator yet — train one first: cargo run --example textgen --features ml)".yellow()
        );
        return;
    };
    println!("{}", "(text generator loaded — every sentence below is one I compose myself)".dimmed());

    let mut rng = rand::thread_rng();

    println!();
    println!("┌──────────────────────────────────────────────────────┐");
    println!("│  Lexi — I answer simple questions; otherwise I speak │");
    println!("│  in sentences I compose myself                       │");
    println!("│  :gen for one sentence  ·  quit to leave             │");
    println!("└──────────────────────────────────────────────────────┘");
    println!();

    let stdin = io::stdin();
    let mut stdout = io::stdout();
    // Conversational memory for the whole session, so follow-up turns ("tell me
    // more about it", "and a cat", "an antonym") resolve against what was just
    // discussed instead of being answered as bare statements.
    let mut convo_ctx = answer::Context::new();

    loop {
        print!("{} ", "you  >".green().bold());
        let _ = stdout.flush();

        let mut line = String::new();
        match stdin.lock().read_line(&mut line) {
            Ok(0) => break, // EOF (Ctrl-D)
            Ok(_) => {}
            Err(_) => break,
        }
        let input = line.trim();
        if input.is_empty() {
            continue;
        }
        if matches!(input.to_lowercase().as_str(), "quit" | "exit" | ":quit" | ":q") {
            // Even the farewell is self-composed.
            speak(&textgen_model, &realizer, &validator, &mut rng, "Goodbye —", 1, None);
            break;
        }

        // `:gen` — compose and speak one fresh sentence, with no conversational
        // framing. This is a COMMAND, not a conversational turn, so it must be
        // dispatched BEFORE the classifier: ":gen" is not a sentence, so convo
        // reads it as a confident Affirm and `frame_for` prefixes the reply with
        // "Agreed.". (The command was lost when lexi_chat.rs became this file.)
        if matches!(input.to_lowercase().as_str(), ":gen" | "gen") {
            match generate(&textgen_model, &realizer, &validator, &mut rng) {
                Some(s) => print_reply(&s),
                None => print_reply("I couldn't compose a sentence that time — try again."),
            }
            continue;
        }

        // Read the user's move (a dim aside) so a fallback reply can be framed.
        let understanding = convo_model
            .as_ref()
            .map(|m| convo::guard::understand(m, &validator, input));
        if let Some(u) = understanding {
            print_understanding(u);
        }

        // Lexi's conversational backbone: the rule engine handles the human moves
        // — greetings, thanks, identity, "how are you", a real knowledge-base
        // answer (arithmetic, a science fact, a definition), or a reflective
        // follow-up to a personal statement. That is how Lexi talks like a person.
        let rule_reply = answer::reply_in_context(&mut convo_ctx, &lexicon, &validator, input);
        if is_grammar_feedback(&rule_reply) {
            // The rules had no real conversational content (a bare statement or a
            // non-parse). Rather than grade the user's grammar, Lexi answers in a
            // sentence it composes itself, framed to the dialogue act — and
            // grounded in the turn's TOPIC when the knowledge base knows one.
            let act = understanding.and_then(Understanding::confident_act);
            let (lead, count) = frame_for(act);
            let topic = topic_of(&lexicon, input);
            speak(&textgen_model, &realizer, &validator, &mut rng, lead, count, topic);
        } else if rule_reply == "Tell me more about that." {
            // The reflective fallback carries no content — when the turn named
            // a topic the dictionary knows, say something true about it first.
            match topic_of(&lexicon, input)
                .and_then(|t| say_about(&t, &validator, &mut rng))
            {
                Some(s) => print_reply(&format!("{s} {rule_reply}")),
                None => print_reply(&rule_reply),
            }
        } else {
            print_reply(&rule_reply);
        }
    }
}

/// Compose `count` fresh sentences and print them behind a short `lead` framing,
/// so the whole reply is Lexi's own generated language. When the turn carried a
/// TOPIC the knowledge base knows, the first sentence is composed FROM that
/// knowledge (intent-driven) rather than sampled at random — and it clears the
/// same validator + sense gate as everything else.
fn speak<R: Rng>(
    model: &textgen::train::InferModel,
    realizer: &textgen::realize::Realizer,
    validator: &Validator,
    rng: &mut R,
    lead: &str,
    count: usize,
    topic: Option<Topic>,
) {
    let mut parts = Vec::new();
    if let Some(t) = topic {
        // Fill the whole reply from knowledge about the topic when possible —
        // a random filler sentence after a grounded one ("Forest means woods.
        // Certainly my ten mechanics should be by a garden…") re-seeds the
        // very noise the intent layer exists to remove.
        parts.extend(say_many(&t, validator, count));
    }
    while parts.len() < count {
        match generate(model, realizer, validator, rng) {
            Some(s) => parts.push(s),
            None => break,
        }
    }
    let body = if parts.is_empty() {
        "… I couldn't compose a clean sentence just now — try me again?".to_string()
    } else {
        parts.join(" ")
    };
    print_reply(&format!("{lead} {body}"));
}

// ── Intent: ground the reply in a topic instead of a random skeleton ────────
//
// The free generator speaks grammatically but about nothing in particular. The
// intent layer inverts the pipeline: pick the TOPIC noun from the user's turn,
// ask the knowledge base what it actually knows about it (taxonomy hypernyms,
// synonyms, its semantic kind), compose candidate sentences from that
// knowledge, and keep the first that clears the usual gate. So "i like music"
// draws "Music is an art." — a sentence that is both well-formed and TRUE.

/// A topic and what the dictionary knows about it.
struct Topic {
    /// Singular surface form ("dog", "music").
    word: String,
    entry: thesaurus::LexicalEntry,
    /// Mass/abstract nouns take no article ("Music is an art", not "A music…").
    mass: bool,
}

/// Extract the turn's topic: the LAST alphabetic token the lexicon knows as a
/// noun and the dictionary has an entry for (topics tend to sit at the end of
/// a statement: "i like music", "tell me about dogs").
fn topic_of(lexicon: &Lexicon, input: &str) -> Option<Topic> {
    let tokens: Vec<String> = input
        .split_whitespace()
        .map(|w| {
            w.trim_matches(|c: char| !c.is_ascii_alphabetic())
                .to_lowercase()
        })
        .filter(|w| w.len() >= 3)
        .collect();
    // Two passes: prefer the last noun the taxonomy can CLASSIFY (a hypernym
    // statement beats a personal frame — "i saw a tiger at the zoo" should
    // pick the tiger, not the zoo), then settle for any noun with an entry.
    for require_taxonomy in [true, false] {
        for tok in tokens.iter().rev() {
            // Singularize a plural mention so the lookup and the composed
            // sentences use the lemma ("dogs" → dog).
            let singular = if lexicon.has_type(tok, &WordType::NounSg) {
                tok.clone()
            } else if lexicon.has_type(tok, &WordType::NounPl) {
                let s = tok
                    .strip_suffix("ies")
                    .map(|st| format!("{st}y"))
                    .or_else(|| tok.strip_suffix("es").map(str::to_string))
                    .or_else(|| tok.strip_suffix('s').map(str::to_string))
                    .unwrap_or_else(|| tok.clone());
                if lexicon.has_type(&s, &WordType::NounSg) { s } else { continue }
            } else {
                continue;
            };
            let Some(entry) = thesaurus::lookup(&singular) else { continue };
            let has_taxonomy = !entry.hypernyms.is_empty() || !entry.ancestors.is_empty();
            if require_taxonomy && !has_taxonomy {
                continue;
            }
            if !has_taxonomy && entry.synonyms().is_empty() {
                continue; // the dictionary has nothing to SAY about it
            }
            let mass = is_mass_topic(&singular);
            return Some(Topic { word: singular, entry, mass });
        }
    }
    None
}

/// Whether a topic reads as a mass/abstract noun (no indefinite article).
fn is_mass_topic(word: &str) -> bool {
    use lexicon_grammaticae::lexicon::semantics::{get_semantic_field, SemanticField::*};
    matches!(
        get_semantic_field(word),
        Liquid | Emotion | Thought | Quality | Quantity | Time | Weather
            | Education | Work | Law | Medicine
    ) || matches!(
        word,
        "music" | "art" | "water" | "food" | "bread" | "rice" | "snow" | "rain"
            | "furniture" | "equipment" | "clothing" | "jewelry" | "cutlery" | "luggage"
            | "nature" | "wildlife" | "scenery" | "weather"
    )
}

/// "a" or "an" by leading sound (first-letter approximation).
fn article(word: &str) -> &'static str {
    match word.chars().next() {
        Some('a' | 'e' | 'i' | 'o' | 'u') => "an",
        _ => "a",
    }
}

/// Compose one sentence ABOUT the topic (the most substantial gated candidate).
fn say_about<R: Rng>(topic: &Topic, validator: &Validator, _rng: &mut R) -> Option<String> {
    say_many(topic, validator, 1).into_iter().next()
}

/// Compose up to `n` DISTINCT sentences about the topic from what the
/// dictionary knows, each clearing the validator + sense gate. Candidates, in
/// rough order of substance:
///   1. taxonomy:  "A dog is an animal." / "Music is an art."
///   2. synonym:   "Valor means courage."
///   3. antonym:   "The opposite of courage is cowardice."
///   4. personal:  "I like music." / "I like the garden."
fn say_many(topic: &Topic, validator: &Validator, n: usize) -> Vec<String> {
    let t = &topic.word;
    let mut candidates: Vec<String> = Vec::new();

    // Taxonomy statements — immediate hypernyms first, then ancestors, so a
    // two-sentence reply can climb the tree ("A lion is a mammal. A lion is
    // an animal.").
    let mut kinds: Vec<&String> = topic.entry.hypernyms.iter().collect();
    kinds.extend(topic.entry.ancestors.iter());
    kinds.retain(|k| !k.contains(' ') && k.as_str() != t);
    kinds.dedup();
    for k in kinds.iter().take(2) {
        // The hypernym needs its own mass check: "A sofa is furniture",
        // never "a furniture".
        let kind = if is_mass_topic(k) {
            (*k).clone()
        } else {
            format!("{} {k}", article(k))
        };
        if topic.mass {
            candidates.push(format!("{t} is {kind}"));
        } else {
            candidates.push(format!("{} {t} is {kind}", article(t)));
        }
    }

    // Synonym gloss — single-token synonyms only.
    if let Some(syn) = topic
        .entry
        .synonyms()
        .iter()
        .find(|s| !s.contains(' ') && s.as_str() != t)
    {
        candidates.push(format!("{t} means {syn}"));
    }

    // Antonym gloss.
    if let Some(ant) = topic
        .entry
        .antonyms()
        .iter()
        .find(|s| !s.contains(' ') && s.as_str() != t)
    {
        candidates.push(format!("the opposite of {t} is {ant}"));
    }

    // Personal frames — always sayable, lowest substance.
    if topic.mass {
        candidates.push(format!("i like {t}"));
        candidates.push(format!("we love {t}"));
    } else {
        candidates.push(format!("i like the {t}"));
        candidates.push(format!("i saw {} {t} today", article(t)));
    }

    let coherence = CoherenceChecker::new();
    let mut out = Vec::new();
    for s in candidates {
        if out.len() >= n {
            break;
        }
        if !validator.is_valid(&s) {
            continue;
        }
        let words: Vec<String> = s.split_whitespace().map(str::to_string).collect();
        let tags = validator.get_tags(&s);
        if tags.len() == words.len() {
            if let Some(res) = coherence.check_tagged(&words, &tags) {
                if !res.plausible {
                    continue;
                }
            }
        }
        out.push(capitalize(&s));
    }
    out
}

/// The canned grammar-feedback lines `answer::reply` falls back to when a turn
/// is neither small talk, a knowledge query, nor a reflectable statement. When
/// Lexi would otherwise say one of these (which just grades the user's grammar),
/// it speaks a self-composed sentence instead — that keeps the conversation
/// feeling like a chat rather than a proofreading service.
const GRAMMAR_FEEDBACK: &[&str] = &[
    "That's a well-formed question.",
    "A valid exclamation!",
    "Noted — a valid statement.",
    "I follow, though some words are unfamiliar.",
    "Understood.",
    "Hmm — that doesn't parse as a grammatical sentence. Try rephrasing it?",
];

/// Whether `reply` is one of the bare grammar-feedback fallbacks (vs. real
/// conversational content).
fn is_grammar_feedback(reply: &str) -> bool {
    GRAMMAR_FEEDBACK.contains(&reply)
}

/// A short, act-appropriate lead phrase plus how many sentences to compose. The
/// lead is canned framing; the sentences after it are always self-generated.
fn frame_for(act: Option<Act>) -> (&'static str, usize) {
    match act {
        Some(Act::Greeting) => ("Hello there!", 1),
        Some(Act::Farewell) => ("Take care —", 1),
        Some(Act::Thanks) => ("My pleasure.", 1),
        Some(Act::Wellbeing) => ("I'm well, thanks for asking.", 1),
        Some(Act::Identity) => ("I'm Lexi — I only speak sentences I compose myself, like this:", 1),
        Some(Act::Capability) => ("Here's the sort of thing I can say:", 1),
        Some(Act::Affirm) => ("Agreed.", 1),
        Some(Act::Negate) => ("Fair enough.", 1),
        Some(Act::Question) => ("Let me put it this way:", 2),
        Some(Act::Statement) => ("I see. In my own words:", 1),
        None => ("Hm.", 1),
    }
}

/// Print a reply with a "lexi >" prefix.
fn print_reply(reply: &str) {
    println!("{} {}", "lexi >".magenta().bold(), reply.cyan().bold());
    println!();
}

/// A dim aside showing how convo read the user's turn.
fn print_understanding(u: Understanding) {
    let line = match u {
        Understanding::Act { act, confidence } => {
            format!("· understood as {} ({:.0}%)", convo::act_name(act), confidence * 100.0)
        }
        Understanding::Uncertain { best, confidence } => {
            format!("· read as {} but unsure ({:.0}%)", convo::act_name(best), confidence * 100.0)
        }
        Understanding::Empty => return,
    };
    println!("       {}", line.dimmed());
}

/// Compose one fresh sentence: sample a clause skeleton, realize it with lexicon
/// words, and keep the first that is both grammatical and semantically plausible.
fn generate<R: Rng>(
    model: &textgen::train::InferModel,
    realizer: &textgen::realize::Realizer,
    validator: &Validator,
    rng: &mut R,
) -> Option<String> {
    let coherence = CoherenceChecker::new();
    for _ in 0..400 {
        let skel = textgen::train::sample(model, rng, 1.0, 14);
        if !is_clause(&skel) {
            continue;
        }
        for _ in 0..6 {
            let words = realizer.realize(&skel, rng);
            // No content word twice in one sentence ("followed and followed",
            // "by her park by a park") — repetition reads mechanical.
            let mut seen = std::collections::HashSet::new();
            if words
                .iter()
                .any(|w| w.chars().count() > 3 && !seen.insert(w.to_lowercase()))
            {
                continue;
            }
            let sentence = words.join(" ");
            if !validator.is_valid(&sentence) {
                continue;
            }
            // Reject implausible compositions. Judge against the validator's
            // *resolved* tags, not the sampled skeleton: a realized word can be a
            // homograph the validator tags differently than the slot it filled
            // (e.g. "stone" → Adjective), and the coherence checker must see the
            // same subject/verb the rest of the engine does or it would miss the
            // anomaly. None means the checker had no opinion, which we accept.
            let tags = validator.get_tags(&sentence);
            if tags.len() == words.len() {
                if let Some(res) = coherence.check_tagged(&words, &tags) {
                    if !res.plausible {
                        continue;
                    }
                }
            }
            return Some(capitalize(&sentence));
        }
    }
    None
}

/// Whether a sampled skeleton is shaped like something worth saying:
/// - the first clause has a subject before a finite verb;
/// - EVERY conjunct contains a verb — a verbless trailing conjunct realizes
///   as a dangling NP ("they were writing but her heavy opinion");
/// - no conjunct carries two present-tense/be predicates — the matcher
///   accepts some such strings via exotic patterns, but they read broken
///   ("our rats meet the basket with a good cable were a pew").
fn is_clause(skel: &[WordType]) -> bool {
    use WordType::*;
    let subj = skel.iter().position(|t| matches!(t, NounSg | NounPl | PronounSubj | PronounSg3));
    let verb = skel.iter().position(|t| matches!(t, VerbSg | VerbPl | VerbPast | VerbBe));
    if !matches!((subj, verb), (Some(s), Some(v)) if s < v) {
        return false;
    }
    // Declaratives only: a question word mid-skeleton realizes as a broken
    // pseudo-relative ("…eating bread what move my plan").
    if skel.iter().any(|t| matches!(t, QuestionWord)) {
        return false;
    }
    for segment in skel.split(|t| matches!(t, Conjunction)) {
        let any_verb = segment
            .iter()
            .any(|t| matches!(t, VerbSg | VerbPl | VerbBase | VerbPast | VerbIng | VerbBe));
        if !any_verb {
            return false;
        }
        // At most one finite predicate per conjunct — with a single exception
        // for the adjacent aux+participle pair of a perfect or passive
        // ("have eaten", "was cleaned"). Anything else ("they followed follow
        // that cup", "…with a good cable were a pew") reads broken even when
        // an exotic pattern matches it.
        let finite: Vec<usize> = segment
            .iter()
            .enumerate()
            .filter(|(_, t)| matches!(t, VerbSg | VerbPl | VerbBe | VerbPast))
            .map(|(i, _)| i)
            .collect();
        let ok = match finite.as_slice() {
            [] | [_] => true,
            [a, b] => {
                *b == a + 1
                    && matches!(segment[*a], VerbSg | VerbPl | VerbBe)
                    && matches!(segment[*b], VerbPast)
            }
            _ => false,
        };
        if !ok {
            return false;
        }
        // No NP pileups or misplaced subject pronouns: a noun/object-pronoun
        // followed by a fresh determiner ("stopped that builder her pecan",
        // "helps them a patty"), or a subject pronoun right after a noun
        // ("her conductor they stopped…") or a verb ("were waiting they"),
        // realizes as word salad. (Real ditransitives are sacrificed — worth
        // it here.)
        for w in segment.windows(2) {
            let np_left = matches!(w[0], NounSg | NounPl | ProperNoun | PronounObj);
            let verb_left =
                matches!(w[0], VerbSg | VerbPl | VerbBase | VerbPast | VerbIng | VerbBe);
            match w[1] {
                Determiner | Number if np_left => return false,
                PronounSubj if np_left || verb_left => return false,
                _ => {}
            }
        }
        // Never end a conjunct on a dangling preposition, determiner,
        // auxiliary, or bare copula ("…that valley with.", "…on my corner
        // will.", "that panther is.").
        if matches!(
            segment.iter().rev().find(|t| !matches!(t, Adverb)),
            Some(Preposition) | Some(Determiner) | Some(Auxiliary) | Some(VerbBe)
        ) {
            return false;
        }
        // Skeleton-level subject-verb number agreement: a singular subject
        // with a VerbPl slot (or plural with VerbSg) realizes as "my plumber
        // play songs" — sometimes the resolver even re-reads such a string as
        // a different (valid) parse, so it must never be generated at all.
        // Skipped when an auxiliary intervenes (the base form is correct
        // there: "the plumber may play").
        if let Some(s) = segment
            .iter()
            .position(|t| matches!(t, NounSg | NounPl | PronounSubj | PronounSg3))
        {
            if let Some(vk) = segment[s + 1..]
                .iter()
                .position(|t| matches!(t, VerbSg | VerbPl | Auxiliary))
            {
                let sg = matches!(segment[s], NounSg | PronounSg3);
                match segment[s + 1 + vk] {
                    VerbSg if !sg => return false,
                    VerbPl if sg => return false,
                    _ => {} // Auxiliary governs the verb form; no opinion.
                }
            }
        }
        // The segment's subject must be a real subject, not a PP-embedded
        // noun ("By snow was old.").
        if let Some(p) = segment
            .iter()
            .position(|t| matches!(t, NounSg | NounPl | PronounSubj | PronounSg3))
        {
            let mut k = p;
            while k > 0 && matches!(segment[k - 1], Determiner | Adjective | Number | Ordinal) {
                k -= 1;
            }
            if k > 0 && matches!(segment[k - 1], Preposition) {
                return false;
            }
        }
        // A predicate noun after "be" must match the subject's number
        // ("those roosters are a doctor" reads broken even where a pattern
        // tolerates it).
        let subj_tag = segment
            .iter()
            .find(|t| matches!(t, NounSg | NounPl | PronounSubj | PronounSg3));
        if let (Some(subj), Some(be)) =
            (subj_tag, segment.iter().position(|t| matches!(t, VerbBe)))
        {
            let pred = segment[be + 1..]
                .iter()
                .find(|t| !matches!(t, Determiner | Adjective | Adverb | Number | Ordinal));
            let subj_plural = matches!(subj, NounPl | PronounSubj);
            match pred {
                Some(NounSg) if subj_plural => return false,
                Some(NounPl) if !subj_plural => return false,
                _ => {}
            }
        }
        // Every gerund must be licensed: progressive ("are walking") or
        // prepositional ("in walking"). A stray one realizes as a dangling
        // participle ("moved the picture well watching").
        for (k, t) in segment.iter().enumerate() {
            if matches!(t, VerbIng) {
                let mut j = k;
                while j > 0 && matches!(segment[j - 1], Adverb) {
                    j -= 1;
                }
                if j == 0 || !matches!(segment[j - 1], VerbBe | Preposition) {
                    return false;
                }
            }
        }
        // A determiner or numeral must head into a noun ("ten boxes",
        // "her hat"); one hanging free realizes headless ("these machinists
        // are seven with my park", "helps her short in a heavy corner").
        for (k, t) in segment.iter().enumerate() {
            if matches!(t, Determiner | Number | Ordinal) {
                let next = segment[k + 1..]
                    .iter()
                    .find(|t| !matches!(t, Adjective | Number | Ordinal));
                if !matches!(next, Some(NounSg) | Some(NounPl)) {
                    return false;
                }
            }
        }
        // No postposed adjectives ("want that song gentle") and no headless
        // determiner+adjective NP tails ("…in that brave").
        for w in segment.windows(2) {
            if matches!(w[0], NounSg | NounPl | ProperNoun) && matches!(w[1], Adjective) {
                return false;
            }
        }
        let non_adv: Vec<&WordType> = segment.iter().filter(|t| !matches!(t, Adverb)).collect();
        if let [.., before, last] = non_adv.as_slice() {
            if matches!(last, Adjective) && matches!(before, Determiner) {
                return false;
            }
        }
        // A clause-final finite verb must be predicated of a real subject, not
        // the tail noun of a PP chain ("…on that closet in the sardine was.").
        let last = segment.iter().rposition(|t| !matches!(t, Adverb));
        if let Some(v) = last {
            if matches!(segment[v], VerbSg | VerbPl | VerbBe | VerbPast) && v > 0 {
                let mut i = v;
                while i > 0 && matches!(segment[i - 1], Adverb) {
                    i -= 1;
                }
                if i > 0 && matches!(segment[i - 1], NounSg | NounPl | ProperNoun) {
                    // Walk the NP to its start; a preposition there makes the
                    // noun an oblique, not a subject.
                    let mut k = i - 1;
                    while k > 0
                        && matches!(segment[k - 1], Determiner | Adjective | Number | Ordinal)
                    {
                        k -= 1;
                    }
                    if k > 0 && matches!(segment[k - 1], Preposition) {
                        return false;
                    }
                }
            }
        }
    }
    true
}

/// Capitalize the first letter and add a period.
///
/// This is the single funnel every spoken sentence passes through, and it runs
/// only AFTER validation — so it is also where the possessive clitic is closed
/// up. The engine tokenizes "'s" as its own word (see `utils::split_words`, and
/// the `'s` → Apostrophe entry in `Lexicon::load_all`), so a realized sentence
/// holds it as a separate token and a plain join prints "that barn 's caller".
/// The validator must keep seeing the separate token, hence fixing it here on
/// the way out rather than in the realizer.
fn capitalize(s: &str) -> String {
    let s = s.replace(" 's", "'s");
    let mut c = s.chars();
    match c.next() {
        Some(f) => f.to_uppercase().collect::<String>() + c.as_str() + ".",
        None => s.to_string(),
    }
}
