# OS Specific command
ifeq ($(OS),Windows_NT)
	VENV_DIR := .venv
	VENV_BIN := .venv/Scripts
	RMRF := rm -rf
else
	VENV_DIR := .venv
	VENV_BIN := .venv/bin
	RMRF := rm -rf
endif

# Always this directory's venv: uv otherwise prefers an activated one, such as the .venv at the
# root of the repository, and would install into it and measure with its Python version.
export VIRTUAL_ENV := $(CURDIR)/$(VENV_DIR)

define create_venv
	$(RMRF) $(VENV_DIR)
	uv venv $(VENV_DIR)
	uv pip install --upgrade --compile-bytecode --no-build -r py_requirements.txt
endef

# The two packages measured are built from this repository, in release mode, not taken
# from PyPI. --reinstall-package also ignores uv's cache, which does not notice changes in
# the Rust sources. Same CPU flags as the wheels published for this machine's platform.
ifeq ($(shell uname -sm),Darwin arm64)
	LOCAL_RUSTFLAGS := -C target-cpu=apple-m1 -C opt-level=3
else ifeq ($(shell uname -m),x86_64)
	LOCAL_RUSTFLAGS := -C target-cpu=x86-64-v3 -C opt-level=3
endif

define install_local
	RUSTFLAGS="$(LOCAL_RUSTFLAGS)" uv pip install --compile-bytecode \
		--reinstall-package iban_validation_py --reinstall-package iban_validation_polars \
		../iban_validation_py ../iban_validation_polars
	uv pip list | grep -i -E "iban|polars|schwifty|stdnum|pandas"
endef

.PHONY: prep_py_benches
prep_py_benches:
	$(call create_venv)
	$(call install_local)
	mkdir -p data
	uv run gen_testfile.py

# Rebuilds the local packages first, so the numbers are always those of the current code.
.PHONY: test_iban_validation_py
test_iban_validation_py:
	$(call install_local)
	uv run pytest --benchmark-only --benchmark-group-by=group 