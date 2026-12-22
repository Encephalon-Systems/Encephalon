"""Synthetic plan conversations for Sermo, and the held-out evaluation set.

    python3 experiments/sermo/synthetic.py crates/lexi_test/data/sermo

Writes `synthetic.txt` (same format as prepare.py: `source<TAB>turn...`) into
the data directory. Every reply is the exact wording `speech::plan_of` reads
back as a plan, so when Sermo says one of them, Lexi's engine writes it.

FAIRNESS. Lingua's evaluation holds out one wording per family
(lingua_heldout.txt, frozen from Lingua's dialogue.py, expand.py and practice.py), and
`heldout.tsv` here holds a second, fresh set written before Sermo was trained.
No prompt of either is generated here: `excluded()` reads them and every
generated prompt is checked against them with names and activities
abstracted, and the script fails if one slips through.
"""
import random
import re
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
SEED = 1219

NAMES = """Maya Leo Priya Omar Hana Felix Zara Theo Nina Kofi Lucia Ravi Elena Jonas
Amara Diego Ines Mateo Sofia Tariq Yuki Anya Bruno Clara Dev Esme Farid Greta Hugo
Iris Jamal Kira Lars Mira Nils Olga Pablo Quinn Rosa Sami Tess Uma Vera Wes Ximena
Yara Zane Aisha Ben Chloe Dara Eli Fern Gus Hattie Ivan June Kai Luz
Adrian Beatriz Callum Daniela Emeka Fatima Gideon Helena Ismael Jasmin Kenji Leila
Marco Nadia Oscar Petra Rahul Selin Tomas Viktor Wanda Xavier Yusuf Zoe Anika
Carmen Dmitri Elif""".split()
# Names and activities the held-out sets use are never trained on.
EVAL_NAMES = {"Ada", "Bo", "Kwame", "Imogen", "Tobias"}
ACTIVITIES = """cycling reading swimming singing painting hiking dancing skating cooking
gardening running fishing rowing climbing surfing knitting drawing skiing baking sailing
kayaking jogging bowling camping writing sketching juggling skateboarding snowboarding
pottery photography woodworking boxing fencing golfing diving hunting sewing quilting
weaving carving rafting canoeing biking walking yoga chess tennis archery
crocheting snorkeling sculpting bouldering skydiving paddleboarding origami calligraphy
embroidery hockey badminton volleyball karate judo ballet gymnastics meditating
journaling baseball basketball football rugby mountaineering windsurfing rollerblading
trekking""".split()
EVAL_ACTIVITIES = {"birdwatching", "stargazing", "beekeeping"}
TOPICS = """volcanoes planets history dinosaurs oceans robots music trees birds rivers
castles stars magnets plants insects weather islands deserts bridges whales comets
glaciers pyramids earthquakes rainforests sharks fossils tides mountains satellites
rockets jellyfish owls butterflies caves canyons galaxies""".split()
KINDS = """music books movies food games art sports films shows songs animals plants
cars flowers stories puzzles podcasts novels poems comics cartoons documentaries
desserts paintings""".split()
EVENTS = """concert party movie game trip wedding show meeting class exam interview
picnic match festival recital lecture ceremony conference workshop rehearsal parade
fair barbecue reunion tournament audition""".split()
# Phrases that carry the fresh held-out set's wordings (heldout.tsv). Those
# prompts test paraphrases Sermo has never read, so no training prompt may
# contain one, even inside a longer sentence; check() aborts if one does.
HELD_PHRASES = ["crazy about", "folks call", "favourite thing", "these days",
                "a go", "the name's", "miserable", "shattered", "howdy", "cheers for that",
                "heading off", "catch you", "bores me", "adore", "covered", "in class",
                "all good", "aced", "guess what", "on saturday"]


