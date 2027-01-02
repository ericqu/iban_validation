DIST_DIR ?= dist
C_WRAPPER_DIR := iban_validation_c
DIST_C_DIR := $(DIST_DIR)/c
# Major version, in the name of the Linux shared library (see iban_validation_c/build.rs).
C_SOVERSION := $(shell sed -n 's/^version = "\([0-9]*\)\..*/\1/p' Cargo.toml)
DIST_WHL_DIR := $(DIST_DIR)/whl

RUSTFLAGS_NATIVE := -C target-cpu=native -C opt-level=3
RUSTFLAGS_X86_64_V3 := -C target-cpu=x86-64-v3 -C opt-level=3
RUSTFLAGS_APPLE_M1 := -C target-cpu=apple-m1 -C opt-level=3

# OS Specific command
ifeq ($(OS),Windows_NT)
	VENV_DIR := .venv
	VENV_BIN := .venv/Scripts
	RMRF := rm -rf
	MVF := move /Y
else
	VENV_DIR := .venv
	VENV_BIN := .venv/bin
	RMRF := rm -rf
	MVF := mv -f
endif

# Cross-compilation linkers. These are deliberately NOT in .cargo/config.toml: that
# file applies to every build, so pinning a cross-toolchain linker there breaks
# native builds on Linux (CI and contributors), where x86_64-unknown-linux-gnu is
# the host target rather than a cross target. Override if your toolchain differs.
LINUX_X8_LINKER ?= x86_64-unknown-linux-gnu-gcc
WINDOWS_GNU_LINKER ?= x86_64-w64-mingw32-gcc

# Cross-compilation targets
MACOS_AA_TARGETS := aarch64-apple-darwin
MACOS_X8_TARGETS := x86_64-apple-darwin
LINUX_AA_TARGETS := aarch64-unknown-linux-gnu
LINUX_X8_TARGETS := x86_64-unknown-linux-gnu
WINDOWS_TARGETS := x86_64-pc-windows-msvc
PYTHON_VERSIONS := 3.10 3.11 3.12 3.13 3.14

# Create a virtual environment
define create_venv
	$(RMRF) $(VENV_DIR)
	uv venv $(VENV_DIR)
	uv pip install --upgrade --compile-bytecode --no-build -r requirements-python.txt
endef

# Create a virtual environment for a specific platform
define create_venv_py
	$(RMRF) $(VENV_DIR)
	uv venv $(VENV_DIR) --python $(1)
	uv pip install --upgrade --compile-bytecode --no-build -r requirements-python.txt
endef

.PHONY: iban_validation_preprocess
iban_validation_preprocess:
	$(call create_venv)
	$(VENV_BIN)/python iban_validation_preprocess/pre_process_registry.py
	cargo fmt -p iban_validation_rs

# Switches the project to a new registry, from the two files of the SWIFT site. Change the version
# in Cargo.toml first. Prints what changed, for the changelogs; then run `make test`.
#   make update_registry PDF=~/Downloads/iban-registry.pdf TXT=~/Downloads/iban-registry.txt
.PHONY: update_registry
update_registry:
	@test -n "$(PDF)" && test -n "$(TXT)" || { echo "usage: make update_registry PDF=... TXT=..."; exit 1; }
	$(call create_venv)
	$(VENV_BIN)/python iban_validation_preprocess/update_registry.py --pdf "$(PDF)" --txt "$(TXT)"
	cargo fmt -p iban_validation_rs
	$(MAKE) correctness_table

.PHONY: iban_validation_rs_release
iban_validation_rs_release:	iban_validation_preprocess clippy
	cargo build --locked -p iban_validation_rs -r

.PHONY: clean
clean:
	rustup update
	rustup component add llvm-tools-preview
	cargo clean
	$(MAKE) clean_wheels
	$(RMRF) .pytest_cache
	$(RMRF) .venv
	$(RMRF) target
	$(RMRF) $(DIST_DIR)
	$(MAKE) update_version

