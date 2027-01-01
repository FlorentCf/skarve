# Optional Skarve DuckDB C-API Loadable Extension (`skarve.duckdb_extension`)
# Supports BOTH:
#   1. Official DuckDB `extension-ci-tools` build contract (used by duckdb/community-extensions CI)
#   2. Standalone local builds without an `extension-ci-tools` checkout.

.PHONY: all clean clean_all build package test fmt

EXTENSION_NAME=skarve
USE_UNSTABLE_C_API=0
TARGET_DUCKDB_VERSION=v1.5.6

ifneq ($(wildcard extension-ci-tools/makefiles/c_api_extensions/base.Makefile),)
# ---------------------------------------------------------------------------
# Official DuckDB Community Extensions / extension-ci-tools build path
# ---------------------------------------------------------------------------
all: configure debug

include extension-ci-tools/makefiles/c_api_extensions/base.Makefile
include extension-ci-tools/makefiles/c_api_extensions/rust.Makefile

configure: venv platform extension_version

debug: build_extension_library_debug build_extension_with_metadata_debug
release: build_extension_library_release build_extension_with_metadata_release

test: test_debug
test_debug: test_extension_debug
test_release: test_extension_release

clean: clean_build clean_rust
clean_all: clean_configure clean
else
# ---------------------------------------------------------------------------
# Standalone local developer workflow (no extension-ci-tools required)
# ---------------------------------------------------------------------------
CARGO ?= cargo
PYTHON ?= python3
TARGET_DIR ?= target
EXTENSION_VERSION ?= v0.1.0
OUT ?= $(TARGET_DIR)/skarve.duckdb_extension

UNAME_S := $(shell uname -s 2>/dev/null || echo Windows)
ifeq ($(UNAME_S),Darwin)
  LIB_NAME := libskarve.dylib
else ifeq ($(UNAME_S),Linux)
  LIB_NAME := libskarve.so
else
  LIB_NAME := skarve.dll
endif

LIB_PATH := $(TARGET_DIR)/release/$(LIB_NAME)

all: package

build:
	$(CARGO) build --release --manifest-path Cargo.toml --target-dir $(TARGET_DIR)

package: build
	$(PYTHON) scripts/package_extension.py \
		--library "$(LIB_PATH)" \
		--output "$(OUT)" \
		--duckdb-version "$(TARGET_DUCKDB_VERSION)" \
		--extension-version "$(EXTENSION_VERSION)"

test: package
	SKARVE_DUCKDB_EXTENSION="$(abspath $(OUT))" $(PYTHON) -m pytest -q tests/test_extension.py

clean:
	$(CARGO) clean --manifest-path Cargo.toml --target-dir $(TARGET_DIR)
	rm -f "$(OUT)"

clean_all: clean
endif

fmt:
	rustfmt --edition 2024 --check build.rs src/*.rs