def plan_families():
    """(reply, prompts, needs) — `needs` names the slots a prompt uses."""
    P, H = "{P}", "{H}"
    return [
        (f"What do you like about {H}, {P}?", [
            f"I'm {P}. I like {H}.", f"I'm {P}. I love {H}.", f"I am {P}. I like {H}.",
            f"Hi, I'm {P}. I like {H}.", f"Hello, I'm {P}. I love {H}.",
            f"I'm {P} and I like {H}.", f"I'm {P}, and I love {H}.",
            f"I'm {P}. I'm a big fan of {H}.", f"Hi there, I'm {P}. I like {H}.",
            f"I'm {P}. I've always liked {H}."]),
        (f"Nice to meet you, {P}. How often do you practice {H}?", [
            f"My name is {P}. I enjoy {H}.", f"My name is {P}. I love {H}.",
            f"My name is {P}. I like {H}.", f"Hi, my name is {P}. I enjoy {H}.",
            f"My name's {P}. I love {H}.", f"My name is {P} and I enjoy {H}.",
            f"My name is {P}. I'm into {H}.", f"Hello, my name is {P}. I like {H}.",
            f"My name is {P}, and I love {H}."]),
        (f"{P} likes {H}.", [
            f"{P} likes {H}. Who likes it?", f"{P} likes {H}. What does {P} like?",
            f"{P} likes {H}. Who likes {H}?", f"{P} enjoys {H}. Who likes {H}?"]),
        (f"Did you and {P} enjoy {H}?", [
            f"I went {H} with {P}.", f"I tried {H} with {P}.", f"I went {H} with {P} today.",
            f"Yesterday I went {H} with {P}.", f"I went {H} with {P} yesterday.",
            f"{P} and I went {H}.", f"I tried {H} with {P} today.",
            f"I went {H} with {P} last weekend.", f"{P} and I went {H} yesterday.",
            f"Last week I went {H} with {P}.", f"{P} and I went {H} on Sunday."]),
        (f"What do you enjoy about {H}?", [
            f"I like {H}.", f"I enjoy {H}.", f"I really love {H}.", f"I love {H}.",
            f"I really enjoy {H}.", f"I'm into {H}.", f"I'm a big fan of {H}.",
            f"I like {H} a lot.", f"I'm keen on {H}.", f"I've always loved {H}.",
            f"I'm passionate about {H}."]),
        (f"How did {H} go?", [
            f"I tried {H} today.", f"I went {H} today.", f"I tried {H}.",
            f"I tried {H} yesterday.", f"I went {H} this morning.",
            f"I finally tried {H}.", f"I tried {H} for the first time.",
            f"I went {H} last weekend.", f"I started {H} today."]),
        (f"What made you want to try {H}?", [
            f"I want to try {H}.", f"I would like to try {H}.", f"I want to learn {H}.",
            f"I'd like to try {H}.", f"I'm thinking of trying {H}.",
            f"I want to start {H}.", f"I hope to try {H}.", f"I plan to try {H}.",
            f"I'm going to try {H}.", f"Someday I want to try {H}."]),
        (f"Nice to meet you, {P}. How are you?", [
            f"I'm {P}.", f"My name is {P}.", f"I am {P}.", f"Hi, I'm {P}.",
            f"Hi! I'm {P}.", f"My name's {P}.", f"Hey, I'm {P}.", f"Call me {P}.",
            f"Hello, my name is {P}.", f"Hi there, I'm {P}."]),
        ("What happened?", [
            "I'm sad.", "I feel sad.", "I'm feeling sad.", "I'm upset.", "I feel upset.",
            "I am upset.", "I'm sad today.", "I'm feeling down.", "I feel down today.",
            "I'm unhappy.", "I'm really sad.", "I had a bad day.", "I'm feeling low.",
            "I feel awful.", "Today was a rough day.", "I'm in a bad mood."]),
        ("What are you {F} about?", [
            "I'm {F}.", "I feel {F}.", "I'm feeling {F}.", "I am {F}.", "I'm so {F}.",
            "I'm {F} today.", "I feel {F} today.", "I am feeling {F}."]),
        ("Would you like to take a break?", [
            "I'm tired.", "I feel tired.", "I'm feeling tired.", "I am tired.",
            "I'm exhausted.", "I'm so tired.", "I'm worn out.", "I'm tired today.",
            "I feel exhausted.", "I'm sleepy.", "I'm so sleepy.", "I'm drained.",
            "I feel worn out."]),
        ("Hello! How are you?", [
            "Hi!", "Hello!", "Hi there!", "Hey!", "Hey there!", "Good morning!",
            "Good evening!", "Hiya!", "Hello.", "Good afternoon!", "Greetings!"]),
        ("You're welcome!", [
            "Thanks!", "Thank you!", "Thanks for the help!", "Thanks a lot!",
            "Thank you so much!", "Thanks, that helps.", "Many thanks!", "Cheers, thanks!",
            "Thanks so much!", "I appreciate it.", "Thank you kindly."]),
        ("Goodbye! See you soon.", [
            "Bye!", "Goodbye!", "See you soon!", "Bye for now.", "I have to go now. Bye!",
            "Good night!", "Talk to you later!", "Take care!", "I'm off now. Goodbye!",
            "Goodbye for now!", "See you tomorrow!", "I must go now. Bye!", "Have a good night!"]),
        ("What would you rather do?", [
            f"I don't like {H}.", f"I don't enjoy {H}.", f"I dislike {H}.", f"I hate {H}.",
            f"I can't stand {H}.", f"I'm not a fan of {H}.", f"I don't care for {H}.",
            f"I really dislike {H}.", f"I'm not into {H}."]),
        (f"What do you and {P} like about {H}?", [
            f"{P} and I like {H}.", f"{P} and I enjoy {H}.", f"{P} and I love {H}.",
            f"Me and {P} like {H}.", f"Both {P} and I love {H}.", f"{P} and I are fans of {H}."]),
        ("What did you learn?", [
            "I learned about {T}.", "I studied {T}.", "I learned about {T} today.",
            "We learned about {T} at school.", "Today we studied {T}.", "I learned a lot about {T}.",
            "Our teacher taught us about {T}."]),
        ("What did you read?", [
            "I read about {T}.", "I was reading about {T}.", "I read a book about {T}.",
            "I read an article about {T}.", "I've been reading about {T}.", "I just read about {T}."]),
        ("What did you see?", [
            "I saw {T}.", "I noticed {T}.", "I saw some {T}.", "We saw {T} on the trip.",
            "I spotted some {T}."]),
        # New plans: these did not exist for Lingua.
        ("I'm glad to hear that!", [
            "I'm fine.", "I'm good.", "I'm good, thanks.", "Pretty good.", "I'm doing great.",
            "Not bad, thanks.", "I'm doing well.", "Great, thanks!", "I'm fine, thank you.",
            "Very well, thanks.", "I'm well.", "Doing fine, thanks."]),
        ("That's great news!", [
            "I passed my exam!", "I got the job!", "I won the race!", "We won the game!",
            "I passed my driving test!", "I got a promotion!", "My sister had a baby!",
            "I finished my project!", "I got into college!", "We bought a house!",
            "I finally passed my test!", "We won the match!", "I got my first paycheck!",
            "I finished the marathon!"]),
        ("What kind of {K} do you like?", [
            "I like {K}.", "I love {K}.", "I really like {K}.", "I enjoy {K}.",
            "I'm into {K}.", "I'm a fan of {K}."]),
        ("How was the {E}?", [
            "I went to a {E} yesterday.", "I went to the {E} last night.", "I had a {E} today.",
            "We went to a {E}.", "I just got back from the {E}.", "I was at a {E} today.",
            "I came back from a {E}.", "I attended a {E} last weekend."]),
    ]


