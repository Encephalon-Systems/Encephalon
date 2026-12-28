// answer/dictionary.rs - Word definitions, synonyms, and antonyms from the
// dictionary/thesaurus KB.

use lexicon_grammaticae::lexicon::{Lexicon, WordType};
use lexicon_grammaticae::validator::Validator;

/// Which thesaurus relation a query is asking for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Relation {
    Synonym,
    Antonym,
}

/// Whether `target` is a plausible NOUN PHRASE, i.e. a head noun optionally
/// preceded by determiners, adjectives or numbers.
///
/// The head is taken as the LAST word so "what is a domestic cat" answers about
/// "cat". Without this guard that same rule turns any leftover phrase into a
/// confident wrong answer: "what are we talking about" left the target "we
/// talking about", whose last word is "about", and Lexi cheerfully defined the
/// adverb "about". A wrong answer is worse than no answer, so anything with a
/// pronoun or verb among the modifiers is refused.
fn is_noun_phrase(lexicon: &Lexicon, target: &str) -> bool {
    let words: Vec<&str> = target.split_whitespace().collect();
    if words.len() <= 1 {
        return true;
    }
    words[..words.len() - 1].iter().all(|w| {
        lexicon.has_type(w, &WordType::Determiner)
            || lexicon.has_type(w, &WordType::Adjective)
            || lexicon.has_type(w, &WordType::Number)
            || lexicon.has_type(w, &WordType::NounSg)
            || lexicon.has_type(w, &WordType::NounPl)
    })
}

/// Answer a definitional query, or None when the word isn't in the dictionary.
/// The reply is the definition followed by whatever thesaurus relations are
/// available — synonyms, antonyms, broader terms (hypernyms) and narrower terms
/// (hyponyms) — each on its own line and only when it has entries.
pub fn try_definition(lexicon: &Lexicon, target: &str) -> Option<String> {
    if !is_noun_phrase(lexicon, target) {
        return None;
    }
    let word = target.split_whitespace().last().unwrap_or(target);
    let modified = modified_kind(lexicon, target)?;
    let entry = lexicon.lookup(word)?;

    let mut relations = String::new();
    push_relation(&mut relations, "Synonyms", &entry.synonyms());
    push_relation(&mut relations, "Antonyms", &entry.antonyms());
    push_relation(&mut relations, "Broader", &entry.hypernyms);
    push_relation(&mut relations, "Narrower", &entry.hyponyms);

    // A bulk-import PLACEHOLDER ("a thing or concept: an arjun") is not a
    // meaning, and presenting it as one answered "Who is Arjun?" with junk.
    let defs: Vec<_> = entry
        .definitions()
        .into_iter()
        .filter(|(_, def)| !lexicon_grammaticae::lexicon::thesaurus::is_placeholder_gloss(word, def))
        .collect();
    if defs.is_empty() {
        // No gloss, but if we know how the word relates to others (e.g. "animal"
        // has many narrower terms), still answer with those rather than bail.
        if relations.is_empty() {
            return None;
        }
        return Some(format!("{}{}", word, relations));
    }
    // "brown bear" asks about a kind of bear: its noun senses only, and
    // said as a kind (the entry for "bear" alone answered it, verb first).
    let is_noun = |t: &WordType| matches!(t, WordType::NounSg | WordType::NounPl);
    let defs: Vec<_> = if modified.is_some() { defs.into_iter().filter(|(t, _)| is_noun(t)).collect() } else { defs };
    if defs.is_empty() && modified.is_some() {
        return None;
    }
    let body: Vec<String> = defs
        .iter()
        .take(3)
        .map(|(pos, def)| format!("({}) {}", pos_label(pos), def))
        .collect();
    if let Some(kind) = modified {
        return Some(format!("{kind} — a kind of {word}\n{word} — {}", body.join("; ")));
    }
    Some(format!("{} — {}{}", word, body.join("; "), relations))
}

/// Adjectives that do not keep the head's kind: a fake gun is not a gun.
const NOT_A_KIND: &[&str] = &[
    "fake", "toy", "former", "false", "mock", "imitation", "artificial", "alleged", "pretend",
    "counterfeit", "fictional", "imaginary", "stuffed", "plastic", "model", "would-be", "so-called",
    "ex", "dead", "extinct", "virtual", "paper", "chocolate", "gummy", "teddy",
];

