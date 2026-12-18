import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch

import numpy as np

import lingua as lm


class ModelTests(unittest.TestCase):
    def test_split(self):
        train, test = set(), set()
        for held, q, a in lm.examples():
            (test if held else train).add(q)
        self.assertFalse(train & test)
        self.assertEqual((len(train), len(test)), (575, 145))

    def test_quantization(self):
        rng = np.random.default_rng(1)
        weights = [rng.normal(size=(3,64)).astype(np.float32) for _ in range(5)]
        weights[0][0] = 0
        with tempfile.TemporaryDirectory() as d, patch.object(lm, "ROOT", Path(d)):
            lm.pack(weights, {"test": 0})
            restored, vocab = lm.load(Path(d)/"model4.npz")
        self.assertEqual(vocab, {"test": 0})
        for before, after in zip(weights, restored):
            bound = abs(before).max(axis=1)/14 + .002
            self.assertTrue((abs(before-after).max(axis=1) <= bound).all())

    def test_causal_examples(self):
        vocab = {"mira":4, "what":5}
        x,y = lm.dataset(vocab, True)
        self.assertEqual(x[0,-1], 2)
        self.assertEqual(y[0], 5)
        np.testing.assert_array_equal(x[1,:-1], x[0,1:])
        self.assertEqual(x[1,-1], y[0])

    def test_grounding(self):
        entities = [w.lower() for w in lm.NAMES + lm.TOPICS]
        vocab = {w:i+4 for i,w in enumerate(entities)}
        vocab.update({str(i): i for i in range(4)})
        probs = np.zeros((1, len(entities)+4))
        probs[0, vocab["jack"]] = .6
        probs[0, vocab["mira"]] = .4
        with patch.object(lm, "forward", side_effect=lambda *_: (None, probs.copy())):
            self.assertEqual(lm.generate([], vocab, ["Mira"], True)[0][0], vocab["mira"])
            self.assertEqual(lm.generate([], vocab, ["Mira"])[0][0], vocab["jack"])


class DialogueTests(unittest.TestCase):
    def test_unseen_phrasing_is_separate(self):
        import dialogue
        train = {q for held, q, _ in dialogue.corpus() if not held}
        test = {q for held, q, _ in dialogue.corpus() if held}
        self.assertEqual((len(train), len(test)), (48, 16))
        self.assertFalse(train & test)

    def test_copy_and_reject(self):
        import dialogue
        model = lm.load(dialogue.MODEL)
        self.assertEqual(dialogue.reply(*model, "I'm Priya. I like sailing."),
                         "What do you like about sailing, Priya?")
        self.assertEqual(dialogue.reply(*model, "I dislike baking."),
                         "What would you rather do?")
        for prompt in ("", "I like sailing and baking.", "I like hobby.",
                       "I like dancing?", "I like xxxxx."):
            self.assertEqual(dialogue.reply(*model, prompt), dialogue.CLARIFY)

    def test_casual_variants(self):
        import dialogue
        model = lm.load(dialogue.MODEL)
        for prompt in ("See you!", "See you later.", "Take care"):
            self.assertEqual(dialogue.reply(*model, prompt), "Goodbye! See you soon.")
        self.assertEqual(dialogue.reply(*model, "I also like reading."),
                         "What do you enjoy about reading?")
        self.assertEqual(dialogue.normalize_prompt("I also don't like reading."),
                         "I also don't like reading.")


class ExpandedDialogue(unittest.TestCase):
    def test_archive_budget_and_vocabulary(self):
        import dialogue
        with np.load(dialogue.MODEL, allow_pickle=False) as checkpoint:
            vocab = checkpoint['vocab'].tolist()
            self.assertEqual(len(vocab), 6400)
            self.assertEqual(len(set(vocab)), len(vocab))
            self.assertEqual(vocab[:4], ["<pad>", "<unk>", "<reply>", "<end>"])
            self.assertTrue({'trees', 'history', 'science', 'music'} <= set(vocab))
            weights = checkpoint["reader"].size + sum(checkpoint[f'arr_{i}'].size for i in range(5))
            self.assertEqual(weights, 23_479_042)
            self.assertLess(weights * 4 + checkpoint['vocab'].nbytes + 4096, 95_000_000)
            self.assertLess(dialogue.MODEL.stat().st_size, 95_000_000)

    def test_prose_does_not_bypass_dialogue_controls(self):
        import dialogue
        model = lm.load(dialogue.MODEL)
        for prompt in ["I never liked skiing.", "My grandmother passed away.",
                       "I studied nothing.", "I don't feel happy.", "I like xxxxx."]:
            self.assertEqual(dialogue.reply(*model, prompt), dialogue.CLARIFY, prompt)

    def test_reader_requests(self):
        import dialogue
        import route
        with np.load(dialogue.MODEL, allow_pickle=False) as archive:
            head = archive['reader']
            embeddings = archive['arr_0']
            vocab = {word: i for i, word in enumerate(archive['vocab'].tolist())}
        training = {q.lower() for q, _ in route.samples(False)}
        for prompt, requested in route.samples(True):
            self.assertNotIn(prompt.lower(), training)
            score = route.features(prompt, vocab, embeddings) @ head
            self.assertEqual(score > 0, requested, prompt)
