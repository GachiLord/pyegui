PYTHON := .venv/bin/python3

build:
	rm -rf target/wheels/*
	.venv/bin/maturin build --release --target x86_64-pc-windows-gnu
	docker run --rm -v $(PWD):/io ghcr.io/pyo3/maturin build --release --sdist
build-manylinux:
	docker run --entrypoint cargo --rm -v $(PWD):/io ghcr.io/pyo3/maturin build --release 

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
	.venv/bin/maturin develop --generate-stubs
	# prepend the import to the generated stub
	sh scripts/add_stub_import.sh

develop-release:
	.venv/bin/maturin develop --release --generate-stubs

venv:
	python3 -m venv .venv
	.venv/bin/pip install mypy>=2.5
	.venv/bin/pip install ty>=1.5
	.venv/bin/pip install maturin
	.venv/bin/pip install sphinx sphinx-rtd-theme