FEELINGS_ABOUT = ["excited", "worried", "happy", "nervous", "anxious", "scared", "proud",
                  "glad", "thrilled", "afraid"]
# Lingua's trained feelings first: the reply above keeps its exact wording.


def lingua_heldout():
    """Every prompt Lingua's own evaluations hold out, with slots abstracted
    (frozen in lingua_heldout.txt when Lingua's scripts were removed)."""
    lines = (HERE / "lingua_heldout.txt").read_text().splitlines()
    return {line for line in lines if line and not line.startswith("#")}


def shape(prompt, slots):
    """A prompt with its slot values abstracted again, for the fairness check."""
    out = prompt
    for key, value in sorted(slots.items(), key=lambda kv: -len(kv[1])):
        out = re.sub(rf"\b{re.escape(value)}\b", "{" + key + "}", out)
    return out.lower()


def heldout_shapes():
    shapes = set()
    for line in (HERE / "heldout.tsv").read_text().splitlines():
        if line and not line.startswith("#"):
            prompt = line.split("\t")[1]
            shapes.add(prompt.lower())
    return shapes


def generate(rng):
    held = [pattern for _h, pattern in held_patterns()]
    fresh = heldout_shapes()
    # A fresh held-out prompt is stored with ITS slot values; abstract those
    # the same way before comparing.
    fresh_shapes = set()
    for p in fresh:
        s = p
        for name in EVAL_NAMES:
            s = re.sub(rf"\b{name.lower()}\b", "{p}", s)
        for act in EVAL_ACTIVITIES | {"rowing", "kayaking"}:
            s = re.sub(rf"\b{act}\b", "{h}", s)
        fresh_shapes.add(s)
    openers = ["Hello! How are you?", "What would you like to talk about?", "Tell me about your day.",
               "How was your day?", "Hi! What's new?"]
    names = [n for n in NAMES if n not in EVAL_NAMES]
    activities = [a for a in ACTIVITIES if a not in EVAL_ACTIVITIES]
    goable = [a for a in activities if a.endswith("ing")]
    rows = []
    for reply, prompts in plan_families():
        for prompt in prompts:
            for _ in range(60):
                pool = goable if "went {H}" in prompt else activities
                slots = {"P": rng.choice(names), "H": rng.choice(pool), "T": rng.choice(TOPICS),
                         "K": rng.choice(KINDS), "E": rng.choice(EVENTS), "F": rng.choice(FEELINGS_ABOUT)}
                used = {k: v for k, v in slots.items() if "{" + k + "}" in prompt + reply}
                said = prompt.format(**slots)
                answer = reply.format(**slots)
                key = shape(said, used)
                if any(p.fullmatch(said.lower()) for p in held) or key in fresh_shapes or said.lower() in fresh:
                    continue  # a held-out wording: never trained on
                if rng.random() < 0.3:
                    rows.append(["synthetic", rng.choice(openers), said, answer])
                else:
                    rows.append(["synthetic", said, answer])
    return rows


