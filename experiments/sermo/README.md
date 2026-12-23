# Sermo

Sermo (Latin: conversation) is Lexi's language model. It replaced Lingua on
2026-12-20, after it matched or beat Lingua on Lingua's own held-out
evaluations (results below).

It does two jobs:

- **Choosing a plan.** The engine writes the chosen plan (`answer/speech.rs`
  `Plan`, `lexicon_grammaticae::speak`).
- **Writing its own reply** where no plan fits. That text is spoken only if
  every guard passes and the engine validates every sentence.

Sermo also serves the small choices Lingua used to make (`answer/speaker.rs`):
- "like" or "enjoy";
- how two facts join;
- the order Lexi's handlers try a turn in;
- the order passage evidence is listed in.

The last two come from two small heads (`heads.bin`).

## Model

A decoder-only transformer:
- 8 layers, width 384, 6 heads, feed-forward 1536;
- context of 128 tokens;
- pre-LayerNorm, learned positions, tied output;
- 20.5M parameters, stored as f16 in `sermo.bin` (41 MB).

The tokenizer:
- keeps case;
- matches the longest piece in a 16,384-token vocabulary (`vocab.txt`);
- marks a word start with `▁`;
- turn markers are `<user>`, `<lexi>` and `<end>`.

Inference is plain Rust in `crates/lexi/src/sermo/`, with no ML dependency.
`cargo tree -p lexi` still shows none. Training uses Burn in `lexi_test`, the
only crate where Burn is a plain dependency. Every export checks that the Rust
runtime gives the same loss as Burn, with a gap under 0.05. The final gap was
0.0013.

## Data

The data is described in [DATA.md](DATA.md): sources, licences, pinned
revisions and SHA-256 sums.

- **Open dialogue: about 164M tokens** (2.0M windows of 128; the first
  checkpoint had 84.4M).
  - SODA (CC BY 4.0)
  - Topical-Chat (CDLA-Sharing 1.0)
  - OASST1 (Apache 2.0)
- **Synthetic plan conversations** (`synthetic.py`): 13,010 dialogues, repeated
  12 times. Each reply is exactly a plan's wording.
  - The names Ada, Bo, Kwame, Imogen and Tobias are never used.
  - The activities birdwatching, stargazing and beekeeping are never used.
  - No prompt matches a wording Lingua's evaluations hold out
    (`lingua_heldout.txt`).
  - `check()` aborts on any overlap with `heldout.tsv`.

Training ran 76,000 steps at batch 32: AdamW, cosine schedule, about 7 hours
on an RX 7600. Validation loss was 1.4132, perplexity 4.1. (The first
checkpoint, 2026-12-20, ran 40,000 steps on the smaller data, reaching
perplexity 4.4.)

```sh
make sermo-data    # fetch (pinned, checked), prepare, synthesise, tokenise
make sermo-train   # train on the GPU, then fit the heads
make sermo-eval    # evaluate_sermo: the numbers below
```

## How Lexi uses it

The rules answer first. Sermo speaks only where they were silent, or gave a
STOCK reply (`social::is_stock`), or opened a goal dialogue
(`answer/sermo_reply.rs::propose`).

**1. Plans.** Each plan template is filled with words from the turn, read the
way the engine tags them:
- a proper noun, or a capitalised word that does not open a sentence, is a
  person;
- a noun or an -ing word is a thing;
- a time word never is.

`plan_fits` keeps only plans that are honest about the turn. Their slots must
be the user's words, and their polarity must match. Each kind of plan needs
its cue: an introduction, a liking, a past outing, a wish, a lesson, weariness,
good news, and so on.

Sermo then chooses by mean log-probability, within tiers:
- plans that carry more of the turn (two slots, then one, then none) go first;
- each tier has its own floor: `PLAN_FLOOR` (−2.5), lowered by `SLOT_CREDIT`
  (1.25) per slot.

