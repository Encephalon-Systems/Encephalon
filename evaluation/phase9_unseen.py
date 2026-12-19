"""Single-answer text items from three additional 2022 MCAS ELA releases."""
import hashlib
import json
import re
import subprocess
import sys
from pathlib import Path

from calibrate import run

# Inclusive pdftotext -layout lines. Each pair of texts shares one prompt.
SECTIONS = {
    3: ("d69ef62b9ec5ebefb1bbb76d176dcce317cb75c6930f0b727a73567f5b675d81",
        [(116, 157), (168, 303)], [(550, 618)], 629, 15),
    7: ("8e125865f40a45c393c81c7bb9eb9c4386a737618efce5c17b5dcb07adcfd88a",
        [(115, 269), (280, 357)], [(655, 879)], 889, 17),
    8: ("77731d434e7017ad19dcb071e5428debe60a030a0b6da86f8b5f12ee81b6a9e8",
        [(115, 299), (311, 525)], [(782, 842), (853, 872)], 881, 15),
}


def clean(parts):
    return " ".join(" ".join(parts).split())


def evaluate(g, pdf, runner):
    digest, first, second, split, expected = SECTIONS[g]
    assert hashlib.sha256(pdf.read_bytes()).hexdigest() == digest
    lines = subprocess.check_output(["pdftotext", "-layout", pdf, "-"], text=True).split("\n")

    def section(lo, hi):
        return [s for line in lines[lo-1:hi] if (s := line.strip())
                and not s.isdigit() and s != "English Language Arts"]

    passages = ["Read passage: " + clean([clean(section(*r)) for r in group])
                for group in (first, second)]
    assert all(len(p.encode()) <= 16384 for p in passages), list(map(len, passages))
    assert all("read" in r.lower() for r in run(runner, passages))
    headers = [n for n, s in enumerate(lines, 1) if re.match(r"^EL\d+(?:_PA)?\s+OP\b", s)]
    rows = []
    for number, start in enumerate(headers, 1):
        header = lines[start-1]
        key = header.split()[-1]
        end = headers[number] - 1 if number < len(headers) else 735
        if ";" in header or key not in list("ABCD") or (g == 3 and number in (4, 9)):
            continue
        body = section(start+1, end)
        body[0] = body[0].split(maxsplit=1)[1]
        marks = [i for i, s in enumerate(body) if re.match("^[ABCD] ", s)][-4:]
        choices = {body[i][0]: clean(body[i:j])[2:].strip()
                   for i, j in zip(marks, marks[1:]+[len(body)])}
        assert list(choices) == list("ABCD"), (g, start, marks)
        stem = clean(body[:marks[0]])
        question = stem + "".join(f" ({k}) {v}" for k, v in choices.items())
        assert len(question.encode()) <= 4096
        item = number + int(g == 3 and start >= split)  # omitted essay header
        rows.append((item, passages[start >= split] + "\t" + question, choices, key))
    assert len(rows) == expected
    replies = run(runner, [q for _, q, _, _ in rows])
    selections = {}
    correct = abstained = 0
    for (item, _, choices, key), reply in zip(rows, replies, strict=True):
        selected = next((k for k, v in choices.items() if v == reply), None)
        selections[item] = selected
        correct += selected == key
        abstained += "couldn't verify" in reply
    return dict(total=len(rows), correct=correct, answered=sum(bool(v) for v in selections.values()),
                abstained=abstained, selections=selections)


if __name__ == "__main__":
    print(json.dumps({g: evaluate(g, Path(pdf), sys.argv[4])
                      for g, pdf in zip(SECTIONS, sys.argv[1:4], strict=True)}, indent=2))
