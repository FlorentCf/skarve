# Optional Skarve DuckDB C-API Loadable Extension (`skarve.duckdb_extension`)
# Builds a zero-GDAL, zero-C++, zero-CMake loadable extension targeting DuckDB
# C Extension API v1.5.6 (compatible with DuckDB 1.5.6 and 2.0.x).

CARGO ?= cargo
PYTHON ?= python3
TARGET_DIR ?= target
OUT ?= $(TARGET_DIR)/skarve.duckdb_extension
DUCKDB_C_API_VERSION ?= v1.5.6
EXTENSION_VERSION ?= v0.1.0

UNAME_S := $(shell uname -s 2>/dev/null || echo Windows)
ifeq ($(UNAME_S),Darwin)
  LIB_NAME := libskarve_duckdb.dylib
else ifeq ($(UNAME_S),Linux)
  LIB_NAME := libskarve_duckdb.so
else
  LIB_NAME := skarve_duckdb.dll
endif

LIB_PATH := $(TARGET_DIR)/release/$(LIB_NAME)

.PHONY: all build package test fmt clean

all: package

build:
	$(CARGO) build --release --manifest-path Cargo.toml --target-dir $(TARGET_DIR)

package: build
	$(PYTHON) scripts/package_extension.py \
		--library "$(LIB_PATH)" \
		--output "$(OUT)" \
		--duckdb-version "$(DUCKDB_C_API_VERSION)" \
		--extension-version "$(EXTENSION_VERSION)"

test: package
	SKARVE_DUCKDB_EXTENSION="$(abspath $(OUT))" $(PYTHON) -m pytest -q tests/test_extension.py

fmt:
	rustfmt --edition 2024 --check build.rs src/*.rs

clean:
	$(CARGO) clean --manifest-path Cargo.toml --target-dir $(TARGET_DIR)
	rm -f "$(OUT)"
