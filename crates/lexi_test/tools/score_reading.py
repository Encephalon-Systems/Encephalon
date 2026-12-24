#!/usr/bin/env python3
"""Score Intellectus's reading tests from evaluate_intellectus's TSV output.

    python3 score_reading.py eval.tsv [eval_other.tsv ...]

A reading is "<answer>. The passage says: "<evidence>"", "The passage does
not say.", or, for a yes/no question, "Yes, according to the passage." /
"No, according to the passage." Per source (squad, boolq, original):

- answerable: exact match and F1 on the answer, normalised as SQuAD's own
  script does (lower case, no punctuation, no articles, single spaces);
- evidence: the quoted sentence appears word for word in the passage, and
  it is the expected one;
- unanswerable: how often "does not say" was said when it should be (recall),
  and how often it was right when said (precision);
- yes/no: accuracy, against always saying the commoner answer.
"""
import collections
import csv
import re
import string
import sys

csv.field_size_limit(1 << 30)
NOT_SAID = "the passage does not say"
SAYS = " The passage says: "


def normalise(s):
    s = s.lower()
    s = "".join(c for c in s if c not in set(string.punctuation))
    s = re.sub(r"\b(a|an|the)\b", " ", s)
    return " ".join(s.split())


def f1(got, want):
    g, w = normalise(got).split(), normalise(want).split()
    common = collections.Counter(g) & collections.Counter(w)
    same = sum(common.values())
    if not g or not w:
        return float(g == w)
    if same == 0:
        return 0.0
    p, r = same / len(g), same / len(w)
    return 2 * p * r / (p + r)


def parts(reading):
    """(kind, answer, evidence): kind is 'none', 'yesno' or 'span'."""
    r = reading.strip()
    if normalise(r).startswith(normalise(NOT_SAID)):
        return "none", "", ""
    m = re.match(r"^(Yes|No), according to the passage\.?", r)
    if m:
        return "yesno", m.group(1).lower(), ""
    if SAYS in r:
        answer, evidence = r.split(SAYS, 1)
        return "span", answer.strip().rstrip("."), evidence.strip().strip('"')
    return "span", r.rstrip("."), ""


def score(path):
    rows = [r for r in csv.DictReader(open(path, newline=""), delimiter="\t", quoting=csv.QUOTE_NONE)
            if r["family"] == "reading"]
    by = collections.defaultdict(list)
    for r in rows:
        by[r["source"]].append(r)
    out = {}
    for source, rs in sorted(by.items()):
        t = collections.Counter()
        f1s = []
        yes_no = collections.Counter()
        for r in rs:
            wk, wa, we = parts(r["expected"])
            gk, ga, ge = parts(r["read"])
            t["n"] += 1
            t["said_none"] += gk == "none"
            if wk == "none":
                t["none"] += 1
                t["none_right"] += gk == "none"
            elif wk == "yesno":
                t["yesno"] += 1
                yes_no[wa] += 1
                t["yesno_right"] += gk == "yesno" and ga == wa
            else:
                t["span"] += 1
                t["em"] += gk == "span" and normalise(ga) == normalise(wa)
                f1s.append(f1(ga, wa) if gk == "span" else 0.0)
                if gk == "span" and ge:
                    t["quoted"] += 1
                    t["in_passage"] += ge in r["context"]
                    t["right_evidence"] += normalise(ge) == normalise(we)
        out[source] = (t, f1s, yes_no)
    return out


def pct(a, b):
    return f"{100 * a / b:5.1f}%" if b else "    —"


for path in sys.argv[1:]:
    print(f"== {path}")
    for source, (t, f1s, yes_no) in score(path).items():
        print(f"  {source}: {t['n']} questions")
        if t["span"]:
            print(f"    answerable    {t['span']:5}   exact {pct(t['em'], t['span'])}   F1 {pct(sum(f1s), t['span'])}")
            print(f"    evidence      quoted {pct(t['quoted'], t['span'])}   in the passage {pct(t['in_passage'], t['quoted'])}"
                  f"   the expected sentence {pct(t['right_evidence'], t['quoted'])}")
        if t["none"]:
            print(f"    unanswerable  {t['none']:5}   said so {pct(t['none_right'], t['none'])}"
                  f"   right when said {pct(t['none_right'], t['said_none'])}")
        if t["yesno"]:
            base = max(yes_no.values())
            print(f"    yes/no        {t['yesno']:5}   right {pct(t['yesno_right'], t['yesno'])}"
                  f"   (always '{max(yes_no, key=yes_no.get)}': {pct(base, t['yesno'])})")
