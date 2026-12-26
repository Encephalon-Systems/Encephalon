# Corpus changelog — `prose_scan gaps`

Every movement of the corpus figure, newest first, with what moved it and how
to read it. The current figure, how to measure it and the rules for
interpreting it live in `.claude/CLAUDE.md` under "prose_scan"; section names
below refer to that file.

Figures are `valid/rejected` over the all-known pool; the pool itself
(`all-known/candidates`) is given where it changed. The commonest mistake with
this list is reading a valid count as a quality signal — several entries below
are precision gains that LOWERED it, or wins that raised it for the wrong
reason. Each entry says which.

---

**181/75 → 182/73** (pool 256/259 → 255/258), found 2026-12-25 and NOT
attributed. The candidate count fell by one, which can only be segmentation
or tokenization, so some change between 2026-12-22 and 2026-12-25 moved it,
unmeasured at the time. The two resolver rules of 2026-12-25
(ENGINEERING_NOTES "The safeguards, the teacher and two resolver rules") do
not move it: the scan is identical with both stubbed out. Recorded as the
baseline. To attribute it, bisect the commits since 181/75.

**180/76 → 181/75** (pool 256/259, unchanged), 2026-12-22. The engine bugs
found by the Eternity Edition's port of the plan machinery (ENGINEERING_NOTES
"Eternity-port engine fixes"). One sentence moved, and rightly: "I'm sorry I
missed your call earlier; I was in a meeting." is accepted by the new
zero-"that" fallback, which restores the complementizer after
sure/glad/sorry/... and judges the result. The other fixes target
conversational shapes the corpus barely holds. Precision: 15 new MUST_REJECT
seeds, and the ratchet stays at zero.

**170/86 → 180/76** (pool 256/259, unchanged), 2026-12-22. The noun-verb
head session (ENGINEERING_NOTES "Corpus triage, noun-verb heads"): 10
sentences fixed, none newly rejected. Most of the gain is LEXICON, not
rules: 365 verb-only words gained noun readings, dual participles
("had showed", "had worked") were accepted, and adverbs bulk-imported as
plurals ("always") were fixed. The resolver rules (0c-det/all/comp, L1, L3,
L4) and one licensing fix make up the rest. The same session closed an
over-acceptance in the other direction: unlicensed imperative do-not
frames had validated "Run quickly eat the cake." Precision is held by new
MUST_REJECT seeds, and the ratchet stays at zero.

**NEW CORPUS — baseline 170/86** (pool 256/259, 99% all-known), 2026-12-19.
`history_files` was deleted for copyright risk; everything below this entry
was measured on it and is NOT comparable with anything above. The new corpus
is `corpus/`: eight Markdown files of original prose written for this repo
(stories, science, an invented town's history, instructions, letters and
opinion, invented news, description, conversation), not run through the
validator before it was committed. It accepts 66% where the old corpus
accepted 80% — read that as how much of the old figure was the engine having
been tuned on the old text, not as a regression. Engine state: the reading
session's tagger rules (bare month, 0-pastadj, elliptical numeral object) are
included. Unknown vocabulary on the first scan: `gap`, `gaps`, `o'clock`.

**2769/798 → 2902/723** (pool 3567/3984 → 3625/4016) — the READER fix for bold
label lead-ins. 997 glued label+definition pairs split, of which 543 had been
ACCEPTED as clauses. Do not quote the +133 as the win: the DEFINITION half now
parses on its own where the glued version could not. See "A bold LABEL lead-in
is two texts".

**2767/800 → 2769/798** — resolver rule 0-premod, **+2**, and NOT a win: both
sentences are heading splices that now parse as noun-phrase subjects. The rule
earns its keep on its probe, 14 real tagging bugs; this corpus contains no
clean instance of the shape. The splices were later fixed in the reader (entry
above).

**2769/798 → 2767/800** — resolver rule 0-modfr, **-2**, and a PRECISION GAIN,
not a regression. Attributed sentence-by-sentence with
`examples/probe_modfr_impact.rs`: the two lost are subjectless bullet fragments
that had been validating through a wrong verb reading, and one heading splice
was gained. See "FIXED: a clause-initial modifier read as the predicate". The
canonical case of a falling valid count that is not a loss.

**2557/687 → 2769/798** (pool 3244/3994 → 3567/3984) — the DASH fix.
`split_words` stripped `;` but left `—`/`–`/`-` as their own Unknown token, so
every sentence containing a dash was excluded from the all-known pool entirely.
323 more sentences measured, of which 212 validate. The reject count rising is
the denominator growing, not a regression. See "A dash is punctuation".

**2508/736 → 2557/687** — the NP FACTORING migration, **+49**. Coverage rising
is the expected result: a composed frame generalises to noun-phrase
realizations the enumeration never got round to writing out. See "The size was
ENUMERATION, not grammar".

