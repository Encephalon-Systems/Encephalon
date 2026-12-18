"""Retrain the dialogue model with word prediction and topic conversations."""
import argparse
from collections import Counter
from hashlib import sha256
from pathlib import Path
import re

import dialogue
import lingua as lm
import numpy as np

SIZE = 6400
BASE = 73
SEED = 731
BOOK = '724abf58ba1e167642ff7d9ee66ddd3da0df0d947919b9428edc89dd69a6046b'
# Hold out the final wording of each additional dialogue family.
MORE = [
    ('What did you learn?', 'I learned about {}.', 'I studied {}.', 'Today I studied {}.'),
    ('What did you read?', 'I read about {}.', 'I was reading about {}.', 'Today I read about {}.'),
    ('What did you see?', 'I saw {}.', 'I noticed {}.', 'Today I noticed {}.'),
    ('What are you worried about?', "I'm worried.", 'I feel worried.', 'I am worried.'),
    ('What happened?', "I'm upset.", 'I feel upset.', 'I am upset.'),
    ('What are you happy about?', "I'm happy.", 'I feel happy.', 'I am happy.'),
]


def reader(path):
    if sha256(path.read_bytes()).hexdigest() != BOOK:
        raise ValueError('Use the documented Fifth Reader edition')
    raw = path.read_text().split('*** START OF')[1].split('*** END OF')[0]
    tokens = re.findall(r"[a-z]+(?:'[a-z]+)?|[.!?,]", raw.lower().replace('’', "'"))
    return tokens[:len(tokens)*9//10], tokens[len(tokens)*9//10:]


def corpus(topics):
    yield from dialogue.corpus()
    for answer, *qs in MORE:
        for i, q in enumerate(qs):
            for noun in topics if '{}' in q else ['']:
                yield i == len(qs)-1, q.format(noun), answer


def sequences(text, vocab):
    ids = np.array([vocab.get(w, 1) for w in text])
    rows = np.lib.stride_tricks.sliding_window_view(ids, lm.WINDOW+1)
    return rows[rows[:, -1] != 1]


def train(args):
    args.out.mkdir(parents=True, exist_ok=True)
    train, _ = reader(args.book)
    base, old = lm.load(args.base)
    assert len(old) == BASE
    rng = np.random.default_rng(SEED)
    words = list(old)
    extra = sorted({w for _, q, a in corpus(['']) for w in lm.words(q+' '+a)} - set(old))
    words.extend(extra)
    counts = Counter(w for w in train[lm.WINDOW:] if len(w) <= 20)
    known = set(words)
    words.extend(w for w, _ in counts.most_common() if w not in known)
    vocab = {w:i for i,w in enumerate(words[:SIZE])}
    assert len(vocab) == SIZE
    prose = sequences(train, vocab)
    # Sample rare words too. Every new book token must be a training target.
    ids = np.arange(len(prose))
    rng.shuffle(ids)
    _, idx = np.unique(prose[ids,-1], return_index=True)
    balanced = ids[idx]
    topics = [w for w in list(vocab)[BASE+len(extra):] if w.isalpha() and len(w)>3]
    start_new = len(list(dialogue.corpus()))
    examples = list(corpus(topics))
    social = lm.dataset(vocab, False, dialogue.corpus)
    new = lm.dataset(vocab, False, lambda: list(corpus([]))[start_new:])
    topical = lm.dataset(vocab, False, lambda: examples[start_new:])
    weights = [rng.normal(0,.1,(SIZE,64)).astype('f'), *base[1:4],
               rng.normal(0,.01,(2048,SIZE)).astype('f')]
    weights[0][:BASE] = base[0]
    weights[-1][:,:BASE] = base[-1]
    assert set(range(BASE+len(extra), SIZE)) <= set(prose[:, -1])
    assert args.steps * 32 >= len(balanced)
    velocity = [np.zeros_like(w) for w in weights]
    print('Parameters',sum(w.size for w in weights),'prose',len(prose),'types',len(balanced),'extra',extra,flush=True)
    targets = set()
    for step in range(args.steps):
        start = step*32
        subset = np.concatenate((balanced[np.arange(start,start+32)%len(balanced)],
                                 rng.integers(len(prose),size=96)))
        x, y = [prose[subset,:-1]], [prose[subset,-1]]
        for (features, labels), size in [(social,64),(new,24),(topical,40)]:
            idx = rng.integers(len(labels),size=size)
            x.append(features[idx])
            y.append(labels[idx])
        y = np.concatenate(y)
        targets.update(y.tolist())
        grads = lm.gradients(weights, np.vstack(x), y)
        lr = .022 if step < args.steps*.85 else .006
        for w, v, g in zip(weights, velocity, grads):
            v *= .9
            v += g
            w -= lr*v
        if step+1 == 200:
            lm.pack(weights, vocab, path=args.out/"intermediate4.npz")
        if (step+1)%40 == 0 or step+1 == args.steps:
            print('Step',step+1,'targets',len(targets), flush=True)
            lm.score(weights, lm.dataset(vocab,True,dialogue.corpus))
    assert all(np.isfinite(w).all() for w in weights)
    assert set(range(BASE+len(extra),SIZE)) <= targets
    np.savez(args.out/'expanded.npz', *weights, vocab=list(vocab))
    lm.pack(weights,vocab,path=args.out/'expanded4.npz')
    for name in ('expanded.npz','expanded4.npz'):
        size = (args.out/name).stat().st_size
        print(name,size)
        assert size < 95_000_000


if __name__ == '__main__':
    parser=argparse.ArgumentParser()
    parser.add_argument('book',type=Path)
    parser.add_argument('base',type=Path)
    parser.add_argument('out',type=Path)
    parser.add_argument('--steps',type=int,default=320)
    train(parser.parse_args())
