#!/usr/bin/env python3
import os
import subprocess
from io import BytesIO
from pathlib import Path
from zipfile import ZipFile, is_zipfile

stub_intro = b"""
from typing import Callable
"""
python = os.environ.get("PYTHON", ".venv/bin/python3")
stub = os.environ.get("STUB")

if stub is None:
    print("$STUB is None, getting via python")
    stub = subprocess.check_output(
        [python, "-c", "import pyegui; print(pyegui.__file__ + 'i')"],
        text=True,
    ).strip()


print(f"Adding import to stub in {stub}")

if is_zipfile(stub):
    path = stub
    wheel_file = open(path, "rb+")
    wheel_data = wheel_file.read()

    source = BytesIO(wheel_data)
    modified = BytesIO()

    with ZipFile(source, "r") as old, ZipFile(modified, "w") as new:
        for info in old.infolist():
            if info.filename != "pyegui/__init__.pyi":  # skip the old version
                new.writestr(info, old.read(info.filename))
            else:
                new.writestr(info, stub_intro + old.read(info.filename))

    # replace wheel file
    modified_bytes = modified.getvalue()
    wheel_file.write(modified_bytes)

else:
    stub_path = Path(stub)
    tmp_path = Path(f"{stub}.tmp")

    with tmp_path.open("w") as tmp:
        tmp.write(stub_intro.decode("utf-8"))
        tmp.write(stub_path.read_text())

    os.replace(tmp_path, stub_path)
