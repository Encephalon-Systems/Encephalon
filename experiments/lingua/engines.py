"""Train a four-way engine selector over frozen Lingua embeddings and word counts."""
import argparse
import re
import struct

import lingua as lm
import numpy as np

# Label order matches Engine in lingua.rs. Reserve the final two per class.
GROUPS = [
    ["summarize the passage", "summarize this story", "give me a summary",
     "what is the main idea", "what is the passage about", "sum up the passage",
     "which sentences mention trees", "show evidence for rain", "what evidence supports the harvest",
     "show me evidence for floods", "which sentences mention the tower",
     "give me a summary of the story", "show evidence for volcanoes"],
    ["why didn't i walk", "why couldn't i play tennis", "what stopped me from running",
     "why did i not visit the shop", "why didn't i do it", "why did i skip the trip",
     "why couldn't i do that", "why didn't i go cycling", "why didn't i ride my bicycle",
     "what stopped me from hiking", "why couldn't i go swimming", "why didn't i do the earlier one"],
    ["resume the question", "resume the definition", "resume my plan", "back to my plan",
     "return to the definition", "continue the question", "resume the plan",
     "what were you asking", "back to the question", "resume my definition",
     "continue my plan", "return to the question"],
    ["hello", "i feel tired", "what is a volcano", "what is two plus two", "what is my name",
     "why is the sky blue", "i like reading", "where are my keys", "what time is it",
     "i read about volcanoes", "who are you", "thanks", "i like swimming", "where is london"],
]


def features(text, vocab, embeddings, terms):
    words = re.findall("[a-z']+", text.lower().replace("’", "'"))
    vector = np.zeros(65 + len(terms), dtype='f')
    vector[64] = 1
    for word in words[:32]:
        vector[:64] += 0.2 * embeddings[vocab.get(word, 1)]
        if word in terms:
            vector[65 + terms.index(word)] += 1
    return vector


# Keep these splits independent of the original withheld prompts.
EXTRA = [
    ["please summarize this passage", "show evidence for the river",
     "which sentences mention gold", "what is the main idea of the story",
     "could you please summarize this story", "show evidence for bread"],
    ["why did i miss practice", "why couldn't i leave", "what stopped me from sailing",
     "why didn't i finish the walk", "why did i miss the lesson", "what stopped me from skating"],
    ["please resume my plan", "return to my question", "back to the definition",
     "continue the definition", "please continue the question", "resume my question"],
    ["what is gold", "how old are you", "i like sailing", "why is snow white",
     "how are you today", "what is a river"],
]


def train(extended=False, check=False):
    weights, vocab = lm.load(lm.ROOT / "expanded.npz")
    groups = GROUPS if not extended else [
        old[:-2] + new[:-2] + old[-2:] for old, new in zip(GROUPS, EXTRA, strict=True)]
    terms = sorted({w for group in groups for q in group[:-2] for w in q.split()})
    def dataset(held):
        pairs = [(q, i) for i, group in enumerate(groups)
                 for q in (group[-2:] if held else group[:-2])]
        return (np.stack([features(q, vocab, weights[0], terms) for q, _ in pairs]),
                np.array([i for _, i in pairs]))
    x, labels = dataset(False)
    head = np.zeros((x.shape[1], 4), dtype='f')
    for _ in range(1000):
        scores = x @ head
        probs = np.exp(scores - scores.max(axis=1, keepdims=True))
        probs /= probs.sum(axis=1, keepdims=True)
        probs[np.arange(len(labels)), labels] -= 1
        head -= 0.5 * (x.T @ probs / len(labels) + 0.001 * head)
    for held in (False, True):
        x, labels = dataset(held)
        print("held" if held else "train", int(((x @ head).argmax(1) == labels).sum()), "/", len(labels))
    if extended:
        held = [(q, i) for i, group in enumerate(EXTRA) for q in group[-2:]]
        hits = sum(int((features(q, vocab, weights[0], terms) @ head).argmax()) == i
                   for q, i in held)
        print("additional held", hits, "/", len(held))
    if check:
        return
    keys = " ".join(terms).encode()
    blob = struct.pack("<I", len(keys)) + keys + head.astype("<f4").tobytes()
    assert len(blob) + (lm.ROOT / "expanded.npz").stat().st_size < 95_000_000
    (lm.ROOT / "engines.bin").write_bytes(blob)
    print(len(blob), "bytes")


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("--extended", action="store_true")
    parser.add_argument("--check", action="store_true", help="Evaluate without writing weights")
    train(**vars(parser.parse_args()))
