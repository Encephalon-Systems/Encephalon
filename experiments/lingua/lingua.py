"""Lexicon Lingua. A fixed-window neural language model for short replies."""
import argparse
import os
import re
from pathlib import Path

os.environ["OPENBLAS_NUM_THREADS"] = "2"
import numpy as np

ROOT = Path(__file__).parent
WINDOW = 12
NAMES = "Mira Rowan Alex Ben Eva Noah Zoe Lily Jack James Nora Max".split()
TOPICS = "cycling reading swimming singing painting hiking dancing skating cooking gardening running fishing".split()


def examples():
    for i, name in enumerate(NAMES):
        for j, topic in enumerate(TOPICS):
            held = (i + j) % 5 == 0
            for prompt, answer in [
                (f"I'm {name}. I like {topic}.", f"What do you like about {topic}, {name}?"),
                (f"My name is {name}. I enjoy {topic}.", f"Nice to meet you, {name}. How often do you go {topic}?"),
                (f"{name} likes {topic}. Who likes it?", f"{name} likes {topic}."),
                (f"{name} likes {topic}. What does {name} like?", f"{name} likes {topic}."),
                (f"I went {topic} with {name}.", f"Did you and {name} enjoy {topic}?"),
            ]:
                yield held, prompt, answer


def words(s):
    return re.findall(r"[\w']+|[^\w\s]", s.lower().replace("’", "'"))


def encode(vocab, s):
    return [vocab.get(w, 1) for w in words(s)]


def dataset(vocab, held, corpus=examples):
    rows = []
    for split, prompt, answer in corpus():
        if split != held:
            continue
        ids = [0] * WINDOW + encode(vocab, prompt) + [2]
        for token in encode(vocab, answer) + [3]:
            rows.append(ids[-WINDOW:] + [token])
            ids.append(token)
    data = np.array(rows)
    return data[:, :-1], data[:, -1]


def initialize(rng, size):
    weights = [rng.standard_normal((size, 64), dtype=np.float32) * .1]
    for a, b in [(WINDOW * 64, 2048), (2048, 2048), (2048, 2048), (2048, size)]:
        weights.append(rng.standard_normal((a, b), dtype=np.float32) * np.float32((2/a)**.5))
    return weights


def forward(weights, x):
    layers = [weights[0][x].reshape(len(x), -1)]
    for w in weights[1:-1]:
        layers.append(np.maximum(layers[-1] @ w, 0))
    logits = layers[-1] @ weights[-1]
    logits -= logits.max(axis=1, keepdims=True)
    probs = np.exp(logits)
    return layers, probs / probs.sum(axis=1, keepdims=True)


def gradients(weights, x, y):
    layers, delta = forward(weights, x)
    delta[np.arange(len(y)), y] -= 1
    delta /= len(y)
    grads = [None] * len(weights)
    for i in range(len(weights)-1, 0, -1):
        grads[i] = layers[i-1].T @ delta
        delta = delta @ weights[i].T
        if i > 1:
            delta *= layers[i-1] > 0
    grads[0] = np.zeros_like(weights[0])
    np.add.at(grads[0], x, delta.reshape(*x.shape, -1))
    grads[0][0] = 0
    return grads


def score(weights, data):
    x, y = data
    p = forward(weights, x)[1]
    loss = -np.log(p[np.arange(len(y)), y].clip(1e-30)).mean()
    print(f"held-out loss {loss:.4f}, token accuracy {(p.argmax(1)==y).mean():.2%}", flush=True)


def train(steps, corpus=examples, path=ROOT/"model.npz"):
    rng = np.random.default_rng(42)
    tokens = sorted({w for held, q, a in corpus() if not held for w in words(q)+words(a)})
    vocab = {w:i for i,w in enumerate(["<pad>", "<unk>", "<reply>", "<end>"] + tokens)}
    x, y = dataset(vocab, False, corpus)
    test = dataset(vocab, True, corpus)
    weights = initialize(rng, len(vocab))
    weights[0][0] = 0
    velocity = [np.zeros_like(w) for w in weights]
    print(sum(w.size for w in weights), "parameters", len(y), "train tokens", len(test[1]), "test tokens")
    score(weights, test)
    for step in range(1, steps+1):
        batch = rng.integers(len(y), size=256)
        grads = gradients(weights, x[batch], y[batch])
        lr = .045 if step <= steps*.8 else .012
        for w, v, g in zip(weights, velocity, grads):
            v *= .9
            v += g
            w -= lr * v
        if step % 50 == 0 or step == steps:
            print(step, end=" ")
            score(weights, test)
    np.savez(path, *weights, vocab=list(vocab))
    return weights, vocab


