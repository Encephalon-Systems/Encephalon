"""Fit a small pairwise evidence ranker. No evaluation passages or answer keys."""
import re
import numpy as np
import lingua as lm

# Each family contrasts a matching fact with a role reversal, an unrelated
# actor, a different action, a negation and an extended supporting sentence.
CASES = [
    ("Mira", "carried", "basket", "garden"),
    ("Jon", "opened", "door", "hall"),
    ("Rita", "painted", "wall", "school"),
    ("Tara", "bought", "book", "shop"),
    ("David", "repaired", "boat", "harbor"),
    ("Emma", "washed", "cup", "kitchen"),
    ("Noah", "built", "bridge", "valley"),
    ("Lina", "found", "key", "park"),
    ("Sana", "drew", "picture", "studio"),
    ("Omar", "fixed", "clock", "tower"),
]


def words(text):
    return [w for w in re.findall("[a-z]+", text.lower())
            if w not in "a an the what who did does which statement is true".split()]


def features(q, option, text, vocab, embeddings):
    question, choice, line = map(words, (q, option, text))
    def mean(tokens):
        rows = [embeddings[vocab[t]] for t in tokens if t in vocab]
        return np.mean(rows, axis=0) if rows else np.zeros(64)
    def coverage(tokens):
        return sum(t in line for t in tokens) / max(len(tokens), 1)
    target = question + choice
    positions = [line.index(t) for t in target if t in line]
    ordered = all(a <= b for a, b in zip(positions, positions[1:]))
    return np.r_[coverage(question), coverage(choice), ordered,
                 bool(line and target and line[0] == target[0]),
                 any(t in line for t in ("not", "never")) == any(t in target for t in ("not", "never")),
                 mean(target) * mean(line)]


def pairs(rows, vocab, embeddings):
    for actor, verb, obj, place in rows:
        q = f"{actor} {verb} what?"
        pos = f"{actor} {verb} the {obj} in the {place}."
        for neg in [f"The {obj} {verb} {actor}.", f"Someone {verb} the {obj}.",
                    f"{actor} saw the {obj}.", f"{actor} {verb} the box.",
                    f"{actor} never {verb} the {obj}."]:
            yield features(q, obj, pos, vocab, embeddings) - features(q, obj, neg, vocab, embeddings)


if __name__ == "__main__":
    weights, vocab = lm.load(lm.ROOT / "expanded.npz")
    x, y = [np.stack(list(pairs(rows, vocab, weights[0]))) for rows in (CASES[:-2], CASES[-2:])]
    head = np.zeros(x.shape[1])
    for _ in range(600):
        head += 0.3 * (x.T @ (1 / (1 + np.exp(x @ head))) / len(x) - 0.003 * head)
    blob = head.astype("<f4").tobytes()
    assert len(blob) + sum((lm.ROOT / f).stat().st_size for f in ["expanded.npz", "engines.bin"]) < 95_000_000
    (lm.ROOT / "evidence.bin").write_bytes(blob)
    print("training", sum(x @ head > 0), "/", len(x), "held", sum(y @ head > 0), "/", len(y))
