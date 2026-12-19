"""Fit practice reliability from generated cases, never from exam answers."""
import json
import re
import subprocess
import sys
from collections import Counter
from pathlib import Path

TABLE = Path("crates/lexicon_logos/src/calibration.tsv")


def run(runner, turns):
    output = subprocess.check_output([runner], input="\n".join(turns) + "\n", text=True)
    replies = [line[3:] for line in output.splitlines() if line.startswith("QA\t")]
    assert len(replies) == len(turns)
    return replies


def cases(names, objects):
    for i, (a, obj) in enumerate(zip(names.split(), objects.split(), strict=True)):
        story = f"{a} carried the {obj}. The {obj} contained the tools."
        true = "Which statement is true?"
        yes = f"{a} carried the {obj}."
        no = f"{a} opened the {obj}."
        for j, (s, q, first, second, valid) in enumerate([
            (story, true, yes, no, True),
            (story, "Who carried the " + obj + " that contained the tools?", a, "Mark", True),
            (story, "Who carried the " + obj + " that contained the coins?", a, "Mark", False),
            (story, true, yes, f"The {obj} contained the tools.", False),
            (story + f" {a} did not carry the {obj}.", true, yes, no, False),
            (f"{a} did not carry the {obj}. Mark left.", "Which statement is false?", yes, no, True),
            (f"{a} wanted to protect the {obj}. She built a fence.",
             f"Why did {a} build a fence?", f"To protect the {obj}.", f"To sell the {obj}.", True),
            (f"{a} wanted to protect the {obj}. Mark built a fence.",
             "Why did Mark build a fence?", f"To protect the {obj}.", f"To sell the {obj}.", False),
        ]):
            x, y = (first, second) if (i+j) % 2 else (second, first)
            yield f"Read passage: {s}\t{q} (A) {x} (B) {y}", (x, y), first if valid else None


def evaluate(runner, samples):
    rows = list(samples)
    answers = run(runner, [t + suffix for t, _, _ in rows for suffix in ("", "\tHow sure are you?")])
    counts = Counter()
    correct = Counter()
    stats = Counter(total=len(rows))
    for (_, choices, gold), answer, note in zip(rows, answers[::2], answers[1::2], strict=True):
        stats["answerable"] += gold is not None
        if answer not in choices:
            stats["abstained"] += 1
            continue
        stats["answered"] += 1
        stats["false_selections"] += gold is None
        stats["correct"] += answer == gold
        match = re.match(r"Evidence class (Direct|Linked|Contextual|Literary|Parallel|Lexical|Ranked|Causal)\.", note)
        if match:
            counts[match[1]] += 1
            correct[match[1]] += answer == gold
    return dict(stats), {k: (correct[k], n) for k, n in sorted(counts.items())}


if __name__ == "__main__":
    fit, groups = evaluate(sys.argv[1], cases("Anna Mia Tara Lena Elena Sarah Ava Emma",
                                            "box bag basket crate jar chest case bucket"))
    table = "".join(f"{k}\t{c}\t{n}\n" for k, (c, n) in groups.items())
    if sys.argv[2:] == ["--fit"]:
        TABLE.write_text(table)
    elif TABLE.read_text() != table:
        sys.exit("Practice counts changed. Review before refitting.")
    test, held = evaluate(sys.argv[1], cases("Mira Sofia Jane Lucy", "purse sack trunk barrel"))
    loss = scored = 0
    for key, (hits, total) in held.items():
        k, n = groups.get(key, (0, 0))
        if n >= 5:
            p = (k+1)/(n+2)
            loss += hits*(1-p)**2 + (total-hits)*p**2
            scored += total
    print(json.dumps(dict(practice=fit, practice_groups=groups, held_out=test,
                          held_groups=held, scored=scored, brier=loss/scored if scored else None), indent=2))
