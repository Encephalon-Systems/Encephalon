"""Evaluate single-answer text items from the 2022 MA Grade 5 ELA release.

Supply the original PDF and external_qa executable. Save only item IDs,
selected labels and scores. The runner receives no key or item metadata.
"""
import hashlib
import json
import re
import subprocess
import sys
from pathlib import Path

URL = "https://www.doe.mass.edu/mcas/2022/release/gr5-ela.pdf"
SHA256 = "bd8e59c3c999ca4801c872a3f0315fcbbc5e80af44dcf2930d8a32bd89a75e5c"


def clean(lines):
    return " ".join(" ".join(lines).split())


def extract(pdf):
    if hashlib.sha256(pdf.read_bytes()).hexdigest() != SHA256:
        raise ValueError("Expected the spring 2022 release from " + URL)
    text = subprocess.check_output(["pdftotext", "-layout", str(pdf), "-"], text=True)
    lines = text.split("\n")

    def section(start, stop):
        return [s.strip() for s in lines[start-1:stop]
                if s.strip() and s.strip() != "English Language Arts"
                and not s.strip().isdigit()]

    passages = [clean(section(112, 318)), clean(section(581, 679))]
    headers = [(n, s.split()[-1]) for n, s in enumerate(lines, 1)
               if re.match(r"^EL\d+(?:_PA)?\s+OP\s+", s)]
    if len(headers) != 19:
        raise ValueError("Unexpected item layout")
    for number in [*range(1, 10), 13, 14, 16, 17, 18, 19]:
        start, key = headers[number-1]
        stop = headers[number][0]-1 if number < 19 else 804
        body = section(start+1, stop)
        body[0] = body[0].split(maxsplit=1)[1]
        marks = [i for i, line in enumerate(body) if re.match(r"^[ABCD] ", line)]
        if [body[i][0] for i in marks] != list("ABCD"):
            raise ValueError(f"Unexpected choices for item {number}")
        question = clean(body[:marks[0]])
        choices = {body[i][0]: clean(body[i:j])[2:]
                   for i, j in zip(marks, marks[1:] + [len(body)])}
        prompt = question + " " + " ".join(f"({k}) {v}" for k, v in choices.items())
        yield number, passages[int(number >= 13)], prompt, choices, key


def run(pdf, runner):
    rows = list(extract(pdf))
    stream = "".join(f"{story}\t{prompt}\n" for _, story, prompt, _, _ in rows)
    result = subprocess.run([runner], text=True, input=stream, capture_output=True,
                            check=True, timeout=120)
    replies = [s[3:] for s in result.stdout.splitlines() if s.startswith("QA\t")]
    items = []
    for (number, _, _, choices, key), reply in zip(rows, replies, strict=True):
        pick = next((k for k, v in choices.items() if reply == v), None)
        items.append(dict(item=number, selected=pick, correct=pick == key))
    return dict(source=URL, sha256=SHA256, correct=sum(i["correct"] for i in items),
                unanswered=sum(i["selected"] is None for i in items), items=items)


if __name__ == "__main__":
    print(json.dumps(run(Path(sys.argv[1]), sys.argv[2]), indent=2))
