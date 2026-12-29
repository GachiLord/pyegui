#!/usr/bin/env python3
import base64
import csv
import hashlib
import os
import subprocess
from io import BytesIO, StringIO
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
    stub_name = "pyegui/__init__.pyi"
    wheel_path = Path(stub)

    with ZipFile(wheel_path, "r") as old:
        names = old.namelist()
        record_names = [
            name for name in names
            if name.endswith(".dist-info/RECORD")
        ]
        if len(record_names) != 1:
            raise RuntimeError(f"Expected one .dist-info/RECORD, found {record_names}")

        record_name = record_names[0]
        updated_stub = stub_intro + old.read(stub_name)

        digest = base64.urlsafe_b64encode(
            hashlib.sha256(updated_stub).digest()
        ).rstrip(b"=").decode("ascii")
        stub_record = [stub_name, f"sha256={digest}", str(len(updated_stub))]

        record_text = old.read(record_name).decode("utf-8")
        rows = list(csv.reader(StringIO(record_text)))
        found = False
        for row in rows:
            if row and row[0] == stub_name:
                row[:] = stub_record
                found = True
                break
        if not found:
            rows.append(stub_record)

        output = BytesIO()
        with ZipFile(output, "w") as new:
            for info in old.infolist():
                if info.filename == stub_name:
                    new.writestr(info, updated_stub)
                elif info.filename == record_name:
                    record_output = StringIO(newline="")
                    writer = csv.writer(record_output, lineterminator="\n")
                    writer.writerows(rows)
                    new.writestr(info, record_output.getvalue().encode("utf-8"))
                else:
                    new.writestr(info, old.read(info.filename))

    with wheel_path.open("wb") as wheel_file:
        wheel_file.write(output.getvalue())

else:
    stub_path = Path(stub)
    tmp_path = Path(f"{stub}.tmp")

    with tmp_path.open("w", encoding="utf-8") as tmp:
        tmp.write(stub_intro.decode("utf-8"))
        tmp.write(stub_path.read_text(encoding="utf-8"))

    os.replace(tmp_path, stub_path)

