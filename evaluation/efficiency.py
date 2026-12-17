"""Measure a local Lexi plain-mode conversation in fresh processes (Linux)."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import select
import statistics
import subprocess
import tempfile
import time

ROOT = Path(__file__).resolve().parents[1]
TURNS = [
    ("greeting", "Hello!"),
    ("interest", "I like skating."),
    ("first_fact", "What is the capital of Nepal?"),
    ("follow_up", "Which continent is it in?"),
    ("repeat_fact", "What is the capital of Nepal?"),
    ("materials", "Which object can conduct electricity? (A) a towel (B) a wire"),
    ("explanation", "Why?"),
    ("arithmetic", "What is 7 * 6?"),
]
PROMPT = b"you  > "


def read_output(stream, timeout=60, *, until_exit=False):
    end = time.monotonic() + timeout
    data = bytearray()
    while until_exit or not data.endswith(PROMPT):
        if not select.select([stream], [], [], max(0, end - time.monotonic()))[0]:
            raise TimeoutError("Lexi did not finish responding")
        block = os.read(stream.fileno(), 8192)
        if not block:
            if until_exit:
                return data
            raise RuntimeError("Lexi exited before the prompt")
        data.extend(block)
    return data[:-len(PROMPT)]


def joules(before, after, limit):
    # Assumes at most one wrap during this short conversation.
    return (after - before if after >= before else limit - before + after) / 1e6


def measure(binary, counter):
    with tempfile.TemporaryDirectory() as tmp:
        profile = Path(tmp) / "test.postcard"
        timings = {}
        replies = hashlib.sha256()
        if counter:
            limit = int(counter.with_name("max_energy_range_uj").read_text())
            before = int(counter.read_text())
        start = time.perf_counter()
        with subprocess.Popen([binary, "--plain", profile], cwd=ROOT, stdin=subprocess.PIPE,
                              stdout=subprocess.PIPE, env={**os.environ, "NO_COLOR": "1"}) as p:
            try:
                read_output(p.stdout)
                startup = time.perf_counter() - start
                for key, question in TURNS:
                    turn = time.perf_counter()
                    p.stdin.write((question + "\n").encode())
                    p.stdin.flush()
                    answer = read_output(p.stdout)
                    timings[key] = (time.perf_counter() - turn) * 1000
                    if b"lexi > " not in answer:
                        raise RuntimeError(f"Missing reply for {key}")
                    replies.update(answer)
                p.stdin.close()
                read_output(p.stdout, until_exit=True)
                _, status, usage = os.wait4(p.pid, 0)
                p.returncode = os.waitstatus_to_exitcode(status)
                if p.returncode:
                    raise RuntimeError(f"Lexi exited with {p.returncode}")
            finally:
                if p.returncode is None:
                    p.kill()
        wall = time.perf_counter() - start
        energy = joules(before, int(counter.read_text()), limit) if counter else None
        cpu = usage.ru_utime + usage.ru_stime
        return dict(startup_ms=startup * 1000, wall_ms=wall * 1000, cpu_ms=cpu * 1000,
                    cpu_percent=100 * cpu / wall, peak_rss_mib=usage.ru_maxrss / 1024,
                    package_joules=energy, reply_sha256=replies.hexdigest(), turns_ms=timings)


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("binary", type=Path)
    parser.add_argument("--runs", type=int, default=3)
    parser.add_argument("--energy-uj", type=Path, help="Readable Linux RAPL package energy_uj file")
    args = parser.parse_args()
    if args.runs < 1:
        parser.error("runs must be positive")
    binary = args.binary.resolve()
    runs = [measure(binary, args.energy_uj) for _ in range(args.runs)]
    median = {k: statistics.median(r[k] for r in runs) for k in runs[0]
              if isinstance(runs[0][k], (float, int))}
    median["turns_ms"] = {k: statistics.median(r["turns_ms"][k] for r in runs) for k, _ in TURNS}
    model = ROOT / "experiments/lingua/dialogue4.npz"
    print(json.dumps(dict(binary_bytes=binary.stat().st_size, dialogue_archive_bytes=model.stat().st_size,
                          median=median, runs=runs), indent=2))


if __name__ == "__main__":
    main()
