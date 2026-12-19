import unittest

import numpy as np

import engines
import expand
import lingua as lm
import practice


class PracticeTests(unittest.TestCase):
    def test_prompts(self):
        with np.load(lm.ROOT / "expanded.npz") as model:
            vocab = {word: i for i, word in enumerate(model["vocab"])}
        seen = {tuple(lm.words(q)) for _, q, _ in expand.corpus([])}
        for held in (False, True):
            samples = list(practice.questions(held))
            conversations = list(practice.conversation(held))
            self.assertEqual(len(samples), 416 if held else 1212)
            self.assertEqual(len(conversations), 16 if held else 48)
            for q, a in conversations:
                self.assertLess(len(lm.words(q)), lm.WINDOW)
                self.assertLess(max(lm.encode(vocab, a)), 83)
                self.assertNotIn(1, lm.encode(vocab, q) + lm.encode(vocab, a))
            for _, q, a in samples:
                self.assertEqual(len(lm.words(a)), 1)
                self.assertLessEqual(len(lm.words(q)), lm.WINDOW)
            for q in [q for _, q, _ in samples] + [q for q, _ in conversations]:
                key = tuple(lm.words(q))
                self.assertNotIn(key, seen)
                seen.add(key)
            for x, y in practice.datasets(vocab, held).values():
                self.assertEqual(x.shape, (len(y), lm.WINDOW))
                self.assertFalse((x == 1).any() or (y == 1).any())

    def test_routes(self):
        prompts = [q for group in engines.GROUPS + engines.EXTRA for q in group]
        self.assertEqual(len(prompts), len(set(prompts)))
