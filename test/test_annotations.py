from __future__ import annotations

import re
import unittest
from pathlib import Path

import pyegui


class AnnotationTests(unittest.TestCase):
    def test_no_update_callback_typed_as_any(self) -> None:
        stub_path = Path(pyegui.__file__).with_name("__init__.pyi")
        self.assertTrue(stub_path.exists(), f"Stub file not found: {stub_path}")

        content = stub_path.read_text(encoding="utf-8")
        pattern = re.compile(r"\bupdate_fun(?:c)?\s*:\s*Any\b")
        matches = []
        for line_number, line in enumerate(content.splitlines(), start=1):
            if pattern.search(line):
                matches.append(f"{line_number}: {line.strip()}")

        self.assertEqual(
            matches,
            [],
            "Found update callback parameters annotated as Any in pyegui stub:\n"
            + "\n".join(matches),
        )
