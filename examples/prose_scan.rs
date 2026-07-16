// examples/prose_scan.rs - Fast corpus diagnostic.
//
//   cargo run --example prose_scan --features markdown -- <path> [mode] [maxval]
//   cargo run --example prose_scan --features markdown -- history_files gaps 2872
//
// `maxval` is the THIRD arg — passing it second silently sets `mode` instead and
// leaves maxval at its 400 default, which makes before/after comparisons look
// identical. Modes: gaps (default), and the sampling modes keyed off maxval
// further down (see `stride`/`nfiles`).
//
// VOCAB gaps use only the tagger (resolve_sentence) — no pattern matcher — so the
// whole corpus is swept cheaply: any word that tags Unknown is missing vocabulary,
// ranked by how many sentences it blocks. PATTERN gaps need the (heavy) validator,
// so we only run it on the first `maxval` all-known-word sentences (default 400):
// a rejected sentence whose every token is known is a grammar-pattern gap.
//
// Every sweep resolves through `resolve_like_validator`, so the tags here are the
// tags the engine really produces. Until 2026-07-16 they were not: the caps mask
// was omitted, so names/acronyms/Roman numerals all tagged Unknown. That one
// missing line cost ~9 points of apparent coverage (72% → 81% all-known), listed
// 483 phantom "missing" words (1221 → 738), and hid 340 sentences from the
// pattern sample. If you change the resolve path, keep it identical to
// Validator::validate or the whole diagnostic lies in the engine's favour — or
// against it.
//
// Measurement gotcha: `gaps` validates the FIRST `maxval` all-known sentences, so
// vocabulary work changes WHICH sentences are in the sample. Pass a maxval above
// the corpus size (`… gaps 4000`) when comparing before/after, and prefer reject
// counts over percentages.

#[path = "../src/markdown/mod.rs"]
#[allow(dead_code)] // each example uses a different subset of the vendored module
mod markdown;

use std::collections::BTreeMap;
use std::path::Path;

use lexicon_grammaticae::lexicon::{caps_mask, CapsHintGuard, Lexicon, WordType};
use lexicon_grammaticae::patterns::init_patterns;
use lexicon_grammaticae::utils::{expand_contractions, split_words};
use lexicon_grammaticae::validator::{Validator, ValidationResult};

/// Resolve `sentence` the way `Validator::validate` does — lowercase, split off
/// punctuation, expand contractions, AND install the capitalization mask.
///
/// The mask is the step that is easy to forget and expensive to omit: without
/// it, `resolve_sentence` never sees the capital that marks a name, so every
/// novel proper noun ("Himmler"), acronym ("NAACP") and Roman numeral ("II")
/// tags Unknown. That inflates the VOCAB gap list with tokens the engine
/// actually resolves fine, and — because only all-known sentences are fed to the
/// matcher — silently shrinks the pattern-gap sample. Roman numerals topping the
/// "missing vocabulary" list was this bug, not a real gap.
fn resolve_like_validator(lex: &Lexicon, sentence: &str) -> (Vec<String>, Vec<WordType>) {
    let words = expand_contractions(split_words(&sentence.to_lowercase()));
    let _caps = CapsHintGuard::install(caps_mask(sentence));
    let tags = lex.resolve_sentence(&words);
    (words, tags)
}

fn engine() -> (&'static Lexicon, Validator<'static>) {
    let lexicon: &'static Lexicon = Box::leak(Box::new({
        let mut lex = Lexicon::new();
        lex.load_all();
        init_patterns(&mut lex);
        lex
    }));
    (lexicon, Validator::new(lexicon))
}

