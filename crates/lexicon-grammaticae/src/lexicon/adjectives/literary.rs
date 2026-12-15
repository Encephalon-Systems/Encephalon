// lexicon/adjectives/literary.rs - Advanced, literary, and technical adjectives.
//
// These descriptive words are tagged as adjectives for the grammar engine and
// mirror the thesaurus expansion in `thesaurus/adjectives/`. Kept in one file
// (rather than scattered across the semantic-category files) because the
// category is purely organizational for adjectives — every word here resolves
// to WordType::Adjective regardless.

use super::super::{Lexicon, WordType};

fn add(lexicon: &mut Lexicon, words: &[&str]) -> usize {
    for w in words {
        lexicon.add_word(w, WordType::Adjective);
    }
    words.len()
}

pub fn load(lexicon: &mut Lexicon) -> usize {
    add(lexicon, &[
        // Corpus-harvested adjectives (biographical/historical prose).
        "anonymous", "argentine", "congressional", "criminological", "devout",
        "eldest", "homeless", "scholarly", "tireless", "unfounded", "wartime",
        "ideal", "theological", "penal", "sympathetic", "mysterious", "momentous",
        "outspoken", "unmarked", "unpunished", "institutionalized",
    ]) + add(lexicon, &[
        "aberrant", "abject", "abortive", "abstruse", "acerbic", "acrimonious",
        "adroit", "affected", "alacritous", "alluring", "amenable", "amicable",
        "amorphous", "anachronistic", "anodyne", "anomalous", "antithetical",
        "apocryphal", "apoplectic", "appurtenant", "arcane", "archetypal",
        "arrant", "atavistic", "avaricious", "avuncular",
        "baroque", "bawdy", "beatific", "bedraggled", "benighted", "bereft",
        "bilious", "blasphemous", "blithe", "bovine", "bucolic", "bumptious",
        "byzantine",
        "cadaverous", "cagey", "calamitous", "callow", "captious", "carnal",
        "castigatory", "catatonic", "cerebral", "chimerical", "churlish",
        "collusive", "comestible", "commodious", "compendious", "complaisant",
        "conciliatory", "concomitant", "condign", "conjugal", "connubial",
        "consanguine", "contiguous", "contumacious", "coterminous", "crepuscular",
        "cyclopean",
        "debonair", "deciduous", "decorous", "deferential", "deleterious",
        "demonstrative", "desiccated", "diaphanous", "dilatory", "discursive",
        "distrait", "diurnal", "doctrinaire", "dolorous", "doughty", "dowdy",
        "droll", "dulcet", "dyspeptic",
        "ebullient", "edacious", "effete", "effulgent", "egregious", "elegiac",
        "emollient", "empyreal", "epicurean", "equanimous", "erstwhile",
        "execrable", "exigent", "expeditious", "expurgatory", "extant",
        "extemporaneous",
        "factious", "factitious", "fallow", "fecund", "feral", "figurative",
        "finical", "flagitious", "foppish", "fraught", "frowzy", "fustian",
        "gauche", "gibbous", "glabrous", "gnomic", "gossamer", "gracile",
        "grandiloquent", "gustatory",
        "halcyon", "heterodox", "hidebound", "hirsute", "histrionic", "hoary",
        "homiletic", "hortatory",
        "ignominious", "impecunious", "importunate", "improvident", "inchoate",
        "incipient", "incommodious", "indigent", "ineluctable", "inestimable",
        "infelicitous", "insouciant", "inveterate", "invidious",
        "jejune", "jingoistic", "jocose", "jocund",
        "labile", "lachrymose", "lambent", "lascivious", "laudatory", "libelous",
        "libidinous", "lissome", "lubricious",
        "malefic", "maudlin", "mendicant", "mettlesome", "minatory", "mincing",
        "misanthropic", "multifarious", "munificent",
        "nugatory",
        "obdurate", "obeisant", "obfuscatory", "opprobrious", "ossified", "otiose",
        "palliative", "panegyric", "parlous", "pathological", "pellucid",
        "penurious", "peripatetic", "pertinacious", "pithy", "plangent",
        "plenary", "portentous", "potable", "precipitate", "predacious",
        "prehensile", "prepossessing", "preternatural", "probative", "prolix",
        "protean", "provident", "puissant", "pulchritudinous", "purblind",
        "putative", "putrescent",
        "quixotic",
        "rarefied", "recondite", "recreant", "recumbent", "refulgent", "riparian",
        "risible", "roseate", "rubicund", "ruminative",
        "sapient", "saturnine", "senescent", "sententious", "sentient",
        "seraphic", "simian", "slatternly", "sodden", "somnolent", "splenetic",
        "stentorian", "stolid", "stygian", "supine", "supplicant",
        "tactile", "tantamount", "temerarious", "tendentious", "tenebrous",
        "timorous", "trite", "tumescent", "tumid", "turbid",
        "undulant",
        "vainglorious", "variegated", "vatic", "verminous", "vertiginous",
        "vestigial", "vitriolic", "vituperative",
        "wayward", "wheedling", "wonted",
    ]) + add(lexicon, &[
        // Common adjectives that previously lived ONLY in the verb sublexicon
        // (pure adjectives with no verb sense), so the resolver mis-tagged them
        // V.base and generated bogus inflections (sly yielding slied). Scrubbed
        // from the verb list and registered here so they resolve to Adjective.
        // See the verb-list-noun-pollution cleanup notes.
        "sly", "slender", "sloppy", "dual", "dynamic", "eerie", "exquisite",
        "frantic", "frugal", "glum", "gorgeous", "grand", "jovial", "kooky",
        "lethal", "lewd", "luscious", "lush", "manifold", "meager", "oblique",
        "onerous", "opulent", "ornate", "petty", "prim", "quaint", "rampant",
        "rural", "sallow", "snug", "somber", "sore", "stark", "suave", "sultry",
        "sunny", "swift", "taut", "toxic", "vagrant", "vague", "vapid",
        "vernacular", "vertical", "volatile", "wary", "wild", "wry", "lenient",
        "oral", "royal", "cozy", "cosy",
    ]) + add(lexicon, &[
        // Descriptive everyday adjectives mirrored from the thesaurus expansion
        // (thesaurus/adjectives/). Texture, terrain, build, weather, and temper
        // words that fill out the descriptive vocabulary.
        "antsy", "blotchy", "bristly", "boozy", "buxom", "brambly", "boggy",
        "craggy", "crusty", "chiseled", "cavernous", "crotchety", "curmudgeonly",
        "dappled", "dingy", "dumpy", "drizzly", "darned", "draughty",
        "flinty", "frayed", "ferny", "grungy", "loamy", "lumbering",
        "lionhearted", "moth-eaten", "pulpy", "pudgy", "peaky", "poky",
        "patched", "plainspoken", "scraggy", "swarthy", "sooty", "starchy",
        "stocky", "squat", "silty", "sunlit", "sweltering", "stouthearted",
        "spendthrift", "tousled",
    ]) + add(lexicon, &[
        // Common descriptive/evaluative adjectives that were missing entirely and
        // show up constantly in biographical & historical prose ("a radical
        // pamphlet", "an influential writer", "a moral question", "a fearless
        // prophet"). "gay" and "moral" also have noun senses, but the adjective
        // reading is what prose needs; the homograph resolver picks the noun
        // reading after a determiner.
        "moral", "immoral", "amoral", "gay", "radical", "influential",
        "prominent", "famous", "infamous", "renowned", "militant", "fearless",
        "brutal", "ruthless", "relentless", "uncompromising", "lasting",
        "enduring", "notable", "noted", "celebrated", "controversial",
        "revolutionary", "oppressive", "tyrannical",
        "totalitarian", "authoritarian", "systematic", "widespread",
        "long-standing", "free-born",
        "civil", "general", "ideological", "nonviolent", "violent",
        "political", "social", "economic", "religious", "racial", "ethnic",
        "federal", "constitutional", "legal", "illegal", "legislative",
        "presidential", "imperial", "colonial", "military", "civilian",
        "specific", "particular", "official", "unofficial",
        "precarious", "mere", "protestant", "catholic", "secular",
        "notorious", "lifelong", "foundational", "fanatical", "mainstream",
        "unconstitutional", "earliest",
    ])
}
