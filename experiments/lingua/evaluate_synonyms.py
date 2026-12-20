"""Measure whether Lingua treats thesaurus synonyms alike on held-out prose.

For every reserved Fifth Reader window whose context has a word with a
synonym (see continue_training.synonym_table), one such word is swapped,
deterministically, for its first synonym. Reported per checkpoint:

  agreement  the top prediction is the same with and without the swap
  swapped    correct next words on the swapped windows
  gap        mean loss on swapped windows minus mean loss on the originals

Usage: python3 evaluate_synonyms.py BOOK SYNONYMS.tsv CHECKPOINT...
"""
import sys
from pathlib import Path

import numpy as np

import continue_training as ct
import expand
import lingua as lm


def windows(test, vocab, table):
    rows = expand.sequences(test, vocab)
    original, swapped = [], []
    for row in rows:
        spots = [i for i, t in enumerate(row[:-1]) if t in table]
        if spots:
            i = spots[-1]
            changed = row.copy()
            changed[i] = table[row[i]][0]
            original.append(row)
            swapped.append(changed)
    return np.array(original), np.array(swapped)


def score(weights, rows):
    top, hits, loss = [], 0, 0.0
    for i in range(0, len(rows), 256):
        batch = rows[i:i + 256]
        probs = lm.forward(weights, batch[:, :-1])[1]
        best = probs.argmax(axis=1)
        top.append(best)
        hits += int((best == batch[:, -1]).sum())
        loss -= float(np.log(probs[np.arange(len(batch)), batch[:, -1]].clip(1e-30)).sum())
    return np.concatenate(top), hits, loss / len(rows)


if __name__ == "__main__":
    _, test = expand.reader(Path(sys.argv[1]))
    for path in sys.argv[3:]:
        weights, vocab = lm.load(path)
        table = ct.synonym_table(sys.argv[2], vocab)
        original, swapped = windows(test, vocab, table)
        top_o, hits_o, loss_o = score(weights, original)
        top_s, hits_s, loss_s = score(weights, swapped)
        print(Path(path).name, len(original), "windows:",
              "agreement", int((top_o == top_s).sum()),
              "original", hits_o, "swapped", hits_s,
              "gap %.4f" % (loss_s - loss_o))
