// The engine bugs found writing Intellectus's knowledge answers
// (ENGINEERING_NOTES, 2026-12-23). Each case is paired with a control that
// differs in one slot; prints verdict, tags and the sentence split.

use lexicon_grammaticae::{init_patterns, resolve_like_validator, utils, Lexicon, ValidationResult, Validator};

fn main() {
    let mut lexicon = Lexicon::new();
    lexicon.load_all();
    init_patterns(&mut lexicon);
    let v = Validator::new(&lexicon);
    let cases: &[(&str, &str)] = &[
        ("The koala is a herbivore.", "The lion is a carnivore."),
        ("The koala is an herb.", "The koala is a herb."),
        ("The available information does not say whether a dog is a cat.", "The available information does not say if a dog is a cat."),
        ("The available information does not say where the koala lives.", "The available information does not say what the koala eats."),
        ("I know where the koala lives.", "I know what the koala eats."),
        ("It does not say where he lives.", "It does not say what he eats."),
        ("Its habitats are eucalyptus forest and woodland.", "Its habitats are forest and woodland."),
        ("Its habitat is eucalyptus forest.", "Its habitat is forest."),
        ("Its habitats are forests and woodlands.", "Its foods are fruits and leaves."),
        ("The fuel is olive oil.", "The fuel is oil."),
        ("We drink orange juice.", "We drink juice."),
        ("Koalas live in eucalyptus forest.", "Koalas live in forest."),
        ("The koala eats eucalyptus leaves.", "The koala eats leaves."),
        ("The habitat is the eucalyptus forest.", "The habitat is the forest."),
        ("It does not say where he live.", "It do not say where he lives."),
        ("It does not says whether he lives.", "He ate where she lives."),
        ("Beckon is signal someone to approach.", "Booze is drink alcohol heavily."),
        ("Care is feel concern or interest.", "Blab is reveal secrets by talking carelessly."),
        ("Arthritis is painful inflammation and stiffness of the joints.", "Astonishment is great surprise."),
        ("A cow is a fully grown female of domestic cattle.", "A brat is a badly behaved child."),
        ("No. A boy is a mammal.", "No, a boy is a mammal."),
        ("A bovine is an ungulate.", "A cow is an ungulate."),
        ("A bass is a fish.", "A trout is a fish."),
    ];
    for (case, control) in cases {
        for s in [case, control] {
            let d = v.validate(s);
            let ok = matches!(d.result, ValidationResult::Valid);
            let (w, t) = resolve_like_validator(&lexicon, s);
            let tags: Vec<String> = w.iter().zip(&t).map(|(w, t)| format!("{w}/{t:?}")).collect();
            println!("{} {s}\n    {}\n    split: {:?}", if ok { "OK " } else { "REJ" }, tags.join(" "), utils::split_sentences(s));
            println!("    matched {:?} issues {:?}", d.matched_patterns, d.grammar_issues);
        }
        println!();
    }
}
