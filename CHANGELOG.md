# Changelog

All notable changes to crefy are recorded here. This project follows semantic versioning while it remains before `1.0.0`.

## [0.1.1] - 2026-12-03

### Fixed

- Resolve same-origin links correctly when a site is deployed under a URL path prefix.
- Ignore same-page fragment-only links as navigation self-loops.
- Preserve graph reachability while allowing navigation-cycle findings to be configured as errors, warnings, or off.

### Added

- Add representative generated-site fixtures and URL, subpath, flow, and CI exit-code regression coverage.
- Share the reverse-reachability core with bounded Kani verification and exhaustive small-graph tests.
- Publish prebuilt binaries for macOS ARM64 and x86-64, Linux ARM64 and x86-64, and Windows x86-64.
- Add a Homebrew tap and a Makefile for development checks, benchmark runs, packaging, releases, and tap updates.
- Add reproducible benchmark tooling and a capability comparison to the README.
