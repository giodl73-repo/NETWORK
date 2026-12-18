"""Check the archived TURF native foundation and reviewed role metadata."""

import pathlib
import subprocess
import sys

BASELINE = "447bd2d38db377ee5883761ae72c74ae8655724d"
PROJECT = pathlib.Path(__file__).resolve().parents[2]
REVIEWED = {
    "turf-cli/Cargo.toml": b'\n[package.metadata.bick]\nrole = "binary"\n',
    "turf-core/Cargo.toml": b'\n[package.metadata.bick]\nrole = "implementation"\n',
}


def verify(revision="HEAD"):
    root = subprocess.check_output(
        ["git", "rev-parse", "--show-toplevel"], cwd=PROJECT, text=True
    ).strip()

    def git(*args):
        return subprocess.check_output(["git", *args], cwd=root)

    changed = git(
        "diff", "--no-renames", "--name-only", "-z", BASELINE, revision,
        "--", "turf-cli", "turf-core", "Cargo.toml", "Cargo.lock",
    ).decode().split("\0")
    for path in filter(None, changed):
        suffix = REVIEWED.get(path)
        if suffix is None:
            raise SystemExit(f"Unexpected TURF native foundation change: {path}")
        before = git("show", f"{BASELINE}:{path}")
        after = git("show", f"{revision}:{path}")
        if after != before.rstrip(b"\n") + b"\n" + suffix:
            raise SystemExit(f"Unexpected TURF manifest change: {path}")
    print("Verified TURF native foundation and reviewed BICK roles.")


if __name__ == "__main__":
    verify(*sys.argv[1:])
