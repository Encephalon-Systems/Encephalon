use lexi::answer::{Context, Mind, reply_to_turn};
use lexicon_grammaticae::{Lexicon, Validator, init_patterns};

#[test]
fn paraphrases_preserve_constraints() {
    let mut lex = Lexicon::new();
    lex.load_all();
    init_patterns(&mut lex);
    let v = Validator::new(&lex);
    let (mut ctx, mut mind) = (Context::new(), Mind::new());
    macro_rules! check {
        ($input:expr,$expected:expr) => {{
            let reply = reply_to_turn(&mut ctx, &mut mind, &lex, &v, $input);
            println!("{} => {}", $input, reply);
            assert!(
                reply.to_lowercase().contains($expected),
                "{} => {}",
                $input,
                reply
            );
        }};
    }
    check!("I live in New Haven.", "new haven");
    check!("Actually, I live in Dublin.", "dublin");
    check!("What town do I live in now?", "dublin");
    check!("Forget where I live.", "cleared");
    check!("Where do I live?", "don't know");
    check!("My recital is on 2096-02-28.", "2096-02-28");
    check!("Push it back by two days.", "2096-03-01");
    check!("Bring my recital forward one day.", "2096-02-29");
    check!("New topic.", "discuss");
    check!("Push it back a week.", "which plan");
    check!("When is my recital?", "2096-02-29");
    check!("Mira put a key in the bag.", "bag");
    check!("She put another key in the jar.", "jar");
    check!("Where did she put the key?", "which");
    check!("The first one.", "bag");
    check!("If Max is calm and ready, then Eve is happy.", "premise");
    check!("Max is calm.", "premise");
    check!("Does it follow that Eve is happy?", "max is ready");
    check!("Max is ready.", "premise");
    check!("Can we infer that Eve is happy?", "yes");
}