.PHONY: clean_wheels
clean_wheels:
	@echo "Cleaning wheels, distribution files, and Python extension modules..."
ifeq ($(OS),Windows_NT)
	powershell -Command "Get-ChildItem -Path . -Recurse -Include *.whl,*.tar.gz,*.pyd | Remove-Item -Force"
else
	find . -type f \( -name "*.whl" -o -name "*.tar.gz" -o -name "*.so" \) -delete
endif

.PHONY: iban_validation_wasm
iban_validation_wasm: iban_validation_rs_release
	wasm-pack build iban_validation_wasm --target web --out-dir ../docs/pkg --release --no-gitignore
	cp iban_validation_wasm/index.html docs/
	wasm-pack build iban_validation_wasm --target bundler --release

.PHONY: iban_validation_c
iban_validation_c:
	cargo build --locked -p $(C_WRAPPER_DIR) --release
ifeq ($(shell uname -s),Linux)
	ln -sf lib$(C_WRAPPER_DIR).so target/release/lib$(C_WRAPPER_DIR).so.$(C_SOVERSION)
endif

# Compiles the header and the examples as strict C and C++, then runs the C tests with the
# static library and with a copy of the shared one, to check that it can be moved.
C_TEST_DIR := target/c_test
C_WARNINGS := -Wall -Wextra -Wpedantic -Werror
ifeq ($(shell uname -s),Linux)
C_STATIC_LIBS := -lgcc_s -lutil -lrt -lpthread -lm -ldl -lc
endif

.PHONY: iban_validation_c_test
iban_validation_c_test: iban_validation_c
# the example of the README is examples/example.c
	awk '/^```c$$/ {f=1; next} /^```$$/ {exit} f' $(C_WRAPPER_DIR)/README.md | diff - $(C_WRAPPER_DIR)/examples/example.c
	$(RMRF) $(C_TEST_DIR)
	mkdir -p $(C_TEST_DIR)/lib
	for f in target/release/lib$(C_WRAPPER_DIR).so* target/release/lib$(C_WRAPPER_DIR).dylib; do \
		if [ -e $$f ]; then cp -RP $$f $(C_TEST_DIR)/lib || exit 1; fi; \
	done
	for t in tests example bench; do \
		cc -std=c99 -D_POSIX_C_SOURCE=199309L -Wstrict-prototypes $(C_WARNINGS) $(C_WRAPPER_DIR)/examples/$$t.c \
			target/release/lib$(C_WRAPPER_DIR).a $(C_STATIC_LIBS) -o $(C_TEST_DIR)/$$t || exit 1; \
	done
	c++ -std=c++11 $(C_WARNINGS) $(C_WRAPPER_DIR)/examples/example.cpp \
		target/release/lib$(C_WRAPPER_DIR).a $(C_STATIC_LIBS) -o $(C_TEST_DIR)/example_cpp
	cc -std=c99 $(C_WRAPPER_DIR)/examples/tests.c -L$(C_TEST_DIR)/lib -l$(C_WRAPPER_DIR) \
		-Wl,-rpath,$(CURDIR)/$(C_TEST_DIR)/lib -o $(C_TEST_DIR)/tests_shared
	for t in tests tests_shared example example_cpp; do $(C_TEST_DIR)/$$t > $(C_TEST_DIR)/$$t.log || exit 1; done

.PHONY: iban_validation_cli
iban_validation_cli:
	cargo build --locked -p iban_validation_cli --release

.PHONY: iban_validation_cli_install
iban_validation_cli_install: iban_validation_cli
	cargo install --locked --path iban_validation_cli --force

.PHONY: iban_validation_c_release
iban_validation_c_release: release_check iban_validation_rs_release
	$(call create_venv)
	mkdir -p $(DIST_C_DIR)
