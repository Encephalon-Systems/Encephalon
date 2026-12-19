"""Score the 2022 Massachusetts Grade 10 release without sending keys to Lexi."""
from pathlib import Path
import hashlib
import json
import re
import subprocess
import sys

from calibrate import run

SHA = "e870446446d755e615dd9ee25df20f8e4c9c803e147b9dabeec9b41cfba461d2"


def assess(pdf, runner):
    assert hashlib.sha256(pdf.read_bytes()).hexdigest() == SHA
    lines = subprocess.check_output(["pdftotext", "-layout", pdf, "-"], text=True).split("\n")

    def section(a, b):
        return [" ".join(s.split()) for line in lines[a-1:b] if (s := line.strip())
                and not s.isdigit() and not s.startswith("English Language Arts")]

    def passage(*ranges):
        text = "Read passage: " + " ".join(s for r in ranges for s in section(*r))
        assert len(text.encode()) <= 16384, len(text.encode())
        return text

    sources = [
        (403, passage((114, 247), (257, 394))),
        (785, passage((662, 714), (724, 776))),
        (1365, passage((900, 1158))),
        (1424, passage((1168, 1355))),
        (1459, passage((947, 951), (1194, 1198))),
        (1922, passage((1593, 1713), (1724, 1912))),
    ]
    assert all("read" in r.lower() for r in run(runner, [p for _, p in sources]))
    starts = [i for i, s in enumerate(lines, 1) if re.match(r"^EL\d+(?:_PA)?\s+OP\b", s)]
    rows = []
    for item, (a, b) in enumerate(zip(starts, starts[1:]), 1):
        match = re.fullmatch(r"EL\d+\s+OP\s+([ABCD])", lines[a-1].strip())
        if not match:
            continue
        body = section(a+1, b-1)
        body[0] = body[0].split(maxsplit=1)[1]
        marks = [i for i, s in enumerate(body) if re.match("^[ABCD] ", s)][-4:]
        options = {body[i][0]: " ".join(body[i:j])[2:].strip()
                   for i, j in zip(marks, marks[1:]+[len(body)])}
        assert list(options) == list("ABCD") and len(set(options.values())) == 4, item
        question = " ".join(body[:marks[0]]) + "".join(f" ({k}) {s}" for k, s in options.items())
        assert len(question.encode()) <= 4096
        passage_text = next(p for start, p in reversed(sources) if a >= start)
        rows.append((item, passage_text+"\t"+question, options, match[1]))
    assert len(rows) == 21
    replies = run(runner, [question for _, question, _, _ in rows])
    selections = {}
    correct = declined = 0
    for (item, _, options, key), reply in zip(rows, replies, strict=True):
        selected = next((k for k, s in options.items() if s == reply), None)
        selections[item] = selected
        correct += selected == key
        declined += "couldn't verify" in reply
    answered = sum(bool(s) for s in selections.values())
    return dict(total=len(rows), correct=correct, incorrect=answered-correct, declined=declined,
                other=len(rows)-answered-declined, selections=selections)


if __name__ == "__main__":
    print(json.dumps(assess(Path(sys.argv[1]), sys.argv[2]), indent=2))