**2491/753 → 2508/736** — the two NAME-CONTEXT fixes, **+17**: the title-case
participle guard, and agreement arbitrating name-vs-plural-noun. Both replace a
capitalisation reading with a syntactic one. See "Names vs words".

**2492 (pool 3245/3995) → 2491/753 (pool 3244/3994)** — segmentation, plus
pattern deduplication. The candidate count is computed BEFORE any matching, so
a change there can only be segmentation: the merged abbreviation list joined two
sentences into one that still validates. Rejects flat at 753 — DEDUPLICATION,
which removed 19% of the pattern set, changed no verdict at all, which is what
"provably unreachable" should look like from the outside.

**2454/791 → 2492/753** — the August RESOLUTION pass, **+38**, the largest move
in the project's history, larger than the original +30 tagger wave. +31 of it
landed before a single new pattern was written. Fifteen mis-tagged words, listed
under "The August log wave"; the remaining +7 came from the shapes those fixes
UNCOVERED, which could not be authored while the tags were wrong.

**2447/798 → 2454/791** — the August log wave, **+7**. Almost none of that is
the 391 new patterns: the movers are the two AGREEMENT fixes shipped beside them
— an unreadable numeral is no longer reported as a disagreement, and bare
quantifier subjects are no longer all third-singular. Both were silent hard
rejects with no issue attached, which is why no amount of pattern authoring had
found them.

**2446/799 → 2447/798** — the embedded-wh wave, **+1**: 144 patterns for one
corpus sentence, which is the expected ratio. The wave was aimed at questions a
chat produces, and this corpus is proper-noun-heavy narrative prose. Judge a
wave by the probe it was written against, not by this number.

**2444/801 → 2446/799** — fronted subordination, **+2**. See the `comma_mask`
note under "Lexicon gotchas".

**2442/803 → 2444/801** — the age-noun verb promotion, **+2**. See "Lexicon
gotchas".

**2440/805 → 2442/803** — closing the reject log, **+2**. See
`examples/probe_logs.rs`.

**2438/807 → 2440/805** — the leading-vocative work, **+2**. See the
`comma_mask` note under "Lexicon gotchas".

**2436/809 → 2438/807** — the property-probe bug hunt, **+2**: the token-based
`is_negative` (which also gave the negative route the declarative fallback
tiers it was dead-ending past), `unwrap_wrapped` for quoted dialogue, and
resolver rule 2c for declarative do-support. See `examples/probe_invariance.rs`
and `examples/probe_do_support_homograph.rs`.

**2435/810 → 2436/809** — `check_article_errors` was the ONLY reject check
reading the raw sentence (`sentence.split_whitespace()`) instead of the
tokenized words, so punctuation stayed glued to the token: `an "hour"` tested
`"hour"`, whose leading quote is not a vowel, and rejected it. Same tags as
`an hour`, opposite verdict. Now takes `&[String]`. Found by
`examples/probe_bughunt.rs`, a PROPERTY probe: perturb a sentence with
punctuation `split_words` strips, and any verdict change is a bug by
construction. Worth reusing — it took 19 mismatches to 1.

**2433/812 → 2435/810** — the a/an fix, **+2**. The three copies of
`starts_with_vowel_sound` each kept their u-/eu-/one- exception lists BELOW an
early return on the vowel LETTER, so the lists never ran and the engine
demanded "an university". `check_article_errors` feeds grammar_issues, which
forces a reject, so every "a unit"/"a Union"/"a unified"/"a one-day" in the
corpus was a false reject. Consolidated into one
`utils::starts_with_vowel_sound`; see `examples/probe_vowel_sound.rs`. Nothing
went the other way — the corpus's only "an" + u-word is "an unidentified",
which is un-+i- and still validates.

**2430/815 → 2433/812** — the knowledge-base session; no tagger, pattern or
lexicon code was touched. The likely mechanism, NOT isolated to the three
sentences: `wn_is_a("man", "animal")` is now true where it was false, so the
selectional checks can resolve animacy for man/woman/child from the taxonomy
instead of drawing no opinion. Worth confirming before relying on it.

**2400 → 2430** — the first TAGGER wave, **+30**: the 0-prep retag
(beside/behind/inside/... resolved Adverb before a noun phrase) gave +27, and
0-prep-v (`near` took a VerbBase primary because verbs load first) gave +3.
(An older 2390/855 figure was stale: re-measuring on a pristine tree showed
2396/849 before that session's changes.)

## Changes that did NOT move it

- **The 16th pattern wave** added 20,411 patterns (31,119 → 51,530) and the
  corpus did not change by a single sentence.
- **Bulk vocabulary** went 10k → 100k words and all-known moved only +21
  sentences. The residual vocabulary gap is mostly German quotation vocabulary
  and `v.`/`vs` legal citations, not English words.
