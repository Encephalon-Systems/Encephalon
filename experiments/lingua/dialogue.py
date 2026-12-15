"""Experimental reply generation with copy slots and unseen paraphrases."""
import argparse
import re
import lingua as lm

MODEL = lm.ROOT / "dialogue4.npz"
# The last prompt in each family is reserved for evaluation.
FAMILIES = [
    ("What do you like about hobby, person?",
     "I'm person. I like hobby.", "I'm person. I love hobby.",
     "I am person. I enjoy hobby.", "I'm person. I enjoy hobby."),
    ("Nice to meet you, person. How often do you practice hobby?",
     "My name is person. I enjoy hobby.", "My name is person. I love hobby.",
     "My name is person. I like hobby.", "My name is person. I really enjoy hobby."),
    ("Person likes hobby.",
     "Person likes hobby. Who likes it?", "Person likes hobby. What does person like?",
     "Person likes hobby. Who likes hobby?", "Person likes hobby. Who really likes it?"),
    ("Did you and person enjoy hobby?",
     "I went hobby with person.", "I tried hobby with person.",
     "I went hobby with person today.", "Today I went hobby with person."),
    ("What do you enjoy about hobby?",
     "I like hobby.", "I enjoy hobby.", "I really love hobby.", "I really like hobby."),
    ("How did hobby go?",
     "I tried hobby today.", "I went hobby today.", "I tried hobby.",
     "Today I tried hobby."),
    ("What made you want to try hobby?",
     "I want to try hobby.", "I would like to try hobby.", "I want to learn hobby.",
     "I would really like to try hobby."),
    ("Nice to meet you, person. How are you?",
     "I'm person.", "My name is person.", "I am person.", "Hello, I'm person."),
    ("What happened?",
     "I'm sad.", "I feel sad.", "I'm feeling sad.", "I feel really sad."),
    ("What are you excited about?",
     "I'm excited.", "I feel excited.", "I'm feeling excited.", "I feel really excited."),
    ("Would you like to take a break?",
     "I'm tired.", "I feel tired.", "I'm feeling tired.", "I feel really tired."),
    ("Hello! How are you?",
     "Hi!", "Hello!", "Hi there!", "Hello there!"),
    ("You're welcome!",
     "Thanks!", "Thank you!", "Thanks for the help!", "Thank you for the help!"),
    ("Goodbye! See you soon.",
     "Bye!", "Goodbye!", "See you soon!", "See you!"),
    ("What would you rather do?",
     "I don't like hobby.", "I don't enjoy hobby.", "I dislike hobby.",
     "I don't really like hobby."),
    ("What do you and person like about hobby?",
     "Person and I like hobby.", "Person and I enjoy hobby.",
     "Person and I love hobby.", "Person and I really like hobby."),
]


def corpus():
    for answer, *prompts in FAMILIES:
        for prompt in prompts:
            yield prompt == prompts[-1], prompt, answer


ACTIVITIES = set(lm.TOPICS + "rowing climbing surfing knitting drawing skiing baking sailing".split())
CLARIFY = "Could you say that another way?"


def normalize_prompt(prompt):
    """Map casual variants to familiar forms without dropping negation."""
    prompt = prompt.strip().replace("’", "'")
    if re.fullmatch(r"(?:see you(?: later)?|bye|goodbye|take care)[.!]*", prompt, re.I):
        return "Goodbye!"
    return re.sub(r"^i also (?=(?:like|love|enjoy) )", "I ", prompt, flags=re.I)


def reply(weights, vocab, prompt):
    prompt = normalize_prompt(prompt)
    slots = {}
    tokens = []
    for word in re.findall(r"[\w']+|[^\w\s]", prompt.replace("’", "'")):
        token = word.lower()
        if token in ("person", "hobby") or (token == "?" and "likes" not in tokens):
            return CLARIFY
        if token in ACTIVITIES:
            key = "hobby"
        elif token not in vocab and word.istitle() and word.isalpha():
            key = "person"
        elif token in vocab:
            tokens.append(token)
            continue
        else:
            return CLARIFY
        if slots.setdefault(key, word) != word:
            return CLARIFY
        tokens.append(key)
    if not tokens:
        return CLARIFY
    if tokens[-1] not in ".!?":
        tokens.append(".")
    if len(tokens) >= lm.WINDOW:
        return CLARIFY
    seq = lm.generate(weights, vocab, [" ".join(tokens)])[0]
    if seq[-1] != 3 or any(i < 3 for i in seq):
        return CLARIFY
    text = lm.render(seq, vocab)
    negative = any(w in tokens for w in ("don't", "dislike"))
    if negative != ("rather" in text):
        return CLARIFY
    expected = set() if negative else set(slots)
    if set(lm.words(text)) & {"person", "hobby"} != expected:
        return CLARIFY
    return re.sub(r"\b(person|hobby)\b", lambda m: slots[m[0].lower()], text, flags=re.I)


def evaluate(weights, vocab):
    for held in (False, True):
        count = correct = 0
        for split, prompt, answer in corpus():
            if split != held:
                continue
            def fill(s):
                return s.replace("Person", "Ada").replace("person", "Ada").replace("hobby", "rowing")
            result = reply(weights, vocab, fill(prompt))
            count += 1
            correct += result == fill(answer)
            if result != fill(answer):
                print(fill(prompt), "=>", result)
        print("Held out" if held else "Training", correct, "/", count)


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("--train", action="store_true")
    parser.add_argument("--ask")
    args = parser.parse_args()
    if args.train:
        lm.pack(*lm.train(220, corpus, lm.ROOT/"dialogue.npz"), path=MODEL)
    model = lm.load(MODEL)
    if args.ask:
        print(reply(*model, args.ask))
    else:
        evaluate(*model)
