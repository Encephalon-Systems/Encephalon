"""Compare pre/post checkpoints without passing answer keys to inference."""
import sys
from pathlib import Path
import expand
import dialogue
import lingua as lm
import numpy as np


def check(path, test):
    weights, vocab = lm.load(path)
    print(path.name, path.stat().st_size, 'bytes,', len(vocab), 'tokens')
    print("lexical coverage on last tenth:", sum(w in vocab for w in test), '/', len(test))
    dialogue.evaluate(weights, vocab)
    for held in [False, True]:
        correct = total = 0
        for split, q, a in list(expand.corpus(['trees','history','music','science']))[len(list(dialogue.corpus())):]:
            if split != held:
                continue
            result = dialogue.reply(weights, vocab, q)
            correct += result == a
            total += 1
            if result != a and len(vocab)>73:
                print(q, '=>', result)
        print('New held' if held else 'New train', correct, '/', total)
    if len(vocab)>73:
        rows=expand.sequences(test, vocab)
        hits, loss = 0, 0
        for i in range(0,len(rows),256):
            batch=rows[i:i+256]
            probs=lm.forward(weights,batch[:,:-1])[1]
            hits+=int((probs.argmax(axis=1)==batch[:,-1]).sum())
            loss-=float(np.log(probs[np.arange(len(batch)),batch[:,-1]].clip(1e-30)).sum())
        print('In-vocabulary continuation',hits,'/',len(rows),'mean loss',loss/len(rows))


if __name__=='__main__':
    _,test=expand.reader(Path(sys.argv[1]))
    for path in sys.argv[2:]:
        check(Path(path),test)
