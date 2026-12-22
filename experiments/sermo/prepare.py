"""Turn the three pinned open dialogue datasets into plain-text dialogues.

Run with a Python that has pyarrow (SODA ships as Parquet), from the
repository root, after `make sermo-data` has fetched and checked the files:

    python3 -I experiments/sermo/prepare.py crates/lexi_test/data/sermo

Writes `dialogues.txt` and `dialogues_valid.txt` beside the inputs: one
dialogue per line, `source<TAB>turn<TAB>turn...`. Nothing here is committed;
the licences and pinned revisions are in experiments/sermo/DATA.md.

Only SHORT, ordinary English turns are kept: Sermo is a small chat model and
Lexi never asks it for more than a sentence or two. A turn with a link, code,
markup or anything outside plain ASCII ends the dialogue there, so a kept
window never skips a turn.
"""
import ast
import gzip
import json
import random
import re
import sys
from pathlib import Path

import pyarrow.parquet as pq

MAX_WORDS = 40
# Every SODA training dialogue (about 1.19M); the first run sampled 600,000.
# Validation loss does not compare across the two runs (the vocabulary is
# rebuilt from the training text); the held-out evaluations do.
SODA_DIALOGUES = None
SEED = 20261219

QUOTES = str.maketrans({"\u2019": "'", "\u2018": "'", "\u201c": '"', "\u201d": '"',
                        "\u2014": " - ", "\u2013": " - ", "\u2026": "...", "\u00a0": " "})
BAD = re.compile(r"https?:|www\.|```|<[a-z/]|\[|\]|\{|\}|\\|@|#|\*|\|")


def clean(text):
    """The turn as one plain line, or None when it is not ordinary chat."""
    if not isinstance(text, str):
        return None
    text = " ".join(text.translate(QUOTES).split())
    if not text or not text.isascii() or BAD.search(text):
        return None
    if len(text.split()) > MAX_WORDS or not re.search(r"[A-Za-z]", text):
        return None
    return text


def runs(turns):
    """Maximal runs of clean consecutive turns, at least two long."""
    run = []
    for turn in turns:
        turn = clean(turn)
        if turn is None:
            if len(run) >= 2:
                yield run
            run = []
        else:
            run.append(turn)
    if len(run) >= 2:
        yield run


def soda(path, limit, rng):
    table = pq.read_table(path, columns=["dialogue"])
    rows = table.column("dialogue").to_pylist()
    order = list(range(len(rows)))
    rng.shuffle(order)
    for i in order[:limit]:
        turns = rows[i]
        if isinstance(turns, str):
            # A handful of rows are stored as the repr of a list; read them only
            # when they parse as one, never by guessing.
            try:
                turns = ast.literal_eval(turns + ("]" if not turns.endswith("]") else ""))
            except (ValueError, SyntaxError):
                continue
        if isinstance(turns, list):
            yield from runs(turns)


def topical(path):
    for conv in json.loads(Path(path).read_text()).values():
        yield from runs([t["message"] for t in conv["content"]])


def oasst(path):
    """English prompter/assistant chains from the ready trees, following the
    top-ranked reply at each step (rank 0), as the dataset card describes."""
    with gzip.open(path, "rt") as f:
        for line in f:
            node = json.loads(line)["prompt"]
            if node.get("lang") != "en":
                continue
            chain = []
            while node is not None:
                chain.append(node.get("text"))
                replies = [r for r in node.get("replies") or [] if r.get("lang") == "en"]
                replies.sort(key=lambda r: (r.get("rank") is None, r.get("rank") or 0))
                node = replies[0] if replies else None
            yield from runs(chain)


def main(directory):
    d = Path(directory)
    rng = random.Random(SEED)
    out = {"train": [], "valid": []}
    sources = [
        ("soda", soda(d / "soda_train.parquet", SODA_DIALOGUES, rng), "train"),
        ("soda", soda(d / "soda_valid.parquet", 20_000, rng), "valid"),
        ("topical", topical(d / "topical_train.json"), "train"),
        ("topical", topical(d / "topical_valid_freq.json"), "valid"),
        # The splits Sermo is not validated on are training data: the rare-topic
        # validation split and both test splits (same pinned revision).
        ("topical", topical(d / "topical_valid_rare.json"), "train"),
        ("topical", topical(d / "topical_test_freq.json"), "train"),
        ("topical", topical(d / "topical_test_rare.json"), "train"),
        ("oasst1", oasst(d / "oasst1_ready.trees.jsonl.gz"), "train"),
    ]
    counts = {}
    for name, dialogues, split in sources:
        for run in dialogues:
            out[split].append(name + "\t" + "\t".join(run))
            key = (name, split)
            turns, words = counts.get(key, (0, 0))
            counts[key] = (turns + len(run), words + sum(len(t.split()) for t in run))
    for split, lines in out.items():
        rng.shuffle(lines)
        name = "dialogues.txt" if split == "train" else "dialogues_valid.txt"
        (d / name).write_text("\n".join(lines) + "\n")
    for (name, split), (turns, words) in sorted(counts.items()):
        print(f"{name:8} {split:5} {turns:>9,} turns {words:>11,} words")


if __name__ == "__main__":
    main(sys.argv[1])
