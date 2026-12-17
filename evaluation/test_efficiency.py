import os
import unittest

from evaluation.efficiency import PROMPT, joules, read_output


class EfficiencyTests(unittest.TestCase):
    def test_energy_counter(self):
        self.assertEqual(joules(10, 500010, 1000000), 0.5)
        self.assertEqual(joules(900000, 100000, 1000000), 0.2)

    def test_prompt_and_exit(self):
        r, w = os.pipe()
        with os.fdopen(r, "rb") as stream:
            with os.fdopen(w, "wb") as writer:
                writer.write(b"lexi > " + b"x" * 100 + PROMPT)
                writer.flush()
            self.assertEqual(read_output(stream), b"lexi > " + b"x" * 100)
            self.assertEqual(read_output(stream, until_exit=True), b"")

    def test_unexpected_exit(self):
        r, w = os.pipe()
        os.close(w)
        with os.fdopen(r, "rb") as stream:
            with self.assertRaises(RuntimeError):
                read_output(stream)
