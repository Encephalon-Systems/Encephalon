//! How is NAME-vs-WORD actually decided, and how far does that get?
//!
//! `Born`, `Still`, `Little`, `Louise`, `Brown`, `Parks`, `Marshall` — every
//! one is an ordinary English word doing duty as a name, and every one has cost
//! this project a false reject at some point. The decision is currently made by
//! a cascade of capitalization rules in `resolve_sentence`, each added to fix
//! the case in front of it:
//!
//!   (a) an UNKNOWN capitalized token is a name;
//!   (d) a capitalized non-initial token the names list registers is a name;
//!   (b) a capitalized content word AFTER a proper noun continues the run;
//!   (c) …and before one, heads it;
//!   + a leading capitalised RUN before a finite verb;
//!   + coordination across "and";
//!   + a participle guard, so a run cannot eat the clause's verb.
//!
//! Seven rules, all keyed on one bit per token. This probe measures what that
//! bit can and cannot buy, so the next design step is chosen from evidence:
//!
//!   1. AMBIGUITY MASS — how many registered names are also ordinary words?
//!      That is the population the cascade has to arbitrate.
//!   2. THE BIT IS ABSENT — in a title-case heading every token is capitalized,
//!      so the signal is uniform and carries nothing. How much of the corpus is
//!      title case?
//!   3. POSITION 0 — the first word of every sentence is capitalized, so the
//!      bit is uninformative there too. What does the engine do with a
//!      sentence-initial name that is also a common word?
//!
//! `cargo probe probe_name_context`

use lexicon_grammaticae::{init_patterns, resolve_like_validator, Lexicon, WordType};

fn main() {
    let mut lexicon = Lexicon::new();
    lexicon.load_all();
    init_patterns(&mut lexicon);

    // ---- 1. how many names are also ordinary words? ------------------------
    let names = lexicon.list_words_by_type(&WordType::ProperNoun);
    let mut ambiguous: Vec<&String> = Vec::new();
    for n in &names {
        let types = lexicon.get_types(n).cloned().unwrap_or_default();
        let non_name = types.iter().any(|t| *t != WordType::ProperNoun);
        if non_name {
            ambiguous.push(n);
        }
    }
    println!("=== 1. ambiguity mass ===");
    println!(
        "  {} registered names, {} of them ({:.0}%) are ALSO an ordinary word",
        names.len(),
        ambiguous.len(),
        100.0 * ambiguous.len() as f64 / names.len().max(1) as f64
    );
    let mut sample: Vec<&&String> = ambiguous.iter().take(400).collect();
    sample.sort();
    let shown: Vec<String> = sample
        .iter()
        .take(24)
        .map(|w| {
            let primary = lexicon.get_type_dynamic(w);
            format!("{w}/{primary:?}")
        })
        .collect();
    println!("  e.g. {}", shown.join(", "));

    // ---- 2. the capital bit, where it says nothing -------------------------
    println!("\n=== 2. where the capitalization bit carries NO information ===");
    let cases: &[(&str, &str, WordType)] = &[
        // title case: every token capitalized
        ("When and Where Was David Walker Born?", "born", WordType::VerbPast),
        ("The Ugly Side Silencing Abolition", "silencing", WordType::VerbIng),
        ("What He Did and Did Not Do", "did", WordType::VerbPast),
        // position 0: every sentence capitalizes its first word
        ("Brown fought for the cause.", "brown", WordType::ProperNoun),
        ("Brown paint covered the wall.", "brown", WordType::Adjective),
        ("Parks refused to move.", "parks", WordType::ProperNoun),
        ("Parks are open on Sunday.", "parks", WordType::NounPl),
        ("Marshall argued the case.", "marshall", WordType::ProperNoun),
        ("Rose bloomed early.", "rose", WordType::ProperNoun),
        // Adjective, not NounSg: the determiner twin ("The rose petals covered
        // the path.") has always tagged it Adjective, and two sentences
        // differing only by an article must not disagree. Fixed by resolver
        // rule 0-modfr — see examples/probe_modifier_frame.rs.
        ("Rose petals covered the path.", "rose", WordType::Adjective),
    ];
    let mut right = 0;
    for (s, w, want) in cases {
        let (ws, tags) = resolve_like_validator(&lexicon, s);
        let got = ws.iter().position(|x| x == w).map(|i| tags[i].clone());
        let ok = got.as_ref() == Some(want);
        if ok {
            right += 1;
        }
        println!(
            "{}  {w:<10} want {want:?}, got {}   {s}",
            if ok { "  ok  " } else { " WRONG" },
            got.map(|t| format!("{t:?}")).unwrap_or_else(|| "(absent)".into())
        );
    }
    println!("\n  {right}/{} decided correctly", cases.len());

    println!(
        "\nWhat the cases that fail have in common: the capital is present but\n\
         UNINFORMATIVE (sentence-initial, or title case), so the cascade has\n\
         nothing left to read and falls back on the lexicon's primary reading.\n\
         A context engine would decide these from the SYNTACTIC FRAME instead —\n\
         a subject slot before a finite verb wants a nominal, and only one of\n\
         the two readings can fill it."
    );
}