# current machine
	cargo build --locked -p $(C_WRAPPER_DIR) --release ;\
	mkdir -p $(DIST_C_DIR) ;\
	cp target/release/lib$(C_WRAPPER_DIR).a $(DIST_C_DIR) ;\
	cp target/release/lib$(C_WRAPPER_DIR).dylib $(DIST_C_DIR) ;\
	cp $(C_WRAPPER_DIR)/include/*.h $(DIST_C_DIR)/ ;
# macos gnu
	rustup target add aarch64-apple-darwin
	RUSTFLAGS="$(RUSTFLAGS_APPLE_M1)" cargo build --locked -p $(C_WRAPPER_DIR) --release --target aarch64-apple-darwin
	mkdir -p $(DIST_C_DIR)/aarch64-apple-darwin
	cp target/aarch64-apple-darwin/release/lib$(C_WRAPPER_DIR).a $(DIST_C_DIR)/aarch64-apple-darwin/
	cp target/aarch64-apple-darwin/release/lib$(C_WRAPPER_DIR).dylib $(DIST_C_DIR)/aarch64-apple-darwin/ || true
	cp $(C_WRAPPER_DIR)/include/*.h $(DIST_C_DIR)/aarch64-apple-darwin/
# linux gnu
	rustup target add x86_64-unknown-linux-gnu
	RUSTFLAGS="$(RUSTFLAGS_X86_64_V3)" CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_LINKER="$(LINUX_X8_LINKER)" cargo build --locked -p $(C_WRAPPER_DIR) --release --target x86_64-unknown-linux-gnu
	mkdir -p $(DIST_C_DIR)/x86_64-unknown-linux-gnu
	cp target/x86_64-unknown-linux-gnu/release/lib$(C_WRAPPER_DIR).a $(DIST_C_DIR)/x86_64-unknown-linux-gnu/
	cp target/x86_64-unknown-linux-gnu/release/lib$(C_WRAPPER_DIR).so $(DIST_C_DIR)/x86_64-unknown-linux-gnu/lib$(C_WRAPPER_DIR).so.$(C_SOVERSION)
	ln -sf lib$(C_WRAPPER_DIR).so.$(C_SOVERSION) $(DIST_C_DIR)/x86_64-unknown-linux-gnu/lib$(C_WRAPPER_DIR).so
	cp $(C_WRAPPER_DIR)/include/*.h $(DIST_C_DIR)/x86_64-unknown-linux-gnu/
# linux arm: zig is the linker, and sets the oldest glibc supported (same as x86_64)
	rustup target add aarch64-unknown-linux-gnu
	PATH="$(abspath $(VENV_BIN)):$$PATH" $(VENV_BIN)/cargo-zigbuild zigbuild --locked -p $(C_WRAPPER_DIR) --release --target aarch64-unknown-linux-gnu.2.28
	mkdir -p $(DIST_C_DIR)/aarch64-unknown-linux-gnu
	cp target/aarch64-unknown-linux-gnu/release/lib$(C_WRAPPER_DIR).a $(DIST_C_DIR)/aarch64-unknown-linux-gnu/
	cp target/aarch64-unknown-linux-gnu/release/lib$(C_WRAPPER_DIR).so $(DIST_C_DIR)/aarch64-unknown-linux-gnu/lib$(C_WRAPPER_DIR).so.$(C_SOVERSION)
	ln -sf lib$(C_WRAPPER_DIR).so.$(C_SOVERSION) $(DIST_C_DIR)/aarch64-unknown-linux-gnu/lib$(C_WRAPPER_DIR).so
	cp $(C_WRAPPER_DIR)/include/*.h $(DIST_C_DIR)/aarch64-unknown-linux-gnu/
# build-windows:
	rustup target add x86_64-pc-windows-gnu
	RUSTFLAGS="$(RUSTFLAGS_X86_64_V3)" CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER="$(WINDOWS_GNU_LINKER)" cargo build --locked -p $(C_WRAPPER_DIR) --release --target x86_64-pc-windows-gnu
	mkdir -p $(DIST_C_DIR)/x86_64-pc-windows-gnu
	cp target/x86_64-pc-windows-gnu/release/lib$(C_WRAPPER_DIR).a $(DIST_C_DIR)/x86_64-pc-windows-gnu/
	cp target/x86_64-pc-windows-gnu/release/$(C_WRAPPER_DIR).dll $(DIST_C_DIR)/x86_64-pc-windows-gnu/
	cp target/x86_64-pc-windows-gnu/release/lib$(C_WRAPPER_DIR).dll.a $(DIST_C_DIR)/x86_64-pc-windows-gnu/
	cp $(C_WRAPPER_DIR)/include/*.h $(DIST_C_DIR)/x86_64-pc-windows-gnu/

.PHONY: iban_validation_c_examples
iban_validation_c_examples: iban_validation_c_release
	cc iban_validation_c/examples/example.c -o iban_validation_c/examples/example_c -liban_validation_c -L./$(DIST_C_DIR) -Wl,-rpath,$(abspath $(DIST_C_DIR))
	cc iban_validation_c/examples/bench.c -o iban_validation_c/examples/bench_c -liban_validation_c -L./$(DIST_C_DIR) -Wl,-rpath,$(abspath $(DIST_C_DIR))
	cc iban_validation_c/examples/tests.c -o iban_validation_c/examples/tests_c -liban_validation_c -L./$(DIST_C_DIR) -Wl,-rpath,$(abspath $(DIST_C_DIR))
	g++ iban_validation_c/examples/example.cpp -o iban_validation_c/examples/example_cpp -liban_validation_c -L./$(DIST_C_DIR) -Wl,-rpath,$(abspath $(DIST_C_DIR))

.PHONY: iban_validation_py
iban_validation_py:
	$(call create_venv)
	$(VENV_BIN)/maturin develop --locked -m iban_validation_py/Cargo.toml

.PHONY: iban_validation_py_release
iban_validation_py_release:	clippy
	$(call create_venv)
	$(VENV_BIN)/maturin develop --locked -m iban_validation_py/Cargo.toml --release

# Polars loads whichever library it finds in the package folder, so remove modules left
# by earlier builds (their file name differs between abi3 and per-version builds).
define clean_polars_module
	$(RMRF) iban_validation_polars/iban_validation_polars/*.so
endef

.PHONY: iban_validation_polars_release
iban_validation_polars_release:	clippy
	$(call create_venv)
	$(call clean_polars_module)
	$(VENV_BIN)/maturin develop --locked -m iban_validation_polars/Cargo.toml --release 

.PHONY: build_iban_validation_py_release
build_iban_validation_py_release:	release_check
	$(call create_venv)
	$(VENV_BIN)/maturin sdist -m iban_validation_py/Cargo.toml --out $(DIST_WHL_DIR)
	$(foreach target,$(MACOS_AA_TARGETS),\
		$(foreach pyver,$(PYTHON_VERSIONS),\
			$(call create_venv_py, $(pyver)) ;\
			RUSTFLAGS="$(RUSTFLAGS_APPLE_M1)" $(VENV_BIN)/uv run --python $(pyver) python -m maturin build --locked -m iban_validation_py/Cargo.toml --release --strip --target $(target) --out $(DIST_WHL_DIR) ;\
		)\
	)
	$(foreach target,$(MACOS_X8_TARGETS),\
		$(foreach pyver,$(PYTHON_VERSIONS),\
			$(call create_venv_py, $(pyver)) ;\
			RUSTFLAGS="$(RUSTFLAGS_X86_64_V3)" $(VENV_BIN)/uv run --python $(pyver) python -m maturin build --locked -m iban_validation_py/Cargo.toml --release --strip --target $(target) --out $(DIST_WHL_DIR) ;\
		)\
	)
	$(foreach target,$(LINUX_AA_TARGETS),\
		$(foreach pyver,$(PYTHON_VERSIONS),\
			$(call create_venv_py, $(pyver)) ;\
			$(VENV_BIN)/uv run --python $(pyver) python -m maturin build --locked -m iban_validation_py/Cargo.toml --release -i python$(pyver) --strip --target $(target) --manylinux 2014 --zig --out $(DIST_WHL_DIR) ;\
		)\
	)
	$(foreach target,$(LINUX_X8_TARGETS),\
		$(foreach pyver,$(PYTHON_VERSIONS),\
			$(call create_venv_py, $(pyver)) ;\
			RUSTFLAGS="$(RUSTFLAGS_X86_64_V3)" $(VENV_BIN)/uv run --python $(pyver) python -m maturin build --locked -m iban_validation_py/Cargo.toml --release -i python$(pyver) --strip --target $(target) --manylinux 2014 --zig --out $(DIST_WHL_DIR) ;\
		)\
	)
	$(foreach target,$(WINDOWS_TARGETS),\
		$(foreach pyver,$(PYTHON_VERSIONS),\
			$(call create_venv_py, $(pyver)) ;\
			RUSTFLAGS="$(RUSTFLAGS_X86_64_V3)" $(VENV_BIN)/uv run --python $(pyver) python -m maturin build --locked -m iban_validation_py/Cargo.toml --release -i python$(pyver) --strip --target $(target) --out $(DIST_WHL_DIR) ;\
		)\
	)

# One abi3 wheel per platform, valid for every Python >= 3.10 (see the pyo3 features in
# iban_validation_polars/Cargo.toml). iban_validation_py keeps one wheel per Python
# version: abi3 makes its IbanValidation constructor measurably slower.
POLARS_ABI3_PYTHON := 3.10
# Through `uv run`, which activates the venv: --zig needs the ziglang package installed
# there, and calling $(VENV_BIN)/maturin directly does not find it.
POLARS_WHEEL = $(VENV_BIN)/uv run --python $(POLARS_ABI3_PYTHON) python -m maturin build --locked -m iban_validation_polars/Cargo.toml --release --strip --out $(DIST_WHL_DIR)

.PHONY: build_iban_validation_polars_release
build_iban_validation_polars_release:	release_check
ifeq ($(OS),Windows_NT)
	powershell -Command "Remove-Item -Path iban_validation_polars\*.pyd -Force"
endif
	$(call create_venv_py, $(POLARS_ABI3_PYTHON))
	$(VENV_BIN)/maturin sdist -m iban_validation_polars/Cargo.toml --out $(DIST_WHL_DIR)
	RUSTFLAGS="$(RUSTFLAGS_APPLE_M1)" $(POLARS_WHEEL) --target $(MACOS_AA_TARGETS)
	RUSTFLAGS="$(RUSTFLAGS_X86_64_V3)" $(POLARS_WHEEL) --target $(MACOS_X8_TARGETS)
	RUSTFLAGS="$(RUSTFLAGS_X86_64_V3)" $(POLARS_WHEEL) -i python$(POLARS_ABI3_PYTHON) --target $(LINUX_X8_TARGETS) --manylinux 2014 --zig
	$(POLARS_WHEEL) -i python$(POLARS_ABI3_PYTHON) --target $(LINUX_AA_TARGETS) --manylinux 2014 --zig
	RUSTFLAGS="$(RUSTFLAGS_X86_64_V3)" $(POLARS_WHEEL) -i python$(POLARS_ABI3_PYTHON) --target $(WINDOWS_TARGETS)

.PHONY: publish_iban_validation_rs
publish_iban_validation_rs: release_check
	cargo about generate about.hbs > THIRD_PARTY_LICENCES.html
	cargo doc
	cargo publish --locked -p iban_validation_rs 
	cargo publish --locked -p iban_validation_cli

.PHONY: test
test:	clippy iban_validation_preprocess iban_validation_wasm
	RUSTFLAGS="$(RUSTFLAGS_NATIVE)" cargo test --locked
	RUSTFLAGS="$(RUSTFLAGS_NATIVE)" cargo test --locked -p iban_validation_rs --features non_registry
	RUSTFLAGS="$(RUSTFLAGS_NATIVE)" cargo test --locked -p iban_validation_rs --all-features
	RUSTFLAGS="$(RUSTFLAGS_NATIVE)" cargo test --locked -p iban_validation_c
	RUSTFLAGS="$(RUSTFLAGS_NATIVE)" cargo test --locked -p iban_validation_cli
	cargo test --locked -p iban_validation_rs-fuzz
	$(MAKE) iban_validation_c_test
	$(call create_venv)
	$(call clean_polars_module)
	RUSTFLAGS="$(RUSTFLAGS_NATIVE)"  $(VENV_BIN)/maturin develop --locked -m iban_validation_polars/Cargo.toml
	RUSTFLAGS="$(RUSTFLAGS_NATIVE)"  $(VENV_BIN)/maturin develop --locked -m iban_validation_py/Cargo.toml
	$(VENV_BIN)/pytest --ignore=iban_validation_bench_py

# Python polars compatibility check for the polars plugin.
# The plugin is compiled against one version of the polars Rust crate, but it runs
# inside whichever Python polars the user installs: that polars executes the query
# (joins, group-bys, streaming, out-of-core...) and only hands the IBAN column to the
# plugin across the plugin interface. So compatibility is about that interface, and
# it is checked by building the wheel once, then installing it with one Python polars
# release at a time in a throw-away uv environment and running the plugin tests.
# Versions tested by default: the minimum declared in iban_validation_polars/pyproject.toml
# (polars>=X) plus the latest patch of every later minor release on PyPI.
# The versions that pass are written into iban_validation_polars/README.md between the
# polars-compat markers; failures (with their error) are only printed, and make exits 1.
#   make polars_compat POLARS_VERSIONS="1.25.0 2.2.0"   # explicit list
#   make polars_compat POLARS_PRE=1                     # also the newest pre-release
COMPAT_DIR := $(DIST_DIR)/polars_compat
POLARS_VERSIONS ?=
POLARS_PRE ?=

.PHONY: polars_compat
polars_compat:
	$(RMRF) $(COMPAT_DIR)
	$(VENV_BIN)/maturin build --locked -m iban_validation_polars/Cargo.toml --release --out $(COMPAT_DIR)
	$(VENV_BIN)/python iban_validation_polars/scripts/polars_compat.py --wheel-dir $(COMPAT_DIR) \
		--readme iban_validation_polars/README.md \
		$(if $(POLARS_VERSIONS),--versions $(POLARS_VERSIONS)) $(if $(POLARS_PRE),--pre)

# Rust, C, CLI, Python and Polars suites merged into target/llvm-cov/html (needs a recent
# cargo-llvm-cov, 0.9 or later). Everything is built and installed under $(COV_DIR), so that
# no instrumented module ends up in $(VENV_DIR) or in the package folders.
# Code linked into several test binaries can be under-counted in the merged report, and the
# `const fn` that build the lookup tables of iban_validation_rs always show as missed: they
# only run at compile time.
COV_DIR := $(CURDIR)/target/coverage
COV_BIN := $(COV_DIR)/venv/$(notdir $(VENV_BIN))
COV_WHEEL = $(COV_BIN)/maturin build --locked -i $(COV_BIN)/python --out $(COV_DIR)/whl

.PHONY: coverage
coverage:
	$(RMRF) $(COV_DIR)/venv $(COV_DIR)/whl
	uv venv $(COV_DIR)/venv
	uv pip install --python $(COV_BIN)/python --no-build -r requirements-python.txt
	set -e; export CARGO_TARGET_DIR="$(COV_DIR)/target"; eval "$$(cargo llvm-cov show-env --sh)"; \
	cargo llvm-cov clean --workspace; \
	cargo test --locked -p iban_validation_rs; \
	cargo test --locked -p iban_validation_rs --features non_registry; \
	cargo test --locked -p iban_validation_c; \
	cargo test --locked -p iban_validation_cli; \
	cargo test --locked -p iban_validation_rs-fuzz; \
	$(COV_WHEEL) -m iban_validation_py/Cargo.toml; \
	$(COV_WHEEL) -m iban_validation_polars/Cargo.toml; \
	uv pip install --python $(COV_BIN)/python --no-deps $(COV_DIR)/whl/*.whl; \
	$(COV_BIN)/pytest --ignore=iban_validation_bench_py; \
	cargo llvm-cov report --html --output-dir target/llvm-cov; \
	cargo llvm-cov report --summary-only --show-missing-lines

# The only target that changes dependency versions: run it on purpose, then test and
# commit Cargo.lock.
.PHONY: update_deps
update_deps:
	cargo update

# After changing `version` in Cargo.toml: copies it to the dependency of the CLI on the core
# (crates.io requires one, and cargo cannot take it from the workspace) and to Cargo.lock.
# Changes nothing when they are up to date. `clippy` runs it first, and so do `test` and the
# release targets.
.PHONY: update_version
update_version:
	@version=$$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml) && test -n "$$version" && \
	if ! grep -qF "version = \"=$$version\"" iban_validation_cli/Cargo.toml; then \
		echo "iban_validation_cli: now depends on iban_validation_rs =$$version"; \
		sed "s/^\(iban_validation_rs = .*version = \"=\)[^\"]*/\1$$version/" iban_validation_cli/Cargo.toml > iban_validation_cli/Cargo.toml.tmp && \
		mv iban_validation_cli/Cargo.toml.tmp iban_validation_cli/Cargo.toml; \
	fi
	@cargo metadata --locked --format-version 1 > /dev/null 2>&1 || cargo update --workspace

