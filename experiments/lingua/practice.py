"""Original short practice tasks. Never import release questions or their keys."""
from pathlib import Path
import sys

import numpy as np

import lingua as lm


def conversation(held):
    feelings = {
        "sad": "What happened?",
        "upset": "What happened?",
        "worried": "What are you worried about?",
        "happy": "What are you happy about?",
        "excited": "What are you excited about?",
        "tired": "Would you like to take a break?",
    }
    for feeling, answer in feelings.items():
        for pattern in (["Today I'm feeling {}.", "I really am {}."] if held else
                        ["I'm {} today.", "Today I feel {}.", "I am feeling {}.",
                         "I'm feeling {} today.", "I feel {} today.", "Today I am {}."]):
            yield pattern.format(feeling), answer
    for answer, *patterns in [
        ("What do you enjoy about hobby?", "I do love hobby.", "I love hobby.",
         "I do enjoy hobby.", "I really do like hobby."),
        ("How did hobby go?", "I tried hobby today with you.", "I tried hobby with you.",
         "I went hobby with you.", "I went hobby with you today."),
        ("What made you want to try hobby?", "I want to try hobby today.",
         "I really want to try hobby.", "I would love to try hobby.", "Today I want to try hobby."),
        ("Nice to meet you, person. How are you?", "Hi, I'm person.", "Hello, I am person.",
         "Hi! My name is person.", "Hello! My name is person."),
    ]:
        for prompt in (patterns[-1:] if held else patterns[:-1]):
            yield prompt, answer


def questions(held):
    # Each answer
    # is one continuation token, without the dialogue reply marker.
    names = ("Jane", "Henry", "George", "James") if held else (
        "John", "Mary", "Tom", "Jack", "Peter", "Rose")
    for i, name in enumerate(names):
        other = names[(i+1) % len(names)]
        for past, verb, reasons in [
            ("ran", "run", "afraid late excited"),
            ("rested", "rest", "tired sick weak"),
            ("smiled", "smile", "happy glad proud"),
            ("cried", "cry", "sad angry afraid"),
            ("left", "leave", "angry cold tired"),
            ("hurried", "hurry", "late hungry worried"),
        ]:
            question = f"Why did {name} {verb}?"
            yield "cause", f"{name} {past}. {question}", "unknown"
            for reason in reasons.split():
                if held:
                    yield "cause", f"{name} was {reason} so {name} {past}. {question}", reason
                else:
                    yield "cause", f"{name} {past} because {name} was {reason}. {question}", reason
                    yield "cause", f"{reason.title()}, {name} {past}. {question}", reason
        objects = ("iron", "sand", "oil", "milk") if held else (
            "gold", "water", "bread", "fruit", "wood", "silver", "salt", "corn")
        for j, obj in enumerate(objects):
            foil = objects[(j+1) % len(objects)]
            for verb in ("found", "carried", "lost", "brought"):
                question = f"Who {verb} {obj}?"
                for a, b in ((name, other), (other, name)):
                    yield "passage", f"{a} {verb} {obj}. {b} {verb} {foil}. {question}", a.lower()
                    yield "passage", f"{b} {verb} {foil}. {a} {verb} {obj}. {question}", a.lower()
                yield "passage", f"{name} {verb} {foil}. {question}", "unknown"


def datasets(vocab, held):
    result = {}
    for group in ("cause", "passage"):
        rows = []
        for kind, prompt, answer in questions(held):
            if kind != group:
                continue
            ids = [vocab[w] for w in lm.words(prompt)]
            if len(ids) > lm.WINDOW:
                raise ValueError(prompt)
            rows.append([0]*(lm.WINDOW-len(ids)) + ids + [vocab[answer]])
        data = np.array(rows)
        result[group] = data[:, :-1], data[:, -1]
    result["dialogue"] = lm.dataset(vocab, held, lambda: (
        (held, q, a) for q, a in conversation(held)))
    return result


if __name__ == "__main__":
    weights, vocab = lm.load(Path(sys.argv[1]))
    for group, (x, y) in datasets(vocab, True).items():
        if group == "dialogue":
            continue
        pred = np.concatenate([lm.forward(weights, x[i:i+128])[1].argmax(1)
                               for i in range(0, len(x), 128)])
        for label, mask in (("answerable", y != vocab["unknown"]), ("missing", y == vocab["unknown"])):
            print(group, label, int((pred[mask] == y[mask]).sum()), "/", int(mask.sum()))
    prompts, answers = zip(*conversation(True))
    replies = lm.generate([*weights[:-1], weights[-1][:, :83]], vocab, prompts)
    print("dialogue exact", sum(list(r) == lm.encode(vocab, a)+[3]
                                for r, a in zip(replies, answers)), "/", len(prompts))
