"""Check the hybrid chat path separately from unrestricted continuation."""
from collections import Counter
import sys

from practice import questions
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "evaluation"))
from calibrate import run


def check(binary):
    cases = [(prompt, answer) for kind, prompt, answer in questions(True) if kind == "passage"]
    turns = ["Read passage: " + prompt.replace(" Who ", "\tWho ") for prompt, _ in cases]
    replies = run(binary, turns)
    misses = Counter()
    hits = Counter()
    for (_, answer), reply in zip(cases, replies, strict=True):
        missing = answer == "unknown"
        expected = "I couldn't verify who did that." if missing else answer
        if reply.lower() == expected.lower():
            hits["missing" if missing else "answerable"] += 1
        else:
            misses[reply] += 1
    print(dict(hits), "misses", sum(misses.values()), misses.most_common(3))
    if misses or len(cases) != 320:
        sys.exit(1)


if __name__ == "__main__":
    check(sys.argv[1])
