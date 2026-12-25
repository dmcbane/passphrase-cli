"""Run with: python3 -m unittest discover -s scripts/wordlist"""

import hashlib
import io
import tarfile
import unittest
from unittest import mock

import build_wordlist as bw


def make_archive(files):
    buf = io.BytesIO()
    with tarfile.open(fileobj=buf, mode="w:gz") as tar:
        for name, text in files.items():
            data = text.encode("latin-1")
            info = tarfile.TarInfo(name)
            info.size = len(data)
            tar.addfile(info, io.BytesIO(data))
    return buf.getvalue()


def full_archive(**overrides):
    files = {name: "" for name in bw.source_files()}
    first, second = bw.source_files()[:2]
    files[first] = "zebra\nglass\nit's\ncaf\xe9\nox\nParis\nass\n"
    files[second] = "glass\napple\nabcdefghijkl\nabcdefghijklm\n"
    files.update(overrides)
    return make_archive(files)


class BuildTest(unittest.TestCase):
    def test_filters_dedupes_and_sorts(self):
        words = bw.build(full_archive(), blocked={"ass"})
        self.assertEqual(words, ["apple", "glass", "zebra", "abcdefghijkl"])

    def test_missing_source_file_is_an_error(self):
        files = {name: "word\n" for name in bw.source_files()[1:]}
        with self.assertRaisesRegex(ValueError, "missing"):
            bw.build(make_archive(files), blocked=set())

    def test_checksum_mismatch_is_an_error(self):
        with self.assertRaisesRegex(ValueError, "sha256"):
            bw.verify(b"not scowl")

    def test_checksum_match_is_accepted(self):
        with mock.patch.object(bw, "SCOWL_SHA256", hashlib.sha256(b"x").hexdigest()):
            bw.verify(b"x")

    def test_blocklist_ignores_comments_and_blanks(self):
        self.assertEqual(bw.parse_blocklist("# note\n\nfoo\nbar\n"), {"foo", "bar"})


if __name__ == "__main__":
    unittest.main()
