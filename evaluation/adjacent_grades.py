"""Score fresh, text-only 2022 MCAS ELA items. No keys enter Lexi."""
import hashlib
import json
from pathlib import Path
import re
import subprocess
import sys

from grade5 import clean

# Original PDF digest, inclusive pdftotext -layout line ranges, item grouping.
RELEASES = {
    4: ("1959975eaf9b6739e2a4f3ec4f3c132bd762c5e8ef32057f56e320eb5c825167",
        [(118, 316), (549, 657)],
        {1: [1, *range(3, 11)], 2: list(range(14, 21))}),
    6: ("4215247ab46640b1cdc38811c3b65623efa124706850a07517cebbbdfb92af46",
        [(115, 268), (278, 385), (686, 809)],
        {1: [1, 2, 3, 4], 2: [6, 7, 8, 9, 10], 3: [13, 14, 15, 16, 18]}),
}


def extract(grade, pdf):
    digest, spans, groups = RELEASES[grade]
    if hashlib.sha256(pdf.read_bytes()).hexdigest() != digest:
        raise ValueError("Wrong PDF edition")
    lines = subprocess.check_output(["pdftotext", "-layout", str(pdf), "-"], text=True).split("\n")

    def section(start, stop):
        return [s.strip() for s in lines[start-1:stop]
                if s.strip() and s.strip() != "English Language Arts" and not s.strip().isdigit()]

    headers = [(i, s.split()[-1]) for i, s in enumerate(lines, 1)
               if re.match(r"^EL\d+(?:_PA)?\s+OP\s+", s)]
    if len(headers) != 19:
        raise ValueError("Unexpected item layout")
    for group, numbers in groups.items():
        story = clean(section(*spans[group-1]))
        for number in numbers:
            index = number - 1 - int(grade == 4 and number > 12)
            start, key = headers[index]
            stop = headers[index + 1][0] - 1 if index + 1 < len(headers) else 779
            body = section(start+1, stop)
            body[0] = body[0].split(maxsplit=1)[1]
            marks = [i for i, line in enumerate(body) if re.match("^[ABCD] ", line)][-4:]
            if [body[i][0] for i in marks] != list("ABCD") or key not in list("ABCD"):
                raise ValueError(f"Unexpected choices in grade {grade} item {number}")
            choices = {body[i][0]: clean(body[i:j])[2:].strip()
                       for i, j in zip(marks, marks[1:] + [len(body)])}
            prompt = clean(body[:marks[0]]) + " " + " ".join(f"({k}) {v}" for k, v in choices.items())
            context = story
            if grade == 6 and number in (9, 10):
                context = clean(section(*spans[0])) + " " + story
            yield number, context, prompt, choices, key


def score(grade, pdf, runner):
    rows = list(extract(grade, pdf))
    stream = "".join(f"{story}\t{q}\n" for _, story, q, _, _ in rows)
    result = subprocess.run([runner], input=stream, text=True, capture_output=True,
                            check=True, timeout=180)
    replies = [s[3:] for s in result.stdout.splitlines() if s.startswith("QA\t")]
    items = []
    for (number, _, _, choices, key), reply in zip(rows, replies, strict=True):
        pick = next((k for k, v in choices.items() if reply == v), None)
        items.append(dict(item=number, selected=pick, correct=pick == key,
                          abstained=reply == "I couldn't verify any of those choices."))
    return dict(source=f"https://www.doe.mass.edu/mcas/2022/release/gr{grade}-ela.pdf",
                sha256=RELEASES[grade][0], correct=sum(i["correct"] for i in items),
                unselected=sum(i["selected"] is None for i in items), items=items)


if __name__ == "__main__":
    print(json.dumps({g: score(g, Path(p), sys.argv[3]) for g, p in
                      zip(RELEASES, sys.argv[1:3], strict=True)}, indent=2))
