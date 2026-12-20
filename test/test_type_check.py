from __future__ import annotations

import subprocess
import sys
import os
import unittest
from pathlib import Path

REPO_ROOT = Path(__file__).resolve().parents[1]
TARGETS = ["examples", "guides", "type_check_tests"]
NEGATIVE_TARGETS = ["type_check_tests_negative"]


class TypeCheckTests(unittest.TestCase):
    def run_checker(self, checker: str, args: list[str], target: str) -> None:
        result = subprocess.run(
            [sys.executable, *args, target],
            cwd=REPO_ROOT,
            capture_output=True,
            text=True,
            check=False,
        )

        self.assertEqual(
            result.returncode,
            0,
            f"{checker} found issues in the {target} folder.\n"
            f"stdout:\n{result.stdout}\n"
            f"stderr:\n{result.stderr}",
        )

    def test_mypy(self) -> None:
        for target in TARGETS:
            with self.subTest(target=target):
                self.run_checker(
                    "mypy",
                    ["-m", "mypy", "--no-incremental"],
                    target,
                )

    def test_mypy_strict(self) -> None:
        for target in TARGETS:
            with self.subTest(target=target):
                self.run_checker(
                    "mypy",
                    ["-m", "mypy", "--no-incremental", "--strict"],
                    target,
                )

    def test_ty(self) -> None:
        for target in TARGETS:
            with self.subTest(target=target):
                self.run_checker(
                    "ty",
                    ["-m", "ty", "check", "--python", sys.executable],
                    target,
                )

    def test_ty_error_on_warning(self) -> None:
        for target in TARGETS:
            with self.subTest(target=target):
                self.run_checker(
                    "ty",
                    ["-m", "ty", "check", "--error-on-warning", "--python", sys.executable],
                    target,
                )



class TypeCheckTestsNegative(unittest.TestCase):
    def run_checker(self, checker: str, args: list[str], target: str) -> None:
        result = subprocess.run(
            [sys.executable, *args, target],
            cwd=REPO_ROOT,
            capture_output=True,
            text=True,
            check=False,
        )

        self.assertNotEqual(
            result.returncode,
            0,
            f"{checker} found issues in the {target} folder.\n"
            f"stdout:\n{result.stdout}\n"
            f"stderr:\n{result.stderr}",
        )

    def test_mypy(self) -> None:
        for target in NEGATIVE_TARGETS:
            for file in os.listdir(target):
                with self.subTest(target=target):
                    self.run_checker(
                        "mypy",
                        ["-m", "mypy", "--no-incremental"],
                        os.path.join(target, file),
                    )

    def test_mypy_strict(self) -> None:
        for target in NEGATIVE_TARGETS:
            for file in os.listdir(target):
                with self.subTest(target=target):
                    self.run_checker(
                        "mypy",
                        ["-m", "mypy", "--no-incremental", "--strict"],
                        os.path.join(target, file),
                    )

    def test_ty(self) -> None:
        for target in NEGATIVE_TARGETS:
            for file in os.listdir(target):
                with self.subTest(target=target):
                    self.run_checker(
                        "ty",
                        ["-m", "ty", "check", "--python", sys.executable],
                        os.path.join(target, file),
                    )

    def test_ty_error_on_warning(self) -> None:
        for target in NEGATIVE_TARGETS:
            for file in os.listdir(target):
                with self.subTest(target=target):
                    self.run_checker(
                        "ty",
                        ["-m", "ty", "check", "--error-on-warning", "--python", sys.executable],
                        os.path.join(target, file),
                    )

