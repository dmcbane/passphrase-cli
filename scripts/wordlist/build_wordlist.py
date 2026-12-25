#!/usr/bin/env python3
"""Generate wordlist.txt from SCOWL (Spell Checker Oriented Word Lists).

Usage: python3 scripts/wordlist/build_wordlist.py [--archive scowl.tar.gz]

Downloads the pinned SCOWL release unless --archive is given. The output is
deterministic. SCOWL is copyright Kevin Atkinson and others; its full notices
are in LICENSES/SCOWL.txt and must accompany the generated list.
"""

import argparse
import hashlib
import io
import math
import re
import tarfile
import urllib.request
from pathlib import Path

SCOWL_VERSION = "2020.12.07"
SCOWL_URL = (
    "https://downloads.sourceforge.net/project/wordlist/SCOWL/"
    f"{SCOWL_VERSION}/scowl-{SCOWL_VERSION}.tar.gz"
)
SCOWL_SHA256 = "5587667caa20c4891390c2d42dbb4d5c4c3f41bee77af1457ece3ba23fb859cc"

# SCOWL levels run from 10 (most common) to 95 (most obscure).
LEVELS = (10, 20, 35)
CATEGORIES = ("english", "american")
MIN_LENGTH = 3
MAX_LENGTH = 12

ROOT = Path(__file__).resolve().parents[2]
BLOCKLIST = Path(__file__).resolve().parent / "blocklist.txt"
OUTPUT = ROOT / "wordlist.txt"


def source_files():
    return [
        f"scowl-{SCOWL_VERSION}/final/{category}-words.{level}"
        for category in CATEGORIES
        for level in LEVELS
    ]


def verify(archive):
    actual = hashlib.sha256(archive).hexdigest()
    if actual != SCOWL_SHA256:
        raise ValueError(f"SCOWL sha256 mismatch: expected {SCOWL_SHA256}, got {actual}")


def parse_blocklist(text):
    lines = (line.strip() for line in text.splitlines())
    return {line for line in lines if line and not line.startswith("#")}


def build(archive, blocked):
    """Return the sorted words selected from a SCOWL tarball's bytes."""
    usable = re.compile(f"[a-z]{{{MIN_LENGTH},{MAX_LENGTH}}}")
    words = set()
    with tarfile.open(fileobj=io.BytesIO(archive), mode="r:gz") as tar:
        for name in source_files():
            try:
                member = tar.extractfile(name)
            except KeyError:
                member = None
            if member is None:
                raise ValueError(f"missing from SCOWL archive: {name}")
            words.update(member.read().decode("latin-1").split())
    selected = {w for w in words if usable.fullmatch(w)} - blocked
    return sorted(selected, key=lambda w: (len(w), w))


def main():
    parser = argparse.ArgumentParser(description="Generate wordlist.txt from SCOWL.")
    parser.add_argument("--archive", type=Path, help="use a local copy of the SCOWL tarball")
    parser.add_argument("--output", type=Path, default=OUTPUT)
    args = parser.parse_args()

    if args.archive:
        archive = args.archive.read_bytes()
    else:
        with urllib.request.urlopen(SCOWL_URL, timeout=60) as response:
            archive = response.read()
    verify(archive)

    words = build(archive, parse_blocklist(BLOCKLIST.read_text(encoding="utf-8")))
    args.output.write_text("\n".join(words) + "\n", encoding="utf-8", newline="\n")
    print(f"wrote {len(words)} words ({math.log2(len(words)):.2f} bits/word) to {args.output}")


if __name__ == "__main__":
    main()
