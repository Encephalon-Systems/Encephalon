//! What the engine's role analysis gives the passage reader, sentence by
//! sentence: subject, predicate lemma, object, recipient, obliques. The
//! tolerant reader builds its world model from these rather than from
//! string prefixes, so whatever this prints wrong, the reader reads wrong.
use lexicon_grammaticae::{init_patterns, Lexicon, Validator};

fn main() {
    let mut lex = Lexicon::new();
    lex.load_all();
    init_patterns(&mut lex);
    let v = Validator::new(&lex);
    let sentences: Vec<String> = std::env::args().skip(1).collect();
    let default = [
        "Mary went back to the kitchen.", "John travelled to the hallway.",
        "Sandra journeyed to the garden.", "Daniel moved to the office.",
        "John grabbed the football there.", "Mary picked up the milk.",
        "Mary got the apple there.", "Daniel took the milk there.",
        "John put down the football.", "Mary discarded the milk.",
        "Sandra dropped the apple.", "Daniel left the milk there.",
        "Fred gave the football to Jeff.", "Fred handed Jeff the football.",
        "Bill passed the milk to Mary.",
        "John and Mary went to the garden.", "Then she went to the office.",
        "Following that they moved to the hallway.", "After that he journeyed to the park.",
        "Yesterday Julie went to the park.", "Julie went to the school this morning.",
        "Mary is no longer in the kitchen.", "John is not in the hallway.",
        "Bill is either in the kitchen or the park.", "Sandra is in the garden.",
        // controls: ordinary narrative, not bAbI
        "Sarah walked to school with her umbrella.", "The dog ran into the yard.",
        "Grandma baked a pie in the kitchen.",
    ];
    let list: Vec<&str> = if sentences.is_empty() { default.to_vec() } else { sentences.iter().map(String::as_str).collect() };
    for s in list {
        let d = v.validate(s);
        println!("{s}   [{:?}]", d.result);
        for c in d.clauses(&lex) {
            let w = |i: usize| d.words[i].as_str();
            let arg = |a: &lexicon_grammaticae::roles::Argument| {
                let mods: Vec<&str> = a.modifiers.iter().map(|&m| w(m)).collect();
                if mods.is_empty() { w(a.head).to_string() } else { format!("{} {}", mods.join(" "), w(a.head)) }
            };
            print!("    {} lemma={} subj={}", w(c.predicate), c.lemma, arg(&c.subject));
            if c.passive { print!(" PASSIVE"); }
            if let Some(o) = &c.object { print!(" obj={}", arg(o)); }
            if let Some(o) = &c.indirect_object { print!(" iobj={}", arg(o)); }
            if let Some(x) = c.complement { print!(" compl={}", w(x)); }
            for (p, a) in &c.obliques { print!(" [{} {}]", w(*p), arg(a)); }
            println!();
        }
    }
}
