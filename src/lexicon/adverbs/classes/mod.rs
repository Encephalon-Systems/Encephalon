// lexicon/adverbs/classes/ - Cross-cutting adverb CLASSIFICATION, not vocabulary.
//
// Files here register no words. They take adverbs the sublexicons in the parent
// directory already loaded and add a semantic bit to
// `lexicon::adverbs::category`, so the validator can reason about what an adverb
// may modify.
//
// Why a subdirectory rather than another file next to manner.rs: the parent
// directory is the *vocabulary* directory, and `tests/thesaurus_coverage.rs`
// hard-enforces "every lexicon adverb has a thesaurus entry" by naively
// harvesting every quoted lowercase token from the .rs files DIRECTLY inside it
// (`files_in` is one level, deliberately not recursive). That scanner cannot
// tell a `lexicon.add_word` call from a category tag, so a classification list
// sitting there would be read as ~65 new vocabulary entries and demand a
// thesaurus entry apiece for words the engine never registered. Keeping
// classification in its own subtree keeps that guard measuring exactly what it
// is meant to measure.
//
// If you add a file here, it must stay word-registration-free. Anything that
// introduces new vocabulary belongs one level up, thesaurus entries and all.

pub mod viewpoint;
