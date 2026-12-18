"""Fit a reader-request head on Lingua's frozen window embeddings."""
from pathlib import Path
import sys

import dialogue
import expand
import lingua as lm
import numpy as np


def samples(held):
    # Label requests for assistance, including requests the reader may decline.
    for split, prompt, _ in expand.corpus(["history", "trees", "music"]):
        if split == held:
            yield prompt.replace("person", "Ada").replace("Person", "Ada").replace("hobby", "rowing"), 0
    for activity in (["kayaking", "tennis", "zorbing"] if held else
                     ["jogging", "soccer", "basketball", "snowboarding", "diving", "chess",
                      "boxing", "skateboarding", "baseball", "volleyball", "golf", "bowling"]):
        for template in ("I like {}.", "I tried {} today.", "I went {} with Ana.",
                         "I enjoy {}.", "I dislike {}."):
            yield template.format(activity), 1
    for prompt in (["I'm exhausted.", "I attempted surfing today.", "I hate skiing."] if held else
                   ["I feel exhausted.", "I attempted skiing today.", "I hate baking.",
                    "I adore sailing.", "I honestly like skiing.", "I like rowing on weekends.",
                    "I feel weary.", "I went swimming yesterday.", "I'm delighted."]):
        yield prompt, 1


def features(prompt, vocab, embeddings):
    ids = []
    activities = dialogue.ACTIVITIES
    unfamiliar = 0
    for word in prompt.replace("’", "'").replace(".", " ").replace("!", " ").replace("?", " ").replace(",", " ").split():
        token = word.lower()
        if token in activities:
            token = "hobby"
        elif token not in vocab and word.istitle():
            token = "person"
        idx = vocab.get(token, 1)
        unfamiliar += idx == 1 or idx >= 83
        ids.append(idx)
    context = ([0] * lm.WINDOW + ids)[-lm.WINDOW:]
    return np.r_[embeddings[context].ravel(), float(unfamiliar), 1.0]


def fit(weights, vocab):
    def dataset(held):
        prompts, labels = zip(*samples(held))
        return np.stack([features(p, vocab, weights[0]) for p in prompts]), np.array(labels)
    x, y = dataset(False)
    head = np.zeros(x.shape[1])
    for _ in range(2000):
        prediction = 1 / (1 + np.exp(-(x @ head)))
        head -= 0.4 * (x.T @ (prediction - y) / len(y) + 0.001 * head)
    head = head.astype('f')
    for split in (False, True):
        x, y = dataset(split)
        request = x @ head > 0
        print("Held" if split else "Train", "reader requests", sum(request & (y == 1)), "/", sum(y),
              "direct", sum(~request & (y == 0)), "/", sum(y == 0))
    return head


if __name__ == "__main__":
    weights, vocab = lm.load(Path(sys.argv[1]))
    head = fit(weights, vocab)
    target = Path(sys.argv[2])
    if target.suffix != ".npz":
        raise ValueError("Expected an .npz destination")
    np.savez(target, *weights, vocab=list(vocab), reader=head)
    assert target.stat().st_size < 95_000_000
