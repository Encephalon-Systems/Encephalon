"""Run with python3 -m unittest evaluation.test_external from the workspace root."""
import json
import tempfile
import unittest
from pathlib import Path

from evaluation.external import cases, norm


class ExternalCases(unittest.TestCase):
    def rows(self, name, obj):
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp) / name
            path.write_text(json.dumps(obj))
            return list(cases(path))

    def test_coqa_replays_questions_without_gold(self):
        rows = self.rows("coqa", {"data": [{
            "story": "Two birds flew.",
            "questions": [{"input_text": "How many?"}, {"input_text": "Did they fly?"}],
            "answers": [{"input_text": "2"}, {"input_text": "yes"}],
            "additional_answers": {"reader": [{"input_text": "two"}, {"input_text": "yes"}]},
        }]})
        self.assertEqual(rows[0], (["Two birds flew.", "How many?"], ["2", "two"]))
        self.assertEqual(rows[1][0], ["Two birds flew.", "How many?", "Did they fly?"])

    def test_choices_use_label_not_position(self):
        rows = self.rows("commonsenseqa", {
            "question": {"stem": "Where?", "choices": [
                {"label": "B", "text": "home"}, {"label": "A", "text": "school"}]},
            "answerKey": "A",
        })
        self.assertEqual(rows, [(["Where? (B) home (A) school"], ["school"])])

    def test_math_keeps_only_the_final_answer(self):
        rows = self.rows("gsm8k", {"question": "Subtract.", "answer": "solution\n#### -2.5"})
        self.assertEqual(rows, [(["Subtract."], ["-2.5"])])
        self.assertNotEqual(norm("-2.5"), norm("2.5"))
        self.assertNotEqual(norm("2.5"), norm("25"))


class MatchedReports(unittest.TestCase):
    def test_compare_requires_same_cases_and_disjoint_outcomes(self):
        from evaluation.compare_external import compare
        row = dict(sha256="abc", indices=[2, 4], exact=[2], mentions=[2], timeouts=[4])
        before = {"stories": row}
        after = {"stories": dict(row, timeouts=[], mentions=[2, 4])}
        self.assertEqual(list(compare(before, after)), ["| stories | 2 | 1 → 1 | 1 → 2 | 1 → 0 |"])
        for bad in [dict(sha256="other"), dict(indices=[2, 5]), dict(timeouts=[2])]:
            with self.assertRaises(ValueError):
                list(compare(before, {"stories": dict(row, **bad)}))

    def test_excludes_whole_passages_and_samples_distinct_prompts(self):
        from evaluation.external import fresh_indices
        pool = [([text, "question"], ["answer"])
                for text in ["old story", "old  story", "a", "b", "a"]]
        prior = dict(sha256="abc", indices=[0])
        ids = fresh_indices(pool, prior, "abc", 2, 17)
        self.assertEqual(ids, fresh_indices(pool, prior, "abc", 2, 17))
        self.assertEqual({pool[i][0][0] for i in ids}, {"a", "b"})
        with self.assertRaises(ValueError):
            fresh_indices(pool, prior, "changed", 2, 17)
        with self.assertRaises(ValueError):
            fresh_indices(pool, prior, "abc", 3, 17)
