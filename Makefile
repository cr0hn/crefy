SHELL := /bin/sh
.DEFAULT_GOAL := help

CARGO ?= cargo
PYTHON ?= python3
GH ?= gh
RUSTUP ?= rustup
CARGO_ZIGBUILD ?= $(CARGO) zigbuild
CARGO_ZIGBUILD_VERSION ?= 0.24.1
CARGO_XWIN_VERSION ?= 0.24.2
ZIGBUILD_GLIBC ?= 2.17
VERSION ?= $(shell sed -n 's/^version = "\([^"]*\)"/\1/p' Cargo.toml | head -n 1)
TAG := v$(VERSION)
DIST_DIR ?= dist/release
WINDOWS_BUILDER ?= $(CARGO) xwin
TAP_REPOSITORY ?= cr0hn/homebrew-tap
TAP_NAME ?= cr0hn/tap

MAC_TARGETS := aarch64-apple-darwin x86_64-apple-darwin
LINUX_TARGETS := x86_64-unknown-linux-gnu aarch64-unknown-linux-gnu
WINDOWS_TARGETS := x86_64-pc-windows-msvc
RELEASE_TARGETS := $(MAC_TARGETS) $(LINUX_TARGETS) $(WINDOWS_TARGETS)

.PHONY: help fmt fmt-check test clippy kani version-check version-bump check build release-tooling release-build release-build-matrix \
	package package-all release-assets release-verify homebrew-formula homebrew-audit \
	release publish-release publish-tap benchmark benchmark-compare clean

help: ## Show available commands
	@awk 'BEGIN {FS = ":.*##"} /^[a-zA-Z0-9_-]+:.*##/ {printf "%-24s %s\n", $$1, $$2}' $(MAKEFILE_LIST)

fmt: ## Format Rust source
	$(CARGO) fmt --all

fmt-check: ## Check Rust formatting
	$(CARGO) fmt --all -- --check

test: ## Run the Rust test suite
	$(CARGO) test --locked

clippy: ## Run Clippy with warnings denied
	$(CARGO) clippy --locked --all-targets -- -D warnings

kani: ## Run bounded Kani proofs (requires cargo-kani)
	$(CARGO) kani

version-check: ## Check Cargo.toml and Cargo.lock versions match
	$(PYTHON) scripts/set-version.py --check

version-bump: ## Update Cargo.toml and Cargo.lock; set VERSION=x.y.z
	@test "$(VERSION)" != "" || { echo "Set VERSION=x.y.z" >&2; exit 2; }
	$(PYTHON) scripts/set-version.py "$(VERSION)"

check: fmt-check test clippy version-check ## Run formatting, tests, Clippy, and manifest consistency

build: ## Build the current host in debug mode
	$(CARGO) build --locked

release-tooling: ## Install the Rust helpers used by the release build matrix
	$(CARGO) install cargo-zigbuild --version $(CARGO_ZIGBUILD_VERSION) --locked
	$(CARGO) install cargo-xwin --version $(CARGO_XWIN_VERSION) --locked

release-build: ## Build one target; set TARGET and optionally BUILDER
	@test -n "$(TARGET)" || { echo "Set TARGET=<Rust target triple>" >&2; exit 2; }
	$(if $(BUILDER),$(BUILDER),$(CARGO)) build --locked --release --target $(TARGET)

release-build-matrix: ## Build macOS, Linux, and Windows release targets
	$(RUSTUP) target add $(MAC_TARGETS) $(LINUX_TARGETS) x86_64-pc-windows-msvc
	$(CARGO) build --locked --release --target aarch64-apple-darwin
	$(CARGO) build --locked --release --target x86_64-apple-darwin
	$(CARGO_ZIGBUILD) --locked --release --target x86_64-unknown-linux-gnu.$(ZIGBUILD_GLIBC)
	$(CARGO_ZIGBUILD) --locked --release --target aarch64-unknown-linux-gnu.$(ZIGBUILD_GLIBC)
	$(WINDOWS_BUILDER) build --locked --release --target x86_64-pc-windows-msvc

package: ## Package one previously built target; set TARGET
	@test -n "$(TARGET)" || { echo "Set TARGET=<Rust target triple>" >&2; exit 2; }
	$(PYTHON) scripts/package-release.py --target $(TARGET) --output $(DIST_DIR)

package-all: ## Package all previously built targets and write SHA-256 sums
	@set -e; for target in $(RELEASE_TARGETS); do \
		$(PYTHON) scripts/package-release.py --target $$target --output $(DIST_DIR); \
	done
	$(PYTHON) scripts/package-release.py --checksums --output $(DIST_DIR)

release-assets: check ## Build, package, and verify all release targets
	$(MAKE) release-build-matrix
	$(MAKE) package-all
	$(MAKE) release-verify

release-verify: ## Verify archive contents and SHA-256 checksums
	$(PYTHON) scripts/package-release.py --verify --output $(DIST_DIR)

homebrew-formula: ## Generate Formula/crefy.rb using the packaged macOS assets
	$(PYTHON) scripts/package-release.py --formula Formula/crefy.rb --output $(DIST_DIR)

homebrew-audit: ## Run Homebrew style and formula audits (after publishing the tap formula)
	brew style Formula/crefy.rb
	brew tap $(TAP_NAME)
	brew audit --strict --new $(TAP_NAME)/crefy

release: ## Build, package, and verify all assets, then generate the Homebrew formula
	$(MAKE) release-assets
	$(MAKE) homebrew-formula
	@echo "Review dist/release and Formula/crefy.rb, commit the version and formula, then run 'make publish-release' and 'make publish-tap'."

publish-release: release-verify homebrew-formula ## Tag the committed version and publish its GitHub Release
	@test "$(VERSION)" != "" || { echo "Could not read VERSION from Cargo.toml" >&2; exit 2; }
	@test -f "docs/releases/$(TAG).md" || { echo "Missing release notes: docs/releases/$(TAG).md" >&2; exit 2; }
	@test -z "$(shell git status --porcelain)" || { echo "Commit all source and formula changes before publishing." >&2; exit 2; }
	@test "$$(git branch --show-current)" = "main" || { echo "Publish releases from the main branch." >&2; exit 2; }
	$(GH) auth status
	@if git rev-parse --verify --quiet "refs/tags/$(TAG)" >/dev/null; then echo "Tag $(TAG) already exists." >&2; exit 2; fi
	git tag -a "$(TAG)" -m "crefy $(TAG)"
	git push origin main "$(TAG)"
	$(GH) release create "$(TAG)" $(DIST_DIR)/* --title "crefy $(TAG)" --notes-file "docs/releases/$(TAG).md"

publish-tap: ## Copy the current Homebrew formula to the public tap repository
	$(GH) release view "$(TAG)" >/dev/null
	@$(PYTHON) scripts/publish-homebrew-tap.py --formula Formula/crefy.rb --repository $(TAP_REPOSITORY)

benchmark: ## Run the synthetic crefy benchmark; accepts BENCH_ARGS
	$(PYTHON) scripts/benchmark.py $(BENCH_ARGS)

benchmark-compare: ## Compare crefy and lychee on the same local fixture
	$(PYTHON) scripts/compare-benchmark.py $(BENCH_ARGS)

clean: ## Remove generated release artifacts and Cargo build output
	$(CARGO) clean
	$(PYTHON) scripts/package-release.py --clean --output $(DIST_DIR)
