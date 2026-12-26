PYTHON := .venv/bin/python3
MATURIN := .venv/bin/maturin

build:
	rm -rf target/wheels/*
	$(MATURIN) build --release --generate-stubs
	STUB="$$(find target/wheels -maxdepth 1 -name '*.whl' -print -quit)" $(PYTHON) scripts/add_stub_import.py

upload:
	$(PYTHON) -m twine upload --verbose target/wheels/*

upload-test:
	$(PYTHON) -m twine upload --verbose --repository testpypi target/wheels/*

python:
	$(PYTHON)

debug:
	$(PYTHON) debug.py

.PHONY: test
test: develop
	$(PYTHON) -m test

doc: develop
	.venv/bin/sphinx-apidoc ./docs/ -o ./docs/_build
	.venv/bin/sphinx-build -v ./docs/ ./docs/_build

develop:
	# build package
	$(MATURIN) develop --generate-stubs
	# prepend the import to the generated stub
	$(PYTHON) scripts/add_stub_import.py

develop-release:
	.venv/bin/maturin develop --release --generate-stubs

venv:
	python3 -m venv .venv
	.venv/bin/pip install mypy>=2.5
	.venv/bin/pip install ty>=1.5
	.venv/bin/pip install maturin
	.venv/bin/pip install sphinx sphinx-rtd-theme