/// For a target with modifiers before its head, `Some(Some("brown bear"))`
/// when it names a kind of the head (every modifier an adjective that keeps
/// the kind), `None` when it may not (a noun modifier: a teddy bear, a sea
/// lion), and `Some(None)` for a bare head ("a bear"; determiners and
/// numbers are not modifiers).
fn modified_kind(lexicon: &Lexicon, target: &str) -> Option<Option<String>> {
    let words: Vec<&str> = target.split_whitespace().collect();
    let Some((_, before)) = words.split_last() else { return Some(None) };
    let mods: Vec<&str> = before
        .iter()
        .copied()
        .filter(|w| !lexicon.has_type(w, &WordType::Determiner) && !lexicon.has_type(w, &WordType::Number))
        .collect();
    if mods.is_empty() {
        return Some(None);
    }
    let keeps_kind = |w: &str| {
        lexicon.has_type(w, &WordType::Adjective)
            && !lexicon.has_type(w, &WordType::NounSg)
            && !lexicon.has_type(w, &WordType::NounPl)
            && !NOT_A_KIND.contains(&w)
    };
    if mods.iter().all(|w| keeps_kind(w)) {
        let at = words.len() - 1 - mods.len();
        Some(Some(words[at..].join(" ")))
    } else {
        None
    }
}

/// A SHORT explanation of a concept — what a person would say when asked
/// "what is a wolf?" — paired with the full dictionary entry, which becomes
/// the turn's evidence ("why?"). The full entry lists every sense with its
/// part of speech and four relation lists; as a reply to a plain question it
/// is a data dump, and for "a wolf" it even led with the VERB ("eat greedily").
///
/// Lexi decides every fact: the noun sense (the article in "what is A wolf"
/// rules out the verb), the gloss, the taxonomy parent and one inherited
/// property, all from the engine and the concept graph. Lexicon Grammaticae
/// then JUDGES every sentence before it is said, as it judges Lingua's small
/// talk (`social::grammatical`): a sentence the engine rejects is not spoken,
/// and Lingua only chooses among the phrasings the engine accepted
/// (`lingua::Model::fact_join`). "why?" reports both. None when the word has
/// no real gloss or no description sentence passes, so the caller falls back
/// to the full entry.
pub fn explain(
    lexicon: &Lexicon,
    validator: &Validator,
    target: &str,
    graph: Option<&crate::concepts::ConceptGraph>,
) -> Option<(String, String)> {
    let grammatical = |sentence: &str| {
        matches!(validator.validate(sentence).result, lexicon_grammaticae::validator::ValidationResult::Valid)
    };
    explain_checked(lexicon, &grammatical, target, graph, None)
}

/// Every explanation `explain` could give for `target`: one per phrasing of
/// the second fact that the grammar engine accepted (joined with "and", or as
/// two sentences), the same facts in each. For a speaker that chooses the
/// wording itself (the Eternity Edition's Aeterna, which has no grammar
/// engine of its own). Empty when `explain` would give None.
pub fn explanations(
    lexicon: &Lexicon,
    validator: &Validator,
    target: &str,
    graph: Option<&crate::concepts::ConceptGraph>,
) -> Vec<String> {
    let grammatical = |sentence: &str| {
        matches!(validator.validate(sentence).result, lexicon_grammaticae::validator::ValidationResult::Valid)
    };
    let mut all: Vec<String> = Vec::new();
    for join in ["and", "."] {
        if let Some((short, _)) = explain_checked(lexicon, &grammatical, target, graph, Some(join)) {
            if !all.contains(&short) {
                all.push(short);
            }
        }
    }
    all
}

