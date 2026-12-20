# Sermo's training data: sources, licences, pins

Sermo is trained on three openly licensed dialogue datasets plus synthetic
conversations generated in this repository. The user chose these three
(2026-12-19) because their licences are compatible with this GPL-3.0
repository. Non-commercial datasets (DailyDialog, EmpatheticDialogues) were
excluded because they would add restrictions GPL-3.0 forbids.

The datasets are downloaded by `make sermo-data`, never committed (see
`.gitignore`: `crates/lexi_test/data/`), and checked against the SHA-256
below so a changed mirror cannot change the model. Only the trained weights
(`sermo.bin`), the vocabulary and the small heads are committed.

| Dataset | Licence | Revision | File | SHA-256 |
| --- | --- | --- | --- | --- |
| SODA (allenai/soda) | CC BY 4.0 | `fdc848ab0183208ea7808206c91c724414d0a071` | train.parquet | `b21314575fdc4cbf9fc74f7af4854d55fba8cc9ba72f2f3791ae2df8b23032c4` |
| | | | valid.parquet | `3e813e5b14c4edca5849cb7922f9c38568ecb71f27931a7c4c29ec1160bd0d1c` |
| Topical-Chat (alexa/Topical-Chat) | CDLA-Sharing-1.0 | `7c939229cbcf6f55f6977b341a5a2f2fe982d53f` | conversations/train.json | `39a079d8464ea5f44f0fd78dbc85fd4eed96303347cbf4f9301f823e3c0f437f` |
| | | | conversations/valid_freq.json | `d14e8bde94fa5556d4aad8fd3fb666df674e4fef8b4193c8c3c06c72822a366b` |
| | | | conversations/valid_rare.json | `b0f3c59584ea4ed61e368dc94feade6ba499a207a6437573b028d1f3ff918714` |
| OpenAssistant oasst1 | Apache-2.0 | `fdf72ae0827c1cda404aff25b6603abec9e3399b` | 2023-04-12_oasst_ready.trees.jsonl.gz | `2a9a8fd343e9b28e04a895a669d3253f82d93e9c174d440199ae19d5fafbdff7` |

## Attribution

- **SODA**: Hyunwoo Kim, Jack Hessel, Liwei Jiang, Peter West, Ximing Lu,
  Youngjae Yu, Pei Zhou, Ronan Le Bras, Malihe Alikhani, Gunhee Kim, Maarten
  Sap, Yejin Choi. "SODA: Million-scale Dialogue Distillation with Social
  Commonsense Contextualization." EMNLP 2023. Licensed CC BY 4.0. Note: SODA's
  dialogues were written by a language model (InstructGPT), not by people.
- **Topical-Chat**: Karthik Gopalakrishnan, Behnam Hedayatnia, Qinlang Chen,
  Anna Gottardi, Sanjeev Kwatra, Anu Venkatesh, Raefer Gabriel, Dilek
  Hakkani-Tür. "Topical-Chat: Towards Knowledge-Grounded Open-Domain
  Conversations." Interspeech 2019. Data © Amazon.com, Inc. or its affiliates,
  licensed under the Community Data License Agreement – Sharing, Version 1.0.
  CDLA-Sharing §3.5: "This Agreement imposes no obligations or restrictions on
  Your Use or Publication of Results"; the dataset itself is not redistributed
  here.
- **OpenAssistant Conversations (oasst1)**: Andreas Köpf et al.
  "OpenAssistant Conversations – Democratizing Large Language Model
  Alignment." 2023. Licensed Apache-2.0.

## What is kept

`prepare.py` keeps only short, ordinary English turns (at most 40 words,
plain ASCII, no links, code or markup); a turn that fails ends the run of
turns kept from that dialogue. 600,000 SODA training dialogues are sampled
(seed 20261219). Counts from the pinned files:

| Source | Split | Turns | Words |
| --- | --- | ---: | ---: |
| SODA | train | 4,308,395 | 62,413,800 |
| SODA | valid | 144,096 | 2,086,272 |
| Topical-Chat | train | 179,199 | 3,293,500 |
| Topical-Chat | valid (freq) | 11,021 | 203,871 |
| oasst1 | train | 1,595 | 25,217 |

oasst1 contributes little: its assistant replies are mostly longer than 40
words.

## Synthetic data

`synthetic.py` writes 9,646 short conversations whose replies are exactly the
plan wordings Lexi's engine can write (`answer/speech.rs`). Each is repeated 12
times in training. They never contain a held-out wording: Lingua's
(experiments/lingua dialogue.py, expand.py, practice.py) or Sermo's
(`heldout.tsv`); the script refuses to write one.
