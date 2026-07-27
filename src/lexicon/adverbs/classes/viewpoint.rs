// lexicon/adverbs/viewpoint.rs - Viewpoint/domain and evaluative adverbs.
//
// These are the adverbs that answer "in what respect?" rather than "how?":
// "politically untenable", "physically tired", "racially restrictive",
// "morally necessary". Grammatically they behave nothing like manner adverbs —
// they premodify adjectives freely, which is exactly what a manner adverb such
// as "gently" cannot do (*"the editor is gently bad").
//
// Why this file exists: `manner.rs` had them mixed in with true manner-of-action
// adverbs, so the two classes were indistinguishable and any rule keyed on
// "is a manner adverb" mis-fired. `examples/probe_adv_adj.rs` measured that
// directly against the corpus — 24 real sentences ("physically tired",
// "politically untenable", "legally free", "racially restrictive", "morally
// necessary", "notoriously cruel") would have been wrongly rejected by a rule
// that trusted the manner tag alone.
//
// Most of these words are ALSO listed in manner.rs, and that is fine: the
// category registry accumulates rather than overwrites, so they end up tagged
// MANNER|VIEWPOINT and `category::is_manner_only` correctly answers false. This
// file therefore only needs to ADD the viewpoint reading; it never has to be
// kept in sync with what manner.rs holds.
//
// This file REGISTERS NO WORDS — it only tags. That is deliberate on two
// counts. First, the viewpoint bit only changes an answer for a word that is
// already tagged MANNER: `is_manner_only` is false for an unregistered word
// regardless, so tagging a word manner.rs never listed would be a no-op.
// Second, `lexicon.add_word` here would make each of these a lexicon adverb and
// so drag in a hard-enforced thesaurus entry apiece (see
// tests/thesaurus_coverage.rs) for no grammatical gain. Classification and
// vocabulary are kept separate concerns.

fn add(words: &[&str]) -> usize {
    super::super::category::tag_many(words, super::super::category::AdvCategory::VIEWPOINT);
    words.len()
}

pub fn load() -> usize {
    let mut count = 0;

    // Domain adverbs: "in the domain of X". Derived from RELATIONAL adjectives
    // (political, legal, racial), which is what separates them from manner
    // adverbs derived from qualitative ones (gentle, loud, savage).
    count += add(&[
        "politically", "legally", "morally", "ethically", "ideologically",
        "theologically", "religiously", "spiritually", "philosophically",
        "economically", "financially", "commercially", "industrially",
        "agriculturally", "socially", "culturally", "historically",
        "racially", "ethnically", "demographically", "biologically",
        "genetically", "physiologically", "anatomically", "medically",
        "psychologically", "emotionally", "mentally", "intellectually",
        "physically", "scientifically", "mathematically", "statistically",
        "technically", "technologically", "mechanically", "chemically",
        "geographically", "geologically", "ecologically", "environmentally",
        "astronomically", "architecturally", "artistically", "musically",
        "linguistically", "grammatically", "semantically", "phonetically",
        "academically", "educationally", "professionally", "militarily",
        "constitutionally", "judicially", "legislatively", "administratively",
        "institutionally", "organizationally", "bureaucratically",
        "diplomatically", "strategically", "logistically", "logically",
        "structurally", "functionally", "conceptually", "theoretically",
        "practically", "symbolically", "hereditarily", "nutritionally",
        "editorially", "chronologically", "numerically", "verbally",
        "visually", "aesthetically", "morally",
    ]);

    // Scope adverbs: "in X terms / at the X level". Same premodifying behaviour.
    count += add(&[
        "nationally", "internationally", "globally", "regionally", "locally",
        "domestically", "federally", "municipally", "universally",
        "individually", "collectively", "publicly", "privately", "officially",
        "formally", "informally", "legitimately", "nominally", "ostensibly",
    ]);

    // Evaluative / speaker-oriented adverbs: "it is X that ...". These premodify
    // adjectives too ("notoriously cruel", "gloriously self-confident"), so a
    // manner-keyed rule must not fire on them either.
    count += add(&[
        "notoriously", "famously", "gloriously", "strangely", "paradoxically",
        "remarkably", "admittedly", "arguably", "undeniably", "unusually",
        "suspiciously", "refreshingly", "disturbingly", "depressingly",
        "alarmingly", "shockingly", "curiously", "oddly", "mysteriously",
        "predictably", "understandably", "regrettably", "mercifully",
        "reportedly", "allegedly", "supposedly", "seemingly", "apparently",
        "essentially", "fundamentally", "inherently", "intrinsically",
        "genuinely", "demonstrably", "verifiably", "objectively",
        "subjectively", "relatively", "comparatively", "respectively",
    ]);

    count
}