/// `explain` with the grammar verdict passed in, so a test can veto chosen
/// sentences and see that a vetoed sentence is never said.
fn explain_checked(
    lexicon: &Lexicon,
    grammatical: &dyn Fn(&str) -> bool,
    target: &str,
    graph: Option<&crate::concepts::ConceptGraph>,
    join: Option<&'static str>,
) -> Option<(String, String)> {
    let full = try_definition(lexicon, target)?;
    let word = target.split_whitespace().last().unwrap_or(target);
    let modified = modified_kind(lexicon, target).flatten();
    let real = |(_, g): &(WordType, String)| {
        !lexicon_grammaticae::lexicon::thesaurus::is_placeholder_gloss(word, g)
    };
    let defs: Vec<(WordType, String)> = lexicon.lookup(word)?.definitions().into_iter().filter(real).collect();
    // "What is a wolf?" asks about the thing: a noun sense wins when there
    // is one, whatever order the entry lists them in.
    let is_noun = |t: &WordType| matches!(t, WordType::NounSg | WordType::NounPl);
    let glosses: Vec<&str> = if defs.iter().any(|(t, _)| is_noun(t)) {
        defs.iter().filter(|(t, _)| is_noun(t)).map(|(_, g)| g.as_str()).collect()
    } else {
        defs.iter().map(|(_, g)| g.as_str()).take(1).collect()
    };
    let mut why = format!("From the dictionary:\n{full}");
    let mut rejected: Vec<String> = Vec::new();

    // The description sentence: the merged gloss first, then each gloss
    // alone, and the first the engine accepts is the one said.
    // "the largest living ape" describes a SPECIES, said of "the gorilla";
    // "the ability to …" describes courage itself, said bare. Countability
    // cannot tell them apart (the engine counts caviar and importance), the
    // taxonomy can.
    let species = !lexicon.has_type(word, &WordType::ProperNoun)
        && graph.is_some_and(|g| g.ancestors(word).iter().any(|a| a == "animal"));
    let mut descriptions = vec![merge_glosses(glosses.first()?, glosses.get(1).copied())];
    descriptions.extend(glosses.iter().map(|g| g.to_string()));
    descriptions.dedup();
    let mut short = None;
    for gloss in &descriptions {
        let sentence = format!("{} is {gloss}.", subject_for(word, gloss, species));
        if !doubles_a_word(&sentence) && grammatical(&sentence) {
            short = Some(sentence);
            break;
        }
        rejected.push(sentence);
    }
    let mut short = short?;
    // "A brown bear is a kind of bear." first, then what a bear is.
    if let Some(kind) = &modified {
        let article = if lexicon_grammaticae::utils::starts_with_vowel_sound(kind) { "An" } else { "A" };
        let lead = format!("{article} {kind} is a kind of {word}.");
        if !grammatical(&lead) {
            return None;
        }
        short = format!("{lead} {short}");
    }

    if let Some(graph) = graph {
        let reasoner = crate::reasoning::Reasoner::new(graph);
        let gloss_words: Vec<String> =
            short.to_lowercase().split(|c: char| !c.is_alphanumeric()).map(str::to_string).collect();
        let kind = graph.ancestors(word).into_iter().next().filter(|k| !gloss_words.contains(k));
        // One property, from the NEAREST category that states any, and said
        // of that category ("like all mammals") because that is its source.
        let inherited: Vec<_> = reasoner.properties(word).into_iter().filter(|p| !p.direct).collect();
        let trait_of = inherited.first().map(|first| {
            let props: Vec<&str> =
                inherited.iter().filter(|p| p.from == first.from).take(2).map(|p| p.property.as_str()).collect();
            (lexicon_grammaticae::lexicon::plural_form(&first.from), props.join(" and "))
        });
        // Every phrasing of the remaining facts, each a candidate the engine
        // must accept before Lingua may choose it.
        let mut options: Vec<(&'static str, Vec<String>)> = Vec::new();
        // A person is never "it": the facts name the subject again ("Like
        // all humans, a doctor is …"), as the description sentence does.
        let person = word == "person"
            || word == "human"
            || graph.ancestors(word).iter().any(|a| a == "person" || a == "human");
        if person {
            let subject = short.split(" is ").next().unwrap_or(word).to_string();
            let lower = if subject.starts_with("A ") || subject.starts_with("An ") || subject.starts_with("The ") {
                let mut c = subject.chars();
                c.next().map(|f| f.to_lowercase().collect::<String>() + c.as_str()).unwrap_or_default()
            } else {
                subject.clone()
            };
            match (&kind, &trait_of) {
                (Some(kind), Some((cats, props))) => options.push((
                    ".",
                    vec![format!("{subject} is a kind of {kind}."), format!("Like all {cats}, {lower} is {props}.")],
                )),
                (Some(kind), None) => options.push((".", vec![format!("{subject} is a kind of {kind}.")])),
                (None, Some((cats, props))) => options.push((".", vec![format!("Like all {cats}, {lower} is {props}.")])),
                (None, None) => {}
            }
        }
        match (&kind, &trait_of) {
            _ if person => {}
            (Some(kind), Some((cats, props))) => {
                options.push(("and", vec![format!("It is a kind of {kind}, and like all {cats} it is {props}.")]));
                options.push((".", vec![format!("It is a kind of {kind}."), format!("Like all {cats}, it is {props}.")]));
            }
            (Some(kind), None) => options.push((".", vec![format!("It is a kind of {kind}.")])),
            (None, Some((cats, props))) => options.push((".", vec![format!("Like all {cats}, it is {props}.")])),
            (None, None) => {}
        }
        let (passed, failed): (Vec<_>, Vec<_>) =
            options.into_iter().partition(|(_, sentences)| sentences.iter().all(|s| grammatical(s)));
        // Name only the sentences the engine itself refused: a two-sentence
        // phrasing fails when either half does, and blaming both misreports
        // the verdict on the half that passed.
        rejected.extend(failed.into_iter().flat_map(|(_, s)| s).filter(|s| !grammatical(s)));
        let chosen = match passed.as_slice() {
            [] => None,
            [only] => Some((only, false)),
            several => {
                let (join, by_lingua) = match join {
                    Some(j) => (j, false),
                    None => fact_join(),
                };
                let pick = several.iter().find(|(j, _)| *j == join).unwrap_or(&several[0]);
                Some((pick, by_lingua))
            }
        };
        if let Some(((join, sentences), by_lingua)) = chosen {
            short.push(' ');
            short.push_str(&sentences.join(" "));
            why.push_str("\nThe kind and the property come from the taxonomy.");
            if by_lingua {
                why.push_str(&format!(
                    " The grammar engine accepted both phrasings; Lingua chose to join them with “{join}”."
                ));
            }
        }
    }
    if !rejected.is_empty() {
        why.push_str(&format!(
            "\nThe grammar engine rejected, so I did not say: {}",
            rejected.iter().map(|s| format!("“{s}”")).collect::<Vec<_>>().join("; ")
        ));
    }
    Some((short, why))
}

/// "A wolf" / "An owl" for a gloss that opens with an indefinite article (a
/// count noun); "The gorilla" for a species whose gloss opens with "the"
/// ("the largest living ape"); the bare word otherwise ("Courage is the
/// ability to …").
fn subject_for(word: &str, gloss: &str, species: bool) -> String {
    if gloss.starts_with("a ") || gloss.starts_with("an ") {
        format!("{} {word}", if lexicon_grammaticae::utils::starts_with_vowel_sound(word) { "An" } else { "A" })
    } else if gloss.starts_with("the ") && species {
        format!("The {word}")
    } else {
        capitalize(word)
    }
}

/// Two glosses that open the same way ("a wild carnivorous mammal that hunts
/// in packs" / "… of the dog family") are one description said twice: keep the
/// shared opening once and both endings, a prepositional ending first so it
/// stays attached to the noun ("of the dog family that hunts in packs").
///
/// Only when BOTH endings are whole post-modifiers — a preposition or relative
/// word opens each. Otherwise the endings overlap ("forward-facing eyes" /
/// "eyes", "leaping" / "jumping") and gluing them doubles words, so the first
/// gloss stands alone.
fn merge_glosses(first: &str, second: Option<&str>) -> String {
    let Some(second) = second else { return first.to_string() };
    let (a, b): (Vec<&str>, Vec<&str>) = (first.split_whitespace().collect(), second.split_whitespace().collect());
    let shared = a.iter().zip(&b).take_while(|(x, y)| x == y).count();
    if shared < 3 || shared == a.len() || shared == b.len() {
        return first.to_string();
    }
    const PREPS: [&str; 7] = ["of", "in", "with", "from", "for", "on", "by"];
    const RELATIVES: [&str; 4] = ["that", "which", "who", "whose"];
    let opens_modifier = |w: &str| PREPS.contains(&w) || RELATIVES.contains(&w);
    if !opens_modifier(a[shared]) || !opens_modifier(b[shared]) {
        return first.to_string();
    }
    let (rest_a, rest_b) = (a[shared..].join(" "), b[shared..].join(" "));
    let (one, two) = if PREPS.contains(&b[shared]) && !PREPS.contains(&a[shared]) {
        (rest_b, rest_a)
    } else {
        (rest_a, rest_b)
    };
    format!("{} {one} {two}", a[..shared].join(" "))
}

/// A sentence that repeats a word back to back ("fish fish") came from
/// mis-joined glosses; it is never said, whatever the grammar engine thinks.
fn doubles_a_word(sentence: &str) -> bool {
    let words: Vec<String> = sentence
        .split_whitespace()
        .map(|w| w.trim_matches(|c: char| !c.is_alphanumeric()).to_lowercase())
        .collect();
    words.windows(2).any(|w| !w[0].is_empty() && w[0] == w[1])
}

/// The language model's preferred join between the phrasings the engine
/// accepted, and whether the model made the choice: without one it is "."
/// and nobody is credited, so "why?" never attributes a rule's choice to the
/// model.
fn fact_join() -> (&'static str, bool) {
    match super::speaker::fact_join() {
        Some(word) => (word, true),
        None => (".", false),
    }
}

/// Append a `label: a, b, c` line to `out` when `words` is non-empty, capping a
/// long list (hyponyms can run to dozens) and marking the overflow with "…".
fn push_relation(out: &mut String, label: &str, words: &[String]) {
    const MAX: usize = 8;
    if words.is_empty() {
        return;
    }
    let shown = words.iter().take(MAX).cloned().collect::<Vec<_>>().join(", ");
    out.push_str(&format!("\n{}: {}", label, shown));
    if words.len() > MAX {
        out.push_str(", …");
    }
}

/// Answer a synonym/antonym query. Always returns a sentence: the word list
/// when known, otherwise a plain "I don't have ..." note so the caller doesn't
/// fall through to grammar feedback on a perfectly clear request.
pub fn relation_answer(lexicon: &Lexicon, rel: Relation, target: &str) -> String {
    let word = target.split_whitespace().last().unwrap_or(target);
    let (words, label) = match rel {
        Relation::Synonym => (lexicon.synonyms(word), "synonyms"),
        Relation::Antonym => (lexicon.antonyms(word), "antonyms"),
    };
    if !words.is_empty() {
        return format!("{} for \"{}\": {}.", capitalize(label), word, words.join(", "));
    }
    // Empty: distinguish a word we simply have no relations for from one the
    // dictionary has never heard of (`define` synthesizes a gloss for any word
    // the engine knows, so a non-empty result means the word is known).
    if lexicon.define(word).is_empty() {
        format!("I don't have an entry for \"{}\" yet.", word)
    } else {
        format!("I don't have any {} listed for \"{}\".", label, word)
    }
}

/// Capitalize the first ASCII letter of a label ("synonyms" -> "Synonyms").
fn capitalize(s: &str) -> String {
    let mut c = s.chars();
    match c.next() {
        Some(first) => first.to_uppercase().collect::<String>() + c.as_str(),
        None => String::new(),
    }
}

/// A short, human part-of-speech label for a definition line.
pub fn pos_label(t: &WordType) -> &'static str {
    use WordType::*;
    match t {
        NounSg | NounPl => "noun",
        VerbSg | VerbPl | VerbBase | VerbPast | VerbIng | VerbBe => "verb",
        Adjective => "adj",
        Adverb => "adv",
        Preposition => "prep",
        Conjunction => "conj",
        Determiner => "det",
        PronounSubj | PronounObj | PronounSg3 => "pron",
        QuestionWord => "wh",
        Auxiliary => "aux",
        Number => "num",
        Ordinal => "ordinal",
        Interjection => "interj",
        _ => "word",
    }
}

