"""Compare matched samples without treating a timeout as an incorrect reply."""
import argparse
import json
from pathlib import Path


def counts(row):
    sample = set(row["indices"])
    exact, mentions, timeouts = (set(row[k]) for k in ("exact", "mentions", "timeouts"))
    if (len(sample) != len(row["indices"]) or not exact <= mentions <= sample
            or not timeouts <= sample or mentions & timeouts):
        raise ValueError("Invalid case indices or conflicting outcomes")
    return len(sample), len(exact), len(mentions), len(timeouts)


def compare(before, after):
    if before.keys() != after.keys():
        raise ValueError("Dataset lists differ")
    for name, row in before.items():
        new = after[name]
        if row["sha256"] != new["sha256"] or row["indices"] != new["indices"]:
            raise ValueError(f"Different data or question sample for {name}")
        n, hits, mentions, timeouts = counts(row)
        _, hits2, mentions2, timeouts2 = counts(new)
        yield (f"| {name} | {n} | {hits} → {hits2} | {mentions} → {mentions2} "
               f"| {timeouts} → {timeouts2} |")


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("baseline", type=Path)
    parser.add_argument("retest", type=Path)
    args = parser.parse_args()
    rows = list(compare(json.loads(args.baseline.read_text()), json.loads(args.retest.read_text())))
    print("| Dataset | Cases | Exact | Mentions | Timeouts |")
    print("| --- | ---: | ---: | ---: | ---: |")
    print(*rows, sep="\n")
