// examples/sense_probe.rs - Throwaway probe for the semantic sense checker.
// Runs each sentence through the Validator (grammar gate) and, when grammatical,
// prints the `coherence_tagged` verdict so we can find false pos/neg.

use lexicon_grammaticae::lexicon::Lexicon;
use lexicon_grammaticae::patterns::init_patterns;
use lexicon_grammaticae::validator::Validator;
use lexicon_grammaticae::SemanticAnalyzer;

fn report(
    validator: &Validator,
    analyzer: &SemanticAnalyzer,
    s: &str,
    expect_flag: bool,
) {
    let words: Vec<String> = s.split_whitespace().map(|w| w.to_string()).collect();
    if !validator.is_valid(s) {
        println!("  [grammar-rejected] {s}");
        return;
    }
    let tags = validator.get_tags(s);
    let flagged = matches!(analyzer.coherence_tagged(&words, &tags), Some(r) if !r.plausible);
    let mark = if flagged == expect_flag { "ok " } else { "XX " };
    println!("  {mark} flag={flagged:<5} {s}");
}

fn main() {
    let mut lexicon = Lexicon::new();
    lexicon.load_all();
    init_patterns(&mut lexicon);
    let validator = Validator::new(&lexicon);
    let analyzer = SemanticAnalyzer::new({
        let mut l = Lexicon::new();
        l.load_all();
        init_patterns(&mut l);
        l
    });

    // Locomotion tier: TRUE POSITIVES (should FLAG).
    println!("-- locomotion: should FLAG --");
    for s in [
        "the pencil walks", "the spoon gallops", "the rock tiptoes",
        "the chair strolls", "the table trudged", "the bottle waddles",
        "the brick hiked", "the lamp swims",
    ] {
        report(&validator, &analyzer, s, true);
    }
    // Locomotion tier: FALSE-POSITIVE GUARD (should NOT flag).
    println!("-- locomotion: should NOT flag --");
    for s in [
        // generic motion / excluded verbs for inanimates
        "the river flows", "the car drives", "the train runs", "the wheel turns",
        "the ball rolls", "the door swings", "the leaf falls", "the boat sails",
        "the plane climbs", "the smoke rises", "the clock runs", "the engine races",
        // self-mobile artifacts
        "the robot walks", "the puppet danced",
        // animate subjects
        "the cat walks", "the soldier marched", "the horse gallops",
    ] {
        report(&validator, &analyzer, s, false);
    }
    println!();

    // Animal-verb tier: TRUE POSITIVES (inanimate subject, animal-only verb).
    println!("-- animal verbs: should FLAG --");
    for s in [
        "the table moos", "the bottle grazes", "the lamp hibernates",
        "the brick slithers", "the spoon forages", "the box scavenges",
    ] {
        report(&validator, &analyzer, s, true);
    }
    // Animal-verb tier: FALSE-POSITIVE GUARD (animal subjects / idiomatic uses).
    println!("-- animal verbs: should NOT flag --");
    for s in [
        "the cow moos", "the horse neighs", "the snake slithers",
        "the bear hibernates", "the goat grazes",
    ] {
        report(&validator, &analyzer, s, false);
    }
    // Ripeness / literacy adjective tiers.
    println!("-- ripeness/literacy: should FLAG --");
    for s in ["the chair is ripe", "the table is literate"] {
        report(&validator, &analyzer, s, true);
    }
    println!("-- ripeness/literacy: should NOT flag --");
    for s in [
        "the banana is ripe", "the apple is unripe", "the teacher is literate",
        "the time is ripe", "the idea is ripe",
    ] {
        report(&validator, &analyzer, s, false);
    }
    // Human-only verb tier.
    println!("-- human-only verbs: should FLAG --");
    for s in [
        "the table preaches", "the dog litigates", "the rock lectures",
        "the spoon gossips", "the cat auditions",
    ] {
        report(&validator, &analyzer, s, true);
    }
    println!("-- human-only verbs: should NOT flag --");
    for s in [
        "the teacher lectures", "the lawyer litigates", "the priest preaches",
        "the state prosecutes", "the committee arbitrates",
    ] {
        report(&validator, &analyzer, s, false);
    }
    // Wildness / age adjective tiers.
    println!("-- wildness/age: should FLAG --");
    for s in ["the lamp is feral", "the car is teenage", "the elderly box rusts"] {
        report(&validator, &analyzer, s, true);
    }
    println!("-- wildness/age: should NOT flag --");
    for s in [
        "the cat is feral", "the elderly woman sleeps", "the teenage boy runs",
    ] {
        report(&validator, &analyzer, s, false);
    }
    println!();

    // Coverage scan: everyday inanimate subjects + a clearly-animate verb.
    // [FLAG] = checker has a verdict; [noop]/[ok] = coverage hole.
    let cov_nouns = [
        "stone", "pencil", "spoon", "fork", "knife", "plate", "cup", "bottle",
        "lamp", "clock", "mirror", "window", "door", "wall", "fence", "brick",
        "rope", "shoe", "hat", "coat", "ring", "coin", "key", "box", "bag",
        "hammer", "nail", "wheel", "ladder", "bucket", "broom", "candle", "pillow",
        "blanket", "towel", "mountain", "valley", "desert", "cloud", "shadow",
        // Every inanimate noun the generator's fill pools can produce — a miss
        // here surfaces directly in generated output.
        "book", "car", "house", "day", "time", "hand", "eye", "water",
        "room", "word", "place", "life", "thing", "way", "year", "night",
        "morning", "mind", "world", "city", "school", "job", "name", "story",
        "fact", "idea", "question", "answer", "problem", "dream", "heart",
        "voice", "sun", "moon", "tree", "road", "table", "chair", "letter",
        "phone", "garden", "light", "moment", "thought", "feeling",
    ];
    let mut cov_flag = 0;
    let mut cov_miss = 0;
    for n in cov_nouns {
        let s = format!("the {n} laughs");
        let words: Vec<String> = s.split_whitespace().map(|w| w.to_string()).collect();
        if !validator.is_valid(&s) {
            continue;
        }
        let tags = validator.get_tags(&s);
        match analyzer.coherence_tagged(&words, &tags) {
            Some(r) if !r.plausible => cov_flag += 1,
            _ => {
                cov_miss += 1;
                println!("[MISS] {s}");
            }
        }
    }
    println!("coverage: {cov_flag} flagged / {cov_miss} missed\n");

    // Clause-aware predications, existential inversion, passives, perfects.
    println!("-- clause/inversion/voice: should FLAG --");
    for s in [
        "the man sleeps because the rock thinks",
        "the woman sang and the table listened",
        "there live the free stones",
        "the rock gleams and sleeps",
        "the rock has eaten",
        // small clause: the embedded subject claims the embedded verb
        // (a verb with a noun homograph like "dream" would tag as a noun
        // here, so use an unambiguous one)
        "the man watched the rock eat",
    ] {
        report(&validator, &analyzer, s, true);
    }
    println!("-- clause/inversion/voice: should NOT flag --");
    for s in [
        "the story he loves is old",
        "the owner of the rock sleeps",
        "the story is told",
        "the bread is baked and eaten",
        "there live three dogs",
        "there never lived the stones",
        "the rock never sleeps and the man eats",
    ] {
        report(&validator, &analyzer, s, false);
    }
    println!();

    let probes = [
        // expected-implausible (should flag)
        "the rock sleeps",
        "the table thinks",
        "the man eats a car",
        "the dog votes",
        "the car is hungry",
        "the idea sleeps",
        "the pencil walks",
        "the book listens",
        "the water reads a letter",
        "the stone laughs",
        "the cat drives the truck",
        "the chair eats bread",
        "the number runs",
        // expected-plausible (should NOT flag)
        "the cat sleeps",
        "the man eats bread",
        "the company hired workers",
        "the river flows",
        "the woman reads a book",
        "the dog barks",
        "the engine roared",
        "the child drinks milk",
        "the soldier fired the rifle",
        "the teacher writes a note",
    ];

    for s in probes {
        let words: Vec<String> = s.split_whitespace().map(|w| w.to_string()).collect();
        let valid = validator.is_valid(s);
        if !valid {
            println!("[grammar-rejected] {s}");
            continue;
        }
        let tags = validator.get_tags(s);
        match analyzer.coherence_tagged(&words, &tags) {
            Some(r) if !r.plausible => println!("[FLAG]  {s}  -> {:?}", r.violations),
            Some(_) => println!("[ok  ]  {s}"),
            None => println!("[noop ]  {s}"),
        }
    }
}