def pack(weights, vocab, path=None):
    if path is None:
        path = ROOT / "model4.npz"
    # One FP16 scale per 64 weights, with two signed values per byte.
    arrays = {"vocab": list(vocab)}
    for i, w in enumerate(weights):
        blocks = w.reshape(-1, 64)
        scale = np.maximum(abs(blocks).max(axis=1)/7, 1e-6).astype(np.float16)
        q = (np.rint(blocks/scale[:, None]).clip(-7, 7)+7).astype(np.uint8)
        arrays[f"q{i}"] = q[:, ::2] | (q[:, 1::2] << 4)
        arrays[f"s{i}"] = scale
        arrays[f"shape{i}"] = w.shape
    np.savez(path, **arrays)


def load(path):
    with np.load(path, allow_pickle=False) as archive:
        vocab = {w:i for i,w in enumerate(archive["vocab"].tolist())}
        weights = []
        for i in range(5):
            if f"arr_{i}" in archive:
                weights.append(archive[f"arr_{i}"])
                continue
            q = archive[f"q{i}"]
            codes = np.stack((q & 15, q >> 4), axis=-1).reshape(-1, 64)
            w = (codes.astype(np.float32)-7)*archive[f"s{i}"][:, None]
            weights.append(w.reshape(archive[f"shape{i}"]))
    return weights, vocab


def generate(weights, vocab, prompts, grounded=False):
    # Constrain only known names and activities. Never consult target replies.
    blocked = np.zeros((len(prompts), len(vocab)), dtype=bool)
    if grounded:
        entities = {vocab[w.lower()] for w in NAMES + TOPICS}
        for row, prompt in enumerate(prompts):
            blocked[row, list(entities.difference(encode(vocab, prompt)))] = True
    x = np.array([([0]*WINDOW + encode(vocab, q) + [2])[-WINDOW:] for q in prompts])
    outputs = [[] for _ in prompts]
    for _ in range(20):
        probs = forward(weights, x)[1]
        probs[blocked[:, :probs.shape[1]]] = 0
        tokens = probs.argmax(1)
        for seq, token in zip(outputs, tokens):
            if not seq or seq[-1] != 3:
                seq.append(int(token))
        if all(seq[-1] == 3 for seq in outputs):
            break
        x = np.column_stack((x[:, 1:], tokens))
    return outputs


def render(seq, vocab):
    tokens = list(vocab)
    names = {name.lower():name for name in NAMES}
    out = ""
    for i in seq:
        if i == 3:
            break
        token = names.get(tokens[i], tokens[i])
        if not out or out.endswith((".", "!", "?")):
            token = token.capitalize()
        if out and token not in ".,?!":
            out += " "
        out += token
    return out


def evaluate(path, grounded=False):
    weights, vocab = load(path)
    print(path.name, path.stat().st_size, "bytes")
    score(weights, dataset(vocab, True))
    pairs = [(q,a) for held,q,a in examples() if held]
    answers = generate(weights, vocab, [q for q,_ in pairs], grounded)
    exact = sum(seq == encode(vocab, a)+[3] for seq, (_,a) in zip(answers, pairs))
    print(f"Exact replies {exact}/{len(pairs)}")
    for (q,_),seq in list(zip(pairs, answers))[:5]:
        print(q, "=>", render(seq, vocab))


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("--train", type=int, metavar="STEPS")
    parser.add_argument("--ask")
    parser.add_argument("--grounded", action="store_true")
    parser.add_argument("--full", action="store_true")
    args = parser.parse_args()
    full, small = ROOT/"model.npz", ROOT/"model4.npz"
    if args.train:
        pack(*train(args.train))
    if args.ask:
        model, vocab = load(full if args.full else small)
        if 1 in encode(vocab, args.ask):
            print("Warning: this prompt contains unseen words.")
        print(render(generate(model, vocab, [args.ask], args.grounded)[0], vocab))
    else:
        if full.exists():
            evaluate(full, args.grounded)
        evaluate(small, args.grounded)
