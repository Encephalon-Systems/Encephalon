"""Compare the optional native CLI with the Python reference."""
from pathlib import Path
import subprocess
import sys
import tempfile

import dialogue


def check(binary):
    prompts = [q.replace("Person", "Ada").replace("person", "Ada").replace("hobby", "rowing")
               for _, q, _ in dialogue.corpus()]
    prompts.extend(["I'm Priya. I like sailing.", "I also like reading.", "I like reading?",
                    "I enjoy baking and reading.", "See you later."])
    prompts.extend(["Today I studied trees.", "I feel worried.", "I am happy.",
                    "I noticed music.", "I read about science.", "I studied nothing.",
                    "I don't feel happy.", "I studied xyzzy."])
    with tempfile.TemporaryDirectory() as directory:
        result = subprocess.run(
            [str(binary.resolve()), str(Path(directory) / "test.postcard")],
            input="".join(f":raw-lingua {q}\n" for q in prompts),
            text=True, capture_output=True, check=True,
        )
    replies = [line.split("lexi > ", 1)[1] for line in result.stdout.splitlines()
               if "lexi > " in line]
    model = dialogue.lm.load(dialogue.MODEL)
    errors = []
    for q, native in zip(prompts, replies, strict=True):
        reference = dialogue.reply(*model, q)
        if native != reference:
            errors.append((q, native, reference))
    if errors:
        raise SystemExit(f"Rust/Python mismatches: {errors}")
    print(f"{len(replies)} native replies matched Python.")


if __name__ == "__main__":
    check(Path(sys.argv[1]))
