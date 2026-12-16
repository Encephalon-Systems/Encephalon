"""Local, deterministic QA probes. Never transmit gold labels to Lexi."""
import argparse
from concurrent.futures import ThreadPoolExecutor
import hashlib
import json
import random
import re
import subprocess
import tarfile
import zipfile
from pathlib import Path

DATA = "babi squad coqa commonsenseqa gsm8k openbookqa".split()


def cases(path):
    name = path.name
    if name == "babi":
        with tarfile.open(path) as archive:
            for member in archive:
                if not re.search(r"/en/qa(1|2|3|6|11|20)_.*_test.txt$", member.name):
                    continue
                story = []
                for raw in archive.extractfile(member):
                    n, line = raw.decode().strip().split(" ", 1)
                    if n == "1":
                        story = []
                    if "\t" in line:
                        q, answer, _ = line.split("\t")
                        yield [" ".join(story), q], [answer]
                    else:
                        story.append(line)
    elif name == "squad":
        for article in json.loads(path.read_bytes())["data"]:
            for p in article["paragraphs"]:
                for q in p["qas"]:
                    yield [p["context"], q["question"]], [a["text"] for a in q["answers"]]
    elif name == "coqa":
        data = json.loads(path.read_bytes())
        for story in data["data"]:
            turns = [story["story"]]
            refs = [story["answers"], *story.get("additional_answers", {}).values()]
            for i, q in enumerate(story["questions"]):
                turns.append(q["input_text"])
                yield turns.copy(), [a[i]["input_text"] for a in refs if i < len(a)]
    elif name == "gsm8k":
        for line in path.read_bytes().splitlines():
            row = json.loads(line)
            yield [row["question"]], [row["answer"].split("#### ")[-1]]
    else:
        if name == "openbookqa":
            with zipfile.ZipFile(path) as z:
                raw = z.read(next(n for n in z.namelist() if n.endswith("/Main/test.jsonl")))
        else:
            raw = path.read_bytes()
        for line in raw.splitlines():
            row = json.loads(line)
            q = row["question"]
            opts = {c["label"]: c["text"] for c in q["choices"]}
            choices = " ".join(f"({k}) {v}" for k, v in opts.items())
            yield [q["stem"] + " " + choices], [opts[row["answerKey"]]]


def clean(text):
    return " ".join(text.split())


def norm(text):
    return clean(re.sub(r"[^\w.-]+", " ", text.casefold()).strip(" ."))


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("directory", type=Path)
    parser.add_argument("runner")
    parser.add_argument("output", type=Path)
    parser.add_argument("--count", type=int, default=12)
    args = parser.parse_args()
    if args.count < 1:
        parser.error("count must be positive")
    report = {}
    for name in DATA:
        path = args.directory / name
        pool = list(cases(path))
        ids = random.Random(5601).sample(range(len(pool)), args.count)
        def run(i):
            stream = "\t".join(map(clean, pool[i][0])) + "\n"
            try:
                result = subprocess.run([args.runner], text=True, input=stream,
                                        capture_output=True, check=True, timeout=10)
            except subprocess.TimeoutExpired:
                return None
            reply, = [r[3:] for r in result.stdout.splitlines() if r.startswith("QA\t")]
            return norm(reply)

        hits, timeouts, mentions = [], [], []
        with ThreadPoolExecutor(max_workers=2) as workers:
            for i, reply in zip(ids, workers.map(run, ids), strict=True):
                if reply is None:
                    timeouts.append(i)
                    continue
                refs = [norm(a) for a in pool[i][1] if norm(a)]
                if reply in refs:
                    hits.append(i)
                if any(f" {a} " in f" {reply} " for a in refs):
                    mentions.append(i)
        print(name, len(hits), "/", len(ids), "timeouts", len(timeouts), flush=True)
        report[name] = dict(sha256=hashlib.sha256(path.read_bytes()).hexdigest(),
                            indices=ids, exact=hits, mentions=mentions, timeouts=timeouts)
    with args.output.open("x") as out:
        json.dump(report, out, indent=2)
        out.write("\n")


if __name__ == "__main__":
    main()