Mean log-probability alone prefers the generic reply. "What did you see?"
outscores "Did you and Ada enjoy rowing?". A rare name such as Imogen drags
the mean down without making the reply any less right, and `plan_fits` has
already checked it.

**2. Free text.** Where no plan fits, beam search (width 4) proposes replies.
One is spoken only above `FLOOR` (−1.6). It must also pass `free_text_fits`:
- 30 words or fewer, at most two sentences, at most one question;
- every sentence validates in the engine;
- it engages with something the user said;
- no name, number or unfamiliar word the user didn't use;
- no feeling the user didn't name;
- it doesn't make up a life for Lexi ("I went…");
- no claims: each sentence asks or reacts;
- no claim to see or hear the user ("you look tired");
- no "why did you…" challenge;
- sympathy only for trouble, and no cheer for bad news.

Free text never answers a question. It never replaces a farewell, a goal's
opening question, or the "Noted: …" echo of what Lexi just learned.

**Attribution.** "why?" names Sermo, the stock reply it replaced, and whether
it chose a plan or wrote the words.

## Results

Lingua's figures come from the last head-to-head run, before Lingua was
removed. The two Sermo columns were measured on 2026-12-22 with the same
code, so only the weights differ. Plan cases pass only on the exact expected
reply. Lingua's like/enjoy choice counts against Sermo even where both verbs
are fine ("I like rowing." → "What do you like about rowing?").

| Set | Sermo (76k, current) | Sermo (40k, first) | Lingua |
|---|---|---|---|
| Lingua dialogue, held out | 14/16 | 14/16 | 13/16 |
| Lingua practice, held out | 15/16 | 15/16 | 15/16 |
| Lingua expand, held out | 5/6 | 5/6 | 3/6 |
| Fresh, held out (`heldout.tsv`, written before training) | 16/19 | 15/19 | 1/19 |
| Lingua dialogue, Lingua's own TRAINING set | 42/48 | 45/48 | 48/48 |
| Turns where full Lexi spoke the model's reply | 54/117 | 54/117 | 40/117 |

The current checkpoint holds every held-out set and gains one fresh case
("Earlier today I gave stargazing a go." now gets "How did stargazing go?").
On Lingua's training set it loses three introductions: "I'm Ada. I like
rowing." now gets "Nice to meet you, Ada. How often do you practice rowing?",
another plan that greets Ada by name, rather than the expected "What do you
like about rowing, Ada?". It also declines "Ada likes rowing. Who likes it?".

Not every miss is a decline. Some are a different reply:
- the like/enjoy choice above;
- the practice plan for an introduction;
- "So, what brings you here today?" for "All good here, thanks for asking.";
- "What?" for "Today I noticed volcanoes." The free-text guard's go-on rule
  admits a one-word question, and tightening it is a separate decision.

**Free-text turns.** There are 12 open-ended turns, judged by hand. Lingua
declined every one. Sermo answers 6 and declines 6:
- "Folks call me Tobias. Beekeeping is my favourite thing." → "Nice to meet
  you, Tobias. How often do you practice beekeeping?" (a plan)
- "My cat keeps waking me up at night." → "What happened?"
- "I just started a new job." → "Oh, that's great! What do you do?"
- "My brother is visiting this weekend." → "That sounds like a lot of fun.
  What are you going to do there?" ("there" has nothing to refer to)
- "I'm learning to play the piano." → "That's great! How long have you been
  playing?"
- "I baked bread for the first time." → "That's great! How did it turn out?"

The slowest turn took under 1.5 seconds on CPU.

**Heads**, trained by `lexi_test/examples/sermo_heads.rs` on Lingua's own
splits:
- routing: 59/59 on training, 8/8 held out, and 8/8 on the extra held set;
- evidence: 40/40 on training, 10/10 held out.

## Limits

- Plans are chosen within what the templates can say. A turn no template
  fits gets free text or nothing.
- The free-text guards are conservative, so Sermo often stays quiet where
  a person would say something.
- Free text is short and generic. Most of its training is open dialogue,
  which favours "That's great!".