def held_patterns():
    """Lingua's held-out wordings as regexes over a concrete prompt: any name,
    activity or topic may fill a slot."""
    out = []
    for h in lingua_heldout():
        pattern = re.escape(h.lower())
        for slot in ("p", "h", "t"):
            pattern = pattern.replace(r"\{" + slot + r"\}", r"[a-z]+")
        out.append((h, re.compile(pattern)))
    return out


def check(rows):
    held = held_patterns()
    fresh = heldout_shapes()
    for row in rows:
        prompt = row[-2].lower()
        for phrase in HELD_PHRASES:
            if re.search(rf"\b{re.escape(phrase)}\b", prompt):
                raise SystemExit(f"held-out phrase {phrase!r} in a training prompt: {row[-2]!r}")
        if prompt in fresh:
            raise SystemExit(f"fresh held-out prompt generated: {row[-2]!r}")
        for h, pattern in held:
            if pattern.fullmatch(prompt):
                raise SystemExit(f"held-out wording generated: {row[-2]!r} ~ {h!r}")


def main(directory):
    rng = random.Random(SEED)
    rows = generate(rng)
    check(rows)
    rng.shuffle(rows)
    Path(directory, "synthetic.txt").write_text("\n".join("\t".join(r) for r in rows) + "\n")
    print(len(rows), "synthetic dialogues;", len({r[-1] for r in rows}), "distinct replies")


if __name__ == "__main__":
    main(sys.argv[1])
