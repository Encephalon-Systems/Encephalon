"""Score Intellectus's retellings and conversation replies.

    python3 crates/lexi_test/tools/score_talk.py OUT.tsv...

OUT.tsv is evaluate_intellectus's output (source, family, context, input,
expected, got). Only the families retelling and conversation are scored.

retelling (an entry in its own words):
  - faithful: every number and capitalised word of the reply is in the entry
    or the question, and every content word is too, or is one of the few
    words a retelling may add (ALLOWED); the same check Aeterna's guard makes;
  - reworded: faithful and not the entry copied;
  - overlap: the share of the expected reply's content words it has.
conversation (a reply where the rules say nothing):
  - fit: one question, no claim about the speaker, no number, at most 20
    words, and no name the turn did not use.
"""
import re
import sys

STOP = set("""a an the of and or to in on at for with by is are was were be been being it its it's this
that these those as from but so if then than you he she they them his her their do does did have has
had not no yes very just also really there here what which who when where how about into over can
could would should will may might like one some more most much many""".split())
ALLOWED = set("""kind kinds type sort called known name named also find found lives live living eats eat
eating belongs belong family order simply put every all both thing things one ones mostly usually
often generally actually basically means mean refers refer word part group member members
other another such same either well indeed fact course sure yes true being""".split())
FIRST_PERSON = re.compile(r"\b(i|i'm|i've|i'd|i'll|me|my|mine|myself|we|we're|our|us)\b", re.I)


def norm(w):
    w = w.lower().strip("'")
    for suffix in ("'s", "ies", "es", "s", "ed", "ing"):
        if w.endswith(suffix) and len(w) - len(suffix) >= 3:
            stem = w[: -len(suffix)]
            if suffix == "es" and not stem.endswith(("s", "x", "z", "ch", "sh")):
                continue   # "lakes" is "lake" + s
            return stem + ("y" if suffix == "ies" else "")
    return w


def content(s):
    return [w for w in re.findall(r"[A-Za-z0-9']+", s) if w.lower() not in STOP]


def faithful(reply, entry, question):
    source = entry + " " + question
    known = {norm(w) for w in re.findall(r"[A-Za-z0-9']+", source)}
    for w in re.findall(r"[A-Za-z0-9']+", reply):
        if any(c.isdigit() for c in w) and w not in source:
            return False
    words = re.findall(r"[A-Za-z0-9']+", reply)
    for i, w in enumerate(words):
        if (i > 0 and w[0].isupper() and w not in source and w.lower() not in STOP and w != "I"
                and norm(w) not in known and w.lower() not in ALLOWED):
            return False
    if FIRST_PERSON.search(reply) and not FIRST_PERSON.search(source):
        return False
    return all(norm(w) in known or w.lower() in ALLOWED for w in content(reply))


def fits_conversation(reply, before, earlier):
    if not reply.endswith("?") or reply.count("?") != 1 or re.search(r"[.!]", reply[:-1]):
        return False
    if FIRST_PERSON.search(reply) or re.search(r"[0-9]", reply) or len(reply.split()) > 20:
        return False
    said = before + " " + earlier
    names = [w for i, w in enumerate(reply.split()) if i > 0 and w[:1].isupper()]
    return all(n.strip("?,.!") in said for n in names)


def overlap(got, expected):
    e = {norm(w) for w in content(expected)}
    g = {norm(w) for w in content(got)}
    return len(e & g) / max(1, len(e))


def main():
    rows = []
    for path in sys.argv[1:]:
        for line in open(path, encoding="utf-8"):
            f = line.rstrip("\n").split("\t")
            if len(f) >= 6 and f[1] in ("retelling", "conversation"):
                rows.append(f)
    by = {}
    for source, family, context, inp, expected, got in (r[:6] for r in rows):
        k = (source, family)
        s = by.setdefault(k, {"n": 0, "ok": 0, "reworded": 0, "overlap": 0.0})
        s["n"] += 1
        if family == "retelling":
            entry = context.removeprefix("Entry: ")
            if faithful(got, entry, inp):
                s["ok"] += 1
                if got.strip() != entry.strip():
                    s["reworded"] += 1
            s["overlap"] += overlap(got, expected)
        else:
            earlier = context.removeprefix("Earlier: ")
            if fits_conversation(got, inp, earlier):
                s["ok"] += 1
    for (source, family), s in sorted(by.items()):
        n = s["n"]
        if family == "retelling":
            print(f"{source:10} retelling     {n:5}  faithful {100 * s['ok'] / n:5.1f}%  "
                  f"reworded {100 * s['reworded'] / n:5.1f}%  overlap with the expected {100 * s['overlap'] / n:5.1f}%")
        else:
            print(f"{source:10} conversation  {n:5}  fits {100 * s['ok'] / n:5.1f}%")


if __name__ == "__main__":
    main()