.PHONY: clippy
clippy: update_version
	cargo fmt -p iban_validation_rs
	cargo fmt -p iban_validation_c
	cargo fmt -p iban_validation_cli
	cargo fmt -p iban_validation_py
	cargo fmt -p iban_validation_polars
	cargo fmt -p iban_validation_bench_rs
	cargo clippy --locked -p iban_validation_rs
	cargo clippy --locked -p iban_validation_c
	cargo clippy --locked -p iban_validation_cli
	cargo clippy --locked -p iban_validation_py
	cargo clippy --locked -p iban_validation_polars
	cargo clippy --locked -p iban_validation_bench_rs

# only manual when local dist is filled with the artifacts
.PHONY: publishing_pipy
publishing_pipy:
	$(VENV_BIN)/python3 -m twine upload $(DIST_WHL_DIR)/* --verbose

# only manual when local dist is filled with the artifacts
.PHONY: publishing_testpipy
publishing_testpipy:
	$(VENV_BIN)/python3 -m twine upload --repository-url https://test.pypi.org/legacy/ $(DIST_WHL_DIR)/* --verbose

# Writes the table of wrong answers of each crate in iban_validation_bench_rs/README.md.
# The filter matches no benchmark, so that nothing is timed.
.PHONY: correctness_table
correctness_table:
	UPDATE_README=1 cargo bench --locked -p iban_validation_bench_rs --bench bench_corpus -- '^none$$'

# to execute the bench against other libraries
.PHONY: iban_validation_bench_rs
iban_validation_bench_rs: iban_validation_rs_release
	RUSTFLAGS="$(RUSTFLAGS_NATIVE)" cargo bench --locked -p iban_validation_bench_rs
	$(RMRF) iban_validation_bench_rs/criterion
	$(MVF) target/criterion iban_validation_bench_rs/criterion

# Fuzzing: needs nightly, cargo-fuzz, and a clang with libFuzzer (brew llvm). See fuzz/README.md.
#   make fuzz FUZZ_TIME=600                    # all targets, seconds each
#   make fuzz_rust FUZZ_TARGET=c_ffi FUZZ_ARGS="-fork=8"
# Crashes go to fuzz/artifacts/<target>/; once fixed, move them to fuzz/regressions/<target>/.
FUZZ_TIME ?= 30
FUZZ_TARGET ?= rust_api c_ffi
FUZZ_ARGS ?=
FUZZ_MAX_LEN ?= 128
FUZZ_EXAMPLES := iban_validation_rs/data/IBAN Examples.txt
FUZZ_HOST := $(shell rustc -vV 2>/dev/null | sed -n 's/^host: //p')
FUZZ_CLANG ?= $(firstword $(wildcard /opt/homebrew/opt/llvm/bin/clang /usr/local/opt/llvm/bin/clang) clang)
FUZZ_C_DIR := target/fuzz_c
# Same instrumentation as cargo-fuzz, so libFuzzer sees coverage inside the Rust staticlib.
FUZZ_C_RUSTFLAGS := -Zsanitizer=address -Cdebug-assertions -Coverflow-checks \
	-Cpasses=sancov-module -Cllvm-args=-sanitizer-coverage-level=4 \
	-Cllvm-args=-sanitizer-coverage-inline-8bit-counters \
	-Cllvm-args=-sanitizer-coverage-pc-table -Cllvm-args=-sanitizer-coverage-trace-compares

.PHONY: fuzz
fuzz: fuzz_rust fuzz_c

.PHONY: fuzz_seed
fuzz_seed:
	@for t in rust_api c_ffi c_harness; do \
		mkdir -p fuzz/corpus/$$t fuzz/regressions/$$t; \
		tail -n +2 "$(FUZZ_EXAMPLES)" | tr -d '\r' | while read -r iban; do \
			[ -n "$$iban" ] && printf '%s' "$$iban" > fuzz/corpus/$$t/seed_$$iban; \
		done; \
	done

.PHONY: fuzz_rust
fuzz_rust: fuzz_seed
	@for t in $(FUZZ_TARGET); do \
		echo "== fuzzing $$t for $(FUZZ_TIME)s"; \
		cargo +nightly fuzz run --debug-assertions $$t fuzz/corpus/$$t fuzz/regressions/$$t -- \
			-max_total_time=$(FUZZ_TIME) -max_len=$(FUZZ_MAX_LEN) $(FUZZ_ARGS) || exit 1; \
	done

.PHONY: fuzz_c_build
fuzz_c_build:
	RUSTFLAGS="$(FUZZ_C_RUSTFLAGS)" cargo +nightly build -p iban_validation_c --release \
		--target $(FUZZ_HOST) --target-dir $(FUZZ_C_DIR)
	$(FUZZ_CLANG) -g -O1 -fsanitize=fuzzer,address -I $(C_WRAPPER_DIR)/include \
		fuzz/c/fuzz_c_api.c $(FUZZ_C_DIR)/$(FUZZ_HOST)/release/lib$(C_WRAPPER_DIR).a \
		-o $(FUZZ_C_DIR)/c_harness

.PHONY: fuzz_c
fuzz_c: fuzz_seed fuzz_c_build
	@echo "== fuzzing c_harness for $(FUZZ_TIME)s"
	mkdir -p fuzz/artifacts/c_harness
	$(FUZZ_C_DIR)/c_harness fuzz/corpus/c_harness fuzz/regressions/c_harness \
		-artifact_prefix=fuzz/artifacts/c_harness/ \
		-max_total_time=$(FUZZ_TIME) -max_len=$(FUZZ_MAX_LEN) $(FUZZ_ARGS)

# Stable, no fuzzing: replays seeds and past crashes (part of `make test`).
.PHONY: fuzz_regress
fuzz_regress:
	cargo test --locked -p iban_validation_rs-fuzz

.PHONY: fuzz_cmin
fuzz_cmin:
	@for t in rust_api c_ffi; do cargo +nightly fuzz cmin $$t fuzz/corpus/$$t || exit 1; done

.PHONY: fuzz_coverage
fuzz_coverage:
	@for t in $(FUZZ_TARGET); do cargo +nightly fuzz coverage $$t fuzz/corpus/$$t || exit 1; done

# Gate for the all-platform release builds: tests and fuzzing must pass first.
.PHONY: release_check
release_check: test fuzz