#[cfg(test)]
mod consult_tests {
    use super::explain_checked;
    use crate::concepts::ConceptGraph;
    use lexicon_grammaticae::Lexicon;

    /// A person is never "it" (an Aeterna conversation, 2026-12-28: "A
    /// doctor is … Being a human, it is intelligent and bipedal.").
    #[test]
    fn a_person_is_not_it() {
        let mut lex = Lexicon::new();
        lex.load_all();
        let graph = ConceptGraph::new();
        let all = |_: &str| true;
        for word in ["doctor", "actor", "adult"] {
            let (short, _) = explain_checked(&lex, &all, word, Some(&graph), None).unwrap();
            assert!(!short.contains(" it is ") && !short.contains("It is "), "{short}");
            assert!(short.contains(&format!("Like all humans, an {word} is"))
                    || short.contains(&format!("Like all humans, a {word} is")), "{short}");
        }
        // Not a person: still "it".
        let (short, _) = explain_checked(&lex, &all, "wolf", Some(&graph), None).unwrap();
        assert!(short.contains("it is"), "{short}");
    }

    /// The grammar engine is consulted on EVERY sentence: one it refuses is
    /// never said, "why?" names it, and Lingua chooses only among survivors.
    #[test]
    fn a_sentence_the_grammar_engine_refuses_is_not_said() {
        let mut lex = Lexicon::new();
        lex.load_all();
        let graph = ConceptGraph::new();
        let all = |_: &str| true;
        let (short, _) = explain_checked(&lex, &all, "wolf", Some(&graph), None).unwrap();
        assert!(short.contains("kind of canine") && short.contains("mammals"), "{short}");

        // Veto the one-sentence join: only the two-sentence phrasing is left,
        // whatever Lingua prefers.
        let no_and = |s: &str| !s.contains(", and like");
        let (short, why) = explain_checked(&lex, &no_and, "wolf", Some(&graph), None).unwrap();
        assert!(short.contains("It is a kind of canine. Like all mammals,"), "{short}");
        assert!(why.contains("rejected") && why.contains(", and like all mammals"), "{why}");
        assert!(!why.contains("Lingua chose"), "only one phrasing survived: {why}");

        // Veto every phrasing of the second fact: the description stands alone,
        // and "why?" names each refused sentence — only the refused ones.
        let no_kind = |s: &str| !s.contains("kind of");
        let (short, why) = explain_checked(&lex, &no_kind, "wolf", Some(&graph), None).unwrap();
        assert!(!short.contains("kind of"), "{short}");
        assert!(!why.contains("“Like all mammals, it is"), "a sentence that passed is not blamed: {why}");

        // Veto the description itself: nothing is composed, so the caller
        // falls back to the full entry.
        let none = |_: &str| false;
        assert!(explain_checked(&lex, &none, "wolf", Some(&graph), None).is_none());
    }

