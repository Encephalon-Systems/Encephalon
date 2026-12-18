"""Retest the released MCAS questions and inspect evidence on a separate turn."""
import json
from pathlib import Path
import subprocess
import sys

import adjacent_grades
import grade5


def evaluate(grade, pdf, runner):
    rows = list(grade5.extract(pdf) if grade == 5 else adjacent_grades.extract(grade, pdf))
    # No key, grade or item number is sent to the executable.
    stream = "".join(f"{s}\t{q}\n{s}\t{q}\tWhy?\n" for _, s, q, _, _ in rows)
    result = subprocess.run([runner], text=True, input=stream, capture_output=True,
                            timeout=180, check=True)
    replies = [s[3:] for s in result.stdout.splitlines() if s.startswith("QA\t")]
    items = []
    for (number, _, _, options, key), answer, why in zip(
            rows, replies[::2], replies[1::2], strict=True):
        selected = next((k for k, text in options.items() if text == answer), None)
        items.append(dict(item=number, selected=selected, correct=selected == key,
                          related="Related sentence " in why and "is inconclusive" in why))
    return dict(correct=sum(row["correct"] for row in items),
                unselected=sum(row["selected"] is None for row in items),
                related=sum(row["related"] for row in items), items=items)


if __name__ == "__main__":
    print(json.dumps({g: evaluate(g, Path(pdf), sys.argv[4])
                      for g, pdf in zip((4, 5, 6), sys.argv[1:4], strict=True)}, indent=2))
