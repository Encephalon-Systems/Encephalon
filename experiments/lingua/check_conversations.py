"""Compare two builds. Each restart case gets a private saved profile."""
import csv
from pathlib import Path
import subprocess
import sys
import tempfile


def session(binary, profile, turns):
    output = subprocess.run([binary, profile], input="\n".join([*turns, "quit", ""]),
                            capture_output=True, text=True, check=True, timeout=300)
    answers = [line.partition("lexi > ")[2] for line in output.stdout.splitlines()
               if "lexi > " in line]
    if len(answers) != len(turns) + 1:
        raise RuntimeError(output.stdout)
    return answers[:-1]


def probe(binary, cases):
    with tempfile.TemporaryDirectory() as directory:
        profile = Path(directory) / "chat.postcard"
        turns = [":raw-lingua I enjoy sailing."]
        ends = {}
        results = {}
        for i, (_, _, *dialogue) in enumerate(cases):
            if "@restart" in dialogue:
                split = dialogue.index("@restart")
                saved = Path(directory) / f"{i}.postcard"
                before = session(binary, saved, dialogue[:split])
                after = session(binary, saved, dialogue[split+1:])
                results[i] = before + ["@restart"] + after
            else:
                turns.append("Clear this conversation.")
                start = len(turns)
                turns.extend(dialogue)
                ends[i] = slice(start, len(turns))
        answers = session(binary, profile, turns)
        for i, span in ends.items():
            results[i] = answers[span]
        return answers[0], results


if __name__ == "__main__":
    with Path(__file__).with_name("conversation_cases.tsv").open() as source:
        cases = list(csv.reader(source, delimiter="\t"))
    hybrid, symbolic = [probe(Path(arg).resolve(), cases) for arg in sys.argv[1:]]
    if hybrid[0] == "Lingua unavailable." or symbolic[0] != "Lingua unavailable.":
        raise RuntimeError("Expected hybrid and symbolic binaries, in that order")
    writer = csv.writer(sys.stdout, delimiter="\t", lineterminator="\n")
    writer.writerow(["group", "goal", "turns", "hybrid", "symbolic"])
    for i, (group, goal, *turns) in enumerate(cases):
        writer.writerow([group, goal, *(" / ".join(col) for col in
                                      (turns, hybrid[1][i], symbolic[1][i]))])
