"""Fit a pairwise preference head over symbolic evidence. No exam inputs."""
from pathlib import Path
import numpy as np

# Each feature row describes one candidate: direct statement, distinct
# behavioral cues (capped at 3), contrary evidence, explicit paraphrase.
DIRECT = [1, 0, 0, 0]
NONE = [0, 0, 0, 0]
ONE = [0, 1, 0, 0]
TWO = [0, 2, 0, 0]
THREE = [0, 3, 0, 0]
DENIED = [0, 0, 1, 0]
PARAPHRASE = [0, 0, 0, 1]
TRAIN = [(DIRECT, NONE), (DIRECT, TWO), (TWO, ONE), (TWO, NONE),
         (ONE, DENIED), (PARAPHRASE, NONE), (PARAPHRASE, ONE),
         (DIRECT, PARAPHRASE), (NONE, DENIED), (THREE, TWO),
         (NONE, [0, 1, 1, 0])]
TEST = [(DIRECT, ONE), (THREE, NONE), (PARAPHRASE, DENIED),
        ([1, 1, 0, 0], THREE), (TWO, [0, 2, 1, 0])]


def differences(pairs):
    positive, negative = zip(*pairs)
    return np.array(positive) - np.array(negative)


if __name__ == "__main__":
    x = differences(TRAIN)
    weights = np.zeros(x.shape[1])
    for _ in range(1200):
        weights += .2 * (x.T @ (1 / (1 + np.exp(x @ weights))) / len(x) - .002 * weights)
    for split in (TRAIN, TEST):
        print(int(sum(differences(split) @ weights > 0)), "/", len(split))
    dest = Path(__file__).with_name("answer_rank.bin")
    dest.write_bytes(weights.astype("<f4").tobytes())
    print(weights)
