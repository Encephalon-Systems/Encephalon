"""Continue from the expanded checkpoint while replaying dialogue tasks.

With --synonyms, some prose windows have one context word replaced by a
thesaurus synonym that Lingua already knows (see synonym_table). The word to
predict is never replaced and dialogue replay is never touched, so the
vocabulary and the 21 trained replies stay as they are.
"""
import argparse
from pathlib import Path

import numpy as np

import dialogue
import expand
import lingua as lm
import route
import practice


def synonym_table(path, vocab):
    """Map token id -> ids of its synonyms, from export_lingua_synonyms TSV.

    Only pairs the thesaurus lists in BOTH directions are kept, which drops
    most one-way rare senses. The first 83 ids (dialogue alphabet and
    control tokens) are never swapped.
    """
    pairs = set()
    for line in Path(path).read_text().splitlines():
        word, synonym, _ = line.split("\t")
        pairs.add((word, synonym))
    table = {}
    for word, synonym in pairs:
        if (synonym, word) not in pairs:
            continue
        a, b = vocab.get(word), vocab.get(synonym)
        if a is None or b is None or a < 83 or b < 83:
            continue
        table.setdefault(a, []).append(b)
    return {k: np.array(sorted(v)) for k, v in table.items()}


def swap_synonyms(batch, table, rate, rng):
    """Replace one context word in about `rate` of the rows."""
    batch = batch.copy()
    for row in np.flatnonzero(rng.random(len(batch)) < rate):
        spots = [i for i, t in enumerate(batch[row, :-1]) if t in table]
        if spots:
            i = spots[rng.integers(len(spots))]
            choices = table[batch[row, i]]
            batch[row, i] = choices[rng.integers(len(choices))]
    return batch


def train(book, source, destination, steps, seed=914, extended=False,
          synonyms=None, swap_rate=.15):
    if source.resolve() == destination.resolve() or destination.exists():
        raise ValueError("Choose a fresh checkpoint path")
    if destination.suffix != ".npz" or steps < 1:
        raise ValueError("Expected an .npz destination and positive step count")
    weights, vocab = lm.load(source)
    if len(vocab) != expand.SIZE:
        raise ValueError("Expected the expanded vocabulary")
    train_tokens, _ = expand.reader(book)
    prose = expand.sequences(train_tokens, vocab)
    rng = np.random.default_rng(seed)
    topics = [w for w in list(vocab)[83:] if w.isalpha() and len(w) > 3]
    offset = len(list(dialogue.corpus()))
    replay = [
        (lm.dataset(vocab, False, dialogue.corpus), 48),
        (lm.dataset(vocab, False, lambda: list(expand.corpus([]))[offset:]), 16),
        (lm.dataset(vocab, False, lambda: list(expand.corpus(topics))[offset:]), 32),
    ]
    prose_count = 160
    if extended:
        extra = practice.datasets(vocab, False)
        for kind, count in (("cause", 16), ("passage", 24), ("dialogue", 8)):
            replay.append((extra[kind], count))
            prose_count -= count
    table = synonym_table(synonyms, vocab) if synonyms else {}
    velocity = [np.zeros_like(w) for w in weights]
    for step in range(steps):
        batch = prose[rng.integers(len(prose), size=prose_count)]
        if table:
            batch = swap_synonyms(batch, table, swap_rate, rng)
        x, y = [batch[:, :-1]], [batch[:, -1]]
        for (features, labels), count in replay:
            indices = rng.integers(len(labels), size=count)
            x.append(features[indices])
            y.append(labels[indices])
        gradients = lm.gradients(weights, np.vstack(x), np.concatenate(y))
        rate = .009 if step < .8 * steps else .003
        for w, v, grad in zip(weights, velocity, gradients):
            v *= .9
            v += grad
            w -= rate * v
        if (step + 1) % 20 == 0:
            print("Step", step + 1, flush=True)
    head = route.fit(weights, vocab)
    if not all(np.isfinite(w).all() for w in [*weights, head]):
        raise ValueError("Non-finite parameters")
    np.savez(destination, *weights, vocab=list(vocab), reader=head)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    for name in ("book", "source", "destination"):
        parser.add_argument(name, type=Path)
    parser.add_argument("--steps", type=int, default=160)
    parser.add_argument("--seed", type=int, default=914)
    parser.add_argument("--extended", action="store_true", help="Mix in short practice tasks")
    parser.add_argument("--synonyms", type=Path, help="TSV from export_lingua_synonyms")
    parser.add_argument("--swap-rate", type=float, default=.15)
    train(**vars(parser.parse_args()))