    /// A species whose gloss opens with "the" keeps its article ("Gorilla is
    /// the largest living ape" read as a name); an abstraction does not
    /// ("Courage is the ability …").
    #[test]
    fn a_species_keeps_the_article() {
        let mut lex = Lexicon::new();
        lex.load_all();
        let graph = ConceptGraph::new();
        let all = |_: &str| true;
        let (gorilla, _) = explain_checked(&lex, &all, "gorilla", Some(&graph), None).unwrap();
        assert!(gorilla.starts_with("The gorilla is the largest living ape"), "{gorilla}");
        let (courage, _) = explain_checked(&lex, &all, "courage", Some(&graph), None).unwrap();
        assert!(courage.starts_with("Courage is the ability"), "{courage}");
    }
}

#[cfg(test)]
mod merge_tests {
    use super::merge_glosses;
    #[test]
    fn glosses_sharing_an_opening_merge_and_others_do_not() {
        assert_eq!(
            merge_glosses("a wild carnivorous mammal that hunts in packs", Some("a wild carnivorous mammal of the dog family")),
            "a wild carnivorous mammal of the dog family that hunts in packs"
        );
        // A gloss that is a prefix of the other adds nothing.
        assert_eq!(merge_glosses("a very large marine mammal that breathes", Some("a very large marine mammal")),
            "a very large marine mammal that breathes");
        // Overlapping endings would double a word: the first gloss stands.
        assert_eq!(
            merge_glosses("a nocturnal bird of prey with large forward-facing eyes", Some("a nocturnal bird of prey with large eyes")),
            "a nocturnal bird of prey with large forward-facing eyes"
        );
        assert_eq!(
            merge_glosses("a tailless amphibian with long hind legs for leaping", Some("a tailless amphibian with long hind legs for jumping")),
            "a tailless amphibian with long hind legs for leaping"
        );
        assert!(super::doubles_a_word("A shark is a cartilaginous fish fish."));
        assert!(!super::doubles_a_word("A wolf is a wild mammal."));
        // Under three shared words is not the same description.
        assert_eq!(merge_glosses("a sweet fruit", Some("a sweet person")), "a sweet fruit");
        assert_eq!(merge_glosses("a tool", None), "a tool");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use lexicon_grammaticae::lexicon::Lexicon;

    fn lex() -> Lexicon {
        let mut l = Lexicon::new();
        l.load_all();
        l
    }

    #[test]
    fn a_head_word_is_only_taken_from_a_real_noun_phrase() {
        let l = lex();
        // The head-word rule is what makes "a domestic cat" answer about "cat".
        assert!(is_noun_phrase(&l, "cat"));
        assert!(is_noun_phrase(&l, "the cat"));
        // ... and what turned leftover clause material into a confident wrong
        // answer: "what are we talking about" left "we talking about", whose
        // last word is the adverb "about".
        assert!(!is_noun_phrase(&l, "we talking about"));
        assert!(try_definition(&l, "we talking about").is_none());
    }
}
