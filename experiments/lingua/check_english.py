"""Paired CLI test. Review final replies against the prewritten meaning column."""
import csv
from pathlib import Path
import subprocess
import sys
import tempfile


def run(binary, turns):
    with tempfile.TemporaryDirectory() as tmp:
        proc = subprocess.run([str(binary.resolve()), str(Path(tmp)/"test.postcard")],
                              input="\n".join(turns)+"\n", capture_output=True,
                              text=True, check=True, timeout=300)
    answers = [line.partition("lexi > ")[2] for line in proc.stdout.splitlines()
               if "lexi > " in line]
    if len(answers) != len(turns) or any("Lingua unavailable" in a for a in answers):
        raise RuntimeError("Check CLI output, lingua feature and model archive")
    return answers


def compare(binary):
    cases = [line.split("\t") for line in Path(__file__).with_name("english_cases.tsv")
             .read_text().splitlines() if line and not line.startswith("#")]
    rows = [[group, goal, " / ".join(turns)] for group, goal, *turns in cases]
    for prefix in ("", ":raw-lingua "):
        script = []
        ends = []
        for _, _, *turns in cases:
            script.append("Clear this conversation.")
            script.extend(prefix+t for t in turns)
            ends.append(len(script)-1)
        answers = run(binary, script)
        for row, index in zip(rows, ends):
            row.append(answers[index])
    out = csv.writer(sys.stdout, delimiter="\t", lineterminator="\n")
    out.writerow(["group", "goal", "turns", "hybrid", "raw_lingua"])
    out.writerows(rows)


if __name__ == "__main__":
    compare(Path(sys.argv[1]))
