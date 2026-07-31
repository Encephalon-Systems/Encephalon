use lexicon_grammaticae::lexicon::Lexicon;
use lexicon_grammaticae::patterns;
use lexicon_grammaticae::validator::Validator;

// Throwaway regression-guard probe for the resolver/validator changes of the
// current session. Prints, per sentence, whether any pattern matched and the
// resolved tag sequence. Update the list when a session touches the resolver.
fn main() {
    let mut lex = Lexicon::new();
    lex.load_all();
    patterns::init_patterns(&mut lex);
    let v = Validator::new(&lex);
    for s in [
        // Article + verb-homograph head/modifier → noun (rule 0-pn2): an
        // unregistered proper noun ("Gage", "Crafts") after "the" can't be a
        // finite verb, so it is retagged to a noun and the NP validates.
        "the Gage version was a reconstruction",
        "Historians regard the Gage version as a dramatized reconstruction",
        "Most historians regard the Gage text as a dramatized reconstruction",
        "the Crafts put their plan into motion",
        "in December 1848 the Crafts put into motion an audacious plan",
        // Must stay UNTOUCHED by rule 0-pn2:
        //  - lower-case "-ed" nominalizations / reduced relatives,
        //  - demonstrative-pronoun subjects (not articles).
        "the enslaved were freed",
        "the accused testified before the court",
        "these differ from those",
        // Plain noun-noun compound (the ProperNoun modifier path piggybacks on
        // this compound-modifier peel).
        "the dog house is old",
    ] {
        let pats = v.get_matched_patterns(s);
        println!("{} {:?} tags: {:?}", if pats.is_empty() { "✗" } else { "✓" }, s, v.get_tags(s));
    }
}
