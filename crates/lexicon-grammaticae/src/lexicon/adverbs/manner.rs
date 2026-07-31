// lexicon/adverbs/manner.rs - Manner adverbs (how something is done)

use super::super::{Lexicon, WordType};

fn add(lexicon: &mut Lexicon, words: &[&str]) -> usize {
    for w in words {
        lexicon.add_word(w, WordType::Adverb);
    }
    super::category::tag_many(words, super::category::AdvCategory::MANNER);
    words.len()
}

pub fn load(lexicon: &mut Lexicon) -> usize {
    let mut count = 0;

    // Corpus-harvested manner/viewpoint adverbs (biographical/historical prose).
    count += add(lexicon, &[
        "physically", "politically", "posthumously", "violently", "legally",
        "morally", "narrowly", "extensively", "ideologically", "brutally",
        "explosively", "falsely", "famously", "improperly", "successfully",
        "wholly", "mysteriously", "theologically",
        // Vocab-dump harvest (2026-06-24).
        "importantly", "economically", "ruthlessly", "savagely", "voluntarily",
        "mockingly", "solely",
    ]);

    // Stance/viewpoint manner adverbs (common in expository prose).
    count += add(lexicon, &[
        "personally", "publicly", "privately", "officially", "openly",
        "secretly", "reportedly", "allegedly", "supposedly", "individually",
        "collectively", "increasingly", "repeatedly", "formally",
        "regardless", "largely", "actively", "somehow", "racially",
        "retroactively", "notoriously",
        "paradoxically", "strangely", "hereditarily",
    ]);

    // Speed manner adverbs
    count += add(lexicon, &[
        "quickly", "slowly", "rapidly", "speedily", "swiftly", "hastily",
        "leisurely", "gradually", "steadily", "briskly", "promptly",
        "instantly", "immediately", "abruptly", "suddenly", "gradually",
        "sluggishly", "deliberately", "unhurriedly", "expeditiously",
        "hurriedly", "briskly", "cursorily", "perfunctorily",
        "expeditiously",
        "wearily", "clumsily", "gracefully", "eagerly", "reluctantly", "anxiously",
        "cheerfully", "bitterly", "nervously", "calmly", "boldly", "cautiously",
        "fiercely", "recklessly", "stubbornly", "timidly", "humbly", "sincerely",
    ]);
    
    // Emotional manner adverbs
    count += add(lexicon, &[
        "happily", "sadly", "angrily", "calmly", "cheerfully", "gloomily",
        "joyfully", "miserably", "optimistically", "pessimistically", "serenely",
        "eagerly", "anxiously", "nervously", "excitedly", "fearfully",
        "proudly", "ashamedly", "jealously", "enviously", "lovingly",
        "hatefully", "kindly", "cruelly", "gently", "roughly", "tenderly",
        "warmly", "coldly", "enthusiastically", "reluctantly", "willingly",
        "joyously", "ecstatically", "sorrowfully", "woefully", "gleefully",
        "morosely", "cheerlessly", "despairingly", "hopelessly", "lightheartedly",
        "gleefully", "jovially", "merrily", "mirthfully", "blithely",
    ]);
    
    // Quality manner adverbs
    count += add(lexicon, &[
        "easily", "carefully", "carelessly", "quietly", "loudly", "softly",
        "smoothly", "clearly", "deeply", "directly", "firmly", "freely",
        "fully", "greatly", "highly", "mostly", "nearly", "nicely", "openly",
        "partly", "poorly", "purely", "sharply", "shortly", "simply",
        "slightly", "strongly", "surely", "tightly", "truly", "widely",
        "wisely", "foolishly", "bravely", "cowardly", "modestly", "arrogantly",
        "thoroughly", "meticulously", "scrupulously", "conscientiously",
        "haphazardly", "sloppily", "neatly", "orderly", "chaotically",
        "systematically", "methodically", "precisely", "accurately",
    ]);
    
    // Action manner adverbs
    count += add(lexicon, &[
        "elegantly", "gracefully", "majestically", "triumphantly", "victoriously",
        "aggressively", "amicably", "cautiously", "dramatically", "frantically",
        "grudgingly", "hesitantly", "impulsively", "lazily", "methodically",
        "obediently", "patiently", "spontaneously", "tentatively",
        "unexpectedly", "vigorously", "zealously", "diligently", "faithfully",
        "honestly", "sincerely", "thoughtfully", "respectfully", "rudely",
        "tactfully", "diplomatically", "cunningly", "slyly", "stealthily",
        "furtively", "covertly", "overtly", "blatantly", "flagrantly",
    ]);
    
    // Communication manner adverbs
    count += add(lexicon, &[
        "articulately", "eloquently",
        "politely", "impolitely", "formally", "informally", "casually",
        "seriously", "jokingly", "sarcastically", "ironically", "literally",
        "figuratively", "metaphorically", "symbolically", "verbosely", "concisely",
        "succinctly", "bluntly", "frankly", "candidly", "explicitly",
        "implicitly", "ambiguously", "unequivocally", "emphatically",
    ]);
    
    // Physical action manner adverbs
    count += add(lexicon, &[
        "clumsily", "gracefully", "awkwardly", "skillfully", "expertly",
        "masterfully", "amateurishly", "professionally", "sloppily", "tidily",
        "messily", "cleanly", "precisely", "inaccurately", "correctly",
        "incorrectly", "perfectly", "imperfectly", "flawlessly", "faultily",
        "deftly", "adroitly", "nimbly", "agilely", "ponderously",
        "laboriously", "arduously", "effortlessly", "painstakingly",
    ]);
    
    // Sensory manner adverbs
    count += add(lexicon, &[
        "brightly", "dimly", "loudly", "silently", "sweetly", "sourly",
        "bitterly", "salty", "fragrantly", "odorously",
        "smoothly", "roughly", "softly", "hardly", "warmly", "coolly",
        "hotly", "coldly", "wetly", "dryly", "sharply", "dully",
        "piercingly", "melodiously", "harmoniously", "discordantly",
        "tunefully",
    ]);
    
    // Work/effort manner adverbs
    count += add(lexicon, &[
        "industriously", "painstakingly",
        "laboriously", "arduously", "strenuously", "energetically", "tirelessly",
        "doggedly", "persistently",
        "diligently", "conscientiously", "meticulously", "thoroughly",
        "earnestly", "zealously", "fervently", "passionately",
    ]);

    // Additional manner adverbs (expansion).
    count += add(lexicon, &[
        "gorgeously", "graciously", "grandly", "graphically", "grotesquely",
        "grumpily", "gauchely", "gloriously", "gluttonously", "girlishly",
        "jokingly", "jaggedly", "joltingly", "jocularly", "jumpily",
        "knowledgeably", "kiddingly", "kindheartedly",
        "questionably", "quarrelsomely", "quizzingly", "quakingly",
        "verbosely", "vapidly", "vexatiously", "vindictively", "viscerally",
        "vivaciously", "variably",
        "watchfully", "waveringly", "weightily", "wholesomely", "wondrously",
        "woodenly", "wordlessly", "wretchedly", "winningly", "witheringly",
        "abrasively", "brusquely", "curtly", "tactfully", "tactlessly",
        "sullenly", "wistfully", "ruefully", "smugly", "sheepishly",
        "candidly", "bluntly", "tersely", "succinctly", "eloquently",
        "incoherently", "haltingly", "breathlessly", "wheezily",
        "decisively", "tentatively", "gingerly", "deftly", "clumsily",
    ]);

    count
}