# Phase 9 reading retest

The first four steps added sentence references to multiple-choice explanations. Lexi still abstained on every previously tested MCAS question. The 23 questions with candidate sentences measure retrieval coverage only. We have no gold sentence annotations for checking whether the excerpts are useful.

| Grade | Correct | Unselected | At least one inconclusive excerpt |
|---|---:|---:|---:|
| 4 | 0/16 | 16 | 5 |
| 5 | 0/15 | 15 | 9 |
| 6 | 0/14 | 14 | 9 |

The [script](phase9.py) reuses the [Phase 8 sources and exclusions](phase8.md). Each question runs twice in fresh sessions, once for the answer and once with a “Why?” follow-up. The scorer checks for a complete option match and separately counts explanations containing a related-sentence marker. The executable receives no keys. This is a development retest. A fresh assessment is still needed. [Item results](phase9_retest.json) contain no passage text.

## Try a conversation

```text
Read passage: Lena opened the gate. She did not carry the basket.
Which statement is true? (A) Lena carried the basket. (B) Lena opened the gate. (C) Lena saw the basket.
Why?
```

Lexi selects B. The second sentence contradicts A, with “She” linked to Lena in the first sentence. The passage leaves C unknown. Removing B leaves no proven answer.

The implementation uses narrow clause patterns, direct lexical relations and local references. Repeated words can refer to different objects. Thesaurus entries can span multiple senses. The reader cannot reliably infer an author's purpose or a character's motivation. A summary or related quotation alone cannot resolve those questions.

## Reproduce

Use the original PDFs linked in the Phase 8 report and Poppler's pdftotext.

```sh
cargo test --release --locked -p lexi --test hermeneia --test options
cargo build --release --locked -p lexi --example external_qa
python3 -B evaluation/phase9.py gr4-ela.pdf gr5-ela.pdf gr6-ela.pdf target/release/examples/external_qa > /tmp/phase9.json
cmp /tmp/phase9.json evaluation/phase9_retest.json
```

## Steps 5–8 retest

Running the same script after adding goal, theme and vocabulary interpretation
and training the evidence ranker reproduced the item report byte for byte.
The report counts retrieved excerpts and selections. It does not measure
whether the new excerpt ordering is better. The ranker preferred the intended
sentence on 10/10 reserved synthetic comparisons, with the same construction
patterns as training. This result cannot establish general reading ability.
