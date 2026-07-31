// Probe: for each candidate suffix, what POS do the words the AUTHORED lexicon
// already knows actually take? Decides the default classify() routing for the
// bulk import instead of guessing.
use lexicon_grammaticae::lexicon::{Lexicon, WordType};

fn main() {
    let mut lex = Lexicon::new();
    lex.load_all();

    let suffixes = [
        "ic", "al", "ial", "ary", "ory", "ine", "ide", "ium", "osis", "itis", "ism", "ist",
        "ment", "ness", "tion", "ity", "ance", "ence", "age", "ure", "esque", "oid", "ile",
    ];
    // Only judge words the authored lexicon knows directly, so bulk-imported
    // guesses can't vote on their own classification.
    let bulk: std::collections::HashSet<&str> =
        lexicon_grammaticae::lexicon::bulk_vocab::WORDS.iter().copied().collect();

    println!("{:>6}  {:>6} {:>6} {:>6}  {}", "suffix", "adj", "noun", "verb", "verdict");
    for s in suffixes {
        let (mut adj, mut noun, mut verb) = (0, 0, 0);
        let mut adj_ex: Vec<&str> = vec![];
        let mut noun_ex: Vec<&str> = vec![];
        for (w, types) in lex.words.iter() {
            if w.len() <= s.len() + 1 || !w.ends_with(s) || bulk.contains(w.as_str()) {
                continue;
            }
            let has = |t: WordType| types.contains(&t);
            if has(WordType::Adjective) {
                adj += 1;
                if adj_ex.len() < 5 { adj_ex.push(w); }
            } else if has(WordType::NounSg) || has(WordType::NounPl) {
                noun += 1;
                if noun_ex.len() < 5 { noun_ex.push(w); }
            } else if has(WordType::VerbBase) {
                verb += 1;
            }
        }
        let total = adj + noun + verb;
        let verdict = if total < 10 {
            "(too few)".to_string()
        } else if adj * 2 > total {
            format!("ADJ {}%", adj * 100 / total)
        } else if noun * 2 > total {
            format!("NOUN {}%", noun * 100 / total)
        } else {
            format!("mixed adj={}% noun={}%", adj * 100 / total, noun * 100 / total)
        };
        println!("{s:>6}  {adj:>6} {noun:>6} {verb:>6}  {verdict}");
        if total >= 10 {
            println!("           adj: {adj_ex:?}");
            println!("          noun: {noun_ex:?}");
        }
    }
}