fn main() {
    let path = std::env::args().nth(1).unwrap_or_else(|| "history_files".into());
    let mode = std::env::args().nth(2).unwrap_or_else(|| "gaps".into());
    let maxval: usize = std::env::args().nth(3).and_then(|s| s.parse().ok()).unwrap_or(400);

    let (lex, v) = engine();

    // NOUNCHECK mode: of a big curated list of common verb/noun homographs, print
    // the ones the lexicon does NOT register as a singular noun (so "the <X>"
    // mis-tags as a verb). Fast — pure has_type checks, no validation.
    if mode == "nouncheck" {
        const CANDIDATES: &[&str] = &[
            "aim","attack","back","balance","bank","battle","beat","bid","bill","bond",
            "boost","branch","break","bridge","brush","burst","camp","care","case","catch",
            "challenge","chance","check","clash","climb","clutch","coach","color","comfort",
            "comment","concern","conduct","contact","contest","cost","count","cover","crash",
            "credit","cross","cry","cure","cut","dance","deal","debate","decline","defeat",
            "delay","design","desire","dispute","divide","dose","doubt","drain","dress","drift",
            "drink","drive","drop","dump","echo","edge","effect","exchange","exercise","exit",
            "experience","face","fault","favor","fear","feature","feed","feel","file","fire",
            "fish","fit","flash","flight","float","flood","flow","focus","fold","force","form",
            "frown","gain","glance","glare","grant","grasp","grip","guard","guess","guide",
            "hand","harm","hate","head","heat","help","hike","hint","hit","hold","hope","host",
            "hunt","hurry","hurt","influence","insult","interest","issue","join","joke","judge",
            "jump","kick","kiss","knock","label","lack","laugh","launch","lead","leap","lecture",
            "lift","light","limit","link","list","load","lock","look","love","mark","market",
            "match","matter","measure","mind","mix","move","need","notice","offer","order","pace",
            "pack","paint","pardon","park","part","pass","pause","pay","peak","phase","pick",
            "picture","place","plan","plant","play","plea","plot","plunge","point","pour","power",
            "practice","praise","present","press","price","print","prize","probe","progress",
            "prompt","pull","pump","punch","purchase","push","quote","race","raid","rally","range",
            "rank","rate","reach","record","refund","regard","regret","reign","relief","remark",
            "repair","reply","report","request","rescue","research","respect","rest","result",
            "reveal","reverse","review","reward","ride","ring","riot","risk","roar","rock","roll",
            "rule","run","rush","sail","salute","scale","scan","scare","scope","score","scratch",
            "scream","screen","search","seat","sense","sentence","shape","share","shelter","shield",
            "shift","shock","shop","shout","show","sigh","sign","signal","silence","sin","sketch",
            "slam","slap","slide","slip","smell","smile","smoke","snap","sob","sort","sound","spark",
            "speed","spell","spend","spin","split","sport","spot","spray","spread","spring","sprint",
            "spy","stage","stain","stake","stamp","stand","stare","start","state","stay","steam",
            "step","stir","stock","stop","store","storm","strain","stream","stress","stretch",
            "strike","stripe","stroke","struggle","study","stuff","stumble","stunt","sue","suit",
            "supply","surge","surprise","survey","suspect","swallow","sway","swear","sweep","swim",
            "swing","switch","tackle","talk","tap","target","taste","tax","test","thank","thirst",
            "threat","thrust","tie","tip","toast","tour","trace","track","trade","train","trap",
            "travel","treat","trick","trigger","trip","triumph","trouble","trust","try","tug",
            "turn","twist","type","urge","use","view","voice","wage","wail","wait","walk","wander",
            "want","warn","wash","waste","watch","wave","wear","weave","weep","welcome","whip",
            "whisper","whistle","wish","witness","wonder","work","worry","wound","wrap","wreck",
            "yawn","yell","yield",
        ];
        let mut missing: Vec<&str> = CANDIDATES.iter().copied()
            .filter(|w| !lex.has_type(w, &WordType::NounSg) && !lex.has_type(w, &WordType::NounPl))
            .collect();
        missing.sort();
        println!("MISSING NOUN READING ({} of {}):", missing.len(), CANDIDATES.len());
        for chunk in missing.chunks(10) { println!("    {}", chunk.join(" ")); }
        return;
    }

    // ADJCHECK mode: common adjectives the lexicon does NOT register as an
    // adjective (so "the <X> man" / "is <X>" mis-tags).
    if mode == "adjcheck" {
        const CANDIDATES: &[&str] = &[
            "able","absent","active","actual","acute","aware","blind","bold","brief",
            "bright","broad","busy","calm","cheap","chief","civil","clean","clear","close",
            "cold","common","complete","content","cool","correct","crazy","cruel","curious",
            "dark","dead","deaf","dear","deep","dense","direct","distant","dry","dull","eager",
            "early","easy","empty","equal","even","exact","fair","faithful","false","famous",
            "fancy","fast","fat","fellow","fierce","final","fine","firm","flat","fond","formal",
            "former","fresh","full","funny","gentle","glad","golden","grand","grave","gray",
            "great","grim","gross","guilty","handy","happy","hard","harsh","heavy","high","holy",
            "honest","huge","humble","ill","initial","inner","jealous","keen","kind","known","large",
            "late","lazy","lean","legal","level","light","likely","live","lively","local","lone",
            "loose","loud","low","loyal","mad","main","major","mass","mature","mean","mere","mild",
            "minor","modest","moral","mortal","narrow","nasty","native","near","neat","nervous","new",
            "noble","normal","numerous","obvious","odd","open","outer","past","plain","pleasant",
            "polite","poor","present","prime","prior","private","proper","proud","public","pure",
            "quick","quiet","rapid","rare","raw","ready","real","rear","remote","rich","ripe","rough",
            "round","royal","rude","sacred","sad","safe","secure","senior","severe","shallow","sharp",
            "sheer","short","shy","sick","silent","simple","single","slight","slim","slow","small",
            "smart","smooth","soft","sole","solid","sore","sound","sour","spare","square","stable",
            "steady","steep","stern","stiff","still","strange","strict","strong","stupid","subtle",
            "sudden","superb","supreme","sure","sweet","swift","tall","tame","tender","tense","thick",
            "thin","tidy","tight","tiny","tired","total","tough","true","ugly","upset","urgent","vague",
            "vain","valid","vast","vital","vivid","warm","weak","wealthy","weary","wet","wide","wild",
            "wise","worthy","wrong","young",
        ];
        let mut missing: Vec<&str> = CANDIDATES.iter().copied()
            .filter(|w| !lex.has_type(w, &WordType::Adjective))
            .collect();
        missing.sort();
        println!("MISSING ADJECTIVE READING ({} of {}):", missing.len(), CANDIDATES.len());
        for chunk in missing.chunks(12) { println!("    {}", chunk.join(" ")); }
        return;
    }

    let mut files = markdown::read_dir(Path::new(&path)).expect("read corpus");
    files.sort_by(|a, b| a.0.cmp(&b.0));

    // AUDIT mode: walk files in order (arg4 = start index, arg3 = how many files)
    // and, per file, dump every rejected all-known sentence (>=6 words) with its
    // tag sequence — the per-file, per-sentence pattern-gap view. Page through the
    // corpus by advancing the start index.
    if mode == "audit" {
        let start: usize = std::env::args().nth(4).and_then(|s| s.parse().ok()).unwrap_or(0);
        let nfiles = maxval.max(1);
        for (p, doc) in files.iter().skip(start).take(nfiles) {
            let rel = p.strip_prefix(&path).unwrap_or(p);
            let mut rows: Vec<String> = Vec::new();
            for s in &doc.sentences {
                let (words, tags) = resolve_like_validator(lex, s);
                if words.len() < 6 || words.len() > 45 { continue; }
                if words.iter().zip(&tags).any(|(_, t)| matches!(t, WordType::Unknown)) { continue; }
                if matches!(v.validate(s).result, ValidationResult::Valid) { continue; }
                let toks: Vec<String> = words.iter().zip(&tags)
                    .map(|(w, t)| format!("{w}/{t:?}")).collect();
                rows.push(format!("   - {s}\n        {}", toks.join(" ")));
            }
            if !rows.is_empty() {
                println!("\n## [{}] {} ({} all-known rejects)", start, rel.display(), rows.len());
                for r in &rows { println!("{r}"); }
            }
        }
        return;
    }

    // METRIC mode: reproducible reading-test proxy. Validate every STRIDE-th
    // sentence across the whole corpus (all lengths, as the reading test does) so
    // the same subset can be re-measured before/after lexicon changes.
    if mode == "metric" {
        const STRIDE: usize = 6;
        let mut all: Vec<&String> = Vec::new();
        for (_p, doc) in &files { all.extend(doc.sentences.iter()); }
        let (mut tot, mut ok) = (0u32, 0u32);
        let (mut ftot, mut fok) = (0u32, 0u32);
        for (i, s) in all.iter().enumerate() {
            if i % STRIDE != 0 { continue; }
            let full = s.split_whitespace().count() >= 6;
            tot += 1;
            let valid = matches!(v.validate(s).result, ValidationResult::Valid);
            if full { ftot += 1; }
            if valid { ok += 1; if full { fok += 1; } }
        }
        println!("METRIC (stride {STRIDE}): {ok}/{tot} sampled sentences valid ({:.1}%); full(>=6w): {fok}/{ftot} ({:.1}%)",
            100.0 * ok as f32 / tot.max(1) as f32,
            100.0 * fok as f32 / ftot.max(1) as f32);
        return;
    }

    // MFAIL mode: dump the failing stride-6 all-known full sentences — exactly the
    // ones the metric counts as invalid — so fixes can target the measured sample.
    if mode == "mfail" {
        const STRIDE: usize = 6;
        let mut all: Vec<&String> = Vec::new();
        for (_p, doc) in &files { all.extend(doc.sentences.iter()); }
        let mut n = 0u32;
        for (i, s) in all.iter().enumerate() {
            if i % STRIDE != 0 { continue; }
            if s.split_whitespace().count() < 6 { continue; }
            if matches!(v.validate(s).result, ValidationResult::Valid) { continue; }
            let (words, tags) = resolve_like_validator(lex, s);
            if words.iter().zip(&tags).any(|(_, t)| matches!(t, WordType::Unknown)) { continue; }
            n += 1;
            println!("   - {s}");
        }
        println!("\nMFAIL (stride 6): {n} all-known failing full sentences");
        return;
    }

    // BUCKETS mode: over a stride sample, classify each rejected all-known
    // sentence by a dominant structural feature so we know where the rejection
    // mass actually is (and thus which validator generalization pays off).
    if mode == "buckets" {
        let stride: usize = maxval.max(2); // reuse the 3rd arg as stride
        let mut all: Vec<&String> = Vec::new();
        for (_p, doc) in &files { all.extend(doc.sentences.iter()); }
        let mut tally: BTreeMap<&str, u32> = BTreeMap::new();
        let mut samples: BTreeMap<&str, Vec<String>> = BTreeMap::new();
        let (mut rej, mut rej_known) = (0u32, 0u32);
        for (i, s) in all.iter().enumerate() {
            if i % stride != 0 { continue; }
            if s.split_whitespace().count() < 6 { continue; }
            if matches!(v.validate(s).result, ValidationResult::Valid) { continue; }
            rej += 1;
            let (words, tags) = resolve_like_validator(lex, s);
            if words.iter().zip(&tags).any(|(_, t)| matches!(t, WordType::Unknown)) { continue; }
            rej_known += 1;
            let lw = s.to_lowercase();
            let has = |p: &str| lw.contains(p);
            let cat = if s.contains(';') { "semicolon" }
                else if s.contains('"') || s.contains('\u{201c}') || s.contains('\u{201d}') { "quotes" }
                else if has(" which ") || has(" who ") || has(" whom ") || has(" whose ") || lw.contains(" that ") { "relative/that" }
                else if has(" and ") || has(" but ") || has(" or ") { "coordination" }
                else if s.matches(',').count() >= 2 { "multi-comma" }
                else if s.contains(',') { "one-comma" }
                else if words.iter().any(|w| w.chars().all(|c| c.is_ascii_digit()) && w.len() == 4) { "has-year" }
                else { "other" };
            *tally.entry(cat).or_default() += 1;
            let v = samples.entry(cat).or_default();
            if v.len() < 8 { v.push(s.to_string()); }
        }
        println!("BUCKETS (stride {stride}): {rej} rejected full sentences, {rej_known} all-known\n");
        let mut rows: Vec<(&&str, &u32)> = tally.iter().collect();
        rows.sort_by(|a, b| b.1.cmp(a.1));
        for (cat, c) in &rows {
            println!("=== {cat}: {c} ===");
            for s in &samples[**cat] { println!("   - {s}"); }
            println!();
        }
        return;
    }

    let mut total = 0u32;
    let mut clean_known = 0u32; // sentences with every token known
    let mut vocab: BTreeMap<String, u32> = BTreeMap::new();

    // Pattern-gap probing (capped, validator is heavy).
    let mut validated = 0usize;
    let mut pat_valid = 0u32;
    let mut pat_samples: Vec<String> = Vec::new();

    for (_p, doc) in &files {
        for s in &doc.sentences {
            // Resolve exactly as the validator does — including the caps mask,
            // without which every name/acronym/numeral is a false unknown.
            let (words, tags) = resolve_like_validator(lex, s);
            if words.len() < 6 || words.len() > 40 { continue; }
            total += 1;
            let unknown: Vec<&String> = words.iter().zip(tags.iter())
                .filter(|(_, t)| matches!(t, WordType::Unknown))
                .map(|(w, _)| w)
                .collect();
            if unknown.is_empty() {
                clean_known += 1;
                // Only fully-known sentences are candidates for pattern gaps.
                if validated < maxval {
                    validated += 1;
                    if matches!(v.validate(s).result, ValidationResult::Valid) {
                        pat_valid += 1;
                    } else if pat_samples.len() < 60 {
                        let toks: Vec<String> = words.iter().zip(tags.iter())
                            .map(|(w, t)| format!("{w}/{t:?}")).collect();
                        pat_samples.push(format!("{s}\n      {}", toks.join(" ")));
                    }
                }
            } else {
                for u in unknown {
                    let key: String = u.trim_matches(|c: char| !c.is_alphanumeric())
                        .to_lowercase();
                    if !key.is_empty() {
                        *vocab.entry(key).or_default() += 1;
                    }
                }
            }
        }
    }

    println!("\n=== CORPUS: {total} candidate sentences; {clean_known} have every token known ({:.0}%) ===",
        100.0 * clean_known as f32 / total.max(1) as f32);

    println!("\n=== VOCAB GAPS: {} distinct unknown words (top 140 by blocked sentences) ===", vocab.len());
    let mut rows: Vec<(&String, &u32)> = vocab.iter().collect();
    rows.sort_by(|a, b| b.1.cmp(a.1).then(a.0.cmp(b.0)));
    for (w, c) in rows.iter().take(140) {
        print!("{c:>3} {w:<16}");
        if (rows.iter().position(|r| r.0 == *w).unwrap() + 1) % 4 == 0 { println!(); }
    }
    println!();

    println!("\n=== PATTERN GAPS: of {validated} all-known sentences validated, {pat_valid} valid; {} rejected (sample) ===",
        validated as u32 - pat_valid);
    for s in &pat_samples {
        println!("   - {s}");
    }
}
