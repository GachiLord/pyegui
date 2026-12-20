#!/bin/sh
set -eu

python="${PYTHON:-.venv/bin/python3}"
stub="$("$python" -c 'import pyegui; print(pyegui.__file__ + "i")')"
tmp="${stub}.tmp"

printf 'Adding import to stub in %s\n' $stub

{
    printf '%s\n' 'from typing import Callable'
    cat "$stub"
} > "$tmp"

mv "$tmp" "$stub"
