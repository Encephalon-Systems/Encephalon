"""Linux PTY probe for Lexi's full-screen UI. Uses only temporary profiles."""
import argparse
import fcntl
import json
import os
from pathlib import Path
import pty
import re
import select
import subprocess
import tempfile
import termios
import time

ROOT = Path(__file__).resolve().parents[1]
CSI = re.compile(rb"\x1b\[[0-?]*[ -/]*[@-~]")


def controlling_terminal():
    os.setsid()
    fcntl.ioctl(0, termios.TIOCSCTTY, 0)


def read_until(fd, marker, seconds=30):
    deadline = time.monotonic() + seconds
    buf = bytearray()
    while True:
        left = deadline - time.monotonic()
        if left <= 0 or not select.select([fd], [], [], left)[0]:
            if marker is None:
                return buf
            raise TimeoutError(f"Expected {marker!r}, saw {CSI.sub(b'', buf[-400:])!r}")
        block = os.read(fd, 65536)
        if not block:
            raise EOFError("Terminal closed")
        buf.extend(block)
        if marker and marker in CSI.sub(b"", buf[-4096:]):
            return buf


def measure(binary):
    with tempfile.TemporaryDirectory() as tmp:
        profile = Path(tmp) / "trial.postcard"
        master, slave = pty.openpty()
        try:
            termios.tcsetwinsize(slave, (30, 110))
            start = time.monotonic()
            with subprocess.Popen(
                [binary, profile], cwd=ROOT, stdin=slave, stdout=slave, stderr=slave,
                preexec_fn=controlling_terminal, env={**os.environ, "TERM": "xterm-256color"},
            ) as child:
                try:
                    read_until(master, b"loaded in")
                    startup = time.monotonic() - start
                    read_until(master, b"ready")
                    # Ignore the tail of the frame that displayed the ready indicator.
                    read_until(master, None, 0.1)
                    idle = read_until(master, None, 2)
                    start = time.monotonic()
                    os.write(master, b":help\r" * 30 + b":save\r")
                    read_until(master, "✓ saved".encode())
                    elapsed = time.monotonic() - start
                    if not profile.is_file():
                        raise RuntimeError("Save reported success without a profile")
                    # A directory cannot be replaced by the profile file, even as root.
                    profile.rename(Path(tmp) / "backup")
                    profile.mkdir()
                    os.write(master, b":save\r")
                    failure = read_until(master, b"couldn't save")
                    failure += read_until(master, None, 0.3)
                    os.write(master, b"\x03")
                    if child.wait(timeout=10):
                        raise RuntimeError("Unclean exit")
                finally:
                    if child.poll() is None:
                        child.kill()
            return dict(startup_ms=1000 * startup, idle_bytes_2s=len(idle),
                        help_batch_ms=1000 * elapsed,
                        history_written=Path(f"{profile}.history").exists(),
                        failure_footer=b"save failed" in CSI.sub(b"", failure))
        finally:
            os.close(master)
            os.close(slave)


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("binary", type=Path)
    args = parser.parse_args()
    print(json.dumps(measure(args.binary.resolve()), indent=2))
