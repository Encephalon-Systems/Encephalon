"""Export the four-bit dialogue checkpoint for Lexi's optional Rust CLI."""
import numpy as np
from dialogue import ACTIVITIES, MODEL


def export():
    target = MODEL.with_suffix(".q4")
    with np.load(MODEL, allow_pickle=False) as weights, target.open("wb") as out:
        out.write(b"LINGUA1\n")
        out.write((" ".join(weights["vocab"].tolist()) + "\n").encode())
        out.write((" ".join(sorted(ACTIVITIES)) + "\n").encode())
        for i in range(5):
            blocks = weights[f"q{i}"]
            scales = weights[f"s{i}"].astype("<f4")
            assert blocks.shape == (len(scales), 32)
            out.write(blocks.tobytes())
            out.write(scales.tobytes())
    print(target, target.stat().st_size, "bytes")


if __name__ == "__main__":
    export()
