"""Additional practice reliability by evidence class, with disjoint character splits."""
from pathlib import Path
import json
import sys

from calibrate import evaluate

TABLE = Path("crates/lexicon_logos/src/reading.tsv")


def prompts(held):
    names = "Helen Theo Oscar Elena" if held else "Ana Liza Rosa Noah Jack Ivo Nora Grace"
    for i, name in enumerate(names.split()):
        item = "lamp" if held else "box"
        feeling = "sad" if held else "happy"
        behavior = ("cried", "sobbed") if held else ("smiled", "laughed")
        role, group = ("zelkin", "tovin") if held else ("daxen", "mip")
        job, second = ("doctor", "singer") if held else ("pilot", "painter")
        verb, synonym = ("rapid", "fast") if held else ("silent", "quiet")
        action = "opened the door and rang the bell" if held else "packed boxes and washed dishes"
        for j, (story, q, yes, no, valid) in enumerate([
            (f"{name} is a {job}. All {job}s are {second}s.", f"What can we infer about {name}?",
             f"{name} is a {second}.", f"{name} is a fish.", True),
            (f"{name} is a {job}. Some {job}s are {second}s.", f"What can we infer about {name}?",
             f"{name} is a {second}.", f"{name} is a fish.", False),
            (f"{name} is a {role}. All {role}s are {group}s.", f"What can we infer about {name}?",
             f"{name} is a {group}.", f"{name} is a fish.", True),
            (f"{name} is a {role}. Some {role}s are {group}s.", f"What can we infer about {name}?",
             f"{name} is a {group}.", f"{name} is a fish.", False),
            (f"{name} {behavior[0]}. {name} {behavior[1]}.", f"How did {name} feel?", feeling, "angry", True),
            (f"{name} {behavior[0]}. Ben {behavior[1]}.", f"How did {name} feel?", feeling, "angry", False),
            (f"{name} was {verb}. Ben left.", f"What does the word {verb} mean?", synonym, "cold", True),
            (f"{name} was tall. Ben left.", f"What does the word {verb} mean?", synonym, "cold", False),
            (f"The road closed because the bridge broke. The road closed, so {name} waited.",
             f"Why did {name} wait?", "The bridge broke.", "The train arrived.", True),
            (f"The road closed because the bridge broke. Ben dropped a {item}, so {name} waited.",
             f"Why did {name} wait?", "The bridge broke.", "The train arrived.", False),
            (f"1 Ben {action}. 2 It was late. 3 {name} {action}.",
             "Why did the writer repeat words in paragraphs 1 and 3?",
             f"To show that {name} follows the same steps as Ben.", "To explain the weather.", True),
            (f"1 Ben {action}. 2 It was late. 3 {name} went home.",
             "Why did the writer repeat words in paragraphs 1 and 3?",
             f"To show that {name} follows the same steps as Ben.", "To explain the weather.", False),
        ]):
            a, b = (yes, no) if (i+j) % 2 else (no, yes)
            yield f"Read passage: {story}\t{q} (A) {a} (B) {b}", (a, b), yes if valid else None


if __name__ == "__main__":
    train, groups = evaluate(sys.argv[1], prompts(False))
    table = "".join(f"{k}\t{c}\t{n}\n" for k, (c, n) in groups.items())
    if sys.argv[2:] == ["--fit"]:
        TABLE.write_text(table)
    elif TABLE.read_text() != table:
        sys.exit("Practice counts changed. Inspect before refitting.")
    test, held = evaluate(sys.argv[1], prompts(True))
    loss = count = 0
    for key, (hits, n) in held.items():
        k, total = groups.get(key, (0, 0))
        if total >= 5:
            p = (k+1)/(total+2)
            count += n
            loss += hits*(1-p)**2 + (n-hits)*p**2
    print(json.dumps(dict(train=train, counts=groups, test=test, held=held,
                          scored=count, brier=loss/count if count else None), indent=2))
